//! The plan view drawn (unit pv-view-2; owner: r58-0039): one [`Screen`] of `levels` into the flat draw list of
//! `layout::draw` (FM-15), and the state the checks C-081 to C-086 read (`window.__tool.plan`, CHECKS.md section 3.I).
//!
//! The spec is the approved second drawing, `C:/planview-poc/v2/` (`poc.html` and its shots): boxes holding a short
//! summary, joined by the lines `levels` placed; a step's mark is shape first, colour second (`glyph()` and `sq()` of the
//! drawing); a box wears its state on its edge (solid, dashed, green, amber or grey). Every box is one keyed node whose
//! `act` is the path it leads to (a JSON array of keys from the group down, or `"all"`); the page walks the list and
//! knows nothing of the plan.
//!
//! The step facts (files, commands, helpers, time, tokens) are read from the same data as [`Plan`] into [`Facts`]: the
//! reader writes them (`reader::plan`), the layout does not need them. Pure Rust, no browser; every entry returns a
//! `Result` (FM-30).

use serde::{Deserialize, Serialize};

use super::PlanError;
use super::data::{Plan, Session, StepState};
use super::screen::{
    Anchor, Block, BlockKind, Geom, Head, Ink, ListEnd, Mark, Screen, Seg, Summary, Target, View,
    Wire, WireKind,
};
use super::shape::{self, mark, name, part_of, steps_of, tally, title_kind};
use crate::layout::draw::{Attr, DrawList, Layer, NodeHead, Seg as D, Tag, Val};
use crate::layout::js::{self, num};
use crate::layout::text::{ApproxMeasure, fit, wrap};

// ---------------------------------------------------------------------------------------------------------------------
// The facts of a step, as the reader writes them

/// The step facts of the whole group, read from the reader's data (the fields `Plan` leaves out).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Facts {
    /// One a session, in the order of the data.
    pub sessions: Vec<SessionFacts>,
}

/// One session's facts.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct SessionFacts {
    /// The full session id (the transcript's file name).
    pub id: String,
    /// The short id the layout uses.
    pub short: String,
    /// Its plan's lists and steps.
    pub plan: PlanFacts,
    /// Work outside every step.
    pub extras: ExtraFacts,
}

/// A session's lists and steps.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct PlanFacts {
    /// Every list the plan tool wrote, in time order.
    pub versions: Vec<Version>,
    /// The steps, by number.
    pub steps: Vec<StepFacts>,
}

/// One list the plan tool wrote.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Version {
    /// Its steps in written order.
    pub items: Vec<u32>,
    /// When (ms).
    pub t: f64,
}

/// Calls made while no step was in progress.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ExtraFacts {
    /// How many.
    pub calls: f64,
}

/// One step's work.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct StepFacts {
    /// Its number.
    pub n: u32,
    /// Its last text.
    pub text: String,
    /// Every text it had.
    pub names: Vec<String>,
    /// Time in progress (ms).
    pub ms: Option<f64>,
    /// Its spans in progress `[start, end]` (ms).
    pub spans: Vec<[Option<f64>; 2]>,
    /// When it went on the list (ms).
    #[serde(rename = "addedAt")]
    pub added_at: Option<f64>,
    /// Tokens of the session and of its helpers.
    pub tokens: Tokens,
    /// Files changed by the session in the step.
    pub files: Vec<FileFact>,
    /// Commands run by the session in the step.
    pub commands: Vec<CommandFact>,
    /// Helpers started in the step.
    pub helpers: Vec<HelperFact>,
    /// Files read or searched.
    pub reads: f64,
}

/// Tokens of a step.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(default)]
pub struct Tokens {
    /// The session's own.
    pub own: f64,
    /// Its helpers'.
    pub helpers: f64,
}

/// A file changed.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct FileFact {
    /// Its path.
    pub path: String,
    /// Its short name.
    pub short: String,
    /// `created`, `edited` or `rewritten`.
    pub how: String,
    /// Changes made by `Write` (0 in data that does not count them, as the drawing's own data).
    pub writes: f64,
    /// Changes made by `Edit`.
    pub edits: f64,
    /// Lines added and removed.
    pub add: f64,
    /// Lines removed.
    pub del: f64,
}

/// A command run.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CommandFact {
    /// When (ms).
    pub t: f64,
    /// What it did, in words.
    pub text: String,
    /// The command line as it was run (empty in data that has none, as the drawing's own data).
    pub line: String,
    /// A check (a test or a build).
    pub check: bool,
    /// It failed.
    pub failed: bool,
}

/// A helper started.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct HelperFact {
    /// Its description.
    pub desc: String,
    /// Its agent type.
    #[serde(rename = "type")]
    pub kind: String,
    /// Its model.
    pub model: String,
    /// Started (ms).
    pub t: f64,
    /// Ended (ms).
    pub t1: Option<f64>,
    /// A hook refused the start.
    pub refused: bool,
    /// Its tokens.
    pub tokens: Option<f64>,
    /// It finished.
    pub finished: bool,
    /// Files it changed.
    pub files: Vec<FileFact>,
    /// Commands it ran.
    pub commands: Vec<CommandFact>,
}

impl Facts {
    /// The facts of the session `short`.
    #[must_use]
    pub fn session(&self, short: &str) -> Option<&SessionFacts> {
        self.sessions.iter().find(|s| s.short == short)
    }
}

impl SessionFacts {
    /// The facts of step `n`.
    #[must_use]
    pub fn step(&self, n: u32) -> Option<&StepFacts> {
        self.plan.steps.iter().find(|s| s.n == n)
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Words and times

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Minutes since the epoch on the reader's clock (`tz` is `Date.getTimezoneOffset()`: minutes behind UTC).
fn local_min(t: f64, tz: f64) -> f64 {
    (t / 60_000.0).floor() - tz
}

/// `hm(t)`: `15:44`.
#[must_use]
pub fn hm(t: f64, tz: f64) -> String {
    let r = local_min(t, tz).rem_euclid(1440.0);
    format!("{:02}:{:02}", (r / 60.0).floor(), r.rem_euclid(60.0))
}

/// `dm(t)`: `24 Nov` (days to the civil date, H. Hinnant's algorithm).
#[must_use]
pub fn dm(t: f64, tz: f64) -> String {
    let z = (local_min(t, tz) / 1440.0).floor() + 719_468.0;
    let era = (z / 146_097.0).floor();
    let doe = z - era * 146_097.0;
    let yoe = ((doe - (doe / 1460.0).floor() + (doe / 36_524.0).floor()
        - (doe / 146_096.0).floor())
        / 365.0)
        .floor();
    let doy = doe - (365.0 * yoe + (yoe / 4.0).floor() - (yoe / 100.0).floor());
    let mp = ((5.0 * doy + 2.0) / 153.0).floor();
    let d = doy - ((153.0 * mp + 2.0) / 5.0).floor() + 1.0;
    let m = if mp < 10.0 { mp + 2.0 } else { mp - 10.0 };
    let month = js::index(m)
        .and_then(|i| MONTHS.get(i))
        .copied()
        .unwrap_or("");
    format!("{d} {month}")
}

/// `dur(ms)`: `under 1 min`, `24 min`, `3 h 46 min`, `3 days`.
#[must_use]
pub fn dur(ms: f64) -> String {
    let m = js::round(ms / 60_000.0);
    if m < 1.0 {
        return "under 1 min".to_owned();
    }
    if m < 60.0 {
        return format!("{m} min");
    }
    let h = (m / 60.0).floor();
    if h >= 48.0 {
        return format!("{} days", js::round(h / 24.0));
    }
    let rest = m.rem_euclid(60.0);
    if js::truthy(rest) {
        format!("{h} h {rest} min")
    } else {
        format!("{h} h")
    }
}

/// `MM(n)`: `8.7 M`, `412 K`.
#[must_use]
pub fn tokens_words(n: f64) -> String {
    if n >= 1e6 {
        format!("{:.1} M", n / 1e6)
    } else {
        // `+ 0.0` writes -0 as 0, as JavaScript's String does
        format!("{} K", js::round(n / 1e3) + 0.0)
    }
}

fn plural(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

/// `list(a)`: `a`, `a and b`, `a, b and c`.
fn and_list(a: &[String]) -> String {
    match a.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, head)) => format!("{} and {last}", head.join(", ")),
    }
}

/// The class of a mark (`cl()`): what decides the glyph and the box edge.
const fn mark_class(m: Mark) -> &'static str {
    match m {
        Mark::Done => "done",
        Mark::DoneOnly => "doneOnly",
        Mark::Now => "now",
        Mark::Open => "open",
        Mark::Dropped => "dropped",
        Mark::Pending => "pending",
    }
}

const fn summary_class(s: Summary) -> &'static str {
    match s {
        Summary::Now => "now",
        Summary::Open => "open",
        Summary::Done => "done",
        Summary::DoneOnly => "doneOnly",
        Summary::Pending => "pending",
        Summary::Dropped => "dropped",
        Summary::Mixed => "mixed",
    }
}

/// A step's state as the checks name it (`done`, `doneOnly`, `now`, `open`, `dropped`, `notReached`, `next`).
#[must_use]
pub const fn state_name(s: StepState) -> &'static str {
    match s {
        StepState::Done => "done",
        StepState::DoneOnly => "doneOnly",
        StepState::Now => "now",
        StepState::Open => "open",
        StepState::Dropped => "dropped",
        StepState::NotReached => "notReached",
        StepState::Next => "next",
    }
}

/// A part box's summary as the checks name it: it says done only when every step under it is done.
#[must_use]
pub const fn summary_name(s: Summary) -> &'static str {
    match s {
        Summary::Pending => "notReached",
        other => summary_class(other),
    }
}

