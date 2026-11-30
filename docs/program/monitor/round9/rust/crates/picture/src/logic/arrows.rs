//! The arrows of one frame (`app.js`: `drawArrows`, `pathFor`, `bez`, `ease`, `mark`'s choice, `foldIn`, `clearAt`): each
//! flight flies for [`TRAVEL_MS`] of wall time along a curve from its session to its hook (or file), lands, holds for
//! [`HOLD_MS`] and fades for [`FADE_MS`]. On each hook the two calls that matter most get a result label (failed, then
//! refused, then let through, newest first); a label keeps its place while that stays clear; the rest go into a count on
//! the hook. A hook he jumped to gets a ring. Labels are placed with the layout's text width (`measure`).
//!
//! Unit `l2-logic-arrows` (needs `l2-logic-calls`); oracle `oracle/arrows.json`. The output goes into the draw list's top
//! layers; the JavaScript walker writes the numbers as today (`toFixed(1)` for the arrow points).

use std::collections::BTreeMap;

use crate::layout::hits::{Anchors, Bounds, HitBox};
use crate::logic::calls::{CallResult, Schedule};

pub const TRAVEL_MS: f64 = 900.0;
pub const HOLD_MS: f64 = 1700.0;
pub const FADE_MS: f64 = 500.0;
/// Points on one Bezier curve, 0 to 30 (`bez`).
pub const BEZ_STEPS: u32 = 30;

/// The polyline an arrow follows, with the running length at each point (`{ pts, len, total }`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Path {
    pub pts: Vec<[f64; 2]>,
    pub len: Vec<f64>,
    pub total: f64,
}

/// One arrow drawn this frame (`<polyline>`, its head and its start dot).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Arrow {
    pub id: String,
    pub points: Vec<[f64; 2]>,
    pub color: &'static str,
    pub width: f64,
    pub tip: [f64; 2],
    /// Degrees.
    pub angle: f64,
    pub dot: [f64; 2],
    pub opacity: f64,
}

/// A rectangle drawn on the top layer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub rx: f64,
    pub fill: &'static str,
    pub stroke: &'static str,
    pub stroke_width: f64,
}

/// One thing on the top layer: a ring round a landed call's target, with its label when it got a place; a count on a
/// hook (`fold|<part>|<result>`); the flash ring.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Top {
    pub id: String,
    pub rects: Vec<Rect>,
    /// The label's or the count's text ("BR2 refused", "+3").
    pub text: Option<String>,
    pub result: Option<CallResult>,
    pub opacity: f64,
}

/// One frame's arrows and top layer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ArrowFrame {
    pub arrows: Vec<Arrow>,
    pub tops: Vec<Top>,
}

/// What one frame needs (the picture on show is `anchors`, `boxes`, `keep`, `bb`, laid out as `version`).
pub struct ArrowInput<'a> {
    pub m: f64,
    pub level: u8,
    pub rate: f64,
    pub version: u64,
    pub schedule: &'a Schedule,
    pub anchors: &'a Anchors,
    pub boxes: &'a [HitBox],
    pub keep: &'a [Bounds],
    pub bb: &'a Bounds,
    /// The hook to ring and the ms left of its ring.
    pub flash: Option<(&'a str, f64)>,
    /// Text width: text, size in px, weight.
    pub measure: &'a dyn Fn(&str, f64, f64) -> f64,
}

/// What the arrows keep between frames: each flight's path for the picture's version (`f._p`, `f._v`) and the place its
/// label took (`f._ci`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Arrows {
    pub paths: BTreeMap<String, (u64, Path)>,
    pub places: BTreeMap<String, u8>,
}

/// `ease(p)`: smoothstep.
#[must_use]
pub fn ease(_p: f64) -> f64 {
    0.0
}

/// `bez`: 31 points of the cubic curve appended to `out`.
pub fn bez(_p0: [f64; 2], _p1: [f64; 2], _p2: [f64; 2], _p3: [f64; 2], _out: &mut Vec<[f64; 2]>) {}

/// `pathFor(src, dst)` to a hook (`gx` absent) or to a file (`gx`, `top`).
#[must_use]
pub fn path_for(_src: &crate::layout::hits::SessAnchor, _dst_x: f64, _dst_y: f64, _file: Option<(f64, f64)>) -> Path {
    Path::default()
}

