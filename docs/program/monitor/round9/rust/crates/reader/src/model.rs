//! The data model of the reader, written by the coordinator before the port (U-01, FM-06).
//!
//! Two layers, both plain data:
//! - [`Snapshot`]: what the read step (`monitor/build/snapshot`) yields, reduced to the fields
//!   `tool/live/convert` reads. Times are epoch milliseconds unless the field says seconds.
//! - [`ToolData`]: what `toToolData` returns and the page draws (`/data.json`). Field names are the
//!   JavaScript ones (camelCase on the wire). Times are minutes since Wed 18 Nov 2026 00:00 local
//!   time, one decimal, unless the field says milliseconds.
//!
//! Numbers are `f64` throughout: the JavaScript view, which the data check compares against.
//! The JavaScript files are the truth: where this model and them disagree, follow them and say so
//! in the report.

use crate::app_records::AppRecord;
use crate::js;
use crate::status::HelperSpan;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use truth::said::{DaySaid, SessionSaid};

// ---- the read step's output (input of the conversion) -------------------------------------------

/// The read step's output, the parts `convert` uses.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    /// When the read was made (epoch ms); "now" when it is fixed.
    pub made: f64,
    /// The earliest session start (epoch ms); `ev` and `marks` count seconds from it.
    pub base: f64,
    /// Sorted by `t0`.
    pub sessions: Vec<SnapSession>,
    /// What the first page reads (empty when the read was made without the app's records and today's files).
    pub first_page: FirstPageInput,
    /// How much of the store this read covers (the session files; what else was not read is added by the caller).
    pub scope: Scope,
}

/// How much of the user's Claude Code data a read covers, so that what was not read is never shown as absent (R-090,
/// R-052). The first read after a start goes newest session files first, in batches, and each batch's data says how far
/// it got; `whole` once every session file of the store is read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scope {
    /// Project folders of the store whose every session file was read.
    pub projects_read: u64,
    /// Project folders in the store.
    pub projects: u64,
    /// Session files read (a session's own file; its helpers' files come with it).
    pub files_read: u64,
    /// Session files in the store.
    pub files: u64,
    /// Every session file of the store was read.
    pub whole: bool,
    /// What the read could not read, each with why (no hook logs, no desktop app records, no store).
    pub not_read: Vec<NotRead>,
}

/// A source of data the read could not read, and why.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct NotRead {
    /// What it is, in plain words.
    pub what: String,
    /// Why it was not read.
    pub why: String,
}

/// One session of the read step (`slim` in snapshot).
#[derive(Debug, Clone, Default)]
pub struct SnapSession {
    /// The first 8 characters of the session id.
    pub id: String,
    /// The project folder name under `~/.claude/projects`.
    pub folder: String,
    /// Empty when the session has no title (the JavaScript default).
    pub title: String,
    pub model: String,
    /// First and last line times (epoch ms).
    pub t0: f64,
    pub t1: f64,
    /// The parent's 8-character id, or empty.
    pub parent: String,
    pub plan: Vec<PlanEntry>,
    pub tokens: f64,
    /// Working spans (epoch ms).
    pub segs: Vec<[f64; 2]>,
    /// (epoch ms, text).
    /// (epoch ms, the plan item text as the transcript holds it; the JavaScript allows any value or none).
    pub steps: Vec<(f64, Option<Value>)>,
    pub wraps: Vec<Wrap>,
    /// His messages (epoch ms).
    pub humans: Vec<f64>,
    /// The last stop reason was not `end_turn`.
    pub turn_open: bool,
    /// Part id -> [count a, count b, count c, last use epoch ms] (`useOut`).
    pub uses: BTreeMap<String, [f64; 4]>,
    pub ev: Vec<Visit>,
    pub marks: Vec<Mark>,
    pub helpers: Vec<SnapHelper>,
    /// Every file the session or its helpers wrote by a call, by path, whatever the parts index names.
    pub wrote: Vec<SnapWrote>,
    /// The hooks set up for it and seen firing.
    pub hooks: SnapHooks,
    /// Every file or folder the session or its helpers read by a call (`Read`, `Grep`, `Glob`), joined as `wrote`.
    pub read: Vec<SnapWrote>,
    /// What the screens say of it, read from its transcript.
    pub said: SaidFacts,
    /// Its tokens per message, refusals, commits, checks and meter readings, its helpers' with them (ts-S5).
    pub ran: crate::refusals::Ran,
    /// Its file's id, whole (its name without `.jsonl`): what a starter record names (ts-S4).
    pub file: String,
    /// Where its title was read: the line of its last title record; `None` when that line was not read (ts-S4).
    pub title_place: Option<Place>,
    /// Who started it, by the starter rule over its own file and the app's record of that file; `None` when the read
    /// did not work it out (ts-S4, R-101).
    pub starter: Option<Known<Starter>>,
}

