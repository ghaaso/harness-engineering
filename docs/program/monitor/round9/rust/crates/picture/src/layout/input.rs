//! What the layout reads: the day's data (`TOOL_DATA` of `round8/clickable/shared/data.js`), its state at one minute
//! (`D.stateAt(now)`), and the configuration `draw.js` gets as `cfg`, with its callbacks evaluated beforehand (the
//! layout calls nothing outside Rust). Field names follow the JavaScript (`camelCase` in JSON) so that the oracle's
//! `input.json` (oracle/common.mjs) and the glue read the same shape.
//!
//! Order: every JavaScript object that `draw.js` walks with `Object.keys` arrives as a list of pairs in its key order
//! (`serde_json` maps are sorted, which would change the order of rows, files and lines). Objects only looked up by
//! key stay maps.

use super::boxes::TookOver;
use super::js;
use serde::Deserialize;
use std::collections::BTreeMap;
use truth::{Known, Rule, Starter, Status, Why};

/// The day's data: sessions, parts and the owner's absences (`D`).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(from = "DayWire")]
pub struct Day {
    /// Minutes in a day of the week clock (`WK_DAY` of data.js).
    pub wk_day: f64,
    /// `D.dayName(d * wk_day)` for each day index `d` of the week.
    pub day_names: Vec<String>,
    /// Every session of the week, in data order.
    pub sessions: Vec<Session>,
    /// `D.partById`.
    pub parts: BTreeMap<String, Part>,
    /// `D.owner.away`.
    pub away: Vec<Away>,
    /// The reader's take-overs (always worked out, never recorded): who took over whose job, by which rule. Absent
    /// when the data carries none; then every box's holder is its root.
    pub take_overs: Vec<TakeOverFact>,
    /// The reader's sessions of today as their files (`firstPage[]`: `id` and `files`; R-091). Each of `sessions` is
    /// one file; a session the reader joined from several (a fork, a clear, the app's continuation) is one session of
    /// the picture, and each of its files carries it in [`Session::joined`] from the day's reading on. Empty when the
    /// data carries none: then every file is its own session.
    pub session_files: Vec<SessionFiles>,
}

/// The day as the data writes it; [`Day`] adds to each session the reader's session it is one of.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DayWire {
    wk_day: f64,
    day_names: Vec<String>,
    sessions: Vec<Session>,
    parts: BTreeMap<String, Part>,
    away: Vec<Away>,
    #[serde(default)]
    take_overs: Vec<TakeOverFact>,
    #[serde(default)]
    session_files: Vec<SessionFiles>,
}

impl From<DayWire> for Day {
    fn from(w: DayWire) -> Self {
        let mut sessions = w.sessions;
        {
            let owner = SessionFiles::owners(&w.session_files);
            for s in &mut sessions {
                s.joined = owner.get(s.id.as_str()).map(|id| (*id).to_owned());
            }
        }
        Self {
            wk_day: w.wk_day,
            day_names: w.day_names,
            sessions,
            parts: w.parts,
            away: w.away,
            take_overs: w.take_overs,
            session_files: w.session_files,
        }
    }
}

/// One session of the reader's first page as its files (`firstPage[]`: `id` and `files`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct SessionFiles {
    /// The session's id as the reader names it (its last file's short id).
    pub id: String,
    /// Its files' short ids, the first first, as the reader joined them (`snapshot::join_files`).
    #[serde(default)]
    pub files: Vec<String>,
}

