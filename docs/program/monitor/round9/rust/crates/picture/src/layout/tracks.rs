//! The link lines of level 3 (draw.js "The lines: the links with the most mentions first"): tracks in the gaps beside
//! the columns of files and under a row of folders, 5 px from a file or a folder's border and 7 px from the next track;
//! as many lines as there are tracks (`LMAX`), the most-mentioned links first; each leaves the picked file at its own
//! height, runs on its own track and enters its file from the side, so none crosses a file or another line. Lines go to
//! the `over` buffer; corners are rounded by `rpath`.

use super::draw::Seg;
use super::files::Files;
use super::{Ctx, Out};

/// The x offsets of the tracks inside the gap between two columns (`TR`); its length is `LMAX`.
#[must_use]
pub fn tracks() -> Vec<f64> {
    Vec::new()
}

/// How a line reaches its file: in the same folder, under the row to a farther column, or to the next column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    SameColumn,
    UnderRow,
    NextColumn,
}

/// One link that gets a line (`c` of draw.js).
#[derive(Debug, Clone)]
pub struct Candidate {
    pub id: String,
    /// Mentions both ways (`n`).
    pub n: f64,
    /// The picked file names it (an arrow toward it) or it names the picked file (dashed, toward the picked file).
    pub out: bool,
    pub route: Route,
    pub up: bool,
    /// Rank among its side's ups or downs (`k`), exit height (`ey`), lane height (`ly`), track x at its file (`tx`).
    pub k: usize,
    pub ey: f64,
    pub ly: f64,
    pub tx: f64,
}

/// `rpath(points)`: a polyline with corners rounded to at most 6 px.
#[must_use]
pub fn rpath(_points: &[[f64; 2]]) -> Vec<Seg> {
    Vec::new()
}

/// Routes and draws the lines; returns `(lines drawn, links marked)` (`nLines`, `nMarked`).
pub fn draw_tracks(_ctx: &Ctx<'_>, _files: &Files, _out: &mut Out) -> (f64, f64) {
    (0.0, 0.0)
}
