//! The arrows of one frame (`app.js`: `drawArrows`, `pathFor`, `bez`, `ease`, `mark`'s choice, `foldIn`, `clearAt`): each
//! flight flies for [`TRAVEL_MS`] of wall time along a curve from its session to its hook (or file), lands, holds for
//! [`HOLD_MS`] and fades for [`FADE_MS`]. On each hook the two calls that matter most get a result label (failed, then
//! refused, then let through, newest first); a label keeps its place while that stays clear; the rest go into a count on
//! the hook. A hook he jumped to gets a ring. Labels are placed with the layout's text width (`measure`).
//!
//! Unit `l2-logic-arrows` (needs `l2-logic-calls`); oracle `oracle/arrows.json`. The output goes into the draw list's top
//! layers; the JavaScript walker writes the numbers as today (`toFixed(1)` for the arrow points).

use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::layout::hits::{Anchors, Bounds, HitBox, SessAnchor};
use crate::layout::js;
use crate::logic::calls::{CallResult, Flight, Schedule};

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

const WHITE: &str = "#fff";
const NONE: &str = "none";
const INK: &str = "#18212d";

/// `COL[result]` (the flying colour is the one of `used`).
fn color(r: CallResult) -> &'static str {
    match r {
        CallResult::Passed => "#178f60",
        CallResult::Refused => "#c97a00",
        CallResult::Failed => "#d42a1c",
        CallResult::Used => "#3d4a5c",
    }
}

/// `WORD[result]`; the page has none for `used` and would print `undefined`.
fn word(r: CallResult) -> &'static str {
    match r {
        CallResult::Passed => "let through",
        CallResult::Refused => "refused",
        CallResult::Failed => "failed",
        CallResult::Used => "undefined",
    }
}

/// The result as the page writes it inside a key.
fn word_key(r: CallResult) -> &'static str {
    match r {
        CallResult::Passed => "passed",
        CallResult::Refused => "refused",
        CallResult::Failed => "failed",
        CallResult::Used => "used",
    }
}

/// `RANK[result]`: failed beats refused beats let through.
fn rank(r: CallResult) -> f64 {
    match r {
        CallResult::Passed => 1.0,
        CallResult::Refused => 2.0,
        CallResult::Failed => 3.0,
        CallResult::Used => 0.0,
    }
}

/// `clamp(v, a, b)` of the page: `Math.max(a, Math.min(b, v))`.
fn clamp(v: f64, a: f64, b: f64) -> f64 {
    js::max(a, js::min(b, v))
}

/// A comparator's number as an order (`NaN` counts as zero, as `Array.sort` reads it).
fn order(v: f64) -> Ordering {
    v.partial_cmp(&0.0).unwrap_or(Ordering::Equal)
}

/// `ease(p)`: smoothstep.
#[must_use]
pub fn ease(p: f64) -> f64 {
    p * p * (3.0 - 2.0 * p)
}

/// `bez`: 31 points of the cubic curve appended to `out`.
pub fn bez(p0: [f64; 2], p1: [f64; 2], p2: [f64; 2], p3: [f64; 2], out: &mut Vec<[f64; 2]>) {
    for i in 0..=BEZ_STEPS {
        let t = f64::from(i) / f64::from(BEZ_STEPS);
        let u = 1.0 - t;
        let at = |k: usize| {
            let c = |p: [f64; 2]| p.get(k).copied().unwrap_or_default();
            u * u * u * c(p0)
                + 3.0 * u * u * t * c(p1)
                + 3.0 * u * t * t * c(p2)
                + t * t * t * c(p3)
        };
        out.push([at(0), at(1)]);
    }
}

