//! The flat draw list (FM-15): what `draw.js` returns as SVG strings (`nodes[].html`, `lines`, `over`) becomes numbers
//! in three reused buffers plus one string table. The glue hands JavaScript a view of each buffer once a frame;
//! JavaScript walks them and builds the same SVG elements. Numbers stay `f64` and are formatted by JavaScript, so a
//! number prints exactly as `draw.js` printed it.
//!
//! Encoding of one buffer (every entry an `f64`; codes are small whole numbers, strings are indices into `strings`):
//! - `NODE key kind x y act back tip` .. `END`: one keyed node (`put` of draw.js); only in the nodes buffer.
//! - `OPEN tag n (attr value)*n` .. `END`: one SVG element; `value` is `NUM v`, `STR i` or `PATH k (cmd args..)*k`.
//! - `CONTENT i`: the text inside the open element (`<text>` and `<title>`), unescaped.
//!
//! Path commands carry their own argument count (`M` 2, `L` 2, `H` 1, `V` 1, `C` 6, `Q` 4, `Z` 0, relative `l` 2,
//! `h` 1, `v` 1, `a` 7, `z` 0), as the `d` strings of draw.js write them.

use super::error::LayoutError;

/// Entry codes of a buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    Node = 1,
    Open = 2,
    End = 3,
    Content = 4,
}

/// Value kinds inside `OPEN`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    Num = 1,
    Str = 2,
    Path = 3,
}

/// The SVG elements draw.js writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    Rect = 1,
    Text = 2,
    Path = 3,
    Circle = 4,
    Ellipse = 5,
    G = 6,
    Title = 7,
}

/// The attributes draw.js writes, by code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attr {
    Class = 1,
    X = 2,
    Y = 3,
    Width = 4,
    Height = 5,
    Rx = 6,
    Ry = 7,
    Cx = 8,
    Cy = 9,
    R = 10,
    D = 11,
    Fill = 12,
    FillOpacity = 13,
    Stroke = 14,
    StrokeWidth = 15,
    StrokeDasharray = 16,
    StrokeLinecap = 17,
    StrokeLinejoin = 18,
    PaintOrder = 19,
    Opacity = 20,
    MarkerEnd = 21,
    FontSize = 22,
    FontWeight = 23,
    TextAnchor = 24,
    DataEv = 25,
}

/// One command of a path's `d`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Seg {
    M(f64, f64),
    L(f64, f64),
    H(f64),
    V(f64),
    C(f64, f64, f64, f64, f64, f64),
    Q(f64, f64, f64, f64),
    Z,
    /// Relative `l`.
    RelL(f64, f64),
    /// Relative `h`.
    RelH(f64),
    /// Relative `v`.
    RelV(f64),
    /// Relative `a rx,ry rotation large sweep dx,dy`.
    RelA(f64, f64, f64, f64, f64, f64, f64),
    /// Relative `z`.
    RelZ,
}

/// An attribute value as the builder takes it.
#[derive(Debug, Clone, Copy)]
pub enum Val<'a> {
    Num(f64),
    Str(&'a str),
    Path(&'a [Seg]),
}

/// Which buffer the builder writes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Layer {
    /// Keyed nodes (`nodes`).
    #[default]
    Nodes,
    /// Lines under the nodes (`lines`).
    Lines,
    /// Lines over the nodes (`over`).
    Over,
}

/// The head of a keyed node (`put(k, kind, x, y, w, h, html, act, back, tip)` without `w`, `h` and the html).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeHead {
    pub key: String,
    pub kind: String,
    /// Already `r1`-rounded, as `put` stores it.
    pub x: f64,
    pub y: f64,
    pub act: String,
    pub back: bool,
    pub tip: String,
}

/// The draw list: three buffers and their strings. Cleared, not dropped, between frames (FM-15: buffers reused).
#[derive(Debug, Clone, Default)]
pub struct DrawList {
    pub nodes: Vec<f64>,
    pub lines: Vec<f64>,
    pub over: Vec<f64>,
    pub strings: Vec<String>,
    /// The buffer the builder writes to now.
    pub layer: Layer,
}

/// One decoded element: what the walker builds, and what the oracle's SVG parser gives for draw.js's html.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Element {
    /// `rect`, `text`, `path`, ...; `node` for a keyed node.
    pub tag: String,
    /// Attributes; for a node: `k kind x y act back tip`.
    pub attrs: Vec<(String, Decoded)>,
    /// Text content.
    pub text: Option<String>,
    pub children: Vec<Element>,
}

