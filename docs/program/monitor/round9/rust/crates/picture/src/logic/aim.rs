//! The wheel rule and the dragged box (`app.js`: `aim`, `boxPick`). Distances are in the picture's own units. Further
//! than [`NEAR`] from every session the cursor is at none; between two: outside both, on opposite sides of it (more than
//! 120 degrees apart) and neither further than [`REACH`]. A box takes the sessions it covers; with none but hooks, the
//! sessions marked on those hooks now. A remembered session is never used.
//!
//! Unit `l2-logic-aim`; oracle `oracle/aim.json` (points and boxes are given in picture units, as `picPt` made them).

use serde::Serialize;

use crate::layout::hits::HitBox;

/// The gap the layout leaves between two cards.
pub const NEAR: f64 = 26.0;
/// Two gaps: the furthest a session may be for "between two".
pub const REACH: f64 = 52.0;
/// A press becomes a drag after this many px.
pub const DRAG_START_PX: f64 = 6.0;

/// What a dragged box covers (`boxPick`): the sessions' tags, the ids of the session boxes it covers, and the line the box
/// shows while dragged ("3 sessions: BR1, HAP, UX", "2 hooks · ...", "no session in the box").
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct BoxPick {
    pub tags: Vec<String>,
    pub ids: Vec<String>,
    pub label: String,
}

/// `aim`: the tags at the point `p`: one, two (between two), or none.
#[must_use]
pub fn aim(_p: [f64; 2], _boxes: &[HitBox]) -> Vec<String> {
    Vec::new()
}

/// `boxPick`: the box from corner `a` to corner `b` (top left, bottom right, picture units).
#[must_use]
pub fn box_pick(_a: [f64; 2], _b: [f64; 2], _boxes: &[HitBox]) -> BoxPick {
    BoxPick::default()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::layout::hits::{BoxKind, HitBox};
    use crate::logic::camera::tests::bounds;
    use crate::logic::testing::{oracle, same};
    use serde_json::{Value, json};

    const ORACLE: &str = include_str!("oracle/aim.json");

    /// The hit boxes of an oracle file (`R.boxes`: k "s" or "h", tag, id, tags, x0..y1).
    pub(crate) fn boxes(v: Option<&Value>) -> Vec<HitBox> {
        let s = |b: &Value, k: &str| b.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        v.and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|b| HitBox {
                        kind: if b.get("k").and_then(Value::as_str) == Some("s") { BoxKind::Session } else { BoxKind::Hook },
                        id: s(b, "id"),
                        tag: s(b, "tag"),
                        tags: b.get("tags").and_then(Value::as_array).map(|t| t.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default(),
                        at: bounds(Some(b)),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn pt(v: Option<&Value>) -> [f64; 2] {
        let a = v.and_then(Value::as_array);
        let f = |i: usize| a.and_then(|a| a.get(i)).and_then(Value::as_f64).unwrap_or_default();
        [f(0), f(1)]
    }

    #[test]
    fn aim_and_box_match_the_page() -> Result<(), String> {
        let o = oracle(ORACLE)?;
        for st in o.get("states").and_then(Value::as_array).ok_or("no states")? {
            let start = st.get("start").and_then(Value::as_str).unwrap_or_default();
            let bx = boxes(st.get("boxes"));
            for (i, a) in st.get("aims").and_then(Value::as_array).ok_or("no aims")?.iter().enumerate() {
                same(&format!("aim {start} {i}"), &json!(aim(pt(a.get("p")), &bx)), a.get("tags"))?;
            }
            for (i, p) in st.get("picks").and_then(Value::as_array).ok_or("no picks")?.iter().enumerate() {
                same(&format!("boxPick {start} {i}"), &json!(box_pick(pt(p.get("a")), pt(p.get("b")), &bx)), p.get("pick"))?;
            }
        }
        Ok(())
    }
}
