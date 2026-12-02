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
//!
//! A line carries `data-from` and `data-to`: the page keys of the two boxes it joins (`you`, `s:<tag>`, `h:<id>`), so the
//! page reads a line's ends from the list and never works them out from where the line lies (C-092, fp-K7).

use super::error::LayoutError;
use super::js;
use super::text;
use std::collections::HashMap;
use truth::{Basis, Known, Stated, Statement};

/// The class `say` gives a text resting on a worked-out fact: the page's one dash (I9), a dashed underline.
pub const WORKED_OUT_CLASS: &str = "wo";
/// The class `say` gives a text resting on a fact that is not known: its own style, beside the words "not known".
pub const NOT_KNOWN_CLASS: &str = "nk";

/// The class of a mark: none for recorded (drawn plain), the dash for worked out, its own for not known (R-090).
#[must_use]
pub const fn mark_class(mark: Basis) -> Option<&'static str> {
    match mark {
        Basis::Recorded => None,
        Basis::WorkedOut => Some(WORKED_OUT_CLASS),
        Basis::NotKnown => Some(NOT_KNOWN_CLASS),
    }
}

/// An element or node still open in a buffer: where its entry starts, and how many wrappers `say` put round it, which
/// close with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OpenAt {
    layer: Layer,
    at: usize,
    node: bool,
    wraps: usize,
}

/// Where the attributes of an open element end, and where its class value sits if it has one.
struct AttrSpan {
    class_at: Option<usize>,
    end: usize,
}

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
    /// The page key of the box a line leaves.
    DataFrom = 26,
    /// The page key of the box a line goes into.
    DataTo = 27,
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
    /// String table lookup, so a string is added once.
    index: HashMap<String, usize>,
    /// Every statement said into this list (`say`), in order: what `__tool.statements()` gives (C-090).
    statements: Vec<Statement>,
    /// The elements and nodes open now, innermost last.
    open: Vec<OpenAt>,
}

impl DrawList {
    /// Writes `text` as the content of the open element and records it as a statement resting on `under`, the facts it
    /// is drawn from; its mark is the weakest of them, and the text is drawn in that mark's style (R-090, SKILLS-RUN
    /// rule B4). Every text the page shows goes through here; a text with nothing under it is listed with no record and
    /// fails C-090.
    ///
    /// Recorded is drawn plain; worked out gets the class [`WORKED_OUT_CLASS`] (the one dash, I9); not known gets
    /// [`NOT_KNOWN_CLASS`] and the words "not known" ([`text::said`]). The open element is put in a `<g>` whose `<title>`
    /// says how the text is known, for a screen reader (I7); the `<g>` closes when the element does. The `<title>` is not
    /// inside the `<text>`, so the text drawn is exactly the statement's text. Measure [`text::said`], not `text`, before
    /// fitting: it is what is drawn.
    pub fn say(&mut self, text: &str, under: &[Known<()>]) {
        self.say_statement(Statement::new(text, under.to_vec()));
    }

    /// [`say`](Self::say) for a text that states `session`'s starter or status, `fact`: the statement carries what it is
    /// about (`Statement::about`), so C-090 can judge it. The fact joins `under`, so the text is never drawn in a mark
    /// stronger than the fact's own, and a fact that is not known gives no value.
    pub fn say_about<T: Stated>(
        &mut self,
        text: &str,
        under: &[Known<()>],
        session: &str,
        fact: &Known<T>,
    ) {
        self.say_statement(Statement::new(text, under.to_vec()).about(session, fact));
    }

    /// Draws a statement's text in its mark's style as the open element's content, and lists it with the text drawn.
    fn say_statement(&mut self, mut st: Statement) {
        let shown = text::said(&st.text, st.mark);
        if let Some(top) = self.open.last().copied().filter(|o| !o.node) {
            if let Some(class) = mark_class(st.mark) {
                self.add_class(top, class);
            }
            self.wrap_with_title(&text::told(st.mark, &st.under));
        }
        self.content(&shown);
        st.text = shown;
        self.statements.push(st);
    }