fn state_words(s: StepState, live: bool) -> &'static str {
    match s {
        StepState::Done => "done",
        StepState::DoneOnly => "ticked done, never marked started",
        StepState::Now => "in progress now",
        StepState::Open => "left in progress",
        StepState::Dropped => "dropped from the list unfinished",
        StepState::NotReached | StepState::Next => {
            if live {
                "next"
            } else {
                "not reached"
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Paths: what a box leads to, as keys from the group down

/// The key of a part at the session level.
#[must_use]
pub fn part_key(n: u32) -> String {
    format!("part {n}")
}

/// The key of a part row in the group view: the session's id, a slash, the part's key (a box key, not a file path).
fn session_part_key(session: &str, part: u32) -> String {
    let mut key = String::from(session);
    key.push('/');
    key.push_str(&part_key(part));
    key
}

/// The key of step `n` of a session: its text, and `#k` for the k-th step of the same text in the order the steps were
/// added (the list that added it, then its place in the plan), as the checks number them (pv-plan.mjs
/// `planOfTranscript`).
#[must_use]
pub fn step_key(s: &Session, n: u32) -> String {
    let Ok(step) = shape::step(s, n) else {
        return format!("step {n}");
    };
    let same = s
        .plan
        .steps
        .iter()
        .filter(|x| x.text == step.text && (x.ver, x.n) <= (step.ver, step.n))
        .count();
    if same > 1 {
        format!("{}#{same}", step.text)
    } else {
        step.text.clone()
    }
}

/// The full id of the session `short` (the short id when the facts lack it).
#[must_use]
pub fn session_id(facts: &Facts, short: &str) -> String {
    facts
        .session(short)
        .map_or_else(|| short.to_owned(), |f| f.id.clone())
}

/// The path of a place: `[]`, `[session]`, `[session, part]`, `[session, part, step]`.
#[must_use]
pub fn path_of(plan: &Plan, facts: &Facts, t: &Target) -> Vec<String> {
    let mut out = Vec::new();
    let Some(sh) = t.session.as_deref() else {
        return out;
    };
    if t.view == View::Group {
        return out;
    }
    out.push(session_id(facts, sh));
    if t.view == View::Session {
        return out;
    }
    let Some(s) = plan.sessions.iter().find(|x| x.short == sh) else {
        return out;
    };
    let step = t.step.unwrap_or(0);
    let part = t
        .part
        .filter(|&p| p > 0)
        .or_else(|| part_of(s, step))
        .unwrap_or(0);
    out.push(part_key(part));
    if t.view == View::Step {
        out.push(step_key(s, step));
    }
    out
}

/// The place of a path (its keys as [`path_of`] writes them; a session may also be named by its short id).
///
/// # Errors
/// A key names a session, part or step the data does not have.
pub fn target_of(plan: &Plan, facts: &Facts, path: &[String]) -> Result<Target, PlanError> {
    let Some((sid, rest)) = path.split_first() else {
        return Ok(Target::new(View::Group, "", 0, 0, false));
    };
    let s = plan
        .sessions
        .iter()
        .find(|s| s.short == *sid || session_id(facts, &s.short) == *sid)
        .ok_or_else(|| PlanError::Missing("session", sid.clone()))?;
    let Some((pk, rest)) = rest.split_first() else {
        return Ok(Target::new(View::Session, &s.short, 0, 0, false));
    };
    let p = s
        .shape
        .parts
        .iter()
        .find(|p| part_key(p.n) == *pk)
        .ok_or_else(|| PlanError::Missing("part", pk.clone()))?;
    let Some(sk) = rest.first() else {
        return Ok(Target::new(View::Part, &s.short, p.n, 0, false));
    };
    let n = s
        .plan
        .steps
        .iter()
        .map(|x| x.n)
        .find(|&n| step_key(s, n) == *sk)
        .ok_or_else(|| PlanError::Missing("step", sk.clone()))?;
    Ok(Target::new(View::Step, &s.short, p.n, n, false))
}

/// What a click on a box does: the JSON of its path, or `"all"` for everything at once.
fn act_of(plan: &Plan, facts: &Facts, t: &Target) -> String {
    if t.whole {
        return "\"all\"".to_owned();
    }
    let keys: Vec<String> = path_of(plan, facts, t)
        .iter()
        .map(|k| format!("\"{}\"", json_escape(k)))
        .collect();
    format!("[{}]", keys.join(","))
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// What the checks read: the level unfolded, what is drawn, and the form measured (CHECKS.md section 3.I)

/// A node of the level's data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DataNode {
    /// Its key.
    pub key: String,
    /// What holds it (what a fold hides it in).
    pub parent: Option<String>,
    /// Its state.
    pub status: Option<String>,
    /// A node of another level, shown as a stub.
    pub outside: bool,
}

/// A link of the level's data, or a drawn one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DataLink {
    /// From.
    pub from: String,
    /// To.
    pub to: String,
    /// `started`, `names a file it wrote`, `plan` (written order), `time` (order worked).
    pub kind: String,
}

/// The level unfolded.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LevelData {
    /// Its nodes.
    pub nodes: Vec<DataNode>,
    /// Its links.
    pub links: Vec<DataLink>,
}

/// A drawn box.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BoxState {
    /// Its key (a node of the data).
    pub key: String,
    /// What it says.
    pub status: Option<String>,
    /// It hides nodes under it.
    pub folded: bool,
    /// The nodes it hides.
    pub hides: Vec<String>,
    /// A stub of a node of another level.
    pub stub: bool,
    /// It can be gone into.
    pub enter: bool,
}

/// A step as the session level shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StepEntry {
    /// Its key.
    pub key: String,
    /// Every text it had.
    pub names: Vec<String>,
    /// What happened to it.
    pub status: String,
}

/// A file a step changed, and how (`write` or `edit`, the tool's words).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DetailFile {
    /// Its path.
    pub path: String,
    /// `write` or `edit`.
    pub how: String,
}

/// A helper a step started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DetailHelper {
    /// Its description.
    pub key: String,
}

/// One step up close.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Detail {
    /// The step's key, its only name: its text, and `#k` when other steps had the same text (a reworded item is a
    /// step of its own, so the texts a step had are its key's).
    pub step: String,
    /// Files changed.
    pub files: Vec<DetailFile>,
    /// Commands run: each command line, or its words where the data has no line.
    pub commands: Vec<String>,
    /// Helpers started.
    pub helpers: Vec<DetailHelper>,
    /// Time in progress (ms).
    pub ms: f64,
    /// Tokens of the session and its helpers.
    pub tokens: f64,
}

/// The form of a level, measured from its links.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Measured {
    /// `tree`, `dag` or `graph`.
    pub form: &'static str,
    /// Nodes.
    pub nodes: usize,
    /// Nodes with more than one parent.
    pub multi_parent: usize,
    /// Cycles (strongly connected parts of more than one node, or a node linked to itself).
    pub cycles: usize,
}

/// The state of one screen, as `window.__tool.plan(path)` gives it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LevelState {
    /// `group`, `session`, `part`, `step` or `all`.
    pub level: &'static str,
    /// The keys from the top (the breadcrumb).
    pub path: Vec<String>,
    /// The form drawn.
    pub form: &'static str,
    /// The level unfolded (none for everything at once).
    pub data: Option<LevelData>,
    /// What is drawn.
    pub boxes: Vec<BoxState>,
    /// The links drawn.
    pub links: Vec<DataLink>,
    /// The session (session level and below).
    pub session: Option<String>,
    /// The session still runs.
    pub live: bool,
    /// The session's steps (session level).
    pub steps: Option<Vec<StepEntry>>,
    /// Calls outside every step (session level).
    pub extras: Option<f64>,
    /// The step up close (step level).
    pub detail: Option<Detail>,
}

/// `shapeOf()` of the checks: a cycle makes a graph; else a node with two parents a DAG; else a tree.
#[must_use]
pub fn measure(data: &LevelData) -> Measured {
    let mut keys: Vec<&str> = data.nodes.iter().map(|n| n.key.as_str()).collect();
    for l in &data.links {
        for k in [l.from.as_str(), l.to.as_str()] {
            if !keys.contains(&k) {
                keys.push(k);
            }
        }
    }
    let at = |k: &str| keys.iter().position(|x| *x == k);
    let mut succ: Vec<Vec<usize>> = vec![Vec::new(); keys.len()];
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); keys.len()];
    for l in &data.links {
        if let (Some(a), Some(b)) = (at(&l.from), at(&l.to)) {
            if let Some(s) = succ.get_mut(a)
                && !s.contains(&b)
            {
                s.push(b);
            }
            if let Some(p) = preds.get_mut(b)
                && !p.contains(&a)
            {
                p.push(a);
            }
        }
    }
    let multi_parent = preds.iter().filter(|p| p.len() > 1).count();
    let cycles = cycles(&succ);
    let form = if cycles > 0 {
        "graph"
    } else if multi_parent > 0 {
        "dag"
    } else {
        "tree"
    };
    Measured {
        form,
        nodes: data.nodes.len(),
        multi_parent,
        cycles,
    }
}

/// Strongly connected parts of more than one node, or a node linked to itself (Tarjan, iterative).
fn cycles(succ: &[Vec<usize>]) -> usize {
    let n = succ.len();
    let mut index: Vec<Option<usize>> = vec![None; n];
    let mut low: Vec<usize> = vec![0; n];
    let mut on: Vec<bool> = vec![false; n];
    let mut stack: Vec<usize> = Vec::new();
    let mut next = 0_usize;
    let mut found = 0_usize;
    for root in 0..n {
        if index.get(root).copied().flatten().is_some() {
            continue;
        }
        // (node, the next successor to look at)
        let mut work: Vec<(usize, usize)> = vec![(root, 0)];
        while let Some(&(v, i)) = work.last() {
            if i == 0 && index.get(v).copied().flatten().is_none() {
                if let Some(x) = index.get_mut(v) {
                    *x = Some(next);
                }
                if let Some(x) = low.get_mut(v) {
                    *x = next;
                }
                next = next.saturating_add(1);
                stack.push(v);
                if let Some(x) = on.get_mut(v) {
                    *x = true;
                }
            }
            let ws = succ.get(v).map_or(&[][..], Vec::as_slice);
            if let Some(&w) = ws.get(i) {
                if let Some(top) = work.last_mut() {
                    top.1 = i.saturating_add(1);
                }
                match index.get(w).copied().flatten() {
                    None => work.push((w, 0)),
                    Some(iw) if on.get(w).copied().unwrap_or(false) => {
                        if let Some(x) = low.get_mut(v) {
                            *x = (*x).min(iw);
                        }
                    }
                    Some(_) => {}
                }
                continue;
            }
            work.pop();
            let lv = low.get(v).copied().unwrap_or(0);
            if let Some(&(u, _)) = work.last()
                && let Some(x) = low.get_mut(u)
            {
                *x = (*x).min(lv);
            }
            if Some(lv) == index.get(v).copied().flatten() {
                let mut size = 0_usize;
                while let Some(w) = stack.pop() {
                    if let Some(x) = on.get_mut(w) {
                        *x = false;
                    }
                    size = size.saturating_add(1);
                    if w == v {
                        break;
                    }
                }
                if size > 1 || ws.contains(&v) {
                    found = found.saturating_add(1);
                }
            }
        }
    }
    found
}

fn link(from: String, to: String, kind: &str) -> DataLink {
    DataLink {
        from,
        to,
        kind: kind.to_owned(),
    }
}

/// The wire pairs of one kind class on the screen.
fn carried(screen: &Screen, kinds: &[WireKind]) -> Vec<(i64, i64)> {
    screen
        .wires
        .iter()
        .filter(|w| kinds.contains(&w.kind))
        .flat_map(|w| w.links.iter().copied())
        .collect()
}

