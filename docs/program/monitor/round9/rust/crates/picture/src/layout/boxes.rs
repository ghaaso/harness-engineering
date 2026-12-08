//! The first page's boxes (R-001 and R-008 as approved; his point 4, layers). One box per session he started, or whose
//! starter is not known, holding everything that came of it; opening a box shows what that session started itself,
//! each again as one box, one level at a time, with a path back (N11). Rules from `first-page-poc/build.mjs` section
//! 5: a box's members are its root and every session started under it (recorded starters only), depth first with the
//! children in order of start; its holder is the last session its job was handed to inside the box; finished boxes
//! beyond the level's limit fold into one "n finished" box (Impeccable I4).
//!
//! The truth rule lives here: a box is under him with a line only where its root's starter is
//! `Known::Recorded { value: Starter::You, .. }`; a box whose starter is not known is drawn as not known, never as a
//! line from him (R-090). A session joins the box of the session that started it only where a record says so: a
//! starter that is worked out, not known, or not on show leaves the session at the root of its own box, carrying its
//! starter as given, so the picture can say "started by X, not on show" or "not known" and draw no line from him.
//!
//! Nothing is dropped (R-008 as approved): every session given is in exactly one top box, and every member of a box is
//! the root of one box at the level that box opens to, or deeper. Records that loop (A started B, B started A) are
//! cut at the earliest session of the loop, which becomes a root; no session is lost to a loop.
//!
//! One session, one box (R-091): each of the day's sessions is one file, and the files the reader joined into one session
//! (`Session::joined`: a fork, a clear, the app's continuation) are one session here: it stands at its first file on
//! show (the box's root and id, so a box keeps its id when the session goes on in a new file), its starter and status
//! are read from its latest file with a state, a starter that names any of its files names it, and its other files
//! are in its box, never a box or a member of their own. A file the reader joined to no other is its own session; a
//! join is never guessed from tags, names or times (R-090).
//!
//! On show: [`layers`] and [`box_level_at`] take only the sessions on the page at the minute (`Times::on_show`, the
//! tree's rule), so a session whose starter ran on an earlier day, or starts later, is a root carrying its starter as
//! recorded; [`box_level`] and [`box_level_with`] take every session given.

use super::input::{Session, SessionState};
use super::js;
use std::collections::{HashMap, HashSet};
use truth::said::Word;
use truth::{Known, Rule, Starter, Status};

/// A box's id: its root session's id. Kept across a refresh, a view change and a restart (R-013, R-041 as approved).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BoxId(pub String);

/// One box: a line of work.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkBox {
    pub id: BoxId,
    /// Its root session (index into the day's sessions).
    pub root: usize,
    /// Every session inside it, the root first, then depth first with each session's children in order of start
    /// (indices into the day's sessions).
    pub members: Vec<usize>,
    /// The session holding its job now: the root, or the last one the job was handed to inside the box (N18: the box
    /// carries the root's name and the holder's word), as that session's latest file with a state (its word's record).
    pub holder: usize,
    /// How many hand-overs inside the box (each worked out: a take-over is never recorded).
    pub handed: u32,
    /// How many helpers its sessions started.
    pub helpers: u32,
    /// The root's starter as the data gave it: `Starter::You` recorded (a line from him), a session not on show, or
    /// not known (no line from him in either case).
    pub starter: Known<Starter>,
    /// The holder's status.
    pub status: Known<Status>,
    /// Sessions inside it that wait for him (each worked out), so the count is a path to them (Impeccable I2). The
    /// holder is left out: its own word says whether it waits (`draw.mjs` `boxOf`, after the skills run's B1).
    pub waits_inside: Vec<usize>,
    /// Whether work still runs inside it: a session other than the holder is working.
    pub works_inside: bool,
}

