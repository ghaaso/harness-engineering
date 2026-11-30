//! What one screen of the plan view is, as plain data: the breadcrumb, the boxes, the lines and their labels. The
//! draw list (`planview::draw`, unit pv-view-2) is made from it; nothing here touches the browser (FM-15).
//!
//! `wires` is the port of `wires()` of the approved drawing (`C:/planview-poc/v2/poc.html`, owner: r58-0039): nodes in
//! written order on one or more rows, the grey rail of the written order, the arrows of the order worked, and a stub at
//! the box edge for every link whose other end is not on the screen (a folded box never hides a link that leaves it).

use serde::Serialize;

/// The four levels, entered like a tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum View {
    /// The group of sessions.
    Group,
    /// One session's plan, part by part.
    Session,
    /// One part, step by step.
    Part,
    /// One step up close.
    Step,
}

/// A place in the view: what a box, a crumb or a zoom link leads to (`href()` of the drawing).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Target {
    /// The level.
    pub view: View,
    /// The session (short id); `None` at the group level.
    pub session: Option<String>,
    /// The part, from 1.
    pub part: Option<u32>,
    /// The step, from 1.
    pub step: Option<u32>,
    /// Everything at once instead of one level at a time.
    pub whole: bool,
}

impl Target {
    /// A target from the drawing's address parts: an empty session and a zero part or step mean none.
    #[must_use]
    pub fn new(view: View, session: &str, part: u32, step: u32, whole: bool) -> Self {
        Self {
            view,
            session: (!session.is_empty()).then(|| session.to_owned()),
            part: (part > 0).then_some(part),
            step: (step > 0).then_some(step),
            whole,
        }
    }
}

/// One crumb of the path back up.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Crumb {
    /// Its words.
    pub label: String,
    /// Where it leads (the last crumb is where the reader is).
    pub target: Target,
}

/// A step's mark: shape first, colour second (`cl()` of the drawing).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Mark {
    /// Done.
    Done,
    /// Ticked done, never marked started.
    DoneOnly,
    /// In progress now.
    Now,
    /// Left in progress.
    Open,
    /// Dropped from the list unfinished.
    Dropped,
    /// Not reached (or next, in a live session).
    Pending,
}

/// What a folded box of steps says about them (`partState()`): it never says done while one of them is not done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Summary {
    /// One of its steps is in progress now.
    Now,
    /// One of its steps was left in progress.
    Open,
    /// Every step done or ticked done, at least one done.
    Done,
    /// Every step ticked done without a start.
    DoneOnly,
    /// No step reached.
    Pending,
    /// Every step dropped.
    Dropped,
    /// Anything else.
    Mixed,
}

/// A box's place: `w` and `h` are `None` where the drawing lets the content size it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Rect {
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub w: Option<f64>,
    /// Height.
    pub h: Option<f64>,
}

/// One step square inside a part box of the whole view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Cell {
    /// The step.
    pub step: u32,
    /// Its mark.
    pub mark: Mark,
    /// A copy of a step carried in unfinished from an earlier part.
    pub ghost: bool,
    /// The step the reader is on.
    pub marked: bool,
}

/// How the list of a part ended (the pill after its last step).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub enum ListEnd {
    /// The list was rewritten: part `part` at `t`.
    Rewritten {
        /// The next part.
        part: u32,
        /// When (ms).
        t: f64,
    },
    /// The session is live and this is still its list.
    Still,
    /// The session went quiet at `t`.
    Quiet {
        /// When (ms), if known.
        t: Option<f64>,
    },
}