const TIME_WIRES: [WireKind; 6] = [
    WireKind::Worked,
    WireKind::Jump,
    WireKind::Back,
    WireKind::Together,
    WireKind::StubIn,
    WireKind::StubOut,
];

/// The order worked between steps: one link each time the work moved from a step to another (`time`).
fn time_pairs(s: &Session) -> Vec<(u32, u32)> {
    let mut seq: Vec<u32> = Vec::new();
    for e in &s.shape.seq {
        if seq.last() != Some(&e.n) {
            seq.push(e.n);
        }
    }
    let mut out: Vec<(u32, u32)> = Vec::new();
    for w in seq.windows(2) {
        if let [a, b] = w
            && !out.contains(&(*a, *b))
        {
            out.push((*a, *b));
        }
    }
    out
}

/// The written order of the last list (`plan`).
fn plan_pairs(f: Option<&SessionFacts>) -> Vec<(u32, u32)> {
    let Some(v) = f.and_then(|f| f.plan.versions.last()) else {
        return Vec::new();
    };
    v.items
        .windows(2)
        .filter_map(|w| match w {
            [a, b] => Some((*a, *b)),
            _ => None,
        })
        .collect()
}

/// The state of a screen for the checks.
///
/// # Errors
/// The screen names a session, part or step the data does not have.
pub fn level_state(plan: &Plan, facts: &Facts, screen: &Screen) -> Result<LevelState, PlanError> {
    let at = &screen.at;
    let path = path_of(plan, facts, at);
    let mut st = LevelState {
        level: "group",
        path,
        form: "tree",
        data: None,
        boxes: Vec::new(),
        links: Vec::new(),
        session: None,
        live: false,
        steps: None,
        extras: None,
        detail: None,
    };
    if at.whole {
        st.level = "all";
        st.path = Vec::new();
        st.form = measure(&group_data(plan, facts, screen).0).form;
        st.boxes = whole_boxes(plan, facts, screen);
        return Ok(st);
    }
    let Some(s) = at
        .session
        .as_deref()
        .and_then(|sh| plan.sessions.iter().find(|x| x.short == sh))
        .filter(|_| at.view != View::Group)
    else {
        let (data, boxes, links) = group_data(plan, facts, screen);
        st.form = measure(&data).form;
        st.data = Some(data);
        st.boxes = boxes;
        st.links = links;
        return Ok(st);
    };
    let f = facts.session(&s.short);
    st.session = Some(session_id(facts, &s.short));
    st.live = s.live;
    let (data, boxes, links) = match at.view {
        View::Session => {
            st.level = "session";
            st.steps = Some(
                s.plan
                    .steps
                    .iter()
                    .map(|x| StepEntry {
                        key: step_key(s, x.n),
                        names: f
                            .and_then(|f| f.step(x.n))
                            .map(|y| y.names.clone())
                            .filter(|v| !v.is_empty())
                            .unwrap_or_else(|| vec![x.text.clone()]),
                        status: state_name(x.state).to_owned(),
                    })
                    .collect(),
            );
            st.extras = Some(f.map_or(0.0, |f| f.extras.calls));
            session_data(s, f, screen)?
        }
        _ => {
            let part = shape::part(s, at.part.unwrap_or(0))?;
            st.level = if at.view == View::Step {
                "step"
            } else {
                "part"
            };
            if at.view == View::Step {
                st.detail = Some(detail(s, f, at.step.unwrap_or(0)));
            }
            part_data(
                s,
                f,
                part,
                (at.view == View::Step).then_some(at.step.unwrap_or(0)),
                screen,
            )?
        }
    };
    st.form = measure(&data).form;
    st.data = Some(data);
    st.boxes = boxes;
    st.links = links;
    Ok(st)
}

type Unfolded = (LevelData, Vec<BoxState>, Vec<DataLink>);

fn outside_key(short: &str, k: usize) -> String {
    format!("outside {short} {}", k.saturating_add(1))
}

fn group_data(plan: &Plan, facts: &Facts, screen: &Screen) -> Unfolded {
    let mut data = LevelData::default();
    let mut boxes = Vec::new();
    let mut drawn = Vec::new();
    let id = |sh: &str| session_id(facts, sh);
    for s in &plan.sessions {
        data.nodes.push(DataNode {
            key: id(&s.short),
            parent: None,
            status: None,
            outside: false,
        });
        boxes.push(BoxState {
            key: id(&s.short),
            status: None,
            folded: false,
            hides: Vec::new(),
            stub: false,
            enter: true,
        });
    }
    let started = carried(screen, &[WireKind::Started]);
    let named = carried(screen, &[WireKind::FileNamed]);
    for l in &plan.structure.links {
        let dl = link(id(&l.from), id(&l.to), &l.kind);
        let pair = (shape::place_id(plan, &l.from), shape::place_id(plan, &l.to));
        let on = if l.files.is_some() { &named } else { &started };
        if on.contains(&pair) {
            drawn.push(dl.clone());
        }
        data.links.push(dl);
    }
    for (i, s) in plan.sessions.iter().enumerate() {
        let out: Vec<_> = plan
            .structure
            .leaving
            .iter()
            .filter(|l| l.from == s.short)
            .collect();
        let shown = screen.blocks.iter().any(|b| {
            matches!(&b.kind, BlockKind::Outside { index, .. } if usize::try_from(*index).ok() == Some(i))
        });
        let leaving_drawn = shown && screen.wires.iter().any(|w| w.kind == WireKind::Leaving);
        for (k, _) in out.iter().enumerate() {
            let key = outside_key(&s.short, k);
            data.nodes.push(DataNode {
                key: key.clone(),
                parent: None,
                status: None,
                outside: true,
            });
            let dl = link(id(&s.short), key.clone(), "started");
            if shown {
                boxes.push(BoxState {
                    key,
                    status: None,
                    folded: false,
                    hides: Vec::new(),
                    stub: true,
                    enter: false,
                });
                if leaving_drawn {
                    drawn.push(dl.clone());
                }
            }
            data.links.push(dl);
        }
    }
    (data, boxes, drawn)
}

fn session_data(
    s: &Session,
    f: Option<&SessionFacts>,
    screen: &Screen,
) -> Result<Unfolded, PlanError> {
    let mut data = LevelData::default();
    let mut boxes = Vec::new();
    for p in &s.shape.parts {
        let sum = shape::summary(s, p)?;
        data.nodes.push(DataNode {
            key: part_key(p.n),
            parent: None,
            status: Some(summary_name(sum).to_owned()),
            outside: false,
        });
        boxes.push(BoxState {
            key: part_key(p.n),
            status: Some(summary_name(sum).to_owned()),
            folded: true,
            hides: p.steps.iter().map(|&n| step_key(s, n)).collect(),
            stub: false,
            enter: true,
        });
    }
    for x in &s.plan.steps {
        data.nodes.push(DataNode {
            key: step_key(s, x.n),
            parent: part_of(s, x.n).map(part_key),
            status: Some(state_name(x.state).to_owned()),
            outside: false,
        });
    }
    let moves = carried(screen, &TIME_WIRES);
    let rail = screen.wires.iter().any(|w| w.kind == WireKind::Rail);
    let order: Vec<u32> = s.shape.parts.iter().map(|p| p.n).collect();
    let next_to = |a: u32, b: u32| {
        order
            .windows(2)
            .any(|w| matches!(w, [x, y] if *x == a && *y == b))
    };
    let mut drawn = Vec::new();
    for (a, b) in plan_pairs(f) {
        let dl = link(step_key(s, a), step_key(s, b), "plan");
        let (pa, pb) = (part_of(s, a), part_of(s, b));
        // the written order: inside a part its list, between parts the rail of the written order
        let one_box = s.shape.parts.iter().any(|p| {
            let shown = |n: u32| p.steps.contains(&n) || shape::ghosts(s, p).contains(&n);
            shown(a) && shown(b)
        });
        if pa == pb || one_box || (rail && matches!((pa, pb), (Some(x), Some(y)) if next_to(x, y)))
        {
            drawn.push(dl.clone());
        }
        data.links.push(dl);
    }
    for (a, b) in time_pairs(s) {
        let dl = link(step_key(s, a), step_key(s, b), "time");
        let (pa, pb) = (part_of(s, a), part_of(s, b));
        let shown = match (pa, pb) {
            (Some(x), Some(y)) if x == y => true,
            (Some(x), Some(y)) => moves.contains(&(i64::from(x), i64::from(y))),
            _ => false,
        };
        if shown {
            drawn.push(dl.clone());
        }
        data.links.push(dl);
    }
    Ok((data, boxes, drawn))
}

/// The part level (`focus` = `None`: the part's steps are the level) or the step level (`focus` = the opened step: it
/// is the level, and the part's other steps down the left are context, shown as stubs one click away).
fn part_data(
    s: &Session,
    f: Option<&SessionFacts>,
    p: &super::data::Part,
    focus: Option<u32>,
    screen: &Screen,
) -> Result<Unfolded, PlanError> {
    let mut data = LevelData::default();
    let mut boxes = Vec::new();
    let inside = |n: u32| focus.map_or_else(|| p.steps.contains(&n), |k| k == n);
    let mut outside: Vec<u32> = Vec::new();
    for x in steps_of(s, p)? {
        if !inside(x.n) {
            outside.push(x.n);
            continue;
        }
        data.nodes.push(DataNode {
            key: step_key(s, x.n),
            parent: focus.is_none().then(|| part_key(p.n)),
            status: Some(state_name(x.state).to_owned()),
            outside: false,
        });
        boxes.push(BoxState {
            key: step_key(s, x.n),
            status: Some(state_name(x.state).to_owned()),
            folded: false,
            hides: Vec::new(),
            stub: false,
            enter: focus.is_none(),
        });
    }
    let moves = carried(screen, &TIME_WIRES);
    let rail = screen.wires.iter().any(|w| w.kind == WireKind::Rail);
    let mut drawn = Vec::new();
    let in_part = |n: u32| p.steps.contains(&n);
    for (a, b) in plan_pairs(f) {
        // the written order inside the part: its rail joins each step to the next
        if !(in_part(a) && in_part(b)) || !(inside(a) || inside(b)) {
            continue;
        }
        let dl = link(step_key(s, a), step_key(s, b), "plan");
        let adjacent = p
            .steps
            .windows(2)
            .any(|w| matches!(w, [x, y] if *x == a && *y == b));
        if rail && adjacent {
            drawn.push(dl.clone());
        }
        data.links.push(dl);
    }
    for (a, b) in time_pairs(s) {
        if !(inside(a) || inside(b)) {
            continue;
        }
        for n in [a, b] {
            if !inside(n) && !outside.contains(&n) {
                outside.push(n);
            }
        }
        let dl = link(step_key(s, a), step_key(s, b), "time");
        if moves.contains(&(i64::from(a), i64::from(b))) {
            drawn.push(dl.clone());
        }
        data.links.push(dl);
    }
    for n in outside {
        let st = shape::step(s, n)?;
        let key = step_key(s, n);
        data.nodes.push(DataNode {
            key: key.clone(),
            parent: part_of(s, n).map(part_key),
            status: Some(state_name(st.state).to_owned()),
            outside: true,
        });
        boxes.push(BoxState {
            key,
            status: Some(state_name(st.state).to_owned()),
            folded: false,
            hides: Vec::new(),
            stub: true,
            enter: false,
        });
    }
    Ok((data, boxes, drawn))
}

