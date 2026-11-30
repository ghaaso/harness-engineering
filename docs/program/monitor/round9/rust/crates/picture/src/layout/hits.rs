//! Hit zones and places: the boxes a dragged box selects (`boxes`), the points arrows and lines start from
//! (`anchors`), the areas a result label must not cover (`keep`), and the picture's extent (`bb`, grown by `ext`).
//! The clickable shapes themselves are the elements with `class="hit"` in the draw list.

use super::js;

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
    pub fn ext(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) {
        self.x0 = js::min(self.x0, x0);
        self.y0 = js::min(self.y0, y0);
        self.x1 = js::max(self.x1, x1);
        self.y1 = js::max(self.y1, y1);
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ext_grows_from_the_empty_extent() {
        let mut b = Bounds::default();
        b.ext(5.0, 6.0, 7.0, 8.0);
        b.ext(1.0, 9.0, 3.0, 2.0);
        assert_eq!(
            b,
            Bounds {
                x0: 1.0,
                y0: 6.0,
                x1: 7.0,
                y1: 8.0
            }
        );
    }

    #[test]
    fn ext_keeps_nan_as_javascript_does() {
        let mut b = Bounds::default();
        b.ext(f64::NAN, 0.0, 0.0, 0.0);
        assert!(b.x0.is_nan());
    }
}
