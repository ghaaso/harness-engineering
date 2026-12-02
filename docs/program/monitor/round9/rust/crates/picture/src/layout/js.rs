//! The JavaScript semantics `draw.js` relies on (FM-04): rounding, `Math.max` and `Math.min` with `NaN`, UTF-16
//! lengths, `\s` as JavaScript reads it, `String.split(/\s+/)`, stable numeric sorts. Every number stays `f64`; ported
//! code calls these helpers instead of `f64::round`, `f64::max` or `str::len`.
//!
//! Built in full by the skeleton (A-skel-layout): every layout unit uses them, so none of them re-derives them.

use std::cmp::Ordering;

/// `Math.round`: half toward +infinity (`f64::round` goes away from zero).
#[must_use]
pub fn round(x: f64) -> f64 {
    let low = x.floor();
    if x - low >= 0.5 { low + 1.0 } else { low }
}

/// `r1` of `draw.js`: `Math.round(v * 10) / 10`.
#[must_use]
pub fn r1(v: f64) -> f64 {
    round(v * 10.0) / 10.0
}

/// `a === b` for numbers: `NaN` is never equal, `-0` equals `0`.
#[must_use]
pub fn feq(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) == Some(Ordering::Equal)
}

/// JavaScript truthiness of a number (`0`, `-0` and `NaN` are false).
#[must_use]
pub fn truthy(x: f64) -> bool {
    !(x.is_nan() || feq(x, 0.0))
}

/// `Math.max(a, b)`: `NaN` wins (`f64::max` drops it), `+0` beats `-0`.
#[must_use]
pub fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    match a.partial_cmp(&b) {
        Some(Ordering::Greater) => a,
        Some(Ordering::Less) => b,
        _ => {
            if a.is_sign_negative() {
                b
            } else {
                a
            }
        }
    }
}

/// `Math.min(a, b)`: `NaN` wins, `-0` beats `+0`.
#[must_use]
pub fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    match a.partial_cmp(&b) {
        Some(Ordering::Less) => a,
        Some(Ordering::Greater) => b,
        _ => {
            if a.is_sign_negative() {
                a
            } else {
                b
            }
        }
    }
}

/// `Math.max.apply(null, xs)`: `-Infinity` for none.
#[must_use]
pub fn max_of(xs: &[f64]) -> f64 {
    xs.iter().fold(f64::NEG_INFINITY, |a, &b| max(a, b))
}

/// `Math.min.apply(null, xs)`: `+Infinity` for none.
#[must_use]
pub fn min_of(xs: &[f64]) -> f64 {
    xs.iter().fold(f64::INFINITY, |a, &b| min(a, b))
}

/// `s.length`: UTF-16 code units, as a number.
#[must_use]
pub fn utf16_len(s: &str) -> f64 {
    s.chars()
        .map(|c| if c.len_utf16() == 2 { 2.0 } else { 1.0 })
        .sum()
}

/// `s.slice(0, -1)`, by whole characters. JavaScript cuts one UTF-16 unit and can leave half of a surrogate pair;
/// a Rust string cannot hold that, so an astral character goes whole (the only case where the two differ).
#[must_use]
pub fn drop_last(s: &str) -> &str {
    s.char_indices()
        .next_back()
        .and_then(|(i, _)| s.get(..i))
        .unwrap_or("")
}

/// `\s` of a JavaScript regular expression (ECMA-262 WhiteSpace and LineTerminator). Differs from
/// `char::is_whitespace`: U+FEFF is in, U+0085 is out.
#[must_use]
pub fn is_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

/// `String(t).split(/\s+/)`: a leading or trailing run of spaces gives an empty first or last word, and the empty
/// string gives one empty word (`str::split_whitespace` drops all of these).
#[must_use]
pub fn split_spaces(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut in_run = false;
    for (i, c) in s.char_indices() {
        if is_space(c) {
            if !in_run {
                out.push(s.get(start..i).unwrap_or(""));
                in_run = true;
            }
        } else if in_run {
            start = i;
            in_run = false;
        }
    }
    out.push(if in_run {
        ""
    } else {
        s.get(start..).unwrap_or("")
    });
    out
}

