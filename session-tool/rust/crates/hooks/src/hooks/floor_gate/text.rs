//! The floor gate's patterns, matched with std alone (no `regex` at level 3, FM-26). Each function names the
//! JavaScript expression it stands for and keeps every case that expression matches, backtracking included.

use crate::shared::js;
use serde_json::Value;

/// A line terminator of JavaScript's regular expressions: what `.` does not match.
pub fn is_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// The text after its first `n` bytes, when `n` is a character boundary.
fn after(s: &str, n: usize) -> Option<&str> {
    s.get(n..)
}

/// A run of ASCII digits at the start of `s` (at least one): the digits and the rest.
fn digits(s: &str) -> Option<(&str, &str)> {
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    if end == 0 {
        return None;
    }
    Some((s.get(..end)?, s.get(end..)?))
}

/// `/^Session ([0-9a-f]{8})\b/im.exec(text)`, its group lower-cased: the first line (a line starts at the text's
/// start or after a line terminator) that begins with `Session `, eight hex digits and no word character after them,
/// letters in any case.
pub fn session_of(text: &str) -> Option<String> {
    let mut starts = vec![0usize];
    for (i, c) in text.char_indices() {
        if is_terminator(c) {
            starts.push(i.saturating_add(c.len_utf8()));
        }
    }
    starts
        .into_iter()
        .find_map(|s| after(text, s).and_then(session_at))
}

/// The eight hex digits when `rest` starts as the `Session` line does.
fn session_at(rest: &str) -> Option<String> {
    let word = rest.get(..8)?;
    if !word.eq_ignore_ascii_case("session ") {
        return None;
    }
    let hex = rest.get(8..16)?;
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match rest.get(16..).and_then(|t| t.chars().next()) {
        Some(c) if c.is_ascii_alphanumeric() || c == '_' => None,
        _ => Some(hex.to_ascii_lowercase()),
    }
}

/// The group of `/:\s*rust\s+(.*)$/i.exec(s)`: after the first `:` from which white space, `rust` in any case, at
/// least one white space and then a rest without a line terminator follow, that rest. (`\s*` must take all the white
/// space before `r`; a shorter `\s+` leaves a capture holding the same rest, so a line terminator in the rest fails
/// the `:`.)
pub fn rust_tail(s: &str) -> Option<&str> {
    for (i, c) in s.char_indices() {
        if c != ':' {
            continue;
        }
        let Some(t) = after(s, i.saturating_add(1)) else {
            continue;
        };
        let t = t.trim_start_matches(js::is_space);
        let Some(word) = t.get(..4) else {
            continue;
        };
        if !word.eq_ignore_ascii_case("rust") {
            continue;
        }
        let t = t.get(4..).unwrap_or_default();
        let rest = t.trim_start_matches(js::is_space);
        if rest.len() == t.len() || rest.contains(is_terminator) {
            continue;
        }
        return Some(rest);
    }
    None
}

/// `unitOfDesc(desc, units)`: the first of `units` that is a whole word, any case, of the text after `: Rust`.
pub fn unit_of_desc<'a, I>(desc: &str, units: I) -> Option<&'a str>
where
    I: IntoIterator<Item = &'a str>,
{
    let low = js::trim(rust_tail(desc)?).to_lowercase();
    // `''.split(/\s+/)` is `['']`; a trimmed text has no empty word otherwise.
    let words: Vec<&str> = if low.is_empty() {
        vec![""]
    } else {
        low.split(js::is_space).filter(|w| !w.is_empty()).collect()
    };
    units
        .into_iter()
        .find(|u| words.contains(&u.to_lowercase().as_str()))
}