/// A file written by calls: the calls to one path, joined.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SnapWrote {
    /// The path as the first call gave it.
    pub path: String,
    /// The first and the last call (epoch ms).
    pub t0: f64,
    pub t1: f64,
    /// How many calls wrote it.
    pub n: u64,
    /// The tool of the first call: `Write`, `Edit`, `MultiEdit`, `NotebookEdit` or `shell` (a redirection).
    pub tool: String,
}

// ---- what the read step gives the first page (R-090, R-091; filled by `snapshot::read_snapshot_with`) ---------------

/// The session files the first page reads, and the app's records: today's files joined into sessions, and every
/// other file a launch record or the app's record may name as a starter.
#[derive(Debug, Clone, Default)]
pub struct FirstPageInput {
    /// Local midnight of the read's "now" (epoch ms): a file is today's when it was written and last dated since.
    pub day0: f64,
    /// Today's files and the files that may be named as a starter, in the order of their first record.
    pub files: Vec<FileFacts>,
    /// Today's sessions (`snapshot::join_files` over today's files), as indices into `files`, in its order.
    pub sessions: Vec<FileSession>,
    /// The app's records, as read (`app_records::read_records`).
    pub apps: Vec<AppRecord>,
}

/// One session of today: its files, the first and then the one that continues it.
#[derive(Debug, Clone, Default)]
pub struct FileSession {
    /// Indices into `FirstPageInput::files`.
    pub files: Vec<usize>,
    /// Its app record (its last file's), as an index into `FirstPageInput::apps`.
    pub app: Option<usize>,
}

/// What one session file holds for the first page, read as `first-page-poc/measure.mjs` `readSession` reads it.
#[derive(Debug, Clone, Default)]
pub struct FileFacts {
    /// The file's id: its name without `.jsonl`.
    pub id: String,
    /// Written and last dated since local midnight of now (`measure.mjs`'s day filter).
    pub today: bool,
    /// The first and last dated record (epoch ms).
    pub t0: f64,
    pub t1: f64,
    /// Where the last dated record is (the latest one, the first of equal times).
    pub t1_place: Option<Place>,
    /// The time of the last message, tool result or reply (`lastT`; 0 when it had none dated).
    pub last_msg: f64,
    /// Inside a turn at its last message (`turnOpen`).
    pub turn_open: bool,
    /// The last `custom-title` and the last `agent-name`.
    pub title: String,
    pub agent_name: String,
    /// The first message's text, system reminders removed, at most 14,000 UTF-16 units (`firstUser.text`).
    pub first_text: String,
    /// Where the first message is marked as typed by him, when it is (`transcript::FirstMessage`).
    pub typed_by_you: Option<Place>,
    /// Its `derived-from` entries (`transcript::Transcript::launches`).
    pub launches: Vec<Launch>,
    /// The times of his messages (`turnOrigin`, else `origin`, is `human`).
    pub humans: Vec<f64>,
    /// Its last closing report (`wrap_up`): time, the question asked (empty when none) and where.
    pub wrap: Option<(f64, String, Place)>,
    /// Pauses between a turn's end and the next message, in ms.
    pub pauses_ms: Vec<f64>,
    /// Silences over a minute inside its turns, on the timeline of the file and its helpers, in ms.
    pub silences_ms: Vec<f64>,
    /// Its helpers: last record and whether the meta file says finished.
    pub helpers: Vec<HelperSpan>,
}

/// One helper of a session.
#[derive(Debug, Clone, Default)]
pub struct SnapHelper {
    /// The first 6 characters of the helper id.
    pub id: String,
    /// The word before the colon of its description (empty when none).
    pub kind: String,
    /// Model name without the `claude-` prefix.
    pub model: String,
    pub finished: bool,
    pub t0: f64,
    pub t1: f64,
    pub tokens: f64,
    pub ev: Vec<Visit>,
    /// What the helper is called: the description of the call that started it, with how that is known; `None` when the
    /// read did not work it out (shown as not sent).
    pub label: Option<Known<String>>,
}