/// One level of the first page: the boxes on show and the path back to the top.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BoxLevel {
    /// The opened boxes, from the top: empty on the first page.
    pub path: Vec<BoxId>,
    pub boxes: Vec<WorkBox>,
    /// Finished boxes folded into one "n finished" box (indices into `boxes`).
    pub folded: Vec<usize>,
    /// Now's folds on this layer ([`layers_to`]): each stands in `boxes` as its [`Fold::at`] box, drawn as the fold's
    /// row; the rest of its boxes are not in `boxes`. Empty on the first page as before and in History.
    pub folds: Vec<Fold>,
}

/// How many boxes a level shows before its finished boxes fold: about four choices at once (Cowan's 4 plus or minus 1,
/// as SKILLS-RUN N8 and Impeccable I4 give it; the approved picture's six boxes fold to three and one "3 finished").
pub const LEVEL_LIMIT: usize = 4;

/// One take-over, as the reader works it out (`reader::model::TakeOver`; never recorded): session `by` took over the
/// job of session `from`, by the named `rule`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TookOver {
    pub by: String,
    pub from: String,
    pub rule: Rule,
}

/// The boxes of the level reached by opening `path` from the top, from the day's sessions and their state at the
/// minute on show. The page's input carries no take-overs yet, so each box's holder is its root and nothing is counted
/// as handed over; [`box_level_with`] takes them once the input does.
pub fn box_level(sessions: &[Session], states: &[SessionState], path: &[BoxId]) -> BoxLevel {
    box_level_with(sessions, states, &[], path)
}

/// [`box_level`] with the day's take-overs. A path step that names no box at its level ends the path there: the level
/// shown is the last one reached, and `path` holds only the steps taken.
pub fn box_level_with(
    sessions: &[Session],
    states: &[SessionState],
    takes: &[TookOver],
    path: &[BoxId],
) -> BoxLevel {
    let day = Tree::new(sessions, states, takes, &vec![true; sessions.len()]);
    day.walk(path).pop().unwrap_or_default()
}

/// [`box_level_with`] among the sessions on the page at minute `now` only ([`on_show_at`]).
pub fn box_level_at(
    sessions: &[Session],
    states: &[SessionState],
    takes: &[TookOver],
    path: &[BoxId],
    now: f64,
) -> BoxLevel {
    layers(sessions, states, takes, path, now)
        .levels
        .pop()
        .unwrap_or_default()
}

/// Whether a session is on the page at minute `now`: started by then and not ended before that day began (the tree's
/// rule, `draw.js`: `s.start <= now && (s.end == null || s.end >= day0)`). A session whose times are not known is on it.
#[must_use]
pub fn on_show_at(s: &Session, now: f64) -> bool {
    s.times.on_show(now, page_start(now))
}

/// The first minute of what the page shows at minute `now`: the 24 hours before it, whatever the time of day (the
/// owner, 2026-12-03: read just after midnight, the page was almost empty).
#[must_use]
pub fn page_start(now: f64) -> f64 {
    now - 1440.0
}

/// Which of the day's sessions are on the page at minute `now` (indexed like `sessions`): those whose own times put
/// them there ([`on_show_at`]), and every session a record says started one of them, up to his own, however long ago it
/// ended. So a session on the page is always under its starter where the data holds that starter (the owner,
/// 2026-12-03: three sessions stood as top boxes, each "started by X, not on show").
#[must_use]
pub fn on_show_set(sessions: &[Session], states: &[SessionState], now: f64) -> Vec<bool> {
    let mut on: Vec<bool> = sessions.iter().map(|s| on_show_at(s, now)).collect();
    let index: HashMap<&str, usize> = sessions
        .iter()
        .enumerate()
        .map(|(i, s)| (s.id.as_str(), i))
        .collect();
    let mut state_of: HashMap<&str, &SessionState> = HashMap::new();
    for st in states {
        state_of.entry(st.id.as_str()).or_insert(st);
    }
    let mut todo: Vec<usize> = (0..sessions.len())
        .filter(|&i| on.get(i).copied().unwrap_or(false))
        .collect();
    while let Some(i) = todo.pop() {
        let starter = sessions
            .get(i)
            .and_then(|s| state_of.get(s.id.as_str()))
            .map(|st| &st.starter);
        if let Some(Known::Recorded {
            value: Starter::Session { id },
            ..
        }) = starter
            && let Some(&p) = index.get(id.as_str())
            && let Some(slot) = on.get_mut(p)
            && !*slot
        {
            *slot = true;
            todo.push(p);
        }
    }
    on
}