impl SessionFiles {
    /// Each file the reader names in a session, to that session's id: its `files` and its own `id` (the reader names a
    /// session by one of its files). A file two sessions name is in neither: which one holds it would be a guess (R-090;
    /// the reader's own rule for a file two files claim). One rule for the picture and the glue.
    #[must_use]
    pub fn owners(all: &[Self]) -> BTreeMap<&str, &str> {
        let mut claims: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for s in all {
            let mut named: Vec<&str> = s
                .files
                .iter()
                .map(String::as_str)
                .chain(std::iter::once(s.id.as_str()))
                .filter(|f| !f.is_empty())
                .collect();
            named.sort_unstable();
            named.dedup();
            for f in named {
                claims.entry(f).or_default().push(s.id.as_str());
            }
        }
        claims
            .into_iter()
            .filter_map(|(f, by)| match by.as_slice() {
                [one] => Some((f, *one)),
                _ => None,
            })
            .collect()
    }
}

/// One take-over as the reader sends it: session `by` took over the job of session `from`, by the named `rule`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TakeOverFact {
    pub by: String,
    pub from: String,
    pub rule: Rule,
}

impl Day {
    /// The take-overs as `box_level_with` takes them.
    #[must_use]
    pub fn took_over(&self) -> Vec<TookOver> {
        self.take_overs
            .iter()
            .map(|t| TookOver {
                by: t.by.clone(),
                from: t.from.clone(),
                rule: t.rule,
            })
            .collect()
    }
}

/// One session of `D.sessions`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(from = "SessionWire")]
pub struct Session {
    pub id: String,
    pub tag: String,
    pub name: String,
    /// When it ran, or not known (R-090).
    pub times: Times,
    /// `[from, to]` minutes in a turn.
    pub segs: Vec<[f64; 2]>,
    pub helpers: Vec<Helper>,
    /// `[from, to, sentence]`: only the two minutes are read by the layout.
    pub waits: Vec<Wait>,
    /// The hooks its project sets up and its transcripts record firing (his finding tt2-0001); `None` when the data
    /// sends none.
    pub hooks: Option<SessionHooks>,
    /// The reader's session this file is one of (R-091): the id of the one entry of [`Day::session_files`] that names
    /// it ([`SessionFiles::owners`]). `None` where none or several name it: the file is its own session (R-090: a join is
    /// never guessed from tags, names or times). Set when the day is read, never by the data's session itself.
    pub joined: Option<String>,
    /// Every file it or its helpers wrote by a call, by path, whatever project it lies in (the reader's `wrote`;
    /// recorded in its transcript). Empty when the data carries none.
    pub wrote: Vec<PathUse>,
    /// Every file or folder it or its helpers read by a call (`Read`, `Grep`, `Glob`), by path (the reader's `read`).
    pub read: Vec<PathUse>,
    /// The screens' facts of it (word, reports, plan bar, ...) as the data carries them flattened into its object
    /// (ts-S0's contract); every one not sent reads as not known. Now's box face reads its word, plan bar and step.
    pub said: truth::said::SessionSaid,
}

/// One path a session read or wrote by calls, as the reader joins them: the path as the first call gave it, the first
/// and the last call (minutes), how many calls, the first call's tool.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct PathUse {
    pub path: String,
    #[serde(default)]
    pub start: f64,
    #[serde(default)]
    pub end: f64,
    #[serde(default)]
    pub n: f64,
    #[serde(default)]
    pub tool: String,
}

/// A session as the data writes it: `start` and `end` (`null` while it runs) where its times are known, else a
/// `times` that says not known (the reader's `model::Times`). Who started it is not here: the picture reads it only
/// from the state's `starter` with how it is known (R-001, R-090); a `parent` key in older data is not read.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionWire {
    id: String,
    tag: String,
    name: String,
    start: Option<f64>,
    end: Option<f64>,
    times: Option<Known<serde::de::IgnoredAny>>,
    segs: Vec<[f64; 2]>,
    helpers: Vec<Helper>,
    waits: Vec<Wait>,
    #[serde(default)]
    hooks: Option<SessionHooks>,
    #[serde(default)]
    wrote: Vec<PathUse>,
    #[serde(default)]
    read: Vec<PathUse>,
    #[serde(flatten)]
    said: truth::said::SessionSaid,
}

