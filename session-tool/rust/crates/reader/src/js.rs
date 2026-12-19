//! The JavaScript semantics the port must keep (FM-04): rounding, UTF-16 lengths, truthiness, local time,
//! date parsing, regular expressions as JavaScript reads them. Every conversion between numbers and
//! integers lives here; the rest of the crate works in `f64`.

use crate::error::ReadError;
use chrono::{DateTime, Datelike, Local, NaiveDate, NaiveDateTime, TimeZone, Utc};
use regex::Regex;
use serde_json::Value;
use std::cmp::Ordering;

/// Milliseconds in a minute.
pub const MIN_MS: f64 = 60_000.0;

/// `Math.round`: half toward +infinity, exact for every `f64`.
#[must_use]
pub fn round(x: f64) -> f64 {
    let low = x.floor();
    if x - low >= 0.5 { low + 1.0 } else { low }
}

/// `r1` of the conversion: one decimal.
#[must_use]
pub fn r1(x: f64) -> f64 {
    round(x * 10.0) / 10.0
}

/// `a === b` for numbers: `NaN` is never equal, `-0` equals `0`.
#[must_use]
pub fn feq(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) == Some(Ordering::Equal)
}

/// JavaScript truthiness of a number.
#[must_use]
pub fn num_truthy(x: f64) -> bool {
    !(x.is_nan() || feq(x, 0.0))
}

/// `x || d` for numbers.
#[must_use]
pub fn num_or(x: f64, d: f64) -> f64 {
    if num_truthy(x) { x } else { d }
}

/// A total order for sorting numbers: `NaN` after every number, ties equal (the sort is stable).
#[must_use]
pub fn cmp_num(a: f64, b: f64) -> Ordering {
    match (a.is_nan(), b.is_nan()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => a.partial_cmp(&b).unwrap_or(Ordering::Equal),
    }
}

/// `Array.prototype.sort((a, b) => key(a) - key(b))`, stable.
pub fn sort_num<T>(v: &mut [T], key: impl Fn(&T) -> f64) {
    v.sort_by(|a, b| cmp_num(key(a), key(b)));
}

/// `Math.min(...xs)`; `Infinity` for none.
#[must_use]
pub fn min_of(xs: impl IntoIterator<Item = f64>) -> f64 {
    xs.into_iter().fold(f64::INFINITY, |a, b| {
        if b.is_nan() || a.is_nan() {
            f64::NAN
        } else if b < a {
            b
        } else {
            a
        }
    })
}

/// `Math.max(...xs)`; `-Infinity` for none.
#[must_use]
pub fn max_of(xs: impl IntoIterator<Item = f64>) -> f64 {
    xs.into_iter().fold(f64::NEG_INFINITY, |a, b| {
        if b.is_nan() || a.is_nan() {
            f64::NAN
        } else if b > a {
            b
        } else {
            a
        }
    })
}

/// A whole `f64` as `usize`; `None` for a negative, fractional, huge or non-finite value.
#[must_use]
pub fn to_usize(x: f64) -> Option<usize> {
    if !x.is_finite() || x < 0.0 || x.fract() > 0.0 {
        return None;
    }
    format!("{x:.0}").parse::<usize>().ok()
}

/// The floor of `x` as `i64`; `None` when it does not fit.
#[must_use]
pub fn floor_i64(x: f64) -> Option<i64> {
    if !x.is_finite() {
        return None;
    }
    format!("{:.0}", x.floor()).parse::<i64>().ok()
}

/// A count as `f64`.
#[must_use]
pub fn from_usize(n: usize) -> f64 {
    n.to_string().parse::<f64>().unwrap_or(f64::MAX)
}

/// An `i64` as `f64`.
#[must_use]
pub fn from_i64(n: i64) -> f64 {
    n.to_string().parse::<f64>().unwrap_or(f64::MAX)
}