/// `write` for a file made or written whole, `edit` for one edited (the tool that changed it).
fn how_of(how: &str) -> &'static str {
    if how == "edited" { "edit" } else { "write" }
}

fn detail(s: &Session, f: Option<&SessionFacts>, n: u32) -> Detail {
    let x = f.and_then(|f| f.step(n));
    Detail {
        step: step_key(s, n),
        files: x.map_or_else(Vec::new, |x| {
            x.files
                .iter()
                .flat_map(|f| {
                    let path = f.path.replace('\\', "/");
                    let hows: Vec<&str> = if f.writes > 0.0 || f.edits > 0.0 {
                        [("write", f.writes), ("edit", f.edits)]
                            .into_iter()
                            .filter(|&(_, n)| n > 0.0)
                            .map(|(h, _)| h)
                            .collect()
                    } else {
                        vec![how_of(&f.how)]
                    };
                    hows.into_iter().map(move |h| DetailFile {
                        path: path.clone(),
                        how: h.to_owned(),
                    })
                })
                .collect()
        }),
        commands: x.map_or_else(Vec::new, |x| {
            x.commands
                .iter()
                .map(|c| {
                    if c.line.is_empty() {
                        c.text.clone()
                    } else {
                        c.line.clone()
                    }
                })
                .collect()
        }),
        helpers: x.map_or_else(Vec::new, |x| {
            x.helpers
                .iter()
                .map(|h| DetailHelper {
                    key: h.desc.clone(),
                })
                .collect()
        }),
        ms: x.and_then(|x| x.ms).unwrap_or(0.0),
        tokens: x.map_or(0.0, |x| x.tokens.own + x.tokens.helpers),
    }
}

fn whole_boxes(plan: &Plan, facts: &Facts, screen: &Screen) -> Vec<BoxState> {
    screen
        .blocks
        .iter()
        .filter_map(|b| match &b.kind {
            BlockKind::SessionRow { index, .. } => {
                let s = usize::try_from(*index)
                    .ok()
                    .and_then(|i| plan.sessions.get(i))?;
                Some(BoxState {
                    key: session_id(facts, &s.short),
                    status: None,
                    folded: true,
                    hides: s.shape.parts.iter().map(|p| part_key(p.n)).collect(),
                    stub: false,
                    enter: true,
                })
            }
            BlockKind::PartRow { part, summary, .. } => {
                let sh = b.target.as_ref().and_then(|t| t.session.clone())?;
                Some(BoxState {
                    key: session_part_key(&session_id(facts, &sh), *part),
                    status: Some(summary_name(*summary).to_owned()),
                    folded: true,
                    hides: Vec::new(),
                    stub: false,
                    enter: true,
                })
            }
            _ => None,
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------------------------------
// Drawing

const INK: &str = "#18212d";
const INK2: &str = "#3d4a5c";
const MUT: &str = "#5d6b7c";
const WORK: &str = "#178f60";
const WORK_BG: &str = "#ecf9f2";
const GAP: &str = "#c97a00";
const GAP_BG: &str = "#fff4dc";
const GAP_TEXT: &str = "#8a4f00";
const QUIET: &str = "#8a95a3";
const WAIT: &str = "#1463dd";
const FAIL: &str = "#d42a1c";
const HELPER: &str = "#6f7d8f";
const LINE: &str = "#c3cad3";
const HAIR: &str = "#e9ecf0";
const PLANE: &str = "#f5f6f8";
const WHITE: &str = "#fff";

/// The page's width and height of the drawing.
pub const WIDTH: f64 = 1870.0;
/// Height.
pub const HEIGHT: f64 = 1050.0;

struct Pen2<'a> {
    fill: &'a str,
    stroke: &'a str,
    width: f64,
    dash: Option<&'a str>,
}

/// The edge a box wears for its state.
fn edge(class: &str) -> Pen2<'static> {
    let (fill, stroke, width, dash) = match class {
        "done" => (WHITE, INK2, 2.0, None),
        "doneOnly" => (WHITE, INK2, 2.0, Some("7 4")),
        "now" => (WORK_BG, WORK, 3.0, None),
        "open" => ("#fffaf0", GAP, 3.0, None),
        "dropped" => (GAP_BG, GAP, 2.0, Some("7 4")),
        "mixed" => (WHITE, GAP, 2.0, None),
        _ => (WHITE, LINE, 2.0, None),
    };
    Pen2 {
        fill,
        stroke,
        width,
        dash,
    }
}

/// A font: size, weight and colour.
type F<'a> = (f64, f64, &'a str);

/// The drawing context: the list, the reader's clock and the text measure.
struct Cx<'a> {
    out: &'a mut DrawList,
    tz: f64,
    m: ApproxMeasure,
}

impl Cx<'_> {
    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, rx: f64, p: &Pen2<'_>) {
        let mut a: Vec<(Attr, Val<'_>)> = vec![
            (Attr::X, Val::Num(x)),
            (Attr::Y, Val::Num(y)),
            (Attr::Width, Val::Num(w)),
            (Attr::Height, Val::Num(h)),
            (Attr::Rx, Val::Num(rx)),
            (Attr::Fill, Val::Str(p.fill)),
        ];
        if js::truthy(p.width) {
            a.push((Attr::Stroke, Val::Str(p.stroke)));
            a.push((Attr::StrokeWidth, Val::Num(p.width)));
        }
        if let Some(d) = p.dash {
            a.push((Attr::StrokeDasharray, Val::Str(d)));
        }
        self.out.open(Tag::Rect, &a);
        self.out.end();
    }

    fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64, rx: f64, fill: &str) {
        self.rect(
            x,
            y,
            w,
            h,
            rx,
            &Pen2 {
                fill,
                stroke: fill,
                width: 0.0,
                dash: None,
            },
        );
    }

    fn text(&mut self, x: f64, y: f64, s: &str, (size, weight, fill): F<'_>, anchor: Anchor) {
        let anchor = match anchor {
            Anchor::Start => "start",
            Anchor::Middle => "middle",
            Anchor::End => "end",
        };
        self.out.open(
            Tag::Text,
            &[
                (Attr::X, Val::Num(x)),
                (Attr::Y, Val::Num(y)),
                (Attr::FontSize, Val::Num(size)),
                (Attr::FontWeight, Val::Num(weight)),
                (Attr::Fill, Val::Str(fill)),
                (Attr::TextAnchor, Val::Str(anchor)),
            ],
        );
        self.out.content(s);
        self.out.end();
    }

    /// Words wrapped to `w`, at most `lines` lines; returns the baseline after the last line.
    fn para(
        &mut self,
        x: f64,
        y: f64,
        s: &str,
        (size, weight, fill): F<'_>,
        w: f64,
        lines: f64,
    ) -> f64 {
        let lh = js::round(size * 1.3);
        let mut at = y;
        for l in wrap(&self.m, s, size, weight, w, lines) {
            self.text(x, at, &l, (size, weight, fill), Anchor::Start);
            at += lh;
        }
        at
    }

    fn fit(&self, s: &str, size: f64, weight: f64, w: f64) -> String {
        fit(&self.m, s, size, weight, w)
    }

    fn path(&mut self, segs: &[D], stroke: &str, width: f64, fill: &str) {
        self.out.open(
            Tag::Path,
            &[
                (Attr::D, Val::Path(segs)),
                (Attr::Fill, Val::Str(fill)),
                (Attr::Stroke, Val::Str(stroke)),
                (Attr::StrokeWidth, Val::Num(width)),
                (Attr::StrokeLinecap, Val::Str("round")),
                (Attr::StrokeLinejoin, Val::Str("round")),
            ],
        );
        self.out.end();
    }

    fn circle(
        &mut self,
        x: f64,
        y: f64,
        r: f64,
        fill: &str,
        stroke: Option<(&str, f64, Option<&str>)>,
    ) {
        let mut a: Vec<(Attr, Val<'_>)> = vec![
            (Attr::Cx, Val::Num(x)),
            (Attr::Cy, Val::Num(y)),
            (Attr::R, Val::Num(r)),
            (Attr::Fill, Val::Str(fill)),
        ];
        if let Some((c, w, d)) = stroke {
            a.push((Attr::Stroke, Val::Str(c)));
            a.push((Attr::StrokeWidth, Val::Num(w)));
            if let Some(d) = d {
                a.push((Attr::StrokeDasharray, Val::Str(d)));
            }
        }
        self.out.open(Tag::Circle, &a);
        self.out.end();
    }

    /// `glyph(state, x, y, r)` of the drawing: one mark a state, shape first, colour second.
    fn glyph(&mut self, class: &str, x: f64, y: f64, r: f64) {
        let tick = |c: &str, cx: &mut Self| {
            cx.path(
                &[
                    D::M(x - r * 0.45, y + r * 0.05),
                    D::RelL(r * 0.32, r * 0.34),
                    D::RelL(r * 0.6, -r * 0.72),
                ],
                c,
                r * 0.22,
                "none",
            );
        };
        let k = r * 0.36;
        match class {
            "done" => {
                self.circle(x, y, r, INK2, None);
                tick(WHITE, self);
            }
            "doneOnly" => {
                self.circle(x, y, r - 1.0, WHITE, Some((INK2, 2.0, Some("3 2.6"))));
                tick(INK2, self);
            }
            "now" => {
                self.circle(x, y, r, WORK, None);
                self.circle(x, y, k, WHITE, None);
            }
            "open" => {
                self.circle(x, y, r - 1.5, WHITE, Some((GAP, 3.0, None)));
                self.fill_rect(x - r * 0.34, y - r * 0.36, r * 0.22, r * 0.72, 0.0, GAP);
                self.fill_rect(x + r * 0.12, y - r * 0.36, r * 0.22, r * 0.72, 0.0, GAP);
            }
            "dropped" => {
                self.circle(x, y, r - 1.0, GAP_BG, Some((GAP, 1.5, None)));
                self.path(
                    &[
                        D::M(x - k, y - k),
                        D::RelL(2.0 * k, 2.0 * k),
                        D::M(x + k, y - k),
                        D::RelL(-2.0 * k, 2.0 * k),
                    ],
                    GAP,
                    r * 0.22,
                    "none",
                );
            }
            _ => self.circle(x, y, r - 1.0, WHITE, Some((QUIET, 2.0, None))),
        }
    }

    /// `sq(state, n, z, ghost)`: a step as a small square, with its number when `n` is given.
    fn square(&mut self, class: &str, x: f64, y: f64, z: f64, n: Option<u32>) {
        let (fill, stroke, width, dash, tc) = match class {
            "done" => (INK2, INK2, 0.0, None, WHITE),
            "doneOnly" => (WHITE, INK2, 1.8, Some("3 2"), INK2),
            "now" => (WORK, WORK, 0.0, None, WHITE),
            "open" => (WHITE, GAP, 3.0, None, GAP_TEXT),
            "dropped" => (GAP_BG, GAP, 1.5, Some("3 2"), GAP_TEXT),
            _ => (WHITE, QUIET, 1.6, None, MUT),
        };
        self.rect(
            x + 1.5,
            y + 1.5,
            z - 3.0,
            z - 3.0,
            3.0,
            &Pen2 {
                fill,
                stroke,
                width,
                dash,
            },
        );
        if class == "dropped" {
            self.path(
                &[D::M(x + 4.0, y + z - 4.0), D::L(x + z - 4.0, y + 4.0)],
                GAP,
                1.5,
                "none",
            );
        }
        if let Some(n) = n {
            self.text(
                x + z / 2.0,
                y + z / 2.0 + 4.0,
                &n.to_string(),
                (11.5, 700.0, tc),
                Anchor::Middle,
            );
        }
    }

    fn pill(&mut self, x: f64, y: f64, s: &str, fill: &str, color: &str) -> f64 {
        let w = crate::layout::text::tw(&self.m, s, 12.5, 600.0) + 16.0;
        self.fill_rect(x, y - 13.0, w, 19.0, 9.5, fill);
        self.text(x + 8.0, y + 1.0, s, (12.5, 600.0, color), Anchor::Start);
        w
    }

    fn caps(&mut self, x: f64, y: f64, s: &str, anchor: Anchor) {
        self.text(x, y, &s.to_uppercase(), (11.5, 400.0, MUT), anchor);
    }

    fn time(&self, t: f64) -> String {
        hm(t, self.tz)
    }

    fn day(&self, t: f64) -> String {
        dm(t, self.tz)
    }
}