impl From<SessionWire> for Session {
    fn from(w: SessionWire) -> Self {
        Self {
            times: Times::read(w.start, w.end, w.times),
            id: w.id,
            tag: w.tag,
            name: w.name,
            segs: w.segs,
            helpers: w.helpers,
            waits: w.waits,
            hooks: w.hooks,
            joined: None,
            wrote: w.wrote,
            read: w.read,
            said: w.said,
        }
    }
}

/// When a session ran (R-090). Not known is not open: a session whose times are not known has neither a start nor an
/// end, so no reader can draw it as running or place it at a time; the readers keep it on the page (nothing places it
/// outside the day).
#[derive(Debug, Clone, PartialEq)]
pub enum Times {
    /// Its start, and its end (`None` while it runs), in minutes.
    Dated { start: f64, end: Option<f64> },
    /// Not known, for the reason the data gives (`Why::NotSent` when it gives none).
    NotKnown(Why),
}

/// A session made with no times was sent none: not known, never minute 0.
impl Default for Times {
    fn default() -> Self {
        Self::NotKnown(Why::NotSent)
    }
}

impl Times {
    /// The times as the data gives them: a `times` that says not known wins; else a `start`, with `end` (`null` while it
    /// runs); else not sent (a `start` of `null` is no time, and its `end: null` does not say open).
    #[must_use]
    pub fn read<T>(start: Option<f64>, end: Option<f64>, times: Option<Known<T>>) -> Self {
        match (times, start) {
            (Some(Known::NotKnown { why }), _) => Self::NotKnown(why),
            (_, Some(start)) if start.is_finite() => Self::Dated { start, end },
            _ => Self::NotKnown(Why::NotSent),
        }
    }

    /// Its start, where its times are known.
    #[must_use]
    pub const fn start(&self) -> Option<f64> {
        match self {
            Self::Dated { start, .. } => Some(*start),
            Self::NotKnown(_) => None,
        }
    }

    /// When it ended, where its times are known and it has ended. `None` both while it runs and when not known: a reader
    /// that must tell those apart matches on `Times`.
    #[must_use]
    pub const fn ended(&self) -> Option<f64> {
        match self {
            Self::Dated { end, .. } => *end,
            Self::NotKnown(_) => None,
        }
    }

    /// On the page at `now` (draw.js: `s.start <= now && (s.end == null || s.end >= day0)`): started by `now` and not
    /// ended before the day began. A session whose times are not known is kept: no time places it outside.
    #[must_use]
    pub fn on_show(&self, now: f64, day0: f64) -> bool {
        match self {
            Self::Dated { start, end } => *start <= now && end.is_none_or(|e| e >= day0),
            Self::NotKnown(_) => true,
        }
    }

    /// The order of `sort((a, b) => a.start - b.start)` for dated sessions; a session whose times are not known comes
    /// after every dated one (no time places it among them), and those keep their order (a total order).
    #[must_use]
    pub fn cmp_start(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        match (self, other) {
            (Self::Dated { start: a, .. }, Self::Dated { start: b, .. }) => js::cmp_num(*a, *b),
            (Self::Dated { .. }, Self::NotKnown(_)) => Ordering::Less,
            (Self::NotKnown(_), Self::Dated { .. }) => Ordering::Greater,
            (Self::NotKnown(_), Self::NotKnown(_)) => Ordering::Equal,
        }
    }
}

/// A session's hooks as the reader sends them: those its project's, its local and the user's settings set up (each with
/// the file it was read from), those its transcripts record firing, and every settings file looked at.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SessionHooks {
    /// Its project folder; `None` when no record names it (then which hooks are set up is not known).
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub set: Vec<HookSet>,
    #[serde(default)]
    pub fired: Vec<HookFired>,
    #[serde(default)]
    pub read: Vec<SettingsRead>,
}

/// One hook set up: its part, name, Claude Code's event, where it is set up (`user`, `project`, `local`, `plugin`).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct HookSet {
    pub part: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub event: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub file: String,
}

