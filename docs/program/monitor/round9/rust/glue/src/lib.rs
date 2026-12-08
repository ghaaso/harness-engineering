//! The glue: the one Wasm boundary between the page and `picture` (PLAN.md row 2.3, unit `l2-glue`).
//!
//! One [`update`] when the data changes, one [`frame`] each animation frame, one [`input`] each pointer or key event
//! (FM-15: at most 3 calls a frame). `frame` steps the replay clock, lays the picture out when the page logic asks, runs
//! the arrows, and leaves the flat draw lists in buffers that are reused; it returns their places and lengths in one
//! array the JavaScript half (`js/glue.js`) reads through fresh views (FM-29). Every export returns `Result`; the start
//! function sets a panic hook that writes the panic to the console (FM-30).
//!
//! What `frame` returns (all numbers; places are byte offsets into Wasm memory, lengths count `f64` values):
//!
//! | index | meaning |
//! |---|---|
//! | 0-1, 2-3, 4-5 | place and length of the `nodes`, `lines` and `over` lists of `picture::layout::draw` |
//! | 6-7 | place and length of the `top` list: this frame's arrows and result labels (see `Glue::encode_top`) |
//! | 8 | the layout's version: it grows each time the picture is laid out again |
//! | 9 | flags: 1 the camera moved, 2 the arrows are hidden, 4 instant (no transitions), 8 jump, 16 laid out this frame |
//! | 10-14 | the camera: scale, shift x, shift y, scroll width, scroll height |
//! | 15-16 | the replay minute and whether it plays |
//! | 17-18 | place and length of the string table of the three lists: each string is its length and its UTF-16 code units |
//!
//! Points given to [`input`] are px from the picture's top left. The text strings of the draw lists are in `state()`'s
//! `strings`; the strings of the `top` list are written into it as UTF-16 code units, so a frame needs no second call.
//!
//! ## The page's counts and statements (the contract with `front/index.html`, fp-K4 for fp-K5)
//!
//! The page counts nothing itself (his point 10; B4). Each time a frame says it laid out again (flag 16), and not on
//! other frames (FM-15), it reads:
//!
//! - [`counts`] (or `input("counts", 0, 0, 0, "")`, the same JSON through `G.input`): the numbers the header shows,
//!   worked out from the same statuses the boxes carry (a status not known counts in no word):
//!   `{"working": C, "waits": C, "notKnown": C}`, each `C` being
//!   `{"n": <number>, "sessions": [<tag>, ...], "ids": [<id>, ...], "text": <the words to show>, "how": "recorded" |
//!   "worked out" | "not known", "record": <the records under it, in words>}`. `text` is what the page shows: "3
//!   working", "1 session waits for you", "2 sessions wait for you", "0 sessions wait for you", "1 not known". `waits`
//!   also carries `"asks": [{"tag", "id", "text"?, "how", "record"}]`, one per waiting session, in its order: the ask
//!   the answer sheet quotes, worked out with the record of its wait (R-027); with no ask in the data, no `text` and
//!   `how` "not known" (the sheet then says the ask is not known, and never makes one up).
//! - [`statements::statements`] (or `input("statements", ...)`, giving `{"statements": [...]}`): every statement of
//!   the last layout, the counts' and the asks' included, each with its mark and records (C-090's page half).
//!
//! An answer (`input("answer", ...)`) or a stop (`input("stop", ...)`) in place is a record the page keeps: the session
//! no longer waits (answered: its status is not known until the next read) or is stopped (worked out quiet, "just
//! stopped"), so the counts drop by one on the next layout; `input("unstop", ...)` (Undo) takes the record back.

pub mod planview;
pub mod statements;
pub mod widths;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use picture::layout::boxes::{BoxId, box_level_at, box_level_with};
use picture::layout::cards::waiting_on_box;
use picture::layout::hits::{Bounds, BoxKind, HitBox};
use picture::layout::input::Part;
use picture::layout::input::{
    Config, Day, FileFacts, FileUse, Level, Memory, ScreensInput, SessionState, State, Times,
};
use picture::layout::js;
use picture::layout::parts::{part_has_file, part_is_file};
use picture::layout::text::{ApproxMeasure, MeasureText, record_words, tw};
use picture::layout::{
    Count, Ctx, HOOKS_SOURCE, Picture, Readings, SelInfo, SourceReading, layout_picture_with,
};
use picture::logic::aim;
use picture::logic::arrows::{ArrowInput, Arrows};
use picture::logic::calls::{Call, CallResult, Calls, Event};
use picture::logic::camera::{Stage, moved, next_cam};
use picture::logic::clock::{Clock, StatusStep, StatusTrack};
use picture::logic::jump::{JumpItem, jump_go, jump_items, session_using};
use picture::logic::page::{Key, KeyOutcome, Overlays, Page};
use picture::logic::query::{self, Answer, StatusChange};
use picture::logic::views::{Effect, PageName, Pick};
use picture::screens;
use serde_json::{Map, Value, json};
use truth::{Basis, Known, Place, Rule, Starter, Statement, Status, Why};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn error(message: &str);
}

/// The most a stage may measure in either direction; anything else is not a screen (FM-30: a wrong number is an error).
const STAGE_MAX: f64 = 100_000.0;
/// Minutes in a day of the week clock.
const WK_DAY: f64 = 1440.0;
/// A session ended this long ago still shows as ended (`ENDED_FOR` of `data.js`), unless the reader sent a status or
/// changes for it ([`RawSession::on_record`]), which keep it on show (`endedShown` of today's page).
const ENDED_FOR: f64 = 360.0;
/// A refusal or failure shows as a mark this long (`MARK_WINDOW`); a pass counts as recent for 10 (`PASS_WINDOW`).
const MARK_WINDOW: f64 = 180.0;
const PASS_WINDOW: f64 = 10.0;
/// The replay's start speed, minutes of the day per minute of wall time.
const START_SPEED: f64 = 10.0;
/// A ring round a hook he jumped to shows this long (ms).
const FLASH_MS: f64 = 2800.0;
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
/// A hundred years of days from minute 0: a minute past this is no date of the tool's data, and the day-name table
/// does not grow for it (a wrong number is not a reason to fill memory).
const MAX_DAYS: usize = 36_525;

// ---------------------------------------------------------------------------------------------------------------------
// Reading the data (`TOOL_DATA` of data.js, with `measured: { links, rw }` added)

fn num_of(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

fn str_of(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn list_of<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key)
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice)
}

fn pair_of(v: &Value) -> (f64, f64) {
    (
        v.get(0).and_then(Value::as_f64).unwrap_or(0.0),
        v.get(1).and_then(Value::as_f64).unwrap_or(0.0),
    )
}

/// `D.hm(m)`.
fn hm(m: f64) -> String {
    let m = js::round(m);
    let d = (m / WK_DAY).floor();
    let r = m - d * WK_DAY;
    format!("{:02}:{:02}", (r / 60.0).floor(), r.rem_euclid(60.0))
}

fn days_in(month: f64, year: f64) -> f64 {
    let leap = (js::feq(year.rem_euclid(4.0), 0.0) && !js::feq(year.rem_euclid(100.0), 0.0))
        || js::feq(year.rem_euclid(400.0), 0.0);
    match js::index(month) {
        Some(1) if leap => 29.0,
        Some(1) => 28.0,
        Some(3 | 5 | 8 | 10) => 30.0,
        _ => 31.0,
    }
}

/// `D.dayName(m)` as the page writes it: the weekday, the date and the month, from Wed 18 Nov 2026.
fn day_name(m: f64) -> String {
    let d = (m / WK_DAY).floor();
    let weekday = (3.0 + d).rem_euclid(7.0);
    let (mut day, mut month, mut year) = (18.0 + d, 10.0_f64, 2026.0_f64);
    while day < 1.0 {
        month -= 1.0;
        if month < 0.0 {
            month = 11.0;
            year -= 1.0;
        }
        day += days_in(month, year);
    }
    while day > days_in(month, year) {
        day -= days_in(month, year);
        month += 1.0;
        if month > 11.0 {
            month = 0.0;
            year += 1.0;
        }
    }
    let name = |list: &[&'static str], i: f64| js::index(i).and_then(|i| list.get(i).copied());
    format!(
        "{} {} {}",
        name(&WEEKDAYS, weekday).unwrap_or("?"),
        day,
        name(&MONTHS, month).unwrap_or("?")
    )
}

/// One session as `stateAt` reads it.
#[derive(Debug, Clone, Default)]
struct RawSession {
    id: String,
    tag: String,
    /// The page input's reading of the same session (R-090): not known is neither open nor a time.
    times: Times,
    segs: Vec<(f64, f64)>,
    waits: Vec<(f64, f64, String)>,
    helpers: Vec<(f64, f64)>,
    steps: Vec<(f64, String)>,
    owner: Vec<f64>,
    /// The reader sent a status for it (any of the three kinds, "not known" included) or a list of its changes of
    /// status: once ended it stays on show, as today's page keeps it (`endedShown`: `isKnown(s.status) ||
    /// Array.isArray(s.changes)`); without either it shows as ended for [`ENDED_FOR`] minutes only.
    on_record: bool,
}

impl RawSession {
    fn read(v: &Value, times: Times) -> Self {
        Self {
            id: str_of(v, "id"),
            tag: str_of(v, "tag"),
            times,
            segs: list_of(v, "segs").iter().map(pair_of).collect(),
            waits: list_of(v, "waits")
                .iter()
                .map(|w| {
                    let (a, b) = pair_of(w);
                    let report = w
                        .get(2)
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    (a, b, report)
                })
                .collect(),
            helpers: list_of(v, "helpers")
                .iter()
                .map(|h| (num_of(h, "start"), num_of(h, "end")))
                .collect(),
            steps: list_of(v, "steps")
                .iter()
                .map(|s| {
                    let text = s
                        .get(1)
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    (s.get(0).and_then(Value::as_f64).unwrap_or(0.0), text)
                })
                .collect(),
            owner: list_of(v, "owner")
                .iter()
                .filter_map(Value::as_f64)
                .collect(),
            on_record: v
                .get("status")
                .and_then(|k| k.get("how"))
                .is_some_and(|how| serde_json::from_value::<Basis>(how.clone()).is_ok())
                || v.get("changes").is_some_and(Value::is_array),
        }
    }
}

/// What one `update` carries.
struct Data {
    day: Day,
    files: FileFacts,
    raw: Vec<RawSession>,
    events: Vec<Event>,
    by_session: BTreeMap<String, Vec<Event>>,
    t0: f64,
    t1: f64,
    /// The ids of the parts in the data's order (the jump list lists them so).
    part_order: Vec<String>,
    /// What the reader knows of each session's starter and status now, with how (`firstPage`); a session it does
    /// not list is not known.
    facts: BTreeMap<String, SessionFacts>,
    /// Each session's changes of status over the day, for History (R-028).
    history: BTreeMap<String, Vec<StatusChange>>,
    /// Epoch milliseconds of minute 0 of the data (`baseMs`); `None` when the data does not carry it.
    base_ms: Option<f64>,
    /// When the reader made this data (`madeMs`, epoch milliseconds), if it says.
    made_ms: Option<f64>,
    /// The asks of the data's `waiting` list, by session id, in its order (R-027).
    asks: BTreeMap<String, Vec<WaitAsk>>,
    /// The hook-log lines the data holds, each by its identity (log, byte offset), not by when it arrived: a pushed
    /// call carrying the same pair is the same line (U10).
    lines: BTreeSet<(String, u64)>,
    /// The data's one list of failures, each once (`failures`); empty when the data has none.
    failures: Vec<FailureRec>,
    /// Whether the data carries the list at all: the replay's data and data made before the list have none, and their
    /// failures are the failed marks the picture draws (`Data::unseen_failures`).
    failures_listed: bool,
    /// The ids of the failures he has seen (the panel was opened): kept across reads.
    seen: BTreeSet<String>,
    /// How much of the store the read covers (`scope`); `None` when the data does not say.
    scope: Option<ScopeFacts>,
}

/// One entry of the data's failures list.
#[derive(Debug, Clone)]
struct FailureRec {
    id: String,
    session: String,
    part: String,
    t: f64,
}

/// The data's scope: what part of the store was read, and what could not be read.
#[derive(Debug, Clone)]
struct ScopeFacts {
    projects_read: f64,
    projects: f64,
    files_read: f64,
    files: f64,
    whole: bool,
    not_read: Vec<(String, String)>,
}

impl ScopeFacts {
    fn read(v: &Value) -> Option<Self> {
        v.is_object().then(|| Self {
            projects_read: num_of(v, "projectsRead"),
            projects: num_of(v, "projects"),
            files_read: num_of(v, "filesRead"),
            files: num_of(v, "files"),
            whole: v.get("whole").and_then(Value::as_bool).unwrap_or(false),
            not_read: list_of(v, "notRead")
                .iter()
                .map(|n| (str_of(n, "what"), str_of(n, "why")))
                .collect(),
        })
    }

    /// The line the page shows until every project is read; `None` once the read is whole and nothing is unread.
    fn line(&self) -> Option<String> {
        let mut parts: Vec<String> = Vec::new();
        if !self.whole {
            parts.push(format!(
                "Read {} of {} projects ({} of {} session files so far)",
                self.projects_read, self.projects, self.files_read, self.files
            ));
        }
        for (what, why) in &self.not_read {
            parts.push(format!("Not read: {what} ({why})"));
        }
        (!parts.is_empty()).then(|| parts.join(". "))
    }
}

/// One session's starter and status now, each with how it is known.
struct SessionFacts {
    starter: Known<Starter>,
    status: Known<Status>,
}

/// One wait of the data's `waiting` list: from when to when, and the question it asked him, where the reader found one
/// (a `dummy` question, made up from the session's last step, is no ask and is never quoted).
struct WaitAsk {
    from: f64,
    to: f64,
    question: Option<String>,
}

/// The asks of the data's `waiting` list (`session`, `from`, `to`, `question`, `dummy`), by session id.
fn wait_asks(d: &Value) -> BTreeMap<String, Vec<WaitAsk>> {
    let mut out: BTreeMap<String, Vec<WaitAsk>> = BTreeMap::new();
    for w in list_of(d, "waiting") {
        let dummy = w.get("dummy").and_then(Value::as_bool).unwrap_or(true);
        let question = w
            .get("question")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|q| !dummy && !q.is_empty())
            .map(str::to_owned);
        let (from, to) = (
            w.get("from").and_then(Value::as_f64),
            w.get("to").and_then(Value::as_f64),
        );
        if let (Some(from), Some(to)) = (from, to) {
            out.entry(str_of(w, "session"))
                .or_default()
                .push(WaitAsk { from, to, question });
        }
    }
    out
}

/// The read times of the data the page has had (`madeMs` of each update): the last one, and the longest gap between two
/// that followed each other. The stale rule's limit is worked out from them (B12): the data comes when the reader reads
/// (after a change of the session files, at most once in its gap), not on the server's 15 s tick, so a reading is
/// stale only when it is older than every gap between reads seen so far.
#[derive(Debug, Clone, Copy, Default)]
struct ReadTimes {
    last: Option<f64>,
    longest: Option<(f64, f64)>,
}