/// Whether JavaScript's `\s` matches the character.
#[must_use]
pub fn is_ws(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// `String.prototype.trim`.
#[must_use]
pub fn trim(s: &str) -> &str {
    s.trim_matches(is_ws)
}

/// `.length` of a JavaScript string.
#[must_use]
pub fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `s.slice(0, n)` counted in UTF-16 units; a pair cut in the middle becomes U+FFFD (JavaScript keeps a lone
/// surrogate, which UTF-8 cannot hold).
#[must_use]
pub fn slice16(s: &str, n: usize) -> String {
    let mut out = String::new();
    let mut used = 0usize;
    for c in s.chars() {
        let next = used.saturating_add(c.len_utf16());
        if next > n {
            if used < n {
                out.push('\u{fffd}');
            }
            break;
        }
        out.push(c);
        used = next;
    }
    out
}

// ---- JSON values as JavaScript sees them ---------------------------------------------------------------

/// `o.key`.
#[must_use]
pub fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.as_object().and_then(|m| m.get(key))
}

/// `a.b.c` along the keys.
#[must_use]
pub fn path<'a>(v: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    let mut cur = v;
    for k in keys {
        cur = get(cur, k)?;
    }
    Some(cur)
}

/// JavaScript truthiness of a value (`undefined` is `None`).
#[must_use]
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(num_truthy),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(_) | Value::Object(_)) => true,
    }
}

/// A number from a value; 0 when it is none (the `x || 0` of the sources).
#[must_use]
pub fn num(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(0.0)
}

/// A string value, or none.
#[must_use]
pub fn text(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}

/// A number as JavaScript prints it.
#[must_use]
pub fn num_str(x: f64) -> String {
    if x.is_nan() {
        "NaN".to_string()
    } else if x.is_infinite() {
        if x > 0.0 { "Infinity" } else { "-Infinity" }.to_string()
    } else if x.fract() > 0.0 || x.fract() < 0.0 {
        format!("{x}")
    } else if feq(x, 0.0) {
        "0".to_string()
    } else {
        format!("{x:.0}")
    }
}

/// `String(x)`.
#[must_use]
pub fn display(v: Option<&Value>) -> String {
    match v {
        None => "undefined".to_string(),
        Some(Value::Null) => "null".to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => n.as_f64().map_or_else(|| n.to_string(), num_str),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => a
            .iter()
            .map(|x| {
                if x.is_null() {
                    String::new()
                } else {
                    display(Some(x))
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Some(Value::Object(_)) => "[object Object]".to_string(),
    }
}

/// `String(x == null ? '' : x)`.
#[must_use]
pub fn display_or_empty(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        other => display(other),
    }
}

// ---- time ---------------------------------------------------------------------------------------------

/// `Date.parse` of the transcripts' times; `NaN` when it does not parse.
#[must_use]
pub fn parse_time(s: &str) -> f64 {
    let s = trim(s);
    if let Ok(d) = DateTime::parse_from_rfc3339(s) {
        return from_i64(d.timestamp_millis());
    }
    if let Ok(n) = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f")
        && let Some(d) = Local.from_local_datetime(&n).earliest()
    {
        return from_i64(d.timestamp_millis());
    }
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d")
        && let Some(n) = d.and_hms_opt(0, 0, 0)
    {
        return from_i64(Utc.from_utc_datetime(&n).timestamp_millis());
    }
    f64::NAN
}

/// `ms(o.timestamp)`: 0 when missing, `NaN` when it is not a time.
#[must_use]
pub fn ms_of(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::String(s)) if !s.is_empty() => parse_time(s),
        other if truthy(other) => f64::NAN,
        _ => 0.0,
    }
}

/// The start (epoch ms) of what the first page shows at `now`: the 24 hours before it. A session last active since then
/// is on the page whatever the time of day (the owner, 2026-12-03: read just after midnight, the page was almost empty).
#[must_use]
pub fn page_start(now: f64) -> f64 {
    now - 86_400_000.0
}

/// Local midnight (epoch ms) of the day `now` falls in: `setHours(0, 0, 0, 0)`.
#[must_use]
pub fn local_midnight(now: f64) -> f64 {
    let Some(ms) = floor_i64(now) else {
        return f64::NAN;
    };
    let Some(utc) = DateTime::from_timestamp_millis(ms) else {
        return f64::NAN;
    };
    let day = utc.with_timezone(&Local).date_naive();
    let Some(naive) = day.and_hms_opt(0, 0, 0) else {
        return f64::NAN;
    };
    Local
        .from_local_datetime(&naive)
        .earliest()
        .map_or(f64::NAN, |d| from_i64(d.timestamp_millis()))
}

