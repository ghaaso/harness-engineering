//! JSON as the plan gate's JavaScript reads and writes it: `JSON.parse` (objects keep the order of the text, a key
//! given twice keeps its first place and its last value), `JSON.stringify` (keys in `Object.keys` order: array-index
//! keys first, rising, then the rest in order), and the JavaScript operations the gate applies to parsed values
//! (truthiness, `String(v)`, `Number(v)`, `===`, `Map` keys, `for ... of`, `join`, reading a property of `null`).
//!
//! `serde_json`'s map sorts keys, and the gate writes values it read (`keys`, `rkeys`, `JSON.stringify(spec)`) and
//! scans `JSON.stringify(tool_response)` for agent ids, where the order decides which id is found first.

use crate::shared::js;

/// Deeper nesting than this is read as unreadable JSON (the hook then lets the call through, as on any input it
/// cannot read), so that hostile input cannot overflow the stack.
const MAX_DEPTH: usize = 4096;

/// A JSON value with object keys in the order of the text.
#[derive(Debug, Clone, PartialEq)]
pub enum J {
    /// `null`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// A number, as JavaScript's `f64` (a literal beyond its range is an infinity, as in `JSON.parse`).
    Num(f64),
    /// A string. A lone surrogate escape (which JavaScript keeps) is read as U+FFFD.
    Str(String),
    /// An array.
    Arr(Vec<J>),
    /// An object: each key once, at its first place, with its last value.
    Obj(Vec<(String, J)>),
}

/// A JavaScript exception: its message. Where the JavaScript catches it, the gate words a refusal from it; where it
/// does not, the hook fails (exit 1) as Node does on an uncaught exception.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thrown(pub String);

impl std::fmt::Display for Thrown {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl J {
    /// The value of `key` when this is an object; `None` (JavaScript's `undefined`) otherwise.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&J> {
        match self {
            J::Obj(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The text of a string value.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            J::Str(s) => Some(s),
            _ => None,
        }
    }
}

/// `v.key` where `v` may be `undefined` or `null`: reading a property of either throws a `TypeError`.
///
/// # Errors
/// The `TypeError` JavaScript throws for `undefined` and `null`.
pub fn prop<'a>(v: Option<&'a J>, key: &str) -> Result<Option<&'a J>, Thrown> {
    match v {
        None => Err(Thrown(format!(
            "Cannot read properties of undefined (reading '{key}')"
        ))),
        Some(J::Null) => Err(Thrown(format!(
            "Cannot read properties of null (reading '{key}')"
        ))),
        Some(j) => Ok(j.get(key)),
    }
}

/// `v.key` on a value that is `undefined` when missing: `undefined` again (for values already known not to be
/// `null`, or read with optional chaining in effect).
#[must_use]
pub fn get<'a>(v: Option<&'a J>, key: &str) -> Option<&'a J> {
    v.and_then(|j| j.get(key))
}

/// JavaScript truthiness: `undefined`, `null`, `false`, `0`, `NaN` and `""` are false.
#[must_use]
pub fn truthy(v: Option<&J>) -> bool {
    match v {
        None | Some(J::Null) => false,
        Some(J::Bool(b)) => *b,
        Some(J::Num(x)) => !x.is_nan() && *x != 0.0,
        Some(J::Str(s)) => !s.is_empty(),
        Some(J::Arr(_) | J::Obj(_)) => true,
    }
}

/// `v || alt`.
#[must_use]
pub fn or<'a>(v: Option<&'a J>, alt: Option<&'a J>) -> Option<&'a J> {
    if truthy(v) { v } else { alt }
}

/// `v ?? alt`.
#[must_use]
pub fn nullish<'a>(v: Option<&'a J>, alt: Option<&'a J>) -> Option<&'a J> {
    match v {
        None | Some(J::Null) => alt,
        Some(_) => v,
    }
}