/// `pathFor(src, dst)` to a hook (`file` absent) or to a file (`file` is `gx`, `top`).
#[must_use]
pub fn path_for(src: &SessAnchor, dst_x: f64, dst_y: f64, file: Option<(f64, f64)>) -> Path {
    let mut pts: Vec<[f64; 2]> = src.pre.map_or_else(|| vec![[src.x, src.y]], |p| p.to_vec());
    if let Some((gx, top)) = file {
        let my = (src.ya + top) / 2.0;
        bez(
            [src.x, src.ya],
            [src.x, my + 26.0],
            [gx, my - 26.0],
            [gx, top],
            &mut pts,
        );
        pts.push([gx, dst_y]);
        pts.push([dst_x - 1.0, dst_y]);
    } else {
        let my = (src.ya + dst_y) / 2.0;
        bez(
            [src.x, src.ya],
            [src.x, my + 22.0],
            [dst_x, my - 22.0],
            [dst_x, dst_y - 3.0],
            &mut pts,
        );
    }
    let mut len = vec![0.0];
    let mut total = 0.0;
    for w in pts.windows(2) {
        if let [a, b] = w {
            total += (b[0] - a[0]).hypot(b[1] - a[1]);
            len.push(total);
        }
    }
    Path { pts, len, total }
}

/// Where a call lands: a hook's or a file's anchor, as far as the arrows read it.
#[derive(Clone, Copy)]
struct Dst {
    x: f64,
    y: f64,
    x0: f64,
    y0: f64,
    w: f64,
    h: f64,
    file: Option<(f64, f64)>,
}

/// One landed call waiting for its label.
struct Landed<'a> {
    f: &'a Flight,
    src: &'a SessAnchor,
    dst: Dst,
    alpha: f64,
    col: &'static str,
}

/// One entry of the page's `foldN`.
struct Fold {
    key: String,
    n: f64,
    a: f64,
    dst: Dst,
    result: CallResult,
}

/// `foldIn`: adds a call to the count of its hook and result, keeping the strongest opacity.
fn fold_in(folds: &mut Vec<Fold>, part: &str, result: CallResult, n: u32, dst: Dst, a: f64) {
    let key = format!("{part}|{}", word_key(result));
    let at = if let Some(i) = folds.iter().position(|o| o.key == key) {
        i
    } else {
        folds.push(Fold {
            key,
            n: 0.0,
            a: 0.0,
            dst,
            result,
        });
        folds.len().saturating_sub(1)
    };
    if let Some(o) = folds.get_mut(at) {
        o.n += f64::from(n);
        o.a = js::max(o.a, a);
    }
}

fn ring(x: f64, y: f64, w: f64, h: f64, rx: f64, stroke: &'static str, stroke_width: f64) -> Rect {
    Rect {
        x,
        y,
        w,
        h,
        rx,
        fill: NONE,
        stroke,
        stroke_width,
    }
}