/// `new Date(2026, 10, 18).getTime()`: Wed 18 Nov 2026 00:00 local.
#[must_use]
pub fn base_ms() -> f64 {
    NaiveDate::from_ymd_opt(2026, 11, 18)
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .and_then(|n| Local.from_local_datetime(&n).earliest())
        .map_or(f64::NAN, |d| from_i64(d.timestamp_millis()))
}

/// `toLocaleDateString('en-GB', ...)` pieces in local time: "Tue 24 Nov".
#[must_use]
pub fn day_label(ms: f64) -> String {
    let Some(t) = floor_i64(ms).and_then(DateTime::from_timestamp_millis) else {
        return String::new();
    };
    let local = t.with_timezone(&Local);
    let month = local.format("%b").to_string();
    let month = if month == "Sep" {
        "Sept".to_string()
    } else {
        month
    };
    format!("{} {} {}", local.format("%a"), local.day(), month)
}

/// `new Date(ms).toISOString()`.
#[must_use]
pub fn iso(ms: f64) -> String {
    floor_i64(ms)
        .and_then(DateTime::from_timestamp_millis)
        .map_or_else(String::new, |d| {
            d.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
        })
}

// ---- regular expressions --------------------------------------------------------------------------------

/// The body of JavaScript's `\s`.
const WS_BODY: &str = r"\t\n\x0B\x0C\r \x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}";