/// One hook the transcripts record firing: how often and first when (minutes).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct HookFired {
    pub part: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub event: String,
    #[serde(default)]
    pub n: f64,
    #[serde(default)]
    pub first: f64,
}

/// One settings file looked at.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SettingsRead {
    #[serde(default)]
    pub file: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub found: bool,
}

/// One wait of a session for the owner.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Wait(pub f64, pub f64, pub String);

/// One helper a session started.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Helper {
    pub id: String,
    pub kind: String,
    pub model: String,
    pub start: f64,
    pub end: f64,
    /// Part ids; ids starting `kind:` are skipped by the layout.
    pub parts: Vec<String>,
}

/// One part of `D.partById`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Part {
    pub name: String,
    /// `Documents`, `Scripts`, `Stores and settings`, `Tests and git`, `Hooks`, ... (empty when unknown).
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub file: Option<String>,
    #[serde(default)]
    pub dummy: bool,
}

/// One absence of the owner.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct Away {
    pub left: f64,
    pub back: f64,
}

/// `D.stateAt(now)`, the fields the layout reads.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub clock: String,
    pub day: String,
    pub counts: Counts,
    pub sessions: Vec<SessionState>,
    /// Refused, failed and not-on marks, newest first.
    pub marks: Vec<Mark>,
}

/// `st.counts`.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct Counts {
    pub working: f64,
    pub helpers: f64,
}

/// One session of `st.sessions`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionState {
    pub id: String,
    pub tag: String,
    /// `working`, `waiting`, `quiet` or `ended`. Today's page-made word; the first page reads `status` instead, and
    /// the units that move each reader of `state` to `status` (fp-F3, fp-F5 cuts) remove it.
    pub state: String,
    #[serde(default)]
    pub step: String,
    pub wait: Option<WaitNow>,
    /// Only its length is read.
    pub helpers_running: Vec<serde::de::IgnoredAny>,
    #[serde(default)]
    pub helpers_done: f64,
    pub marks: Vec<Mark>,
    #[serde(default)]
    pub stopped: bool,
    pub since: Option<f64>,
    /// The reader's status word at this minute with how it is known (R-090, R-092); not known when the data did not
    /// carry it. Never turned into a word by a fallback (today's `map_or("ended", …)`).
    #[serde(default = "truth::not_sent")]
    pub status: Known<Status>,
    /// Who started the session, with how it is known (R-001 as approved): a line from him only where it is
    /// `Known::Recorded { value: Starter::You, .. }`.
    #[serde(default = "truth::not_sent")]
    pub starter: Known<Starter>,
}

/// An empty session state; its status and starter are not known (`Why::NotSent`), never a word.
impl Default for SessionState {
    fn default() -> Self {
        Self {
            id: String::new(),
            tag: String::new(),
            state: String::new(),
            step: String::new(),
            wait: None,
            helpers_running: Vec::new(),
            helpers_done: 0.0,
            marks: Vec::new(),
            stopped: false,
            since: None,
            status: truth::not_sent(),
            starter: truth::not_sent(),
        }
    }
}

/// `x.wait` of a waiting session.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct WaitNow {
    pub from: f64,
    pub report: String,
}

/// One mark: a hook's or part's result for a session.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Mark {
    #[serde(default)]
    pub tag: String,
    pub part: String,
    /// `refused`, `failed`, `passed` or another word (ignored by the ranks).
    pub result: String,
}

/// The level of detail (`cfg.level`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(try_from = "u8")]
pub enum Level {
    /// All sessions, hooks folded to names.
    #[default]
    All = 0,
    /// The hooks: who was let through, refused, failed.
    Hooks = 1,
    /// One session (or several opened together).
    Session = 2,
    /// That session's files.
    Files = 3,
}

