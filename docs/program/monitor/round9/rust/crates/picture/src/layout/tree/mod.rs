//! The sessions of the day (draw.js "the sessions of the day", "the tree", "one session"): which sessions are drawn,
//! their sizes, a normal tree with wrapped rows under a parent when the tree is wider than `maxW`, the clock down the
//! side with the owner's absences and the folded quiet stretches (history), and the one-session view with its chain of
//! starters above and what it started beside it. Also the helpers of the opened session (`hs`), which levels 2 and 3
//! read.
//!
//! **Contract for fp-K2 (cards), fp-K7 (lines) and fp-K8 (History)**, written by fp-K1 before the bodies (FM-06):
//! - Who started whom comes only from the state's `starter` with how it is known (R-001, R-090), through
//!   [`boxes::layers`]: the picture's `Session` has no `parent`. [`SessionNode::parent`] is the session on show that a
//!   record says started it (`Known::Recorded` of `Starter::Session`; loops cut as `boxes.rs` cuts them), else `None`;
//!   [`SessionNode::kids`] are the sessions it started, in order of start. Nothing else makes a parent.
//! - All sessions and History (no group, no session opened): [`Tree::shown`] holds the box roots of the opened levels
//!   ([`Tree::levels`]): the first page (one box per session he started, or whose starter is not known or not on show,
//!   in `boxes.rs`'s order), then for each box opened ([`Tree::opened`], from the top) the boxes of what its root
//!   started, one level at a time. A shown node's `kids` hold only its shown children (those of an opened box); its
//!   [`SessionNode::work`] is the box it stands for (members, holder, starter, status, waits and work inside).
//! - A shown node with no parent is a box at the top: a line from him only where `work.starter` is
//!   `Known::Recorded { value: Starter::You, .. }`; a starter not known or not on show is drawn as such, never as a line
//!   from him. A node with a parent hangs under it, joined by a recorded line.
//! - A box's size follows its name and the width on offer only ([`size_box`]: `BOX_W` wide, the name wrapped whole at
//!   15.5 px weight 600 inside 12 px each side, `BOX_PAD + lines x BOX_LINE` high: the name's baselines at 19 + 19 i,
//!   the status line's at `h - 17`); never a status word, a step, helpers or a failure. With the order fixed by the
//!   roots' start, a refresh that changes words moves no box (R-041, C-029).
//! - Several sessions opened together (`group`) and one session opened (`focus`) keep their cards
//!   ([`size_card`]) and the recorded starters above them.
//! - The boxes opened come in through [`lay_tree_opened`]; [`lay_tree`] is the first page with none opened.

use super::boxes::{self, BoxId, BoxLevel, WorkBox};
use super::draw::{Attr, Tag, Val};
use super::error::LayoutError;
use super::input::{Level, SessionState};
use super::js;
use super::parts::{Gap, quiet_gaps};
use super::shapes::{TextSpec, colors, text as put_text};
use super::text::{MeasureText, day_name, dur, fit, hm, tw, wrap};
use super::{Ctx, Out, Put, uniq};
use truth::{Known, Status};

/// One session as the tree lays it out (`n` of draw.js). Indices point into `Tree::all`; `state` into `st.sessions`.
#[derive(Debug, Clone, Default)]
pub struct SessionNode {
    /// Index into `D.sessions`.
    pub session: usize,
    pub id: String,
    pub tag: String,
    pub name: String,
    /// The words that name it in the picture: its title (R-001 as changed), or empty where the layout is the frozen
    /// one and its code names it. The code stays the key of every click, mark and line.
    pub label: String,
    /// Its start; `None` when its times are not known (R-090): no time is written for it.
    pub start: Option<f64>,
    /// `working`, `waiting`, `quiet` or `ended`.
    pub state: String,
    pub open: bool,
    /// Index into `st.sessions`; `None` is `EMPTY`.
    pub x: Option<usize>,
    /// The sessions on show that a record says it started, in order of start (on the first page: only those shown).
    pub kids: Vec<usize>,
    /// The session on show that a record says started it; `None` when the record names him, a session not on show, or
    /// nothing, or the starter is worked out or not known (the module's contract).
    pub parent: Option<usize>,
    /// A box at the top that a line from him comes to: no parent on show, and its start recorded as his
    /// ([`lines::started_by_you`](super::lines::started_by_you), the one test the lines use). Set where the tree is laid.
    pub from_you: bool,
    /// The box it stands for on the first page and in History; `None` in the other views.
    pub work: Option<WorkBox>,
    pub unseen_fail_names: Vec<String>,
    pub fail_ids: Vec<String>,
    pub past_ids: Vec<String>,
    pub past_fail: Vec<String>,
    /// Opened together with others (`n.pick`).
    pub pick: bool,
    pub card: bool,
    pub w: f64,
    pub h: f64,
    pub title_lines: Vec<String>,
    pub report_lines: Vec<String>,
    pub step_line: String,
    pub title_fit: String,
    pub mark: f64,
    pub pill_w: f64,
    pub badge_w: f64,
    /// Helpers running, helpers finished.
    pub hr: f64,
    pub hd: f64,
    pub deep: bool,
    pub heir: Option<usize>,
    pub col: usize,
    pub y: f64,
    pub cx: f64,
    /// Rails: the line's x and the dot's height in the row.
    pub rx: f64,
    pub dy: f64,
    /// A child drawn beside the opened session.
    pub side: bool,
    /// The left edge the cards section drew it at.
    pub x0: f64,
    /// Each hook's worst result for this session, in the order draw.js set them (`n.hookRes`).
    pub hook_res: Vec<(String, String)>,
}

/// A folded quiet stretch and where its band sits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    pub gap: Gap,
    /// Still quiet at `now`.
    pub open: bool,
    pub y: f64,
    /// Its height: one line of words is `BAND_H`; words that wrap inside the band make it taller.
    pub h: f64,
}

/// One helper of the opened session as levels 2 and 3 place it (`q` of draw.js).
#[derive(Debug, Clone, Default)]
pub struct HelperSlot {
    /// Index into the opened session's `helpers`.
    pub helper: usize,
    pub run: bool,
    pub label: String,
    pub w: f64,
    pub hh: f64,
    pub x: f64,
    pub cx: f64,
    pub y: f64,
}

/// What the tree placed, for the sections after it.
#[derive(Debug, Clone, Default)]
pub struct Tree {
    /// The day's sessions on show at the minute, in start order (`all`).
    pub all: Vec<SessionNode>,
    /// Indices into `all` of the sessions drawn, in draw order (`shown`): on the first page and in History the box roots
    /// of the opened levels, level by level.
    pub shown: Vec<usize>,
    /// The levels of boxes on show, from the top: the first page, then the level each opened box opens to.
    pub levels: Vec<BoxLevel>,
    /// The boxes opened, from the top (the steps of the path that named a box at their level).
    pub opened: Vec<BoxId>,
    /// The opened session (`foc`).
    pub focus: Option<usize>,
    /// The sessions opened together (`GRP`).
    pub group: Option<Vec<usize>>,
    /// The opened session's ancestors, oldest first (`foc.anc`).
    pub anc: Vec<usize>,
    /// The opened tag is not there at this minute (`{missing: true}`).
    pub missing: bool,
    pub day0: f64,
    pub rails: bool,
    pub tree_bottom: f64,
    pub tree_l: f64,
    pub tree_r: f64,
    pub x_you: f64,
    pub y_you: f64,
    pub y_bus: f64,
    pub bus_x: f64,
    /// His trunk's x when his boxes do not fit one row: they hang on both sides of it, each reached from the side, and
    /// `x_you` stands over it ([`lay_normal`]); `None` when his line is the bus over one row.
    pub trunk: Option<f64>,
    pub box_x: f64,
    pub margin_x: f64,
    pub max_col: Option<usize>,
    pub bands: Vec<Band>,
    /// The gap between two children in a row where [`fit_rows`] narrowed it; `None` is [`CG`].
    pub kid_gap: Option<f64>,
}

/// Card width of a session that is not waiting, of a waiting one, and the pill's height (draw.js `CW`, `WW`, `PILL_H`).
const CW: f64 = 232.0;
const WW: f64 = 300.0;
const PILL_H: f64 = 26.0;
/// A box grows with its name: a card up to this width, then its name wraps to up to `TITLE_LINES` lines; a pill's name
/// is cut only past `PILL_NAME_W`.
const CARD_MAX_W: f64 = 340.0;
const TITLE_LINES: f64 = 6.0;
const PILL_NAME_W: f64 = 260.0;
/// Height of a folded stretch's band.
pub const BAND_H: f64 = 28.0;
/// Text sizes of a folded stretch in History: larger than the 13 px it had (his point 9); the band is 28 px high.
const BAND_T: f64 = 15.0;
const BAND_P: f64 = 14.0;
/// How much taller a band grows for each further line of its words.
const BAND_LINE: f64 = 24.0;

impl SessionNode {
    /// The words that name this session in a drawn text or a tip.
    #[must_use]
    pub fn shown(&self) -> &str {
        if self.label.is_empty() {
            &self.tag
        } else {
            &self.label
        }
    }
}