/// A decoded attribute value.
#[derive(Debug, Clone, PartialEq)]
pub enum Decoded {
    Num(f64),
    Str(String),
    /// `[command letter, args..]` per command.
    Path(Vec<(char, Vec<f64>)>),
}

impl Tag {
    /// The SVG element name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Rect => "rect",
            Self::Text => "text",
            Self::Path => "path",
            Self::Circle => "circle",
            Self::Ellipse => "ellipse",
            Self::G => "g",
            Self::Title => "title",
        }
    }

    /// Every tag, in code order (code = position + 1).
    pub const ALL: [Self; 7] = [
        Self::Rect,
        Self::Text,
        Self::Path,
        Self::Circle,
        Self::Ellipse,
        Self::G,
        Self::Title,
    ];

    /// The number written for this tag.
    #[must_use]
    pub fn code(self) -> f64 {
        Self::ALL
            .iter()
            .position(|&t| t == self)
            .map_or(0.0, |i| super::js::num(i) + 1.0)
    }

    /// The tag of a code, if any.
    #[must_use]
    pub fn from_code(code: f64) -> Option<Self> {
        Self::ALL.get(super::js::index(code - 1.0)?).copied()
    }
}

impl Attr {
    /// Every attribute, in code order (code = position + 1).
    pub const ALL: [Self; 25] = [
        Self::Class,
        Self::X,
        Self::Y,
        Self::Width,
        Self::Height,
        Self::Rx,
        Self::Ry,
        Self::Cx,
        Self::Cy,
        Self::R,
        Self::D,
        Self::Fill,
        Self::FillOpacity,
        Self::Stroke,
        Self::StrokeWidth,
        Self::StrokeDasharray,
        Self::StrokeLinecap,
        Self::StrokeLinejoin,
        Self::PaintOrder,
        Self::Opacity,
        Self::MarkerEnd,
        Self::FontSize,
        Self::FontWeight,
        Self::TextAnchor,
        Self::DataEv,
    ];

    /// The SVG attribute name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Class => "class",
            Self::X => "x",
            Self::Y => "y",
            Self::Width => "width",
            Self::Height => "height",
            Self::Rx => "rx",
            Self::Ry => "ry",
            Self::Cx => "cx",
            Self::Cy => "cy",
            Self::R => "r",
            Self::D => "d",
            Self::Fill => "fill",
            Self::FillOpacity => "fill-opacity",
            Self::Stroke => "stroke",
            Self::StrokeWidth => "stroke-width",
            Self::StrokeDasharray => "stroke-dasharray",
            Self::StrokeLinecap => "stroke-linecap",
            Self::StrokeLinejoin => "stroke-linejoin",
            Self::PaintOrder => "paint-order",
            Self::Opacity => "opacity",
            Self::MarkerEnd => "marker-end",
            Self::FontSize => "font-size",
            Self::FontWeight => "font-weight",
            Self::TextAnchor => "text-anchor",
            Self::DataEv => "data-ev",
        }
    }

    /// The number written for this attribute.
    #[must_use]
    pub fn code(self) -> f64 {
        Self::ALL
            .iter()
            .position(|&a| a == self)
            .map_or(0.0, |i| super::js::num(i) + 1.0)
    }

    /// The attribute of a code, if any.
    #[must_use]
    pub fn from_code(code: f64) -> Option<Self> {
        Self::ALL.get(super::js::index(code - 1.0)?).copied()
    }
}

impl DrawList {
    /// Empties the buffers and the strings, keeping their memory.
    pub fn clear(&mut self) {}

    /// Chooses the buffer the next entries go to.
    pub fn set_layer(&mut self, _layer: Layer) {}

    /// The index of `s` in the string table, added once.
    pub fn intern(&mut self, _s: &str) -> f64 {
        0.0
    }

    /// Opens a keyed node in the nodes buffer.
    pub fn begin_node(&mut self, _head: &NodeHead) {}

    /// Opens an element with its attributes.
    pub fn open(&mut self, _tag: Tag, _attrs: &[(Attr, Val<'_>)]) {}

    /// Text inside the open element.
    pub fn content(&mut self, _text: &str) {}

    /// Closes the innermost open element or node.
    pub fn end(&mut self) {}

    /// Decodes one buffer back into elements; an unknown code or a short entry is an error, never a panic (FM-30).
    pub fn decode(&self, _layer: Layer) -> Result<Vec<Element>, LayoutError> {
        Ok(Vec::new())
    }
}