impl TryFrom<u8> for Level {
    type Error = String;
    fn try_from(v: u8) -> Result<Self, Self::Error> {
        match v {
            0 => Ok(Self::All),
            1 => Ok(Self::Hooks),
            2 => Ok(Self::Session),
            3 => Ok(Self::Files),
            _ => Err(format!("level {v} is not 0 to 3")),
        }
    }
}

/// `cfg`, with each callback evaluated for every id it can be called with.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub now: f64,
    pub level: Level,
    /// The tag opened at levels 2 and 3.
    #[serde(default)]
    pub open: String,
    /// Several tags opened together (`cfg.group`).
    pub group: Option<Vec<String>>,
    pub history: bool,
    /// `cfg.maxW`; `None` (or 0) is unbounded.
    pub max_w: Option<f64>,
    /// `cfg.sel`: the picked file's part id, or empty.
    #[serde(default)]
    pub sel: String,
    #[serde(default)]
    pub unfold: bool,
    /// `cfg.hookPass(sessionId)`.
    pub hook_pass: BTreeMap<String, Vec<String>>,
    /// `cfg.fired(hookId)`.
    pub fired: BTreeMap<String, bool>,
    /// `cfg.failedEarlier(sessionId)`; absent when the callback is absent.
    pub failed_earlier: Option<BTreeMap<String, Vec<String>>>,
    /// `cfg.filesOf(focusId)`.
    #[serde(default)]
    pub files_of: Vec<FileUse>,
    /// His places for boxes, by session id: the offset in px from where the layout puts a box (R-013, R-041). A box
    /// not in the list stays where the layout put it.
    #[serde(default)]
    pub places: BTreeMap<String, [f64; 2]>,
    /// Now's layers (pictures 01, 12, 13; R-095): how many layers of his trees are on show, from 1 (his own top
    /// sessions) to N (every layer). `None` lays the first page out as before (History, the old views, the frozen
    /// layouts). The layout clamps it to 1..=N.
    #[serde(default)]
    pub layer: Option<u32>,
    /// Sessions are named by their titles in every drawn word (R-001 as changed: titles in place of codes); the code
    /// stays the key of a click, a mark and a line. Off lays the words out as the frozen layouts have them.
    #[serde(default)]
    pub titles: bool,
}

/// What the files view reads that does not change with the minute: `cfg.links`, and `rw`: each session's reads and
/// writes by file, made from the session's own `read` and `wrote` lists ([`super::files::session_rw`]), never from a
/// table frozen into the page.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct FileFacts {
    pub links: Links,
    /// Per session, its files' reads and writes in their key order: a part id, or `path:` and the path.
    pub rw: BTreeMap<String, Vec<(String, ReadWrite)>>,
}

/// One entry of `cfg.filesOf`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct FileUse {
    pub part: String,
    pub last: f64,
}

/// Reads and writes of one file today (`rw[part]`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
pub struct ReadWrite {
    #[serde(default)]
    pub read: f64,
    #[serde(default)]
    pub write: f64,
}

/// `cfg.links`: the files a file names (`out`) and the files that name it (`inn`).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Links {
    pub out: BTreeMap<String, Vec<Link>>,
    pub inn: BTreeMap<String, Vec<Link>>,
}

/// `[partId, mentions, file, line]`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Link(pub String, pub f64, pub String, pub f64);

/// `cfg.mem`: widths and row counts kept between frames so the hooks do not shrink while the picture plays.
#[derive(Debug, Clone, Default)]
pub struct Memory {
    /// `mem[('c' | 'w') + hookId]`.
    pub widths: BTreeMap<String, f64>,
    /// `mem.rows`.
    pub rows: Option<f64>,
}

// ---- the screens of 8 December (R-092, R-095 to R-103; ts-S0's contract) -------------------------------------------