/// The first minute of the day that holds minute `now`.
#[must_use]
pub fn day_start(now: f64) -> f64 {
    (now / 1440.0).floor() * 1440.0
}

/// The first page as the tree lays it out at minute `now`: who started whom among the sessions on show, and the levels
/// opened along a path.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Layers {
    /// For each of the day's sessions (by index): the session on show that a record says started it (never itself;
    /// loops cut at their earliest session), by that session's first file on show. `None` for a session not on show,
    /// and for one whose starter is him, a session not on show, worked out or not known: such a session is the root of
    /// a box at the top, unless it is a later file of a session the reader joined (R-091), which is in that session's
    /// box and carries its starter.
    pub starter: Vec<Option<usize>>,
    /// The levels on show, from the top: the first page, then the level each step of the path taken opens to. A step
    /// that names no box at its level ends the path there, so the first page is always there.
    pub levels: Vec<BoxLevel>,
}

/// [`Layers`] of the sessions on show at minute `now`, with the day's take-overs, opened along `path`.
pub fn layers(
    sessions: &[Session],
    states: &[SessionState],
    takes: &[TookOver],
    path: &[BoxId],
    now: f64,
) -> Layers {
    let on = on_show_set(sessions, states, now);
    let day = Tree::new(sessions, states, takes, &on);
    Layers {
        levels: day.walk(path),
        starter: (0..sessions.len())
            .map(|i| day.parent.get(day.head(i)).copied().flatten())
            .collect(),
    }
}

/// The finished boxes of a level that fold: only past [`LEVEL_LIMIT`], only where at least two fold (one "1 finished"
/// box saves nothing), and never a box with a wait or work inside, or whose status is not known (folding it under
/// "finished" would show a guess as fact).
fn fold(boxes: &[WorkBox]) -> Vec<usize> {
    if boxes.len() <= LEVEL_LIMIT {
        return Vec::new();
    }
    let done: Vec<usize> = boxes
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            is(&b.status, Status::Finished) && b.waits_inside.is_empty() && !b.works_inside
        })
        .map(|(i, _)| i)
        .collect();
    if done.len() < 2 { Vec::new() } else { done }
}

/// Whether a status is known (recorded or worked out) to be `word`. "Not known" is never any word.
fn is(status: &Known<Status>, word: Status) -> bool {
    match status {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => *value == word,
        Known::NotKnown { .. } => false,
    }
}

/// A count as the box carries it.
fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// The day's sessions on show as a tree of recorded starters, with the take-overs between them. Every index is an index
/// into the day's sessions; a session not on show is in no box, starts no one and took over from no one.
struct Tree<'a> {
    sessions: &'a [Session],
    /// Each file's own state (the first state with its id), if the data gave one.
    state: Vec<Option<&'a SessionState>>,
    /// Each file's session (R-091): the index of the session's first file on show, in order of start. Itself for a file
    /// the reader joined to no other, and for a file not on show.
    heads: Vec<usize>,
    /// Each session's files on show in order of start, its first file first (indexed by that file; empty for the rest).
    files: Vec<Vec<usize>>,
    /// The session that started each one, where a record names a session on show (never itself), by its first file.
    /// Set on a session's first file only.
    parent: Vec<Option<usize>>,
    /// Each session's children, in order of start (on its first file).
    children: Vec<Vec<usize>>,
    /// The session each one took over from, on show (on its first file).
    takes: Vec<Option<usize>>,
    /// The first session, in order of start, that took over each one's job.
    taken_by: Vec<Option<usize>>,
    /// Every file on show in order of start (stable on the data's order, as `Array.sort`).
    by_start: Vec<usize>,
}

