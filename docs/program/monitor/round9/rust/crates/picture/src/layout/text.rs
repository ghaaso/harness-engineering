//! Text: the measure, `fit` (cut with an ellipsis), `wrap` (words into at most n lines), and the time words `dur`, `hm`
//! and `dayName`. Wrapping of text lives here; wrapping of the hooks into rows lives in `wall`.
//!
//! The measure is a trait because the Wasm build cannot call the canvas once per string (FM-15: at most 3 boundary
//! calls a frame); the glue gives it a width table. Tests and the oracle use [`ApproxMeasure`], the measure of
//! `tool/src/build.mjs`'s smoke test and `migration/checks/layouts.mjs`.

use super::input::Day;
use super::js;

/// A font of the picture: `weight size "Segoe UI", system-ui, sans-serif` (`F` of draw.js).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Font {
    pub size: f64,
    /// 400 when draw.js passes none.
    pub weight: f64,
}

impl Font {
    /// `F(size, weight)`.
    #[must_use]
    pub fn new(size: f64, weight: f64) -> Self {
        Self { size, weight }
    }

    /// The CSS font string `F` gives the canvas.
    #[must_use]
    pub fn css(&self) -> String {
        format!(
            "{} {}px \"Segoe UI\", system-ui, sans-serif",
            self.weight, self.size
        )
    }
}

/// `measureText(text, font)`: the width of a string in pixels.
pub trait MeasureText {
    /// Width of `text` in `font`.
    fn width(&self, text: &str, font: Font) -> f64;
}

/// `(t, font) => t.length * size * (weight >= 600 ? 0.56 : 0.52)`, the node measure of the frozen layouts.
#[derive(Debug, Clone, Copy, Default)]
pub struct ApproxMeasure;

impl MeasureText for ApproxMeasure {
    fn width(&self, text: &str, font: Font) -> f64 {
        js::utf16_len(text) * font.size * if font.weight >= 600.0 { 0.56 } else { 0.52 }
    }
}

/// `tw(t, size, weight)`.
#[must_use]
pub fn tw(m: &dyn MeasureText, t: &str, size: f64, weight: f64) -> f64 {
    let weight = if js::truthy(weight) { weight } else { 400.0 };
    m.width(t, Font::new(size, weight))
}

/// `fit(t, size, weight, maxW)`: the text, or its longest head that fits with `…` (separators trimmed).
#[must_use]
pub fn fit(m: &dyn MeasureText, t: &str, size: f64, weight: f64, max_w: f64) -> String {
    if tw(m, t, size, weight) <= max_w {
        return t.to_string();
    }
    let mut s = t;
    while js::utf16_len(s) > 1.0 && tw(m, &format!("{s}…"), size, weight) > max_w {
        s = js::drop_last(s);
    }
    format!("{}…", js::trim_fit_tail(s))
}

/// `wrap(t, size, weight, maxW, maxLines)`: words into lines no wider than `maxW`; the last allowed line is `fit`.
#[must_use]
pub fn wrap(
    m: &dyn MeasureText,
    t: &str,
    size: f64,
    weight: f64,
    max_w: f64,
    max_lines: f64,
) -> Vec<String> {
    let words = js::split_spaces(t);
    let mut lines: Vec<String> = Vec::new();
    let mut i = 0_usize;
    while i < words.len() {
        if js::feq(js::num(lines.len()), max_lines - 1.0) {
            let rest = words.get(i..).unwrap_or(&[]).join(" ");
            lines.push(fit(m, &rest, size, weight, max_w));
            break;
        }
        let mut cur = words.get(i).copied().unwrap_or("").to_string();
        i = i.saturating_add(1);
        while let Some(next) = words.get(i) {
            if tw(m, &format!("{cur} {next}"), size, weight) > max_w {
                break;
            }
            cur.push(' ');
            cur.push_str(next);
            i = i.saturating_add(1);
        }
        lines.push(cur);
    }
    lines
}

