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

pub mod boxes;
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

use draw::{DrawList, NodeHead};
use error::LayoutError;
use hits::{Anchors, Bounds, HitBox};
use input::{Config, Day, FileFacts, Memory, SessionState, State};
use text::MeasureText;
use truth::{Basis, Known, Rule, Statement, Status, Why};

/// The source of the hooks block's read time: the reader's own read of the hooks' logs.
pub const HOOKS_SOURCE: &str = "hooks";

/// One source the reader read, with when (I3): a read time is a fact with its record, so a source nobody told us the
/// time of is drawn as not known, never as fresh.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceReading {
    /// `hooks` ([`HOOKS_SOURCE`]), or the name of another source (the app's records, the sessions' files).
    pub source: String,
    /// The read time as the page writes it (machine time), for the text "read 20:02".
    pub clock: String,
    /// The minute of the read, on the scale of `cfg.now`: recorded with `Place::Read`, or not known.
    pub read_at: Known<f64>,
    /// How old a reading may grow before it is stale, in minutes (B12): worked out from the data's own read times (the
    /// longest gap between two reads that followed each other, `Rule::CountedFromFacts`), or not known while fewer
    /// than two reads have been seen. The data comes when the reader reads, not on a fixed tick, so no fixed interval
    /// stands for it.
    pub limit: Known<f64>,
    /// The reads the limit rests on (the two ends of that gap), each recorded with `Place::Read`.
    pub limit_reads: Vec<Known<()>>,
}

/// Seconds in a minute: the stale rule compares whole seconds, the smallest unit its line shows (`wall::span`).
pub const SECONDS: f64 = 60.0;

impl SourceReading {
    /// How old the reading is at `now`, in minutes, known the way the read time is known.
    #[must_use]
    pub fn age(&self, now: f64) -> Known<f64> {
        self.read_at.as_ref().map(|at| js::max(now - *at, 0.0))
    }

    /// The limit in minutes, when it is known.
    #[must_use]
    pub const fn limit_value(&self) -> Option<f64> {
        match &self.limit {
            Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => Some(*value),
            Known::NotKnown { .. } => None,
        }
    }

    /// Whether it is stale at `now`: older than the limit, compared in whole seconds (the unit the block's line
    /// shows, so the words never contradict the word "stale"). `None` when the read time or the limit is not known:
    /// then nothing says it is stale, and nothing says it is fresh.
    #[must_use]
    pub fn stale(&self, now: f64) -> Option<bool> {
        let age = match self.age(now) {
            Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => value,
            Known::NotKnown { .. } => return None,
        };
        let limit = self.limit_value()?;
        Some(js::round(age * SECONDS) > js::round(limit * SECONDS))
    }

    /// The facts a word about staleness rests on: the read, the limit and the reads under the limit.
    #[must_use]
    pub fn stale_under(&self) -> Vec<Known<()>> {
        let mut under = vec![self.read_at.ground(), self.limit.ground()];
        under.extend(self.limit_reads.iter().cloned());
        under
    }
}

/// The sessions one status word covers at the minute, counted from each session's own status as its box carries it
/// (R-090, R-092; B4): a session whose status is not known counts in no word. The count is worked out
/// (`Rule::CountedFromFacts`) and the statuses it counts lie under its statement, so its mark is the weakest of them.
/// The page shows these numbers and counts nothing itself.
#[derive(Debug, Clone, PartialEq)]
pub struct Count {
    /// The sessions counted, in the state's order: `(id, tag)`.
    pub sessions: Vec<(String, String)>,
    /// What the page says ("3 working", "1 session waits for you"), with its mark and the facts under it.
    pub statement: Statement,
}

impl Default for Count {
    /// Before any layout: nothing counted and nothing under it, so the statement is not known.
    fn default() -> Self {
        Self {
            sessions: Vec::new(),
            statement: Statement::new(String::new(), Vec::new()),
        }
    }
}

impl Count {
    /// The sessions of `st` that `counts` takes, with the statement `words(n)` resting on the count's rule and on the
    /// status of each session counted.
    fn of(
        st: &State,
        counts: impl Fn(&SessionState) -> bool,
        words: impl Fn(usize) -> String,
    ) -> Self {
        let mut under = vec![Known::worked_out((), Rule::CountedFromFacts)];
        let mut sessions = Vec::new();
        for x in st.sessions.iter().filter(|x| counts(x)) {
            sessions.push((x.id.clone(), x.tag.clone()));
            under.push(x.status.ground());
        }
        Self {
            statement: Statement::new(words(sessions.len()), under),
            sessions,
        }
    }

    /// How many sessions it counts.
    #[must_use]
    pub const fn n(&self) -> usize {
        self.sessions.len()
    }

    /// The tags counted, in order.
    #[must_use]
    pub fn tags(&self) -> Vec<String> {
        self.sessions.iter().map(|(_, t)| t.clone()).collect()
    }
}