impl<'a> Tree<'a> {
    /// The tree of the sessions whose `on` is true (`on` is indexed like `sessions`; a missing entry is not on show).
    /// The files the reader joined into one session (`Session::joined`) are one node, at its first file on show.
    fn new(
        sessions: &'a [Session],
        states: &'a [SessionState],
        takes: &[TookOver],
        on: &[bool],
    ) -> Self {
        let shown = |i: usize| on.get(i).copied().unwrap_or(false);
        let mut state_of: HashMap<&str, &SessionState> = HashMap::new();
        for st in states {
            state_of.entry(st.id.as_str()).or_insert(st);
        }
        let state: Vec<Option<&SessionState>> = sessions
            .iter()
            .map(|s| state_of.get(s.id.as_str()).copied())
            .collect();
        let mut by_start: Vec<usize> = (0..sessions.len()).filter(|&i| shown(i)).collect();
        by_start.sort_by(|&a, &b| js::cmp_num(start(sessions, a), start(sessions, b)));

        // one node per session: a joined file goes to its session's first file on show
        let mut heads: Vec<usize> = (0..sessions.len()).collect();
        let mut files: Vec<Vec<usize>> = vec![Vec::new(); sessions.len()];
        let mut first_of: HashMap<&str, usize> = HashMap::new();
        for &i in &by_start {
            let head = sessions
                .get(i)
                .and_then(|s| s.joined.as_deref())
                .map_or(i, |key| *first_of.entry(key).or_insert(i));
            if let Some(slot) = heads.get_mut(i) {
                *slot = head;
            }
            if let Some(list) = files.get_mut(head) {
                list.push(i);
            }
        }
        let mut index: HashMap<&str, usize> = HashMap::new();
        for &i in &by_start {
            if let (Some(s), Some(&h)) = (sessions.get(i), heads.get(i)) {
                index.entry(s.id.as_str()).or_insert(h);
            }
        }
        let is_head = |i: usize| shown(i) && heads.get(i) == Some(&i);

        let mut parent: Vec<Option<usize>> = (0..sessions.len())
            .map(|i| {
                let st = files
                    .get(i)
                    .and_then(|list| latest_state(&state, list))
                    .filter(|_| is_head(i));
                let p = st.and_then(|st| match &st.starter {
                    Known::Recorded {
                        value: Starter::Session { id },
                        ..
                    } => index.get(id.as_str()).copied(),
                    Known::Recorded {
                        value: Starter::You,
                        ..
                    }
                    | Known::WorkedOut { .. }
                    | Known::NotKnown { .. } => None,
                });
                p.filter(|&p| p != i)
            })
            .collect();
        cut_loops(&mut parent, &by_start);

        let mut children: Vec<Vec<usize>> = vec![Vec::new(); sessions.len()];
        for &i in &by_start {
            if let Some(kids) = parent
                .get(i)
                .copied()
                .flatten()
                .and_then(|p| children.get_mut(p))
            {
                kids.push(i);
            }
        }

        let mut took: Vec<Option<usize>> = vec![None; sessions.len()];
        for t in takes {
            let (Some(&by), Some(&from)) = (index.get(t.by.as_str()), index.get(t.from.as_str()))
            else {
                continue;
            };
            if let Some(slot) = took.get_mut(by).filter(|slot| slot.is_none() && by != from) {
                *slot = Some(from);
            }
        }
        let mut taken_by: Vec<Option<usize>> = vec![None; sessions.len()];
        for &i in by_start.iter().filter(|&&i| is_head(i)) {
            if let Some(slot) = took
                .get(i)
                .copied()
                .flatten()
                .and_then(|f| taken_by.get_mut(f))
                .filter(|slot| slot.is_none())
            {
                *slot = Some(i);
            }
        }

        Self {
            sessions,
            state,
            heads,
            files,
            parent,
            children,
            takes: took,
            taken_by,
            by_start,
        }
    }

    /// The session a file is one of, by its first file on show (the file itself when the reader joined it to none).
    fn head(&self, i: usize) -> usize {
        self.heads.get(i).copied().unwrap_or(i)
    }