    /// Lists a statement the page makes by a mark that is not text (a line from a starter, a status dot), so
    /// `__tool.statements()` gives it with its record and what it is about (C-090). Nothing is drawn here: the mark is.
    pub fn say_by_mark(&mut self, st: Statement) {
        self.statements.push(st);
    }

    /// Adds `class` to the open element `top`: joined to its class if it has one, else as a new attribute.
    fn add_class(&mut self, top: OpenAt, class: &str) {
        let Some(span) = self.attr_span(top) else {
            return;
        };
        match span.class_at {
            Some(pos) => {
                let old = self
                    .buffer(top.layer)
                    .get(pos)
                    .and_then(|&v| js::index(v))
                    .and_then(|i| self.strings.get(i))
                    .filter(|s| !s.is_empty())
                    .cloned();
                let joined = old.map_or_else(|| class.to_string(), |o| format!("{o} {class}"));
                let i = self.intern(&joined);
                if let Some(v) = self.buffer_of_mut(top.layer).get_mut(pos) {
                    *v = i;
                }
            }
            None => {
                let entry = [
                    Attr::Class.code(),
                    ValueKind::Str.value(),
                    self.intern(class),
                ];
                let buf = self.buffer_of_mut(top.layer);
                if span.end > buf.len() {
                    return;
                }
                let tail = buf.split_off(span.end);
                buf.extend(entry);
                buf.extend(tail);
                if let Some(n) = buf.get_mut(top.at.saturating_add(2)) {
                    *n += 1.0;
                }
            }
        }
    }

    /// Reads the attributes of the open element `top`; `None` when its entry is not an `OPEN` or is cut short.
    fn attr_span(&self, top: OpenAt) -> Option<AttrSpan> {
        let buf = self.buffer(top.layer);
        if !js::feq(*buf.get(top.at)?, Code::Open.value()) {
            return None;
        }
        let n = js::index(*buf.get(top.at.checked_add(2)?)?)?;
        let mut at = top.at.checked_add(3)?;
        let mut class_at = None;
        for _ in 0..n {
            let attr = *buf.get(at)?;
            let kind = *buf.get(at.checked_add(1)?)?;
            at = at.checked_add(2)?;
            if js::feq(kind, ValueKind::Num.value()) {
                at = at.checked_add(1)?;
            } else if js::feq(kind, ValueKind::Str.value()) {
                if js::feq(attr, Attr::Class.code()) {
                    class_at = Some(at);
                }
                at = at.checked_add(1)?;
            } else if js::feq(kind, ValueKind::Path.value()) {
                let k = js::index(*buf.get(at)?)?;
                at = at.checked_add(1)?;
                for _ in 0..k {
                    let letter = js::index(*buf.get(at)?)
                        .and_then(|i| u32::try_from(i).ok())
                        .and_then(char::from_u32)?;
                    at = at.checked_add(1)?.checked_add(arg_count(letter)?)?;
                }
            } else {
                return None;
            }
        }
        Some(AttrSpan { class_at, end: at })
    }

    /// Puts the innermost open element in a `<g>` that starts with a `<title>` of `words`; the `<g>` closes with it.
    fn wrap_with_title(&mut self, words: &str) {
        let Some(top) = self.open.last().copied() else {
            return;
        };
        let title = self.intern(words);
        let head = [
            Code::Open.value(),
            Tag::G.code(),
            0.0,
            Code::Open.value(),
            Tag::Title.code(),
            0.0,
            Code::Content.value(),
            title,
            Code::End.value(),
        ];
        let buf = self.buffer_of_mut(top.layer);
        if top.at > buf.len() {
            return;
        }
        let tail = buf.split_off(top.at);
        buf.extend(head);
        buf.extend(tail);
        if let Some(o) = self.open.last_mut() {
            o.at = o.at.saturating_add(head.len());
            o.wraps = o.wraps.saturating_add(1);
        }
    }