/// The words that name a session of the day in a drawn text: its title when the layout draws titles (a session
/// without one is said to have none), else its code.
#[must_use]
pub fn label_of(ctx: &Ctx<'_>, s: &super::input::Session) -> String {
    if !ctx.cfg.titles {
        return s.tag.clone();
    }
    if s.name.trim().is_empty() {
        "A session with no title".to_string()
    } else {
        s.name.clone()
    }
}

impl Tree {
    /// The words that name the session with this code; the code itself where the tree does not hold it.
    #[must_use]
    pub fn label_of_tag<'a>(&'a self, tag: &'a str) -> &'a str {
        self.all
            .iter()
            .find(|n| n.tag == tag)
            .map_or(tag, SessionNode::shown)
    }

    /// A node's number by a reader; `0` for an index that is not there (draw.js would read `undefined`).
    fn val(&self, i: usize, f: fn(&SessionNode) -> f64) -> f64 {
        self.all.get(i).map_or(0.0, f)
    }
}

/// The start of the first shown session whose times are known; `None` when none is.
fn first_known_start(tree: &Tree, shown: &[usize]) -> Option<f64> {
    shown
        .iter()
        .find_map(|&i| tree.all.get(i).and_then(|n| n.start))
}

/// The state of a session at `now` (`n.x`), if it has one.
fn state_of<'a>(ctx: &Ctx<'a>, n: &SessionNode) -> Option<&'a super::input::SessionState> {
    n.x.and_then(|i| ctx.state.sessions.get(i))
}

/// The word the cards read for a session at this minute. The reader's status when it is known; else the state the page
/// made today while the reader does not send a status; else no word at all (`""`), never `"ended"`: a session the
/// data does not describe is not drawn as finished (R-090, his point 10).
fn word_of(x: Option<&SessionState>) -> String {
    let Some(x) = x else { return String::new() };
    match &x.status {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => match value {
            Status::Working => "working",
            Status::WaitsForYou => "waiting",
            Status::Quiet => "quiet",
            Status::Finished | Status::Abandoned => "ended",
        }
        .to_string(),
        Known::NotKnown { .. } => x.state.clone(),
    }
}

/// `hookName(id)`.
fn hook_name(ctx: &Ctx<'_>, id: &str) -> String {
    ctx.day
        .parts
        .get(id)
        .map_or_else(|| id.to_string(), |p| p.name.clone())
}

/// The sessions of the day, who started whom by the records, failures and the opened one(s) (draw.js up to `foc`),
/// with no box opened.
pub fn select_sessions(ctx: &Ctx<'_>) -> Result<Tree, LayoutError> {
    Ok(select_opened(ctx, &[]))
}