    /// The first page: one box per session with no recorded starter on show, in order of start, and a box whose
    /// root took over from a session in another box placed right after that box (`build.mjs` section 5). A later file
    /// of a session the reader joined is in that session's box (R-091).
    fn top_boxes(&self) -> Vec<WorkBox> {
        let boxes: Vec<WorkBox> = self
            .by_start
            .iter()
            .filter(|&&i| self.head(i) == i && self.parent.get(i).copied().flatten().is_none())
            .map(|&i| self.work_box(i))
            .collect();
        let box_of = |s: usize| boxes.iter().position(|b| b.members.contains(&s));
        let mut order: Vec<usize> = (0..boxes.len()).collect();
        for (b, wb) in boxes.iter().enumerate() {
            let Some(from) = self.takes.get(wb.root).copied().flatten().and_then(box_of) else {
                continue;
            };
            if from == b {
                continue;
            }
            order.retain(|&x| x != b);
            let at = order
                .iter()
                .position(|&x| x == from)
                .map_or(order.len(), |p| p.saturating_add(1));
            order.insert(at, b);
        }
        order
            .into_iter()
            .filter_map(|i| boxes.get(i).cloned())
            .collect()
    }

    /// The levels from the top along `path`: the first page, then the level each step opens to; a step that names no box
    /// at its level ends the walk. Each level carries the steps taken to reach it.
    fn walk(&self, path: &[BoxId]) -> Vec<BoxLevel> {
        let mut levels = Vec::new();
        let mut taken: Vec<BoxId> = Vec::new();
        let mut boxes = self.top_boxes();
        for id in path {
            let Some(root) = boxes.iter().find(|b| &b.id == id).map(|b| b.root) else {
                break;
            };
            let next = self.child_boxes(root);
            levels.push(BoxLevel {
                path: taken.clone(),
                folded: fold(&boxes),
                boxes,
                folds: Vec::new(),
            });
            taken.push(id.clone());
            boxes = next;
        }
        levels.push(BoxLevel {
            path: taken,
            folded: fold(&boxes),
            boxes,
            folds: Vec::new(),
        });
        levels
    }

    /// The level a box opens to: one box per session its root started, in order of start.
    fn child_boxes(&self, root: usize) -> Vec<WorkBox> {
        self.children
            .get(root)
            .map(|kids| kids.iter().map(|&k| self.work_box(k)).collect())
            .unwrap_or_default()
    }

    fn work_box(&self, root: usize) -> WorkBox {
        let mut members = Vec::new();
        let mut inside = HashSet::new();
        self.depth_first(root, &mut members, &mut inside);

        let mut holder = root;
        let mut walked = HashSet::from([root]);
        while let Some(next) = self.taken_by.get(holder).copied().flatten() {
            if !inside.contains(&next) || !walked.insert(next) {
                break;
            }
            holder = next;
        }
        let holder = self.latest(holder);

        let handed = members
            .iter()
            .filter(|&&s| {
                s != root
                    && self
                        .takes
                        .get(s)
                        .copied()
                        .flatten()
                        .is_some_and(|f| inside.contains(&f))
            })
            .count();
        // every file of every session inside: a session's helpers are those of all its files
        let helpers = members
            .iter()
            .flat_map(|&s| self.files_of(s))
            .filter_map(|&f| self.sessions.get(f))
            .fold(0_usize, |n, s| n.saturating_add(s.helpers.len()));
        let rest = || {
            members
                .iter()
                .copied()
                .filter(move |&s| self.head(s) != self.head(holder))
        };
        let waits_inside = rest()
            .filter(|&s| is(&self.status(s), Status::WaitsForYou))
            .collect();
        let works_inside = rest().any(|s| is(&self.status(s), Status::Working));

        WorkBox {
            id: BoxId(
                self.sessions
                    .get(root)
                    .map(|s| s.id.clone())
                    .unwrap_or_default(),
            ),
            root,
            holder,
            handed: count(handed),
            helpers: count(helpers),
            starter: self
                .state(root)
                .map_or_else(truth::not_sent, |st| st.starter.clone()),
            status: self.status(holder),
            waits_inside,
            works_inside,
            members,
        }
    }