impl ReadTimes {
    /// A read at `made_ms`; one not later than the last is the same read again, or an older one, and adds no gap.
    fn add(&mut self, made_ms: f64) {
        if !made_ms.is_finite() {
            return;
        }
        if let Some(last) = self.last {
            if made_ms <= last {
                return;
            }
            let gap = made_ms - last;
            if self.longest.is_none_or(|(a, b)| gap > b - a) {
                self.longest = Some((last, made_ms));
            }
        }
        self.last = Some(made_ms);
    }

    /// The limit in minutes, worked out from the two reads of the longest gap (listed under it); not known while
    /// fewer than two reads have been seen.
    fn limit(&self) -> (Known<f64>, Vec<Known<()>>) {
        let read = |at_ms: f64| {
            Known::recorded(
                (),
                Place::Read {
                    source: HOOKS_SOURCE.to_owned(),
                    at_ms,
                },
            )
        };
        match self.longest {
            Some((a, b)) => (
                Known::worked_out((b - a) / 60_000.0, Rule::CountedFromFacts),
                vec![read(a), read(b)],
            ),
            None => (Known::not_known(Why::NoRecord), Vec::new()),
        }
    }
}

/// The day names `text::day_name` looks up by day index: one for every day from minute 0 through the day of `last`,
/// and the day after, so a minute of the data or of the clock never falls past the table ("und", B10; R-029). The
/// names come from the calendar ([`day_name`]), not from a week's list.
fn day_names_through(names: &mut Vec<String>, last: f64) {
    let want = js::index((last / WK_DAY).floor() + 2.0)
        .unwrap_or(0)
        .clamp(7, MAX_DAYS);
    while names.len() < want {
        names.push(day_name(js::num(names.len()) * WK_DAY));
    }
}

type PageFacts = (
    BTreeMap<String, SessionFacts>,
    BTreeMap<String, Vec<StatusChange>>,
    Vec<Value>,
    Vec<picture::layout::input::SessionFiles>,
);

/// The reader's facts of each session (`firstPage`): its starter and status now, its changes of status, its take-over
/// and its files. A session is one or more files (R-091: a fork, a clear, the app's continuation, joined by the reader),
/// and the data names each file as a session of its own, so every file of a session carries the session's facts, keyed
/// by the file (one rule with the picture, `SessionFiles::owners`: a file two sessions name carries neither's). A fact
/// the data does not carry stays absent, so the page says "not known"; one that is there and cannot be read is an
/// error, never a fact made up.
fn first_page_facts(d: &Value) -> Result<PageFacts, String> {
    let mut facts = BTreeMap::new();
    let mut history = BTreeMap::new();
    let mut takes = Vec::new();
    let mut joins = Vec::new();
    let mut of_session: BTreeMap<String, (SessionFacts, Option<Vec<StatusChange>>)> =
        BTreeMap::new();
    for f in list_of(d, "firstPage") {
        let id = str_of(f, "id");
        let given = |key: &str| f.get(key).filter(|v| !v.is_null()).cloned();
        let starter = match given("starter") {
            Some(v) => serde_json::from_value(v)
                .map_err(|e| format!("firstPage {id}: starter is not readable: {e}"))?,
            None => truth::not_sent(),
        };
        let status = match given("status") {
            Some(v) => serde_json::from_value(v)
                .map_err(|e| format!("firstPage {id}: status is not readable: {e}"))?,
            None => truth::not_sent(),
        };
        let changes: Option<Vec<StatusChange>> = given("changes")
            .map(serde_json::from_value)
            .transpose()
            .map_err(|e| format!("firstPage {id}: changes are not readable: {e}"))?;
        let files: Vec<String> = given("files")
            .map(serde_json::from_value)
            .transpose()
            .map_err(|e| format!("firstPage {id}: files are not readable: {e}"))?
            .unwrap_or_default();
        if let Some(t) = given("takes") {
            takes.push(json!({ "by": id, "from": str_of(&t, "from"), "rule": t.get("rule").cloned().unwrap_or(Value::Null) }));
        }
        joins.push(picture::layout::input::SessionFiles {
            id: id.clone(),
            files,
        });
        of_session.insert(id, (SessionFacts { starter, status }, changes));
    }
    for (file, id) in picture::layout::input::SessionFiles::owners(&joins) {
        let Some((f, changes)) = of_session.get(id) else {
            continue;
        };
        facts.insert(
            file.to_owned(),
            SessionFacts {
                starter: f.starter.clone(),
                status: f.status.clone(),
            },
        );
        if let Some(c) = changes {
            history.insert(file.to_owned(), c.clone());
        }
    }
    Ok((facts, history, takes, joins))
}

/// `cfg.links` and `cfg.rw` from the measured files: the files a file names (once each, with the first place) and the
/// files that name it.
fn file_facts(measured: Option<&Value>) -> Result<FileFacts, String> {
    let mut out: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    let mut inn: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    if let Some(parts) = measured
        .and_then(|m| m.get("links"))
        .and_then(|l| l.get("parts"))
        .and_then(Value::as_object)
    {
        for (from, links) in parts {
            let mut by: Vec<(String, f64, Value, Value)> = Vec::new();
            for l in links.as_array().map_or(&[][..], Vec::as_slice) {
                let to = str_of(l, "to");
                if to == *from {
                    continue;
                }
                match by.iter_mut().find(|b| b.0 == to) {
                    Some(b) => b.1 += 1.0,
                    None => by.push((
                        to,
                        1.0,
                        l.get("file").cloned().unwrap_or(Value::Null),
                        l.get("line").cloned().unwrap_or(Value::Null),
                    )),
                }
            }
            if by.is_empty() {
                continue;
            }
            let rows: Vec<Value> = by
                .iter()
                .map(|(to, n, file, line)| json!([to, n, file, line]))
                .collect();
            for (to, n, file, line) in &by {
                inn.entry(to.clone())
                    .or_default()
                    .push(json!([from, n, file, line]));
            }
            out.insert(from.clone(), rows);
        }
    }
    let mut rw = Map::new();
    if let Some(all) = measured
        .and_then(|m| m.get("rw"))
        .and_then(Value::as_object)
    {
        for (sid, files) in all {
            let rows: Vec<Value> = files
                .as_object()
                .map(|o| o.iter().map(|(p, v)| json!([p, v])).collect())
                .unwrap_or_default();
            rw.insert(sid.clone(), Value::Array(rows));
        }
    }
    serde_json::from_value(json!({ "links": { "out": out, "inn": inn }, "rw": rw }))
        .map_err(|e| format!("the measured links and reads are not readable: {e}"))
}

/// Each session's reads and writes by file from its own `read` and `wrote` lists (the picture's `session_rw`, every
/// use), added to what the data's `measured.rw` gave (the page no longer sends a table of its own).
fn with_session_rw(mut files: FileFacts, day: &Day) -> FileFacts {
    for s in &day.sessions {
        let rows = picture::layout::files::session_rw(&day.parts, s, f64::INFINITY);
        if rows.is_empty() {
            continue;
        }
        let list = files.rw.entry(s.id.clone()).or_default();
        for r in rows {
            if !list.iter().any(|(k, _)| *k == r.key) {
                list.push((r.key, r.rw));
            }
        }
    }
    files
}

fn parse_data(text: &str) -> Result<Data, String> {
    let d: Value = serde_json::from_str(text).map_err(|e| format!("the data is not JSON: {e}"))?;
    if !d.is_object() {
        return Err("the data is not an object".to_owned());
    }
    let mut parts = Map::new();
    for p in list_of(&d, "parts") {
        parts.insert(
            str_of(p, "id"),
            json!({ "name": str_of(p, "name"), "group": str_of(p, "group"),
                    "file": p.get("file").cloned().unwrap_or(Value::Null),
                    "dummy": p.get("dummy").and_then(Value::as_bool).unwrap_or(false) }),
        );
    }
    let away = d
        .get("owner")
        .and_then(|o| o.get("away"))
        .cloned()
        .unwrap_or_else(|| json!([]));
    let (facts, history, take_overs, joins) = first_page_facts(&d)?;
    let base_ms = d.get("baseMs").and_then(Value::as_f64);
    let made_ms = d.get("madeMs").and_then(Value::as_f64);
    // the last minute the data names: its end, its read, and every session's and event's time
    let mut last = num_of(&d, "replayEnd");
    if let (Some(made), Some(base)) = (made_ms, base_ms) {
        last = js::max(last, (made - base) / 60_000.0);
    }
    for s in list_of(&d, "sessions") {
        for k in ["start", "end"] {
            if let Some(t) = s.get(k).and_then(Value::as_f64) {
                last = js::max(last, t);
            }
        }
    }
    for e in list_of(&d, "events") {
        last = js::max(last, num_of(e, "t"));
    }
    let mut day_names: Vec<String> = Vec::new();
    day_names_through(&mut day_names, last);
    let day: Day = serde_json::from_value(json!({
        "wkDay": WK_DAY,
        "dayNames": day_names,
        "sessions": list_of(&d, "sessions"),
        "parts": parts,
        "away": away,
        "takeOvers": take_overs,
        "sessionFiles": joins.iter().map(|j| json!({ "id": j.id, "files": j.files })).collect::<Vec<_>>(),
    }))
    .map_err(|e| format!("the sessions are not readable: {e}"))?;
    // the times as the page input read them, one reading for both (the same list, in the same order)
    let raw: Vec<RawSession> = list_of(&d, "sessions")
        .iter()
        .zip(&day.sessions)
        .map(|(v, s)| RawSession::read(v, s.times.clone()))
        .collect();
    let events: Vec<Event> = list_of(&d, "events")
        .iter()
        .map(|e| Event {
            t: num_of(e, "t"),
            session: str_of(e, "session"),
            part: str_of(e, "part"),
            result: str_of(e, "result"),
            n: num_of(e, "n"),
        })
        .collect();
    let mut by_session: BTreeMap<String, Vec<Event>> = BTreeMap::new();
    for e in &events {
        by_session
            .entry(e.session.clone())
            .or_default()
            .push(e.clone());
    }
    let lines: BTreeSet<(String, u64)> = list_of(&d, "events")
        .iter()
        .filter_map(|e| Some((e.get("log")?.as_str()?.to_owned(), e.get("off")?.as_u64()?)))
        .collect();
    let failures: Vec<FailureRec> = list_of(&d, "failures")
        .iter()
        .map(|f| FailureRec {
            id: str_of(f, "id"),
            session: str_of(f, "session"),
            part: str_of(f, "part"),
            t: num_of(f, "t"),
        })
        .collect();
    Ok(Data {
        lines,
        failures,
        failures_listed: d.get("failures").is_some_and(Value::is_array),
        seen: BTreeSet::new(),
        scope: d.get("scope").and_then(ScopeFacts::read),
        files: with_session_rw(file_facts(d.get("measured"))?, &day),
        raw,
        t0: num_of(&d, "replayStart"),
        t1: num_of(&d, "replayEnd"),
        part_order: list_of(&d, "parts")
            .iter()
            .map(|p| str_of(p, "id"))
            .collect(),
        facts,
        history,
        base_ms,
        made_ms,
        asks: wait_asks(&d),
        day,
        events,
        by_session,
    })
}

impl Data {
    /// The failures not yet seen, from the data's one list: each (session, hook) once, with the count of failures. Data
    /// with no list (the replay's) has its failures only as events: they are the failed marks `drawn` of the last
    /// layout (`[tag, part]`, the picture's own), each once.
    fn unseen_failures(&self, drawn: &[(String, String)]) -> Value {
        let mut items: Vec<Value> = Vec::new();
        if !self.failures_listed {
            for (tag, part) in drawn {
                let session = self
                    .raw
                    .iter()
                    .find(|s| s.tag == *tag)
                    .map_or_else(String::new, |s| s.id.clone());
                let item = json!({ "session": session, "tag": tag, "part": part });
                if !items.contains(&item) {
                    items.push(item);
                }
            }
            return json!({ "n": drawn.len(), "items": items });
        }
        let mut n = 0.0;
        for f in self.failures.iter().filter(|f| !self.seen.contains(&f.id)) {
            n += 1.0;
            let tag = self
                .raw
                .iter()
                .find(|s| s.id == f.session)
                .map_or_else(String::new, |s| s.tag.clone());
            let item = json!({ "session": f.session, "tag": tag, "part": f.part });
            if !items.contains(&item) {
                items.push(item);
            }
        }
        json!({ "n": n, "items": items })
    }

    /// `D.stateAt(m)`: what runs at that minute, as the layout reads it.
    fn state_json(&self, m: f64) -> Value {
        struct Row {
            order: f64,
            start: f64,
            end: f64,
            json: Value,
        }
        let mut rows: Vec<Row> = Vec::new();
        let mut marks: Vec<(f64, Value)> = Vec::new();
        let mut helpers_total = 0.0;
        let mut working = 0.0;
        // a session whose times are not known (R-090) is on show at every minute, after the dated ones, with no state
        // word, wait or end of its own: neither running nor quiet; its marks and helpers keep their own times
        let mut undated: Vec<Value> = Vec::new();
        for s in &self.raw {
            let dated = match s.times {
                Times::Dated { start, end } => Some((start, end)),
                Times::NotKnown(_) => None,
            };
            if dated.is_some_and(|(start, _)| start > m) {
                continue;
            }
            let wait = dated.and_then(|_| s.waits.iter().rfind(|w| w.0 <= m && m < w.1));
            let in_seg = s.segs.iter().any(|g| g.0 <= m && m <= g.1);
            let running = s.helpers.iter().filter(|h| h.0 <= m && m <= h.1).count();
            let done = s.helpers.iter().filter(|h| h.0 <= m && m > h.1).count();
            let (state, order) = match dated {
                None => ("", f64::INFINITY),
                Some(_) if wait.is_some() => ("waiting", 0.0),
                Some(_) if in_seg || running > 0 => ("working", 1.0),
                Some((_, end)) if end.is_none_or(|e| m <= e) => ("quiet", 2.0),
                Some((_, end)) if end.is_some_and(|e| s.on_record || m - e < ENDED_FOR) => {
                    ("ended", 3.0)
                }
                Some(_) => continue,
            };
            let step = s
                .steps
                .partition_point(|x| x.0 < m + 1e-6)
                .checked_sub(1)
                .and_then(|i| s.steps.get(i))
                .map_or("", |x| x.1.as_str());
            let mut last_owner = 0.0;
            for &o in &s.owner {
                if o <= m {
                    last_owner = o;
                }
            }
            let mine: &[Event] = self.by_session.get(&s.id).map_or(&[], Vec::as_slice);
            let from = mine.partition_point(|e| e.t < m - MARK_WINDOW.max(PASS_WINDOW) - 5.0);
            let recent = mine.get(from..).unwrap_or_default();
            let mut own: Vec<Value> = Vec::new();
            for e in recent.iter().take_while(|e| e.t <= m) {
                if e.result != "passed" && e.t > last_owner && e.t > m - MARK_WINDOW {
                    own.push(json!({ "tag": s.tag, "part": e.part, "result": e.result }));
                    marks.push((
                        e.t,
                        json!({ "tag": s.tag, "part": e.part, "result": e.result }),
                    ));
                }
            }
            // a failure stays on show until he has seen it, however long ago and whatever he said since (U10)
            for f in self.failures.iter().filter(|f| f.session == s.id) {
                let mark = json!({ "tag": s.tag, "part": f.part, "result": "failed" });
                if f.t <= m && !self.seen.contains(&f.id) && !own.contains(&mark) {
                    own.push(mark.clone());
                    marks.push((f.t, mark));
                }
            }
            if state == "working" {
                working += 1.0;
            }
            helpers_total += js::num(running);
            let since = if state == "waiting" {
                wait.map(|w| w.0)
            } else if state == "ended" {
                dated.and_then(|d| d.1)
            } else {
                None
            };
            let json = json!({
                "id": s.id, "tag": s.tag, "state": state, "step": step,
                "wait": wait.map(|w| json!({ "from": w.0, "report": w.2 })),
                "helpersRunning": vec![Value::Null; running],
                "helpersDone": js::num(done), "marks": own, "stopped": false, "since": since,
            });
            match dated {
                Some((start, end)) => rows.push(Row {
                    order,
                    start,
                    end: end.unwrap_or(0.0),
                    json,
                }),
                None => undated.push(json),
            }
        }
        rows.sort_by(|a, b| {
            js::cmp_num(a.order, b.order).then_with(|| {
                if js::feq(a.order, 3.0) {
                    js::cmp_num(b.end, a.end)
                } else {
                    js::cmp_num(a.start, b.start)
                }
            })
        });
        marks.sort_by(|a, b| js::cmp_num(b.0, a.0));
        json!({
            "clock": hm(m), "day": day_name(m),
            "counts": { "working": working, "helpers": helpers_total },
            "sessions": rows.into_iter().map(|r| r.json).chain(undated).collect::<Vec<_>>(),
            "marks": marks.into_iter().map(|x| x.1).collect::<Vec<_>>(),
        })
    }