/// [`select_sessions`] with the boxes opened along `opened` (the module's contract).
fn select_opened(ctx: &Ctx<'_>, opened: &[BoxId]) -> Tree {
    let cfg = ctx.cfg;
    let day0 = boxes::day_start(cfg.now);
    let on = boxes::on_show_set(&ctx.day.sessions, &ctx.state.sessions, cfg.now);
    let mut list: Vec<(usize, &super::input::Session)> = ctx
        .day
        .sessions
        .iter()
        .enumerate()
        .filter(|(i, _)| on.get(*i).copied().unwrap_or(false))
        .collect();
    list.sort_by(|a, b| a.1.times.cmp_start(&b.1.times));
    // the node of each of the day's sessions on show (`all` is in start order)
    let node_of: std::collections::HashMap<usize, usize> = list
        .iter()
        .enumerate()
        .map(|(k, (si, _))| (*si, k))
        .collect();
    // Now's layers (ts-S7): `cfg.layer` layers of his trees, folded as the pictures fold; else the first page as before
    let layers = match cfg
        .layer
        .filter(|_| !cfg.history && cfg.level == Level::All)
    {
        Some(layer) => boxes::layers_to(
            &ctx.day.sessions,
            &ctx.state.sessions,
            &ctx.day.took_over(),
            layer,
            cfg.now,
        ),
        None => boxes::layers(
            &ctx.day.sessions,
            &ctx.state.sessions,
            &ctx.day.took_over(),
            opened,
            cfg.now,
        ),
    };
    let mut all: Vec<SessionNode> = Vec::with_capacity(list.len());
    for (si, s) in &list {
        let x = ctx.state.sessions.iter().rposition(|t| t.id == s.id);
        let xs = x.and_then(|i| ctx.state.sessions.get(i));
        let state = word_of(xs);
        let failed: Vec<&super::input::Mark> = xs
            .map(|t| t.marks.iter().filter(|m| m.result == "failed").collect())
            .unwrap_or_default();
        let unseen = uniq(failed.iter().map(|m| hook_name(ctx, &m.part)).collect());
        let past_ids: Vec<String> = if cfg.history {
            cfg.failed_earlier
                .as_ref()
                .map(|f| f.get(&s.id).cloned().unwrap_or_default())
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let past_fail = uniq(past_ids.iter().map(|p| hook_name(ctx, p)).collect())
            .into_iter()
            .filter(|n| !unseen.contains(n))
            .collect();
        all.push(SessionNode {
            session: *si,
            id: s.id.clone(),
            tag: s.tag.clone(),
            name: s.name.clone(),
            label: if cfg.titles {
                label_of(ctx, s)
            } else {
                String::new()
            },
            start: s.times.start(),
            open: matches!(state.as_str(), "working" | "waiting" | "quiet"),
            state,
            x,
            parent: layers
                .starter
                .get(*si)
                .copied()
                .flatten()
                .and_then(|p| node_of.get(&p).copied()),
            fail_ids: uniq(failed.iter().map(|m| m.part.clone()).collect()),
            unseen_fail_names: unseen,
            past_ids,
            past_fail,
            ..SessionNode::default()
        });
    }
    let links: Vec<(usize, usize)> = all
        .iter()
        .enumerate()
        .filter_map(|(k, n)| n.parent.map(|p| (p, k)))
        .collect();
    for (p, k) in links {
        if let Some(n) = all.get_mut(p) {
            n.kids.push(k);
        }
    }
    let opened = layers
        .levels
        .last()
        .map(|l| l.path.clone())
        .unwrap_or_default();
    let mut tree = Tree {
        all,
        day0,
        levels: layers.levels,
        opened,
        y_you: -78.0,
        y_bus: -34.0,
        ..Tree::default()
    };
    if cfg.level == Level::Session
        && let Some(asked) = cfg.group.as_ref().filter(|g| g.len() > 1)
    {
        let g: Vec<usize> = tree
            .all
            .iter()
            .enumerate()
            .filter(|(_, n)| asked.contains(&n.tag))
            .map(|(k, _)| k)
            .collect();
        if g.len() >= 2 {
            tree.group = Some(g);
        }
    }
    if matches!(cfg.level, Level::Session | Level::Files) && tree.group.is_none() {
        tree.focus = tree.all.iter().position(|n| n.tag == cfg.open);
        tree.missing = tree.focus.is_none();
    }
    tree
}

/// Width of a box on the first page and in History (the approved picture's boxes); it narrows only to fit the page.
pub const BOX_W: f64 = 240.0;
/// The narrowest a box of the first page or History is made: picture 13's children, about 145 px with their names on
/// up to three lines, the narrowest box any approved picture draws.
pub const BOX_MIN_W: f64 = 145.0;
/// A box's height besides its name: the room above the name, its status line and the room below (the approved
/// picture: 76 px for a name on two lines).
pub const BOX_PAD: f64 = 38.0;
/// The height of one line of a box's name.
pub const BOX_LINE: f64 = 19.0;

/// The size of a box of the first page or History, at most `cap` wide: from its name and the width alone, so a changed
/// status word, step, helper count or failure never changes it (R-041; the module's contract). The name wraps whole.
pub fn size_box(ctx: &Ctx<'_>, n: &mut SessionNode, cap: f64) {
    let m = ctx.measure;
    n.card = true;
    n.w = js::max(BOX_MIN_W, js::min(BOX_W, cap));
    n.title_lines = wrap(m, &n.name, 15.5, 600.0, n.w - 24.0, 40.0);
    n.report_lines.clear();
    n.step_line.clear();
    let xs = state_of(ctx, n);
    n.hr = xs.map_or(0.0, |x| js::num(x.helpers_running.len()));
    n.hd = xs.map_or(0.0, |x| x.helpers_done);
    n.h = BOX_PAD + js::num(n.title_lines.len()) * BOX_LINE + super::cards::face_extra(ctx, n);
}

/// `sizeCard(n)`.
pub fn size_card(ctx: &Ctx<'_>, n: &mut SessionNode) {
    let page = ctx.cfg.max_w.filter(|w| js::truthy(*w)).unwrap_or(1e9);
    size_card_within(ctx, n, page);
}

/// Narrowest a card is made to wrap its name into.
const CARD_MIN_W: f64 = 150.0;

/// `sizeCard` for a card that may be at most `cap` wide: the name wraps inside the card, whole, rather than the card
/// standing wider than the page.
pub fn size_card_within(ctx: &Ctx<'_>, n: &mut SessionNode, cap: f64) {
    let m = ctx.measure;
    let cap = js::max(CARD_MIN_W, js::min(CARD_MAX_W, cap));
    let squeezed = tw(m, &n.name, 15.5, 600.0) + 24.0 > cap;
    let waiting = n.state == "waiting";
    n.card = true;
    let base = if waiting { WW } else { CW };
    n.w = js::min(js::max(base, tw(m, &n.name, 15.5, 600.0) + 24.0), cap);
    let max_lines = if squeezed && cap < CARD_MAX_W {
        40.0
    } else {
        TITLE_LINES
    };
    n.title_lines = wrap(m, &n.name, 15.5, 600.0, n.w - 24.0, max_lines);
    let mut h = 37.0 + js::num(n.title_lines.len()) * 19.0;
    let xs = state_of(ctx, n);
    if waiting {
        let report = xs
            .and_then(|x| x.wait.as_ref())
            .map_or("", |w| w.report.as_str());
        n.report_lines = wrap(m, &format!("“{report}”"), 13.5, 400.0, n.w - 24.0, 4.0);
        h += 3.0 + js::num(n.report_lines.len()) * 17.0;
    } else {
        let step = xs.map_or("", |x| x.step.as_str());
        n.step_line = if n.open && !step.is_empty() {
            fit(m, step, 13.5, 400.0, n.w - 24.0)
        } else {
            String::new()
        };
        if !n.step_line.is_empty() || n.open {
            h += 19.0;
        }
    }
    n.hr = xs.map_or(0.0, |x| js::num(x.helpers_running.len()));
    n.hd = xs.map_or(0.0, |x| x.helpers_done);
    if js::truthy(n.hr) || n.open {
        h += 19.0;
    }
    h += 9.0;
    if !n.unseen_fail_names.is_empty() {
        h += 9.0;
    }
    n.h = h;
}

/// `sizePill(n)`.
pub fn size_pill(ctx: &Ctx<'_>, n: &mut SessionNode) {
    let m = ctx.measure;
    n.card = false;
    n.h = PILL_H;
    n.title_fit = fit(m, &n.name, 13.0, 400.0, PILL_NAME_W);
    n.mark = if !n.unseen_fail_names.is_empty() || !n.past_fail.is_empty() {
        17.0
    } else if n.open {
        15.0
    } else {
        0.0
    };
    let code_w = if ctx.cfg.titles {
        0.0
    } else {
        tw(m, &n.tag, 13.0, 700.0) + 7.0
    };
    n.pill_w = 10.0 + n.mark + code_w + tw(m, &n.title_fit, 13.0, 400.0) + 11.0;
    n.badge_w = if n.unseen_fail_names.is_empty() {
        0.0
    } else {
        let t = format!("{} failed", n.unseen_fail_names.join(", "));
        7.0 + tw(m, &t, 13.0, 600.0)
    };
    n.w = n.pill_w + n.badge_w;
}

/// Gap between two sibling blocks in a row (draw.js `CG`), and the widest gap between two children in a row. The
/// approved pictures (r58-1012) show less: picture 01 about 15 px between its 210 px boxes, picture 13 about 9 px
/// between its 145 px boxes. Those were squeezed to keep a row whole; he finds the boxes crowded (tt2-0011), so a row
/// keeps this wider gap as long as narrower boxes keep it whole ([`fit_rows`]): picture 13's eleven children fit
/// 1870 px at 145 px with 26 px gaps.
const CG: f64 = 26.0;
/// The narrowest gap between two children in a row: picture 13's, the least any approved picture shows. Reached only
/// where boxes at [`BOX_MIN_W`] with the full gap would wrap ([`fit_rows`]).
const KID_MIN_GAP: f64 = 9.0;
/// How far a wrapped row starts to the right of its parent's line, so no box stands on the line.
const INDENT: f64 = 14.0;
/// Gap from a card to the row of its children. The pictures leave 43 px under a box with one child (picture 13, the
/// side chat under its starter) and 69 to 90 px over a row hung from a bar (pictures 13 and 01). 44 holds what a line
/// needs there: the band under the parent no other line runs in (`UNDER`, 16), the arrow's reach above the child
/// (`ARROW_REACH`, 14), and the bar between them, its own 14 px clear of both; 26 (draw.js) left the bar 10 px from the
/// arrow and read as crowded (tt2-0011).
const KIDS_GAP: f64 = 44.0;
/// Gap between two rows of cards that wrap or stand one under another (roots, the rest below his boxes): a card's room
/// for a line turning in between (`lines::GAP_ROW` is its middle); the pictures' rows of boxes and fold rows stand 26
/// to 28 px apart (pictures 12 and 01).
const CARD_GAP: f64 = 26.0;
/// Gap from a pill to the row of its children.
const PILL_GAP: f64 = 12.0;
/// Gap between two wrapped rows of children.
const ROW_GAP: f64 = 12.0;
/// The band under a box's bottom edge that no line it does not start from runs in (the router's `UNDER`): a line
/// nearer under a box reads as started by it (the 22:00 design gate read History's feeds 12 px under a box so).
pub const UNDER: f64 = 16.0;
/// How far the arrow of a line reaches above the top of the box it goes into (the marker `ar`: 7 strokes of 2 px).
const ARROW_REACH: f64 = 14.0;
/// The gap above a box his line comes into from his trunk (History's column, the rows his boxes hang in): the band
/// under whatever stands above it, the arrow's reach, and room between them, so his line turns toward the box in the
/// lower part of the gap, nearer the box it goes into, and runs under no other box (R-001, R-090; his point 10).
const FEED_GAP: f64 = UNDER + ARROW_REACH + 6.0;

/// Where one block's boxes stand, relative to the block's top left: node, box centre, top.
type Placed = Vec<(usize, f64, f64)>;

/// A node and everything below it laid out as one block (a tree of its own).
#[derive(Debug, Default)]
struct Block {
    w: f64,
    h: f64,
    placed: Placed,
}

impl Tree {
    /// How far a node's box reaches left and right of its centre (a pill's failure badge hangs to the right).
    fn reach(&self, i: usize) -> (f64, f64) {
        self.all.get(i).map_or((0.0, 0.0), |n| {
            let a = if n.card { n.w / 2.0 } else { n.pill_w / 2.0 };
            (a, n.w - a)
        })
    }

    /// Height of a node with the failure label hung under a card. A box of the first page keeps its own height: what
    /// marks a failure on it stays inside the gap below it, so a failure moves nothing (R-041).
    fn extent_h(&self, i: usize) -> f64 {
        self.all.get(i).map_or(0.0, |n| {
            n.h + if n.work.is_none() && n.card && !n.unseen_fail_names.is_empty() {
                14.0
            } else {
                0.0
            }
        })
    }

    /// The room a parent leaves above its children.
    fn gap_below(&self, i: usize) -> f64 {
        if self.all.get(i).is_some_and(|n| n.card) {
            KIDS_GAP
        } else {
            PILL_GAP
        }
    }

    /// The gap between two children in a row: [`CG`] unless [`fit_rows`] narrowed it to keep the rows whole.
    fn kid_gap(&self) -> f64 {
        self.kid_gap.unwrap_or(CG)
    }

    /// The width of the children of `i` side by side in one row, with the gaps between.
    fn kids_row_w(&self, i: usize, depth: usize) -> f64 {
        let kids: &[usize] = self.all.get(i).map_or(&[], |n| n.kids.as_slice());
        kids.iter()
            .map(|&k| self.ideal_w(k, depth.saturating_add(1)))
            .sum::<f64>()
            + self.kid_gap() * js::num(kids.len().saturating_sub(1))
    }

    /// The width of a block with all of its children in one row (no wrapping anywhere below).
    fn ideal_w(&self, i: usize, depth: usize) -> f64 {
        let (a, r) = self.reach(i);
        if depth > self.all.len() || self.all.get(i).is_none_or(|n| n.kids.is_empty()) {
            return a + r;
        }
        js::max(a + r, self.kids_row_w(i, depth))
    }

    /// A node and the sessions below it in at most `avail` width. Children stand in one row under their parent, the
    /// parent above the middle of them (a normal tree). When the row would be wider than `avail` they wrap: the
    /// parent at the left, its line down the left side, and the children in rows to the right of that line, each row
    /// as wide as fits. A box is never narrower than itself, so one wider than `avail` still stands alone.
    fn block(&self, i: usize, avail: f64, depth: usize) -> Block {
        let (a, r) = self.reach(i);
        let kids: Vec<usize> = self.all.get(i).map_or_else(Vec::new, |n| n.kids.clone());
        let own_h = self.extent_h(i);
        if kids.is_empty() || depth > self.all.len() {
            return Block {
                w: a + r,
                h: own_h,
                placed: vec![(i, a, 0.0)],
            };
        }
        let top = self.val(i, |n| n.h) + self.gap_below(i);
        let gap = self.kid_gap();
        let mut placed: Placed = Vec::new();
        if self.kids_row_w(i, depth) <= avail {
            let mut x = 0.0_f64;
            let (mut first_cx, mut last_cx, mut h) = (0.0_f64, 0.0_f64, 0.0_f64);
            for (n, &k) in kids.iter().enumerate() {
                let w = self.ideal_w(k, depth.saturating_add(1));
                let b = self.block(k, w, depth.saturating_add(1));
                let kcx = b.placed.first().map_or(0.0, |p| p.1);
                if n == 0 {
                    first_cx = x + kcx;
                }
                last_cx = x + kcx;
                h = js::max(h, b.h);
                for (ni, cx, y) in b.placed {
                    placed.push((ni, x + cx, y + top));
                }
                x += b.w + gap;
            }
            let rows_w = js::max(0.0, x - gap);
            let pcx = (first_cx + last_cx) / 2.0;
            let shift = js::max(0.0, a - pcx);
            for p in &mut placed {
                p.1 += shift;
            }
            placed.insert(0, (i, pcx + shift, 0.0));
            return Block {
                w: js::max(rows_w + shift, pcx + shift + r),
                h: js::max(own_h, top + h),
                placed,
            };
        }
        let x0 = a + INDENT;
        let room = js::max(0.0, avail - x0);
        let (mut x, mut y, mut row_h, mut width) = (0.0_f64, top, 0.0_f64, a + r);
        let mut row_card = false;
        for &k in &kids {
            let b = self.block(k, room, depth.saturating_add(1));
            if x > 0.0 && x + b.w > room {
                y += row_h + if row_card { CARD_GAP } else { ROW_GAP };
                x = 0.0;
                row_h = 0.0;
                row_card = false;
            }
            row_h = js::max(row_h, b.h);
            row_card = row_card || self.all.get(k).is_some_and(|n| n.card);
            width = js::max(width, x0 + x + b.w);
            for (ni, cx, by) in b.placed {
                placed.push((ni, x0 + x + cx, y + by));
            }
            x += b.w + gap;
        }
        placed.insert(0, (i, a, 0.0));
        Block {
            w: width,
            h: js::max(own_h, y + row_h),
            placed,
        }
    }
}

/// How the roots stand. `Rows`: side by side, wrapping into rows at the width (Now). `Clock` (History): one under
/// another in order of start, and what an opened box holds one under another below it, so the clock down the side
/// writes every box's own time on its own row, in order, and a folded stretch always falls between two rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Arrange {
    Rows,
    Clock,
}