/// A plan item as the transcript holds it (`c` text, `s` status); a missing key stays missing.
#[derive(Debug, Clone, Default)]
pub struct PlanEntry {
    pub c: Option<Value>,
    pub s: Option<Value>,
}

/// A closing report: (epoch ms, its text, whether it asks him something). Check the third field
/// against `readTranscript` in snapshot before relying on it.
#[derive(Debug, Clone, Default)]
pub struct Wrap {
    pub t: f64,
    pub text: String,
    pub ask: bool,
    /// The question it asks in its own words (empty when it asks none).
    pub ask_text: String,
    /// The answers it offers (`actions`), in order.
    pub actions: Vec<String>,
    /// The line of the session's file it was read in.
    pub place: Option<Place>,
}

/// A question card (`AskUserQuestion`): one question with the options it offers, in order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Card {
    pub t: f64,
    pub question: String,
    pub options: Vec<String>,
    pub place: Option<Place>,
}

/// One of his messages, as the screens quote it: time, words (system reminders removed), the line it was read in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Said {
    pub t: f64,
    pub text: String,
    pub place: Option<Place>,
}

/// What the transcript holds that the screens say (ts-S2): the words of his messages, the question cards, a terminal
/// user's task list and where the app's plan was last written.
#[derive(Debug, Clone, Default)]
pub struct SaidFacts {
    /// The first message of the file, its words (system reminders removed, at most 14,000 UTF-16 units).
    pub first: Option<Said>,
    /// His last message (`turnOrigin` `human`), its words.
    pub last_human: Option<Said>,
    /// Every question card, oldest first.
    pub cards: Vec<Card>,
    /// The last `TodoWrite` list, and where it was read.
    pub todos: Vec<PlanEntry>,
    pub todos_place: Option<Place>,
    /// Where the last `update_plan` that changed the plan was read.
    pub plan_place: Option<Place>,
}

/// A visit (`pv` in snapshot): [seconds from base, duration in seconds, place index,
/// thousands of tokens, the fifth field kept as read].
#[derive(Debug, Clone, Default)]
pub struct Visit {
    pub sec: f64,
    pub dur: f64,
    pub place: usize,
    pub ktokens: f64,
    pub extra: Option<Value>,
}

/// A mark: [seconds from base, place index, kind, detail].
#[derive(Debug, Clone, Default)]
pub struct Mark {
    pub sec: f64,
    pub place: usize,
    pub kind: String,
    pub detail: String,
}

/// The end of one transcript (`lastAsk` in tool/live/asks).
#[derive(Debug, Clone, Default)]
pub struct LastAsk {
    pub wrap_t: f64,
    pub ask: bool,
    pub blocked: bool,
    pub ask_text: String,
    pub question: Option<Question>,
}

/// A question tool call with no answer yet.
#[derive(Debug, Clone, Default)]
pub struct Question {
    pub t: f64,
    pub text: String,
}

/// One hook log line that is a hook call (`hookLine` in convert).
#[derive(Debug, Clone, Default)]
pub struct HookLine {
    /// The line's `t` (epoch ms).
    pub ms: f64,
    /// `hook:<name>`.
    pub part: String,
    /// 8-character session id.
    pub session: String,
    /// `passed`, `refused` or `failed`.
    pub result: String,
    /// The log it is in: the log file's name without `.jsonl` (the stream's `log`).
    pub log: String,
    /// Where its line starts in that log, in bytes (the stream's `off`): with `log`, the line's identity, the same in
    /// the page's data and in the stream.
    pub off: u64,
    /// The hook's own words for its decision (`why`, `reason`, `message` or what it `found`); empty when none.
    pub words: String,
    /// The id of the call it decided on (`tu`); empty when the line gives none.
    pub tu: String,
    /// What the call was, as the line gives it (`desc`); empty when none.
    pub what: String,
}

// ---- the page's data (output) ---------------------------------------------------------------------

