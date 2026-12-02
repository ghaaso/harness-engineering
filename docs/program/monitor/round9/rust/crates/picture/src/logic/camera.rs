//! The camera (`app.js`: `pad`, `fitCam`, the rule in `apply` that keeps the camera, `picPt`, the width `render` lays out
//! for). The picture is never drawn smaller than [`FLOOR`]: past it the stage scrolls.
//!
//! Unit `l2-logic-camera`; oracle `oracle/camera.json`.

use serde::Serialize;

use crate::layout::hits::Bounds;

/// The smallest scale (`FLOOR`).
pub const FLOOR: f64 = 0.95;
/// The largest scale `fitCam` gives.
pub const MAX_SCALE: f64 = 1.3;

/// Scale, shift, and the scroll size (0 when the picture fits): `{ s, tx, ty, w, h }`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Cam {
    pub s: f64,
    pub tx: f64,
    pub ty: f64,
    pub w: f64,
    pub h: f64,
}

/// The stage's inner size in px (`stg.clientWidth`, `stg.clientHeight`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Stage {
    pub w: f64,
    pub h: f64,
}

/// `pad()`: 12 under 1000 px, else 26.
#[must_use]
pub fn pad(stage_w: f64) -> f64 {
    if stage_w < 1000.0 { 12.0 } else { 26.0 }
}

/// The width the layout gets (`mw` in `render`): `floor((W - 2 pad) / FLOOR)`.
#[must_use]
pub fn max_width(stage_w: f64) -> f64 {
    ((stage_w - 2.0 * pad(stage_w)) / FLOOR).floor()
}

/// `fitCam(bb)`.
#[must_use]
pub fn fit_cam(bb: &Bounds, stage: Stage) -> Cam {
    let (w, h) = (stage.w, stage.h);
    let p = pad(w);
    let bw = bb.x1 - bb.x0 + p * 2.0;
    let bh = bb.y1 - bb.y0 + p * 2.0;
    let mut s = (w / bw).min(h / bh).min(MAX_SCALE);
    if s < FLOOR {
        s = FLOOR.max((w / bw).min(1.0));
    }
    let cw = if bw * s > w + 1.0 { bw * s } else { 0.0 };
    let ch = if bh * s > h + 1.0 { bh * s } else { 0.0 };
    Cam {
        s,
        tx: (if cw != 0.0 { cw } else { w }) / 2.0 - (bb.x0 + bb.x1) / 2.0 * s,
        ty: (if ch != 0.0 { ch } else { h }) / 2.0 - (bb.y0 + bb.y1) / 2.0 * s,
        w: cw,
        h: ch,
    }
}

/// The camera `apply` ends with: the fitted one, or the previous one kept when nothing jumps, nothing scrolls, the scale
/// would not grow by more than 8 % and the new picture lies 8 px inside the stage under the previous camera.
#[must_use]
pub fn next_cam(prev: Option<&Cam>, bb: &Bounds, stage: Stage, jump: bool, instant: bool) -> Cam {
    let cam = fit_cam(bb, stage);
    let scroll = cam.w != 0.0 || cam.h != 0.0;
    if let Some(c) = prev
        && !jump
        && !instant
        && !scroll
        && c.w == 0.0
        && c.h == 0.0
        && cam.s <= c.s * 1.08
        && bb.x0 * c.s + c.tx >= 8.0
        && bb.x1 * c.s + c.tx <= stage.w - 8.0
        && bb.y0 * c.s + c.ty >= 8.0
        && bb.y1 * c.s + c.ty <= stage.h - 8.0
    {
        return *c;
    }
    cam
}

/// `apply` sets a new transform only when the camera moved (scale by more than 0.002, shift by more than 1 px, or the
/// scroll size changed).
#[must_use]
pub fn moved(prev: Option<&Cam>, next: &Cam) -> bool {
    prev.is_none_or(|p| {
        (next.s - p.s).abs() > 0.002
            || (next.tx - p.tx).abs() > 1.0
            || (next.ty - p.ty).abs() > 1.0
            || next.w.total_cmp(&p.w).is_ne()
            || next.h.total_cmp(&p.h).is_ne()
    })
}

/// `picPt(cx, cy)`: a point on the screen into the picture's own units; `origin` is the picture's top left on the screen.
#[must_use]
pub fn pic_pt(client: [f64; 2], origin: [f64; 2], cam: &Cam) -> [f64; 2] {
    [
        (client[0] - origin[0] - cam.tx) / cam.s,
        (client[1] - origin[1] - cam.ty) / cam.s,
    ]
}

/// A box of the picture as the anchor rule sees it: its key and its top left in the picture's own units.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed<'a> {
    pub key: &'a str,
    pub x: f64,
    pub y: f64,
}

/// Where a picture point is on the screen: `pt * s + t - scroll` on each axis (the stage's scroll offsets are 0 when the
/// picture fits).
#[must_use]
pub fn screen_pt(pt: [f64; 2], cam: &Cam, scroll: [f64; 2]) -> [f64; 2] {
    [
        pt[0] * cam.s + cam.tx - scroll[0],
        pt[1] * cam.s + cam.ty - scroll[1],
    ]
}