/// Where the roots' blocks stand, relative to the top left of the part they make: the nodes placed, its width, its bottom.
struct Part {
    placed: Placed,
    w: f64,
    bottom: f64,
}

impl Tree {
    /// `roots` side by side from the left, starting at `y0`, wrapping into a new row when the next block passes `avail`
    /// (`clock`: one under another). Each block is given at most `avail` (on the clock its root's own width).
    fn wrap_roots(&self, roots: &[usize], avail: f64, clock: bool, y0: f64) -> Part {
        let mut placed: Placed = Vec::new();
        let (mut x, mut y, mut row_h, mut w) = (0.0_f64, y0, 0.0_f64, 0.0_f64);
        for &r in roots {
            // on the clock a block is given only its root's own width: what it opened wraps one under another
            let room = if clock {
                let (a, rr) = self.reach(r);
                a + rr
            } else {
                js::min(self.ideal_w(r, 0), avail)
            };
            let b = self.block(r, room, 0);
            if x > 0.0 && (clock || x + b.w > avail) {
                // on the clock his line comes into a box from his trunk beside the column: [`FEED_GAP`] above it
                let fed = clock && self.all.get(r).is_some_and(|n| n.from_you);
                y += row_h + if fed { FEED_GAP } else { CARD_GAP };
                x = 0.0;
                row_h = 0.0;
            }
            for (ni, cx, by) in b.placed {
                placed.push((ni, x + cx, y + by));
            }
            row_h = js::max(row_h, b.h);
            w = js::max(w, x + b.w);
            x += b.w + CG;
        }
        Part {
            placed,
            w,
            bottom: y + row_h,
        }
    }

    /// His boxes when they do not fit one row: hung in rows on both sides of his trunk, the first on the left, the next
    /// on the right, each block's near edge `stub` from the trunk, so his line reaches each box from the side and runs
    /// past no box it does not end at (the trunk's channel holds no box). One column, right of the trunk, when two do
    /// not fit, or when a block would wrap its children in half the width and not in the whole (pictures 01 and 13
    /// keep each row of children whole). The stub is half the width left over, kept between `CG / 2` and `CG`.
    /// Returns the part and the trunk's x in it.
    fn hang(&self, his: &[usize], avail: f64) -> (Part, f64) {
        let half = js::max(0.0, (avail - CG) / 2.0);
        let blocks: Vec<Block> = his
            .iter()
            .map(|&r| self.block(r, js::min(self.ideal_w(r, 0), half), 0))
            .collect();
        let widest = |bs: &[Block], side: usize, step: usize| {
            bs.iter()
                .skip(side)
                .step_by(step)
                .map(|b| b.w)
                .fold(0.0, js::max)
        };
        let (wl, wr) = (widest(&blocks, 0, 2), widest(&blocks, 1, 2));
        let room = js::max(0.0, avail - CG / 2.0);
        let wraps_in_half = his.iter().any(|&r| {
            let w = self.ideal_w(r, 0);
            w > half + 0.5 && w <= room + 0.5
        });
        let two = wl <= half + 0.5 && wr <= half + 0.5 && !wraps_in_half;
        let blocks = if two {
            blocks
        } else {
            his.iter()
                .map(|&r| self.block(r, js::min(self.ideal_w(r, 0), room), 0))
                .collect()
        };
        let (trunk, stub, w) = if two {
            let stub = js::min(CG, js::max(CG / 2.0, (avail - wl - wr) / 2.0));
            (wl + stub, stub, wl + 2.0 * stub + wr)
        } else {
            let all_w = widest(&blocks, 0, 1);
            let stub = js::min(CG, js::max(CG / 2.0, avail - all_w));
            (0.0, stub, stub + all_w)
        };
        let per_row = if two { 2 } else { 1 };
        let mut placed: Placed = Vec::new();
        let mut y = 0.0_f64;
        for row in blocks.chunks(per_row) {
            let mut row_h = 0.0_f64;
            for (k, b) in row.iter().enumerate() {
                let x = if two && k == 0 {
                    trunk - stub - b.w
                } else {
                    trunk + stub
                };
                for &(ni, cx, by) in &b.placed {
                    placed.push((ni, x + cx, y + by));
                }
                row_h = js::max(row_h, b.h);
            }
            // every row below the first is fed from the trunk: [`FEED_GAP`] above it
            y += row_h + FEED_GAP;
        }
        let bottom = js::max(0.0, y - FEED_GAP);
        (Part { placed, w, bottom }, trunk)
    }

    /// The roots of `Arrange::Rows`. The span of his line holds only the boxes it comes to (R-001, R-090; his point 10):
    /// the rest (a starter not on show or not known) stand outside it, each group in its order. When every root fits
    /// one row, the rest stand at its left and his boxes at its right under the bus. Else his boxes stand first, in one
    /// row under the bus when they fit it, else hung on both sides of his trunk ([`Tree::hang`]), centred over the
    /// picture, and the rest stand in the rows below the last of his, which his line never reaches. Returns the part and
    /// his trunk's x in it, if any.
    fn lay_rows(&self, roots: &[usize], avail: f64) -> (Part, Option<f64>) {
        let (his, rest): (Vec<usize>, Vec<usize>) = roots
            .iter()
            .partition(|&&i| self.all.get(i).is_some_and(|n| n.from_you));
        let row_w = |rs: &[usize]| {
            rs.iter()
                .map(|&r| self.block(r, js::min(self.ideal_w(r, 0), avail), 0).w)
                .sum::<f64>()
                + CG * js::num(rs.len().saturating_sub(1))
        };
        if his.is_empty() || row_w(roots) <= avail {
            let order: Vec<usize> = rest.iter().chain(&his).copied().collect();
            return (self.wrap_roots(&order, avail, false, 0.0), None);
        }
        let (mut part, trunk) = if his.len() < 2 || row_w(&his) <= avail {
            (self.wrap_roots(&his, avail, false, 0.0), None)
        } else {
            let (p, t) = self.hang(&his, avail);
            (p, Some(t))
        };
        let below = (!rest.is_empty())
            .then(|| self.wrap_roots(&rest, avail, false, part.bottom + CARD_GAP));
        let w = js::max(part.w, below.as_ref().map_or(0.0, |b| b.w));
        let off = (w - part.w) / 2.0;
        for p in &mut part.placed {
            p.1 += off;
        }
        if let Some(b) = below {
            part.placed.extend(b.placed);
            part.bottom = b.bottom;
        }
        part.w = w;
        (part, trunk.map(|t| t + off))
    }
}