/// The header's counts: working, waiting for him, and the sessions whose status is not known (counted in neither).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatusCounts {
    pub working: Count,
    pub waits: Count,
    pub not_known: Count,
}

impl StatusCounts {
    /// The counts of the state at the minute, from the statuses the boxes carry.
    #[must_use]
    pub fn of(st: &State) -> Self {
        Self {
            working: Count::of(
                st,
                |x| status_is(x, Status::Working),
                |n| format!("{n} working"),
            ),
            waits: Count::of(st, waits_for_you, |n| match n {
                1 => "1 session waits for you".to_string(),
                n => format!("{n} sessions wait for you"),
            }),
            not_known: Count::of(st, |x| !x.status.is_known(), |n| format!("{n} not known")),
        }
    }

    /// The three statements, in the order above.
    #[must_use]
    pub const fn statements(&self) -> [&Statement; 3] {
        [
            &self.working.statement,
            &self.waits.statement,
            &self.not_known.statement,
        ]
    }
}

/// The sources the reader read, which the page hands to the layout beside the day and its state. With none given,
/// every read time is not known.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Readings {
    pub sources: Vec<SourceReading>,
}

impl Readings {
    /// The reading of one source, when the page gave it.
    #[must_use]
    pub fn of(&self, source: &str) -> Option<&SourceReading> {
        self.sources.iter().find(|s| s.source == source)
    }
}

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
    pub fn begin_put(&mut self, p: &Put<'_>) {
        self.list.begin_node(&NodeHead {
            key: p.key.to_string(),
            kind: p.kind.to_string(),
            x: js::r1(p.x),
            y: js::r1(p.y),
            act: p.act.to_string(),
            back: p.back,
            tip: p.tip.to_string(),
        });
        self.bb.ext(p.x, p.y, p.x + p.w, p.y + p.h);
    }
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
    /// draw.js's `working`, today's page's rule (a stretch or a helper running), kept as the frozen layouts hold it
    /// (FM-01.picture). Not a status count: the page shows `counts`, never this (B4).
    pub working: f64,
    pub helpers: f64,
    /// draw.js's `waitingTags` (the page's word where no status was sent), kept as the frozen layouts hold it. The page
    /// shows `counts.waits`, never this (B4).
    pub waiting_tags: Vec<String>,
    /// The counts the header shows, from the statuses the boxes carry, each with its statement and the statuses under
    /// it (B4; the glue's `counts()`).
    pub counts: StatusCounts,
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
    /// How the opened session stands, when one is opened: the reader's status, never a fallback word.
    pub focus_status: Option<Known<Status>>,
    /// The way back (N11): the steps from the first page to the view he is in, the last being where he is. Every step
    /// but the last carries the action that goes back to it.
    pub path: Vec<PathStep>,
    /// The sessions that wait for him, each with the action that goes to it (I2: the count is a path to them).
    pub waits: Vec<WaitStep>,
    /// Each source's reading with its age and whether it is stale (I3).
    pub sources: Vec<SourceAge>,
    /// Now's layer on show and how many his trees have ("2 of 3"; R-095), when the picture is Now's layered tree.
    pub layers: Option<LayerCount>,
}

/// Now's layer on show, 1 to `of`, and how many layers his trees have among the sessions on show.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LayerCount {
    pub at: u32,
    pub of: u32,
}

/// Now's layers when the picture is Now's layered tree (`cfg.layer` on the first page of Now): the layer clamped to 1..=N.
#[must_use]
pub fn now_layers(ctx: &Ctx<'_>) -> Option<LayerCount> {
    let layer = ctx
        .cfg
        .layer
        .filter(|_| !ctx.cfg.history && ctx.cfg.level == input::Level::All)?;
    let of = boxes::layer_count(
        &ctx.day.sessions,
        &ctx.state.sessions,
        &ctx.day.took_over(),
        ctx.cfg.now,
    );
    Some(LayerCount {
        at: layer.clamp(1, of),
        of,
    })
}

/// One step of the way back (N11).
#[derive(Debug, Clone, PartialEq)]
pub struct PathStep {
    pub label: String,
    /// The click action that goes back here (`all` is the first page, `s:<tag>` a session); empty for the step he is in.
    pub act: String,
}

/// One session that waits for him, reached by `act` (I2).
#[derive(Debug, Clone, PartialEq)]
pub struct WaitStep {
    pub tag: String,
    pub act: String,
}

/// One source and how old its reading is (I3). An age that is not known says so: `age` and `stale` are `None`.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceAge {
    pub source: String,
    pub clock: String,
    /// Minutes since the read, when the read time is known.
    pub age: Option<f64>,
    pub stale: Option<bool>,
    /// How the read time is known.
    pub basis: Basis,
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