    fn depth_first(&self, s: usize, out: &mut Vec<usize>, inside: &mut HashSet<usize>) {
        if !inside.insert(s) {
            return;
        }
        out.push(s);
        for &k in self.children.get(s).map_or(&[][..], Vec::as_slice) {
            self.depth_first(k, out, inside);
        }
    }

    /// A session's files on show, its first file first (only the file itself when the reader joined it to none).
    fn files_of(&self, s: usize) -> &[usize] {
        self.files.get(self.head(s)).map_or(&[][..], Vec::as_slice)
    }

    /// The file whose record gives a session's word now: its latest file with a state (the one it goes on in), else
    /// its first file on show.
    fn latest(&self, s: usize) -> usize {
        self.files_of(s)
            .iter()
            .rev()
            .copied()
            .find(|&f| self.state.get(f).copied().flatten().is_some())
            .unwrap_or_else(|| self.head(s))
    }

    /// A session's state: its latest file's (all files of a session carry its facts, R-091).
    fn state(&self, s: usize) -> Option<&'a SessionState> {
        self.state.get(self.latest(s)).copied().flatten()
    }

    /// A session's status at the minute on show; not known when the data gave no state for it.
    fn status(&self, s: usize) -> Known<Status> {
        self.state(s)
            .map_or_else(truth::not_sent, |st| st.status.clone())
    }
}

fn start(sessions: &[Session], i: usize) -> f64 {
    // a start that is not known (R-090) orders as NaN: after every known one
    sessions
        .get(i)
        .and_then(|s| s.times.start())
        .unwrap_or(f64::NAN)
}

/// Cuts every loop of recorded starters at its earliest session (in order of start), which then has no parent on show
/// and becomes a root, so that every session reaches a root.
fn cut_loops(parent: &mut [Option<usize>], by_start: &[usize]) {
    for &i in by_start {
        let mut walked = HashSet::from([i]);
        let mut at = i;
        while let Some(p) = parent.get(at).copied().flatten() {
            if !walked.insert(p) {
                // `p` lies on a loop: walk the loop once and cut it at its earliest session.
                let mut lap = vec![p];
                let mut q = parent.get(p).copied().flatten();
                while let Some(x) = q.filter(|&x| x != p) {
                    lap.push(x);
                    q = parent.get(x).copied().flatten();
                }
                let first = by_start.iter().copied().find(|s| lap.contains(s));
                if let Some(slot) = first.and_then(|f| parent.get_mut(f)) {
                    *slot = None;
                }
                break;
            }
            at = p;
        }
    }
}

/// A session's state from its files on show (first first): its latest file's with a state (R-091: every file of a
/// session carries its facts; the latest one is where it goes on).
fn latest_state<'a>(
    state: &[Option<&'a SessionState>],
    files: &[usize],
) -> Option<&'a SessionState> {
    files
        .iter()
        .rev()
        .find_map(|&f| state.get(f).copied().flatten())
}

// ---- Now's layers (pictures 01, 12, 13; R-095; ts-S7) --------------------------------------------------------------

/// What a fold of Now holds (pictures 01 and 12): sessions a later sibling continued, finished sessions, or sessions
/// that reported. A fold never holds a session that works, asks him, stopped with no report, or whose word is not known
/// (README of the pictures: "nothing that works, asks or stopped is folded"), nor a box with any such session inside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoldKind {
    /// "3 earlier, continued by these": each was continued by a later session of the same starter.
    Continued,
    /// "2 finished sessions".
    Finished,
    /// "3 reports, 1 new".
    Reports,
}

