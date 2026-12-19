//! JavaScript's rules where the fences depend on them (FAILURE-MODES.md FM-04): `JSON.parse` and `JSON.stringify`,
//! a number as text, `Number(text)`, truthiness, `String(value)`, `toLocaleString('en')`, `trim`, UTF-16 lengths,
//! `URLSearchParams.get` and `Date.parse` on ISO dates. Numbers are `f64` throughout.

use std::collections::HashMap;

/// Deepest nesting `parse` accepts; a deeper line is treated as not JSON (today's server would read it).
pub const MAX_DEPTH: u32 = 256;

/// A value as JavaScript holds it after `JSON.parse`: numbers are `f64`, object keys keep their first position and
/// take the last value given for them.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    /// `null`
    Null,
    /// `true` or `false`
    Bool(bool),
    /// any number
    Num(f64),
    /// a string
    Str(String),
    /// an array
    Arr(Vec<Json>),
    /// an object, keys in insertion order
    Obj(Vec<(String, Json)>),
}

impl Json {
    /// `value[key]` for an object; `None` (JavaScript's `undefined`) for anything else or a missing key.
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// JavaScript's truthiness: `null`, `false`, `0`, `NaN` and `""` are false.
    pub fn truthy(&self) -> bool {
        match self {
            Json::Null => false,
            Json::Bool(b) => *b,
            Json::Num(n) => !n.is_nan() && *n != 0.0,
            Json::Str(s) => !s.is_empty(),
            Json::Arr(_) | Json::Obj(_) => true,
        }
    }

    /// `String(value)`: an array joins its items with commas (`null` items empty), an object is `[object Object]`.
    pub fn to_js_string(&self) -> String {
        match self {
            Json::Null => "null".to_string(),
            Json::Bool(b) => b.to_string(),
            Json::Num(n) => number_to_string(*n),
            Json::Str(s) => s.clone(),
            Json::Arr(items) => items
                .iter()
                .map(Json::array_item_string)
                .collect::<Vec<_>>()
                .join(","),
            Json::Obj(_) => "[object Object]".to_string(),
        }
    }

    fn array_item_string(&self) -> String {
        match self {
            Json::Null => String::new(),
            other => other.to_js_string(),
        }
    }

    /// `value.toLocaleString('en')`: numbers grouped by thousands with at most three decimals; arrays item by item.
    pub fn to_locale_string(&self) -> String {
        match self {
            Json::Num(n) => locale_string_en(*n),
            Json::Arr(items) => items
                .iter()
                .map(|i| match i {
                    Json::Null => String::new(),
                    other => other.to_locale_string(),
                })
                .collect::<Vec<_>>()
                .join(","),
            other => other.to_js_string(),
        }
    }

    /// `Number(value)`.
    pub fn to_number(&self) -> f64 {
        match self {
            Json::Null => 0.0,
            Json::Bool(b) => {
                if *b {
                    1.0
                } else {
                    0.0
                }
            }
            Json::Num(n) => *n,
            Json::Str(s) => string_to_number(s),
            Json::Arr(_) | Json::Obj(_) => string_to_number(&self.to_js_string()),
        }
    }

    /// Whether `ToPrimitive(value)` is a string (strings, arrays and objects).
    fn primitive_is_string(&self) -> bool {
        matches!(self, Json::Str(_) | Json::Arr(_) | Json::Obj(_))
    }
}

/// `a > b` as JavaScript compares two values: two strings by UTF-16 code units, anything else as numbers.
pub fn js_greater(a: &Json, b: &Json) -> bool {
    if a.primitive_is_string() && b.primitive_is_string() {
        let (x, y) = (a.to_js_string(), b.to_js_string());
        return x.encode_utf16().cmp(y.encode_utf16()) == std::cmp::Ordering::Greater;
    }
    let (x, y) = (a.to_number(), b.to_number());
    !x.is_nan() && !y.is_nan() && x > y
}