/// Which sessions draw.js's `all` holds and which of them the level opens: the opened session (`foc`), or the sessions
/// opened together (`GRP`), or neither (levels 0 and 1). Read from the day and the state, so the header does not wait
/// for the tree.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Selection {
    /// The opened tag is not there at this minute (`{missing: true}`).
    pub missing: bool,
    /// The tag and state of `foc`: the page's word, or "not known" when the state has no entry for it.
    pub focus: Option<(String, String)>,
    /// How the opened session stands (the reader's status); not known when the state has no entry for it.
    pub focus_status: Option<Known<Status>>,
    /// The tags of `GRP`, when two or more of the sessions asked for are there.
    pub group: Option<Vec<String>>,
}

/// The sessions of the day as draw.js lists them: started by `now` and not ended before the day began, in start order,
/// each with its state at `now`. A session `st.sessions` has no entry for has none: it is not turned into "ended".
fn sessions_of_day<'a>(ctx: &Ctx<'a>) -> Vec<(&'a input::Session, Option<&'a SessionState>)> {
    let on = boxes::on_show_set(&ctx.day.sessions, &ctx.state.sessions, ctx.cfg.now);
    let mut all: Vec<(&input::Session, Option<&SessionState>)> = ctx
        .day
        .sessions
        .iter()
        .zip(on)
        .filter(|(_, o)| *o)
        .map(|(s, _)| (s, ctx.state.sessions.iter().find(|x| x.id == s.id)))
        .collect();
    all.sort_by(|a, b| a.0.times.cmp_start(&b.0.times));
    all
}

/// draw.js's choice of `GRP` and `foc` (from "several sessions opened together" to `{missing: true}`).
#[must_use]
pub fn select(ctx: &Ctx<'_>) -> Selection {
    let all = sessions_of_day(ctx);
    let level = ctx.cfg.level;
    let mut sel = Selection::default();
    if level == input::Level::Session
        && let Some(asked) = ctx.cfg.group.as_ref().filter(|g| g.len() > 1)
    {
        let tags: Vec<String> = all
            .iter()
            .filter(|(s, _)| asked.contains(&s.tag))
            .map(|(s, _)| s.tag.clone())
            .collect();
        if tags.len() >= 2 {
            sel.group = Some(tags);
        }
    }
    let opens = matches!(level, input::Level::Session | input::Level::Files);
    if opens && sel.group.is_none() {
        match all.iter().find(|(s, _)| s.tag == ctx.cfg.open) {
            Some((s, state)) => {
                sel.focus = Some((s.tag.clone(), state_word(*state)));
                sel.focus_status = Some(match state {
                    Some(x) => x.status.clone(),
                    None => Known::not_known(Why::NotSent),
                });
            }
            None => sel.missing = true,
        }
    }
    sel
}

/// The word the header gives for a session's state: the page's word when the state has an entry for it, else the
/// reader's status word when that is known, else "not known". Never "ended" for a missing entry.
fn state_word(state: Option<&SessionState>) -> String {
    let Some(x) = state else {
        return Basis::NotKnown.word().to_string();
    };
    if !x.state.is_empty() {
        return x.state.clone();
    }
    match &x.status {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => value.word().to_string(),
        Known::NotKnown { .. } => Basis::NotKnown.word().to_string(),
    }
}

/// Whether a session's status is known (recorded or worked out) to be `want`. A status not known is never a word, and
/// the page's own word (today's `state`, the old rule) is never read in its place (B4).
fn status_is(x: &SessionState, want: Status) -> bool {
    match &x.status {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => *value == want,
        Known::NotKnown { .. } => false,
    }
}

/// Whether a session waits for him: its status says so. A status not known, sent or not, is no wait: the old waiting
/// list made RMTA a wait while its box said "not known" (B4; R-027, R-073).
fn waits_for_you(x: &SessionState) -> bool {
    status_is(x, Status::WaitsForYou)
}

/// draw.js's `waitingTags` rule, for the frozen layouts only (`Header::waiting_tags`): the status where one was sent,
/// else the page's own word. Nothing the page shows is counted by it.
fn page_waits(x: &SessionState) -> bool {
    match &x.status {
        Known::NotKnown { why: Why::NotSent } => x.state == "waiting",
        _ => waits_for_you(x),
    }
}

/// `uniq(a)`: the first of each value, in order.
fn uniq(items: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for v in items {
        if !out.contains(&v) {
            out.push(v);
        }
    }
    out
}

/// His places for boxes (R-013, R-041): each placed session's box moves by the offset he gave it, in the tree's own
/// numbers, so the lines drawn from them afterwards start and end at the moved box. A tag or id not in the picture is
/// left alone, and an offset that is not a number moves nothing.
fn apply_places(ctx: &Ctx<'_>, tree: &mut tree::Tree) {
    if ctx.cfg.places.is_empty() {
        return;
    }
    for n in &mut tree.all {
        let Some(at) = ctx.cfg.places.get(&n.id) else {
            continue;
        };
        if !(at[0].is_finite() && at[1].is_finite()) {
            continue;
        }
        n.cx += at[0];
        n.rx += at[0];
        n.y += at[1];
    }
}