/// `/^\s*(?:[-*]\s+)?Hold\s+([^:]+):\s*(.*)$/` on one line, then `/\d/` on its second group: the words of the first
/// group (split at commas and white space) when the line holds, `None` when it does not match or its reason has no
/// digit. Between `Hold` and `:` there must be one character for `\s+` and one for `[^:]+`.
pub fn hold_words(line: &str) -> Option<Vec<String>> {
    let mut t = line.trim_start_matches(js::is_space);
    if let Some(r) = t.strip_prefix(['-', '*']) {
        let r2 = r.trim_start_matches(js::is_space);
        if r2.len() < r.len() {
            t = r2;
        }
    }
    let t = t.strip_prefix("Hold")?;
    let r = t.trim_start_matches(js::is_space);
    let spaces = t.get(..t.len().saturating_sub(r.len()))?.chars().count();
    let colon = r.find(':')?;
    if spaces == 0 || (colon == 0 && spaces < 2) {
        return None;
    }
    let units = r.get(..colon)?;
    let reason = after(r, colon.saturating_add(1))?.trim_start_matches(js::is_space);
    if reason.contains(is_terminator) || !reason.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(
        units
            .split(|c: char| c == ',' || js::is_space(c))
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// `norm(s)`: lower case, white-space runs made one space, trimmed.
pub fn norm(s: &str) -> String {
    collapse(&s.to_lowercase())
        .trim_matches(js::is_space)
        .to_owned()
}

/// `s.replace(/\s+/g, ' ')`.
pub fn collapse(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_space = false;
    for c in s.chars() {
        if js::is_space(c) {
            if !in_space {
                out.push(' ');
            }
            in_space = true;
        } else {
            out.push(c);
            in_space = false;
        }
    }
    out
}

/// `new RegExp('(^|[^a-z0-9])' + esc(needle) + '([^a-z0-9]|$)').test(pattern)`: `needle` occurs in `pattern` with
/// no lower-case letter or digit on either side.
pub fn names_lane(pattern: &str, needle: &str) -> bool {
    let edge = |c: Option<char>| !c.is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    pattern
        .char_indices()
        .map(|(i, _)| i)
        .chain([pattern.len()])
        .any(|i| {
            let (Some(before), Some(rest)) = (pattern.get(..i), pattern.get(i..)) else {
                return false;
            };
            rest.strip_prefix(needle)
                .is_some_and(|tail| edge(before.chars().next_back()) && edge(tail.chars().next()))
        })
}

/// The hook's `glob(p, s)` (count-gate's wildcard match): `*` any units, `?` one UTF-16 unit, the whole of `s`.
pub fn glob(p: &str, s: &str) -> bool {
    let (p, s) = (js::utf16(p), js::utf16(s));
    let star_u = u16::from(b'*');
    let any_u = u16::from(b'?');
    let (mut i, mut k) = (0usize, 0usize);
    let mut star: Option<usize> = None;
    let mut mark = 0usize;
    while let Some(&sc) = s.get(k) {
        let pc = p.get(i).copied();
        if pc.is_some_and(|c| c == any_u || c == sc) {
            i = i.saturating_add(1);
            k = k.saturating_add(1);
        } else if pc == Some(star_u) {
            star = Some(i);
            i = i.saturating_add(1);
            mark = k;
        } else if let Some(st) = star {
            i = st.saturating_add(1);
            mark = mark.saturating_add(1);
            k = mark;
        } else {
            return false;
        }
    }
    while p.get(i) == Some(&star_u) {
        i = i.saturating_add(1);
    }
    i == p.len()
}

/// `Number(digits)` for a run of ASCII digits.
fn number(d: &str) -> f64 {
    d.parse::<f64>().unwrap_or(f64::NAN)
}

/// `/: (\d+) helpers running, (\d+) pending, .*; limit (\d+)/.exec(line)`: running, pending and limit, at the
/// first `: ` from which the line matches; the greedy `.*` takes the last `; limit <digits>` before a line
/// terminator.
pub fn status_head(line: &str) -> Option<(f64, f64, f64)> {
    line.match_indices(": ").find_map(|(i, _)| {
        let t = after(line, i.saturating_add(2))?;
        let (running, t) = digits(t)?;
        let t = t.strip_prefix(" helpers running, ")?;
        let (pending, t) = digits(t)?;
        let t = t.strip_prefix(" pending, ")?;
        let line_end = t.find(is_terminator).unwrap_or(t.len());
        let span = t.get(..line_end)?;
        let limit = span
            .match_indices("; limit ")
            .filter_map(|(k, m)| after(span, k.saturating_add(m.len())).and_then(digits))
            .last()?
            .0;
        Some((number(running), number(pending), number(limit)))
    })
}

/// `/^  (?!pending )(\S+) depth \S+ silent \S+ min: (.*)$/.exec(line)`: the helper's id and description.
pub fn running_line(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix("  ")?;
    if rest.starts_with("pending ") {
        return None;
    }
    let word = |s: &str| -> Option<(String, usize)> {
        let end = s.find(js::is_space).unwrap_or(s.len());
        (end > 0).then(|| (s.get(..end).unwrap_or_default().to_owned(), end))
    };
    let (id, end) = word(rest)?;
    let t = after(rest, end)?.strip_prefix(" depth ")?;
    let (_, end) = word(t)?;
    let t = after(t, end)?.strip_prefix(" silent ")?;
    let (_, end) = word(t)?;
    let desc = after(t, end)?.strip_prefix(" min: ")?;
    if desc.contains(is_terminator) {
        return None;
    }
    Some((id, desc.to_owned()))
}

/// `/^  width "(.*)" (\d+) \(WIDTHS\.md line \d+\)$/.exec(line)`: the pattern and its width, the greedy `.*`
/// ending at the last `"` from which the rest of the line matches.
pub fn width_line(line: &str) -> Option<(String, f64)> {
    let rest = line.strip_prefix("  width \"")?;
    rest.rmatch_indices('"').find_map(|(q, _)| {
        let pattern = rest.get(..q)?;
        if pattern.contains(is_terminator) {
            return None;
        }
        let t = after(rest, q.saturating_add(1))?.strip_prefix(' ')?;
        let (n, t) = digits(t)?;
        let t = t.strip_prefix(" (WIDTHS.md line ")?;
        let (_, t) = digits(t)?;
        (t == ")").then(|| (pattern.to_owned(), number(n)))
    })
}

/// `Number(v)` for a JSON value (`undefined` when `None`).
pub fn to_number(v: Option<&Value>) -> f64 {
    match v {
        None | Some(Value::Object(_)) => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => str_to_number(s),
        Some(a @ Value::Array(_)) => str_to_number(&js::to_string(a)),
    }
}

/// `Number(s)` for a string: white space trimmed, empty is 0, `Infinity` with a sign, `0x` `0o` `0b` whole numbers,
/// else a decimal literal or NaN.
pub fn str_to_number(s: &str) -> f64 {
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
        ("0x", 16u32),
        ("0X", 16),
        ("0o", 8),
        ("0O", 8),
        ("0b", 2),
        ("0B", 2),
    ] {
        if let Some(d) = t.strip_prefix(prefix) {
            if d.is_empty() {
                return f64::NAN;
            }
            let mut x = 0.0f64;
            for c in d.chars() {
                let Some(v) = c.to_digit(radix) else {
                    return f64::NAN;
                };
                x = x.mul_add(f64::from(radix), f64::from(v));
            }
            return x;
        }
    }
    let body = t.strip_prefix(['+', '-']).unwrap_or(t);
    let (mantissa, exp) = match body.find(['e', 'E']) {
        Some(e) => (
            body.get(..e).unwrap_or_default(),
            body.get(e.saturating_add(1)..),
        ),
        None => (body, None),
    };
    let int_frac: Vec<&str> = mantissa.splitn(2, '.').collect();
    let all_digits = |x: &str| x.chars().all(|c| c.is_ascii_digit());
    let mantissa_ok =
        int_frac.iter().all(|p| all_digits(p)) && int_frac.iter().any(|p| !p.is_empty());
    let exp_ok = exp.is_none_or(|e| {
        let e = e.strip_prefix(['+', '-']).unwrap_or(e);
        !e.is_empty() && all_digits(e)
    });
    if !mantissa_ok || !exp_ok {
        return f64::NAN;
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}