/// `String(v)`, and `${v}` in a template literal: `undefined` for a missing value, an array's items joined by `,`
/// (a `null` or missing item empty), `[object Object]` for an object.
#[must_use]
pub fn text(v: Option<&J>) -> String {
    match v {
        None => "undefined".to_owned(),
        Some(J::Null) => "null".to_owned(),
        Some(J::Bool(b)) => b.to_string(),
        Some(J::Num(x)) => js::number_to_string(*x),
        Some(J::Str(s)) => s.clone(),
        Some(J::Arr(items)) => join_items(items, ","),
        Some(J::Obj(_)) => "[object Object]".to_owned(),
    }
}

/// `items.join(sep)`: each item as [`text`], a `null` item empty.
fn join_items(items: &[J], sep: &str) -> String {
    let parts: Vec<String> = items
        .iter()
        .map(|i| match i {
            J::Null => String::new(),
            other => text(Some(other)),
        })
        .collect();
    parts.join(sep)
}

/// `v.join(sep)`, where `name` is how the JavaScript names `v` (for the message of the `TypeError` thrown when `v`
/// is not an array).
///
/// # Errors
/// A `TypeError` when `v` is not an array (reading a property of `undefined` or `null` first, as JavaScript does).
pub fn join(v: Option<&J>, sep: &str, name: &str) -> Result<String, Thrown> {
    match v {
        Some(J::Arr(items)) => Ok(join_items(items, sep)),
        None | Some(J::Null) => Err(Thrown(format!(
            "Cannot read properties of {} (reading 'join')",
            if v.is_none() { "undefined" } else { "null" }
        ))),
        Some(_) => Err(Thrown(format!("{name}.join is not a function"))),
    }
}

/// The items `for (const x of v || [])` visits: an array's items, a string's characters, nothing for a false value.
///
/// # Errors
/// The `TypeError` JavaScript throws for any other true value (`... is not iterable`).
pub fn items(v: Option<&J>, name: &str) -> Result<Vec<J>, Thrown> {
    if !truthy(v) {
        return Ok(Vec::new());
    }
    match v {
        Some(J::Arr(list)) => Ok(list.clone()),
        Some(J::Str(s)) => Ok(s.chars().map(|c| J::Str(c.to_string())).collect()),
        _ => Err(Thrown(format!("{name} is not iterable"))),
    }
}

/// `a === b`: equal primitives of one type (`NaN` unequal to itself); two objects are never the same object here,
/// since every value compared was read from a different place.
#[must_use]
pub fn strict_eq(a: Option<&J>, b: Option<&J>) -> bool {
    match (a, b) {
        (None, None) | (Some(J::Null), Some(J::Null)) => true,
        (Some(J::Bool(x)), Some(J::Bool(y))) => x == y,
        (Some(J::Num(x)), Some(J::Num(y))) => x == y,
        (Some(J::Str(x)), Some(J::Str(y))) => x == y,
        _ => false,
    }
}

/// `v === s` for a string `s`.
#[must_use]
pub fn is(v: Option<&J>, s: &str) -> bool {
    v.and_then(J::as_str) == Some(s)
}

/// The key a JavaScript `Map` or `Set` files `v` under (`SameValueZero`), as text; `None` for an object or array,
/// which only the same object finds again and no lookup here holds.
#[must_use]
pub fn key(v: Option<&J>) -> Option<String> {
    match v {
        None => Some("u".to_owned()),
        Some(J::Null) => Some("z".to_owned()),
        Some(J::Bool(b)) => Some(if *b { "b1" } else { "b0" }.to_owned()),
        Some(J::Num(x)) => Some(format!("n{}", js::number_to_string(*x))),
        Some(J::Str(s)) => Some(format!("s{s}")),
        Some(J::Arr(_) | J::Obj(_)) => None,
    }
}

/// The `Map` key of a string.
#[must_use]
pub fn str_key(s: &str) -> String {
    format!("s{s}")
}

/// `typeof v`.
#[must_use]
pub fn type_of(v: Option<&J>) -> &'static str {
    match v {
        None => "undefined",
        Some(J::Bool(_)) => "boolean",
        Some(J::Num(_)) => "number",
        Some(J::Str(_)) => "string",
        Some(J::Null | J::Arr(_) | J::Obj(_)) => "object",
    }
}