/// What a box is and the plan facts it shows.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum BlockKind {
    /// A session of the group (group level).
    Session {
        /// Its place in the group, from 0.
        index: u32,
        /// Running now.
        live: bool,
        /// Its steps' marks, part by part.
        strip: Vec<Vec<Mark>>,
        /// The step ticked done last.
        finished_last: Option<u32>,
        /// The step in progress (or left in progress).
        current: Option<u32>,
        /// The first step not reached.
        next: Option<u32>,
        /// How many more are not reached after `next`.
        more_next: u32,
        /// Quiet, with steps unfinished, and work after the plan was last touched.
        left_behind: bool,
    },
    /// A part of one session's plan (session level).
    Part {
        /// The part.
        part: u32,
        /// What its steps add up to.
        summary: Summary,
        /// The steps it added.
        own: Vec<u32>,
        /// Steps of earlier parts its list carried in unfinished.
        ghosts: Vec<u32>,
        /// Steps of earlier parts its list kept, already done.
        kept_done: Vec<u32>,
    },
    /// A step of one part (part level).
    Step {
        /// The step.
        step: u32,
        /// Its mark.
        mark: Mark,
    },
    /// A step of the part, in the column of the step level.
    StepRow {
        /// The step.
        step: u32,
        /// Its mark.
        mark: Mark,
    },
    /// The pill before a part's first step: when its list was written.
    ListWritten {
        /// The part.
        part: u32,
        /// When (ms).
        t: f64,
    },
    /// The pill after a part's last step.
    ListEnded(ListEnd),
    /// Sessions a box started that are outside the group.
    Outside {
        /// The session, from 0.
        index: u32,
        /// Their titles, as shown.
        titles: Vec<String>,
    },
    /// Steps of earlier parts carried in unfinished, listed under a part's steps.
    CarriedIn {
        /// The steps.
        steps: Vec<u32>,
    },
    /// The measured shape of the step the reader is on (step level).
    StepShape {
        /// The step.
        step: u32,
    },
    /// A session's row (whole view).
    SessionRow {
        /// Its place in the group, from 0.
        index: u32,
        /// Running now.
        live: bool,
    },
    /// A part in a session's row (whole view).
    PartRow {
        /// The part.
        part: u32,
        /// What its steps add up to.
        summary: Summary,
        /// Its steps, then the steps carried in.
        cells: Vec<Cell>,
    },
}

/// A placed box.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Block {
    /// What it is.
    pub kind: BlockKind,
    /// Where.
    pub rect: Rect,
    /// Where a click on it leads.
    pub target: Option<Target>,
    /// The box the reader is on.
    pub selected: bool,
}

/// The colour of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Ink {
    /// Dark (`C.ink2`).
    Dark,
    /// The light grey of the rail (`C.line`).
    Rail,
    /// The grey of helpers and file links (`C.helper`).
    Grey,
}

/// The arrowhead at a line's end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Head {
    /// None.
    None,
    /// Dark (`ah`).
    Dark,
    /// Grey (`ahq`).
    Grey,
}

/// How a line is stroked.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Pen {
    /// Colour.
    pub ink: Ink,
    /// Width.
    pub width: f64,
    /// Dash and gap, if dashed.
    pub dash: Option<[f64; 2]>,
    /// Arrowhead.
    pub head: Head,
}

impl Pen {
    /// `sty({})`: dark, 2.2 wide, solid, a dark head.
    pub const ARROW: Self = Self {
        ink: Ink::Dark,
        width: 2.2,
        dash: None,
        head: Head::Dark,
    };
    /// `{ head: false }`: dark, 2.2 wide, no head.
    pub const BARE: Self = Self {
        ink: Ink::Dark,
        width: 2.2,
        dash: None,
        head: Head::None,
    };
    /// The rail of the written order at `width`.
    #[must_use]
    pub const fn rail(width: f64) -> Self {
        Self {
            ink: Ink::Rail,
            width,
            dash: None,
            head: Head::None,
        }
    }
    /// The dashed grey of a file link.
    pub const FILE: Self = Self {
        ink: Ink::Grey,
        width: 1.8,
        dash: Some([6.0, 5.0]),
        head: Head::Grey,
    };
}

/// One piece of an SVG path, as the drawing writes it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub enum Seg {
    /// `M x y`.
    Move(f64, f64),
    /// `h dx`.
    RightBy(f64),
    /// `V y`.
    VertTo(f64),
    /// `H x`.
    HorizTo(f64),
    /// `C x1 y1 x2 y2 x y`.
    Cubic([f64; 6]),
}

/// A line's shape.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Geom {
    /// A straight line `[x1, y1, x2, y2]`.
    Line([f64; 4]),
    /// A path.
    Path(Vec<Seg>),
}

/// What a line means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum WireKind {
    /// The grey rail: the written order, no arrow.
    Rail,
    /// The order worked, to the next box.
    Worked,
    /// The work jumped ahead (an arc over the boxes).
    Jump,
    /// The work went back (an arc under the boxes).
    Back,
    /// Two steps in progress together (two bare lines).
    Together,
    /// A link into a box from one not on the screen, drawn to the box edge.
    StubIn,
    /// A link out of a box to one not on the screen, drawn to the box edge.
    StubOut,
    /// A session started, or handed over to, a later one.
    Started,
    /// A later session's first message names a file the earlier one wrote.
    FileNamed,
    /// Starts that leave the group, drawn to the box edge.
    Leaving,
    /// A session's row to its first part (whole view).
    Lead,
}