/// Puts the shown sessions in a normal tree: roots in rows (see [`Tree::lay_rows`]; on the clock one under another), each
/// with its children below it (see `Tree::block`). Sets `y`, `cx` (centred on 0), `tree_l`, `tree_r`, `tree_bottom` and
/// `trunk`. No rails and no sideways scroll for any box that fits. `avail` is the width the picture may have; `arrange`
/// says how the roots stand.
fn lay_normal(tree: &mut Tree, avail: f64, arrange: Arrange) {
    let mut roots: Vec<usize> = tree
        .shown
        .iter()
        .copied()
        .filter(|&i| tree.all.get(i).is_some_and(|n| n.parent.is_none()))
        .collect();
    let (part, trunk) = if arrange == Arrange::Clock {
        // stable; a start that is not known orders after every known one (R-090: no time is made up for it)
        let start = |i: usize| tree.all.get(i).and_then(|n| n.start).unwrap_or(f64::NAN);
        roots.sort_by(|&a, &b| js::cmp_num(start(a), start(b)));
        // his trunk runs down beside the column, `CG` right of its widest block, so it passes no box nearer than that
        // and each line from him turns off it into the top of its own box in the gap above that box ([`FEED_GAP`])
        let his = roots
            .iter()
            .any(|&i| tree.all.get(i).is_some_and(|n| n.from_you));
        let part = tree.wrap_roots(&roots, avail, true, 0.0);
        let trunk = his.then_some(part.w + CG);
        (part, trunk)
    } else {
        tree.lay_rows(&roots, avail)
    };
    let tree_w = part.w;
    for (ni, cx, y) in part.placed {
        if let Some(n) = tree.all.get_mut(ni) {
            n.cx = cx - tree_w / 2.0;
            n.y = y;
        }
    }
    tree.trunk = trunk.map(|t| t - tree_w / 2.0);
    tree.tree_l = -tree_w / 2.0;
    tree.tree_r = tree_w / 2.0;
    tree.tree_bottom = part.bottom;
}

/// Makes room for each folded quiet stretch: the band stands above the first session that started after it, and that
/// session and everything level with or below it move down. A stretch after the last session stands under the tree.
/// The sessions stay a tree; only the clock down the side reads their times. Each band is as tall as its words need
/// once they wrap inside it ([`band_words`]).
fn place_bands(ctx: &Ctx<'_>, tree: &mut Tree, gaps: &[Band]) {
    let (bx0, right) = band_span(tree);
    let tall = |g: &Band| -> f64 { band_words(ctx, g, right - bx0 - 16.0).h() };
    let shown = tree.shown.clone();
    let mut bands: Vec<Band> = Vec::new();
    let mut bottom = tree.tree_bottom;
    let first_start = first_known_start(tree, &shown);
    for g in gaps {
        let edge = g.gap.to - 0.05;
        let top = shown
            .iter()
            .filter(|&&i| {
                tree.all
                    .get(i)
                    .and_then(|n| n.start)
                    .is_some_and(|s| s >= edge)
            })
            .map(|&i| tree.val(i, |n| n.y))
            .reduce(js::min);
        let h = tall(g);
        // a box his line comes into from his trunk keeps [`FEED_GAP`] under the band, as under a box
        let fed = top.is_some_and(|t| {
            shown
                .iter()
                .filter_map(|&i| tree.all.get(i))
                .any(|n| n.from_you && js::feq(n.y, t))
        });
        let room = 12.0 + h + if fed { FEED_GAP } else { 14.0 };
        match top {
            Some(t) => {
                if first_start.is_some_and(|s| s < edge) {
                    for &i in &shown {
                        if let Some(n) = tree.all.get_mut(i)
                            && n.y >= t
                        {
                            n.y += room;
                        }
                    }
                    bands.push(Band {
                        y: t + 12.0,
                        h,
                        ..*g
                    });
                    bottom += room;
                }
            }
            None => {
                bands.push(Band {
                    y: bottom + 12.0,
                    h,
                    ..*g
                });
                bottom += 12.0 + h;
            }
        }
    }
    tree.bands = bands;
    tree.tree_bottom = bottom;
}

/// The whole tree section: everything from the sessions of the day to the one-session view, with the clock nodes
/// (`tm:`, `aw:`, `band:`, `bandt:`) put into `out`; no box opened.
pub fn lay_tree(ctx: &Ctx<'_>, out: &mut Out) -> Result<Tree, LayoutError> {
    lay_tree_opened(ctx, out, &[])
}

/// [`lay_tree`] with the boxes opened along `opened`, from the top (`OpenedBoxes::path` of the page): each opened box's
/// level hangs under it, one level at a time (the module's contract).
pub fn lay_tree_opened(
    ctx: &Ctx<'_>,
    out: &mut Out,
    opened: &[BoxId],
) -> Result<Tree, LayoutError> {
    let mut tree = select_opened(ctx, opened);
    if tree.missing {
        return Ok(Tree {
            missing: true,
            ..Tree::default()
        });
    }
    if tree.focus.is_some() {
        lay_focus(ctx, &mut tree);
        return Ok(tree);
    }
    lay_all(ctx, &mut tree, out);
    Ok(tree)
}

/// Lays the tree out in `avail` width. Where a wrapped row still leaves a card past the width, that card is made
/// narrower (its name wraps inside it, whole) and the tree is laid out again, until nothing is past the width or
/// the cards are at their narrowest.
fn narrow_cards_to_fit(ctx: &Ctx<'_>, tree: &mut Tree, avail: f64, arrange: Arrange) {
    for _ in 0..12 {
        lay_normal(tree, avail, arrange);
        let limit = tree.tree_l + avail;
        let mut over: Vec<(usize, f64)> = Vec::new();
        for &i in &tree.shown {
            if let Some(n) = tree.all.get(i).filter(|n| n.card) {
                let past = n.cx + n.w / 2.0 - limit;
                if past > 0.5 && n.w > CARD_MIN_W + 0.5 {
                    over.push((i, past));
                }
            }
        }
        if over.is_empty() {
            return;
        }
        for (i, past) in over {
            if let Some(n) = tree.all.get_mut(i) {
                let cap = n.w - past;
                if n.work.is_some() {
                    size_box(ctx, n, cap);
                } else {
                    size_card_within(ctx, n, cap);
                }
            }
        }
    }
    lay_normal(tree, avail, arrange);
}

/// Whether every row of children stands whole: the children on show of each shown session all at one height.
fn rows_whole(tree: &Tree) -> bool {
    tree.shown.iter().filter_map(|&i| tree.all.get(i)).all(|n| {
        let mut ys = n.kids.iter().filter_map(|&k| tree.all.get(k)).map(|k| k.y);
        match ys.next() {
            None => true,
            Some(y0) => ys.all(|y| js::feq(y, y0)),
        }
    })
}

/// Sizes every child box on show (a box with a parent on show) at most `cap` wide. The roots keep their width, and so
/// does a fold's row, whose words the cards size (pictures 01 and 12 draw it as wide as its words).
fn size_kids(ctx: &Ctx<'_>, tree: &mut Tree, cap: f64) {
    let folds: Vec<&BoxId> = tree
        .levels
        .iter()
        .flat_map(|l| &l.folds)
        .map(|f| &f.at)
        .collect();
    let kids: Vec<usize> = tree
        .shown
        .iter()
        .copied()
        .filter(|&i| {
            tree.all.get(i).is_some_and(|n| {
                n.parent.is_some() && n.work.is_some() && !folds.iter().any(|f| f.0 == n.id)
            })
        })
        .collect();
    for i in kids {
        if let Some(n) = tree.all.get_mut(i) {
            size_box(ctx, n, cap);
        }
    }
}

/// The largest value in `lo..=hi` for which `fits` holds, where it holds at `lo` and, once it fails, fails for every
/// larger value: halved to within one pixel.
fn widest(lo: f64, hi: f64, mut fits: impl FnMut(f64) -> bool) -> f64 {
    if fits(hi) {
        return hi;
    }
    let (mut ok, mut bad) = (lo, hi);
    while bad - ok > 1.0 {
        let mid = (ok + bad) / 2.0;
        if fits(mid) {
            ok = mid;
        } else {
            bad = mid;
        }
    }
    ok
}

/// Now's rows of children as pictures 01 and 13 stand them (r58-1012): a row of children stays one row while the page
/// is wide enough. What gives first is the children's width, from [`BOX_W`] down to [`BOX_MIN_W`] (picture 13: eleven
/// children of about 145 px in one row, their names on three lines), then the gap between them, from [`CG`] down to
/// [`KID_MIN_GAP`]; only past both does a row wrap, at the narrowest boxes and the full gap. Each keeps the widest
/// value that leaves every row whole (a narrower box or gap never widens a row). Widths come from the names, the tree
/// and the page only, so a refresh that changes words moves no box (R-041).
fn fit_rows(ctx: &Ctx<'_>, tree: &mut Tree, avail: f64) {
    tree.kid_gap = None;
    narrow_cards_to_fit(ctx, tree, avail, Arrange::Rows);
    if rows_whole(tree) {
        return;
    }
    let lay = |tree: &mut Tree, cap: f64, gap: f64| -> bool {
        size_kids(ctx, tree, js::min(cap, avail));
        tree.kid_gap = Some(gap);
        narrow_cards_to_fit(ctx, tree, avail, Arrange::Rows);
        rows_whole(tree)
    };
    if lay(tree, BOX_MIN_W, CG) {
        let cap = widest(BOX_MIN_W, BOX_W, |c| lay(tree, c, CG));
        lay(tree, cap, CG);
    } else if lay(tree, BOX_MIN_W, KID_MIN_GAP) {
        let gap = widest(KID_MIN_GAP, CG, |g| lay(tree, BOX_MIN_W, g));
        lay(tree, BOX_MIN_W, gap);
    } else {
        lay(tree, BOX_MIN_W, CG);
    }
}