// ---- JSON.parse ----------------------------------------------------------------------------------------------------

/// `JSON.parse(text)`; `None` where JavaScript throws. A lone surrogate escape becomes U+FFFD (Rust strings cannot hold one).
pub fn parse(text: &str) -> Option<Json> {
    let mut p = Parser {
        rest: text.as_bytes(),
        depth: 0,
    };
    let v = p.value()?;
    p.ws();
    p.rest.is_empty().then_some(v)
}

struct Parser<'a> {
    rest: &'a [u8],
    depth: u32,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while let Some((&b, tail)) = self.rest.split_first() {
            if !matches!(b, b' ' | b'\t' | b'\n' | b'\r') {
                break;
            }
            self.rest = tail;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.rest.first().copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let (&b, tail) = self.rest.split_first()?;
        self.rest = tail;
        Some(b)
    }

    fn eat(&mut self, lit: &[u8]) -> Option<()> {
        self.rest = self.rest.strip_prefix(lit)?;
        Some(())
    }

    fn value(&mut self) -> Option<Json> {
        self.ws();
        match self.peek()? {
            b'n' => self.eat(b"null").map(|()| Json::Null),
            b't' => self.eat(b"true").map(|()| Json::Bool(true)),
            b'f' => self.eat(b"false").map(|()| Json::Bool(false)),
            b'"' => self.string().map(Json::Str),
            b'[' => self.array(),
            b'{' => self.object(),
            _ => self.number(),
        }
    }

    fn enter(&mut self) -> Option<()> {
        self.depth = self.depth.checked_add(1)?;
        (self.depth <= MAX_DEPTH).then_some(())
    }

    fn array(&mut self) -> Option<Json> {
        self.bump()?;
        self.enter()?;
        let mut items = Vec::new();
        self.ws();
        if self.peek()? == b']' {
            self.bump()?;
        } else {
            loop {
                items.push(self.value()?);
                self.ws();
                match self.bump()? {
                    b',' => {}
                    b']' => break,
                    _ => return None,
                }
            }
        }
        self.depth = self.depth.saturating_sub(1);
        Some(Json::Arr(items))
    }

    fn object(&mut self) -> Option<Json> {
        self.bump()?;
        self.enter()?;
        let mut fields: Vec<(String, Json)> = Vec::new();
        let mut index: HashMap<String, usize> = HashMap::new();
        self.ws();
        if self.peek()? == b'}' {
            self.bump()?;
        } else {
            loop {
                self.ws();
                if self.peek()? != b'"' {
                    return None;
                }
                let key = self.string()?;
                self.ws();
                if self.bump()? != b':' {
                    return None;
                }
                let v = self.value()?;
                match index.get(&key).and_then(|&i| fields.get_mut(i)) {
                    Some(slot) => slot.1 = v,
                    None => {
                        index.insert(key.clone(), fields.len());
                        fields.push((key, v));
                    }
                }
                self.ws();
                match self.bump()? {
                    b',' => {}
                    b'}' => break,
                    _ => return None,
                }
            }
        }
        self.depth = self.depth.saturating_sub(1);
        Some(Json::Obj(fields))
    }

    fn hex4(&mut self) -> Option<u16> {
        let (four, tail) = self.rest.split_at_checked(4)?;
        if !four.iter().all(u8::is_ascii_hexdigit) {
            return None;
        }
        self.rest = tail;
        u16::from_str_radix(std::str::from_utf8(four).ok()?, 16).ok()
    }

    fn string(&mut self) -> Option<String> {
        self.bump()?;
        let mut out: Vec<u8> = Vec::new();
        loop {
            match self.bump()? {
                b'"' => break,
                b'\\' => {
                    let c = match self.bump()? {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => self.unicode_escape()?,
                        _ => return None,
                    };
                    let mut buf = [0u8; 4];
                    out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                }
                0..=0x1f => return None,
                b => out.push(b),
            }
        }
        String::from_utf8(out).ok()
    }

    fn unicode_escape(&mut self) -> Option<char> {
        let hi = self.hex4()?;
        if !(0xD800..0xDC00).contains(&hi) {
            return Some(char::from_u32(u32::from(hi)).unwrap_or('\u{FFFD}'));
        }
        let save = self.rest;
        if let Some(after) = self.rest.strip_prefix(b"\\u") {
            self.rest = after;
            if let Some(lo) = self.hex4()
                && (0xDC00..0xE000).contains(&lo)
                && let Some(Ok(c)) = char::decode_utf16([hi, lo]).next()
            {
                return Some(c);
            }
        }
        self.rest = save;
        Some('\u{FFFD}')
    }

    fn digits(&mut self) -> bool {
        let mut any = false;
        while self.peek().is_some_and(|b| b.is_ascii_digit()) {
            self.rest = self.rest.get(1..).unwrap_or_default();
            any = true;
        }
        any
    }

    fn number(&mut self) -> Option<Json> {
        let start = self.rest;
        if self.peek() == Some(b'-') {
            self.bump()?;
        }
        match self.peek()? {
            b'0' => {
                self.bump()?;
            }
            b'1'..=b'9' => {
                self.digits();
            }
            _ => return None,
        }
        if self.peek() == Some(b'.') {
            self.bump()?;
            if !self.digits() {
                return None;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.bump()?;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.bump()?;
            }
            if !self.digits() {
                return None;
            }
        }
        let used = start.len().checked_sub(self.rest.len())?;
        let text = std::str::from_utf8(start.get(..used)?).ok()?;
        text.parse::<f64>().ok().map(Json::Num)
    }
}