/// One line of the line layer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Wire {
    /// What it means.
    pub kind: WireKind,
    /// Its shape.
    pub geom: Geom,
    /// Its stroke.
    pub pen: Pen,
    /// The links it carries, `(from, to)` as the level numbers its boxes (steps, parts, or sessions from 0).
    pub links: Vec<(i64, i64)>,
}

/// Where a label's text is anchored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Anchor {
    /// At its start.
    Start,
    /// At its middle.
    Middle,
    /// At its end.
    End,
}

/// A label on the line layer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Label {
    /// Anchor point x.
    pub x: f64,
    /// Baseline y.
    pub y: f64,
    /// Its words.
    pub text: String,
    /// Anchor.
    pub anchor: Anchor,
    /// Font size in px.
    pub size: f64,
}

/// One screen of the plan view.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Screen {
    /// Where the reader is.
    pub at: Target,
    /// The path back up, the last crumb being where the reader is.
    pub crumbs: Vec<Crumb>,
    /// One level up; `None` at the top and in the whole view.
    pub up: Option<Target>,
    /// One level at a time, and everything at once, from here.
    pub zoom: [Target; 2],
    /// The boxes, in drawing order.
    pub blocks: Vec<Block>,
    /// The lines, in drawing order.
    pub wires: Vec<Wire>,
    /// The labels of the lines, in drawing order.
    pub labels: Vec<Label>,
}

/// A box the line engine joins: its id at its level and its place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Node {
    /// Its id (`n` of a part or step, or a session's place).
    pub id: i64,
    /// Left.
    pub x: f64,
    /// Top.
    pub y: f64,
    /// Width.
    pub w: f64,
    /// Height.
    pub h: f64,
}

/// A link for the line engine (an edge of `wires()`).
#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    /// From.
    pub a: i64,
    /// To.
    pub b: i64,
    /// What it means when both ends are on the screen.
    pub kind: WireKind,
    /// Its stroke.
    pub pen: Pen,
    /// Where on the box's height a link to the next box runs (`e.f`), if not the screen's default.
    pub f: Option<f64>,
    /// Extra height of its arc (`e.lift`).
    pub lift: f64,
    /// Shift of its arc's start (`e.dx1`).
    pub dx1: f64,
    /// Shift of its arc's end (`e.dx2`).
    pub dx2: f64,
    /// Words on its arc.
    pub label: Option<String>,
    /// Words by the stub when only `b` is on the screen.
    pub in_label: String,
    /// Words by the stub when only `a` is on the screen.
    pub out_label: String,
}

impl Edge {
    /// A dark arrow from `a` to `b`, no words.
    #[must_use]
    pub fn plain(a: i64, b: i64, kind: WireKind) -> Self {
        Self {
            a,
            b,
            kind,
            pen: Pen::ARROW,
            f: None,
            lift: 0.0,
            dx1: 0.0,
            dx2: 0.0,
            label: None,
            in_label: String::new(),
            out_label: String::new(),
        }
    }
}

/// The options of `wires()`.
#[derive(Debug, Clone, Copy)]
pub struct WireOpts {
    /// Small: the whole view's rows (shorter arcs and stubs, no words).
    pub small: bool,
    /// Where on the box's height the rail runs (`o.R`).
    pub rail_at: f64,
    /// Where on the box's height the worked order runs (`o.K`).
    pub work_at: f64,
    /// Draw the rail.
    pub rail: bool,
    /// A box before the first node on the rail.
    pub pre: Option<Node>,
    /// A box after the last node on the rail.
    pub post: Option<Node>,
}

impl WireOpts {
    /// `wires()`'s defaults: rail at 0.78, worked order at 0.16, full size.
    pub const DEFAULT: Self = Self {
        small: false,
        rail_at: 0.78,
        work_at: 0.16,
        rail: true,
        pre: None,
        post: None,
    };
}

/// The output of `wires()`: lines and labels in drawing order.
#[derive(Debug, Default)]
pub struct Lines {
    /// Lines.
    pub wires: Vec<Wire>,
    /// Labels.
    pub labels: Vec<Label>,
}