/// The box roots of the opened levels as nodes, level by level, each with its box (the module's contract).
fn box_roots(ctx: &Ctx<'_>, tree: &mut Tree) -> Vec<usize> {
    let mut shown: Vec<usize> = Vec::new();
    for level in &tree.levels {
        for b in &level.boxes {
            let Some(k) = ctx
                .day
                .sessions
                .get(b.root)
                .and_then(|s| tree.all.iter().position(|n| n.id == s.id))
                .filter(|k| !shown.contains(k))
            else {
                continue;
            };
            if let Some(n) = tree.all.get_mut(k) {
                n.work = Some(b.clone());
            }
            shown.push(k);
        }
    }
    shown
}

/// The tree of the day (draw.js `if (!foc)`): the first page and History as the boxes of the opened levels, and
/// sessions opened together.
fn lay_all(ctx: &Ctx<'_>, tree: &mut Tree, out: &mut Out) {
    let cfg = ctx.cfg;
    let (hist, now) = (cfg.history, cfg.now);
    let max_w = cfg.max_w.filter(|w| js::truthy(*w)).unwrap_or(1e9);
    let count = tree.all.len();
    let mut in_s = vec![false; count];
    let group = tree.group.clone();
    if let Some(g) = &group {
        for &gi in g {
            if let Some(n) = tree.all.get_mut(gi) {
                n.pick = true;
            }
            let mut q = Some(gi);
            let mut steps = 0_usize;
            while let Some(qi) = q {
                if let Some(f) = in_s.get_mut(qi) {
                    *f = true;
                }
                q = tree.all.get(qi).and_then(|n| n.parent);
                steps = steps.saturating_add(1);
                if steps > count {
                    break;
                }
            }
        }
    }
    let marked = |i: usize| in_s.get(i).copied().unwrap_or(false);
    let shown: Vec<usize> = if group.is_some() {
        (0..count).filter(|&i| marked(i)).collect()
    } else {
        box_roots(ctx, tree)
    };
    tree.shown.clone_from(&shown);
    let page_w = js::max(0.0, max_w - if hist { 170.0 } else { 0.0 });
    for &i in &shown {
        let Some(mut n) = tree.all.get_mut(i).map(std::mem::take) else {
            continue;
        };
        if group.is_some() {
            n.kids.retain(|&k| marked(k));
            // A pill holds neither a whole name nor a status word (his point 1: every box shows both), so every box
            // is a card; the picked or open one keeps its extra lines inside the card.
            size_card(ctx, &mut n);
        } else {
            n.kids.retain(|k| shown.contains(k));
            size_box(ctx, &mut n, page_w);
        }
        n.deep = n.open && n.card;
        n.heir = None;
        n.from_you = n.parent.is_none() && super::lines::started_by_you(ctx, &n);
        if let Some(slot) = tree.all.get_mut(i) {
            *slot = n;
        }
    }
    let mut gaps: Vec<Band> = Vec::new();
    let first_start = first_known_start(tree, &shown);
    if let (true, None, Some(first_start)) = (hist, &group, first_start) {
        let q = quiet_gaps(ctx.day, 30.0);
        for g in q.gaps {
            if g.to > first_start && g.from < now {
                let to = js::min(g.to, now);
                if to - g.from >= 30.0 {
                    gaps.push(Band {
                        gap: Gap { from: g.from, to },
                        open: g.to > now,
                        y: 0.0,
                        h: BAND_H,
                    });
                }
            }
        }
        if let Some(e) = q.end.filter(|e| *e < now - 30.0) {
            gaps.push(Band {
                gap: Gap { from: e, to: now },
                open: true,
                y: 0.0,
                h: BAND_H,
            });
        }
    }
    let arrange = if hist && group.is_none() {
        Arrange::Clock
    } else {
        Arrange::Rows
    };
    if arrange == Arrange::Rows && group.is_none() {
        fit_rows(ctx, tree, page_w);
    } else {
        narrow_cards_to_fit(ctx, tree, page_w, arrange);
    }
    place_bands(ctx, tree, &gaps);
    // he stands over his trunk, else over the middle of the boxes his line comes to (the bus spans only them), else
    // over the middle of the roots
    let mid = |his: bool| -> Option<f64> {
        let xs: Vec<f64> = shown
            .iter()
            .filter_map(|&i| tree.all.get(i))
            .filter(|n| n.parent.is_none() && (n.from_you || !his))
            .map(|n| n.cx)
            .collect();
        (!xs.is_empty()).then(|| (js::min_of(&xs) + js::max_of(&xs)) / 2.0)
    };
    tree.x_you = tree
        .trunk
        .or_else(|| mid(true))
        .or_else(|| mid(false))
        .unwrap_or(0.0);
    if hist && !shown.is_empty() {
        draw_clock(ctx, tree, out);
    }
}