// ---- JSON.stringify ------------------------------------------------------------------------------------------------

/// `JSON.stringify(value)`: integer-like keys first in numeric order, as a JavaScript object lists them.
pub fn stringify(v: &Json) -> String {
    let mut out = String::new();
    write_json(&mut out, v);
    out
}

fn write_json(out: &mut String, v: &Json) {
    match v {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Num(n) if n.is_finite() => out.push_str(&number_to_string(*n)),
        Json::Num(_) => out.push_str("null"),
        Json::Str(s) => write_str(out, s),
        Json::Arr(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(out, item);
            }
            out.push(']');
        }
        Json::Obj(fields) => {
            out.push('{');
            for (i, (k, val)) in key_order(fields).into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_str(out, k);
                out.push(':');
                write_json(out, val);
            }
            out.push('}');
        }
    }
}

fn array_index(key: &str) -> Option<u32> {
    if key.is_empty()
        || !key.bytes().all(|b| b.is_ascii_digit())
        || (key.len() > 1 && key.starts_with('0'))
    {
        return None;
    }
    key.parse::<u32>().ok().filter(|&n| n != u32::MAX)
}

fn key_order(fields: &[(String, Json)]) -> Vec<&(String, Json)> {
    let mut indexed: Vec<(u32, &(String, Json))> = fields
        .iter()
        .filter_map(|f| array_index(&f.0).map(|n| (n, f)))
        .collect();
    indexed.sort_by_key(|(n, _)| *n);
    let mut out: Vec<&(String, Json)> = indexed.into_iter().map(|(_, f)| f).collect();
    out.extend(fields.iter().filter(|f| array_index(&f.0).is_none()));
    out
}

fn write_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
}

// ---- numbers -------------------------------------------------------------------------------------------------------