    /// The statements said since the last `clear`, in order.
    pub fn statements(&self) -> &[Statement] {
        &self.statements
    }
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
    pub const ALL: [Self; 27] = [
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
        Self::DataFrom,
        Self::DataTo,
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
            Self::DataFrom => "data-from",
            Self::DataTo => "data-to",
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

impl Code {
    /// The number written for this code.
    #[must_use]
    pub fn value(self) -> f64 {
        match self {
            Self::Node => 1.0,
            Self::Open => 2.0,
            Self::End => 3.0,
            Self::Content => 4.0,
        }
    }
}

impl ValueKind {
    /// The number written for this kind.
    #[must_use]
    pub fn value(self) -> f64 {
        match self {
            Self::Num => 1.0,
            Self::Str => 2.0,
            Self::Path => 3.0,
        }
    }
}

impl Seg {
    /// The command letter and its arguments.
    fn parts(&self) -> (char, Vec<f64>) {
        match *self {
            Self::M(x, y) => ('M', vec![x, y]),
            Self::L(x, y) => ('L', vec![x, y]),
            Self::H(x) => ('H', vec![x]),
            Self::V(y) => ('V', vec![y]),
            Self::C(a, b, c, d, e, f) => ('C', vec![a, b, c, d, e, f]),
            Self::Q(a, b, c, d) => ('Q', vec![a, b, c, d]),
            Self::Z => ('Z', Vec::new()),
            Self::RelL(x, y) => ('l', vec![x, y]),
            Self::RelH(x) => ('h', vec![x]),
            Self::RelV(y) => ('v', vec![y]),
            Self::RelA(a, b, c, d, e, f, g) => ('a', vec![a, b, c, d, e, f, g]),
            Self::RelZ => ('z', Vec::new()),
        }
    }
}

/// How many numbers follow a path command letter.
fn arg_count(c: char) -> Option<usize> {
    match c {
        'Z' | 'z' => Some(0),
        'H' | 'V' | 'h' | 'v' => Some(1),
        'M' | 'L' | 'l' => Some(2),
        'Q' => Some(4),
        'C' => Some(6),
        'a' => Some(7),
        _ => None,
    }
}

/// A walk over one buffer that reports a short entry as an error with its position.
struct Reader<'a> {
    buf: &'a [f64],
    at: usize,
    start: usize,
}

impl Reader<'_> {
    fn bad(&self, why: &'static str) -> LayoutError {
        LayoutError::BadList(self.start, why)
    }

    fn next(&mut self) -> Result<f64, LayoutError> {
        let v = self
            .buf
            .get(self.at)
            .copied()
            .ok_or_else(|| self.bad("the entry is cut short"))?;
        self.at = self.at.saturating_add(1);
        Ok(v)
    }

    fn string(&mut self, strings: &[String]) -> Result<String, LayoutError> {
        let v = self.next()?;
        js::index(v)
            .and_then(|i| strings.get(i))
            .cloned()
            .ok_or_else(|| self.bad("a string index is not in the table"))
    }

    fn path(&mut self) -> Result<Vec<(char, Vec<f64>)>, LayoutError> {
        let k = self.next()?;
        let k = js::index(k).ok_or_else(|| self.bad("a path length is not a count"))?;
        let mut segs = Vec::new();
        for _ in 0..k {
            let c = self.next()?;
            let letter = js::index(c)
                .and_then(|i| u32::try_from(i).ok())
                .and_then(char::from_u32)
                .ok_or_else(|| self.bad("a path command is not a letter"))?;
            let n = arg_count(letter).ok_or_else(|| self.bad("a path command is unknown"))?;
            let mut args = Vec::new();
            for _ in 0..n {
                args.push(self.next()?);
            }
            segs.push((letter, args));
        }
        Ok(segs)
    }
}

impl DrawList {
    fn buffer_mut(&mut self) -> &mut Vec<f64> {
        match self.layer {
            Layer::Nodes => &mut self.nodes,
            Layer::Lines => &mut self.lines,
            Layer::Over => &mut self.over,
        }
    }