/// One fold of Now: boxes of one layer, all started by the same session (or all at the top), drawn as one row.
#[derive(Debug, Clone, PartialEq)]
pub struct Fold {
    pub kind: FoldKind,
    /// The box the fold stands at on its layer: its last folded box, drawn as the fold's row, never as a box.
    pub at: BoxId,
    /// The folded boxes, in order of start (`at` among them).
    pub boxes: Vec<WorkBox>,
    /// How many of them carry a new report.
    pub new: usize,
}

/// The word of a known `Word`; `None` when not known.
#[must_use]
pub const fn word_value(k: &Known<Word>) -> Option<Word> {
    match k {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => Some(*value),
        Known::NotKnown { .. } => None,
    }
}

/// A session's word on Now (R-092) with how it is known: the screens' word where the data carries one; else the
/// reader's status where it is one of the pictures' words (working, asks you, finished), known as that status is; else
/// the screens' word as sent, not known. Quiet and left unfinished are not words of the pictures, so they give no word
/// here (the box keeps the reader's word on its own line): no word is guessed from them (R-090).
#[must_use]
pub fn now_word(session: &Session, state: Option<&SessionState>) -> Known<Word> {
    if session.said.word.is_known() {
        return session.said.word.clone();
    }
    let word = |st: Status| match st {
        Status::Working => Some(Word::Working),
        Status::WaitsForYou => Some(Word::AsksYou),
        Status::Finished => Some(Word::Finished),
        Status::Quiet | Status::Abandoned => None,
    };
    match state.map(|x| &x.status) {
        Some(Known::Recorded { value, place }) => word(*value).map_or_else(
            || session.said.word.clone(),
            |w| Known::recorded(w, place.clone()),
        ),
        Some(Known::WorkedOut { value, rule }) => word(*value).map_or_else(
            || session.said.word.clone(),
            |w| Known::worked_out(w, *rule),
        ),
        Some(Known::NotKnown { .. }) | None => session.said.word.clone(),
    }
}

/// How many layers his trees have among the sessions on show at minute `now`: 1 for his top sessions alone, and one
/// more for each generation of sessions a record says they started. At least 1.
#[must_use]
pub fn layer_count(
    sessions: &[Session],
    states: &[SessionState],
    takes: &[TookOver],
    now: f64,
) -> u32 {
    let on = on_show_set(sessions, states, now);
    Tree::new(sessions, states, takes, &on).layer_count()
}

/// Now at `layer` (1 of N to N of N; pictures 12, 01, 13): the first page, then every session the boxes on show started,
/// one layer at a time, `layer` layers in all (clamped to 1..=N). Below N each group of boxes started by one session
/// (and the top) folds as the pictures fold ([`FoldKind`]): continued and finished boxes fold when two or more are
/// alike; then, while more than [`LEVEL_LIMIT`] rows stand in the group, the boxes that reported. At N of N nothing is
/// folded: every layer is on show. A folded box opens to nothing: what it started stays inside it.
pub fn layers_to(
    sessions: &[Session],
    states: &[SessionState],
    takes: &[TookOver],
    layer: u32,
    now: f64,
) -> Layers {
    let on = on_show_set(sessions, states, now);
    let day = Tree::new(sessions, states, takes, &on);
    let of = day.layer_count();
    let at = layer.clamp(1, of);
    let every = at >= of;
    let mut levels = Vec::new();
    let mut groups = vec![day.top_boxes()];
    for d in 1..=at {
        let mut level = BoxLevel::default();
        let mut next = Vec::new();
        for g in groups {
            let (shown, folds) = if every {
                (g, Vec::new())
            } else {
                day.fold_group(g)
            };
            if d < at {
                for b in shown.iter().filter(|b| !folds.iter().any(|f| f.at == b.id)) {
                    next.push(day.child_boxes(b.root));
                }
            }
            level.boxes.extend(shown);
            level.folds.extend(folds);
        }
        levels.push(level);
        groups = next;
    }
    Layers {
        levels,
        starter: (0..sessions.len())
            .map(|i| day.parent.get(day.head(i)).copied().flatten())
            .collect(),
    }
}

