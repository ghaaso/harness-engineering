//! The small drawing helpers of draw.js that every section shares: the colours `C`, `text`, `tri`, `dia`, `check`,
//! `vline`, the `HALO` of labels, `icon` (a part's group) and `tagW` (a tag chip's width). Each writes elements into the
//! draw list's current buffer.

use super::draw::{DrawList, Seg};
use super::text::MeasureText;

/// The colours `C` of draw.js.
pub mod colors {
    pub const INK: &str = "#18212d";
    pub const GREY: &str = "#566272";
    pub const FAINT: &str = "#8691a0";
    pub const LINE: &str = "#a9b2be";
    pub const SOFT: &str = "#eef0f3";
    pub const SOFTER: &str = "#f5f6f8";
    pub const WORK: &str = "#178f60";
    pub const WORK_BG: &str = "#ecf9f2";
    pub const WAIT: &str = "#1463dd";
    pub const WAIT_BG: &str = "#e6f0ff";
    pub const FAIL: &str = "#d42a1c";
    pub const FAIL_BG: &str = "#fdebe8";
    pub const REF: &str = "#c97a00";
    pub const REF_BG: &str = "#fff4dc";
    pub const PASS: &str = "#54a889";
    pub const QUIET: &str = "#7a8695";
}

/// `text(x, y, t, size, weight, fill, anchor, extra)`; `halo` is the one `extra` draw.js passes (`HALO`).
#[derive(Debug, Clone, Copy)]
pub struct TextSpec<'a> {
    pub x: f64,
    pub y: f64,
    pub text: &'a str,
    pub size: f64,
    /// 400 when draw.js passes none.
    pub weight: f64,
    pub fill: &'a str,
    /// `start` when draw.js passes none (no attribute written).
    pub anchor: Option<&'a str>,
    /// `stroke="#fff" stroke-width="5" paint-order="stroke" stroke-linejoin="round"`.
    pub halo: bool,
}

/// `text(...)`: one `<text>` element.
pub fn text(_list: &mut DrawList, _t: &TextSpec<'_>) {}

/// `tri(x, y, s, fill, stroke)`: the triangle of a failure.
pub fn tri(_list: &mut DrawList, _x: f64, _y: f64, _s: f64, _fill: &str, _stroke: Option<&str>) {}

/// `dia(x, y, s, fill)`: the diamond of a refusal.
pub fn dia(_list: &mut DrawList, _x: f64, _y: f64, _s: f64, _fill: &str) {}

/// `check(x, cy, col)`: the tick of a pass.
pub fn check(_list: &mut DrawList, _x: f64, _cy: f64, _col: &str) {}

/// `vline(d, arrow)`: a tree line in `C.line`, width 2, with the arrow marker `url(#arrow)` when given.
pub fn vline(_list: &mut DrawList, _d: &[Seg], _arrow: Option<&str>) {}

/// `icon(g, x, y, col)`: the mark of a part's group (documents, scripts, stores, tests, otherwise a hook).
pub fn icon(_list: &mut DrawList, _group: &str, _x: f64, _y: f64, _col: &str) {}

/// `tagW(t)`: a tag chip's width, `tw(t, 12.5, 700) + 12`.
#[must_use]
pub fn tag_w(_m: &dyn MeasureText, _t: &str) -> f64 {
    0.0
}