/// `toToolData`'s result, serialised exactly as `/data.json` and the data check read it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolData {
    /// ISO time of `made`.
    pub generated: String,
    pub time_unit: String,
    pub base_ms: f64,
    pub live: bool,
    pub made_ms: f64,
    pub replay_start: f64,
    pub replay_end: f64,
    /// The replay copy's parts, passed through unchanged (`round8/clickable/shared/data.js`).
    pub parts: Vec<Value>,
    pub sessions: Vec<Session>,
    pub events: Vec<Event>,
    /// Every failure of the sessions on show, each once (`Failure`), first first; an addition to the JavaScript output.
    pub failures: Vec<Failure>,
    pub owner: Owner,
    pub week: Week,
    pub waiting: Vec<Waiting>,
    /// Lines skipped while reading (bad JSON); an addition to the JavaScript output (FM-21).
    pub skipped: u64,
    /// Every session of the first page, with how each fact is known (R-090 to R-092).
    pub first_page: Vec<FirstPageFacts>,
    /// The two times the status rules used, with their samples.
    pub status_times: StatusTimes,
    /// The first time after the read at which a status word changes with no file written (a session crosses the
    /// in-turn or the picked-up time), epoch ms; `None` when none does. The server reads again then. Not in the page's
    /// data: the status words it shows come from the read made at that time.
    #[serde(skip)]
    pub next_deadline_ms: Option<f64>,
    /// How much of the store and of the user's other data this read covers.
    pub scope: Scope,
    /// What the screens of 8 December read of the day (R-096 to R-101), each field with how it is known; a field the read
    /// does not fill is not sent and is left out of the JSON (times here are epoch ms).
    #[serde(flatten)]
    pub said: DaySaid,
}

/// The hooks of a session as the read step keeps them: what its project sets up and what its transcripts record firing.
#[derive(Debug, Clone, Default)]
pub struct SnapHooks {
    /// The session's folder (its project), when its transcript records one.
    pub project: Option<String>,
    pub set: Vec<crate::settings_hooks::HookSet>,
    pub read: Vec<crate::settings_hooks::SettingsRead>,
    /// (epoch ms, part, name, event, result) of each hook record of the session's and its helpers' transcripts.
    pub fired: Vec<(f64, String, String, String, String)>,
}

/// The hooks of a shown session (his finding tt2-0001): those its project's settings, its local settings, the user's
/// settings and its plugins set up, each recorded in its file (`read` lists every file looked at, found or not), and
/// those its transcripts record firing. `project` is `null` when no transcript records the session's folder: then
/// which hooks are set up is not known.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SessionHooks {
    pub project: Option<String>,
    pub set: Vec<crate::settings_hooks::HookSet>,
    pub fired: Vec<HookFired>,
    pub read: Vec<crate::settings_hooks::SettingsRead>,
}

/// One hook a session's transcripts record firing: how often, first and last (minutes), and how often it refused or
/// failed.
#[derive(Debug, Clone, Serialize)]
pub struct HookFired {
    pub part: String,
    pub name: String,
    pub event: String,
    pub n: u64,
    pub first: f64,
    pub last: f64,
    pub refused: u64,
    pub failed: u64,
}

/// A shown session.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: String,
    pub tag: String,
    pub name: String,
    /// Who started it, recorded or not known (R-090); a starter that is not on show is kept.
    pub starter: Known<Starter>,
    /// Its status now, worked out by the named rules or not known (R-092).
    pub status: Known<Status>,
    pub model: String,
    /// When it ran, read from its dated records, or not known (R-090); over JSON `start` and `end` as before, or
    /// `times` when not known.
    #[serde(flatten)]
    pub times: Times,
    pub segs: Vec<[f64; 2]>,
    /// [from, to, report]; an open wait ends at the far end.
    pub waits: Vec<(f64, f64, String)>,
    /// [minute, the step text as read; `null` when it had none].
    pub steps: Vec<(f64, Value)>,
    pub plan: Vec<PlanItem>,
    /// [minute, cumulative tokens].
    pub tokens: Vec<[f64; 2]>,
    pub tokens_total: f64,
    /// His messages (minutes).
    pub owner: Vec<f64>,
    pub helpers: Vec<Helper>,
    /// The files it or its helpers wrote by a call, by path, whatever the parts index names (minutes, as every time here).
    pub wrote: Vec<Written>,
    /// The hooks set up for it and seen firing, each with how it is known.
    pub hooks: SessionHooks,
    /// The files and folders it or its helpers read by a call (`Read`, `Grep`, `Glob`), by path, as `wrote`.
    pub read: Vec<Written>,
    /// Its last dated record (epoch ms), with the line it was read on; not known when its files hold no dated record;
    /// not sent for a session the first page does not hold (picture 02's "Mon 23:24").
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub last_record: Known<f64>,
    /// The side chats split from it: sessions of their own whose first file a fork record ties to one of its files
    /// (picture 02's "1 side chat, archived"); not sent for a session the first page does not hold.
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub side_chats: Known<Vec<SideChat>>,
    /// What the screens of 8 December read of it (R-092, R-095 to R-103), each field with how it is known; a field the
    /// read does not fill is not sent and is left out of the JSON (times here are epoch ms).
    #[serde(flatten)]
    pub said: SessionSaid,
}