impl Arrows {
    /// `drawArrows()` for one frame.
    pub fn frame(&mut self, input: &ArrowInput<'_>) -> ArrowFrame {
        let mut out = ArrowFrame::default();
        let m = input.m;
        let (lag, hold, fade) = (
            TRAVEL_MS * input.rate,
            HOLD_MS * input.rate,
            FADE_MS * input.rate,
        );
        let file_level = input.level == 3;
        let sch = input.schedule;
        let dst_of = |part: &str| -> Option<Dst> {
            if file_level {
                input
                    .anchors
                    .file
                    .iter()
                    .find(|(k, _)| k == part)
                    .map(|(_, a)| Dst {
                        x: a.x,
                        y: a.y,
                        x0: a.x0,
                        y0: a.y0,
                        w: a.w,
                        h: a.h,
                        file: Some((a.gx, a.top)),
                    })
            } else {
                input
                    .anchors
                    .hook
                    .iter()
                    .find(|(k, _)| k == part)
                    .map(|(_, a)| Dst {
                        x: a.x,
                        y: a.y,
                        x0: a.x0,
                        y0: a.y,
                        w: a.w,
                        h: a.h,
                        file: None,
                    })
            }
        };
        let sess_of = |id: &str| {
            input
                .anchors
                .sess
                .iter()
                .find(|(k, _)| k == id)
                .map(|(_, a)| a)
        };
        let ub = |items: &[Flight], t: f64| items.partition_point(|x| x.t <= t);

        let mut folds: Vec<Fold> = Vec::new();
        let mut landed: Vec<Landed<'_>> = Vec::new();
        let in_air = sch
            .flights
            .get(ub(&sch.flights, m - hold - fade)..ub(&sch.flights, m + lag))
            .unwrap_or_default();
        for f in in_air {
            let Some(dst) = dst_of(&f.part) else { continue };
            let arrived = m >= f.t;
            let alpha = if arrived {
                1.0 - clamp((m - f.t - hold) / fade, 0.0, 1.0)
            } else {
                1.0
            };
            let Some(src) = sess_of(&f.sid) else {
                if arrived && input.level < 2 {
                    fold_in(&mut folds, &f.part, f.result, f.n, dst, alpha);
                }
                continue;
            };
            let fresh = !matches!(self.paths.get(&f.id), Some((v, _)) if *v == input.version);
            if fresh {
                self.paths.insert(
                    f.id.clone(),
                    (input.version, path_for(src, dst.x, dst.y, dst.file)),
                );
            }
            let Some((_, path)) = self.paths.get(&f.id) else {
                continue;
            };
            let p = if arrived {
                1.0
            } else {
                ease(clamp((m - (f.t - lag)) / lag, 0.0, 1.0))
            };
            let d = p * path.total;
            let (pts, len) = (&path.pts, &path.len);
            let mut k = 1_usize;
            while k.saturating_add(1) < pts.len() && len.get(k).is_some_and(|l| *l < d) {
                k = k.saturating_add(1);
            }
            let prev = k.saturating_sub(1);
            let (Some(pk), Some(pj), Some(lk), Some(lj)) =
                (pts.get(k), pts.get(prev), len.get(k), len.get(prev))
            else {
                continue;
            };
            let seg = lk - lj;
            let u = if seg > 0.0 {
                clamp((d - lj) / seg, 0.0, 1.0)
            } else {
                1.0
            };
            let tip = [pj[0] + (pk[0] - pj[0]) * u, pj[1] + (pk[1] - pj[1]) * u];
            let angle = (pk[1] - pj[1]).atan2(pk[0] - pj[0]) * 180.0 / std::f64::consts::PI;
            let mut points: Vec<[f64; 2]> = pts.iter().take(k).copied().collect();
            points.push(tip);
            let col = if arrived {
                color(f.result)
            } else {
                color(CallResult::Used)
            };
            let width = if arrived {
                match f.result {
                    CallResult::Failed => 3.4,
                    CallResult::Refused => 3.0,
                    _ => 2.2,
                }
            } else {
                2.6
            };
            let dot = pts.first().copied().unwrap_or_default();
            out.arrows.push(Arrow {
                id: f.id.clone(),
                points,
                color: col,
                width,
                tip,
                angle,
                dot,
                opacity: alpha,
            });
            if !arrived {
                continue;
            }
            if file_level {
                out.tops.push(Top {
                    id: f.id.clone(),
                    rects: vec![ring(
                        dst.x0 - 3.0,
                        dst.y0 - 3.0,
                        dst.w + 6.0,
                        dst.h + 6.0,
                        9.0,
                        color(CallResult::Used),
                        3.0,
                    )],
                    text: None,
                    result: Some(f.result),
                    opacity: alpha,
                });
            } else {
                landed.push(Landed {
                    f,
                    src,
                    dst,
                    alpha,
                    col,
                });
            }
        }

        // Result labels: the two calls that matter most on each hook get one, the rest go into the count.
        landed.sort_by(|a, b| {
            let r = rank(b.f.result) - rank(a.f.result);
            order(if js::truthy(r) { r } else { b.f.t - a.f.t })
        });
        let mut slots: BTreeMap<&str, u32> = BTreeMap::new();
        let mut with_label: Vec<Landed<'_>> = Vec::new();
        for e in landed {
            let slot = slots.entry(e.f.part.as_str()).or_insert(0);
            *slot = slot.saturating_add(1);
            if *slot > 2 {
                fold_in(&mut folds, &e.f.part, e.f.result, e.f.n, e.dst, e.alpha);
            } else {
                with_label.push(e);
            }
        }
        let places_before = self.places.clone();
        with_label.sort_by(|a, b| {
            let none = |x: &Landed<'_>| f64::from(u8::from(!places_before.contains_key(&x.f.id)));
            let r = none(a) - none(b);
            if js::truthy(r) {
                return order(r);
            }
            let r = a.f.t - b.f.t;
            if js::truthy(r) {
                return order(r);
            }
            js::cmp_str_lt(&a.f.id, &b.f.id)
        });
        let mut taken: Vec<[f64; 4]> = Vec::new();
        for e in &with_label {
            let (f, dst, col) = (e.f, e.dst, e.col);
            let quiet = f.result == CallResult::Passed;
            let mut label = format!("{} {}", f.tag, word(f.result));
            if f.n > 1 {
                label.push_str(&format!(" \u{d7}{}", f.n));
            }
            let pw = js::round((input.measure)(&label, 13.5, 700.0)) + 40.0;
            let right = e.src.x <= dst.x;
            let mut tries: Vec<u8> = Vec::new();
            if let Some(c) = self.places.get(&f.id) {
                tries.push(*c);
            }
            tries.extend([0, 1, 2, 3]);
            let mut found: Option<(u8, f64, f64)> = None;
            for ci in tries {
                let flip = ci == 1 || ci == 3;
                let row = if ci >= 2 { 2.0 } else { 1.0 };
                let on_right = if flip { !right } else { right };
                let px = clamp(
                    js::round(if on_right {
                        dst.x + 10.0
                    } else {
                        dst.x - 10.0 - pw
                    }),
                    input.bb.x0,
                    input.bb.x1 - pw,
                );
                let py = dst.y - 10.0 - row * 30.0;
                let (x1, y1) = (px + pw, py + 26.0);
                let blocked = input
                    .boxes
                    .iter()
                    .map(|b| &b.at)
                    .chain(input.keep.iter())
                    .any(|b| {
                        b.x0 - 3.0 < x1 && b.x1 + 3.0 > px && b.y0 - 3.0 < y1 && b.y1 + 3.0 > py
                    })
                    || taken.iter().any(|b| {
                        b[0] - 5.0 < x1 && b[2] + 5.0 > px && b[1] - 4.0 < y1 && b[3] + 4.0 > py
                    });
                if !blocked {
                    found = Some((ci, px, py));
                    break;
                }
            }
            let mut rects = vec![ring(
                dst.x0 - 3.0,
                dst.y - 3.0,
                dst.w + 6.0,
                dst.h + 6.0,
                11.0,
                col,
                if quiet { 2.4 } else { 3.4 },
            )];
            let mut text = None;
            if let Some((ci, px, py)) = found {
                self.places.insert(f.id.clone(), ci);
                taken.push([px, py, px + pw, py + 26.0]);
                rects.push(Rect {
                    x: px,
                    y: py,
                    w: pw,
                    h: 26.0,
                    rx: 13.0,
                    fill: if quiet { WHITE } else { col },
                    stroke: col,
                    stroke_width: 1.8,
                });
                text = Some(label);
            } else {
                self.places.remove(&f.id);
                fold_in(&mut folds, &f.part, f.result, f.n, dst, e.alpha);
            }
            out.tops.push(Top {
                id: f.id.clone(),
                rects,
                text,
                result: Some(f.result),
                opacity: e.alpha,
            });
        }

        // Calls that got no arrow of their own: a count on the hook.
        if !file_level {
            let counted = sch
                .folds
                .get(ub(&sch.folds, m - hold - fade)..ub(&sch.folds, m))
                .unwrap_or_default();
            for q in counted {
                let Some(qd) = dst_of(&q.part) else { continue };
                if input.level == 2 && sess_of(&q.sid).is_none() {
                    continue;
                }
                let a = 1.0 - clamp((m - q.t - hold) / fade, 0.0, 1.0);
                fold_in(&mut folds, &q.part, q.result, q.n, qd, a);
            }
            folds.sort_by(|a, b| order(rank(b.result) - rank(a.result)));
            let mut used: BTreeMap<String, f64> = BTreeMap::new();
            for o in &folds {
                let lab = format!("+{}", o.n);
                let w = js::round((input.measure)(&lab, 13.0, 700.0)) + 30.0;
                let hook = o.key.split('|').next().unwrap_or_default().to_owned();
                let before = used.get(&hook).copied().unwrap_or(0.0);
                let x = js::round(o.dst.x0 + o.dst.w + 8.0 - before - w);
                let y = o.dst.y - 13.0;
                used.insert(hook, before + w + 3.0);
                out.tops.push(Top {
                    id: format!("fold|{}", o.key),
                    rects: vec![Rect {
                        x,
                        y,
                        w,
                        h: 22.0,
                        rx: 11.0,
                        fill: color(o.result),
                        stroke: WHITE,
                        stroke_width: 2.0,
                    }],
                    text: Some(lab),
                    result: Some(o.result),
                    opacity: o.a,
                });
            }
        }

        // A hook he jumped to: a ring round it for a moment.
        if let Some((id, left)) = input.flash
            && let Some((_, a)) = input.anchors.hook.iter().find(|(k, _)| k == id)
        {
            out.tops.push(Top {
                id: "flash".to_owned(),
                rects: vec![ring(
                    a.x0 - 5.0,
                    a.y - 5.0,
                    a.w + 10.0,
                    a.h + 10.0,
                    13.0,
                    INK,
                    3.5,
                )],
                text: None,
                result: None,
                opacity: clamp(left / 600.0, 0.0, 1.0),
            });
        }
        out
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
        let each = |k: &str| {
            v.and_then(|a| a.get(k))
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
        };
        let pre = |a: &Value| {
            let p = a.get("pre").and_then(Value::as_array)?;
            let pt = |i: usize| -> Option<[f64; 2]> {
                let q = p.get(i)?.as_array()?;
                Some([q.first()?.as_f64()?, q.get(1)?.as_f64()?])
            };
            Some([pt(0)?, pt(1)?])
        };
        Anchors {
            sess: each("sess")
                .iter()
                .map(|(k, a)| {
                    (
                        k.clone(),
                        SessAnchor {
                            x: f(a, "x"),
                            y: f(a, "y"),
                            ya: f(a, "ya"),
                            pre: pre(a),
                            tag: a
                                .get("tag")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_owned(),
                        },
                    )
                })
                .collect(),
            hook: each("hook")
                .iter()
                .map(|(k, a)| {
                    (
                        k.clone(),
                        HookAnchor {
                            x: f(a, "x"),
                            y: f(a, "y"),
                            x0: f(a, "x0"),
                            w: f(a, "w"),
                            h: f(a, "h"),
                        },
                    )
                })
                .collect(),
            file: each("file")
                .iter()
                .map(|(k, a)| {
                    (
                        k.clone(),
                        FileAnchor {
                            x: f(a, "x"),
                            y: f(a, "y"),
                            gx: f(a, "gx"),
                            top: f(a, "top"),
                            x0: f(a, "x0"),
                            y0: f(a, "y0"),
                            w: f(a, "w"),
                            h: f(a, "h"),
                        },
                    )
                })
                .collect(),
        }
    }

