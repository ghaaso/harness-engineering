//! One session opened at level 2 (draw.js "its helpers, and the parts they touch"): the bundle from the session to the
//! "when a helper starts" hooks, the helpers in one row (finished, then running) or two, older finished ones folded
//! into `+n earlier`, the parts their helpers touch in rows no wider than the hooks ordered by the helpers above them,
//! the curves between them, and the labels `Helpers of …` and `Parts they touch`.

use super::tree::{HelperSlot, Tree};
use super::wall::Wall;
use super::{Ctx, Out};

/// A part some helper of the opened session touched (`e` of draw.js).
#[derive(Debug, Clone, Default)]
pub struct PartSlot {
    pub id: String,
    pub name: String,
    pub group: String,
    pub file: Option<String>,
    /// Indices into the helper slots that touched it, and the ones its lines come from (`src`).
    pub from: Vec<usize>,
    pub src: Vec<usize>,
    pub run: bool,
    /// Mean centre of `src` (`bary`).
    pub bary: f64,
    pub w: f64,
    pub x: f64,
    pub cx: f64,
    pub y: f64,
}

/// Places the helpers (`hs` comes from `tree::focus_helpers`) and returns where they went.
pub fn lay_helpers(_ctx: &Ctx<'_>, _wall: &Wall, _hs: &mut Vec<HelperSlot>) {}

/// The parts the placed helpers touch, in rows, ordered running first then by `bary`.
#[must_use]
pub fn lay_parts(_ctx: &Ctx<'_>, _wall: &Wall, _hs: &[HelperSlot]) -> Vec<PartSlot> {
    Vec::new()
}

/// The whole level-2 one-session block: lines, `hp:` nodes, `hp:more`, `lab:helpers`, `lab:parts`, `p:` nodes.
pub fn draw_helpers(
    _ctx: &Ctx<'_>,
    _tree: &Tree,
    _wall: &Wall,
    _hs: &mut Vec<HelperSlot>,
    _out: &mut Out,
) {
}