/// A side chat: a session of its own (a file with its own app record) whose first file a fork record (`derived-from`,
/// fork) ties to a file of the session it was split from. Its file repeats that session's records up to the fork.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SideChat {
    /// The side chat's id, as the data names sessions.
    pub id: String,
    /// The fork record that ties it.
    pub place: Place,
    /// Whether the app's record of it says archived (`isArchived`); not known without an app record of it.
    pub archived: Known<bool>,
}

/// What the first page adds of one session beside its facts (ts-W4): its last record and its side chats.
#[derive(Debug, Clone, PartialEq)]
pub struct PageAdded {
    pub last_record: Known<f64>,
    pub side_chats: Known<Vec<SideChat>>,
}

/// A file written by calls, as the page's data holds it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Written {
    pub path: String,
    /// The first and the last call.
    pub start: f64,
    pub end: f64,
    /// How many calls wrote it.
    pub n: u64,
    /// The tool of the first call: `Write`, `Edit`, `MultiEdit`, `NotebookEdit` or `shell`.
    pub tool: String,
}

/// When a session ran (R-090). Not known is not open: a session with no dated record has neither a start nor an end, so
/// nothing can draw it as running (today's `end: null`) or place it at a time.
#[derive(Debug, Clone, PartialEq)]
pub enum Times {
    /// Read from its dated records: its start, and its end (`None` while open).
    Dated { start: f64, end: Option<f64> },
    /// Not known, for the reason given.
    NotKnown(truth::Why),
}

impl Times {
    /// The order of `sessions.sort((a, b) => a.start - b.start)` for dated sessions; a session whose times are not known
    /// comes after every dated one (no time places it among them), and those keep their order (a total order: no panic).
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

/// Over JSON a dated session keeps today's keys, `start` and `end` (`null` while open), so every such session is
/// written byte for byte as before; a session whose times are not known has neither key and a `times` in the form of
/// `truth::Known`: `{"how": "not known", "why": ...}`.
impl Serialize for Times {
    fn serialize<S: serde::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        match self {
            Self::Dated { start, end } => {
                let mut map = ser.serialize_map(Some(2))?;
                map.serialize_entry("start", start)?;
                map.serialize_entry("end", end)?;
                map.end()
            }
            Self::NotKnown(why) => {
                let mut map = ser.serialize_map(Some(1))?;
                map.serialize_entry("times", &Known::<()>::not_known(why.clone()))?;
                map.end()
            }
        }
    }
}

/// A plan item; a key the transcript lacks is left out, as `JSON.stringify` drops `undefined`.
#[derive(Debug, Clone, Serialize)]
pub struct PlanItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<Value>,
}

/// A helper of a shown session.
#[derive(Debug, Clone, Serialize)]
pub struct Helper {
    pub id: String,
    pub kind: String,
    pub model: String,
    pub start: f64,
    pub end: f64,
    pub tokens: f64,
    /// `kind:<kind>` when the parts list has it, else empty.
    pub parts: Vec<String>,
    /// What it is called: the description of the call that started it, recorded in the hook log, the call or the helper's
    /// meta file, or not known (never guessed).
    pub label: Known<String>,
}

/// A hook call, a failure the read step reports, or a part's first use.
#[derive(Debug, Clone, Serialize)]
pub struct Event {
    pub t: f64,
    pub ms: f64,
    pub session: String,
    /// Always `null` today.
    pub helper: Option<String>,
    pub part: String,
    /// `passed`, `refused`, `failed` or `not-on`.
    pub result: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<f64>,
    /// A hook call's log and the byte offset of its line there (`HookLine`): the same pair as the stream's event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub off: Option<u64>,
}