/// `s.replace(/[\s,;:·]+$/, '')`, as `fit` uses it.
#[must_use]
pub fn trim_fit_tail(s: &str) -> &str {
    s.trim_end_matches(|c: char| is_space(c) || matches!(c, ',' | ';' | ':' | '·'))
}

/// A count or index as a JavaScript number (`arr.length`, a column index). Exact below 2^32, which every count of
/// the picture is; larger values saturate rather than wrap.
#[must_use]
pub fn num(i: usize) -> f64 {
    u32::try_from(i).map_or_else(|_| f64::from(u32::MAX), f64::from)
}

/// A non-negative whole JavaScript number as an index (`occ[c]`, `cols[n.col]`); `None` for `NaN`, negatives and
/// fractions, which draw.js would read as `undefined`.
#[must_use]
pub fn index(x: f64) -> Option<usize> {
    if x.is_nan() || x < 0.0 || !feq(x.fract(), 0.0) || x > f64::from(u32::MAX) {
        return None;
    }
    // A whole number below 2^32 prints exactly; parsing it back avoids an `as` cast (FM-04.grep).
    format!("{x:.0}").parse::<usize>().ok()
}

/// A total order for numeric sort keys: `NaN` last, ties equal (Rust's `sort_by` is stable, as is `Array.sort`).
#[must_use]
pub fn cmp_num(a: f64, b: f64) -> Ordering {
    match (a.is_nan(), b.is_nan()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => a.partial_cmp(&b).unwrap_or(Ordering::Equal),
    }
}

/// `a < b ? -1 : 1` on strings, as `draw.js` sorts names: compares UTF-16 code units, never says equal.
#[must_use]
pub fn cmp_str_lt(a: &str, b: &str) -> Ordering {
    if a.encode_utf16().lt(b.encode_utf16()) {
        Ordering::Less
    } else {
        Ordering::Greater
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_goes_half_toward_plus_infinity() {
        assert!(feq(round(2.5), 3.0) && feq(round(-2.5), -2.0) && feq(round(-0.5), 0.0));
    }

    #[test]
    fn r1_rounds_negative_halves_up() {
        assert!(feq(r1(-1.25), -1.2));
    }

    #[test]
    fn max_and_min_keep_nan() {
        assert!(max(1.0, f64::NAN).is_nan() && min(f64::NAN, 1.0).is_nan());
    }

    #[test]
    fn max_of_none_is_minus_infinity() {
        assert!(max_of(&[]).is_infinite() && max_of(&[]).is_sign_negative());
    }

    #[test]
    fn max_prefers_plus_zero() {
        assert!(!max(-0.0, 0.0).is_sign_negative() && min(0.0, -0.0).is_sign_negative());
    }

    #[test]
    fn utf16_len_counts_astral_as_two() {
        assert!(feq(utf16_len("a·😀"), 4.0));
    }

    #[test]
    fn split_spaces_keeps_empty_ends_as_javascript() {
        assert_eq!(split_spaces(" a  b "), vec!["", "a", "b", ""]);
    }

    #[test]
    fn split_spaces_of_empty_is_one_empty_word() {
        assert_eq!(split_spaces(""), vec![""]);
    }

    #[test]
    fn trim_fit_tail_drops_spaces_and_separators() {
        assert_eq!(trim_fit_tail("ab, ·"), "ab");
    }

    #[test]
    fn drop_last_drops_one_character() {
        assert_eq!(drop_last("añ"), "a");
    }

    #[test]
    fn cmp_str_lt_never_says_equal() {
        assert_eq!(cmp_str_lt("a", "a"), Ordering::Greater);
    }
}