/// `layoutPicture(D, cfg, measureText)`. `mem` is `cfg.mem`, kept by the caller between frames (the hooks' wall reads
/// and grows it). The sections after the tree are wired here as their units land; until then they add nothing.
pub fn layout_picture(ctx: &Ctx<'_>, mem: &mut Memory) -> Result<Picture, LayoutError> {
    layout_picture_with(ctx, mem, &Readings::default())
}

/// `layout_picture` with the sources the reader read: the hooks block's read time and each source's age (I3).
pub fn layout_picture_with(
    ctx: &Ctx<'_>,
    mem: &mut Memory,
    readings: &Readings,
) -> Result<Picture, LayoutError> {
    if select(ctx).missing {
        return Ok(Picture {
            missing: true,
            ..Picture::default()
        });
    }
    let mut out = Out::default();
    let mut tree = tree::lay_tree(ctx, &mut out)?;
    if tree.missing {
        return Ok(Picture {
            missing: true,
            ..Picture::default()
        });
    }
    let wall = wall::lay_wall(ctx, &mut tree, mem, readings, &mut out)?;
    apply_places(ctx, &mut tree);
    lines::draw_tree_lines(ctx, &tree, &wall, &mut out);
    lines::draw_hook_lines(ctx, &tree, &wall, &mut out);
    lines::draw_waiting(ctx, &tree, &mut out);
    cards::draw_sessions(ctx, &mut tree, &mut out);
    cards::draw_focus_ops(ctx, &tree, &mut out);
    wall::draw_wall(ctx, &wall, &mut out);
    let mut hs = tree::focus_helpers(ctx, &tree);
    if ctx.cfg.level == input::Level::Session && tree.focus.is_some() {
        let lay = helpers::lay_helpers(ctx, &tree, &wall, &mut hs);
        let parts = helpers::lay_parts(ctx, &tree, &wall, &hs, &lay);
        helpers::draw_helpers(ctx, &tree, &wall, &hs, &lay, &parts, &mut out);
    }
    let rel = group::draw_group(ctx, &tree, &wall, &mut out);
    let mut sel = None;
    if ctx.cfg.level == input::Level::Files && tree.focus.is_some() {
        let mut laid = files::lay_files(ctx, &tree, &hs);
        files::draw_files(ctx, &tree, &wall, &mut laid, &mut out);
        let drawn = tracks::draw_tracks(ctx, &laid, &mut out);
        sel = labels::draw_file_labels(ctx, &tree, &laid, drawn, &mut out);
    }
    let mut header = header(ctx, &tree, readings);
    header.rel = rel;
    header.sel = sel;
    header.layers = now_layers(ctx);
    Ok(Picture {
        list: out.list,
        bb: out.bb,
        anchors: out.anchors,
        boxes: out.boxes,
        keep: out.keep,
        header,
        missing: false,
    })
}

/// The words that name the session with this code in a step of the way back: its title where the layout draws titles.
fn said(ctx: &Ctx<'_>, tag: &str) -> String {
    ctx.day
        .sessions
        .iter()
        .find(|s| s.tag == tag)
        .map_or_else(|| tag.to_string(), |s| tree::label_of(ctx, s))
}

/// The way back from the view he is in to the first page (N11), the last step being where he is.
fn path_back(ctx: &Ctx<'_>, sel: &Selection) -> Vec<PathStep> {
    let step = |label: &str, act: &str| PathStep {
        label: label.to_string(),
        act: act.to_string(),
    };
    let top = |here: bool| step("All sessions", if here { "" } else { "all" });
    match ctx.cfg.level {
        input::Level::All => vec![top(true)],
        input::Level::Hooks => vec![top(false), step("Hooks", "")],
        input::Level::Session => {
            let there = match &sel.group {
                Some(tags) => format!("{} sessions", tags.len()),
                None => said(ctx, &ctx.cfg.open),
            };
            vec![top(false), step(&there, "")]
        }
        input::Level::Files => vec![
            top(false),
            step(&said(ctx, &ctx.cfg.open), &format!("s:{}", ctx.cfg.open)),
            step("Its files", ""),
        ],
    }
}

