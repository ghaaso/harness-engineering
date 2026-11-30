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
}