/// The box that keeps its place (scroll anchoring, N5 of his point 6): the one he acted on when it is still drawn, else
/// the first box in view (top to bottom, then left to right). A box is in view when its top left lies on the stage.
/// `None` when nothing qualifies, so the caller keeps the scroll it has.
#[must_use]
pub fn pick_anchor<'a>(
    boxes: &[Placed<'a>],
    acted: Option<&str>,
    cam: &Cam,
    scroll: [f64; 2],
    stage: Stage,
) -> Option<&'a str> {
    if let Some(k) = acted
        && let Some(b) = boxes.iter().find(|b| b.key == k)
    {
        return Some(b.key);
    }
    boxes
        .iter()
        .filter(|b| {
            let p = screen_pt([b.x, b.y], cam, scroll);
            p[0] >= 0.0 && p[0] <= stage.w && p[1] >= 0.0 && p[1] <= stage.h
        })
        .min_by(|a, b| {
            let (pa, pb) = (
                screen_pt([a.x, a.y], cam, scroll),
                screen_pt([b.x, b.y], cam, scroll),
            );
            pa[1].total_cmp(&pb[1]).then(pa[0].total_cmp(&pb[0]))
        })
        .map(|b| b.key)
}

/// The scroll offsets that put the anchor, now at `new_pt` under `cam`, where it was on the screen before (it was at
/// `old_pt` under `prev` with scroll `prev_scroll`). Clamped to what the stage can scroll: `cam.w` and `cam.h` are the
/// scroll size, 0 on an axis that does not scroll.
#[must_use]
pub fn anchored_scroll(
    prev: &Cam,
    prev_scroll: [f64; 2],
    old_pt: [f64; 2],
    new_pt: [f64; 2],
    cam: &Cam,
    stage: Stage,
) -> [f64; 2] {
    let was = screen_pt(old_pt, prev, prev_scroll);
    let now = screen_pt(new_pt, cam, [0.0, 0.0]);
    [
        (now[0] - was[0]).clamp(0.0, (cam.w - stage.w).max(0.0)),
        (now[1] - was[1]).clamp(0.0, (cam.h - stage.h).max(0.0)),
    ]
}

/// The scroll offsets with no anchor: what he had, held inside what the new picture can scroll (never reset to 0).
#[must_use]
pub fn kept_scroll(scroll: [f64; 2], cam: &Cam, stage: Stage) -> [f64; 2] {
    [
        scroll[0].clamp(0.0, (cam.w - stage.w).max(0.0)),
        scroll[1].clamp(0.0, (cam.h - stage.h).max(0.0)),
    ]
}

/// The room kept round a box the first view brings in, in screen px.
pub const FIRST_MARGIN: f64 = 8.0;

/// The first view's scroll (his 600 px pane; C-094, R-009): where the stage starts when the picture is taller than it.
/// The picture opens at its top, but when the first waiting box (`wait`, in the picture's units) would lie below the
/// stage there, the stage starts lower so that box is wholly on it, and still shows "You" (`you`) when both fit in
/// one stage height. Never sideways: the first view never starts to the side, so no box is reached by a sideways
/// scroll. A box taller than the stage is brought in by its top. `None` for `wait`, or a picture that does not scroll,
/// leaves the top.
#[must_use]
pub fn first_scroll(
    cam: &Cam,
    stage: Stage,
    you: Option<&Bounds>,
    wait: Option<&Bounds>,
) -> [f64; 2] {
    let Some(w) = wait else {
        return [0.0, 0.0];
    };
    let top_of = |b: &Bounds| b.y0 * cam.s + cam.ty - FIRST_MARGIN;
    let bottom_of = |b: &Bounds| b.y1 * cam.s + cam.ty + FIRST_MARGIN;
    let (w_top, w_bottom) = (top_of(w), bottom_of(w));
    let mut y = (w_bottom - stage.h).max(0.0).min(w_top.max(0.0));
    if let Some(u) = you
        && w_bottom - top_of(u) <= stage.h
    {
        y = top_of(u).max(0.0);
    }
    [0.0, y.clamp(0.0, (cam.h - stage.h).max(0.0))]
}

