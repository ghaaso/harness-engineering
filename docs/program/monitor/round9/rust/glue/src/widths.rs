//! The page's text measure: the real widths of the font, as today's tool lays the picture out with (the canvas's
//! `measureText`).
//!
//! The picture cannot ask the page once per string (FM-15), so the page reads the font's widths once when it loads (see
//! `fontTable` in `js/glue.js`, from SVG text): for each weight the advance of every character it lists and the kerning
//! of every pair of printable ASCII characters that has one, all at a reference size. Text width is linear in the size,
//! so a string's width at any size is the sum of its advances and pair kernings, scaled. Without this table the picture used
//! [`ApproxMeasure`], whose widths run 10 to 25 % over Segoe UI's: rows of helpers and parts wrapped sooner, a helper and
//! a part dropped off the row (C-021) and the picture grew taller than the stage (C-027). The checks' frozen layouts
//! still use [`ApproxMeasure`]: a module given no table measures as before.

use std::collections::HashMap;

use picture::layout::text::{ApproxMeasure, Font, MeasureText};
use serde_json::Value;

/// One weight's table at the reference size.
#[derive(Debug, Clone, Default)]
struct Weight {
    weight: f64,
    advance: HashMap<char, f64>,
    kern: HashMap<(char, char), f64>,
}

/// The measured font: one table a weight, at `size` px.
#[derive(Debug, Clone, Default)]
pub struct Widths {
    size: f64,
    weights: Vec<Weight>,
}

impl Widths {
    /// Reads the table the page sends: `{ size, fonts: [{ weight, chars, w: [..], kern: { "AV": -1.2, .. } }] }`.
    ///
    /// # Errors
    /// A message when the text is not such a table.
    pub fn parse(text: &str) -> Result<Self, String> {
        let v: Value = serde_json::from_str(text).map_err(|e| format!("widths: {e}"))?;
        let size = v
            .get("size")
            .and_then(Value::as_f64)
            .filter(|s| s.is_finite() && *s > 0.0)
            .ok_or("widths: no reference size")?;
        let mut weights = Vec::new();
        for f in v
            .get("fonts")
            .and_then(Value::as_array)
            .ok_or("widths: no fonts")?
        {
            let weight = f
                .get("weight")
                .and_then(Value::as_f64)
                .ok_or("widths: a font without a weight")?;
            let chars: Vec<char> = f
                .get("chars")
                .and_then(Value::as_str)
                .unwrap_or("")
                .chars()
                .collect();
            let w = f
                .get("w")
                .and_then(Value::as_array)
                .ok_or("widths: a font without widths")?;
            if w.len() != chars.len() {
                return Err(format!(
                    "widths: {} characters but {} widths",
                    chars.len(),
                    w.len()
                ));
            }
            let advance = chars
                .iter()
                .zip(w)
                .filter_map(|(c, x)| x.as_f64().filter(|x| x.is_finite()).map(|x| (*c, x)))
                .collect();
            let mut kern = HashMap::new();
            if let Some(k) = f.get("kern").and_then(Value::as_object) {
                for (pair, x) in k {
                    let mut it = pair.chars();
                    if let (Some(a), Some(b), None, Some(x)) =
                        (it.next(), it.next(), it.next(), x.as_f64())
                    {
                        kern.insert((a, b), x);
                    }
                }
            }
            weights.push(Weight {
                weight,
                advance,
                kern,
            });
        }
        if weights.is_empty() {
            return Err("widths: no fonts".to_owned());
        }
        Ok(Self { size, weights })
    }
}

impl MeasureText for Widths {
    fn width(&self, text: &str, font: Font) -> f64 {
        // the table of the nearest weight (the picture uses 400, 600 and 700; the page measures those)
        let Some(t) = self.weights.iter().min_by(|a, b| {
            (a.weight - font.weight)
                .abs()
                .total_cmp(&(b.weight - font.weight).abs())
        }) else {
            return ApproxMeasure.width(text, font);
        };
        let scale = font.size / self.size;
        let mut sum = 0.0;
        let mut prev: Option<char> = None;
        for c in text.chars() {
            sum += match t.advance.get(&c) {
                Some(a) => a * scale,
                // a character the page did not measure: the approximate measure of that one character
                None => ApproxMeasure.width(c.encode_utf8(&mut [0; 4]), font),
            };
            if let Some(p) = prev {
                sum += t.kern.get(&(p, c)).copied().unwrap_or(0.0) * scale;
            }
            prev = Some(c);
        }
        sum
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_advances_and_kerning_scaled_to_the_size() -> Result<(), String> {
        let w = Widths::parse(
            r#"{"size":100,"fonts":[{"weight":400,"chars":"AV","w":[60,58],"kern":{"AV":-10}},{"weight":700,"chars":"AV","w":[70,68]}]}"#,
        )?;
        let f = |s, wt| w.width("AV", Font::new(s, wt));
        assert!((f(10.0, 400.0) - 10.8).abs() < 1e-9);
        assert!(
            (f(10.0, 600.0) - 13.8).abs() < 1e-9,
            "600 takes the nearest table, 700"
        );
        // a character not in the table: the approximate measure of one character
        assert!((w.width("é", Font::new(10.0, 400.0)) - 5.2).abs() < 1e-9);
        Ok(())
    }

    #[test]
    fn refuses_a_table_whose_lengths_differ() {
        assert!(
            Widths::parse(r#"{"size":100,"fonts":[{"weight":400,"chars":"AB","w":[1]}]}"#).is_err()
        );
        assert!(Widths::parse(r#"{"size":100,"fonts":[]}"#).is_err());
    }
}
