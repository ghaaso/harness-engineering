//! Several sessions opened together at level 2 (draw.js "several sessions opened together"): one sentence on how they
//! relate (who started whom, hooks two or more called, parts shared), each one's helpers in a row with older ones
//! folded, and the parts their helpers touch drawn once with the tags of the sessions that touch them.

use super::tree::Tree;
use super::wall::Wall;
use super::{Ctx, Out};

/// A part touched by the helpers of one or more of the sessions (`gpm[p]`).
#[derive(Debug, Clone, Default)]
pub struct SharedPart {
    pub id: String,
    pub name: String,
    pub group: String,
    pub file: Option<String>,
    pub tags: Vec<String>,
    pub run: bool,
}

/// The sentence `relText`.
#[must_use]
pub fn relation(_ctx: &Ctx<'_>, _tree: &Tree, _wall: &Wall, _parts: &[SharedPart]) -> String {
    String::new()
}

/// The whole block: `lab:rel`, `lab:helpers`, `hg:` rows, `lab:parts`, `p:` nodes. Returns `relText`.
pub fn draw_group(_ctx: &Ctx<'_>, _tree: &Tree, _wall: &Wall, _out: &mut Out) -> String {
    String::new()
}