/// What the screens read of the page's data (`/data.json`): its sessions with the screens' facts of each, and the
/// screens' facts of the day. Read from the same JSON as [`Day`]; every field the data does not carry reads as not known
/// (`Why::NotSent`), so data made before these fields existed still reads.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(from = "RawScreensInput")]
pub struct ScreensInput {
    /// When the reader made the data (epoch ms), or not known.
    pub made: Known<f64>,
    /// Every session of the data, in its order.
    pub sessions: Vec<ScreenSession>,
    /// The screens' facts of the day.
    pub day: truth::said::DaySaid,
    /// The reader's take-overs (`firstPage[].takes`, always worked out): who continued whose job, by which rule
    /// (picture 02's "continued by", ts-S9). `None` when the data carries no `firstPage`: then whether a session was
    /// continued is not known.
    pub take_overs: Option<Vec<TakeOverFact>>,
    /// The files the reader joined into each session (`firstPage[].id` and `files`; R-091). Empty when the data carries
    /// no `firstPage`: then every session stands as its own.
    pub joined: Vec<SessionFiles>,
}

/// The fields of the data as they stand in the JSON; [`ScreensInput`] is made from them.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawScreensInput {
    #[serde(
        default = "truth::not_sent",
        rename = "madeMs",
        deserialize_with = "made_of"
    )]
    made: Known<f64>,
    #[serde(default)]
    sessions: Vec<ScreenSession>,
    #[serde(flatten)]
    day: truth::said::DaySaid,
    #[serde(default, rename = "firstPage")]
    first_page: Option<Vec<FirstPageEntry>>,
}

/// One entry of the data's `firstPage`: the session, its files, and the job it took over.
#[derive(Deserialize)]
struct FirstPageEntry {
    id: String,
    #[serde(default)]
    files: Vec<String>,
    #[serde(default)]
    takes: Option<TakesFact>,
}

#[derive(Deserialize)]
struct TakesFact {
    from: String,
    rule: Rule,
}

impl From<RawScreensInput> for ScreensInput {
    fn from(raw: RawScreensInput) -> Self {
        let mut joined = Vec::new();
        let take_overs = raw.first_page.map(|list| {
            let mut takes = Vec::new();
            for e in list {
                joined.push(SessionFiles {
                    id: e.id.clone(),
                    files: e.files,
                });
                if let Some(t) = e.takes {
                    takes.push(TakeOverFact {
                        by: e.id,
                        from: t.from,
                        rule: t.rule,
                    });
                }
            }
            takes
        });
        Self {
            made: raw.made,
            sessions: raw.sessions,
            day: raw.day,
            take_overs,
            joined,
        }
    }
}

impl ScreensInput {
    /// The session a file of the data is one of (R-091): the id of the one `firstPage` entry that names it, or the file's
    /// own id when the reader joined it to none or two entries claim it.
    #[must_use]
    pub fn owner_of<'a>(&'a self, id: &'a str) -> &'a str {
        SessionFiles::owners(&self.joined)
            .get(id)
            .copied()
            .unwrap_or(id)
    }
}

/// Nothing sent: no sessions, and every fact not known (`Why::NotSent`).
impl Default for ScreensInput {
    fn default() -> Self {
        Self {
            made: truth::not_sent(),
            sessions: Vec::new(),
            day: truth::said::DaySaid::default(),
            take_overs: None,
            joined: Vec::new(),
        }
    }
}

/// The data's `madeMs`, read where the reader writes it (the reader's own read, `Place::Read`).
fn made_of<'de, D: serde::Deserializer<'de>>(de: D) -> Result<Known<f64>, D::Error> {
    let ms = Option::<f64>::deserialize(de)?;
    Ok(match ms {
        Some(at_ms) if at_ms.is_finite() => Known::recorded(
            at_ms,
            truth::Place::Read {
                source: "the session store".to_owned(),
                at_ms,
            },
        ),
        _ => truth::not_sent(),
    })
}

