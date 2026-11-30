//! The wheel rule and the dragged box (`app.js`: `aim`, `boxPick`). Distances are in the picture's own units. Further
//! than [`NEAR`] from every session the cursor is at none; between two: outside both, on opposite sides of it (more than
//! 120 degrees apart) and neither further than [`REACH`]. A box takes the sessions it covers; with none but hooks, the
//! sessions marked on those hooks now. A remembered session is never used.
//!
//! Unit `l2-logic-aim`; oracle `oracle/aim.json` (points and boxes are given in picture units, as `picPt` made them).

use serde::Serialize;

use crate::layout::hits::{BoxKind, HitBox};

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

/// One session box seen from the cursor: its tag, the vector to its nearest point, and that distance.
struct Near<'a> {
    tag: &'a str,
    nx: f64,
    ny: f64,
    d: f64,
}

/// `clamp(v, lo, hi)` of the page: `Math.min(hi, Math.max(lo, v))`.
fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    hi.min(lo.max(v))
}

/// `aim`: the tags at the point `p`: one, two (between two), or none.
#[must_use]
pub fn aim(p: [f64; 2], boxes: &[HitBox]) -> Vec<String> {
    let mut a: Vec<Near<'_>> = boxes
        .iter()
        .filter(|b| b.kind == BoxKind::Session)
        .map(|b| {
            let nx = clamp(p[0], b.at.x0, b.at.x1) - p[0];
            let ny = clamp(p[1], b.at.y0, b.at.y1) - p[1];
            Near {
                tag: &b.tag,
                nx,
                ny,
                d: nx.hypot(ny),
            }
        })
        .collect();
    a.sort_by(|x, y| x.d.total_cmp(&y.d));
    let Some(first) = a.first() else {
        return Vec::new();
    };
    if first.d > REACH {
        return Vec::new();
    }
    if first.d <= 0.0 {
        return vec![first.tag.to_owned()];
    }
    if let Some(second) = a.get(1)
        && second.d <= REACH
        && first.nx * second.nx + first.ny * second.ny < -0.5 * first.d * second.d
    {
        return vec![first.tag.to_owned(), second.tag.to_owned()];
    }
    if first.d <= NEAR {
        vec![first.tag.to_owned()]
    } else {
        Vec::new()
    }
}

/// `boxPick`: the box from corner `a` to corner `b` (top left, bottom right, picture units).
#[must_use]
pub fn box_pick(a: [f64; 2], b: [f64; 2], boxes: &[HitBox]) -> BoxPick {
    let hit: Vec<&HitBox> = boxes
        .iter()
        .filter(|q| q.at.x0 < b[0] && q.at.x1 > a[0] && q.at.y0 < b[1] && q.at.y1 > a[1])
        .collect();
    let ss: Vec<&HitBox> = hit
        .iter()
        .copied()
        .filter(|q| q.kind == BoxKind::Session)
        .collect();
    let hs: Vec<&HitBox> = hit
        .iter()
        .copied()
        .filter(|q| q.kind == BoxKind::Hook)
        .collect();
    let mut tags: Vec<String> = ss.iter().map(|q| q.tag.clone()).collect();
    let mut via = String::new();
    if tags.is_empty() && !hs.is_empty() {
        for h in &hs {
            for t in &h.tags {
                if !tags.contains(t) {
                    tags.push(t.clone());
                }
            }
        }
        via = format!(
            "{} {}",
            hs.len(),
            if hs.len() == 1 { "hook" } else { "hooks" }
        );
    }
    let n = tags.len();
    let label = if n > 0 {
        let head = if via.is_empty() {
            String::new()
        } else {
            format!("{via} · ")
        };
        let more = if n > 6 {
            format!(" and {} more", n.saturating_sub(6))
        } else {
            String::new()
        };
        let shown = tags
            .iter()
            .take(6)
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "{head}{n} {}{shown}{more}",
            if n == 1 { "session: " } else { "sessions: " }
        )
    } else if via.is_empty() {
        "no session in the box".to_owned()
    } else {
        format!("{via}, no session on them now")
    };
    BoxPick {
        tags,
        ids: ss.iter().map(|q| q.id.clone()).collect(),
        label,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::logic::camera::tests::bounds;
    use crate::logic::testing::{oracle, same};
    use serde_json::{Value, json};

    const ORACLE: &str = include_str!("oracle/aim.json");

    /// The hit boxes of an oracle file (`R.boxes`: k "s" or "h", tag, id, tags, x0..y1).
    pub(crate) fn boxes(v: Option<&Value>) -> Vec<HitBox> {
        let s = |b: &Value, k: &str| {
            b.get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        v.and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|b| HitBox {
                        kind: if b.get("k").and_then(Value::as_str) == Some("s") {
                            BoxKind::Session
                        } else {
                            BoxKind::Hook
                        },
                        id: s(b, "id"),
                        tag: s(b, "tag"),
                        tags: b
                            .get("tags")
                            .and_then(Value::as_array)
                            .map(|t| {
                                t.iter()
                                    .filter_map(Value::as_str)
                                    .map(str::to_owned)
                                    .collect()
                            })
                            .unwrap_or_default(),
                        at: bounds(Some(b)),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn pt(v: Option<&Value>) -> [f64; 2] {
        let a = v.and_then(Value::as_array);
        let f = |i: usize| {
            a.and_then(|a| a.get(i))
                .and_then(Value::as_f64)
                .unwrap_or_default()
        };
        [f(0), f(1)]
    }

    #[test]
    fn aim_and_box_match_the_page() -> Result<(), String> {
        let o = oracle(ORACLE)?;
        for st in o
            .get("states")
            .and_then(Value::as_array)
            .ok_or("no states")?
        {
            let start = st.get("start").and_then(Value::as_str).unwrap_or_default();
            let bx = boxes(st.get("boxes"));
            for (i, a) in st
                .get("aims")
                .and_then(Value::as_array)
                .ok_or("no aims")?
                .iter()
                .enumerate()
            {
                same(
                    &format!("aim {start} {i}"),
                    &json!(aim(pt(a.get("p")), &bx)),
                    a.get("tags"),
                )?;
            }
            for (i, p) in st
                .get("picks")
                .and_then(Value::as_array)
                .ok_or("no picks")?
                .iter()
                .enumerate()
            {
                same(
                    &format!("boxPick {start} {i}"),
                    &json!(box_pick(pt(p.get("a")), pt(p.get("b")), &bx)),
                    p.get("pick"),
                )?;
            }
        }
        Ok(())
    }
}