/// One failure of a hook in a session, counted once whatever records it (`convert::failures`): a hook-log line the
/// one rule calls failed (`hooks::call_of`), the app's record of a hook error in the transcript (`hookErrors`), a
/// window past its line, an Agent call the tier hook did not see. Two records of different kinds for the same session
/// and hook within a minute are one failure. A failure stays in the list whatever happened after it (his messages, the
/// hours since): the list holds every failure of the sessions on show, so Now and History count the same.
#[derive(Debug, Clone, Serialize)]
pub struct Failure {
    /// `<session>|<part>|<epoch ms of its first record>`.
    pub id: String,
    pub session: String,
    /// `hook:<name>`; `hook:` alone when the record does not name the hook.
    pub part: String,
    /// `hook` (the hook failed), `window` (a window past its line) or `unchecked` (an Agent call the tier hook did not
    /// see).
    pub kind: String,
    /// Its first record's time (minutes, as every time here) and epoch ms.
    pub t: f64,
    pub ms: f64,
    /// How it is known, one entry to a record: `hook log`, `transcript` (recorded), or `worked out: <rule>`.
    pub from: Vec<String>,
    /// The hook-log line that records it, when one does: the log and the byte offset of its line, as on its event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub off: Option<u64>,
}

/// His messages and his times away.
#[derive(Debug, Clone, Serialize)]
pub struct Owner {
    pub messages: Vec<f64>,
    pub away: Vec<Away>,
}

/// A gap of 45 minutes or more between two of his messages.
#[derive(Debug, Clone, Serialize)]
pub struct Away {
    pub left: f64,
    pub back: f64,
    pub minutes: f64,
}

/// The seven days ending today, counts per 5 minutes.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Week {
    pub start: f64,
    pub bucket_minutes: f64,
    pub days: Vec<Day>,
}

/// One day of the week strip.
#[derive(Debug, Clone, Serialize)]
pub struct Day {
    pub day: f64,
    /// For example `Tue 24 Nov` (en-GB, local time).
    pub label: String,
    pub sessions: Vec<u32>,
    pub helpers: Vec<u32>,
    pub trouble: Vec<u32>,
}

/// A wait for him today.
#[derive(Debug, Clone, Serialize)]
pub struct Waiting {
    pub session: String,
    pub from: f64,
    pub to: f64,
    pub minutes: f64,
    pub report: String,
    pub question: String,
    pub dummy: bool,
}

// ---- The first page (R-090 to R-092; fp-F0's types, filled by the fp-R units) ------------------------------------------
// Every fact the first page shows carries how it is known (`truth::Known`). These types are fixed by the skeleton
// (FM-06): a unit that needs a change says so in its hand-back instead of editing them.

pub use truth::{Known, Place, Rule, Starter, Status};
/// For the program's record of what he marked seen (ts-S3): a mark not made is not sent, one that cannot be read is
/// not known for want of its source.
pub use truth::{Source, Why, not_sent};

/// How a `derived-from` record ties a session's file to another session: who launched it, or the file it continues.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LaunchVia {
    Launch,
    Fork,
    Clear,
    Compact,
}

/// One `derived-from` entry of a session file (`transcript.rs`), with the line it was read on.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Launch {
    pub via: LaunchVia,
    /// The other session's id.
    pub id: String,
    /// The file id the entry says was started.
    pub started: String,
    pub place: Place,
}

/// A take-over: always worked out, by one of the two named rules, with the words it rests on.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TakeOver {
    /// The id of the session whose job it took over.
    pub from: String,
    pub rule: Rule,
    pub quote: String,
}

/// A time the status rules use, computed from the data of each read, with its sample size (R-092).
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Threshold {
    pub minutes: f64,
    pub samples: u64,
}

/// The two times of the status rules: the in-turn silence above which a turn is not "working" (16 min on 1 Dec) and
/// the pause after which work is rarely picked up again (50 min on 1 Dec).
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusTimes {
    pub in_turn: Threshold,
    pub picked_up: Threshold,
}

/// A status in force from a time on; History reads the one in force at its minute (R-028 as approved).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusChange {
    pub from_ms: f64,
    pub status: Known<Status>,
}

/// What the first page knows of one session (R-091: one session per app record, its files joined).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FirstPageFacts {
    pub id: String,
    /// Its files: the first, then those joined by the app's `cliSessionId` or a fork or clear record.
    pub files: Vec<String>,
    pub starter: Known<Starter>,
    pub takes: Option<TakeOver>,
    /// The status now.
    pub status: Known<Status>,
    /// The status over the day, each change from records dated by then.
    pub changes: Vec<StatusChange>,
}