/// `Number(v)`.
#[must_use]
pub fn number(v: Option<&J>) -> f64 {
    match v {
        None | Some(J::Obj(_)) => f64::NAN,
        Some(J::Null) => 0.0,
        Some(J::Bool(b)) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Some(J::Num(x)) => *x,
        Some(J::Str(s)) => string_to_number(s),
        Some(arr @ J::Arr(_)) => string_to_number(&text(Some(arr))),
    }
}

/// `Number(v) || 0`.
#[must_use]
pub fn number_or_zero(v: Option<&J>) -> f64 {
    let x = number(v);
    if x.is_nan() { 0.0 } else { x }
}

/// The value of the digits `ds` in base `radix`, as an `f64` (JavaScript reads long literals the same way, rounding
/// at each step only past 2^53).
fn radix_value(ds: &str, radix: u32) -> Option<f64> {
    if ds.is_empty() {
        return None;
    }
    let base = f64::from(radix);
    ds.chars().try_fold(0.0_f64, |acc, c| {
        c.to_digit(radix).map(|d| acc.mul_add(base, f64::from(d)))
    })
}

/// JavaScript's `StringToNumber`: white space trimmed; empty is 0; `Infinity` with a sign; `0x`, `0o` and `0b`
/// literals; a decimal literal; anything else `NaN`.
#[must_use]
pub fn string_to_number(s: &str) -> f64 {
    let t = js::trim(s);
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    for (prefix, radix) in [
        ("0x", 16),
        ("0X", 16),
        ("0o", 8),
        ("0O", 8),
        ("0b", 2),
        ("0B", 2),
    ] {
        if let Some(ds) = t.strip_prefix(prefix) {
            return radix_value(ds, radix).unwrap_or(f64::NAN);
        }
    }
    if is_decimal(t) {
        t.parse::<f64>().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// A JavaScript decimal literal with an optional sign: digits with at most one `.` (at least one digit), then an
/// optional exponent.
fn is_decimal(t: &str) -> bool {
    let body = t.strip_prefix(['+', '-']).unwrap_or(t);
    let (mantissa, exp) = match body.find(['e', 'E']) {
        Some(i) => (
            body.get(..i).unwrap_or(""),
            body.get(i..).and_then(|e| e.get(1..)),
        ),
        None => (body, None),
    };
    let mut digits = 0usize;
    let mut dots = 0usize;
    for c in mantissa.chars() {
        if c.is_ascii_digit() {
            digits = digits.saturating_add(1);
        } else if c == '.' {
            dots = dots.saturating_add(1);
        } else {
            return false;
        }
    }
    if digits == 0 || dots > 1 {
        return false;
    }
    match exp {
        None => true,
        Some(e) => {
            let e = e.strip_prefix(['+', '-']).unwrap_or(e);
            !e.is_empty() && e.chars().all(|c| c.is_ascii_digit())
        }
    }
}

/// True for a key JavaScript treats as an array index (`"0"`, `"17"`, below 2^32 - 1, no leading zero).
fn is_index(key: &str) -> bool {
    (key == "0"
        || (!key.starts_with('0') && !key.is_empty() && key.bytes().all(|b| b.is_ascii_digit())))
        && key.parse::<u64>().is_ok_and(|n| n < 4_294_967_295)
}

/// One key of an object and its value.
pub type Entry = (String, J);

/// The entries of an object in `Object.keys` order: array-index keys first, rising, then the rest in order.
#[must_use]
pub fn ordered(entries: &[Entry]) -> Vec<&Entry> {
    let (mut index, names): (Vec<&Entry>, Vec<&Entry>) =
        entries.iter().partition(|(k, _)| is_index(k));
    index.sort_by_key(|(k, _)| k.parse::<u64>().unwrap_or(0));
    index.extend(names);
    index
}

/// `Object.keys(v)` for an object (empty for anything else).
#[must_use]
pub fn keys(v: &J) -> Vec<String> {
    match v {
        J::Obj(entries) => ordered(entries)
            .into_iter()
            .map(|(k, _)| k.clone())
            .collect(),
        _ => Vec::new(),
    }
}

/// `JSON.stringify(v)`: no spaces, keys in `Object.keys` order, a number as `String(n)`, a non-finite number as
/// `null`.
#[must_use]
pub fn stringify(v: &J) -> String {
    let mut out = String::new();
    write_value(&mut out, v);
    out
}

/// `JSON.stringify` of a list of strings.
#[must_use]
pub fn stringify_strs(list: &[String]) -> String {
    let parts: Vec<String> = list.iter().map(|s| js::quote(s)).collect();
    format!("[{}]", parts.join(","))
}

fn write_value(out: &mut String, v: &J) {
    match v {
        J::Null => out.push_str("null"),
        J::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        J::Num(x) => {
            if x.is_finite() {
                out.push_str(&js::number_to_string(*x));
            } else {
                out.push_str("null");
            }
        }
        J::Str(s) => out.push_str(&js::quote(s)),
        J::Arr(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_value(out, item);
            }
            out.push(']');
        }
        J::Obj(entries) => {
            out.push('{');
            for (i, (k, item)) in ordered(entries).into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&js::quote(k));
                out.push(':');
                write_value(out, item);
            }
            out.push('}');
        }
    }
}