/// Draws one screen into `out` (cleared first): the lines layer, one keyed node a box, the band above and the key
/// below. `tz` is the reader's `Date.getTimezoneOffset()`.
///
/// # Errors
/// A box names a session, part or step the data does not have.
pub fn draw(
    plan: &Plan,
    facts: &Facts,
    screen: &Screen,
    tz: f64,
    out: &mut DrawList,
) -> Result<(), PlanError> {
    out.clear();
    let mut cx = Cx {
        out,
        tz,
        m: ApproxMeasure,
    };
    cx.out.set_layer(Layer::Lines);
    for w in &screen.wires {
        wire(&mut cx, w);
    }
    for l in &screen.labels {
        label(&mut cx, l.x, l.y, &l.text, l.size, l.anchor);
    }
    let s0 = screen
        .at
        .session
        .as_deref()
        .and_then(|sh| plan.sessions.iter().find(|s| s.short == sh));
    for (i, b) in screen.blocks.iter().enumerate() {
        let s = block_session(plan, b).or(s0);
        let head = NodeHead {
            key: block_key(b, i),
            kind: block_kind(&b.kind).to_owned(),
            x: b.rect.x,
            y: b.rect.y,
            act: b
                .target
                .as_ref()
                .map(|t| act_of(plan, facts, t))
                .unwrap_or_default(),
            back: false,
            tip: String::new(),
        };
        cx.out.begin_node(&head);
        block(&mut cx, plan, facts, s, b)?;
        cx.out.end();
    }
    if let Some(s) = s0.filter(|_| screen.at.view == View::Step && !screen.at.whole) {
        cx.out.begin_node(&NodeHead {
            key: "detail".to_owned(),
            kind: "detail".to_owned(),
            x: 584.0,
            y: 128.0,
            ..NodeHead::default()
        });
        step_detail(
            &mut cx,
            s,
            facts.session(&s.short),
            screen.at.step.unwrap_or(0),
        )?;
        cx.out.end();
    }
    cx.out.begin_node(&NodeHead {
        key: "band".to_owned(),
        kind: "band".to_owned(),
        x: 24.0,
        y: 70.0,
        ..NodeHead::default()
    });
    band(&mut cx, plan, s0, screen)?;
    cx.out.end();
    cx.out.begin_node(&NodeHead {
        key: "key".to_owned(),
        kind: "key".to_owned(),
        x: 24.0,
        y: 1004.0,
        ..NodeHead::default()
    });
    key(&mut cx, s0.is_some_and(|s| s.live));
    cx.out.end();
    Ok(())
}

fn block_session<'a>(plan: &'a Plan, b: &Block) -> Option<&'a Session> {
    let index = match &b.kind {
        BlockKind::Session { index, .. }
        | BlockKind::Outside { index, .. }
        | BlockKind::SessionRow { index, .. } => Some(*index),
        _ => None,
    };
    if let Some(i) = index {
        return usize::try_from(i).ok().and_then(|i| plan.sessions.get(i));
    }
    let sh = b.target.as_ref()?.session.as_deref()?;
    plan.sessions.iter().find(|s| s.short == sh)
}

fn block_key(b: &Block, i: usize) -> String {
    match &b.kind {
        BlockKind::Session { index, .. } => format!("session {index}"),
        BlockKind::Part { part, .. } => format!("part {part}"),
        BlockKind::Step { step, .. } => format!("step {step}"),
        BlockKind::StepRow { step, .. } => format!("row {step}"),
        BlockKind::Outside { index, .. } => format!("outside {index}"),
        BlockKind::SessionRow { index, .. } => format!("srow {index}"),
        BlockKind::PartRow { part, .. } => format!("prow {i} {part}"),
        _ => format!("{} {i}", block_kind(&b.kind)),
    }
}

const fn block_kind(k: &BlockKind) -> &'static str {
    match k {
        BlockKind::Session { .. } => "session",
        BlockKind::Part { .. } => "part",
        BlockKind::Step { .. } => "step",
        BlockKind::StepRow { .. } => "steprow",
        BlockKind::ListWritten { .. } => "listwritten",
        BlockKind::ListEnded(_) => "listended",
        BlockKind::Outside { .. } => "outside",
        BlockKind::CarriedIn { .. } => "carried",
        BlockKind::StepShape { .. } => "stepshape",
        BlockKind::SessionRow { .. } => "sessionrow",
        BlockKind::PartRow { .. } => "partrow",
    }
}

fn ink(i: Ink) -> &'static str {
    match i {
        Ink::Dark => INK2,
        Ink::Rail => LINE,
        Ink::Grey => HELPER,
    }
}

fn wire(cx: &mut Cx<'_>, w: &Wire) {
    let segs: Vec<D> = match &w.geom {
        Geom::Line([x1, y1, x2, y2]) => vec![D::M(*x1, *y1), D::L(*x2, *y2)],
        Geom::Path(p) => p
            .iter()
            .map(|s| match *s {
                Seg::Move(x, y) => D::M(x, y),
                Seg::RightBy(d) => D::RelH(d),
                Seg::VertTo(y) => D::V(y),
                Seg::HorizTo(x) => D::H(x),
                Seg::Cubic([a, b, c, d, e, f]) => D::C(a, b, c, d, e, f),
            })
            .collect(),
    };
    let mut a: Vec<(Attr, Val<'_>)> = vec![
        (Attr::D, Val::Path(&segs)),
        (Attr::Stroke, Val::Str(ink(w.pen.ink))),
        (Attr::StrokeWidth, Val::Num(w.pen.width)),
        (Attr::Fill, Val::Str("none")),
    ];
    let dash = w.pen.dash.map(|[d, g]| format!("{d} {g}"));
    if let Some(d) = &dash {
        a.push((Attr::StrokeDasharray, Val::Str(d)));
    }
    match w.pen.head {
        Head::Dark => a.push((Attr::MarkerEnd, Val::Str("url(#pvah)"))),
        Head::Grey => a.push((Attr::MarkerEnd, Val::Str("url(#pvahq)"))),
        Head::None => {}
    }
    cx.out.open(Tag::Path, &a);
    cx.out.end();
}

/// `T()`: a label with a white halo, so it reads over a line.
fn label(cx: &mut Cx<'_>, x: f64, y: f64, s: &str, size: f64, anchor: Anchor) {
    let anchor = match anchor {
        Anchor::Start => "start",
        Anchor::Middle => "middle",
        Anchor::End => "end",
    };
    cx.out.open(
        Tag::Text,
        &[
            (Attr::X, Val::Num(x)),
            (Attr::Y, Val::Num(y)),
            (Attr::FontSize, Val::Num(size)),
            (Attr::Fill, Val::Str(INK2)),
            (Attr::TextAnchor, Val::Str(anchor)),
            (Attr::PaintOrder, Val::Str("stroke")),
            (Attr::Stroke, Val::Str(WHITE)),
            (Attr::StrokeWidth, Val::Num(4.0)),
            (Attr::StrokeLinejoin, Val::Str("round")),
        ],
    );
    cx.out.content(s);
    cx.out.end();
}

fn step_text(s: &Session, n: u32) -> String {
    shape::step(s, n).map_or_else(|_| format!("step {n}"), |x| x.text.clone())
}

fn go(cx: &mut Cx<'_>, w: f64, h: f64, s: &str) {
    cx.text(w - 14.0, h - 14.0, s, (13.5, 400.0, WAIT), Anchor::End);
}