    /// The oracle's point string ("x,y x,y ...") against the arrow's points: equal in count, each within `toFixed(1)`.
    fn points_close(got: &[[f64; 2]], want: &str) -> bool {
        let w: Vec<f64> = want
            .split([' ', ','])
            .filter_map(|t| t.parse().ok())
            .collect();
        w.len() == got.len().saturating_mul(2)
            && got
                .iter()
                .flatten()
                .zip(&w)
                .all(|(a, b)| (a - b).abs() <= 0.050_001)
    }

    #[test]
    fn frames_match_the_page() -> Result<(), String> {
        let o = oracle(ORACLE)?;
        let measure = |t: &str, size: f64, weight: f64| {
            crate::layout::js::utf16_len(t) * size * if weight >= 600.0 { 0.56 } else { 0.52 }
        };
        for st in o
            .get("states")
            .and_then(Value::as_array)
            .ok_or("no states")?
        {
            let start = st.get("start").and_then(Value::as_str).unwrap_or_default();
            let level = st
                .get("level")
                .and_then(Value::as_u64)
                .and_then(|l| u8::try_from(l).ok())
                .unwrap_or_default();
            let (_, calls, _) = fixture(st.get("speed").and_then(Value::as_f64).unwrap_or(10.0))?;
            let (an, bx, bb) = (
                anchors(st.get("anchors")),
                boxes(st.get("boxes")),
                bounds(st.get("bb")),
            );
            let keep: Vec<Bounds> = st
                .get("keep")
                .and_then(Value::as_array)
                .map(|a| a.iter().map(|b| bounds(Some(b))).collect())
                .unwrap_or_default();
            let mut arrows = Arrows::default();
            for (i, fr) in st
                .get("frames")
                .and_then(Value::as_array)
                .ok_or("no frames")?
                .iter()
                .enumerate()
            {
                let flash_id = fr
                    .pointer("/flash/id")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                let input = ArrowInput {
                    m: fr.get("m").and_then(Value::as_f64).unwrap_or_default(),
                    level,
                    rate: st.get("rate").and_then(Value::as_f64).unwrap_or_default(),
                    version: 1,
                    schedule: if level == 3 {
                        &calls.sch_file
                    } else {
                        &calls.sch_hook
                    },
                    anchors: &an,
                    boxes: &bx,
                    keep: &keep,
                    bb: &bb,
                    flash: flash_id.as_deref().map(|id| (id, 300.0)),
                    measure: &measure,
                };
                let got = arrows.frame(&input);
                let want_arrows = fr
                    .get("arrows")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let ids = |a: &[Arrow]| {
                    json!(
                        a.iter()
                            .map(|x| json!([x.id, x.color, x.width, x.opacity]))
                            .collect::<Vec<_>>()
                    )
                };
                let want_ids = json!(
                    want_arrows
                        .iter()
                        .map(|x| json!([
                            x.get("id"),
                            x.get("stroke"),
                            x.get("width"),
                            x.get("opacity")
                        ]))
                        .collect::<Vec<_>>()
                );
                same(
                    &format!("{start} frame {i} arrows"),
                    &ids(&got.arrows),
                    Some(&want_ids),
                )?;
                for (a, w) in got.arrows.iter().zip(&want_arrows) {
                    if !points_close(
                        &a.points,
                        w.get("points").and_then(Value::as_str).unwrap_or_default(),
                    ) {
                        return Err(format!("{start} frame {i}: the points of {} differ", a.id));
                    }
                }
                let tops = json!(
                    got.tops
                        .iter()
                        .map(|t| json!([t.id, t.opacity, t.text]))
                        .collect::<Vec<_>>()
                );
                let want_tops = json!(fr.get("tops").and_then(Value::as_array).map(|a| {
                    a.iter()
                        .map(|t| json!([t.get("id"), t.get("opacity"), t.get("text")]))
                        .collect::<Vec<_>>()
                }));
                same(&format!("{start} frame {i} tops"), &tops, Some(&want_tops))?;
            }
        }
        Ok(())
    }
}