impl Tree<'_> {
    /// A session's word on Now, from its latest file with a state ([`now_word`]).
    fn word(&self, s: usize) -> Known<Word> {
        let f = self.latest(s);
        self.sessions.get(f).map_or_else(truth::not_sent, |x| {
            now_word(x, self.state.get(f).copied().flatten())
        })
    }

    /// How many layers the deepest of the top boxes reaches (at least 1).
    fn layer_count(&self) -> u32 {
        let mut most = 1_u32;
        for b in self.top_boxes() {
            let mut seen = HashSet::new();
            let mut layer = vec![b.root];
            let mut n = 0_u32;
            while !layer.is_empty() {
                n = n.saturating_add(1);
                layer = layer
                    .into_iter()
                    .filter(|&s| seen.insert(s))
                    .flat_map(|s| self.children.get(s).cloned().unwrap_or_default())
                    .collect();
            }
            most = most.max(n);
        }
        most
    }

    /// What a box folds as, if it may fold: every session in it reported, carries a new report or finished, nothing
    /// waits or works inside it; then continued where a later session outside it took over its root's job, else by its
    /// holder's word.
    fn fold_kind(&self, b: &WorkBox) -> Option<FoldKind> {
        let quiet = b.members.iter().all(|&s| {
            matches!(
                word_value(&self.word(s)),
                Some(Word::Reported | Word::NewReport | Word::Finished)
            )
        });
        if !quiet || !b.waits_inside.is_empty() || b.works_inside {
            return None;
        }
        let continued = self
            .taken_by
            .get(b.root)
            .copied()
            .flatten()
            .is_some_and(|by| !b.members.contains(&by));
        if continued {
            return Some(FoldKind::Continued);
        }
        match word_value(&self.word(b.holder)) {
            Some(Word::Finished) => Some(FoldKind::Finished),
            Some(Word::Reported | Word::NewReport) => Some(FoldKind::Reports),
            _ => None,
        }
    }

    /// One group of boxes (those one session started, or the top) as Now shows it below N of N: the boxes on show,
    /// each fold standing as its last box, and the folds.
    fn fold_group(&self, boxes: Vec<WorkBox>) -> (Vec<WorkBox>, Vec<Fold>) {
        let kinds: Vec<Option<FoldKind>> = boxes.iter().map(|b| self.fold_kind(b)).collect();
        let mut gone = vec![false; boxes.len()];
        let mut groups: Vec<(FoldKind, Vec<usize>)> = Vec::new();
        let rows = |gone: &[bool], folds: usize| {
            gone.iter().filter(|g| !**g).count().saturating_add(folds)
        };
        for kind in [FoldKind::Continued, FoldKind::Finished, FoldKind::Reports] {
            if kind == FoldKind::Reports && rows(&gone, groups.len()) <= LEVEL_LIMIT {
                break;
            }
            let idx: Vec<usize> = kinds
                .iter()
                .enumerate()
                .filter(|(i, k)| **k == Some(kind) && !gone.get(*i).copied().unwrap_or(true))
                .map(|(i, _)| i)
                .collect();
            if idx.len() < 2 {
                continue;
            }
            for &i in &idx {
                if let Some(g) = gone.get_mut(i) {
                    *g = true;
                }
            }
            groups.push((kind, idx));
        }
        let folds: Vec<Fold> = groups
            .into_iter()
            .map(|(kind, idx)| {
                let folded: Vec<WorkBox> =
                    idx.iter().filter_map(|&i| boxes.get(i).cloned()).collect();
                let new = folded
                    .iter()
                    .filter(|b| word_value(&self.word(b.holder)) == Some(Word::NewReport))
                    .count();
                Fold {
                    kind,
                    at: folded.last().map(|b| b.id.clone()).unwrap_or_default(),
                    boxes: folded,
                    new,
                }
            })
            .collect();
        let shown = boxes
            .into_iter()
            .zip(gone)
            .filter(|(b, g)| !*g || folds.iter().any(|f| f.at == b.id))
            .map(|(b, _)| b)
            .collect();
        (shown, folds)
    }
}