fn block(
    cx: &mut Cx<'_>,
    plan: &Plan,
    facts: &Facts,
    s: Option<&Session>,
    b: &Block,
) -> Result<(), PlanError> {
    let w = b.rect.w.unwrap_or(240.0);
    let h = b.rect.h.unwrap_or(80.0);
    let need = || PlanError::Missing("session", "of a box".to_owned());
    match &b.kind {
        BlockKind::Session { .. } => session_box(cx, plan, s.ok_or_else(need)?, b, w, h),
        BlockKind::Part {
            part,
            summary,
            own,
            ghosts,
            kept_done,
        } => {
            let s = s.ok_or_else(need)?;
            let pf = PartFacts {
                part: *part,
                summary: *summary,
                own,
                ghosts,
                kept_done,
            };
            part_box(cx, s, &pf, (w, h))
        }
        BlockKind::Step { step, mark } => {
            let s = s.ok_or_else(need)?;
            step_box(cx, s, facts.session(&s.short), (*step, *mark), (w, h), true)
        }
        BlockKind::StepRow { step, mark } => {
            let s = s.ok_or_else(need)?;
            if b.selected {
                cx.rect(
                    -6.0,
                    -6.0,
                    w + 12.0,
                    h + 12.0,
                    12.0,
                    &Pen2 {
                        fill: "none",
                        stroke: WAIT,
                        width: 3.0,
                        dash: None,
                    },
                );
            }
            step_box(
                cx,
                s,
                facts.session(&s.short),
                (*step, *mark),
                (w, h),
                false,
            )
        }
        BlockKind::ListWritten { part, t } => {
            cx.rect(
                0.0,
                0.0,
                w,
                h,
                10.0,
                &Pen2 {
                    fill: PLANE,
                    stroke: LINE,
                    width: 1.5,
                    dash: None,
                },
            );
            cx.text(
                14.0,
                26.0,
                &format!("Part {part}"),
                (15.0, 700.0, INK),
                Anchor::Start,
            );
            cx.text(
                14.0,
                48.0,
                "list written",
                (13.0, 400.0, MUT),
                Anchor::Start,
            );
            let when = format!("{}, {}", cx.day(*t), cx.time(*t));
            cx.text(14.0, 68.0, &when, (13.0, 400.0, INK2), Anchor::Start);
            Ok(())
        }
        BlockKind::ListEnded(end) => {
            cx.rect(
                0.0,
                0.0,
                w,
                h,
                10.0,
                &Pen2 {
                    fill: PLANE,
                    stroke: LINE,
                    width: 1.5,
                    dash: None,
                },
            );
            let (a, c) = match end {
                ListEnd::Rewritten { part, t } => (
                    "list rewritten".to_owned(),
                    format!("as part {part} at {}", cx.time(*t)),
                ),
                ListEnd::Still => ("still its list".to_owned(), "the session runs".to_owned()),
                ListEnd::Quiet { t } => (
                    "session went quiet".to_owned(),
                    t.map_or_else(String::new, |t| format!("at {}", cx.time(t))),
                ),
            };
            cx.text(14.0, 30.0, &a, (14.0, 700.0, INK), Anchor::Start);
            cx.para(14.0, 52.0, &c, (13.0, 400.0, MUT), w - 24.0, 2.0);
            Ok(())
        }
        BlockKind::Outside { titles, .. } => {
            let bh = 30.0 + num(titles.len()) * 18.0;
            cx.rect(
                0.0,
                0.0,
                w,
                bh,
                6.0,
                &Pen2 {
                    fill: WHITE,
                    stroke: QUIET,
                    width: 1.2,
                    dash: Some("4 3"),
                },
            );
            cx.caps(12.0, 20.0, "Started, outside this group", Anchor::Start);
            let mut y = 38.0;
            for t in titles {
                let line = cx.fit(t, 13.0, 400.0, w - 24.0);
                cx.text(12.0, y, &line, (13.0, 400.0, INK2), Anchor::Start);
                y += 18.0;
            }
            Ok(())
        }
        BlockKind::CarriedIn { steps } => {
            let s = s.ok_or_else(need)?;
            let words: Vec<String> = steps
                .iter()
                .map(|&n| {
                    let from =
                        part_of(s, n).map_or_else(String::new, |p| format!(" (from part {p})"));
                    format!("step {n}{from}")
                })
                .collect();
            cx.caps(
                0.0,
                0.0,
                "Also on this list, carried in unfinished",
                Anchor::Start,
            );
            cx.text(
                0.0,
                20.0,
                &and_list(&words),
                (13.5, 400.0, INK2),
                Anchor::Start,
            );
            Ok(())
        }
        BlockKind::StepShape { step } => {
            let s = s.ok_or_else(need)?;
            let x = facts.session(&s.short).and_then(|f| f.step(*step));
            let hs = x.map_or(0, |x| x.helpers.len());
            let refused = x.map_or(0, |x| x.helpers.iter().filter(|h| h.refused).count());
            let files = x.map_or(0, |x| x.files.len());
            let mut words = format!("This step started {}", plural(hs, "helper"));
            if refused > 0 {
                words.push_str(&format!(" ({refused} refused)"));
            }
            words.push_str(&format!(
                ". {} changed by this session.",
                plural(files, "file")
            ));
            cx.caps(0.0, 0.0, "Shape measured", Anchor::Start);
            cx.para(0.0, 20.0, &words, (13.5, 400.0, INK2), w, 3.0);
            Ok(())
        }
        BlockKind::SessionRow { index, live } => {
            let s = s.ok_or_else(need)?;
            let p = edge(if *live { "now" } else { "pending" });
            cx.rect(0.0, 0.0, w, h, 8.0, &p);
            cx.circle(18.0, 20.0, 10.0, INK, None);
            cx.text(
                18.0,
                24.5,
                &index.saturating_add(1).to_string(),
                (12.0, 700.0, WHITE),
                Anchor::Middle,
            );
            cx.para(
                36.0,
                25.0,
                &name(&s.title),
                (14.0, 600.0, INK),
                w - 48.0,
                2.0,
            );
            let when = format!("{} {}", cx.day(s.start), cx.time(s.start));
            cx.text(12.0, h - 10.0, &when, (12.0, 400.0, MUT), Anchor::Start);
            Ok(())
        }
        BlockKind::PartRow {
            part,
            summary,
            cells,
        } => {
            let z = 22.0;
            let bw = 16.0 + num(cells.len()) * (z + 3.0) + 38.0;
            let p = edge(summary_class(*summary));
            cx.rect(0.0, 0.0, bw, 40.0, 7.0, &p);
            cx.text(
                10.0,
                25.0,
                &format!("P{part}"),
                (12.5, 700.0, INK2),
                Anchor::Start,
            );
            let mut x = 40.0;
            for c in cells {
                if c.marked {
                    cx.rect(
                        x - 1.0,
                        8.0,
                        z + 2.0,
                        z + 2.0,
                        4.0,
                        &Pen2 {
                            fill: "none",
                            stroke: WAIT,
                            width: 2.5,
                            dash: None,
                        },
                    );
                }
                cx.square(mark_class(c.mark), x, 9.0, z, Some(c.step));
                x += z + 3.0;
            }
            Ok(())
        }
    }
}

fn session_box(
    cx: &mut Cx<'_>,
    plan: &Plan,
    s: &Session,
    b: &Block,
    w: f64,
    h: f64,
) -> Result<(), PlanError> {
    let BlockKind::Session {
        index,
        live,
        strip,
        finished_last,
        current,
        next,
        more_next,
        left_behind,
    } = &b.kind
    else {
        return Ok(());
    };
    let p = if *live {
        edge("now")
    } else {
        Pen2 {
            fill: WHITE,
            stroke: LINE,
            width: 2.0,
            dash: None,
        }
    };
    cx.rect(0.0, 0.0, w, h, 8.0, &p);
    cx.circle(25.0, 22.0, 11.0, INK, None);
    cx.text(
        25.0,
        26.5,
        &index.saturating_add(1).to_string(),
        (12.5, 700.0, WHITE),
        Anchor::Middle,
    );
    if *live {
        cx.pill(42.0, 26.0, "running", WORK, WHITE);
    } else {
        cx.pill(42.0, 26.0, "quiet", HAIR, INK2);
    }
    if let Some((k, _)) = title_kind(&s.title) {
        cx.text(w - 14.0, 27.0, k, (13.0, 400.0, MUT), Anchor::End);
    }
    let mut y = cx.para(
        14.0,
        57.0,
        &name(&s.title),
        (17.0, 600.0, INK),
        w - 28.0,
        2.0,
    );
    let when = if *live {
        format!("since {} {}", cx.day(s.start), cx.time(s.start))
    } else {
        let end = s.end.map_or_else(String::new, |e| {
            if cx.day(e) == cx.day(s.start) {
                format!(" to {}", cx.time(e))
            } else {
                format!(" to {} {}", cx.day(e), cx.time(e))
            }
        });
        format!("{} {}{end}", cx.day(s.start), cx.time(s.start))
    };
    y = cx.para(14.0, y + 2.0, &when, (12.5, 400.0, MUT), w - 28.0, 1.0);
    let parts: Vec<String> = plan
        .structure
        .links
        .iter()
        .filter(|l| l.to == s.short && l.files.is_none())
        .filter_map(|l| shape::session_index(plan, &l.from))
        .map(|i| i.saturating_add(1).to_string())
        .collect();
    let from = if parts.is_empty() {
        "no start or hand-over found".to_owned()
    } else {
        format!("started by session {}", and_list(&parts))
    };
    y = cx.para(14.0, y, &from, (12.5, 400.0, MUT), w - 28.0, 2.0);
    y = y.max(150.0) + 8.0;
    cx.caps(
        14.0,
        y,
        &format!(
            "Its plan: {}, {}",
            plural(s.shape.parts.len(), "part"),
            plural(s.plan.steps.len(), "step")
        ),
        Anchor::Start,
    );
    // the strip: each part a group of squares
    let (z, mut x) = (15.0, 14.0);
    y += 8.0;
    for part in strip {
        let pw = num(part.len()) * (z + 2.0) + 6.0;
        if x + pw > w - 10.0 && x > 14.0 {
            x = 14.0;
            y += z + 9.0;
        }
        cx.rect(
            x,
            y - 2.0,
            pw,
            z + 4.0,
            4.0,
            &Pen2 {
                fill: WHITE,
                stroke: HAIR,
                width: 1.2,
                dash: None,
            },
        );
        let mut sx = x + 3.0;
        for m in part {
            cx.square(mark_class(*m), sx, y, z, None);
            sx += z + 2.0;
        }
        x += pw + 5.0;
    }
    y += z + 26.0;
    let item = |cx: &mut Cx<'_>, y: f64, head: &str, n: Option<u32>, empty: &str, more: u32| {
        cx.text(14.0, y, head, (12.5, 400.0, MUT), Anchor::Start);
        match n {
            Some(n) => {
                let mut t = step_text(s, n);
                if more > 0 {
                    t.push_str(&format!(" and {more} more"));
                }
                cx.para(14.0, y + 19.0, &t, (15.0, 400.0, INK), w - 28.0, 2.0) + 4.0
            }
            None => {
                cx.text(14.0, y + 19.0, empty, (15.0, 400.0, QUIET), Anchor::Start);
                y + 42.0
            }
        }
    };
    y = item(
        cx,
        y,
        "Finished last",
        *finished_last,
        "nothing ticked done",
        0,
    );
    y = item(
        cx,
        y,
        if *live { "Now" } else { "Stopped on" },
        *current,
        "nothing in progress",
        0,
    );
    item(
        cx,
        y,
        if *live { "Next" } else { "Not reached" },
        *next,
        "nothing left on the list",
        *more_next,
    );
    let a = &s.after_plan;
    let mut then: Vec<String> = Vec::new();
    for (n, word) in [
        (a.helpers, "helper started"),
        (a.sessions, "session start"),
        (a.writes, "file change"),
    ] {
        if js::truthy(n) {
            then.push(format!("{n} {}", plural_words(word, n)));
        }
    }
    let foot = match s.plan.last_change {
        Some(t) if *left_behind => format!(
            "Plan not touched after {}. Then: {}.",
            cx.time(t),
            then.join(", ")
        ),
        Some(t) if !then.is_empty() => format!(
            "Plan last touched {}; since then {}.",
            cx.time(t),
            then.join(", ")
        ),
        Some(t) => format!("Plan last touched {}.", cx.time(t)),
        None => "No plan written.".to_owned(),
    };
    cx.para(
        14.0,
        h - 54.0,
        &foot,
        (
            12.5,
            if *left_behind { 600.0 } else { 400.0 },
            if *left_behind { GAP_TEXT } else { MUT },
        ),
        w - 28.0,
        2.0,
    );
    go(cx, w, h, "Go into its plan ›");
    Ok(())
}