/// A number as JavaScript writes it (`String(n)`): shortest digits, exponent form past 1e21 and below 1e-6.
pub fn number_to_string(n: f64) -> String {
    if n.is_nan() {
        return "NaN".to_string();
    }
    if n == 0.0 {
        return "0".to_string();
    }
    if n.is_infinite() {
        return if n > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    if n < 0.0 {
        return format!("-{}", number_to_string(-n));
    }
    positive_to_string(n).unwrap_or_else(|| format!("{n}"))
}

fn positive_to_string(n: f64) -> Option<String> {
    let sci = format!("{n:e}");
    let (mantissa, exp) = sci.split_once('e')?;
    let exp: i64 = exp.parse().ok()?;
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let k = i64::try_from(digits.len()).ok()?;
    let point = exp.checked_add(1)?;
    let zeros = |m: i64| usize::try_from(m).ok().map(|m| "0".repeat(m));
    if (k..=21).contains(&point) {
        return Some(format!("{digits}{}", zeros(point.checked_sub(k)?)?));
    }
    if (1..=21).contains(&point) {
        let (a, b) = digits.split_at_checked(usize::try_from(point).ok()?)?;
        return Some(format!("{a}.{b}"));
    }
    if (-5..=0).contains(&point) {
        return Some(format!("0.{}{digits}", zeros(point.checked_neg()?)?));
    }
    let e = point.checked_sub(1)?;
    let sign = if e >= 0 { "+" } else { "-" };
    let (first, rest) = digits.split_at_checked(1)?;
    let dot = if rest.is_empty() {
        String::new()
    } else {
        format!(".{rest}")
    };
    Some(format!("{first}{dot}e{sign}{}", e.unsigned_abs()))
}

/// `Number(text)`: blank is 0, `0x`/`0o`/`0b` integers, decimal literals, `Infinity`; anything else NaN.
pub fn string_to_number(s: &str) -> f64 {
    let t = trim(s);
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
        if let Some(d) = t.strip_prefix(prefix) {
            if d.is_empty() || !d.chars().all(|c| c.is_digit(radix)) {
                return f64::NAN;
            }
            return d.chars().fold(0.0, |acc, c| {
                acc * f64::from(radix) + f64::from(c.to_digit(radix).unwrap_or(0))
            });
        }
    }
    if is_decimal_literal(t.as_bytes()) {
        t.parse::<f64>().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

fn skip_digits(b: &[u8]) -> (&[u8], bool) {
    let n = b.iter().take_while(|c| c.is_ascii_digit()).count();
    (b.get(n..).unwrap_or_default(), n > 0)
}

fn is_decimal_literal(b: &[u8]) -> bool {
    let b = b
        .strip_prefix(b"+")
        .or_else(|| b.strip_prefix(b"-"))
        .unwrap_or(b);
    let (b, int_digits) = skip_digits(b);
    let (b, frac_digits) = match b.strip_prefix(b".") {
        Some(after) => skip_digits(after),
        None => (b, false),
    };
    if !int_digits && !frac_digits {
        return false;
    }
    match b.strip_prefix(b"e").or_else(|| b.strip_prefix(b"E")) {
        Some(after) => {
            let after = after
                .strip_prefix(b"+")
                .or_else(|| after.strip_prefix(b"-"))
                .unwrap_or(after);
            let (rest, exp_digits) = skip_digits(after);
            exp_digits && rest.is_empty()
        }
        None => b.is_empty(),
    }
}

/// `n.toLocaleString('en')`: thousands grouped with commas, at most three decimals, no trailing zeros.
/// A tie at the fourth decimal rounds to even here where `Intl` rounds away from zero.
pub fn locale_string_en(n: f64) -> String {
    if n.is_nan() {
        return "NaN".to_string();
    }
    if n.is_infinite() {
        return if n > 0.0 { "∞" } else { "-∞" }.to_string();
    }
    let fixed = format!("{:.3}", n.abs());
    let (int, frac) = fixed.split_once('.').unwrap_or((fixed.as_str(), ""));
    let frac = frac.trim_end_matches('0');
    let mut groups: Vec<&str> = int
        .as_bytes()
        .rchunks(3)
        .filter_map(|g| std::str::from_utf8(g).ok())
        .collect();
    groups.reverse();
    let sign = if n.is_sign_negative() { "-" } else { "" };
    let dot = if frac.is_empty() {
        String::new()
    } else {
        format!(".{frac}")
    };
    format!("{sign}{}{dot}", groups.join(","))
}

/// An unsigned count as a JavaScript number (rounded to the nearest `f64`, as JavaScript holds it).
pub fn count_to_number(n: u64) -> f64 {
    n.to_string().parse::<f64>().unwrap_or(f64::NAN)
}

// ---- strings -------------------------------------------------------------------------------------------------------

/// The characters JavaScript's `trim` and `\s` take as white space.
pub fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\u{9}'..='\u{d}'
            | ' '
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}

/// `text.trim()`.
pub fn trim(s: &str) -> &str {
    s.trim_matches(is_js_space)
}

/// `text.length`: UTF-16 code units.
pub fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `text.slice(0, n)` in UTF-16 code units; a surrogate pair the cut would split is left out whole.
pub fn slice_utf16(s: &str, n: usize) -> &str {
    let mut units: usize = 0;
    for (i, c) in s.char_indices() {
        units = units.saturating_add(c.len_utf16());
        if units > n {
            return s.get(..i).unwrap_or(s);
        }
    }
    s
}

// ---- URLSearchParams.get -------------------------------------------------------------------------------------------

/// `new URLSearchParams(query).get(name)`: the first pair whose decoded name matches, its value decoded.
pub fn query_get(query: &str, name: &str) -> Option<String> {
    query.split('&').filter(|p| !p.is_empty()).find_map(|pair| {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        (form_decode(k) == name).then(|| form_decode(v))
    })
}

/// `application/x-www-form-urlencoded` decoding: `+` is a space, `%XX` a byte, a bad `%` stays, UTF-8 read lossily.
pub fn form_decode(s: &str) -> String {
    let mut out: Vec<u8> = Vec::with_capacity(s.len());
    let mut rest = s.as_bytes();
    while let Some((&b, tail)) = rest.split_first() {
        rest = tail;
        match b {
            b'+' => out.push(b' '),
            b'%' => match tail.get(..2).and_then(hex_pair) {
                Some(v) => {
                    out.push(v);
                    rest = tail.get(2..).unwrap_or_default();
                }
                None => out.push(b'%'),
            },
            _ => out.push(b),
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_pair(p: &[u8]) -> Option<u8> {
    if !p.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok()
}

// ---- Date.parse ----------------------------------------------------------------------------------------------------

/// `Date.parse(text)` for the ISO forms (`YYYY[-MM[-DD]]`, then `THH:mm[:ss[.sss]]` with `Z` or `±HH:mm`). A time
/// without a zone (local time) and the non-ISO forms V8 also reads give NaN here.
pub fn date_parse(s: &str) -> f64 {
    iso_ms(s).unwrap_or(f64::NAN)
}

fn take_num(s: &str, n: usize) -> Option<(f64, &str)> {
    let (d, rest) = s.split_at_checked(n)?;
    if !d.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((d.parse::<f64>().ok()?, rest))
}

fn iso_ms(s: &str) -> Option<f64> {
    let (year, rest) = if let Some(r) = s.strip_prefix('+') {
        take_num(r, 6)?
    } else if let Some(r) = s.strip_prefix('-') {
        let (y, r) = take_num(r, 6)?;
        if y == 0.0 {
            return None;
        }
        (-y, r)
    } else {
        take_num(s, 4)?
    };
    let (month, rest) = match rest.strip_prefix('-') {
        Some(r) => take_num(r, 2)?,
        None => (1.0, rest),
    };
    let (day, rest) = match rest.strip_prefix('-') {
        Some(r) => take_num(r, 2)?,
        None => (1.0, rest),
    };
    if !(1.0..=12.0).contains(&month) || !(1.0..=31.0).contains(&day) {
        return None;
    }
    let date_ms = days_from_civil(year, month, day) * 86_400_000.0;
    let Some(time) = rest.strip_prefix('T') else {
        return rest.is_empty().then_some(date_ms);
    };
    let (h, r) = take_num(time, 2)?;
    let (mi, r) = take_num(r.strip_prefix(':')?, 2)?;
    let (sec, r) = match r.strip_prefix(':') {
        Some(x) => take_num(x, 2)?,
        None => (0.0, r),
    };
    let (ms, r) = match r.strip_prefix('.') {
        Some(x) => {
            let n = x.bytes().take_while(u8::is_ascii_digit).count();
            if n == 0 {
                return None;
            }
            let (frac, after) = x.split_at_checked(n)?;
            let first3: String = frac.chars().chain("00".chars()).take(3).collect();
            (first3.parse::<f64>().ok()?, after)
        }
        None => (0.0, r),
    };
    if h > 24.0 || mi > 59.0 || sec > 59.0 || (h >= 24.0 && (mi > 0.0 || sec > 0.0 || ms > 0.0)) {
        return None;
    }
    let offset_min = if r == "Z" {
        0.0
    } else {
        let (sign, z) = if let Some(z) = r.strip_prefix('+') {
            (1.0, z)
        } else {
            (-1.0, r.strip_prefix('-')?)
        };
        let (oh, z) = take_num(z, 2)?;
        let (om, z) = take_num(z.strip_prefix(':')?, 2)?;
        if !z.is_empty() || oh > 23.0 || om > 59.0 {
            return None;
        }
        sign * (oh * 60.0 + om)
    };
    Some(date_ms + h * 3_600_000.0 + mi * 60_000.0 + sec * 1000.0 + ms - offset_min * 60_000.0)
}

fn days_from_civil(y: f64, m: f64, d: f64) -> f64 {
    let y = if m <= 2.0 { y - 1.0 } else { y };
    let era = (y / 400.0).floor();
    let yoe = y - era * 400.0;
    let mp = (m + 9.0) % 12.0;
    let doy = ((153.0 * mp + 2.0) / 5.0).floor() + d - 1.0;
    let doe = yoe * 365.0 + (yoe / 4.0).floor() - (yoe / 100.0).floor() + doy;
    era * 146_097.0 + doe - 719_468.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_written_as_javascript_writes_them() {
        let cases = [
            (1.0, "1"),
            (0.1, "0.1"),
            (1e21, "1e+21"),
            (1e20, "100000000000000000000"),
            (1e-7, "1e-7"),
            (1.5e-7, "1.5e-7"),
            (0.000001, "0.000001"),
            (-1.5e-10, "-1.5e-10"),
            (5e-324, "5e-324"),
            (1.2345678901234568e29, "1.2345678901234568e+29"),
            (-0.0, "0"),
            (123.456, "123.456"),
            (1795170000000.0, "1795170000000"),
        ];
        for (n, want) in cases {
            assert_eq!(number_to_string(n), want, "{n:e}");
        }
    }

    #[test]
    fn number_of_text_follows_javascript() {
        let cases = [
            ("12", 12.0),
            (" 12 ", 12.0),
            ("1.5", 1.5),
            ("0x10", 16.0),
            ("1e3", 1000.0),
            ("", 0.0),
            ("+.5", 0.5),
            ("5.", 5.0),
        ];
        for (s, want) in cases {
            assert_eq!(
                number_to_string(string_to_number(s)),
                number_to_string(want),
                "{s:?}"
            );
        }
        for s in ["abc", "inf", "nan", "1e", "-0x10", "1_0", "."] {
            assert!(string_to_number(s).is_nan(), "{s:?}");
        }
    }

    #[test]
    fn duplicate_keys_keep_the_first_place_and_the_last_value() -> Result<(), String> {
        let v = parse(r#"{"a":1,"b":2,"a":3}"#).ok_or("not parsed")?;
        assert_eq!(stringify(&v), r#"{"a":3,"b":2}"#);
        Ok(())
    }

    #[test]
    fn integer_keys_come_first_in_numeric_order() -> Result<(), String> {
        let v = parse(r#"{"b":1,"10":2,"2":3,"01":4}"#).ok_or("not parsed")?;
        assert_eq!(stringify(&v), r#"{"2":3,"10":2,"b":1,"01":4}"#);
        Ok(())
    }

    #[test]
    fn strict_json_refuses_what_javascript_refuses() {
        for s in [
            "",
            "{",
            "[1,]",
            "{\"a\":1,}",
            "01",
            "1.",
            ".5",
            "\u{feff}{}",
            "'a'",
            "\"\t\"",
            "nul",
            "[1] x",
        ] {
            assert!(parse(s).is_none(), "{s:?}");
        }
    }

    #[test]
    fn deep_nesting_is_refused_without_a_stack_overflow() {
        let deep = "[".repeat(100_000);
        assert!(parse(&deep).is_none());
    }

    #[test]
    fn escapes_round_trip_as_javascript_writes_them() -> Result<(), String> {
        let v = parse(r#""a\u0001\n 😀\/""#).ok_or("not parsed")?;
        assert_eq!(stringify(&v), "\"a\\u0001\\n\u{2028}\u{1F600}/\"");
        Ok(())
    }

    #[test]
    fn locale_numbers_group_thousands() {
        assert_eq!(locale_string_en(1_234_567.0), "1,234,567");
        assert_eq!(locale_string_en(250_000.5), "250,000.5");
        assert_eq!(locale_string_en(999.0), "999");
        assert_eq!(locale_string_en(1.23456), "1.235");
        assert_eq!(locale_string_en(-1500.0), "-1,500");
    }

    #[test]
    fn javascript_string_conversions() -> Result<(), String> {
        let v = parse(r#"[1,null,[2,"x"],{"a":1},true]"#).ok_or("not parsed")?;
        assert_eq!(v.to_js_string(), "1,,2,x,[object Object],true");
        Ok(())
    }

    #[test]
    fn string_comparison_uses_code_units() {
        assert!(js_greater(
            &Json::Str("900".into()),
            &Json::Str("1000".into())
        ));
        assert!(!js_greater(&Json::Num(900.0), &Json::Str("1000".into())));
    }

    #[test]
    fn query_values_decode_as_the_browser_does() {
        assert_eq!(query_get("path=a+b.md", "path").as_deref(), Some("a b.md"));
        assert_eq!(
            query_get("x=1&path=%2e%2e%2Fs&path=b", "path").as_deref(),
            Some("../s")
        );
        assert_eq!(query_get("path=100%", "path").as_deref(), Some("100%"));
        assert_eq!(
            query_get("path=%C0%AE", "path").as_deref(),
            Some("\u{FFFD}\u{FFFD}")
        );
        assert_eq!(query_get("line=1", "path"), None);
    }

    #[test]
    fn iso_dates_parse_to_milliseconds() {
        assert_eq!(
            number_to_string(date_parse("2026-11-20T10:30:00.000Z")),
            "1795170600000"
        );
        assert_eq!(
            number_to_string(date_parse("2026-11-20T10:31:00+02:00")),
            "1795163460000"
        );
        assert_eq!(number_to_string(date_parse("2026-11-20")), "1795132800000");
        assert_eq!(
            number_to_string(date_parse("1970-01-01T00:00:00.5Z")),
            "500"
        );
        assert!(date_parse("2026-11-20T10:30:00").is_nan());
        assert!(date_parse("not a date").is_nan());
    }

    #[test]
    fn utf16_slices_never_split_a_pair() {
        assert_eq!(slice_utf16("ab\u{1F600}c", 3), "ab");
        assert_eq!(slice_utf16("ab\u{1F600}c", 4), "ab\u{1F600}");
        assert_eq!(utf16_len("\u{1F600}"), 2);
        assert_eq!(trim("\u{feff}\u{a0} x \n"), "x");
    }
}