/// One session as the screens read it: who it is, its title, who started it, and the screens' facts of it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreenSession {
    pub id: String,
    /// Its title as the data gives it (the reader writes the id when it has none).
    #[serde(default)]
    pub name: String,
    /// Who started it, or not known.
    #[serde(default = "truth::not_sent")]
    pub starter: Known<Starter>,
    /// The screens' facts of it.
    #[serde(flatten)]
    pub said: truth::said::SessionSaid,
    /// Its helpers as the data writes them (id, kind, model, minutes, tokens, label); `None` when the data sends none.
    #[serde(default)]
    pub helpers: Option<Vec<ScreenHelper>>,
    /// The files it or its helpers wrote by a call (the reader's field); `None` when the data sends none.
    #[serde(default)]
    pub wrote: Option<Vec<PathUse>>,
    /// Its tokens and its helpers' together (the reader's field); `None` when the data sends none.
    #[serde(default, rename = "tokensTotal")]
    pub tokens_total: Option<f64>,
    /// Its plan's steps as the transcript holds them (the reader's field); `None` when the data sends none.
    #[serde(default)]
    pub plan: Option<Vec<PlanStep>>,
    /// Its last dated record (epoch ms), or not known (the reader's field; ts-W4).
    #[serde(default = "truth::not_sent")]
    pub last_record: Known<f64>,
    /// The side chats split from it (the reader's field; ts-W4).
    #[serde(default = "truth::not_sent")]
    pub side_chats: Known<Vec<ScreenSideChat>>,
    /// The hooks its project's settings set up (the reader's `hooks`); `None` when the data sends none.
    #[serde(default)]
    pub hooks: Option<ScreenHooks>,
}

/// A side chat as the reader writes it: its id, the fork record that ties it, whether the app's record says archived.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ScreenSideChat {
    pub id: String,
    pub place: truth::Place,
    #[serde(default = "truth::not_sent")]
    pub archived: Known<bool>,
}

/// The hooks of a session as the reader writes them: its project (`None` when no transcript records it: then which hooks
/// are set up is not known) and each hook set up, in the file it was read from.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct ScreenHooks {
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub set: Vec<ScreenHookSet>,
}

/// One hook set up: its name, Claude Code's event it runs on, the tools it runs for, where it is set and the file.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct ScreenHookSet {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub event: String,
    #[serde(default)]
    pub matcher: String,
    /// `user`, `project`, `local` or `plugin`.
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub file: String,
}

/// One helper of a session as the screens read it: the reader's entry. Its times are minutes, as every
/// time of the data; a helper still running has an end far past every record.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ScreenHelper {
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub start: f64,
    #[serde(default)]
    pub end: f64,
    /// Its tokens; the reader writes 0 where it has none.
    #[serde(default)]
    pub tokens: f64,
    /// What it was started for: the description of the call that started it, or not known.
    #[serde(default = "truth::not_sent")]
    pub label: Known<String>,
}

/// One step of a plan as the transcript holds it: its text and its status, each only when it is a string.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PlanStep {
    #[serde(default, deserialize_with = "lenient")]
    pub text: Option<String>,
    #[serde(default, deserialize_with = "lenient")]
    pub status: Option<String>,
}

/// A string where the data holds one, else nothing: a step's key that holds another kind of value is not a text.
fn lenient<'de, D: serde::Deserializer<'de>>(de: D) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Text {
        Text(String),
        Other(serde::de::IgnoredAny),
    }
    Ok(match Text::deserialize(de)? {
        Text::Text(t) => Some(t),
        Text::Other(_) => None,
    })
}

impl ScreenSession {
    /// A session with only its id: every fact not sent.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: String::new(),
            starter: truth::not_sent(),
            said: truth::said::SessionSaid::default(),
            helpers: None,
            wrote: None,
            tokens_total: None,
            plan: None,
            last_record: truth::not_sent(),
            side_chats: truth::not_sent(),
            hooks: None,
        }
    }
}