    fn buffer_of_mut(&mut self, layer: Layer) -> &mut Vec<f64> {
        match layer {
            Layer::Nodes => &mut self.nodes,
            Layer::Lines => &mut self.lines,
            Layer::Over => &mut self.over,
        }
    }

    fn buffer(&self, layer: Layer) -> &[f64] {
        match layer {
            Layer::Nodes => &self.nodes,
            Layer::Lines => &self.lines,
            Layer::Over => &self.over,
        }
    }

    /// Empties the buffers and the strings, keeping their memory.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.lines.clear();
        self.over.clear();
        self.strings.clear();
        self.index.clear();
        self.statements.clear();
        self.open.clear();
        self.layer = Layer::Nodes;
    }

    /// Chooses the buffer the next entries go to.
    pub fn set_layer(&mut self, layer: Layer) {
        self.layer = layer;
    }

    /// The index of `s` in the string table, added once.
    pub fn intern(&mut self, s: &str) -> f64 {
        if let Some(&i) = self.index.get(s) {
            return js::num(i);
        }
        let i = self.strings.len();
        self.strings.push(s.to_string());
        self.index.insert(s.to_string(), i);
        js::num(i)
    }

    /// Opens a keyed node in the nodes buffer.
    pub fn begin_node(&mut self, head: &NodeHead) {
        self.layer = Layer::Nodes;
        self.open.push(OpenAt {
            layer: Layer::Nodes,
            at: self.nodes.len(),
            node: true,
            wraps: 0,
        });
        let entry = [
            Code::Node.value(),
            self.intern(&head.key),
            self.intern(&head.kind),
            head.x,
            head.y,
            self.intern(&head.act),
            if head.back { 1.0 } else { 0.0 },
            self.intern(&head.tip),
        ];
        self.nodes.extend_from_slice(&entry);
    }

    /// Opens an element with its attributes.
    pub fn open(&mut self, tag: Tag, attrs: &[(Attr, Val<'_>)]) {
        let mut entry = vec![Code::Open.value(), tag.code(), js::num(attrs.len())];
        for (attr, val) in attrs {
            entry.push(attr.code());
            match val {
                Val::Num(v) => {
                    entry.push(ValueKind::Num.value());
                    entry.push(*v);
                }
                Val::Str(s) => {
                    entry.push(ValueKind::Str.value());
                    entry.push(self.intern(s));
                }
                Val::Path(segs) => {
                    entry.push(ValueKind::Path.value());
                    entry.push(js::num(segs.len()));
                    for seg in *segs {
                        let (letter, args) = seg.parts();
                        entry.push(f64::from(u32::from(letter)));
                        entry.extend(args);
                    }
                }
            }
        }
        let (layer, at) = (self.layer, self.buffer_mut().len());
        self.open.push(OpenAt {
            layer,
            at,
            node: false,
            wraps: 0,
        });
        self.buffer_mut().extend(entry);
    }

    /// Text inside the open element.
    pub fn content(&mut self, text: &str) {
        let i = self.intern(text);
        self.buffer_mut().extend([Code::Content.value(), i]);
    }

    /// Closes the innermost open element or node, and the wrappers `say` put round it.
    pub fn end(&mut self) {
        let wraps = self.open.pop().map_or(0, |o| o.wraps);
        let buf = self.buffer_mut();
        buf.push(Code::End.value());
        buf.extend(std::iter::repeat_n(Code::End.value(), wraps));
    }

    /// Decodes one buffer back into elements; an unknown code or a short entry is an error, never a panic (FM-30).
    pub fn decode(&self, layer: Layer) -> Result<Vec<Element>, LayoutError> {
        let mut r = Reader {
            buf: self.buffer(layer),
            at: 0,
            start: 0,
        };
        let mut stack: Vec<Element> = Vec::new();
        let mut out: Vec<Element> = Vec::new();
        while r.at < r.buf.len() {
            r.start = r.at;
            let code = r.next()?;
            if js::feq(code, Code::Node.value()) {
                if layer != Layer::Nodes {
                    return Err(r.bad("a node outside the nodes buffer"));
                }
                let mut attrs = Vec::new();
                for name in ["k", "kind"] {
                    attrs.push((name.to_string(), Decoded::Str(r.string(&self.strings)?)));
                }
                for name in ["x", "y"] {
                    attrs.push((name.to_string(), Decoded::Num(r.next()?)));
                }
                attrs.push(("act".to_string(), Decoded::Str(r.string(&self.strings)?)));
                attrs.push(("back".to_string(), Decoded::Num(r.next()?)));
                attrs.push(("tip".to_string(), Decoded::Str(r.string(&self.strings)?)));
                stack.push(Element {
                    tag: "node".to_string(),
                    attrs,
                    ..Element::default()
                });
            } else if js::feq(code, Code::Open.value()) {
                let tag = Tag::from_code(r.next()?).ok_or_else(|| r.bad("an unknown tag"))?;
                let n = r.next()?;
                let n = js::index(n).ok_or_else(|| r.bad("an attribute count is not a count"))?;
                let mut attrs = Vec::new();
                for _ in 0..n {
                    let attr =
                        Attr::from_code(r.next()?).ok_or_else(|| r.bad("an unknown attribute"))?;
                    let kind = r.next()?;
                    let value = if js::feq(kind, ValueKind::Num.value()) {
                        Decoded::Num(r.next()?)
                    } else if js::feq(kind, ValueKind::Str.value()) {
                        Decoded::Str(r.string(&self.strings)?)
                    } else if js::feq(kind, ValueKind::Path.value()) {
                        Decoded::Path(r.path()?)
                    } else {
                        return Err(r.bad("an unknown value kind"));
                    };
                    attrs.push((attr.name().to_string(), value));
                }
                stack.push(Element {
                    tag: tag.name().to_string(),
                    attrs,
                    ..Element::default()
                });
            } else if js::feq(code, Code::End.value()) {
                let done = stack
                    .pop()
                    .ok_or_else(|| r.bad("an end with nothing open"))?;
                match stack.last_mut() {
                    Some(parent) => parent.children.push(done),
                    None => out.push(done),
                }
            } else if js::feq(code, Code::Content.value()) {
                let text = r.string(&self.strings)?;
                let open = stack
                    .last_mut()
                    .ok_or_else(|| r.bad("content with nothing open"))?;
                open.text.get_or_insert_with(String::new).push_str(&text);
            } else {
                return Err(r.bad("an unknown code"));
            }
        }
        if stack.is_empty() {
            Ok(out)
        } else {
            Err(LayoutError::BadList(r.at, "an element is not closed"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> DrawList {
        let mut l = DrawList::default();
        l.begin_node(&NodeHead {
            key: "n1".into(),
            kind: "card".into(),
            x: 1.5,
            y: -2.0,
            act: "a".into(),
            back: true,
            tip: String::new(),
        });
        l.open(
            Tag::Path,
            &[
                (
                    Attr::D,
                    Val::Path(&[
                        Seg::M(1.0, 2.0),
                        Seg::RelA(1.0, 2.0, 0.0, 0.0, 1.0, 3.0, 4.0),
                        Seg::RelZ,
                    ]),
                ),
                (Attr::Fill, Val::Str("none")),
                (Attr::StrokeWidth, Val::Num(1.6)),
            ],
        );
        l.end();
        l.open(Tag::Text, &[(Attr::X, Val::Num(3.0))]);
        l.content("hi <b>");
        l.end();
        l.end();
        l
    }

    #[test]
    fn a_node_round_trips() -> Result<(), LayoutError> {
        let got = sample().decode(Layer::Nodes)?;
        assert_eq!(got.len(), 1);
        let node = got.first().ok_or(LayoutError::BadList(0, "empty"))?;
        assert_eq!(node.tag, "node");
        assert_eq!(node.children.len(), 2);
        let path = node
            .children
            .first()
            .ok_or(LayoutError::BadList(0, "empty"))?;
        assert_eq!(
            path.attrs.first().map(|a| a.1.clone()),
            Some(Decoded::Path(vec![
                ('M', vec![1.0, 2.0]),
                ('a', vec![1.0, 2.0, 0.0, 0.0, 1.0, 3.0, 4.0]),
                ('z', vec![]),
            ]))
        );
        let text = node
            .children
            .get(1)
            .ok_or(LayoutError::BadList(0, "empty"))?;
        assert_eq!(text.text.as_deref(), Some("hi <b>"));
        Ok(())
    }

    #[test]
    fn a_line_carries_the_keys_of_the_two_boxes_it_joins() -> Result<(), LayoutError> {
        let mut l = DrawList::default();
        l.set_layer(Layer::Lines);
        l.open(
            Tag::Path,
            &[
                (Attr::D, Val::Path(&[Seg::M(0.0, 0.0), Seg::V(5.0)])),
                (Attr::DataFrom, Val::Str("s:A")),
                (Attr::DataTo, Val::Str("h:tier")),
            ],
        );
        l.end();
        let got = l.decode(Layer::Lines)?;
        let ends: Vec<(String, Decoded)> = got
            .first()
            .map(|e| {
                e.attrs
                    .iter()
                    .skip_while(|(k, _)| k == "d")
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(
            ends,
            vec![
                ("data-from".to_string(), Decoded::Str("s:A".to_string())),
                ("data-to".to_string(), Decoded::Str("h:tier".to_string())),
            ]
        );
        Ok(())
    }

    #[test]
    fn strings_are_added_once() {
        let mut l = DrawList::default();
        assert!(
            js::feq(l.intern("a"), 0.0)
                && js::feq(l.intern("b"), 1.0)
                && js::feq(l.intern("a"), 0.0)
        );
        assert_eq!(l.strings.len(), 2);
    }

    #[test]
    fn lines_go_to_their_own_buffer() -> Result<(), LayoutError> {
        let mut l = DrawList::default();
        l.set_layer(Layer::Lines);
        l.open(Tag::G, &[]);
        l.end();
        assert!(l.nodes.is_empty());
        assert_eq!(l.decode(Layer::Lines)?.len(), 1);
        assert!(l.decode(Layer::Over)?.is_empty());
        Ok(())
    }

    #[test]
    fn an_unknown_code_is_an_error() {
        let mut l = DrawList::default();
        l.lines.push(9.0);
        assert!(l.decode(Layer::Lines).is_err());
    }

    #[test]
    fn a_short_entry_is_an_error() {
        let mut l = DrawList::default();
        l.lines.extend([2.0, 1.0, 1.0, 2.0]);
        assert!(l.decode(Layer::Lines).is_err());
    }

    #[test]
    fn a_bad_string_index_is_an_error() {
        let mut l = DrawList::default();
        l.lines.extend([4.0, 7.0]);
        assert!(l.decode(Layer::Lines).is_err());
    }

    #[test]
    fn an_unclosed_or_extra_end_is_an_error() {
        let mut l = DrawList::default();
        l.lines.extend([2.0, 6.0, 0.0]);
        assert!(l.decode(Layer::Lines).is_err());
        l.lines.clear();
        l.lines.push(3.0);
        assert!(l.decode(Layer::Lines).is_err());
    }

    #[test]
    fn a_bad_path_command_is_an_error() {
        let mut l = DrawList::default();
        l.lines.extend([2.0, 3.0, 1.0, 11.0, 3.0, 1.0, 88.0, 0.0]);
        assert!(l.decode(Layer::Lines).is_err());
    }

    #[test]
    fn clear_empties_everything() {
        let mut l = sample();
        l.clear();
        assert!(l.nodes.is_empty() && l.strings.is_empty());
        assert!(js::feq(l.intern("x"), 0.0));
    }
}