/// The header facts (the end of draw.js): from the state at `now` and what the tree chose to show. `rel` and `sel` are
/// written by the group and files sections.
#[must_use]
pub fn header(ctx: &Ctx<'_>, tree: &tree::Tree, readings: &Readings) -> Header {
    let st = ctx.state;
    let hook_name = |id: &str| {
        ctx.day
            .parts
            .get(id)
            .map_or_else(|| id.to_string(), |p| p.name.clone())
    };
    let failed: Vec<&input::Mark> = st.marks.iter().filter(|m| m.result == "failed").collect();
    let sel = select(ctx);
    let path = path_back(ctx, &sel);
    let (focus, focus_state) = sel.focus.unwrap_or_default();
    let mut fail_tags = uniq(failed.iter().map(|m| m.tag.clone()).collect());
    fail_tags.reverse();
    let counts = StatusCounts::of(st);
    Header {
        clock: st.clock.clone(),
        day: st.day.clone(),
        working: st.counts.working,
        helpers: st.counts.helpers,
        waiting_tags: st
            .sessions
            .iter()
            .filter(|s| page_waits(s))
            .map(|s| s.tag.clone())
            .collect(),
        waits: counts
            .waits
            .tags()
            .into_iter()
            .map(|tag| WaitStep {
                act: format!("s:{tag}"),
                tag,
            })
            .collect(),
        counts,
        sources: readings
            .sources
            .iter()
            .map(|r| SourceAge {
                source: r.source.clone(),
                clock: r.clock.clone(),
                age: match r.age(ctx.cfg.now) {
                    Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => Some(value),
                    Known::NotKnown { .. } => None,
                },
                stale: r.stale(ctx.cfg.now),
                basis: r.read_at.basis(),
            })
            .collect(),
        path,
        focus_status: sel.focus_status,
        fail_hooks: uniq(failed.iter().map(|m| hook_name(&m.part)).collect()),
        fail_tags,
        group: sel.group,
        fails: failed
            .iter()
            .map(|m| (m.tag.clone(), m.part.clone()))
            .collect(),
        focus,
        focus_state,
        rails: tree.rails,
        tags: tree
            .shown
            .iter()
            .filter_map(|&i| tree.all.get(i))
            .filter(|n| n.card)
            .map(|n| n.tag.clone())
            .collect(),
        ..Header::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use input::{Config, Counts, Day, FileFacts, Level, Mark, Session, SessionState, State};
    use text::ApproxMeasure;

    fn session(id: &str, tag: &str, start: f64) -> Session {
        Session {
            id: id.into(),
            tag: tag.into(),
            times: input::Times::Dated { start, end: None },
            ..Session::default()
        }
    }

    fn fixture(level: Level, open: &str, group: Option<Vec<String>>) -> (Day, State, Config) {
        let day = Day {
            wk_day: 1440.0,
            sessions: vec![
                session("b", "BR2", 20.0),
                session("a", "BR1", 10.0),
                session("z", "OLD", -5000.0),
            ],
            parts: [(
                "hook:x".to_string(),
                input::Part {
                    name: "Hook X".into(),
                    group: "Hooks".into(),
                    ..input::Part::default()
                },
            )]
            .into_iter()
            .collect(),
            ..Day::default()
        };
        let mark = |tag: &str, part: &str, result: &str| Mark {
            tag: tag.into(),
            part: part.into(),
            result: result.into(),
        };
        let state = State {
            clock: "00:30".into(),
            day: "Wed 18 Nov".into(),
            counts: Counts {
                // the old rule's count (a stretch or a helper running): draw.js's header keeps it, the counts never read it
                working: 2.0,
                helpers: 2.0,
            },
            sessions: vec![
                SessionState {
                    id: "a".into(),
                    tag: "BR1".into(),
                    state: "waiting".into(),
                    status: Known::worked_out(Status::WaitsForYou, truth::Rule::AskedYou),
                    ..SessionState::default()
                },
                SessionState {
                    id: "b".into(),
                    tag: "BR2".into(),
                    state: "working".into(),
                    status: Known::worked_out(Status::Working, truth::Rule::InATurn),
                    ..SessionState::default()
                },
            ],
            marks: vec![
                mark("BR2", "hook:x", "failed"),
                mark("BR1", "hook:y", "failed"),
                mark("BR2", "hook:x", "failed"),
                mark("BR1", "hook:x", "refused"),
            ],
        };
        let cfg = Config {
            now: 30.0,
            level,
            open: open.into(),
            group,
            ..Config::default()
        };
        (day, state, cfg)
    }

    fn run(level: Level, open: &str, group: Option<Vec<String>>) -> Result<Picture, LayoutError> {
        let (day, state, cfg) = fixture(level, open, group);
        let files = FileFacts::default();
        let ctx = Ctx {
            day: &day,
            state: &state,
            cfg: &cfg,
            files: &files,
            measure: &ApproxMeasure,
        };
        layout_picture(&ctx, &mut Memory::default())
    }

    #[test]
    fn header_facts_come_from_the_state() -> Result<(), LayoutError> {
        let p = run(Level::All, "", None)?;
        let h = &p.header;
        assert_eq!((h.clock.as_str(), h.day.as_str()), ("00:30", "Wed 18 Nov"));
        // draw.js's fields as the frozen layouts hold them: the old rule's count of 2 in `st.counts`
        assert!(js::feq(h.working, 2.0) && js::feq(h.helpers, 2.0));
        assert_eq!(h.waiting_tags, vec!["BR1"]);
        // the counts the page shows: from the statuses (BR2 works, BR1 waits), never the old rule
        assert_eq!(h.counts.working.tags(), vec!["BR2"]);
        assert_eq!(h.counts.waits.tags(), vec!["BR1"]);
        assert_eq!(h.fail_hooks, vec!["Hook X", "hook:y"]);
        assert_eq!(h.fail_tags, vec!["BR1", "BR2"]);
        assert_eq!(h.fails.len(), 3);
        assert_eq!(h.focus, "");
        assert_eq!(h.group, None);
        Ok(())
    }

    #[test]
    fn one_session_opens_its_state() -> Result<(), LayoutError> {
        let p = run(Level::Session, "BR1", None)?;
        assert!(!p.missing);
        assert_eq!(
            (p.header.focus.as_str(), p.header.focus_state.as_str()),
            ("BR1", "waiting")
        );
        Ok(())
    }

    #[test]
    fn a_session_without_a_state_entry_is_not_known_never_ended() {
        let (day, state, cfg) = fixture(Level::Session, "OLD", None);
        let files = FileFacts::default();
        let ctx = Ctx {
            day: &day,
            state: &state,
            cfg: &cfg,
            files: &files,
            measure: &ApproxMeasure,
        };
        let sel = select(&ctx);
        assert_eq!(
            sel.focus,
            Some(("OLD".to_string(), "not known".to_string()))
        );
        assert_eq!(sel.focus_status, Some(Known::not_known(Why::NotSent)));
    }

    fn with_readings(level: Level, readings: &Readings) -> Result<Picture, LayoutError> {
        let (day, state, cfg) = fixture(level, "BR1", None);
        let files = FileFacts::default();
        let ctx = Ctx {
            day: &day,
            state: &state,
            cfg: &cfg,
            files: &files,
            measure: &ApproxMeasure,
        };
        layout_picture_with(&ctx, &mut Memory::default(), readings)
    }

    /// A hooks reading read at `at` whose limit, `limit` minutes, is worked out from two reads.
    fn hooks_read(at: Known<f64>, limit: f64) -> Readings {
        Readings {
            sources: vec![SourceReading {
                source: HOOKS_SOURCE.into(),
                clock: "00:10".into(),
                read_at: at,
                limit: Known::worked_out(limit, truth::Rule::CountedFromFacts),
                limit_reads: vec![
                    Known::recorded((), read_place(0.0)),
                    Known::recorded((), read_place(limit * 60_000.0)),
                ],
            }],
        }
    }

    fn read_place(at_ms: f64) -> truth::Place {
        truth::Place::Read {
            source: HOOKS_SOURCE.into(),
            at_ms,
        }
    }

    #[test]
    fn the_header_has_a_path_back_and_the_waits_are_a_path_to_them() -> Result<(), LayoutError> {
        let top = run(Level::All, "", None)?.header;
        assert_eq!(top.path.len(), 1);
        assert_eq!(top.path.first().map(|p| p.act.as_str()), Some(""));
        assert_eq!(
            top.waits,
            vec![WaitStep {
                tag: "BR1".into(),
                act: "s:BR1".into()
            }]
        );
        let files = run(Level::Files, "BR1", None)?.header;
        let acts: Vec<&str> = files.path.iter().map(|p| p.act.as_str()).collect();
        assert_eq!(acts, vec!["all", "s:BR1", ""]);
        let labels: Vec<&str> = files.path.iter().map(|p| p.label.as_str()).collect();
        assert_eq!(labels, vec!["All sessions", "BR1", "Its files"]);
        let hooks = run(Level::Hooks, "", None)?.header;
        assert_eq!(hooks.path.len(), 2);
        Ok(())
    }

    #[test]
    fn a_status_not_known_is_never_a_wait_whatever_the_pages_word() {
        let mut x = SessionState {
            state: "waiting".into(),
            ..SessionState::default()
        };
        assert!(
            !waits_for_you(&x),
            "no status sent: the old waiting list is not a record (B4, RMTA)"
        );
        assert!(
            page_waits(&x),
            "draw.js's frozen field keeps the page's word"
        );
        x.status = Known::worked_out(Status::WaitsForYou, truth::Rule::AskedYou);
        assert!(waits_for_you(&x));
        x.status = Known::recorded(
            Status::Working,
            truth::Place::SessionLine {
                file: "f".into(),
                line: 1,
            },
        );
        assert!(!waits_for_you(&x) && !page_waits(&x));
        x.status = Known::not_known(Why::NoRecord);
        assert!(!waits_for_you(&x), "not known is not a wait");
        assert!(!page_waits(&x));
    }

    #[test]
    fn each_source_shows_its_age_and_is_stale_past_the_interval() -> Result<(), LayoutError> {
        // now is minute 30: read at 10 is 20 minutes old.
        let fresh = hooks_read(Known::recorded(10.0, read_place(1.0)), 30.0);
        let old = hooks_read(Known::recorded(10.0, read_place(1.0)), 15.0);
        let unknown = hooks_read(Known::not_known(Why::NotSent), 15.0);
        let age = |r: &Readings| -> Result<Vec<SourceAge>, LayoutError> {
            Ok(with_readings(Level::All, r)?.header.sources)
        };
        let f = age(&fresh)?;
        assert_eq!(f.first().and_then(|s| s.age), Some(20.0));
        assert_eq!(f.first().and_then(|s| s.stale), Some(false));
        assert_eq!(age(&old)?.first().and_then(|s| s.stale), Some(true));
        let u = age(&unknown)?;
        assert_eq!(u.first().and_then(|s| s.age), None);
        assert_eq!(u.first().and_then(|s| s.stale), None);
        assert_eq!(u.first().map(|s| s.basis), Some(Basis::NotKnown));
        Ok(())
    }

    #[test]
    fn with_no_limit_known_nothing_says_stale_or_fresh_and_a_limit_is_compared_in_seconds() {
        let read = SourceReading {
            source: HOOKS_SOURCE.into(),
            clock: "00:10".into(),
            read_at: Known::recorded(10.0, read_place(1.0)),
            limit: Known::not_known(Why::NoRecord),
            limit_reads: Vec::new(),
        };
        // B12: one read seen, so the gap between reads is not known; an age of 20 minutes is neither stale nor fresh
        assert_eq!(read.stale(30.0), None);
        assert!(read.age(30.0).is_known());
        // a limit of 15 s (0.25 min) is a limit, not 0: 10 s old is fresh, 20 s old is stale, 15.2 s is 15 s
        let quarter = SourceReading {
            limit: Known::worked_out(0.25, truth::Rule::CountedFromFacts),
            ..read
        };
        assert_eq!(quarter.stale(10.0 + 10.0 / 60.0), Some(false));
        assert_eq!(quarter.stale(10.0 + 20.0 / 60.0), Some(true));
        assert_eq!(quarter.stale(10.0 + 15.2 / 60.0), Some(false));
        // the stale word rests on the read, the limit and the reads under it
        let under = quarter.stale_under();
        assert_eq!(
            under.first().map(Known::basis),
            Some(Basis::Recorded),
            "the read"
        );
        assert_eq!(
            under.get(1).map(Known::basis),
            Some(Basis::WorkedOut),
            "the limit"
        );
    }

    /// One session of the B4 audit's page with its old word and its status.
    fn audited(tag: &str, old: &str, status: Known<Status>) -> SessionState {
        SessionState {
            id: tag.to_lowercase(),
            tag: tag.into(),
            state: old.into(),
            status,
            ..SessionState::default()
        }
    }

    #[test]
    fn the_counts_are_the_boxes_status_words_and_not_known_counts_in_none() {
        // BUILD-AUDIT.md B4: three boxes say working (TST3, TMBP, ISFT) while the old rule counted 2; four say waits
        // for you (the line by You: FPCA, DCLT, TTSF and 1 more, CPFT); RMTA's box says not known, while the old
        // waiting list held it.
        let working = || Known::worked_out(Status::Working, truth::Rule::InATurn);
        let waits = || Known::worked_out(Status::WaitsForYou, truth::Rule::AskedYou);
        let st = State {
            counts: input::Counts {
                working: 2.0,
                helpers: 0.0,
            },
            sessions: vec![
                audited("TST3", "working", working()),
                audited("TMBP", "working", working()),
                audited("ISFT", "quiet", working()),
                audited("RMTA", "waiting", truth::not_sent()),
                audited("DCLT", "waiting", waits()),
                audited("CPFT", "quiet", waits()),
                audited("FPCA", "waiting", waits()),
                audited("TTSF", "waiting", waits()),
            ],
            ..State::default()
        };
        let c = StatusCounts::of(&st);
        assert_eq!(c.working.tags(), vec!["TST3", "TMBP", "ISFT"]);
        assert_eq!(c.waits.tags(), vec!["DCLT", "CPFT", "FPCA", "TTSF"]);
        assert_eq!(c.not_known.tags(), vec!["RMTA"]);
        let words: Vec<(&str, Basis)> = c
            .statements()
            .iter()
            .map(|s| (s.text.as_str(), s.mark))
            .collect();
        assert_eq!(
            words,
            vec![
                ("3 working", Basis::WorkedOut),
                ("4 sessions wait for you", Basis::WorkedOut),
                ("1 not known", Basis::NotKnown),
            ]
        );
        // the count's rule and each counted status lie under it, so it has a record
        assert_eq!(c.waits.statement.under.len(), 1 + 4);
        assert!(c.statements().iter().all(|s| s.has_record()));
        let one = StatusCounts::of(&State {
            sessions: vec![audited("UX", "waiting", waits())],
            ..State::default()
        });
        assert_eq!(one.waits.statement.text, "1 session waits for you");
        assert_eq!(one.working.statement.text, "0 working");
        assert_eq!(one.working.statement.mark, Basis::WorkedOut);
    }

    #[test]
    fn the_first_page_draws_the_hooks_as_one_block_every_arrow_goes_to() -> Result<(), LayoutError>
    {
        let p = with_readings(
            Level::All,
            &hooks_read(Known::recorded(10.0, read_place(1.0)), 30.0),
        )?;
        let blocks: Vec<&hits::HitBox> = p
            .boxes
            .iter()
            .filter(|b| b.kind == hits::BoxKind::Hook)
            .collect();
        assert_eq!(blocks.len(), 1, "one block, not ten chips");
        assert_eq!(blocks.first().map(|b| b.id.as_str()), Some("hooks"));
        let (first, rest) = p
            .anchors
            .hook
            .split_first()
            .ok_or(LayoutError::Missing("hook anchor", String::new()))?;
        for (_, a) in rest {
            assert_eq!(*a, first.1, "every hook's arrow ends on the block");
        }
        Ok(())
    }

    #[test]
    fn the_hooks_view_keeps_its_wall() -> Result<(), LayoutError> {
        let p = run(Level::Hooks, "", None)?;
        let hooks = p
            .boxes
            .iter()
            .filter(|b| b.kind == hits::BoxKind::Hook)
            .count();
        assert!(hooks > 0, "the wall keeps the hooks the data names");
        Ok(())
    }

    #[test]
    fn a_tag_that_is_not_there_is_missing() -> Result<(), LayoutError> {
        assert!(run(Level::Files, "NOPE", None)?.missing);
        Ok(())
    }

    #[test]
    fn the_group_is_in_start_order_and_needs_two() -> Result<(), LayoutError> {
        let both = vec!["BR2".to_string(), "BR1".to_string()];
        let p = run(Level::Session, "BR2", Some(both))?;
        assert_eq!(
            p.header.group,
            Some(vec!["BR1".to_string(), "BR2".to_string()])
        );
        assert_eq!(p.header.focus, "");
        let one_there = vec!["BR2".to_string(), "NOPE".to_string()];
        let q = run(Level::Session, "BR2", Some(one_there))?;
        assert_eq!(q.header.group, None);
        assert_eq!(q.header.focus, "BR2");
        Ok(())
    }

    #[test]
    fn put_rounds_the_place_and_grows_the_extent() {
        let mut out = Out::default();
        out.begin_put(&Put {
            key: "k",
            kind: "card",
            x: 1.26,
            y: 2.0,
            w: 10.0,
            h: 5.0,
            act: "",
            back: false,
            tip: "",
        });
        out.list.end();
        assert!((out.bb.x1 - 11.26).abs() < 1e-9);
        assert!(js::feq(out.bb.y1, 7.0));
        assert_eq!(out.list.decode(draw::Layer::Nodes).map(|n| n.len()), Ok(1));
    }

    fn box_at<'a>(p: &'a Picture, id: &str) -> Option<&'a HitBox> {
        p.boxes.iter().find(|b| b.id == id)
    }

    #[test]
    fn a_placed_box_moves_and_the_picture_still_lays_out() -> Result<(), LayoutError> {
        let plain = run(Level::All, "", None)?;
        let (day, state, mut cfg) = fixture(Level::All, "", None);
        cfg.places.insert("a".to_owned(), [30.0, 40.0]);
        let files = FileFacts::default();
        let ctx = Ctx {
            day: &day,
            state: &state,
            cfg: &cfg,
            files: &files,
            measure: &ApproxMeasure,
        };
        let moved = layout_picture(&ctx, &mut Memory::default())?;
        let (Some(was), Some(now)) = (box_at(&plain, "a"), box_at(&moved, "a")) else {
            return Err(LayoutError::Missing("box", "a".into()));
        };
        assert!(js::feq(now.at.x0 - was.at.x0, 30.0));
        assert!(js::feq(now.at.y0 - was.at.y0, 40.0));
        let (Some(other_was), Some(other_now)) = (box_at(&plain, "b"), box_at(&moved, "b")) else {
            return Err(LayoutError::Missing("box", "b".into()));
        };
        assert_eq!(other_was.at, other_now.at);
        assert_ne!(plain.list.nodes, moved.list.nodes);
        Ok(())
    }
}