/// N15: a picture laid out for `max_width` and fitted by `fit_cam` scrolls only downward (no sideways scroll).
#[must_use]
pub fn scrolls_sideways(cam: &Cam) -> bool {
    cam.w != 0.0
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::logic::testing::{oracle, same};
    use serde_json::{Value, json};

    const ORACLE: &str = include_str!("oracle/camera.json");

    /// A bounding box of an oracle file.
    pub(crate) fn bounds(v: Option<&Value>) -> Bounds {
        let f = |k: &str| {
            v.and_then(|b| b.get(k))
                .and_then(Value::as_f64)
                .unwrap_or_default()
        };
        Bounds {
            x0: f("x0"),
            y0: f("y0"),
            x1: f("x1"),
            y1: f("y1"),
        }
    }

    /// A camera of an oracle file.
    pub(crate) fn cam(v: &Value) -> Cam {
        let f = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or_default();
        Cam {
            s: f("s"),
            tx: f("tx"),
            ty: f("ty"),
            w: f("w"),
            h: f("h"),
        }
    }

    #[test]
    fn fit_and_keep_match_the_page() -> Result<(), String> {
        let o = oracle(ORACLE)?;
        for (i, case) in o
            .get("cases")
            .and_then(Value::as_array)
            .ok_or("no cases")?
            .iter()
            .enumerate()
        {
            let st = case
                .get("stage")
                .and_then(Value::as_array)
                .ok_or("no stage")?;
            let stage = Stage {
                w: st.first().and_then(Value::as_f64).unwrap_or_default(),
                h: st.get(1).and_then(Value::as_f64).unwrap_or_default(),
            };
            let bb = bounds(case.get("bb"));
            let prev = case.get("prev").filter(|p| !p.is_null()).map(cam);
            let jump = case
                .get("jump")
                .and_then(Value::as_bool)
                .unwrap_or_default();
            let instant = case
                .get("instant")
                .and_then(Value::as_bool)
                .unwrap_or_default();
            same(&format!("pad {i}"), &json!(pad(stage.w)), case.get("pad"))?;
            same(
                &format!("fitCam {i}"),
                &json!(fit_cam(&bb, stage)),
                case.get("fit"),
            )?;
            same(
                &format!("apply's camera {i}"),
                &json!(next_cam(prev.as_ref(), &bb, stage, jump, instant)),
                case.get("cam"),
            )?;
        }
        Ok(())
    }
    fn stage(w: f64, h: f64) -> Stage {
        Stage { w, h }
    }

    #[test]
    fn the_box_he_acted_on_keeps_its_place() {
        let prev = Cam {
            s: 1.0,
            tx: 0.0,
            ty: 0.0,
            w: 0.0,
            h: 2000.0,
        };
        let cam = Cam {
            s: 1.0,
            tx: 0.0,
            ty: 0.0,
            w: 0.0,
            h: 2400.0,
        };
        // scrolled 500 down; the box was at picture y 700 (screen 200); the new layout puts it at 900
        let out = anchored_scroll(
            &prev,
            [0.0, 500.0],
            [10.0, 700.0],
            [10.0, 900.0],
            &cam,
            stage(1000.0, 800.0),
        );
        let after = screen_pt([10.0, 900.0], &cam, out);
        assert!((after[1] - 200.0).abs() <= 1.0, "moved to {after:?}");
    }

    #[test]
    fn a_change_of_view_does_not_reset_the_scroll() {
        let cam = Cam {
            s: 1.0,
            tx: 0.0,
            ty: 0.0,
            w: 0.0,
            h: 3000.0,
        };
        let out = kept_scroll([0.0, 640.0], &cam, stage(1000.0, 800.0));
        assert!((out[1] - 640.0).abs() < f64::EPSILON);
        let short = Cam { h: 900.0, ..cam };
        assert!(
            (kept_scroll([0.0, 640.0], &short, stage(1000.0, 800.0))[1] - 100.0).abs()
                < f64::EPSILON
        );
    }

    #[test]
    fn anchor_is_the_acted_box_else_the_first_in_view() {
        let cam = Cam {
            s: 1.0,
            tx: 0.0,
            ty: 0.0,
            w: 0.0,
            h: 3000.0,
        };
        let boxes = [
            Placed {
                key: "a",
                x: 10.0,
                y: 100.0,
            },
            Placed {
                key: "b",
                x: 10.0,
                y: 700.0,
            },
            Placed {
                key: "c",
                x: 300.0,
                y: 700.0,
            },
        ];
        let st = stage(1000.0, 800.0);
        assert_eq!(
            pick_anchor(&boxes, Some("c"), &cam, [0.0, 0.0], st),
            Some("c")
        );
        assert_eq!(
            pick_anchor(&boxes, Some("gone"), &cam, [0.0, 0.0], st),
            Some("a")
        );
        assert_eq!(pick_anchor(&boxes, None, &cam, [0.0, 650.0], st), Some("b"));
        assert_eq!(pick_anchor(&boxes, None, &cam, [0.0, 2000.0], st), None);
    }

    #[test]
    fn small_windows_scroll_only_downward() {
        for (w, h) in [(800.0, 600.0), (600.0, 800.0)] {
            let mw = max_width(w);
            // a picture as wide as the layout may be, and tall
            let bb = Bounds {
                x0: -mw / 2.0,
                y0: 0.0,
                x1: mw / 2.0,
                y1: 3000.0,
            };
            let cam = fit_cam(&bb, stage(w, h));
            assert!(!scrolls_sideways(&cam), "{w} x {h}: {cam:?}");
            assert!(cam.h > h, "it scrolls down");
        }
    }
}