    fn state_at(&self, m: f64) -> Result<State, String> {
        serde_json::from_value(self.state_json(m))
            .map_err(|e| format!("the state is not readable: {e}"))
    }

    /// The minute of the read that made this data, on the clock's scale, when the data says both times.
    fn read_minute(&self) -> Option<f64> {
        match (self.made_ms, self.base_ms) {
            (Some(made), Some(base)) => Some((made - base) / 60_000.0),
            _ => None,
        }
    }

    /// The state at `m` with each session's starter and the status in force at `m` (R-028, R-092), one rule for Now
    /// and History: from the read on, and while the clock follows the live time, the reader's status now; at a minute
    /// before the read (a replay minute, a past time), the change in force then, from records dated by then, and not
    /// known where none is. The status the read found later is never shown at an earlier minute. With no time for the
    /// read or for minute 0, a minute cannot be placed against the records, and the status is not known. A session the
    /// reader did not list is not known.
    fn state_in_force(&self, m: f64, following: bool) -> Result<State, String> {
        let mut st = self.state_at(m)?;
        let at_read = following || self.read_minute().is_some_and(|r| m >= r);
        if at_read {
            for x in &mut st.sessions {
                x.status = self
                    .facts
                    .get(&x.id)
                    .map_or_else(truth::not_sent, |f| f.status.clone());
            }
        } else if let Some(base) = self.base_ms {
            query::statuses_at(&mut st, &self.history, base + m * 60_000.0);
        } else {
            for x in &mut st.sessions {
                x.status = truth::not_sent();
            }
        }
        for x in &mut st.sessions {
            x.starter = self
                .facts
                .get(&x.id)
                .map_or_else(truth::not_sent, |f| f.starter.clone());
        }
        Ok(st)
    }

    /// What the reader read and when (I3): the hooks, at the time the data was made, with the stale limit worked out
    /// from the read times seen (`reads`). Not known where the data does not say.
    fn readings(&self, reads: &ReadTimes) -> Readings {
        let (limit, limit_reads) = reads.limit();
        let (clock, read_at) = match (self.made_ms, self.base_ms) {
            (Some(made), Some(base)) => {
                let at = (made - base) / 60_000.0;
                (
                    hm(at),
                    Known::recorded(
                        at,
                        Place::Read {
                            source: HOOKS_SOURCE.to_owned(),
                            at_ms: made,
                        },
                    ),
                )
            }
            _ => (String::new(), Known::not_known(Why::NotSent)),
        };
        Readings {
            sources: vec![SourceReading {
                source: HOOKS_SOURCE.to_owned(),
                clock,
                read_at,
                limit,
                limit_reads,
            }],
        }
    }

    /// The ask a waiting session's answer sheet quotes (R-027): the question of its wait in force at `m`, resting on
    /// the session's status (worked out by "asked you"); not known where the data holds no question for that wait.
    fn ask(&self, id: &str, tag: &str, status: &Known<Status>, m: f64) -> Ask {
        let wait = self
            .asks
            .get(id)
            .and_then(|list| list.iter().rfind(|w| w.from <= m && m <= w.to));
        let question = wait.and_then(|w| w.question.clone());
        let statement = match &question {
            Some(q) => Statement::new(q.clone(), vec![status.ground()]),
            None => Statement::new(
                Basis::NotKnown.word(),
                vec![Known::not_known(Why::NoRecord)],
            ),
        };
        Ask {
            id: id.to_owned(),
            tag: tag.to_owned(),
            from: wait.map(|w| w.from),
            question,
            statement,
        }
    }
}

/// What a waiting session asked him, as the answer sheet quotes it (R-027), with the statement it makes.
struct Ask {
    id: String,
    tag: String,
    /// The start of the wait it belongs to (the answer names it), when the data has the wait.
    from: Option<f64>,
    question: Option<String>,
    statement: Statement,
}

impl Ask {
    fn json(&self) -> Value {
        let mut o = Map::new();
        o.insert("tag".into(), json!(self.tag));
        o.insert("id".into(), json!(self.id));
        if let Some(from) = self.from {
            o.insert("from".into(), json!(from));
        }
        if let Some(q) = &self.question {
            o.insert("text".into(), json!(q));
        }
        o.insert("how".into(), json!(self.statement.mark.word()));
        if let Some(r) = record_words(&self.statement.under) {
            o.insert("record".into(), json!(r));
        }
        Value::Object(o)
    }
}

/// The words the header says over what the boxes on show account for: with `shown` of the waiting sessions on the boxes
/// (each box's own word and its note "3 wait inside"), the rest are said as not on show in the same statement, so
/// the number the header gives is the boxes' sum plus the ones it names as not on show and never a silent drop (fp-N6).
fn say_not_on_show(waits: &mut Count, shown: usize) -> usize {
    let off = waits.n().saturating_sub(shown);
    if off > 0 {
        waits.statement.text = format!("{}, {off} not on show", waits.statement.text);
    }
    off
}

/// One count as the page reads it (the module header's `C`).
fn count_json(c: &Count) -> Value {
    let mut o = Map::new();
    o.insert("n".into(), json!(c.n()));
    o.insert("sessions".into(), json!(c.tags()));
    o.insert(
        "ids".into(),
        json!(c.sessions.iter().map(|(id, _)| id).collect::<Vec<_>>()),
    );
    o.insert("text".into(), json!(c.statement.text));
    o.insert("how".into(), json!(c.statement.mark.word()));
    if let Some(r) = record_words(&c.statement.under) {
        o.insert("record".into(), json!(r));
    }
    Value::Object(o)
}

/// The page's records of what he did in place (R-024, C-007), applied to the statuses of the state at `m`, with
/// today's overlay (the step "You answered: ...", the wait and the helpers taken away):
/// - an answer to a session known to wait for him, for the wait in force (or with no wait of the old list to name),
///   ends the wait: its status is not known until the next read says what the session does, since his answer is the
///   last record and nothing read since tells;
/// - a stop he made at or before `m`, on a session not known to be finished or abandoned, makes it quiet, worked out
///   by "just stopped" from that record.
///
/// The counts are made from these statuses, so each drops by one; Undo (`unstop`) removes the record and the next
/// layout gives the status back.
fn apply_page_records(
    st: &mut State,
    answered: &BTreeMap<String, Answer>,
    stopped: &BTreeMap<String, f64>,
    m: f64,
) {
    let is = |x: &SessionState, want: &[Status]| match &x.status {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => want.contains(value),
        Known::NotKnown { .. } => false,
    };
    let answered_now: Vec<String> = st
        .sessions
        .iter()
        .filter(|x| {
            is(x, &[Status::WaitsForYou])
                && answered
                    .get(&x.id)
                    .is_some_and(|a| x.wait.as_ref().is_none_or(|w| js::feq(a.from, w.from)))
        })
        .map(|x| x.id.clone())
        .collect();
    let stopped_now: Vec<String> = st
        .sessions
        .iter()
        .filter(|x| {
            stopped.get(&x.id).is_some_and(|&at| m >= at)
                && !x.stopped
                && !is(x, &[Status::Finished, Status::Abandoned])
        })
        .map(|x| x.id.clone())
        .collect();
    query::overlay(st, answered, stopped, m);
    for x in &mut st.sessions {
        if stopped_now.contains(&x.id) {
            x.status = Known::worked_out(Status::Quiet, Rule::JustStopped);
        } else if answered_now.contains(&x.id) {
            x.status = Known::not_known(Why::NoRecord);
        }
    }
}