impl Arrows {
    /// `drawArrows()` for one frame.
    pub fn frame(&mut self, _input: &ArrowInput<'_>) -> ArrowFrame {
        ArrowFrame::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::hits::{FileAnchor, HookAnchor, SessAnchor};
    use crate::logic::aim::tests::boxes;
    use crate::logic::calls::tests::fixture;
    use crate::logic::camera::tests::bounds;
    use crate::logic::testing::{oracle, same};
    use serde_json::{Value, json};

    const ORACLE: &str = include_str!("oracle/arrows.json");

    fn anchors(v: Option<&Value>) -> Anchors {
        let f = |a: &Value, k: &str| a.get(k).and_then(Value::as_f64).unwrap_or_default();
        let each = |k: &str| v.and_then(|a| a.get(k)).and_then(Value::as_object).cloned().unwrap_or_default();
        let pre = |a: &Value| {
            let p = a.get("pre").and_then(Value::as_array)?;
            let pt = |i: usize| -> Option<[f64; 2]> { let q = p.get(i)?.as_array()?; Some([q.first()?.as_f64()?, q.get(1)?.as_f64()?]) };
            Some([pt(0)?, pt(1)?])
        };
        Anchors {
            sess: each("sess").iter().map(|(k, a)| (k.clone(), SessAnchor { x: f(a, "x"), y: f(a, "y"), ya: f(a, "ya"), pre: pre(a), tag: a.get("tag").and_then(Value::as_str).unwrap_or_default().to_owned() })).collect(),
            hook: each("hook").iter().map(|(k, a)| (k.clone(), HookAnchor { x: f(a, "x"), y: f(a, "y"), x0: f(a, "x0"), w: f(a, "w"), h: f(a, "h") })).collect(),
            file: each("file").iter().map(|(k, a)| (k.clone(), FileAnchor { x: f(a, "x"), y: f(a, "y"), gx: f(a, "gx"), top: f(a, "top"), x0: f(a, "x0"), y0: f(a, "y0"), w: f(a, "w"), h: f(a, "h") })).collect(),
        }
    }

    /// The oracle's point string ("x,y x,y ...") against the arrow's points: equal in count, each within `toFixed(1)`.
    fn points_close(got: &[[f64; 2]], want: &str) -> bool {
        let w: Vec<f64> = want.split([' ', ',']).filter_map(|t| t.parse().ok()).collect();
        w.len() == got.len().saturating_mul(2) && got.iter().flatten().zip(&w).all(|(a, b)| (a - b).abs() <= 0.050_001)
    }

    #[test]
    fn frames_match_the_page() -> Result<(), String> {
        let o = oracle(ORACLE)?;
        let measure = |t: &str, size: f64, weight: f64| crate::layout::js::utf16_len(t) * size * if weight >= 600.0 { 0.56 } else { 0.52 };
        for st in o.get("states").and_then(Value::as_array).ok_or("no states")? {
            let start = st.get("start").and_then(Value::as_str).unwrap_or_default();
            let level = st.get("level").and_then(Value::as_u64).and_then(|l| u8::try_from(l).ok()).unwrap_or_default();
            let (_, calls, _) = fixture(st.get("speed").and_then(Value::as_f64).unwrap_or(10.0))?;
            let (an, bx, bb) = (anchors(st.get("anchors")), boxes(st.get("boxes")), bounds(st.get("bb")));
            let keep: Vec<Bounds> = st.get("keep").and_then(Value::as_array).map(|a| a.iter().map(|b| bounds(Some(b))).collect()).unwrap_or_default();
            let mut arrows = Arrows::default();
            for (i, fr) in st.get("frames").and_then(Value::as_array).ok_or("no frames")?.iter().enumerate() {
                let flash_id = fr.pointer("/flash/id").and_then(Value::as_str).map(str::to_owned);
                let input = ArrowInput {
                    m: fr.get("m").and_then(Value::as_f64).unwrap_or_default(),
                    level,
                    rate: st.get("rate").and_then(Value::as_f64).unwrap_or_default(),
                    version: 1,
                    schedule: if level == 3 { &calls.sch_file } else { &calls.sch_hook },
                    anchors: &an,
                    boxes: &bx,
                    keep: &keep,
                    bb: &bb,
                    flash: flash_id.as_deref().map(|id| (id, 300.0)),
                    measure: &measure,
                };
                let got = arrows.frame(&input);
                let want_arrows = fr.get("arrows").and_then(Value::as_array).cloned().unwrap_or_default();
                let ids = |a: &[Arrow]| json!(a.iter().map(|x| json!([x.id, x.color, x.width, x.opacity])).collect::<Vec<_>>());
                let want_ids = json!(want_arrows.iter().map(|x| json!([x.get("id"), x.get("stroke"), x.get("width"), x.get("opacity")])).collect::<Vec<_>>());
                same(&format!("{start} frame {i} arrows"), &ids(&got.arrows), Some(&want_ids))?;
                for (a, w) in got.arrows.iter().zip(&want_arrows) {
                    if !points_close(&a.points, w.get("points").and_then(Value::as_str).unwrap_or_default()) {
                        return Err(format!("{start} frame {i}: the points of {} differ", a.id));
                    }
                }
                let tops = json!(got.tops.iter().map(|t| json!([t.id, t.opacity, t.text])).collect::<Vec<_>>());
                let want_tops = json!(fr.get("tops").and_then(Value::as_array).map(|a| a.iter().map(|t| json!([t.get("id"), t.get("opacity"), t.get("text")])).collect::<Vec<_>>()));
                same(&format!("{start} frame {i} tops"), &tops, Some(&want_tops))?;
            }
        }
        Ok(())
    }
}