/// `dur(m)`: `12 min`, `1 h`, `2 h 05 min` (at least one minute, `Math.round`).
#[must_use]
pub fn dur(minutes: f64) -> String {
    let m = js::max(1.0, js::round(minutes));
    if m < 60.0 {
        return format!("{m} min");
    }
    let h = (m / 60.0).floor();
    let r = m % 60.0;
    if js::truthy(r) {
        let pad = if r < 10.0 { "0" } else { "" };
        format!("{h} h {pad}{r} min")
    } else {
        format!("{h} h")
    }
}

/// `D.hm(m)`: `HH:MM` within the day of minute `m`.
#[must_use]
pub fn hm(day: &Day, minute: f64) -> String {
    let m = js::round(minute);
    let d = (m / day.wk_day).floor();
    let r = m - d * day.wk_day;
    let two = |v: f64| -> String {
        let s = format!("0{v}");
        let mut last: Vec<char> = s.chars().rev().take(2).collect();
        last.reverse();
        last.into_iter().collect()
    };
    format!("{}:{}", two((r / 60.0).floor()), two(r % 60.0))
}

/// `D.dayName(m)`: for example `Tue 24 Nov`.
#[must_use]
pub fn day_name(day: &Day, minute: f64) -> String {
    let d = (minute / day.wk_day).floor();
    js::index(d)
        .and_then(|i| day.day_names.get(i))
        .cloned()
        .unwrap_or_else(|| "undefined undefined Nov".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day() -> Day {
        Day {
            wk_day: 1440.0,
            day_names: vec!["Wed 18 Nov".into(), "Thu 19 Nov".into()],
            ..Day::default()
        }
    }

    #[test]
    fn fit_keeps_text_that_fits() {
        assert_eq!(fit(&ApproxMeasure, "abc", 10.0, 400.0, 100.0), "abc");
    }

    #[test]
    fn fit_cuts_with_an_ellipsis() {
        assert_eq!(
            fit(&ApproxMeasure, "abcdefghij", 10.0, 400.0, 26.0),
            "abcd…"
        );
    }

    #[test]
    fn fit_trims_separators_before_the_ellipsis() {
        assert_eq!(
            fit(&ApproxMeasure, "ab, cdefghij", 10.0, 400.0, 31.0),
            "ab…"
        );
    }

    #[test]
    fn wrap_breaks_between_words() {
        let got = wrap(&ApproxMeasure, "aa bb cc dd", 10.0, 400.0, 30.0, 5.0);
        assert_eq!(got, vec!["aa bb", "cc dd"]);
    }

    #[test]
    fn wrap_fits_the_last_allowed_line() {
        let got = wrap(&ApproxMeasure, "aa bb cc dd ee", 10.0, 400.0, 30.0, 2.0);
        assert_eq!(got, vec!["aa bb", "cc d…"]);
    }

    #[test]
    fn wrap_of_empty_gives_one_empty_line() {
        assert_eq!(wrap(&ApproxMeasure, "", 10.0, 400.0, 30.0, 2.0), vec![""]);
    }

    #[test]
    fn dur_words() {
        assert_eq!(dur(0.2), "1 min");
        assert_eq!(dur(12.0), "12 min");
        assert_eq!(dur(60.0), "1 h");
        assert_eq!(dur(125.0), "2 h 05 min");
        assert_eq!(dur(130.0), "2 h 10 min");
    }

    #[test]
    fn hm_is_the_time_in_the_day() {
        assert_eq!(hm(&day(), 1440.0 + 9.0 * 60.0 + 5.0), "09:05");
        assert_eq!(hm(&day(), 0.0), "00:00");
    }

    #[test]
    fn day_name_reads_the_table() {
        assert_eq!(day_name(&day(), 1500.0), "Thu 19 Nov");
        assert_eq!(day_name(&day(), 99999.0), "undefined undefined Nov");
    }
}