impl Data {
    /// Each session's changes of status as the clock keeps them, oldest first (History plays them).
    fn tracks(&self) -> Vec<StatusTrack> {
        self.history
            .iter()
            .map(|(id, changes)| {
                let mut steps: Vec<StatusStep> = changes
                    .iter()
                    .map(|c| StatusStep {
                        from_ms: c.from_ms,
                        status: c.status.clone(),
                    })
                    .collect();
                steps.sort_by(|a, b| js::cmp_num(a.from_ms, b.from_ms));
                StatusTrack {
                    id: id.clone(),
                    steps,
                }
            })
            .collect()
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// What the module keeps between calls

/// The ids of the sessions whose word is "stopped with no report", as the data says it (never worked out here).
fn stopped_no_report(sessions: &[picture::layout::input::Session]) -> Vec<String> {
    sessions
        .iter()
        .filter(|s| {
            matches!(
                &s.said.word,
                Known::Recorded {
                    value: truth::said::Word::StoppedNoReport,
                    ..
                } | Known::WorkedOut {
                    value: truth::said::Word::StoppedNoReport,
                    ..
                }
            )
        })
        .map(|s| s.id.clone())
        .collect()
}

/// The module's state: the page logic, the data, the last picture and the buffers `frame` hands out.
struct Glue {
    page: Page,
    data: Option<Data>,
    mems: BTreeMap<String, Memory>,
    arrows: Arrows,
    pic: Picture,
    top: Vec<f64>,
    strs: Vec<f64>,
    max_w: Option<f64>,
    stage: Stage,
    now_ms: f64,
    layout_version: f64,
    flags: f64,
    /// Live: the replay minute at the page's time zero (`now_ms` 0), so the wall clock's minute is this plus `now_ms`.
    live_offset: Option<f64>,
    /// The (log, offset) of every line pushed since the last read: a line pushed twice counts once.
    pushed_lines: BTreeSet<(String, u64)>,
    /// The page's text measure (`widths`), given once when the page loads; until then the approximate one.
    widths: Option<widths::Widths>,
    /// The read times of every data the page has had: the stale limit rests on them (B12).
    reads: ReadTimes,
    /// The asks of the sessions waiting at the last layout, in the order of the waits count (R-027).
    asks: Vec<Ask>,
    /// The waiting sessions the boxes on show account for and those not on show, at the last layout of the first page.
    waits_split: Option<(usize, usize)>,
    /// What the screens read of the last data (`screen(name, args)`); every fact not known before the first data.
    screens: ScreensInput,
    /// Why the last data could not be read for the screens, when it could not (then `screens` is empty).
    screens_error: Option<String>,
    /// The screen part of the page's address (`screen=away`, `screen=session&s=<id>`), empty on Now: written after the
    /// picture's own part, so the address names the screen and the place (R-093).
    screen_address: String,
}

impl Default for Glue {
    fn default() -> Self {
        Self {
            page: Page::default(),
            data: None,
            mems: BTreeMap::new(),
            arrows: Arrows::default(),
            pic: Picture::default(),
            waits_split: None,
            top: Vec::new(),
            strs: Vec::new(),
            max_w: None,
            stage: Stage { w: 0.0, h: 0.0 },
            now_ms: 0.0,
            layout_version: 0.0,
            flags: 0.0,
            live_offset: None,
            pushed_lines: BTreeSet::new(),
            widths: None,
            reads: ReadTimes::default(),
            asks: Vec::new(),
            screens: ScreensInput::default(),
            screens_error: None,
            screen_address: String::new(),
        }
    }
}

/// The keys the screen part of the address may hold: the screen, and its arguments (session, query, layer) and the
/// place on it (`sy`, the screen's scroll top).
const SCREEN_KEYS: [&str; 5] = ["screen", "s", "q", "layer", "sy"];

/// The screen part of an address (`screen=<name>&s=..&q=..&layer=..&sy=..`) checked: its screen is one the page has,
/// every key is one of [`SCREEN_KEYS`]; Now, or no screen, is the empty part.
fn screen_part(text: &str) -> Result<String, String> {
    let mut screen = None;
    let mut keep = Vec::new();
    for kv in text
        .trim_start_matches(['#', '?'])
        .split('&')
        .filter(|p| !p.is_empty())
    {
        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
        if !SCREEN_KEYS.contains(&k) {
            return Err(format!(
                "input screen: {k:?} is not a key of a screen's address"
            ));
        }
        if k == "screen" {
            screen = Some(
                screens::ScreenName::from_name(v)
                    .ok_or_else(|| format!("input screen: no screen is named {v:?}"))?,
            );
        }
        keep.push(kv.to_owned());
    }
    Ok(match screen {
        None | Some(screens::ScreenName::Now) => String::new(),
        Some(_) => keep.join("&"),
    })
}

thread_local! {
    static GLUE: RefCell<Glue> = RefCell::new(Glue::default());
}

/// The measure the layout uses: the page's table when it gave one, else the approximate measure.
fn measure_of(w: Option<&widths::Widths>) -> &dyn MeasureText {
    match w {
        Some(w) => w,
        None => &ApproxMeasure,
    }
}

fn level_no(l: Level) -> f64 {
    match l {
        Level::All => 0.0,
        Level::Hooks => 1.0,
        Level::Session => 2.0,
        Level::Files => 3.0,
    }
}

fn level_of(x: f64) -> Option<Level> {
    match js::index(x) {
        Some(0) => Some(Level::All),
        Some(1) => Some(Level::Hooks),
        Some(2) => Some(Level::Session),
        Some(3) => Some(Level::Files),
        _ => None,
    }
}

fn result_code(r: Option<CallResult>) -> f64 {
    match r {
        None => 0.0,
        Some(CallResult::Passed) => 1.0,
        Some(CallResult::Refused) => 2.0,
        Some(CallResult::Failed) => 3.0,
        Some(CallResult::Used) => 4.0,
    }
}

/// A string into a number list as its length and its UTF-16 code units.
fn put_str(out: &mut Vec<f64>, s: &str) {
    out.push(js::utf16_len(s));
    out.extend(s.encode_utf16().map(f64::from));
}

fn place(v: &[f64]) -> [f64; 2] {
    [js::num(v.as_ptr().addr()), js::num(v.len())]
}

/// `r.sel` of today's page: the picked file's link counts at level 3 (`__tool.state().links`, C-018).
fn sel_json(s: &SelInfo) -> Value {
    json!({ "id": s.id, "out": s.out, "inn": s.inn, "lines": s.lines, "marked": s.marked, "folded": s.folded,
            "most": s.most })
}

fn bounds_json(b: &Bounds) -> Value {
    json!({ "x0": b.x0, "y0": b.y0, "x1": b.x1, "y1": b.y1 })
}

fn box_json(b: &HitBox) -> Value {
    json!({ "kind": if b.kind == BoxKind::Session { "session" } else { "hook" }, "id": b.id, "tag": b.tag,
            "tags": b.tags, "x0": b.at.x0, "y0": b.at.y0, "x1": b.at.x1, "y1": b.at.y1 })
}

/// The effects of a step as the page must carry them out.
fn effects_json(page: &mut Page, effects: &[Effect], now_ms: f64) -> Value {
    let mut o = Map::new();
    for e in effects {
        match e {
            Effect::Redraw { jump } => {
                o.insert("redraw".into(), json!(true));
                if *jump {
                    o.insert("jump".into(), json!(true));
                }
            }
            Effect::AskPick => {
                o.insert("askPick".into(), json!(true));
            }
            Effect::Hint(t) => {
                o.insert("hint".into(), json!(t));
            }
            Effect::Toast(t) => {
                o.insert("toast".into(), json!(t));
            }
            Effect::PlayFrom(t) => {
                o.insert("playFrom".into(), json!(t));
            }
            Effect::OpenPart(p) => {
                o.insert("openPart".into(), json!(p));
            }
            Effect::OpenAnswer(t) => {
                o.insert("openAnswer".into(), json!(t));
            }
            Effect::AskStop(t) => {
                o.insert("askStop".into(), json!(t));
            }
            Effect::OpenApp(t) => {
                o.insert("openApp".into(), json!(t));
            }
            Effect::Flash(id) => {
                page.flash = Some((id.clone(), now_ms + FLASH_MS));
                o.insert("flash".into(), json!(id));
            }
        }
    }
    Value::Object(o)
}

impl Glue {
    fn data(&self) -> Result<&Data, String> {
        self.data
            .as_ref()
            .ok_or_else(|| "no data yet: call update first".to_owned())
    }

    /// New data. The first one makes the page; a later one keeps the view and the clock and reads the calls again.
    fn update(&mut self, text: &str) -> Result<(), String> {
        let data = parse_data(text)?;
        let rate = if self.data.is_some() {
            self.page.clock.rate
        } else {
            START_SPEED / 60_000.0
        };
        let is_file = |p: &str| part_is_file(data.day.parts.get(p));
        let calls = Calls::ingest(&data.events, &data.day.sessions, data.t0, &is_file, rate);
        if self.data.is_none() {
            self.page = Page {
                clock: Clock::new(data.t0, data.t1, START_SPEED, true, false),
                dirty: true,
                jump: true,
                instant_next: true,
                ..Page::default()
            };
        } else {
            self.page.clock.t0 = data.t0;
            self.page.clock.t1 = data.t1;
            self.page.dirty = true;
        }
        self.page.calls = calls;
        self.page.clock.origin_ms = data.base_ms.unwrap_or(0.0);
        self.page.clock.tracks = data.tracks();
        self.page.sessions.clone_from(&data.day.sessions);
        if let Some(made) = data.made_ms {
            self.reads.add(made);
        }
        self.mems.clear();
        let mut data = data;
        if let Some(old) = &self.data {
            data.seen.clone_from(&old.seen);
        }
        self.pushed_lines.clear();
        self.data = Some(data);
        // the screens read the same text: data they cannot read leaves every screen's fact not known, with the reason
        match serde_json::from_str::<ScreensInput>(text) {
            Ok(s) => {
                self.screens = s;
                self.screens_error = None;
            }
            Err(e) => {
                self.screens = ScreensInput::default();
                self.screens_error =
                    Some(format!("the data could not be read for the screens: {e}"));
            }
        }
        Ok(())
    }

    /// The page's address: the picture's view and opened boxes, then the screen on show and its place when it is not
    /// Now (R-093).
    fn address(&self) -> String {
        let a = self.page.address();
        if self.screen_address.is_empty() {
            a
        } else {
            format!("{a}&{}", self.screen_address)
        }
    }

    /// `screen(name, args)`: what the screen `name` (a screen's name or a picture's number) says on the last data, as
    /// `{"screen", "statements": [...], "head": [...], "error"?}`; the head's statements are the count beside "While
    /// you were away" (`screens::head`).
    fn screen(&self, name: &str, args: &str) -> Result<Value, String> {
        let args: screens::ScreenArgs = if args.trim().is_empty() {
            screens::ScreenArgs::default()
        } else {
            serde_json::from_str(args)
                .map_err(|e| format!("screen: the arguments are not read: {e}"))?
        };
        let (screen, says) = screens::say(name, &self.screens, &args)
            .ok_or_else(|| format!("screen: no screen is named {name:?}"))?;
        let head = screens::head(&self.screens);
        let mut out = json!({
            "screen": screen.name(),
            "statements": statements::screen_value(&says),
            "head": statements::screen_value(screens::Says::statements(&head)),
        });
        if let (Some(e), Some(o)) = (&self.screens_error, out.as_object_mut()) {
            o.insert("error".into(), Value::String(e.clone()));
        }
        Ok(out)
    }

    /// `__tool.set` and the layout test's configuration: the page put into a state, in one call.
    fn set(&mut self, text: &str) -> Result<(), String> {
        self.data()?;
        let c: Value = serde_json::from_str(text).map_err(|e| format!("set: not JSON: {e}"))?;
        if !c.is_object() {
            return Err("set: not an object".to_owned());
        }
        let now_m = self.page.clock.m;
        if let Some(p) = c.get("page").and_then(Value::as_str) {
            let page = match p {
                "history" => PageName::History,
                "now" => PageName::Now,
                other => return Err(format!("set: page {other} is not now or history")),
            };
            self.page.clock.set_page(&mut self.page.view, page, now_m);
        }
        if let Some(h) = c.get("history").and_then(Value::as_bool) {
            self.page.view.page = if h { PageName::History } else { PageName::Now };
        }
        if let Some(l) = c.get("level") {
            let l = l
                .as_f64()
                .and_then(level_of)
                .ok_or("set: level is not 0 to 3")?;
            self.page.view.level = l;
        }
        if let Some(o) = c.get("open").and_then(Value::as_str) {
            let tags: Vec<String> = o
                .split(',')
                .filter(|t| !t.is_empty())
                .map(str::to_owned)
                .collect();
            self.page.view.open = tags.first().cloned().unwrap_or_default();
            if tags.len() > 1 {
                self.page.view.group = tags;
            }
        }
        if let Some(g) = c.get("group") {
            self.page.view.group = g
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default();
        }
        if self.page.view.level != Level::Session {
            self.page.view.group.clear();
        }
        if let Some(s) = c.get("sel").and_then(Value::as_str) {
            s.clone_into(&mut self.page.view.sel);
        }
        if let Some(u) = c.get("unfold").and_then(Value::as_bool) {
            self.page.view.unfold = u;
        }
        if let Some(t) = c.get("now").and_then(Value::as_f64) {
            self.page.clock.m = t;
        } else if let Some(t) = c.get("t") {
            let t0 = self.page.clock.t0;
            let at = t
                .as_f64()
                .or_else(|| {
                    t.as_str()
                        .and_then(|s| picture::logic::calls::parse_t(s, t0))
                })
                .ok_or("set: t is not a minute or hh:mm")?;
            self.page.clock.m = at;
        }
        if let Some(sp) = c.get("speed").and_then(Value::as_f64) {
            self.page.clock.set_speed(sp);
            let rate = self.page.clock.rate;
            self.page.calls.reschedule(rate);
        }
        self.max_w = c.get("maxW").and_then(Value::as_f64);
        let layout_only = self.max_w.is_some();
        if let Some(p) = c.get("paused").and_then(Value::as_bool) {
            self.page.clock.playing = !p;
        } else if layout_only {
            self.page.clock.playing = false;
        }
        self.page.instant_next = c.get("instant").and_then(Value::as_bool).unwrap_or(false)
            || self.page.instant_next
            || layout_only;
        if c.get("instant").and_then(Value::as_bool) == Some(true) {
            // as today's page: an instant set shows the arrows at once, never after a jump's pause
            self.page.hide_until = 0.0;
        }
        if layout_only {
            self.mems.clear();
        }
        self.page.dirty = true;
        self.page.jump = true;
        Ok(())
    }

    /// A configuration that names its own width (`maxW`) is a layout test's, not a page's. The frozen test of the 88
    /// layouts (`migration/checks/layouts.mjs`, the baseline of FM-01.picture) gives draw.js the same three answers
    /// whatever the minute: every session passed `hook:window-ceiling`, every hook has fired, and the open session used
    /// `doc:briefs` 2 minutes ago and `script:lookup` 60 minutes ago. This puts those answers in, so the layouts the
    /// glue draws can be compared with the ones the JavaScript drew. A page never sets `maxW`.
    fn fixture_calls(&self, cfg: &mut Config, m: f64) {
        cfg.hook_pass = self
            .page
            .sessions
            .iter()
            .map(|s| (s.id.clone(), vec!["hook:window-ceiling".to_owned()]))
            .collect();
        if let Some(data) = &self.data {
            cfg.fired = data
                .day
                .parts
                .keys()
                .filter(|k| k.starts_with("hook:"))
                .map(|k| (k.clone(), true))
                .collect();
        }
        cfg.files_of = vec![
            FileUse {
                part: "doc:briefs".to_owned(),
                last: m - 2.0,
            },
            FileUse {
                part: "script:lookup".to_owned(),
                last: m - 60.0,
            },
        ];
    }

    /// The layout of the minute and view on show, then the page's own follow-up (a missing session, a group not drawn).
    fn render(&mut self, stage_w: f64) -> Result<(), String> {
        let m = self.page.clock.m;
        if let Some(d) = self.data.as_mut() {
            // the live clock runs on past the data's last day between reads
            day_names_through(&mut d.day.day_names, m);
        }
        let mut state = self.data()?.state_in_force(m, self.page.clock.follow)?;
        apply_page_records(&mut state, &self.page.answered, &self.page.stopped, m);
        let stopped = stopped_no_report(&self.data()?.day.sessions);
        self.page.set_waiting_and_stopped(&state.sessions, &stopped);
        let mut retry = false;
        loop {
            let mut cfg = self.page.config(stage_w);
            if let Some(mw) = self.max_w {
                cfg.max_w = Some(mw);
                self.fixture_calls(&mut cfg, m);
            }
            let who = if self.page.view.level == Level::Session && self.page.view.group.len() > 1 {
                self.page.view.group.join("+")
            } else if level_no(self.page.view.level) >= 2.0 {
                self.page.view.open.clone()
            } else {
                String::new()
            };
            let key = format!(
                "{:?}|{}|{}|{}",
                self.page.view.page,
                level_no(self.page.view.level),
                who,
                cfg.max_w.unwrap_or(0.0)
            );
            let mut mem = if retry {
                Memory::default()
            } else {
                self.mems.remove(&key).unwrap_or_default()
            };
            let data = self.data()?;
            let ctx = Ctx {
                day: &data.day,
                state: &state,
                cfg: &cfg,
                files: &data.files,
                measure: measure_of(self.widths.as_ref()),
            };
            let readings = data.readings(&self.reads);
            let mut off_show = None;
            let mut pic =
                layout_picture_with(&ctx, &mut mem, &readings).map_err(|e| e.to_string())?;
            if self.page.view.level == Level::All {
                let level = box_level_at(
                    &data.day.sessions,
                    &state.sessions,
                    &data.day.took_over(),
                    &self.page.opened.path,
                    cfg.now,
                );
                let shown = level.boxes.iter().map(waiting_on_box).sum();
                off_show = Some((shown, say_not_on_show(&mut pic.header.counts.waits, shown)));
            }
            if !retry {
                self.mems.insert(key, mem);
            }
            if pic.missing && !retry {
                self.page.after_layout(true, false);
                retry = true;
                continue;
            }
            self.page
                .after_layout(pic.missing, pic.header.group.is_some());
            self.page.set_layers(pic.header.layers.map_or(0, |l| l.of));
            self.page.boxes.clone_from(&pic.boxes);
            // a box in his hand keeps the camera; let go, the camera fits the grown picture (Page::camera)
            let cam = self.page.camera(next_cam(
                self.page.cam.as_ref(),
                &pic.bb,
                self.stage,
                self.page.jump,
                self.page.instant_next,
            ));
            let mut flags = 16.0;
            if moved(self.page.cam.as_ref(), &cam) {
                flags += 1.0;
            }
            if self.page.instant_next {
                flags += 4.0;
            }
            if self.page.jump {
                flags += 8.0;
            }
            self.flags = flags;
            self.page.cam = Some(cam);
            self.page.jump = false;
            self.page.instant_next = false;
            self.page.dirty = false;
            self.layout_version += 1.0;
            let data = self.data()?;
            let asks = pic
                .header
                .counts
                .waits
                .sessions
                .iter()
                .map(|(id, tag)| {
                    let status = state
                        .sessions
                        .iter()
                        .find(|x| x.id == *id)
                        .map_or_else(truth::not_sent, |x| x.status.clone());
                    data.ask(id, tag, &status, m)
                })
                .collect();
            self.asks = asks;
            self.pic = pic;
            self.waits_split = off_show;
            self.strs.clear();
            for s in &self.pic.list.strings {
                put_str(&mut self.strs, s);
            }
            return Ok(());
        }
    }

    /// This frame's arrows and result labels, written into the `top` list:
    /// an arrow is `1, id, colour, width, opacity, tip x, tip y, angle, dot x, dot y, points, x, y, ...`;
    /// a label or count is `2, id, opacity, result (0 none, 1 passed, 2 refused, 3 failed, 4 used), rects,
    /// (x, y, w, h, rx, fill, stroke, stroke width) per rect, has text (0 or 1), text`; a string is its length and its
    /// UTF-16 code units.
    fn encode_top(&mut self, now_ms: f64) {
        self.top.clear();
        let level = self.page.view.level;
        let sch = if level == Level::Files {
            &self.page.calls.sch_file
        } else {
            &self.page.calls.sch_hook
        };
        let flash = self
            .page
            .flash
            .as_ref()
            .filter(|(_, until)| *until > now_ms)
            .map(|(id, until)| (id.as_str(), until - now_ms));
        let text_m = measure_of(self.widths.as_ref());
        let measure = |t: &str, size: f64, weight: f64| tw(text_m, t, size, weight);
        let frame = self.arrows.frame(&ArrowInput {
            m: self.page.clock.m,
            level: match level {
                Level::All => 0,
                Level::Hooks => 1,
                Level::Session => 2,
                Level::Files => 3,
            },
            rate: self.page.clock.rate,
            version: self.page.version,
            schedule: sch,
            anchors: &self.pic.anchors,
            boxes: &self.pic.boxes,
            keep: &self.pic.keep,
            bb: &self.pic.bb,
            flash,
            measure: &measure,
        });
        let out = &mut self.top;
        for a in &frame.arrows {
            out.push(1.0);
            put_str(out, &a.id);
            put_str(out, a.color);
            out.extend([
                a.width, a.opacity, a.tip[0], a.tip[1], a.angle, a.dot[0], a.dot[1],
            ]);
            out.push(js::num(a.points.len()));
            for p in &a.points {
                out.extend(*p);
            }
        }
        for t in &frame.tops {
            out.push(2.0);
            put_str(out, &t.id);
            out.push(t.opacity);
            out.push(result_code(t.result));
            out.push(js::num(t.rects.len()));
            for r in &t.rects {
                out.extend([r.x, r.y, r.w, r.h, r.rx]);
                put_str(out, r.fill);
                put_str(out, r.stroke);
                out.push(r.stroke_width);
            }
            out.push(f64::from(u8::from(t.text.is_some())));
            if let Some(text) = &t.text {
                put_str(out, text);
            }
        }
    }

    fn frame(&mut self, ts: f64, w: f64, h: f64, now_ms: f64) -> Result<Vec<f64>, String> {
        let stage_ok = |x: f64| x.is_finite() && x > 0.0 && x <= STAGE_MAX;
        if !stage_ok(w) || !stage_ok(h) {
            return Err(format!("frame: the stage {w} by {h} is not a size"));
        }
        if !ts.is_finite() || !now_ms.is_finite() {
            return Err("frame: the time is not a number".to_owned());
        }
        self.data()?;
        self.now_ms = now_ms;
        self.stage = Stage { w, h };
        self.flags = 0.0;
        let now_m = self.live_offset.map_or(0.0, |o| o + self.now_ms / 60_000.0);
        let again = self
            .page
            .clock
            .step(ts, now_m, &self.page.calls.hook, self.page.dirty);
        if again {
            self.render(w)?;
        }
        self.encode_top(now_ms);
        if now_ms < self.page.hide_until {
            self.flags += 2.0;
        }
        let cam = self.page.cam.unwrap_or_default();
        let mut out: Vec<f64> = Vec::with_capacity(19);
        for list in [
            &self.pic.list.nodes,
            &self.pic.list.lines,
            &self.pic.list.over,
            &self.top,
        ] {
            out.extend(place(list));
        }
        out.extend([
            self.layout_version,
            self.flags,
            cam.s,
            cam.tx,
            cam.ty,
            cam.w,
            cam.h,
        ]);
        out.extend([
            self.page.clock.m,
            f64::from(u8::from(self.page.clock.playing)),
        ]);
        out.extend(place(&self.strs));
        Ok(out)
    }

    /// One pointer or key event, or one command of the page's buttons, as the page logic takes it.
    fn input(
        &mut self,
        kind: &str,
        x: f64,
        y: f64,
        value: f64,
        text: &str,
    ) -> Result<Value, String> {
        if kind == "widths" {
            // the page's measure of the font, before or after the data: the layouts made with the old measure are dropped
            self.widths = Some(widths::Widths::parse(text)?);
            self.mems.clear();
            self.page.dirty = true;
            return Ok(json!({}));
        }
        self.data()?;
        let now = self.now_ms;
        let m = self.page.clock.m;
        let effects = match kind {
            "set" => {
                self.set(text)?;
                return Ok(json!({ "redraw": true }));
            }
            "wheel" => self.page.on_wheel(
                now,
                value,
                text.contains("ctrl"),
                [x, y],
                text.contains("scroll"),
            ),
            "down" => {
                self.page.on_down([x, y]);
                return Ok(json!({}));
            }
            "move" => {
                self.page.mouse = Some([x, y]);
                return Ok(match self.page.on_move([x, y]) {
                    Some(b) => json!({ "box": { "tags": b.tags, "ids": b.ids, "label": b.label } }),
                    None => json!({}),
                });
            }
            "leave" => {
                self.page.mouse = None;
                return Ok(json!({}));
            }
            "up" => self.page.on_up(now),
            "click" => self.page.on_click(text, value != 0.0, now),
            "key" => {
                let key = match text {
                    "Escape" => Key::Escape,
                    "-" | "Backspace" => Key::Minus,
                    "+" | "=" => Key::Plus,
                    " " => Key::Space,
                    "ArrowRight" => Key::Right,
                    "ArrowLeft" => Key::Left,
                    "ArrowUp" => Key::Up,
                    "ArrowDown" => Key::Down,
                    "n" => Key::NextWait,
                    "p" => Key::PrevWait,
                    "/" => Key::Slash,
                    _ => Key::Other,
                };
                let bits = js::index(value).unwrap_or(0);
                let open = Overlays {
                    sheet_open: bits & 1 != 0,
                    jump_open: bits & 2 != 0,
                    typing: bits & 4 != 0,
                    unkept_pane: bits & 8 != 0,
                };
                match self.page.on_key(key, open, now) {
                    KeyOutcome::Nothing => return Ok(json!({})),
                    KeyOutcome::CloseSheet => return Ok(json!({ "closeSheet": true })),
                    KeyOutcome::CloseJump => return Ok(json!({ "closeJump": true })),
                    KeyOutcome::ClosePane => return Ok(json!({ "closePane": true })),
                    KeyOutcome::OpenJump => return Ok(json!({ "openJump": true })),
                    KeyOutcome::Focus(id) => return Ok(json!({ "focus": id })),
                    KeyOutcome::Steps(e) => e,
                }
            }
            "level" => {
                let l = js::index(value)
                    .and_then(|l| i8::try_from(l).ok())
                    .ok_or("input level: not 0 to 3")?;
                let tags: Vec<String> = text
                    .split(',')
                    .filter(|t| !t.is_empty())
                    .map(str::to_owned)
                    .collect();
                let pick = match tags.as_slice() {
                    [] => Pick::Nobody,
                    [one] => Pick::One(one),
                    _ => Pick::Several(&tags),
                };
                let e = self.page.view.set_level(l, pick, &self.page.sessions, m);
                self.settle(e, now)
            }
            "wider" => self
                .page
                .on_key(Key::Minus, Overlays::default(), now)
                .into_steps(),
            "narrower" => self.page.narrower(now),
            "chevron" => {
                // a box's chevron (I1): `text` is the box's id; a box with nothing started inside says so
                let has_children = self.box_has_children(text)?;
                self.page.on_chevron(text, has_children, now)
            }
            "page" => {
                let page = match text {
                    "history" => PageName::History,
                    "now" => PageName::Now,
                    other => return Err(format!("input page: {other} is not now or history")),
                };
                let e = self.page.clock.set_page(&mut self.page.view, page, m);
                self.settle(e, now)
            }
            "play" => {
                self.page.clock.play_button();
                Vec::new()
            }
            "speed" => {
                if !(value.is_finite() && value > 0.0) {
                    return Err("input speed: not a positive number".to_owned());
                }
                self.page.clock.set_speed(value);
                let rate = self.page.clock.rate;
                self.page.calls.reschedule(rate);
                Vec::new()
            }
            "scrub" => {
                if !value.is_finite() {
                    return Err("input scrub: not a minute".to_owned());
                }
                self.page.clock.scrub(value);
                self.page.dirty = true;
                Vec::new()
            }
            "hold" => {
                self.page.clock.holding = value != 0.0;
                Vec::new()
            }
            "answer" => {
                let a: Value =
                    serde_json::from_str(text).map_err(|e| format!("input answer: {e}"))?;
                self.page.answered.insert(
                    str_of(&a, "id"),
                    Answer {
                        from: num_of(&a, "from"),
                        text: str_of(&a, "text"),
                    },
                );
                self.page.dirty = true;
                Vec::new()
            }
            "stop" => {
                self.page.stopped.insert(text.to_owned(), value);
                self.page.dirty = true;
                Vec::new()
            }
            "live" => {
                if !value.is_finite() {
                    return Err("input live: not a minute".to_owned());
                }
                self.live_offset = Some(value);
                let c = &mut self.page.clock;
                c.live = true;
                c.follow = self.page.view.page == PageName::Now;
                c.set_speed(1.0);
                let rate = c.rate;
                self.page.calls.reschedule(rate);
                self.page.dirty = true;
                return Ok(json!({}));
            }
            "unstop" => {
                self.page.stopped.remove(text);
                self.page.dirty = true;
                Vec::new()
            }
            "aim" => {
                let tags = self.aim_at([x, y]);
                return Ok(json!({ "aim": tags }));
            }
            "air" => {
                let s = if text == "file" {
                    &self.page.calls.sch_file
                } else {
                    &self.page.calls.sch_hook
                };
                return Ok(json!({ "air": s }));
            }
            "push" => {
                let c: Value =
                    serde_json::from_str(text).map_err(|e| format!("input push: {e}"))?;
                let t = num_of(&c, "t");
                if !t.is_finite() {
                    return Err("input push: t is not a minute".to_owned());
                }
                // a line the data already holds, or one pushed before, is the same line (log, byte offset)
                if let (Some(log), Some(off)) = (
                    c.get("log").and_then(Value::as_str),
                    c.get("off").and_then(Value::as_u64),
                ) {
                    let key = (log.to_owned(), off);
                    let held = self.data.as_ref().is_some_and(|d| d.lines.contains(&key));
                    if held || !self.pushed_lines.insert(key) {
                        return Ok(json!({ "same": true }));
                    }
                }
                let result = match str_of(&c, "result").as_str() {
                    "refused" => CallResult::Refused,
                    "failed" => CallResult::Failed,
                    "used" => CallResult::Used,
                    _ => CallResult::Passed,
                };
                self.page.calls.add_call(Call {
                    t,
                    sid: str_of(&c, "sid"),
                    tag: str_of(&c, "tag"),
                    part: str_of(&c, "part"),
                    result,
                });
                let rate = self.page.clock.rate;
                self.page.calls.reschedule(rate);
                return Ok(json!({}));
            }
            "counts" => return Ok(self.counts()),
            "seen" => {
                // he opened the failure panel: what is listed now is seen
                if let Some(d) = self.data.as_mut() {
                    let ids: Vec<String> = d.failures.iter().map(|f| f.id.clone()).collect();
                    d.seen.extend(ids);
                    self.page.dirty = true;
                }
                return Ok(json!({}));
            }
            "statements" => {
                return Ok(
                    json!({ "statements": statements::statements_value(self.statements()) }),
                );
            }
            "focus" => {
                // the page's element for a box took (or lost) the keyboard focus
                self.page.focus = (!text.is_empty()).then(|| text.to_owned());
                return Ok(json!({}));
            }
            "places" => {
                // the settings file's text for the places (restart), or, with no text, the places as they stand
                if text.is_empty() {
                    return Ok(json!({ "places": self.page.places_text() }));
                }
                self.page.load_places(text)?;
                return Ok(json!({ "redraw": true }));
            }
            "address" => {
                // the start state from the address (N13); with no text, the address the page is in
                if text.is_empty() {
                    return Ok(json!({ "address": self.address() }));
                }
                self.page.apply_address(text)?;
                return Ok(json!({ "redraw": true, "address": self.address() }));
            }
            "screen" => {
                // the screen the page shows, as its part of the address (screens.js); empty or screen=now is Now
                self.screen_address = screen_part(text)?;
                return Ok(json!({ "address": self.address() }));
            }
            "jump" => return self.jump_items(text),
            "jumpgo" => {
                let v: Value = serde_json::from_str(text)
                    .map_err(|e| format!("input jumpgo: not an item: {e}"))?;
                let item = JumpItem {
                    k: str_of(&v, "k"),
                    id: str_of(&v, "id"),
                    a: str_of(&v, "a"),
                    b: str_of(&v, "b"),
                    c: str_of(&v, "c"),
                };
                let using = {
                    let d = self.data()?;
                    let rw_has = |sid: &str, part: &str| {
                        d.files
                            .rw
                            .get(sid)
                            .is_some_and(|v| v.iter().any(|(p, _)| p == part))
                    };
                    session_using(
                        &item.id,
                        &self.page.sessions,
                        &self.page.calls,
                        &rw_has,
                        &self.page.view.open,
                        m,
                    )
                };
                let e = jump_go(
                    &mut self.page.view,
                    &item,
                    using.as_deref(),
                    &self.page.sessions,
                    m,
                );
                self.settle(e, now)
            }
            other => return Err(format!("input: unknown kind {other:?}")),
        };
        let mut out = effects_json(&mut self.page, &effects, now);
        if let Some(places) = self.page.take_places() {
            // his boxes' places changed: the page writes them to the settings file under `boxPlaces`
            if let Some(o) = out.as_object_mut() {
                o.insert("places".into(), json!(places));
            }
        }
        Ok(out)
    }

    /// Whether the box `id`, at the level now opened, holds sessions other than its root (the reader's starters and
    /// take-overs decide the boxes). A box not at this level has none.
    fn box_has_children(&self, id: &str) -> Result<bool, String> {
        let data = self.data()?;
        let m = self.page.clock.m;
        let mut state = data.state_in_force(m, self.page.clock.follow)?;
        apply_page_records(&mut state, &self.page.answered, &self.page.stopped, m);
        let level = box_level_with(
            &data.day.sessions,
            &state.sessions,
            &data.day.took_over(),
            &self.page.opened.path,
        );
        Ok(level
            .boxes
            .iter()
            .find(|b| b.id == BoxId(id.to_owned()))
            .is_some_and(|b| b.members.len() > 1))
    }

    /// The tags at a point given in px from the picture's top left (`aim`); none while no picture is on show.
    fn aim_at(&self, p: [f64; 2]) -> Vec<String> {
        self.page.cam.as_ref().map_or_else(Vec::new, |c| {
            let at = [(p[0] - c.tx) / c.s, (p[1] - c.ty) / c.s];
            aim::aim(at, &self.page.boxes)
        })
    }

    /// `jumpItems(q)`: the list the jump box shows for what he typed.
    fn jump_items(&self, q: &str) -> Result<Value, String> {
        let d = self.data()?;
        let parts: Vec<(String, Part, bool)> = d
            .part_order
            .iter()
            .filter_map(|id| {
                d.day
                    .parts
                    .get(id)
                    .map(|p| (id.clone(), p.clone(), part_has_file(Some(p))))
            })
            .collect();
        let items = jump_items(q, &self.page.sessions, &parts, self.page.clock.m);
        Ok(json!({ "items": items }))
    }

    /// The page's reading of a step's effects (a redraw sets the flags; a jump hides the arrows).
    fn settle(&mut self, effects: Vec<Effect>, now_ms: f64) -> Vec<Effect> {
        for e in &effects {
            if let Effect::Redraw { jump } = e {
                self.page.dirty = true;
                if *jump {
                    self.page.jump = true;
                    self.page.hide_until = now_ms + picture::logic::views::HIDE_MS;
                }
            }
        }
        effects
    }

    /// `__tool.counts()`: the header's counts of the last layout (the module header's form), with the asks of the
    /// sessions that wait.
    fn counts(&self) -> Value {
        let c = &self.pic.header.counts;
        let mut waits = count_json(&c.waits);
        if let Some(o) = waits.as_object_mut() {
            if let Some((on, off)) = self.waits_split {
                o.insert("onShow".into(), json!(on));
                o.insert("notOnShow".into(), json!(off));
            }
            o.insert(
                "asks".into(),
                Value::Array(self.asks.iter().map(Ask::json).collect()),
            );
        }
        let mut out = json!({ "working": count_json(&c.working), "waits": waits, "notKnown": count_json(&c.not_known) });
        if let (Some(o), Some(d)) = (out.as_object_mut(), self.data.as_ref()) {
            o.insert("failures".into(), d.unseen_failures(&self.pic.header.fails));
            if let Some(line) = d.scope.as_ref().and_then(ScopeFacts::line) {
                o.insert("scope".into(), json!({ "line": line }));
            }
        }
        out
    }

    /// Every statement of the last layout: the picture's, then the header's counts and the asks (C-090's page half).
    fn statements(&self) -> impl Iterator<Item = &Statement> {
        self.pic
            .list
            .statements()
            .iter()
            .chain(self.pic.header.counts.statements())
            .chain(self.asks.iter().map(|a| &a.statement))
    }

    /// `__tool.state()` (R-030) with what was drawn: the string table, the extent, the header and the boxes.
    fn state(&self) -> Value {
        let h = &self.pic.header;
        let v = &self.page.view;
        let c = &self.page.clock;
        json!({
            "strings": self.pic.list.strings,
            "width": self.pic.bb.x1 - self.pic.bb.x0,
            "bb": bounds_json(&self.pic.bb),
            "header": { "clock": h.clock, "day": h.day, "working": h.working, "helpers": h.helpers,
                "waitingTags": h.waiting_tags, "failHooks": h.fail_hooks, "failTags": h.fail_tags,
                "group": h.group, "rel": h.rel, "fails": h.fails, "focus": h.focus,
                "focusState": h.focus_state, "rails": h.rails, "sel": h.sel.as_ref().map(sel_json),
                "tags": h.tags, "counts": self.counts() },
            "view": { "page": v.page, "level": level_no(v.level), "open": v.open, "group": v.group, "sel": v.sel,
                "unfold": v.unfold, "layer": h.layers.map(|l| json!({ "at": l.at, "of": l.of })) },
            "clock": { "m": c.m, "t0": c.t0, "t1": c.t1, "playing": c.playing, "speed": c.speed, "follow": c.follow },
            "cam": self.page.cam.map(|c| json!({ "s": c.s, "tx": c.tx, "ty": c.ty, "w": c.w, "h": c.h })),
            "boxes": self.pic.boxes.iter().map(box_json).collect::<Vec<_>>(),
            "keep": self.pic.keep.iter().map(bounds_json).collect::<Vec<_>>(),
            "version": self.layout_version,
        })
    }
}

/// The steps of a key's outcome, or none for the outcomes that open or close something on the page.
trait IntoSteps {
    fn into_steps(self) -> Vec<Effect>;
}

impl IntoSteps for KeyOutcome {
    fn into_steps(self) -> Vec<Effect> {
        match self {
            Self::Steps(e) => e,
            _ => Vec::new(),
        }
    }
}

fn with_glue<T>(f: impl FnOnce(&mut Glue) -> Result<T, String>) -> Result<T, JsError> {
    GLUE.with(|g| match g.try_borrow_mut() {
        Ok(mut g) => f(&mut g).map_err(|e| JsError::new(&e)),
        Err(_) => Err(JsError::new(
            "the glue is busy: a call came from inside a call",
        )),
    })
}

// ---------------------------------------------------------------------------------------------------------------------
// The exports

/// The panic message to the console instead of a bare "unreachable" (FM-30.hook).
fn panic_to_console(info: &std::panic::PanicHookInfo<'_>) {
    error(&format!("picture panicked: {info}"));
}

/// Runs when the module is instantiated.
#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(panic_to_console));
}

/// New data (the page's `/data.json` or the replay's), as JSON text: the day, the events and the links between them.
///
/// # Errors
/// A JavaScript error value when the text is not the data the page reads.
#[wasm_bindgen]
pub fn update(data_json: &str) -> Result<(), JsError> {
    with_glue(|g| g.update(data_json))
}

/// One animation frame at `ts` (the page's `requestAnimationFrame` time) on a stage `w` by `h` px, at wall-clock `now_ms`.
/// Returns the numbers the module header lists: the places and lengths (in `f64` values) of the draw lists in Wasm
/// memory, then the layout's version, flags, camera and the replay minute.
///
/// # Errors
/// A JavaScript error value when the frame fails; the page shows it and runs the next frame (R-055).
#[wasm_bindgen]
pub fn frame(ts: f64, w: f64, h: f64, now_ms: f64) -> Result<Vec<f64>, JsError> {
    with_glue(|g| g.frame(ts, w, h, now_ms))
}

/// One pointer or key event or button command: `kind` ("set", "wheel", "down", "move", "leave", "up", "click", "key",
/// "level", "wider", "narrower", "page", "play", "speed", "scrub", "hold", "answer", "stop", "aim", "air", "widths"), its screen point, its number
/// (the wheel's delta, a level, a speed, a minute) and its text (the key, the clicked element's action, or `set`'s
/// JSON). Returns what the page must do outside the picture (a toast, the sheet, a pane) as JSON text.
///
/// # Errors
/// A JavaScript error value for an event the page logic cannot read (FM-30.errors).
#[wasm_bindgen]
pub fn input(kind: &str, x: f64, y: f64, value: f64, text: &str) -> Result<String, JsError> {
    with_glue(|g| g.input(kind, x, y, value, text).map(|v| v.to_string()))
}

/// `__tool.state()` as JSON text (R-030), with the boxes of sessions and hooks as drawn and the draw lists' strings.
///
/// # Errors
/// A JavaScript error value when the state cannot be written.
#[wasm_bindgen]
pub fn state() -> Result<String, JsError> {
    with_glue(|g| Ok(g.state().to_string()))
}

/// `__tool.counts()`: the header's numbers of the last layout, worked out from the boxes' own statuses, as JSON text
/// (the module header gives the form). Read once per layout, never per frame (FM-15).
///
/// # Errors
/// A JavaScript error value when the page is busy.
#[wasm_bindgen]
pub fn counts() -> Result<String, JsError> {
    with_glue(|g| Ok(g.counts().to_string()))
}

/// What a screen says on the last data (R-090, R-093): `name` is a screen's name (`"away"`) or one of the fourteen
/// pictures' numbers (`"04"`); `args` the JSON of `picture::screens::ScreenArgs` (`{"now", "tzMinutes", "layer",
/// "session", "query"}`, any key left out). Returns `{"screen", "statements": [{"says", "how", "quote", "record",
/// "under", ...}], "head": [...], "error"?}` as JSON text; every statement carries its mark.
///
/// # Errors
/// A JavaScript error value for a name no screen has, arguments that are not read, or a busy page.
#[wasm_bindgen]
pub fn screen(name: &str, args: &str) -> Result<String, JsError> {
    with_glue(|g| g.screen(name, args).map(|v| v.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    static NULL: Value = Value::Null;

    /// `v[k1][k2]...` without indexing: a missing key reads as null.
    fn at<'a>(v: &'a Value, keys: &[&str]) -> &'a Value {
        keys.iter().fold(v, |v, k| v.get(*k).unwrap_or(&NULL))
    }

    fn items<'a>(v: &'a Value, keys: &[&str]) -> Result<&'a [Value], String> {
        at(v, keys)
            .as_array()
            .map(Vec::as_slice)
            .ok_or_else(|| format!("{keys:?} is not a list"))
    }

    fn round9() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn read(p: &Path) -> Result<String, String> {
        std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
    }

    /// The replay's data (`window.TOOL_DATA` of data.js) with the measured links and reads, as `update` takes it.
    fn data_text() -> Result<String, String> {
        let js = read(&round9().join("../round8/clickable/shared/data.js"))?;
        let body = js
            .lines()
            .find_map(|l| l.strip_prefix("window.TOOL_DATA = "))
            .ok_or("data.js has no TOOL_DATA line")?
            .trim_end_matches(';');
        let mut d: Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
        let json_of = |f: &str| -> Result<Value, String> {
            serde_json::from_str(&read(&round9().join(f))?).map_err(|e| e.to_string())
        };
        let measured = json!({ "links": json_of("tool/data/links.json")?, "rw": json_of("tool/data/rw.json")? });
        d.as_object_mut()
            .ok_or("TOOL_DATA is not an object")?
            .insert("measured".into(), measured);
        Ok(d.to_string())
    }

    fn glue() -> Result<Glue, String> {
        let mut g = Glue::default();
        g.update(&data_text()?)?;
        Ok(g)
    }

    /// The replay data with events, failures and scope added: a session of the data and a hook part of the data.
    fn data_with(extra: &Value) -> Result<(String, String, String), String> {
        data_with_at(extra, None)
    }

    /// As `data_with`, the session being the first one that runs for longer than `span` minutes (so it is on show
    /// that long after it began), when `span` is given.
    fn data_with_at(extra: &Value, span: Option<f64>) -> Result<(String, String, String), String> {
        let mut d: Value = serde_json::from_str(&data_text()?).map_err(|e| e.to_string())?;
        let long = |s: &&Value| match span {
            None => true,
            Some(n) => num_of(s, "end") - num_of(s, "start") > n,
        };
        let sid = str_of(
            list_of(&d, "sessions")
                .iter()
                .find(long)
                .ok_or("no session")?,
            "id",
        );
        let part = list_of(&d, "parts")
            .iter()
            .map(|p| str_of(p, "id"))
            .find(|p| p.starts_with("hook:"))
            .ok_or("no hook part")?;
        let o = d.as_object_mut().ok_or("not an object")?;
        let fill = |s: &str| s.replace("SID", &sid).replace("PART", &part);
        let extra: Value =
            serde_json::from_str(&fill(&extra.to_string())).map_err(|e| e.to_string())?;
        for (k, v) in extra.as_object().ok_or("extra is not an object")? {
            o.insert(k.clone(), v.clone());
        }
        Ok((d.to_string(), sid, part))
    }

    #[test]
    fn a_hook_line_in_the_snapshot_and_the_stream_counts_once() -> Result<(), String> {
        let call = |log: &str, off: u64| json!({ "t": 215.0, "sid": "SID", "tag": "X", "part": "PART", "result": "passed", "log": log, "off": off });
        let (text, sid, part) = data_with(&json!({ "events": [
            { "t": 100.0, "ms": 1.0, "session": "SID", "part": "PART", "result": "passed", "log": "tier-hook", "off": 40 }
        ] }))?;
        let mut g = Glue::default();
        g.update(&text)?;
        let fix = |c: Value| c.to_string().replace("SID", &sid).replace("PART", &part);
        let before = g.page.calls.hook.len();
        // the same line as the snapshot holds: not added
        g.input("push", 0.0, 0.0, 0.0, &fix(call("tier-hook", 40)))?;
        assert_eq!(
            g.page.calls.hook.len(),
            before,
            "a line of the snapshot is not counted again"
        );
        // a new line is added once, however often the stream says it
        g.input("push", 0.0, 0.0, 0.0, &fix(call("tier-hook", 90)))?;
        g.input("push", 0.0, 0.0, 0.0, &fix(call("tier-hook", 90)))?;
        assert_eq!(g.page.calls.hook.len(), before + 1);
        // another log with the same offset is another line
        g.input("push", 0.0, 0.0, 0.0, &fix(call("other-hook", 90)))?;
        assert_eq!(g.page.calls.hook.len(), before + 2);
        Ok(())
    }

    #[test]
    fn a_failure_stays_past_the_mark_window_until_seen_and_counts_from_the_list()
    -> Result<(), String> {
        let span = MARK_WINDOW + 60.0;
        let first = data_with_at(&json!({}), Some(span))?.1;
        let began = list_of(
            &serde_json::from_str::<Value>(&data_text()?).map_err(|e| e.to_string())?,
            "sessions",
        )
        .iter()
        .find(|s| str_of(s, "id") == first)
        .map_or(0.0, |s| num_of(s, "start"));
        let (t, late) = (began + 1.0, began + 1.0 + MARK_WINDOW + 40.0);
        let (text, sid, _) = data_with_at(
            &json!({ "failures": [
            { "id": "SID|PART|1", "session": "SID", "part": "PART", "kind": "hook", "t": t, "ms": 1.0, "from": ["hook log"] }
        ] }),
            Some(span),
        )?;
        let mut g = Glue::default();
        g.update(&text)?;
        let failed_marks = |g: &Glue| -> Result<usize, String> {
            let d = g.data.as_ref().ok_or("no data")?;
            let state = d.state_json(late);
            Ok(items(&state, &["marks"])?
                .iter()
                .filter(|m| str_of(m, "result") == "failed")
                .count())
        };
        // the data without the failure shows what its own events show at that minute; the failure adds one mark
        let mut plain = Glue::default();
        plain.update(&data_text()?)?;
        let others = failed_marks(&plain)?;
        assert_eq!(
            failed_marks(&g)?,
            others + 1,
            "the failure is still shown after the mark window"
        );
        let counts = g.counts();
        assert_eq!(at(&counts, &["failures", "n"]).as_f64(), Some(1.0));
        assert_eq!(
            at(&counts, &["failures", "items"])
                .get(0)
                .map(|i| str_of(i, "session")),
            Some(sid)
        );
        g.input("seen", 0.0, 0.0, 0.0, "")?;
        assert_eq!(failed_marks(&g)?, others, "seen, it is no longer shown");
        assert_eq!(at(&g.counts(), &["failures", "n"]).as_f64(), Some(0.0));
        // a new read keeps what was seen
        g.update(&text)?;
        assert_eq!(at(&g.counts(), &["failures", "n"]).as_f64(), Some(0.0));
        Ok(())
    }

    #[test]
    fn the_replays_data_with_no_failures_list_lists_the_failures_the_picture_draws()
    -> Result<(), String> {
        // C-010: the red chip of the head reads counts().failures; the replay's data has no list, so its failures are
        // the failed marks the picture draws at the minute on show (UX at 03:29)
        let mut g = glue()?;
        g.input(
            "set",
            0.0,
            0.0,
            0.0,
            r#"{"page":"now","level":0,"t":"03:29","paused":true}"#,
        )?;
        g.frame(1.0, 1870.0, 1000.0, 1000.0)?;
        let drawn = g.pic.header.fails.clone();
        assert!(!drawn.is_empty(), "the replay draws a failure at 03:29");
        let counts = g.counts();
        let items = items(&counts, &["failures", "items"])?;
        let got: Vec<(String, String)> = items
            .iter()
            .map(|i| (str_of(i, "tag"), str_of(i, "part")))
            .collect();
        let mut want = drawn.clone();
        want.dedup();
        assert_eq!(got, want);
        assert!(
            items.iter().all(|i| !str_of(i, "session").is_empty()),
            "each names its session: {items:?}"
        );
        assert_eq!(
            at(&counts, &["failures", "n"]).as_f64(),
            Some(js::num(drawn.len()))
        );
        Ok(())
    }

    #[test]
    fn every_screen_and_picture_through_the_glue_says_its_statements_with_their_marks()
    -> Result<(), String> {
        let g = glue()?;
        let args = r#"{"now": 1765144718452, "tzMinutes": 300}"#;
        let names = screens::ScreenName::ALL
            .iter()
            .map(|s| s.name().to_owned())
            .chain((1..=14).map(|n| format!("{n:02}")));
        for name in names {
            let out = g.screen(&name, args)?;
            let all = items(&out, &["statements"])?;
            assert!(!all.is_empty(), "{name} says nothing");
            for s in all {
                assert!(
                    matches!(field_str(s, "how"), "recorded" | "worked out" | "not known")
                        && !field_str(s, "says").is_empty()
                        && s.get("quote").is_some_and(Value::is_boolean)
                        && s.get("record").is_some(),
                    "{name}: {s}"
                );
            }
            assert!(at(&out, &["screen"]).as_str().is_some(), "{name}");
            assert_eq!(items(&out, &["head"])?.len(), 1, "{name}: the head's count");
        }
        assert!(g.screen("history", "{}").is_err());
        assert!(g.screen("04", "not json").is_err());
        assert_eq!(at(&g.screen("04", "")?, &["screen"]).as_str(), Some("away"));
        Ok(())
    }

    fn field_str<'a>(v: &'a Value, k: &str) -> &'a str {
        v.get(k).and_then(Value::as_str).unwrap_or("")
    }

    #[test]
    fn the_address_names_the_screen_and_its_place_after_the_view() -> Result<(), String> {
        let mut g = glue()?;
        let view = g.page.address();
        let out = g.input("screen", 0.0, 0.0, 0.0, "screen=session&s=a1&sy=240")?;
        assert_eq!(
            at(&out, &["address"]).as_str(),
            Some(format!("{view}&screen=session&s=a1&sy=240").as_str())
        );
        let again = g.input("address", 0.0, 0.0, 0.0, "")?;
        assert_eq!(at(&again, &["address"]), at(&out, &["address"]));
        // back on Now the address is the view's alone
        let now = g.input("screen", 0.0, 0.0, 0.0, "screen=now")?;
        assert_eq!(at(&now, &["address"]).as_str(), Some(view.as_str()));
        assert!(g.input("screen", 0.0, 0.0, 0.0, "screen=nowhere").is_err());
        assert!(
            g.input("screen", 0.0, 0.0, 0.0, "screen=away&level=2")
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn data_the_screens_cannot_read_says_so_and_every_statement_is_not_known() -> Result<(), String>
    {
        let (text, _, _) = data_with(&json!({ "madeMs": "not a time" }))?;
        let mut g = Glue::default();
        g.update(&text)?;
        let out = g.screen("now", "{}")?;
        assert!(at(&out, &["error"]).as_str().is_some(), "{out}");
        for s in items(&out, &["statements"])? {
            assert_eq!(field_str(s, "how"), "not known", "{s}");
        }
        Ok(())
    }

    #[test]
    fn the_scope_line_shows_until_every_project_is_read() -> Result<(), String> {
        let scope = |whole: bool, read: u64| {
            json!({ "scope": { "projectsRead": read, "projects": 80, "filesRead": 300, "files": 7239,
                "whole": whole, "notRead": [] } })
        };
        let (part, _, _) = data_with(&scope(false, 3))?;
        let mut g = Glue::default();
        g.update(&part)?;
        let line = at(&g.counts(), &["scope", "line"])
            .as_str()
            .map(str::to_owned)
            .ok_or("no scope line")?;
        assert!(line.contains("3 of 80 projects"), "{line}");
        let (whole, _, _) = data_with(&scope(true, 80))?;
        g.update(&whole)?;
        assert!(
            g.counts().get("scope").is_none(),
            "no line once the read is whole"
        );
        // data that says nothing of its scope claims nothing
        g.update(&data_text()?)?;
        assert!(g.counts().get("scope").is_none());
        Ok(())
    }

    fn oracle_input() -> Result<Value, String> {
        let p = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../crates/picture/oracle/expected/input.json");
        serde_json::from_str(&read(&p)?).map_err(|e| e.to_string())
    }

    fn same_number(a: &Value, b: &Value) -> bool {
        match (a.as_f64(), b.as_f64()) {
            (Some(x), Some(y)) => js::feq(x, y),
            _ => a == b,
        }
    }

    #[test]
    fn the_state_at_a_minute_is_what_data_js_gives() -> Result<(), String> {
        let g = glue()?;
        let input = oracle_input()?;
        let data = g.data()?;
        for (i, l) in items(&input, &["layouts"])?.iter().enumerate() {
            let m = at(l, &["cfg", "now"]).as_f64().ok_or("no now")?;
            let mine = data.state_json(m);
            let want = at(l, &["state"]);
            for k in ["clock", "day", "marks"] {
                assert_eq!(at(&mine, &[k]), at(want, &[k]), "layout {i}: {k}");
            }
            for k in ["working", "helpers"] {
                assert!(
                    same_number(at(&mine, &["counts", k]), at(want, &["counts", k])),
                    "layout {i}: counts {k}"
                );
            }
            let (a, b) = (items(&mine, &["sessions"])?, items(want, &["sessions"])?);
            assert_eq!(a.len(), b.len(), "layout {i}: session count");
            for (x, y) in a.iter().zip(b) {
                for k in ["id", "tag", "state", "step", "marks"] {
                    assert_eq!(
                        at(x, &[k]),
                        at(y, &[k]),
                        "layout {i}: session {} {k}",
                        at(y, &["id"])
                    );
                }
                assert_eq!(
                    items(x, &["helpersRunning"])?.len(),
                    items(y, &["helpersRunning"])?.len(),
                    "layout {i}: helpers running"
                );
                assert!(
                    same_number(at(x, &["helpersDone"]), at(y, &["helpersDone"])),
                    "layout {i}: helpers done"
                );
                assert_eq!(
                    at(x, &["wait"]).is_null(),
                    at(y, &["wait"]).is_null(),
                    "layout {i}: wait"
                );
                assert!(
                    same_number(at(x, &["since"]), at(y, &["since"])),
                    "layout {i}: since"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn day_names_run_on_past_the_week() {
        assert_eq!(day_name(0.0), "Wed 18 Nov");
        assert_eq!(day_name(6.0 * WK_DAY), "Tue 24 Nov");
        assert_eq!(day_name(13.0 * WK_DAY), "Tue 1 Dec");
        assert_eq!(hm(9423.0), "13:03");
    }

    #[test]
    fn every_layout_of_the_88_draws_through_the_glue_and_fits() -> Result<(), String> {
        let input = oracle_input()?;
        let mut g = glue()?;
        for (i, l) in items(&input, &["layouts"])?.iter().enumerate() {
            let c = at(l, &["cfg"]);
            let set = json!({ "now": at(c, &["now"]), "level": at(c, &["level"]), "open": at(c, &["open"]),
                "group": at(c, &["group"]), "history": at(c, &["history"]), "maxW": at(c, &["maxW"]),
                "sel": at(c, &["sel"]) });
            g.input("set", 0.0, 0.0, 0.0, &set.to_string())?;
            let max_w = at(c, &["maxW"]).as_f64().ok_or("no maxW")?;
            let out = g.frame(0.0, max_w, 1000.0, 0.0)?;
            assert!(
                out.len() >= 19,
                "layout {i}: frame gave {} numbers",
                out.len()
            );
            assert!(!g.pic.missing, "layout {i}: the open session is missing");
            assert!(!g.pic.list.nodes.is_empty(), "layout {i}: no nodes");
            let width = g.pic.bb.x1 - g.pic.bb.x0;
            assert!(
                width <= max_w + 4.0,
                "layout {i}: {width} wider than {max_w}"
            );
            let all = g
                .pic
                .list
                .nodes
                .iter()
                .chain(&g.pic.list.lines)
                .chain(&g.pic.list.over);
            for v in all {
                assert!(v.is_finite(), "layout {i}: a number is not finite");
            }
        }
        Ok(())
    }

    #[test]
    fn a_second_frame_without_a_change_lays_nothing_out_again() -> Result<(), String> {
        let mut g = glue()?;
        let set = json!({ "page": "now", "t": "03:00", "level": 1, "paused": true });
        g.input("set", 0.0, 0.0, 0.0, &set.to_string())?;
        let first = g.frame(1.0, 1900.0, 900.0, 10.0)?;
        let second = g.frame(2.0, 1900.0, 900.0, 30.0)?;
        assert!(
            first.get(9).is_some_and(|f| *f >= 16.0),
            "the first frame lays out"
        );
        assert_eq!(first.get(8), second.get(8), "the version stays");
        assert_eq!(
            second.get(9).map(|f| f.rem_euclid(32.0) >= 16.0),
            Some(false)
        );
        Ok(())
    }

    #[test]
    fn a_wheel_in_then_out_changes_the_view() -> Result<(), String> {
        let mut g = glue()?;
        let set = json!({ "t": "03:29", "level": 0, "paused": true });
        g.input("set", 0.0, 0.0, 0.0, &set.to_string())?;
        g.frame(1.0, 1900.0, 900.0, 1000.0)?;
        g.input("level", 0.0, 0.0, 1.0, "")?;
        g.frame(2.0, 1900.0, 900.0, 2000.0)?;
        assert_eq!(g.page.view.level, Level::Hooks);
        g.input("wheel", 5.0, 5.0, 100.0, "")?;
        g.frame(3.0, 1900.0, 900.0, 3000.0)?;
        assert_eq!(g.page.view.level, Level::All);
        Ok(())
    }

    #[test]
    fn arrows_fly_while_the_replay_plays() -> Result<(), String> {
        let mut g = glue()?;
        let set = json!({ "page": "now", "t": "03:00", "level": 1, "paused": false, "speed": 60 });
        g.input("set", 0.0, 0.0, 0.0, &set.to_string())?;
        let mut most = 0;
        for k in 1..400_u32 {
            let t = f64::from(k) * 16.0;
            g.frame(t, 1900.0, 900.0, t)?;
            most = most.max(g.top.len());
        }
        assert!(most > 0, "no arrow or label was ever written");
        Ok(())
    }

    #[test]
    fn bad_input_is_an_error_not_a_panic() -> Result<(), String> {
        let mut g = glue()?;
        assert!(g.update("{").is_err());
        assert!(g.update("[]").is_err());
        assert!(g.input("set", 0.0, 0.0, 0.0, "{").is_err());
        assert!(g.input("set", 0.0, 0.0, 0.0, "[]").is_err());
        assert!(g.input("level", 0.0, 0.0, -1.0, "").is_err());
        assert!(g.input("level", 0.0, 0.0, f64::NAN, "").is_err());
        assert!(g.input("nonsense", 0.0, 0.0, 0.0, "").is_err());
        assert!(g.input("speed", 0.0, 0.0, 1e308, "").is_ok());
        for (w, h) in [(f64::NAN, 1.0), (-1.0, 100.0), (1e308, 100.0), (100.0, 0.0)] {
            assert!(g.frame(0.0, w, h, 0.0).is_err(), "{w} by {h}");
        }
        let mut empty = Glue::default();
        assert!(empty.frame(0.0, 100.0, 100.0, 0.0).is_err());
        assert!(empty.input("play", 0.0, 0.0, 0.0, "").is_err());
        assert!(empty.state().is_object());
        Ok(())
    }

    #[test]
    fn the_jump_list_the_pushed_calls_and_the_aim_answer() -> Result<(), String> {
        let mut g = glue()?;
        g.input(
            "set",
            0.0,
            0.0,
            0.0,
            &json!({ "t": "03:29", "level": 0, "paused": true }).to_string(),
        )?;
        g.frame(1.0, 1900.0, 900.0, 1000.0)?;
        let listed = g.input("jump", 0.0, 0.0, 0.0, "tier")?;
        let items = at(&listed, &["items"]).as_array().ok_or("no items")?;
        let hook = items
            .iter()
            .find(|i| i.get("c").and_then(Value::as_str) == Some("hook"))
            .ok_or("no hook item")?;
        assert!(items.len() <= 9);
        g.input("jumpgo", 0.0, 0.0, 0.0, &hook.to_string())?;
        assert_eq!(g.page.view.level, Level::Hooks);
        assert!(g.page.flash.is_some(), "the hook he jumped to is ringed");
        let before = g.page.calls.hook.len();
        let call = json!({ "t": 215.0, "sid": "x", "tag": "X", "part": "hook:tier-hook", "result": "refused" });
        g.input("push", 0.0, 0.0, 0.0, &call.to_string())?;
        assert_eq!(g.page.calls.hook.len(), before + 1);
        let sch = g.input("air", 0.0, 0.0, 0.0, "hook")?;
        assert!(at(&sch, &["air", "flights"]).is_array());
        assert!(at(&g.input("aim", 1.0, 1.0, 0.0, "")?, &["aim"]).is_array());
        assert!(g.input("push", 0.0, 0.0, 0.0, "{").is_err());
        assert!(g.input("jumpgo", 0.0, 0.0, 0.0, "[").is_err());
        assert!(g.input("live", 0.0, 0.0, f64::NAN, "").is_err());
        g.input("live", 0.0, 0.0, 8000.0, "")?;
        assert!(g.page.clock.live);
        Ok(())
    }
    #[test]
    fn status_comes_from_the_readers_facts_and_a_gap_stays_a_gap() -> Result<(), String> {
        let mut d: Value = serde_json::from_str(&data_text()?).map_err(|e| e.to_string())?;
        let id = str_of(list_of(&d, "sessions").first().ok_or("no session")?, "id");
        let waits = json!({ "how": "worked out", "value": "waits for you", "rule": "asked you" });
        let quiet = json!({ "how": "worked out", "value": "quiet", "rule": "just stopped" });
        let first_page = json!([{ "id": id, "status": waits,
            "changes": [{ "fromMs": 1_000_000.0 + 60_000.0 * 50.0, "status": quiet },
                        { "fromMs": 1_000_000.0 + 60_000.0 * 80.0, "status": waits }] }]);
        let o = d.as_object_mut().ok_or("not an object")?;
        o.insert("baseMs".into(), json!(1_000_000.0));
        o.insert("madeMs".into(), json!(1_000_000.0 + 60_000.0 * 100.0));
        o.insert("firstPage".into(), first_page);
        let mut g = Glue::default();
        g.update(&d.to_string())?;
        let data = g.data()?;
        let known = |st: &State| -> Vec<(String, bool)> {
            st.sessions
                .iter()
                .map(|x| (x.id.clone(), x.status.is_known()))
                .collect()
        };
        // Now: the one the reader listed has its status; every other session is not known
        let now = data.state_in_force(200.0, false)?;
        assert!(known(&now).iter().all(|(i, k)| *k == (*i == id)));
        assert!(now.sessions.iter().all(|x| !x.starter.is_known()));
        // History: no change by minute 10 is no record, never a word; after 50 it is quiet; after 80 it waits
        let at = |m: f64| -> Result<Vec<Known<Status>>, String> {
            let st = data.state_in_force(m, false)?;
            Ok(st
                .sessions
                .iter()
                .filter(|x| x.id == id)
                .map(|x| x.status.clone())
                .collect())
        };
        assert!(at(10.0)?.iter().all(|s| !s.is_known()));
        assert!(at(60.0)?.iter().all(|s| matches!(
            s,
            Known::WorkedOut {
                value: Status::Quiet,
                ..
            }
        )));
        assert!(at(90.0)?.iter().all(|s| matches!(
            s,
            Known::WorkedOut {
                value: Status::WaitsForYou,
                ..
            }
        )));
        // the clock got the origin and the track; the hooks reading is recorded at the time the data was made
        assert!(js::feq(g.page.clock.origin_ms, 1_000_000.0));
        assert_eq!(g.page.clock.tracks.len(), 1);
        let r = g.data()?.readings(&g.reads);
        assert!(r.sources.iter().all(|s| s.read_at.is_known()));
        Ok(())
    }

    // ---- fp-R9 (PLAN.md step 8.5): a session whose times are not known reaches the page as not known ----------------

    /// The replay's data with C-090's planted H4 added, its times in the form `form` gives them.
    fn planted(form: &Value) -> Result<Data, String> {
        let mut d: Value = serde_json::from_str(&data_text()?).map_err(|e| e.to_string())?;
        let mut h4 = json!({ "id": "e8e8e8e8", "tag": "H4", "name": "planted", "segs": [], "waits": [],
                             "steps": [], "helpers": [], "owner": [] });
        if let (Some(h), Some(f)) = (h4.as_object_mut(), form.as_object()) {
            h.extend(f.clone());
        }
        d.get_mut("sessions")
            .and_then(Value::as_array_mut)
            .ok_or("the data has no sessions")?
            .push(h4);
        parse_data(&d.to_string())
    }

    fn not_known() -> Value {
        json!({ "times": { "how": "not known", "why": { "kind": "no_record" } } })
    }

    /// Minutes before every start, at the replay's start and at its end.
    fn minutes(d: &Data) -> [f64; 3] {
        [d.t0 - 600.0, d.t0, d.t1]
    }

    #[test]
    fn a_session_whose_times_are_not_known_is_on_show_with_no_state_word() -> Result<(), String> {
        // the reader's form, and fp-R8's (a null start stopped the read; a null end gave "quiet")
        for form in [not_known(), json!({ "start": null, "end": null })] {
            let d = planted(&form)?;
            for m in minutes(&d) {
                let st = d.state_json(m);
                let rows = items(&st, &["sessions"])?;
                let Some(row) = rows
                    .iter()
                    .find(|x| x.get("id").and_then(Value::as_str) == Some("e8e8e8e8"))
                else {
                    return Err(format!("{form}: H4 is not on show at {m}"));
                };
                if at(row, &["state"]).as_str() != Some("") || !at(row, &["since"]).is_null() {
                    return Err(format!("{form}: H4 at {m} is {row}"));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn the_planted_session_leaves_every_other_session_as_it_was() -> Result<(), String> {
        let plain = parse_data(&data_text()?)?;
        let d = planted(&not_known())?;
        for m in minutes(&d) {
            let mut st = d.state_json(m);
            if let Some(rows) = st.get_mut("sessions").and_then(Value::as_array_mut) {
                rows.retain(|x| x.get("id").and_then(Value::as_str) != Some("e8e8e8e8"));
            }
            if st != plain.state_json(m) {
                return Err(format!("at {m} the other sessions' state changed"));
            }
        }
        Ok(())
    }

    // ---- fp-K4 (PLAN.md step 9.1): the header's words with their basis, the stale limit, day names, the replay's Now --

    /// Minute 0 of the planted read, in epoch ms.
    const BASE: f64 = 1_000_000.0;
    /// The replay's minute 03:29 (`replayStart` 8640 is 00:00).
    const AT_0329: f64 = 8849.0;
    const UX: &str = "0a5d672e";
    const BR1: &str = "589e137c";
    const BR2: &str = "c599f391";

    fn ms(minute: f64) -> f64 {
        BASE + minute * 60_000.0
    }

    /// The replay's data with a reader's facts planted for three of the sessions on show at 03:29 (HAP and the rest
    /// get none, so they are not known), read at the replay's end: before the read, UX waits for him (asked at 03:28),
    /// BR1 and BR2 work; at the read UX and BR1 are finished. `question` is UX's ask in the `waiting` list (none: the
    /// list's own made-up question stays, marked dummy).
    fn replay_with_facts(question: Option<&str>) -> Result<Value, String> {
        let mut d: Value = serde_json::from_str(&data_text()?).map_err(|e| e.to_string())?;
        let waits = json!({ "how": "worked out", "value": "waits for you", "rule": "asked you" });
        let working = json!({ "how": "worked out", "value": "working", "rule": "in a turn" });
        let finished = json!({ "how": "worked out", "value": "finished", "rule": "said done" });
        let first_page = json!([
            { "id": UX, "status": finished, "changes": [
                { "fromMs": ms(8848.4), "status": waits }, { "fromMs": ms(8855.9), "status": working },
                { "fromMs": ms(9300.6), "status": finished } ] },
            { "id": BR1, "status": finished, "changes": [
                { "fromMs": ms(8817.1), "status": working }, { "fromMs": ms(8962.9), "status": finished } ] },
            { "id": BR2, "status": working, "changes": [ { "fromMs": ms(8845.6), "status": working } ] },
        ]);
        let o = d.as_object_mut().ok_or("not an object")?;
        o.insert("baseMs".into(), json!(BASE));
        o.insert("madeMs".into(), json!(ms(9525.0)));
        o.insert("firstPage".into(), first_page);
        if let Some(q) = question
            && let Some(list) = o.get_mut("waiting").and_then(Value::as_array_mut)
        {
            for w in list
                .iter_mut()
                .filter(|w| w.get("session") == Some(&json!(UX)))
            {
                if let Some(w) = w.as_object_mut() {
                    w.insert("question".into(), json!(q));
                    w.insert("dummy".into(), json!(false));
                }
            }
        }
        Ok(d)
    }

    /// A glue on that data, paused at 03:29 on Now, one frame drawn.
    fn at_0329(question: Option<&str>) -> Result<Glue, String> {
        let mut g = Glue::default();
        g.update(&replay_with_facts(question)?.to_string())?;
        let set =
            json!({ "page": "now", "t": "03:29", "level": 0, "paused": true, "instant": true });
        g.input("set", 0.0, 0.0, 0.0, &set.to_string())?;
        g.frame(1.0, 1870.0, 1000.0, 1000.0)?;
        Ok(g)
    }

    /// The tags a count of `counts()` names.
    fn counted(c: &Value, which: &str) -> Vec<String> {
        at(c, &[which, "sessions"])
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    }

    fn frame_again(g: &mut Glue, ts: f64) -> Result<Value, String> {
        g.frame(ts, 1870.0, 1000.0, ts * 1000.0)?;
        Ok(g.counts())
    }

    #[test]
    fn a_replay_minute_before_the_read_shows_the_status_in_force_then() -> Result<(), String> {
        let g = at_0329(None)?;
        assert!(js::feq(g.page.clock.m, AT_0329));
        let data = g.data()?;
        let word = |st: &State, id: &str| {
            st.sessions
                .iter()
                .find(|x| x.id == id)
                .map(|x| x.status.clone())
        };
        // 03:29 is before the read (the replay's end): UX waits as it did then, never "finished" as the read found later
        let then = data.state_in_force(AT_0329, false)?;
        assert_eq!(
            word(&then, UX),
            Some(Known::worked_out(Status::WaitsForYou, Rule::AskedYou))
        );
        assert_eq!(
            word(&then, BR1),
            Some(Known::worked_out(Status::Working, Rule::InATurn))
        );
        // HAP has no reader's facts: not known
        assert!(
            then.sessions
                .iter()
                .find(|x| x.tag == "HAP")
                .is_some_and(|x| !x.status.is_known())
        );
        // from the read on, and while following the live clock, the status the read found
        let read = data.state_in_force(9525.0, false)?;
        assert_eq!(
            word(&read, UX),
            Some(Known::worked_out(Status::Finished, Rule::SaidDone))
        );
        let live = data.state_in_force(AT_0329, true)?;
        assert_eq!(
            word(&live, UX),
            Some(Known::worked_out(Status::Finished, Rule::SaidDone))
        );
        Ok(())
    }

    #[test]
    fn the_counts_are_the_boxes_statuses_and_an_answer_or_a_stop_drops_them_by_one()
    -> Result<(), String> {
        let mut g = at_0329(None)?;
        let c0 = g.counts();
        // from the planted facts: BR1 and BR2 work, UX waits; HAP and the rest are not known and count in no word
        assert_eq!(counted(&c0, "working"), vec!["BR1", "BR2"]);
        assert_eq!(counted(&c0, "waits"), vec!["UX"]);
        assert!(counted(&c0, "notKnown").contains(&"HAP".to_owned()));
        assert_eq!(at(&c0, &["working", "text"]).as_str(), Some("2 working"));
        assert_eq!(
            at(&c0, &["waits", "text"]).as_str(),
            Some("1 session waits for you")
        );
        assert_eq!(at(&c0, &["waits", "how"]).as_str(), Some("worked out"));
        assert!(
            at(&c0, &["waits", "record"])
                .as_str()
                .is_some_and(|r| r.contains("asked you"))
        );
        // B4 on the replay: the old rule (a stretch running) counts HAP too, whose status is not known; the count the
        // page shows does not, and the path to the waits goes to UX alone
        assert!(js::feq(g.pic.header.working, 3.0));
        let to: Vec<&str> = g.pic.header.waits.iter().map(|w| w.tag.as_str()).collect();
        assert_eq!(to, vec!["UX"]);
        // C-007 a: an answer lowers the waiting count by one
        let answer = json!({ "id": UX, "from": 8848.4, "text": "Go on" });
        g.input("answer", 0.0, 0.0, 0.0, &answer.to_string())?;
        let c1 = frame_again(&mut g, 2.0)?;
        assert!(counted(&c1, "waits").is_empty());
        assert_eq!(
            at(&c1, &["waits", "text"]).as_str(),
            Some("0 sessions wait for you")
        );
        assert!(counted(&c1, "notKnown").contains(&"UX".to_owned()));
        // b: a stop lowers the working count by one; c: Undo puts it back
        g.input("stop", 0.0, 0.0, AT_0329, BR1)?;
        let k1 = frame_again(&mut g, 3.0)?;
        assert_eq!(counted(&k1, "working"), vec!["BR2"]);
        g.input("unstop", 0.0, 0.0, 0.0, BR1)?;
        let k2 = frame_again(&mut g, 4.0)?;
        assert_eq!(counted(&k2, "working"), vec!["BR1", "BR2"]);
        // the same counts reach the page through input, for a page that calls only `input`
        assert_eq!(g.input("counts", 0.0, 0.0, 0.0, "")?, k2);
        Ok(())
    }

    #[test]
    fn the_answer_sheet_quotes_the_ask_with_its_record_and_never_a_made_up_one()
    -> Result<(), String> {
        let g = at_0329(Some("Shall I build the page now?"))?;
        let asks = items(&g.counts(), &["waits", "asks"])?.to_vec();
        let ask = asks.first().ok_or("no ask")?;
        assert_eq!(at(ask, &["tag"]).as_str(), Some("UX"));
        assert_eq!(
            at(ask, &["text"]).as_str(),
            Some("Shall I build the page now?")
        );
        assert_eq!(at(ask, &["how"]).as_str(), Some("worked out"));
        assert!(js::feq(at(ask, &["from"]).as_f64().unwrap_or(0.0), 8848.4));
        assert!(
            at(ask, &["record"])
                .as_str()
                .is_some_and(|r| r.contains("asked you"))
        );
        // the data's own question is made up from the last step (dummy): no text, not known
        let plain = at_0329(None)?;
        let asks = items(&plain.counts(), &["waits", "asks"])?.to_vec();
        let ask = asks.first().ok_or("no ask")?;
        assert!(at(ask, &["text"]).is_null());
        assert_eq!(at(ask, &["how"]).as_str(), Some("not known"));
        Ok(())
    }

    #[test]
    fn every_statement_of_the_page_has_its_mark_and_record_counts_and_asks_included()
    -> Result<(), String> {
        let mut g = at_0329(Some("Shall I build the page now?"))?;
        let listed = g.input("statements", 0.0, 0.0, 0.0, "")?;
        let list = items(&listed, &["statements"])?;
        let texts: Vec<&str> = list
            .iter()
            .filter_map(|s| s.get("text").and_then(Value::as_str))
            .collect();
        for want in [
            "2 working",
            "1 session waits for you",
            "Shall I build the page now?",
        ] {
            assert!(texts.contains(&want), "{want} is not listed");
        }
        for s in list {
            let how = at(s, &["how"]).as_str().unwrap_or_default();
            assert!(
                ["recorded", "worked out", "not known"].contains(&how),
                "{s}"
            );
            assert!(
                at(s, &["record"]).is_string() || how == "not known",
                "no record under {s}"
            );
        }
        // the export gives the same list as the input
        assert_eq!(
            statements::statements_json(g.statements()),
            at(&listed, &["statements"]).to_string()
        );
        Ok(())
    }

    #[test]
    fn the_stale_limit_is_worked_out_from_the_reads_seen() -> Result<(), String> {
        let mut r = ReadTimes::default();
        assert!(!r.limit().0.is_known(), "no read yet: not known");
        r.add(ms(100.0));
        assert!(!r.limit().0.is_known(), "one read: no gap known");
        r.add(ms(100.5));
        r.add(ms(100.5));
        r.add(ms(100.25));
        r.add(ms(101.5));
        let (limit, under) = r.limit();
        // the gaps were 30 s and 60 s; a repeated or older read adds none
        assert_eq!(limit, Known::worked_out(1.0, Rule::CountedFromFacts));
        assert_eq!(under.len(), 2);
        assert!(under.iter().all(|k| k.basis() == Basis::Recorded));
        // through the glue: two data read a minute apart give the hooks reading a limit of one minute
        let mut g = Glue::default();
        let mut d = replay_with_facts(None)?;
        for made in [9524.0, 9525.0] {
            if let Some(o) = d.as_object_mut() {
                o.insert("madeMs".into(), json!(ms(made)));
            }
            g.update(&d.to_string())?;
        }
        let readings = g.data()?.readings(&g.reads);
        let hooks = readings.of(HOOKS_SOURCE).ok_or("no hooks reading")?;
        assert_eq!(hooks.limit_value(), Some(1.0));
        assert_eq!(hooks.stale(9525.0 + 0.5), Some(false));
        assert_eq!(hooks.stale(9525.0 + 1.5), Some(true));
        Ok(())
    }

    #[test]
    fn day_names_cover_every_day_of_the_data_and_of_the_clock() -> Result<(), String> {
        // B10: History of 1 Dec drew "und"; the table held the 7 days from 18 Nov only
        let mut d = replay_with_facts(None)?;
        if let Some(o) = d.as_object_mut() {
            o.insert("replayEnd".into(), json!(13.0 * WK_DAY + 1200.0));
            o.insert("madeMs".into(), json!(ms(13.0 * WK_DAY + 1200.0)));
        }
        let mut g = Glue::default();
        g.update(&d.to_string())?;
        let name = |g: &Glue, m: f64| -> Result<String, String> {
            Ok(picture::layout::text::day_name(&g.data()?.day, m))
        };
        assert_eq!(name(&g, 13.0 * WK_DAY + 100.0)?, "Tue 1 Dec");
        assert_eq!(
            name(&g, 14.0 * WK_DAY + 10.0)?,
            "Wed 2 Dec",
            "the day after"
        );
        // the clock runs on past the data: the table grows with it
        let set = json!({ "now": 40.0 * WK_DAY + 5.0, "paused": true, "instant": true });
        g.input("set", 0.0, 0.0, 0.0, &set.to_string())?;
        g.frame(1.0, 1870.0, 1000.0, 1000.0)?;
        assert_eq!(name(&g, 40.0 * WK_DAY + 5.0)?, "Mon 28 Dec");
        let set = json!({ "now": 44.0 * WK_DAY + 5.0, "paused": true, "instant": true });
        g.input("set", 0.0, 0.0, 0.0, &set.to_string())?;
        g.frame(2.0, 1870.0, 1000.0, 2000.0)?;
        assert_eq!(name(&g, 44.0 * WK_DAY)?, "Fri 1 Jan", "across the year");
        Ok(())
    }
}