/// `helper started` -> `helpers started`, `session start` -> `session starts`, `file change` -> `file changes`.
fn plural_words(word: &str, n: f64) -> String {
    if js::feq(n, 1.0) {
        return word.to_owned();
    }
    match word {
        "helper started" => "helpers started".to_owned(),
        other => format!("{other}s"),
    }
}

/// What a part box shows: the part, its summary, its steps, the steps carried in and the done steps it kept.
struct PartFacts<'a> {
    part: u32,
    summary: Summary,
    own: &'a [u32],
    ghosts: &'a [u32],
    kept_done: &'a [u32],
}

fn part_box(
    cx: &mut Cx<'_>,
    s: &Session,
    pf: &PartFacts<'_>,
    (w, h): (f64, f64),
) -> Result<(), PlanError> {
    let PartFacts {
        part,
        summary,
        own,
        ghosts,
        kept_done,
    } = *pf;
    let class = summary_class(summary);
    cx.rect(0.0, 0.0, w, h, 8.0, &edge(class));
    let p = shape::part(s, part)?;
    cx.text(
        14.0,
        27.0,
        &format!("Part {part}"),
        (15.0, 700.0, INK),
        Anchor::Start,
    );
    let when = format!("list written {}", cx.time(p.t));
    cx.text(w - 12.0, 27.0, &when, (12.5, 400.0, MUT), Anchor::End);
    let said = p.said.as_deref().map_or_else(
        || "no message from you just before it".to_owned(),
        |m| format!("after your message: “{m}”"),
    );
    let mut y = cx.para(14.0, 49.0, &said, (12.5, 400.0, MUT), w - 28.0, 2.0) + 12.0;
    let tw = w - 72.0;
    for &n in own {
        let st = shape::step(s, n)?;
        cx.glyph(mark_class(mark(st.state)), 24.0, y - 4.0, 7.5);
        cx.text(50.0, y, &n.to_string(), (12.5, 400.0, MUT), Anchor::End);
        y = cx.para(56.0, y, &st.text, (13.5, 400.0, INK), tw, 3.0) + 8.0;
        if y > h - 90.0 {
            break;
        }
    }
    for &n in ghosts {
        if y > h - 100.0 {
            break;
        }
        let st = shape::step(s, n)?;
        let top = y - 18.0;
        cx.glyph(mark_class(mark(st.state)), 24.0, y - 4.0, 7.5);
        cx.text(50.0, y, &n.to_string(), (12.5, 400.0, MUT), Anchor::End);
        let mut y2 = cx.para(56.0, y, &st.text, (13.5, 400.0, INK), tw, 2.0);
        let from = part_of(s, n).map_or_else(String::new, |f| {
            format!("carried in from part {f}, unfinished")
        });
        y2 = cx.para(56.0, y2 - 2.0, &from, (11.5, 400.0, MUT), tw, 2.0);
        cx.rect(
            8.0,
            top,
            w - 16.0,
            y2 - top - 4.0,
            4.0,
            &Pen2 {
                fill: "none",
                stroke: LINE,
                width: 1.2,
                dash: Some("4 3"),
            },
        );
        y = y2 + 14.0;
    }
    let steps: Vec<_> = own.iter().filter_map(|&n| shape::step(s, n).ok()).collect();
    let words = tally_words(&steps, s.live);
    let kept = if kept_done.is_empty() {
        String::new()
    } else {
        let ns: Vec<String> = kept_done.iter().map(u32::to_string).collect();
        format!("the list also kept done steps {}", and_list(&ns))
    };
    let mut fy = h - 58.0;
    if !kept.is_empty() {
        fy -= 16.0;
    }
    fy = cx.para(14.0, fy, &words, (12.5, 400.0, INK2), w - 28.0, 2.0);
    if !kept.is_empty() {
        cx.para(14.0, fy, &kept, (12.5, 400.0, MUT), w - 28.0, 1.0);
    }
    go(cx, w, h, "Go into its steps ›");
    Ok(())
}

fn tally_words(steps: &[&super::data::Step], live: bool) -> String {
    let c = tally(steps);
    let mut b: Vec<String> = Vec::new();
    for (n, word) in [
        (c.done, "done"),
        (c.done_only, "ticked without a start"),
        (c.now, "in progress now"),
        (c.open, "left in progress"),
        (c.dropped, "dropped"),
        (c.pending, if live { "next" } else { "not reached" }),
    ] {
        if n > 0 {
            b.push(format!("{n} {word}"));
        }
    }
    b.join(" · ")
}

fn step_box(
    cx: &mut Cx<'_>,
    s: &Session,
    f: Option<&SessionFacts>,
    (n, m): (u32, Mark),
    (w, h): (f64, f64),
    big: bool,
) -> Result<(), PlanError> {
    let st = shape::step(s, n)?;
    let class = mark_class(m);
    cx.rect(0.0, 0.0, w, h, 8.0, &edge(class));
    let x = f.and_then(|f| f.step(n));
    cx.glyph(class, 24.0, 22.0, 8.0);
    cx.text(
        42.0,
        27.0,
        &format!("Step {n}"),
        (15.0, 700.0, INK),
        Anchor::Start,
    );
    let mut what = state_words(st.state, s.live).to_owned();
    if let Some(ms) = x.and_then(|x| x.ms).filter(|ms| *ms > 0.0)
        && matches!(st.state, StepState::Done | StepState::Open | StepState::Now)
    {
        what.push_str(&format!(" in {}", dur(ms)));
    }
    let sw = crate::layout::text::tw(&cx.m, &format!("Step {n}"), 15.0, 700.0);
    let color = match class {
        "open" | "dropped" => GAP_TEXT,
        "now" => WORK,
        _ => MUT,
    };
    let what = cx.fit(&what, 12.5, 400.0, w - 60.0 - sw);
    cx.text(50.0 + sw, 27.0, &what, (12.5, 400.0, color), Anchor::Start);
    let lines = if big {
        4.0
    } else {
        ((h - 44.0) / 21.0).floor().max(1.0)
    };
    let y = cx.para(
        14.0,
        52.0,
        &st.text,
        (16.0, if big { 600.0 } else { 400.0 }, INK),
        w - 28.0,
        lines,
    );
    if !big {
        return Ok(());
    }
    let Some(x) = x else {
        return Ok(());
    };
    let mut y = y + 14.0;
    let facts = [
        (
            "Time in progress",
            x.ms.filter(|ms| *ms > 0.0)
                .map_or_else(|| "none".to_owned(), dur),
        ),
        ("Tokens", tokens_words(x.tokens.own + x.tokens.helpers)),
        ("Files changed", x.files.len().to_string()),
        ("Commands run", x.commands.len().to_string()),
        ("Helpers started", x.helpers.len().to_string()),
    ];
    for (k, v) in facts {
        if y > h - 40.0 {
            break;
        }
        cx.text(14.0, y, k, (12.5, 400.0, MUT), Anchor::Start);
        cx.text(w - 14.0, y, &v, (13.5, 600.0, INK2), Anchor::End);
        y += 21.0;
    }
    go(cx, w, h, "Go into this step ›");
    Ok(())
}

