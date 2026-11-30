//! Hit zones and places: the boxes a dragged box selects (`boxes`), the points arrows and lines start from
//! (`anchors`), the areas a result label must not cover (`keep`), and the picture's extent (`bb`, grown by `ext`).
//! The clickable shapes themselves are the elements with `class="hit"` in the draw list.

/// A rectangle by its corners.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Default for Bounds {
    /// The empty extent of draw.js: `{x0: 1e9, y0: 1e9, x1: -1e9, y1: -1e9}`.
    fn default() -> Self {
        Self {
            x0: 1e9,
            y0: 1e9,
            x1: -1e9,
            y1: -1e9,
        }
    }
}

impl Bounds {
    /// `ext(x0, y0, x1, y1)`: grows the extent with `Math.min` and `Math.max`.
    pub fn ext(&mut self, _x0: f64, _y0: f64, _x1: f64, _y1: f64) {}
}

/// What a dragged box can select.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxKind {
    /// A session (`k: 's'`).
    Session,
    /// A hook (`k: 'h'`).
    Hook,
}

/// One entry of `boxes`.
#[derive(Debug, Clone, PartialEq)]
pub struct HitBox {
    pub kind: BoxKind,
    pub id: String,
    /// A session's tag (sessions only).
    pub tag: String,
    /// The tags a hook's rows name (hooks only).
    pub tags: Vec<String>,
    pub at: Bounds,
}

/// `anchors.sess[id]`.
#[derive(Debug, Clone, PartialEq)]
pub struct SessAnchor {
    pub x: f64,
    pub y: f64,
    pub ya: f64,
    /// The rails' elbow `[[boxX + w, y], [busX, y]]`, when the tree is drawn as rails.
    pub pre: Option<[[f64; 2]; 2]>,
    pub tag: String,
}

/// `anchors.hook[id]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HookAnchor {
    pub x: f64,
    pub y: f64,
    pub x0: f64,
    pub w: f64,
    pub h: f64,
}

/// `anchors.file[id]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FileAnchor {
    pub x: f64,
    pub y: f64,
    pub gx: f64,
    pub top: f64,
    pub x0: f64,
    pub y0: f64,
    pub w: f64,
    pub h: f64,
}

/// `anchors`, each list in the order draw.js first set its keys.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Anchors {
    pub sess: Vec<(String, SessAnchor)>,
    pub hook: Vec<(String, HookAnchor)>,
    pub file: Vec<(String, FileAnchor)>,
}