/// A JavaScript pattern as the `regex` crate reads it: `\s`, `\w`, `\d` and `\b` with their JavaScript
/// (ASCII or fixed list) meaning.
#[must_use]
pub fn translate(pattern: &str) -> String {
    let mut out = String::new();
    let mut in_class = false;
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let Some(n) = chars.next() else {
                    out.push('\\');
                    break;
                };
                match (n, in_class) {
                    ('s', true) => out.push_str(WS_BODY),
                    ('s', false) => {
                        out.push('[');
                        out.push_str(WS_BODY);
                        out.push(']');
                    }
                    ('S', false) => {
                        out.push_str("[^");
                        out.push_str(WS_BODY);
                        out.push(']');
                    }
                    ('w', true) => out.push_str("0-9A-Za-z_"),
                    ('w', false) => out.push_str("[0-9A-Za-z_]"),
                    ('W', false) => out.push_str("[^0-9A-Za-z_]"),
                    ('d', true) => out.push_str("0-9"),
                    ('d', false) => out.push_str("[0-9]"),
                    ('D', false) => out.push_str("[^0-9]"),
                    ('b', false) => out.push_str("(?-u:\\b)"),
                    ('B', false) => out.push_str("(?-u:\\B)"),
                    _ => {
                        out.push('\\');
                        out.push(n);
                    }
                }
            }
            '[' if !in_class => {
                in_class = true;
                out.push(c);
            }
            ']' if in_class => {
                in_class = false;
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

/// Compiles a JavaScript pattern with its flags (`i`, `m`).
///
/// # Errors
/// `ReadError::Regex` when the pattern does not compile.
pub fn regex(pattern: &str, flags: &str) -> Result<Regex, ReadError> {
    let mut src = String::new();
    let on: String = flags.chars().filter(|f| matches!(f, 'i' | 'm')).collect();
    if !on.is_empty() {
        src.push_str("(?");
        src.push_str(&on);
        src.push(')');
    }
    src.push_str(&translate(pattern));
    Regex::new(&src).map_err(|e| ReadError::Regex {
        pattern: pattern.to_string(),
        message: e.to_string(),
    })
}

/// A pattern with a closing negative lookahead, which the `regex` crate lacks: the match is kept only when the
/// text after it does not start with the literal.
pub struct Matcher {
    re: Regex,
    not_after: Option<String>,
}

impl Matcher {
    /// Compiles `pattern`; a trailing `(?!literal)` is handled by hand.
    ///
    /// # Errors
    /// `ReadError::Regex` when the pattern does not compile.
    pub fn new(pattern: &str, flags: &str) -> Result<Self, ReadError> {
        if let Some(at) = pattern.rfind("(?!")
            && let (Some(head), Some(tail)) =
                (pattern.get(..at), pattern.get(at.saturating_add(3)..))
            && let Some(lit) = tail.strip_suffix(')')
            && !lit.contains(['(', ')', '|', '[', '\\', '*', '+', '?', '.'])
        {
            return Ok(Self {
                re: regex(head, flags)?,
                not_after: Some(lit.to_string()),
            });
        }
        Ok(Self {
            re: regex(pattern, flags)?,
            not_after: None,
        })
    }

    /// `re.test(text)`.
    #[must_use]
    pub fn is_match(&self, text: &str) -> bool {
        let Some(lit) = &self.not_after else {
            return self.re.is_match(text);
        };
        let mut from = 0usize;
        while let Some(m) = self.re.find_at(text, from) {
            let rest = text.get(m.end()..).unwrap_or("");
            if !rest.starts_with(lit.as_str()) {
                return true;
            }
            let step = text
                .get(m.start()..)
                .and_then(|t| t.chars().next())
                .map_or(1, char::len_utf8);
            from = m.start().saturating_add(step);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_goes_half_toward_plus_infinity() {
        assert!(feq(round(2.5), 3.0));
        assert!(feq(round(-2.5), -2.0));
        assert!(feq(round(-0.5), 0.0));
        assert!(feq(round(0.499_999_999_999_999_94), 0.0));
    }

    #[test]
    fn round_keeps_nan_and_infinity() {
        assert!(round(f64::NAN).is_nan());
        assert!(round(f64::INFINITY).is_infinite());
    }

    #[test]
    fn r1_rounds_to_one_decimal() {
        assert!(feq(r1(1.25), 1.3));
        assert!(feq(r1(-1.25), -1.2));
    }

    #[test]
    fn slice16_counts_utf16_units() {
        assert_eq!(slice16("abc", 2), "ab");
        assert_eq!(slice16("a\u{1F600}b", 2), "a\u{fffd}");
        assert_eq!(slice16("a\u{1F600}b", 3), "a\u{1F600}");
        assert_eq!(utf16_len("a\u{1F600}"), 3);
        assert_eq!(slice16("", 4), "");
    }

    #[test]
    fn truthiness_follows_javascript() {
        assert!(!truthy(Some(&Value::from(0))));
        assert!(!truthy(Some(&Value::from(""))));
        assert!(truthy(Some(&Value::from("0"))));
        assert!(truthy(Some(&Value::Array(vec![]))));
        assert!(!truthy(None));
    }

    #[test]
    fn nan_and_negative_zero_compare_as_javascript() {
        assert!(!feq(f64::NAN, f64::NAN));
        assert!(feq(-0.0, 0.0));
        assert!(!num_truthy(f64::NAN));
        assert_eq!(num_str(-0.0), "0");
    }

    #[test]
    fn sort_is_stable_and_puts_nan_last() {
        let mut v = vec![(2.0, 'a'), (f64::NAN, 'b'), (1.0, 'c'), (2.0, 'd')];
        sort_num(&mut v, |x| x.0);
        let order: String = v.iter().map(|x| x.1).collect();
        assert_eq!(order, "cadb");
    }

    #[test]
    fn min_and_max_of_nothing_are_infinite() {
        assert!(min_of(Vec::new()).is_infinite());
        assert!(max_of(Vec::new()).is_infinite());
    }

    #[test]
    fn times_parse_as_date_parse_does() {
        assert!(feq(parse_time("1970-01-01T00:00:01.500Z"), 1500.0));
        assert!(parse_time("not a time").is_nan());
        assert!(feq(ms_of(None), 0.0));
    }

    #[test]
    fn day_label_names_the_day() {
        let l = day_label(base_ms() + 12.0 * 3_600_000.0);
        assert_eq!(l, "Wed 18 Nov");
    }

    #[test]
    fn translate_gives_ascii_word_characters() {
        let re = regex(r"^\w+$", "").map(|r| r.is_match("caf\u{e9}"));
        assert!(matches!(re, Ok(false)));
    }

    #[test]
    fn matcher_handles_the_closing_lookahead() {
        let m = Matcher::new("research-runs/[^/]+/(?!briefs/)", "im");
        assert!(
            m.as_ref()
                .is_ok_and(|m| m.is_match("x/research-runs/a/file.md"))
        );
        assert!(
            m.as_ref()
                .is_ok_and(|m| !m.is_match("x/research-runs/a/briefs/b.md"))
        );
    }

    #[test]
    fn trim_removes_javascript_whitespace() {
        assert_eq!(trim("\u{feff} a b \u{a0}"), "a b");
    }
}
