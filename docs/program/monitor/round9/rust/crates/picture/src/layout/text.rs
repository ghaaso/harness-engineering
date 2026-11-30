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
pub fn tw(_m: &dyn MeasureText, _t: &str, _size: f64, _weight: f64) -> f64 {
    0.0
}

/// `fit(t, size, weight, maxW)`: the text, or its longest head that fits with `…` (separators trimmed).
#[must_use]
pub fn fit(_m: &dyn MeasureText, _t: &str, _size: f64, _weight: f64, _max_w: f64) -> String {
    String::new()
}

/// `wrap(t, size, weight, maxW, maxLines)`: words into lines no wider than `maxW`; the last allowed line is `fit`.
#[must_use]
pub fn wrap(
    _m: &dyn MeasureText,
    _t: &str,
    _size: f64,
    _weight: f64,
    _max_w: f64,
    _max_lines: f64,
) -> Vec<String> {
    Vec::new()
}

/// `dur(m)`: `12 min`, `1 h`, `2 h 05 min` (at least one minute, `Math.round`).
#[must_use]
pub fn dur(_minutes: f64) -> String {
    String::new()
}

/// `D.hm(m)`: `HH:MM` within the day of minute `m`.
#[must_use]
pub fn hm(_day: &Day, _minute: f64) -> String {
    String::new()
}

/// `D.dayName(m)`: for example `Tue 24 Nov`.
#[must_use]
pub fn day_name(_day: &Day, _minute: f64) -> String {
    String::new()
}