/// One `<rect>` of the nodes' html.
fn rect(out: &mut Out, attrs: &[(Attr, Val<'_>)]) {
    out.list.open(Tag::Rect, attrs);
    out.list.end();
}

/// `text(x, y, t, size, weight, fill, anchor)` into the open node.
fn label(out: &mut Out, at: (f64, f64), t: &str, style: (f64, f64, &str), anchor: Option<&str>) {
    put_text(
        &mut out.list,
        &TextSpec {
            x: at.0,
            y: at.1,
            text: t,
            size: style.0,
            weight: style.1,
            fill: style.2,
            anchor,
            halo: false,
        },
    );
}

/// The clock down the side in history: row times, absences, `now`, the folded stretches.
pub fn draw_clock(ctx: &Ctx<'_>, tree: &mut Tree, out: &mut Out) {
    let (m, day, now) = (ctx.measure, ctx.day, ctx.cfg.now);
    let margin_x = tree.tree_l - 14.0;
    tree.margin_x = margin_x;
    let shown = tree.shown.clone();
    let mut last_ly = -1e9_f64;
    for &i in &shown {
        let Some(n) = tree.all.get(i) else { continue };
        // a session whose times are not known gets no time on the clock (R-090)
        let Some(start) = n.start else { continue };
        let ly = n.y + if n.card { 25.5 } else { 17.8 };
        if ly - last_ly < 18.0 {
            continue;
        }
        last_ly = ly;
        let lab = format!(
            "{}{}",
            if start < tree.day0 {
                format!(
                    "{} ",
                    day_name(day, start).chars().take(3).collect::<String>()
                )
            } else {
                String::new()
            },
            hm(day, start)
        );
        let w = tw(m, &lab, 15.0, 400.0) + 8.0;
        out.begin_put(&Put {
            key: &format!("tm:{}", n.id),
            kind: "time",
            x: margin_x - w,
            y: ly - 17.0,
            w,
            h: 22.0,
            act: &format!("t:{start}"),
            back: false,
            tip: &format!("Play back from {lab}"),
        });
        rect(
            out,
            &[
                (Attr::Class, Val::Str("hit")),
                (Attr::X, Val::Num(-4.0)),
                (Attr::Y, Val::Num(0.0)),
                (Attr::Width, Val::Num(js::r1(w + 8.0))),
                (Attr::Height, Val::Num(22.0)),
                (Attr::Rx, Val::Num(5.0)),
                (Attr::Fill, Val::Str("#fff")),
                (Attr::Stroke, Val::Str("#fff")),
            ],
        );
        label(
            out,
            (w, 17.0),
            &lab,
            (15.0, 400.0, colors::GREY),
            Some("end"),
        );
        out.list.end();
    }
    if tree.group.is_some() {
        return;
    }
    let first_start = first_known_start(tree, &shown).unwrap_or(0.0);
    let mut pts: Vec<(f64, f64)> = shown
        .iter()
        .filter_map(|&i| tree.all.get(i))
        .filter_map(|n| Some((n.start?, n.y + if n.card { 20.0 } else { 13.0 })))
        .collect();
    for b in &tree.bands {
        pts.push((b.gap.from, b.y));
        pts.push((b.gap.to, b.y + b.h));
    }
    pts.push((now, tree.tree_bottom + 14.0));
    pts.sort_by(|a, b| js::cmp_num(a.0, b.0));
    let mut mx_run = -1e9_f64;
    for p in &mut pts {
        mx_run = js::max(mx_run, p.1);
        p.1 = mx_run;
    }
    let t_y = |t: f64| -> f64 {
        let first = pts.first().copied().unwrap_or((0.0, 0.0));
        if t <= first.0 {
            return first.1;
        }
        for pair in pts.windows(2) {
            if let [a, b] = pair
                && t <= b.0
            {
                return a.1 + (b.1 - a.1) * (t - a.0) / js::max(0.01, b.0 - a.0);
            }
        }
        pts.last().map_or(0.0, |p| p.1)
    };
    let (mut aw_b, ax) = (-1e9_f64, margin_x - 76.0);
    for a in &day.away {
        if a.back <= first_start || a.left >= now {
            continue;
        }
        let y0 = js::max(t_y(js::max(a.left, first_start)), aw_b + 8.0);
        let y1 = js::max(y0 + 30.0, t_y(js::min(a.back, now)));
        let hh = y1 - y0;
        aw_b = y1;
        out.begin_put(&Put {
            key: &format!("aw:{}", a.left),
            kind: "away",
            x: ax - 70.0,
            y: y0,
            w: 76.0,
            h: hh,
            act: "",
            back: false,
            tip: &format!(
                "You wrote nothing from {} to {}",
                hm(day, a.left),
                hm(day, a.back)
            ),
        });
        rect(
            out,
            &[
                (Attr::X, Val::Num(70.0)),
                (Attr::Y, Val::Num(0.0)),
                (Attr::Width, Val::Num(4.0)),
                (Attr::Height, Val::Num(js::r1(hh))),
                (Attr::Rx, Val::Num(2.0)),
                (Attr::Fill, Val::Str("#9db7f2")),
            ],
        );
        let blue = (14.0, 400.0, "#3b6fd4");
        label(
            out,
            (62.0, js::r1(hh / 2.0 - 2.0)),
            "you away",
            blue,
            Some("end"),
        );
        let spent = dur(js::min(a.back, now) - a.left);
        label(
            out,
            (62.0, js::r1(hh / 2.0 + 14.0)),
            &spent,
            blue,
            Some("end"),
        );
        out.list.end();
    }
    let nl = format!("now {}", hm(day, (now + 1e-6).floor()));
    let nlw = tw(m, &nl, 15.0, 700.0) + 8.0;
    out.begin_put(&Put {
        key: "tm:now",
        kind: "time",
        x: margin_x - nlw,
        y: tree.tree_bottom + 6.0,
        w: nlw,
        h: 22.0,
        act: "",
        back: false,
        tip: "",
    });
    label(
        out,
        (nlw, 17.0),
        &nl,
        (15.0, 700.0, colors::INK),
        Some("end"),
    );
    out.list.end();
    tree.tree_bottom += 28.0;
    for b in tree.bands.clone() {
        draw_band(ctx, tree, out, &b);
    }
}

/// Where a folded stretch's band runs: from under the clock's margin to the tree's right side.
fn band_span(tree: &Tree) -> (f64, f64) {
    let bx0 = tree.tree_l - 14.0 - 150.0;
    let right = if tree.rails { tree.bus_x } else { tree.tree_r };
    (bx0, right)
}

/// One run of a folded stretch's words on one line: the text, where it starts, its width, its line, and whether it
/// is the stretch (bold) or what the records hold for it.
#[derive(Debug, Clone, PartialEq)]
struct BandPiece {
    text: String,
    x: f64,
    w: f64,
    line: usize,
    bold: bool,
}

/// A folded stretch's words placed in lines inside the band: the stretch, what the records hold for it, and the chip
/// of who waited for him. Words go on while they fit and wrap to the next line when they do not, so the band never
/// stands wider than the page gives it (B9: at 600 px it stood 709 px wide and the page scrolled sideways).
#[derive(Debug, Clone, Default, PartialEq)]
struct BandWords {
    pieces: Vec<BandPiece>,
    /// Who waited for him through the stretch, in lines; empty when nobody did.
    chip: Vec<String>,
    chip_x: f64,
    chip_w: f64,
    chip_line: usize,
    lines: usize,
    /// The widest line, the white ground and the chip included.
    w: f64,
}

impl BandWords {
    /// The band's height for its lines.
    fn h(&self) -> f64 {
        BAND_H + BAND_LINE * js::num(self.lines.saturating_sub(1))
    }

    /// The right end of the white ground behind the words on `line` (12 px past the last word), 0 with none.
    fn ground_w(&self, line: usize) -> f64 {
        self.pieces
            .iter()
            .filter(|p| p.line == line)
            .map(|p| p.x + p.w + 12.0)
            .fold(0.0, js::max)
    }

    /// Puts `word` after the words placed so far: on the run of the last piece when `join` and it fits, else as a new
    /// piece 10 px after the line's last word, or at the start of the next line when it does not fit there.
    fn put(&mut self, m: &dyn MeasureText, word: &str, style: (bool, bool), limit: f64) {
        let (bold, join) = style;
        let weight = if bold { 600.0 } else { 400.0 };
        let line = self.lines.saturating_sub(1);
        let end = self.ground_w(line) - 12.0;
        if let Some(last) = self.pieces.last_mut().filter(|p| join && p.line == line) {
            let text = format!("{} {word}", last.text);
            let w = tw(m, &text, BAND_T, weight);
            if last.x + w <= limit {
                last.text = text;
                last.w = w;
                return;
            }
        } else if end > 0.0 {
            let w = tw(m, word, BAND_T, weight);
            if end + 10.0 + w <= limit {
                self.pieces.push(BandPiece {
                    text: word.to_string(),
                    x: end + 10.0,
                    w,
                    line,
                    bold,
                });
                return;
            }
        }
        // the next line, unless this is the band's first word
        let line = if end > 0.0 {
            self.lines = self.lines.saturating_add(1);
            line.saturating_add(1)
        } else {
            line
        };
        self.pieces.push(BandPiece {
            text: word.to_string(),
            x: 12.0,
            w: tw(m, word, BAND_T, weight),
            line,
            bold,
        });
    }
}

/// The words of band `b` in lines no wider than `room`. The stretch reads "no record read for ...": it is a gap in
/// what was read, not a fact about the sessions (his point 10; a session the tool did not read may have run then).
fn band_words(ctx: &Ctx<'_>, b: &Band, room: f64) -> BandWords {
    let (m, day) = (ctx.measure, ctx.day);
    let g = b.gap;
    let stretch = if b.open {
        format!("since {}", hm(day, g.from))
    } else {
        format!("{} to {}", hm(day, g.from), hm(day, g.to))
    };
    let held = format!("no record read for {}", dur(g.to - g.from));
    let room = js::max(24.0, room);
    let mut out = BandWords {
        lines: 1,
        ..BandWords::default()
    };
    for (bold, text) in [(true, stretch), (false, held)] {
        for (k, word) in js::split_spaces(&text).into_iter().enumerate() {
            out.put(m, word, (bold, k > 0), room - 12.0);
        }
    }
    let waited: Vec<&str> = day
        .sessions
        .iter()
        .filter(|s| {
            s.waits
                .iter()
                .any(|w| w.0 <= g.from + 10.0 && w.1 >= g.to - 10.0)
        })
        .map(|s| {
            if ctx.cfg.titles {
                s.name.as_str()
            } else {
                s.tag.as_str()
            }
        })
        .collect();
    if !waited.is_empty() {
        let wt = format!("{} waited for you", waited.join(", "));
        let one = tw(m, &wt, BAND_P, 600.0) + 36.0;
        let last = out.lines.saturating_sub(1);
        let after = out.ground_w(last) + 8.0;
        if after + one <= room {
            out.chip = vec![wt];
            (out.chip_x, out.chip_w, out.chip_line) = (after, one, last);
        } else {
            out.chip = wrap(m, &wt, BAND_P, 600.0, js::max(0.0, room - 36.0), 1e9);
            let widest = out
                .chip
                .iter()
                .map(|l| tw(m, l, BAND_P, 600.0))
                .fold(0.0, js::max);
            (out.chip_x, out.chip_w, out.chip_line) = (0.0, widest + 36.0, out.lines);
            out.lines = out.lines.saturating_add(out.chip.len());
        }
    }
    out.w = (0..out.lines).map(|l| out.ground_w(l)).fold(0.0, js::max);
    if !out.chip.is_empty() {
        out.w = js::max(out.w, out.chip_x + out.chip_w);
    }
    out
}

/// One folded stretch: the hatched hit area (`band:`) and its words over it (`bandt:`), in the lines [`band_words`]
/// gives them inside the band, so the band is never wider than the tree and its margin.
fn draw_band(ctx: &Ctx<'_>, tree: &Tree, out: &mut Out, b: &Band) {
    let day = ctx.day;
    let g = b.gap;
    let (bx0, right) = band_span(tree);
    let words = band_words(ctx, b, right - bx0 - 16.0);
    let tot = words.w;
    let mid = (tree.tree_l + tree.tree_r) / 2.0;
    let tx = js::max(bx0 + 8.0, js::min(mid - tot / 2.0, right - 8.0 - tot));
    let bw = js::max(right - bx0, tx + tot + 8.0 - bx0);
    let (go, act) = (format!("Go to {}", hm(day, g.to)), format!("t:{}", g.to));
    out.begin_put(&Put {
        key: &format!("band:{}", g.from),
        kind: "band",
        x: bx0,
        y: b.y,
        w: bw,
        h: b.h,
        act: &act,
        back: true,
        tip: &go,
    });
    rect(
        out,
        &[
            (Attr::Class, Val::Str("hit")),
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(0.0)),
            (Attr::Width, Val::Num(js::r1(bw))),
            (Attr::Height, Val::Num(js::r1(b.h))),
            (Attr::Rx, Val::Num(5.0)),
            (Attr::Fill, Val::Str("url(#hatch)")),
            (Attr::Stroke, Val::Str("#e1e4e9")),
        ],
    );
    out.list.end();
    out.begin_put(&Put {
        key: &format!("bandt:{}", g.from),
        kind: "bandt",
        x: tx,
        y: b.y,
        w: tot,
        h: b.h,
        act: &act,
        back: false,
        tip: &go,
    });
    for line in 0..words.lines {
        let ground = words.ground_w(line);
        if ground > 0.0 {
            rect(
                out,
                &[
                    (Attr::X, Val::Num(0.0)),
                    (Attr::Y, Val::Num(3.0 + BAND_LINE * js::num(line))),
                    (Attr::Width, Val::Num(js::r1(ground))),
                    (Attr::Height, Val::Num(BAND_H - 6.0)),
                    (Attr::Rx, Val::Num(4.0)),
                    (Attr::Fill, Val::Str("#fff")),
                ],
            );
        }
    }
    for p in &words.pieces {
        let style = if p.bold {
            (BAND_T, 600.0, colors::INK)
        } else {
            (BAND_T, 400.0, colors::GREY)
        };
        label(
            out,
            (p.x, 19.5 + BAND_LINE * js::num(p.line)),
            &p.text,
            style,
            None,
        );
    }
    if !words.chip.is_empty() {
        let (px, top) = (words.chip_x, BAND_LINE * js::num(words.chip_line));
        let more = BAND_LINE * js::num(words.chip.len().saturating_sub(1));
        rect(
            out,
            &[
                (Attr::X, Val::Num(js::r1(px))),
                (Attr::Y, Val::Num(top + 4.0)),
                (Attr::Width, Val::Num(js::r1(words.chip_w))),
                (Attr::Height, Val::Num(20.0 + more)),
                (Attr::Rx, Val::Num(10.0)),
                (Attr::Fill, Val::Str(colors::WAIT_BG)),
                (Attr::Stroke, Val::Str(colors::WAIT)),
                (Attr::StrokeWidth, Val::Num(1.3)),
            ],
        );
        for dx in [9.0, 14.5] {
            rect(
                out,
                &[
                    (Attr::X, Val::Num(js::r1(px + dx))),
                    (Attr::Y, Val::Num(top + 9.0)),
                    (Attr::Width, Val::Num(3.0)),
                    (Attr::Height, Val::Num(10.0)),
                    (Attr::Fill, Val::Str(colors::WAIT)),
                ],
            );
        }
        for (j, t) in words.chip.iter().enumerate() {
            label(
                out,
                (px + 25.0, top + 19.2 + BAND_LINE * js::num(j)),
                t,
                (BAND_P, 600.0, colors::WAIT),
                None,
            );
        }
    }
    out.list.end();
}

/// One session opened: its ancestors above, itself, its children beside it.
pub fn lay_focus(ctx: &Ctx<'_>, tree: &mut Tree) {
    let Some(fi) = tree.focus else { return };
    let mut anc: Vec<usize> = Vec::new();
    let mut q = tree.all.get(fi).and_then(|n| n.parent);
    while let Some(qi) = q {
        if anc.contains(&qi) {
            break;
        }
        anc.insert(0, qi);
        q = tree.all.get(qi).and_then(|n| n.parent);
    }
    let mut fy = 0.0_f64;
    for &ai in &anc {
        if let Some(n) = tree.all.get_mut(ai) {
            size_card(ctx, n);
            n.cx = 0.0;
            n.y = fy;
            fy += n.h + 22.0;
        }
    }
    let mut kids: Vec<usize> = Vec::new();
    let mut ky = 0.0_f64;
    let (mut fh, mut fw) = (0.0_f64, 0.0_f64);
    if let Some(f) = tree.all.get_mut(fi) {
        size_card(ctx, f);
        f.cx = 0.0;
        f.y = fy;
        ky = f.y + 8.0;
        (fh, fw) = (f.h, f.w);
        kids.clone_from(&f.kids);
    }
    let half = ctx
        .cfg
        .max_w
        .filter(|w| js::truthy(*w))
        .map_or(1e9, |w| w / 2.0);
    let side_cap = half - (fw / 2.0 + 58.0);
    for &k in &kids {
        if let Some(n) = tree.all.get_mut(k) {
            size_card_within(ctx, n, side_cap);
            n.side = true;
            n.cx = fw / 2.0 + 58.0 + n.w / 2.0;
            n.y = ky;
            ky += n.h + 9.0;
        }
    }
    tree.shown = anc
        .iter()
        .copied()
        .chain([fi])
        .chain(kids.iter().copied())
        .collect();
    tree.tree_bottom = js::max(fy + fh, if kids.is_empty() { 0.0 } else { ky - 9.0 });
    tree.anc = anc;
}

/// `hs`: the opened session's helpers started by `now`, finished first, each by start.
#[must_use]
pub fn focus_helpers(ctx: &Ctx<'_>, tree: &Tree) -> Vec<HelperSlot> {
    let Some(f) = tree.focus.and_then(|i| tree.all.get(i)) else {
        return Vec::new();
    };
    let Some(s) = ctx.day.sessions.get(f.session) else {
        return Vec::new();
    };
    let mut hs: Vec<(usize, bool, f64)> = s
        .helpers
        .iter()
        .enumerate()
        .filter(|(_, h)| h.start <= ctx.cfg.now)
        .map(|(k, h)| (k, f.open && ctx.cfg.now <= h.end, h.start))
        .collect();
    hs.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| js::cmp_num(a.2, b.2)));
    hs.into_iter()
        .map(|(helper, run, _)| HelperSlot {
            helper,
            run,
            ..HelperSlot::default()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use truth::Why;

    /// A tree of pills: `parents[k]` is the parent of node `k`.
    fn pills(parents: &[Option<usize>], w: f64) -> Tree {
        let mut all: Vec<SessionNode> = parents
            .iter()
            .enumerate()
            .map(|(k, p)| SessionNode {
                id: format!("s{k}"),
                parent: *p,
                start: Some(js::num(k)),
                w,
                pill_w: w,
                h: PILL_H,
                open: true,
                ..SessionNode::default()
            })
            .collect();
        for (k, p) in parents.iter().enumerate() {
            if let Some(pi) = p
                && let Some(n) = all.get_mut(*pi)
            {
                n.kids.push(k);
            }
        }
        Tree {
            shown: (0..all.len()).collect(),
            all,
            ..Tree::default()
        }
    }

    fn at(t: &Tree, i: usize) -> Result<&SessionNode, String> {
        t.all.get(i).ok_or_else(|| format!("no node {i}"))
    }

    #[test]
    fn children_hang_below_their_parent_and_it_stands_over_them() -> Result<(), String> {
        let mut t = pills(&[None, Some(0), Some(0), Some(1)], 100.0);
        lay_normal(&mut t, 1e9, Arrange::Rows);
        let (p, a, b, c) = (at(&t, 0)?, at(&t, 1)?, at(&t, 2)?, at(&t, 3)?);
        assert!(
            p.y < a.y && js::feq(a.y, b.y) && a.y < c.y,
            "levels go down"
        );
        assert!(a.y >= p.y + p.h + PILL_GAP);
        assert!(a.cx < b.cx);
        assert!(
            js::feq(p.cx, (a.cx + b.cx) / 2.0),
            "parent over its children"
        );
        assert!(!t.rails);
        Ok(())
    }

    #[test]
    fn narrow_rows_wrap_under_the_parent_inside_the_width() -> Result<(), String> {
        let parents: Vec<Option<usize>> = std::iter::once(None)
            .chain((0..6).map(|_| Some(0)))
            .collect();
        let mut t = pills(&parents, 100.0);
        lay_normal(&mut t, 330.0, Arrange::Rows);
        let (l, r) = (t.tree_l, t.tree_r);
        assert!(r - l <= 330.0 + 1e-6, "no sideways scroll: {}", r - l);
        let p = at(&t, 0)?;
        let mut rows: Vec<f64> = (1..7)
            .map(|i| at(&t, i).map(|n| n.y))
            .collect::<Result<_, _>>()?;
        rows.dedup_by(|a, b| js::feq(*a, *b));
        assert!(rows.len() >= 2, "children wrapped into rows: {rows:?}");
        for i in 1..7 {
            let n = at(&t, i)?;
            assert!(n.y > p.y + p.h, "every child below its parent");
            assert!(
                n.cx - n.w / 2.0 > p.cx,
                "no box stands on the parent's line"
            );
            assert!(n.cx - n.w / 2.0 >= l - 1e-6 && n.cx + n.w / 2.0 <= r + 1e-6);
        }
        Ok(())
    }

    #[test]
    fn several_roots_share_the_width() -> Result<(), String> {
        let mut t = pills(&[None, None, None, Some(0), Some(0), Some(1)], 120.0);
        lay_normal(&mut t, 420.0, Arrange::Rows);
        assert!(t.tree_r - t.tree_l <= 420.0 + 1e-6);
        assert!(js::feq(at(&t, 0)?.y, 0.0));
        Ok(())
    }

    fn state(status: Known<Status>, word: &str) -> SessionState {
        SessionState {
            status,
            state: word.to_string(),
            ..SessionState::default()
        }
    }

    #[test]
    fn a_session_the_data_does_not_describe_is_not_drawn_as_ended() {
        assert_eq!(word_of(None), "");
        let unknown = state(Known::not_known(Why::NoRecord), "");
        assert_eq!(word_of(Some(&unknown)), "");
        let page_word = state(Known::not_known(Why::NotSent), "working");
        assert_eq!(word_of(Some(&page_word)), "working");
    }

    #[test]
    fn the_readers_status_decides_when_it_is_known() {
        let w = |s| {
            word_of(Some(&state(
                Known::worked_out(s, truth::Rule::NamesTheSessionItFollows),
                "working",
            )))
        };
        assert_eq!(w(Status::WaitsForYou), "waiting");
        assert_eq!(w(Status::Finished), "ended");
        assert_eq!(w(Status::Abandoned), "ended");
        assert_eq!(w(Status::Quiet), "quiet");
    }
}