impl Lines {
    /// A straight line.
    pub fn line(&mut self, kind: WireKind, xy: [f64; 4], pen: Pen, links: Vec<(i64, i64)>) {
        self.wires.push(Wire {
            kind,
            geom: Geom::Line(xy),
            pen,
            links,
        });
    }
    /// A path.
    pub fn path(&mut self, kind: WireKind, segs: Vec<Seg>, pen: Pen, links: Vec<(i64, i64)>) {
        self.wires.push(Wire {
            kind,
            geom: Geom::Path(segs),
            pen,
            links,
        });
    }
    /// A label (`T()`: 12.5 px unless `size` says otherwise).
    pub fn label(&mut self, x: f64, y: f64, text: &str, anchor: Anchor, size: f64) {
        self.labels.push(Label {
            x,
            y,
            text: text.to_owned(),
            anchor,
            size,
        });
    }

    /// `link()` of `wires()`: straight when both ends are at one height going right, else out, down, across and in.
    fn link(
        &mut self,
        a: &Node,
        b: &Node,
        f: f64,
        kind: WireKind,
        pen: Pen,
        links: Vec<(i64, i64)>,
    ) {
        let ya = a.y + a.h * f;
        let yb = b.y + b.h * f;
        let pad = if pen.head == Head::None { 0.0 } else { 3.0 };
        if (ya - yb).abs() < 2.0 && b.x > a.x {
            self.line(kind, [a.x + a.w, ya, b.x - pad, yb], pen, links);
            return;
        }
        let mid = a.y + a.h + (b.y - a.y - a.h) * if f < 0.5 { 0.38 } else { 0.62 };
        let ox = if f < 0.5 { 24.0 } else { 12.0 };
        let segs = vec![
            Seg::Move(a.x + a.w, ya),
            Seg::RightBy(ox),
            Seg::VertTo(mid),
            Seg::HorizTo(b.x - ox),
            Seg::VertTo(yb),
            Seg::HorizTo(b.x - pad),
        ];
        self.path(kind, segs, pen, links);
    }
}

/// `wires(nodes, edges, o)`: the rail through `pre`, the nodes and `post`; each edge between two nodes on the screen as
/// a line to the next box, a pair of lines for steps worked together, a curve between rows, or an arc over (ahead) or
/// under (back); every edge with one end off the screen as a stub at the box edge with its words.
#[must_use]
pub fn wires(nodes: &[Node], edges: &[Edge], o: &WireOpts) -> Lines {
    let mut out = Lines::default();
    let sm = o.small;
    if o.rail {
        let chain: Vec<&Node> = o
            .pre
            .iter()
            .chain(nodes.iter())
            .chain(o.post.iter())
            .collect();
        for pair in chain.windows(2) {
            if let [a, b] = pair {
                out.link(
                    a,
                    b,
                    o.rail_at,
                    WireKind::Rail,
                    Pen::rail(if sm { 4.0 } else { 5.0 }),
                    Vec::new(),
                );
            }
        }
    }
    let place = |id: i64| nodes.iter().position(|n| n.id == id);
    let mut ins: Vec<(i64, Vec<&Edge>)> = Vec::new();
    let mut outs: Vec<(i64, Vec<&Edge>)> = Vec::new();
    for e in edges {
        let ia = place(e.a);
        let ib = place(e.b);
        let a = ia.and_then(|i| nodes.get(i));
        let b = ib.and_then(|i| nodes.get(i));
        let link = vec![(e.a, e.b)];
        match (ia, ib, a, b) {
            (Some(ia), Some(ib), Some(a), Some(b)) => {
                if ia.checked_add(1) == Some(ib) {
                    if e.kind == WireKind::Together {
                        let y = a.y + a.h * o.work_at;
                        out.line(
                            WireKind::Together,
                            [a.x + a.w, y - 3.0, b.x, y - 3.0],
                            Pen::BARE,
                            link.clone(),
                        );
                        out.line(
                            WireKind::Together,
                            [a.x + a.w, y + 3.0, b.x, y + 3.0],
                            Pen::BARE,
                            link,
                        );
                        if !sm {
                            out.label(
                                (a.x + a.w + b.x) / 2.0,
                                y - 9.0,
                                "together",
                                Anchor::Middle,
                                11.5,
                            );
                        }
                    } else {
                        out.link(a, b, e.f.unwrap_or(o.work_at), e.kind, e.pen, link);
                    }
                } else if (a.y - b.y).abs() > 2.0 {
                    let xa = a.x + a.w / 2.0;
                    let xb = b.x + b.w / 2.0;
                    let segs = vec![
                        Seg::Move(xa, a.y + a.h),
                        Seg::Cubic([xa, a.y + a.h + 40.0, xb, b.y - 40.0, xb, b.y - 3.0]),
                    ];
                    out.path(e.kind, segs, e.pen, link);
                } else {
                    arc(&mut out, (ia, a), (ib, b), e, sm, link);
                }
            }
            (None, Some(_), _, Some(_)) => push_to(&mut ins, e.b, e),
            (Some(_), None, Some(_), _) => push_to(&mut outs, e.a, e),
            _ => {}
        }
    }
    let rise = if sm { 13.0 } else { 30.0 };
    for n in nodes {
        let dx = crate::layout::js::min(44.0, n.w * 0.2);
        if let Some((_, into)) = ins.iter().find(|(id, _)| *id == n.id) {
            let x = n.x + dx;
            out.line(
                WireKind::StubIn,
                [x, n.y - rise, x, n.y - 3.0],
                Pen::ARROW,
                into.iter().map(|e| (e.a, e.b)).collect(),
            );
            if !sm {
                for (k, e) in (0_u32..).zip(into.iter()) {
                    out.label(
                        x - 9.0,
                        n.y - rise - 7.0 - f64::from(k) * 16.0,
                        &e.in_label,
                        Anchor::Start,
                        12.5,
                    );
                }
            }
        }
        if let Some((_, from)) = outs.iter().find(|(id, _)| *id == n.id) {
            let x2 = n.x + n.w - dx;
            out.line(
                WireKind::StubOut,
                [x2, n.y, x2, n.y - rise + 3.0],
                Pen::ARROW,
                from.iter().map(|e| (e.a, e.b)).collect(),
            );
            if !sm {
                for (k, e) in (0_u32..).zip(from.iter()) {
                    out.label(
                        x2 + 9.0,
                        n.y - rise - 7.0 - f64::from(k) * 16.0,
                        &e.out_label,
                        Anchor::End,
                        12.5,
                    );
                }
            }
        }
    }
    out
}

