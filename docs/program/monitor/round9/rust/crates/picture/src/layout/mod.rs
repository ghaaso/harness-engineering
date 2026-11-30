//! The layout of the picture: the port of `tool/src/draw.js` (`layoutPicture`).
//!
//! One call lays out one minute at one level of detail and returns a flat draw list (FM-15) with the places the page
//! needs (anchors, boxes, keep) and the header facts. The sections run in draw.js's order, because each reads what the
//! one before it placed and because the order of nodes, lines and boxes is part of the output:
//!
//! 1. `tree`: the sessions of the day (or the one opened), rows, columns, rails, the clock and folded stretches.
//! 2. `wall`: the hooks' rows, widths, wrapping, and which session draws a line to which hook.
//! 3. `lines`: you, the lines of the tree, the lines to the hooks, the waiting line.
//! 4. `cards`: the session cards and pills, and the actions beside an opened session.
//! 5. `wall::draw_wall`: the hooks drawn.
//! 6. `helpers` (level 2, one session) or `group` (level 2, several opened together).
//! 7. `files`, `tracks`, `labels` (level 3): the files by folder, the link lines, the title and notes.
//! 8. the header facts.
//!
//! Work units of phase B (`research-tree/build/rust-plan/l2-layout-*.json`) follow these sections; each is checked
//! against draw.js on the frozen fixture by its own oracle (`crates/picture/oracle/`).

pub mod cards;
pub mod draw;
pub mod error;
pub mod files;
pub mod group;
pub mod helpers;
pub mod hits;
pub mod input;
pub mod js;
pub mod labels;
pub mod lines;
pub mod parts;
pub mod shapes;
pub mod text;
pub mod tracks;
pub mod tree;
pub mod wall;

use draw::DrawList;
use error::LayoutError;
use hits::{Anchors, Bounds, HitBox};
use input::{Config, Day, FileFacts, Memory, State};
use text::MeasureText;

/// Everything a section reads and nothing it writes.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub day: &'a Day,
    pub state: &'a State,
    pub cfg: &'a Config,
    pub files: &'a FileFacts,
    pub measure: &'a dyn MeasureText,
}

/// What the sections write: the draw list and the places, in the order draw.js pushes them.
#[derive(Debug, Clone, Default)]
pub struct Out {
    pub list: DrawList,
    pub bb: Bounds,
    pub anchors: Anchors,
    pub boxes: Vec<HitBox>,
    /// Areas a result label must not cover: the hooks' heading and captions.
    pub keep: Vec<Bounds>,
}

/// `put(k, kind, x, y, w, h, html, act, back, tip)` without the html, which the caller writes before `list.end()`.
#[derive(Debug, Clone, Copy)]
pub struct Put<'a> {
    pub key: &'a str,
    pub kind: &'a str,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub act: &'a str,
    pub back: bool,
    pub tip: &'a str,
}

impl Out {
    /// Opens a keyed node at `r1(x), r1(y)` and grows `bb` by its box; the caller writes its elements and calls
    /// `self.list.end()`.
    pub fn begin_put(&mut self, _p: &Put<'_>) {}
}

/// `r.sel`: the picked file at level 3.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SelInfo {
    pub id: String,
    pub out: f64,
    pub inn: f64,
    pub lines: f64,
    pub marked: f64,
    pub folded: f64,
    pub most: f64,
}

/// The header facts draw.js returns beside the picture.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Header {
    pub clock: String,
    pub day: String,
    pub working: f64,
    pub helpers: f64,
    pub waiting_tags: Vec<String>,
    pub fail_hooks: Vec<String>,
    pub fail_tags: Vec<String>,
    /// The tags opened together, when several are.
    pub group: Option<Vec<String>>,
    /// How the sessions opened together relate.
    pub rel: String,
    /// `[tag, part]` of each failed mark.
    pub fails: Vec<(String, String)>,
    pub focus: String,
    pub focus_state: String,
    pub rails: bool,
    pub sel: Option<SelInfo>,
    /// The tags drawn as cards.
    pub tags: Vec<String>,
}

/// The layout of one minute: draw.js's return value. `missing` is draw.js's `{missing: true}` (the opened session is not
/// there at this minute); then the rest is empty.
#[derive(Debug, Clone, Default)]
pub struct Picture {
    pub list: DrawList,
    pub bb: Bounds,
    pub anchors: Anchors,
    pub boxes: Vec<HitBox>,
    pub keep: Vec<Bounds>,
    pub header: Header,
    pub missing: bool,
}

/// `layoutPicture(D, cfg, measureText)`. `mem` is `cfg.mem`, kept by the caller between frames.
pub fn layout_picture(_ctx: &Ctx<'_>, _mem: &mut Memory) -> Result<Picture, LayoutError> {
    Ok(Picture::default())
}

/// The header facts (the end of draw.js): from the state at `now` and what the tree chose to show.
#[must_use]
pub fn header(_ctx: &Ctx<'_>, _tree: &tree::Tree) -> Header {
    Header::default()
}