/// The step up close, at the right of the step level (the third picture of the first drawing).
fn step_detail(
    cx: &mut Cx<'_>,
    s: &Session,
    f: Option<&SessionFacts>,
    n: u32,
) -> Result<(), PlanError> {
    shape::step(s, n)?;
    let x = f.and_then(|f| f.step(n));
    cx.rect(
        0.0,
        0.0,
        1262.0,
        870.0,
        10.0,
        &Pen2 {
            fill: WHITE,
            stroke: HAIR,
            width: 1.5,
            dash: None,
        },
    );
    let Some(x) = x else {
        cx.text(
            24.0,
            40.0,
            "The reader has no facts for this step.",
            (15.0, 400.0, MUT),
            Anchor::Start,
        );
        return Ok(());
    };
    // time and tokens
    cx.fill_rect(24.0, 22.0, 272.0, 108.0, 8.0, PLANE);
    cx.caps(40.0, 46.0, "Time in progress", Anchor::Start);
    let ms = x.ms.unwrap_or(0.0);
    let t = if ms > 0.0 {
        dur(ms)
    } else {
        "never in progress".to_owned()
    };
    cx.text(40.0, 82.0, &t, (28.0, 600.0, INK), Anchor::Start);
    let first = x.spans.first().and_then(|s| s[0]);
    let last = x.spans.last().and_then(|s| s[1]);
    if let (Some(a), Some(b)) = (first, last) {
        let span = format!("{} to {}", cx.time(a), cx.time(b));
        cx.text(40.0, 108.0, &span, (13.0, 400.0, MUT), Anchor::Start);
    }
    cx.fill_rect(312.0, 22.0, 272.0, 108.0, 8.0, PLANE);
    cx.caps(328.0, 46.0, "Tokens", Anchor::Start);
    let all = x.tokens.own + x.tokens.helpers;
    cx.text(
        328.0,
        82.0,
        &tokens_words(all),
        (28.0, 600.0, INK),
        Anchor::Start,
    );
    let share = if all > 0.0 { x.tokens.own / all } else { 1.0 };
    cx.fill_rect(328.0, 92.0, 240.0, 8.0, 4.0, QUIET);
    cx.fill_rect(328.0, 92.0, (240.0 * share).max(4.0), 8.0, 4.0, INK);
    let split = format!(
        "{} this session, {} its helpers",
        tokens_words(x.tokens.own),
        tokens_words(x.tokens.helpers)
    );
    cx.text(328.0, 118.0, &split, (12.5, 400.0, MUT), Anchor::Start);
    // helpers
    let mut y = 166.0;
    let ran = x.helpers.iter().filter(|h| !h.refused).count();
    let refused = x.helpers.len().saturating_sub(ran);
    section(
        cx,
        24.0,
        y,
        560.0,
        "Helpers started",
        &format!("{ran} ran, {refused} refused"),
    );
    y += 36.0;
    if x.helpers.is_empty() {
        cx.text(24.0, y, "none", (14.0, 400.0, QUIET), Anchor::Start);
        y += 28.0;
    }
    for (k, hp) in x.helpers.iter().enumerate() {
        if k >= 4 {
            let more = format!("and {} more", x.helpers.len().saturating_sub(4));
            cx.text(24.0, y, &more, (12.5, 400.0, MUT), Anchor::Start);
            y += 24.0;
            break;
        }
        let d = 6.0;
        let segs = [
            D::M(30.0, y - 10.0),
            D::RelL(d, d),
            D::RelL(-d, d),
            D::RelL(-d, -d),
            D::Z,
        ];
        if hp.refused {
            cx.path(&segs, FAIL, 1.8, WHITE);
        } else {
            cx.path(&segs, HELPER, 0.0, HELPER);
        }
        let desc = cx.fit(&hp.desc, 14.0, 600.0, 520.0);
        cx.text(46.0, y, &desc, (14.0, 600.0, INK), Anchor::Start);
        if hp.refused {
            cx.text(
                46.0,
                y + 19.0,
                "start refused by a hook, before it ran",
                (12.5, 400.0, FAIL),
                Anchor::Start,
            );
        } else {
            let end = hp.t1.map_or_else(String::new, |t1| {
                format!(" to {} ({})", cx.time(t1), dur(t1 - hp.t))
            });
            let tok = hp
                .tokens
                .map_or_else(String::new, |t| format!(" · {} tokens", tokens_words(t)));
            let line = format!(
                "{}, {} · {}{end}{tok} · {}",
                hp.kind,
                hp.model,
                cx.time(hp.t),
                if hp.finished {
                    "finished"
                } else {
                    "not finished"
                }
            );
            let line = cx.fit(&line, 12.5, 400.0, 520.0);
            cx.text(46.0, y + 19.0, &line, (12.5, 400.0, MUT), Anchor::Start);
        }
        y += 48.0;
    }
    // checks run
    y += 10.0;
    let checks: Vec<&CommandFact> = x.commands.iter().filter(|c| c.check).collect();
    let failed = x.commands.iter().filter(|c| c.failed).count();
    section(
        cx,
        24.0,
        y,
        560.0,
        "Checks run",
        &format!(
            "{} of {} commands, {failed} failed",
            checks.len(),
            x.commands.len()
        ),
    );
    y += 36.0;
    commands(cx, &checks, (24.0, y, 560.0), 860.0 - y, true);
    // files changed
    let mut ry = 40.0;
    section(
        cx,
        614.0,
        ry,
        622.0,
        "Files changed",
        &x.files.len().to_string(),
    );
    ry += 36.0;
    if x.files.is_empty() {
        cx.text(
            614.0,
            ry,
            "none by this session",
            (14.0, 400.0, QUIET),
            Anchor::Start,
        );
        ry += 28.0;
    }
    let shown = x.files.len().min(14);
    for fl in x.files.iter().take(shown) {
        let pill = match fl.how.as_str() {
            "edited" => (HAIR, INK2),
            "rewritten" => (GAP_BG, GAP_TEXT),
            _ => (WORK_BG, WORK),
        };
        cx.fill_rect(614.0, ry - 14.0, 68.0, 19.0, 3.0, pill.0);
        cx.text(648.0, ry, &fl.how, (11.5, 600.0, pill.1), Anchor::Middle);
        let short = if fl.short.is_empty() {
            &fl.path
        } else {
            &fl.short
        };
        let p = cx.fit(short, 14.0, 400.0, 430.0);
        cx.text(694.0, ry, &p, (14.0, 400.0, INK), Anchor::Start);
        let lines = format!("+{} −{}", fl.add, fl.del);
        cx.text(1236.0, ry, &lines, (12.5, 400.0, MUT), Anchor::End);
        cx.fill_rect(614.0, ry + 9.0, 622.0, 1.0, 0.0, HAIR);
        ry += 27.5;
    }
    if x.files.len() > shown {
        cx.text(
            614.0,
            ry,
            &format!("and {} more", x.files.len().saturating_sub(shown)),
            (12.5, 400.0, MUT),
            Anchor::Start,
        );
        ry += 24.0;
    }
    ry += 22.0;
    let other: Vec<&CommandFact> = x.commands.iter().filter(|c| !c.check).collect();
    section(
        cx,
        614.0,
        ry,
        622.0,
        "Other commands",
        &other.len().to_string(),
    );
    ry += 36.0;
    commands(cx, &other, (614.0, ry, 622.0), 850.0 - ry, false);
    let reads = format!("{} files read or searched in this step", x.reads);
    cx.text(614.0, 856.0, &reads, (12.5, 400.0, MUT), Anchor::Start);
    Ok(())
}

fn section(cx: &mut Cx<'_>, x: f64, y: f64, w: f64, head: &str, right: &str) {
    cx.text(x, y, head, (15.0, 600.0, INK), Anchor::Start);
    cx.text(x + w, y, right, (12.5, 400.0, MUT), Anchor::End);
    cx.fill_rect(x, y + 10.0, w, 1.0, 0.0, LINE);
}

/// Command rows down to `room` px; the rest as `and N more`. Returns the next baseline.
fn commands(
    cx: &mut Cx<'_>,
    list: &[&CommandFact],
    (x, y, w): (f64, f64, f64),
    room: f64,
    with_time: bool,
) -> f64 {
    if list.is_empty() {
        cx.text(x, y, "none", (14.0, 400.0, QUIET), Anchor::Start);
        return y + 28.0;
    }
    let rows = (room / 27.5 - 1.0).floor().max(1.0);
    let mut at = y;
    for (k, c) in list.iter().enumerate() {
        if num(k) >= rows {
            let more = format!("and {} more", list.len().saturating_sub(k));
            cx.text(x, at, &more, (12.5, 400.0, MUT), Anchor::Start);
            return at + 24.0;
        }
        let (word, color) = if c.failed {
            ("failed", FAIL)
        } else {
            ("ok", WORK)
        };
        cx.text(x, at, word, (13.0, 700.0, color), Anchor::Start);
        let tw2 = if with_time { w - 110.0 } else { w - 60.0 };
        let t = cx.fit(&c.text, 14.0, 400.0, tw2);
        cx.text(x + 52.0, at, &t, (14.0, 400.0, INK), Anchor::Start);
        if with_time {
            let when = cx.time(c.t);
            cx.text(x + w, at, &when, (12.5, 400.0, MUT), Anchor::End);
        }
        cx.fill_rect(x, at + 9.0, w, 1.0, 0.0, HAIR);
        at += 27.5;
    }
    at
}

/// Capitals are about a quarter wider than the measure's mean letter.
const CAPS_MARGIN: f64 = 1.25;

/// The band above the picture: what this level says in one line.
fn band(
    cx: &mut Cx<'_>,
    plan: &Plan,
    s0: Option<&Session>,
    screen: &Screen,
) -> Result<(), PlanError> {
    cx.fill_rect(0.0, 0.0, 1822.0, 46.0, 4.0, PLANE);
    cx.fill_rect(0.0, 0.0, 5.0, 46.0, 0.0, INK2);
    let at = &screen.at;
    let s = s0.filter(|_| at.view != View::Group && !at.whole);
    let (head, body) = match (s, at.view) {
        _ if at.whole => (
            "Everything at once".to_owned(),
            format!(
                "{}, {}, {}",
                plural(plan.sessions.len(), "session"),
                plural(
                    plan.sessions.iter().map(|s| s.shape.parts.len()).sum(),
                    "part"
                ),
                plural(
                    plan.sessions.iter().map(|s| s.plan.steps.len()).sum(),
                    "step"
                )
            ),
        ),
        (Some(s), View::Session) => {
            let steps: Vec<_> = s.plan.steps.iter().collect();
            (
                "Plan against what happened".to_owned(),
                format!(
                    "{} in {}: {}",
                    plural(steps.len(), "step"),
                    plural(s.shape.parts.len(), "part"),
                    tally_words(&steps, s.live)
                ),
            )
        }
        (Some(s), View::Part) => {
            let p = shape::part(s, at.part.unwrap_or(0))?;
            let steps = steps_of(s, p)?;
            (
                format!("Part {} of {}", p.n, s.shape.parts.len()),
                format!(
                    "list written {}, {}",
                    cx.time(p.t),
                    tally_words(&steps, s.live)
                ),
            )
        }
        (Some(s), View::Step) => {
            let n = at.step.unwrap_or(0);
            let st = shape::step(s, n)?;
            (
                format!("Step {n} of {}", s.plan.steps.len()),
                format!("{}: {}", st.text, state_words(st.state, s.live)),
            )
        }
        _ => {
            let live = plan.sessions.iter().filter(|s| s.live).count();
            (
                "Sessions".to_owned(),
                format!(
                    "{} in this group, {} running; left to right in the order they began",
                    plan.sessions.len(),
                    live
                ),
            )
        }
    };
    cx.caps(20.0, 29.0, &head, Anchor::Start);
    // capitals run wider than the mean letter the measure assumes, so the label's width is taken with a margin:
    // the headline starts clear of it whatever table the page measures with (it overlapped its label in pv-view-3)
    let hw = crate::layout::text::tw(&cx.m, &head.to_uppercase(), 11.5, 400.0) * CAPS_MARGIN;
    let body = cx.fit(&body, 17.0, 600.0, 1780.0 - hw);
    cx.text(32.0 + hw, 30.0, &body, (17.0, 600.0, INK), Anchor::Start);
    Ok(())
}

/// The key of the marks under the picture.
fn key(cx: &mut Cx<'_>, live: bool) {
    cx.fill_rect(0.0, 0.0, 1822.0, 1.0, 0.0, HAIR);
    let mut x = 12.0;
    for (class, words) in [
        ("done", "done"),
        ("doneOnly", "ticked done, never marked started"),
        ("now", "in progress now"),
        ("open", "left in progress"),
        ("dropped", "dropped from the list unfinished"),
        ("pending", if live { "next" } else { "not reached" }),
    ] {
        cx.glyph(class, x, 20.0, 9.0);
        cx.text(x + 18.0, 25.0, words, (13.5, 400.0, INK2), Anchor::Start);
        x += crate::layout::text::tw(&cx.m, words, 13.5, 400.0) + 54.0;
    }
    cx.text(
        x,
        25.0,
        "a box wears the same state on its edge: solid, dashed, green, amber or grey",
        (13.5, 400.0, MUT),
        Anchor::Start,
    );
}

#[cfg(test)]
mod tests;