fn push_to<'a>(list: &mut Vec<(i64, Vec<&'a Edge>)>, id: i64, e: &'a Edge) {
    if let Some((_, v)) = list.iter_mut().find(|(k, _)| *k == id) {
        v.push(e);
    } else {
        list.push((id, vec![e]));
    }
}

/// An arc between two boxes of one row that are not neighbours in that order: over them when the work went ahead,
/// under them when it went back; higher the more boxes it spans.
fn arc(
    out: &mut Lines,
    (ia, a): (usize, &Node),
    (ib, b): (usize, &Node),
    e: &Edge,
    sm: bool,
    link: Vec<(i64, i64)>,
) {
    let up = ib > ia;
    let span = crate::layout::js::num(ib.abs_diff(ia));
    let hh = (if sm { 15.0 } else { 40.0 }) + (if sm { 6.0 } else { 24.0 }) * (span - 1.0) + e.lift;
    let s = if up { -1.0 } else { 1.0 };
    let x1 = a.x + a.w * if up { 0.7 } else { 0.3 } + e.dx1;
    let x2 = b.x + b.w * if up { 0.3 } else { 0.7 } + e.dx2;
    let y1 = if up { a.y } else { a.y + a.h };
    let y2 = if up { b.y } else { b.y + b.h };
    let segs = vec![
        Seg::Move(x1, y1),
        Seg::Cubic([
            x1,
            y1 + s * hh * 1.33,
            x2,
            y2 + s * hh * 1.33,
            x2,
            y2 + s * 3.0,
        ]),
    ];
    let kind = match e.kind {
        WireKind::Worked | WireKind::Jump | WireKind::Back => {
            if up {
                WireKind::Jump
            } else {
                WireKind::Back
            }
        }
        other => other,
    };
    out.path(kind, segs, e.pen, link);
    if let Some(words) = e.label.as_deref().filter(|w| !w.is_empty() && !sm) {
        out.label(
            (x1 + x2) / 2.0,
            y1 + s * hh + if up { -6.0 } else { 16.0 },
            words,
            Anchor::Middle,
            12.5,
        );
    }
}