/// `JSON.parse(text)`.
///
/// # Errors
/// A message naming where the text stops being JSON (worded as V8 words it, not the same text).
pub fn parse(text: &str) -> Result<J, Thrown> {
    let mut p = Parser {
        text,
        bytes: text.as_bytes(),
        i: 0,
    };
    p.ws();
    let v = p.value(0)?;
    p.ws();
    if p.i < p.bytes.len() {
        return Err(p.unexpected());
    }
    Ok(v)
}

/// A reader of JSON text: `i` is the byte position in `text`.
struct Parser<'a> {
    text: &'a str,
    bytes: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.i).copied()
    }

    fn bump(&mut self) {
        self.i = self.i.saturating_add(1);
    }

    /// JSON's white space: space, tab, line feed, carriage return (not JavaScript's wider set).
    fn ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.bump();
        }
    }

    fn unexpected(&self) -> Thrown {
        match self.text.get(self.i..).and_then(|r| r.chars().next()) {
            None => Thrown("Unexpected end of JSON input".to_owned()),
            Some(c) => Thrown(format!(
                "Unexpected token '{c}' in JSON at position {}",
                self.i
            )),
        }
    }

    fn eat(&mut self, c: u8) -> Result<(), Thrown> {
        if self.peek() == Some(c) {
            self.bump();
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }

    fn literal(&mut self, word: &str, v: J) -> Result<J, Thrown> {
        for b in word.bytes() {
            self.eat(b)?;
        }
        Ok(v)
    }

    fn value(&mut self, depth: usize) -> Result<J, Thrown> {
        if depth > MAX_DEPTH {
            return Err(Thrown("Maximum call stack size exceeded".to_owned()));
        }
        match self.peek() {
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'"') => self.string().map(J::Str),
            Some(b't') => self.literal("true", J::Bool(true)),
            Some(b'f') => self.literal("false", J::Bool(false)),
            Some(b'n') => self.literal("null", J::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => Err(self.unexpected()),
        }
    }

    fn digits(&mut self) -> usize {
        let start = self.i;
        while self.peek().is_some_and(|b| b.is_ascii_digit()) {
            self.bump();
        }
        self.i.saturating_sub(start)
    }

    fn number(&mut self) -> Result<J, Thrown> {
        let start = self.i;
        if self.peek() == Some(b'-') {
            self.bump();
        }
        match self.peek() {
            Some(b'0') => self.bump(),
            Some(b'1'..=b'9') => {
                self.digits();
            }
            _ => return Err(self.unexpected()),
        }
        if self.peek() == Some(b'.') {
            self.bump();
            if self.digits() == 0 {
                return Err(self.unexpected());
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.bump();
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.bump();
            }
            if self.digits() == 0 {
                return Err(self.unexpected());
            }
        }
        self.text
            .get(start..self.i)
            .and_then(|t| t.parse::<f64>().ok())
            .map(J::Num)
            .ok_or_else(|| self.unexpected())
    }

    fn hex4(&mut self) -> Result<u16, Thrown> {
        let start = self.i;
        for _ in 0..4 {
            if !self.peek().is_some_and(|b| b.is_ascii_hexdigit()) {
                return Err(self.unexpected());
            }
            self.bump();
        }
        self.text
            .get(start..self.i)
            .and_then(|h| u16::from_str_radix(h, 16).ok())
            .ok_or_else(|| self.unexpected())
    }

    /// A string; the position is at its opening quote.
    fn string(&mut self) -> Result<String, Thrown> {
        self.eat(b'"')?;
        let mut out = String::new();
        let mut run = self.i;
        loop {
            match self.peek() {
                None => return Err(self.unexpected()),
                Some(b'"') => {
                    out.push_str(self.text.get(run..self.i).unwrap_or(""));
                    self.bump();
                    return Ok(out);
                }
                Some(b'\\') => {
                    out.push_str(self.text.get(run..self.i).unwrap_or(""));
                    self.bump();
                    self.escape(&mut out)?;
                    run = self.i;
                }
                Some(b) if b < 0x20 => return Err(self.unexpected()),
                Some(_) => self.bump(),
            }
        }
    }

    /// One escape after its backslash.
    fn escape(&mut self, out: &mut String) -> Result<(), Thrown> {
        let c = match self.peek() {
            Some(b'"') => '"',
            Some(b'\\') => '\\',
            Some(b'/') => '/',
            Some(b'b') => '\u{08}',
            Some(b'f') => '\u{0C}',
            Some(b'n') => '\n',
            Some(b'r') => '\r',
            Some(b't') => '\t',
            Some(b'u') => {
                self.bump();
                let unit = self.hex4()?;
                out.push(self.unit_char(unit)?);
                return Ok(());
            }
            _ => return Err(self.unexpected()),
        };
        self.bump();
        out.push(c);
        Ok(())
    }

    /// The character of a `\u` escape, joining a high surrogate with a following `\u` low surrogate; a lone
    /// surrogate becomes U+FFFD.
    fn unit_char(&mut self, unit: u16) -> Result<char, Thrown> {
        if (0xD800..=0xDBFF).contains(&unit)
            && self.bytes.get(self.i) == Some(&b'\\')
            && self.bytes.get(self.i.saturating_add(1)) == Some(&b'u')
        {
            let back = self.i;
            self.i = self.i.saturating_add(2);
            let low = self.hex4()?;
            if (0xDC00..=0xDFFF).contains(&low) {
                return Ok(char::decode_utf16([unit, low])
                    .next()
                    .and_then(Result::ok)
                    .unwrap_or(char::REPLACEMENT_CHARACTER));
            }
            self.i = back;
        }
        Ok(char::from_u32(u32::from(unit)).unwrap_or(char::REPLACEMENT_CHARACTER))
    }

    fn array(&mut self, depth: usize) -> Result<J, Thrown> {
        self.eat(b'[')?;
        let mut items = Vec::new();
        self.ws();
        if self.peek() == Some(b']') {
            self.bump();
            return Ok(J::Arr(items));
        }
        loop {
            self.ws();
            items.push(self.value(depth.saturating_add(1))?);
            self.ws();
            match self.peek() {
                Some(b',') => self.bump(),
                Some(b']') => {
                    self.bump();
                    return Ok(J::Arr(items));
                }
                _ => return Err(self.unexpected()),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<J, Thrown> {
        self.eat(b'{')?;
        let mut entries: Vec<(String, J)> = Vec::new();
        self.ws();
        if self.peek() == Some(b'}') {
            self.bump();
            return Ok(J::Obj(entries));
        }
        loop {
            self.ws();
            if self.peek() != Some(b'"') {
                return Err(self.unexpected());
            }
            let k = self.string()?;
            self.ws();
            self.eat(b':')?;
            self.ws();
            let v = self.value(depth.saturating_add(1))?;
            match entries.iter_mut().find(|(e, _)| *e == k) {
                Some(entry) => entry.1 = v,
                None => entries.push((k, v)),
            }
            self.ws();
            match self.peek() {
                Some(b',') => self.bump(),
                Some(b'}') => {
                    self.bump();
                    return Ok(J::Obj(entries));
                }
                _ => return Err(self.unexpected()),
            }
        }
    }
}
