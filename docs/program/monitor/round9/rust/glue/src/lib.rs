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

pub mod planview;
pub mod statements;
pub mod widths;

use std::cell::RefCell;
use std::collections::BTreeMap;

use picture::layout::boxes::{BoxId, box_level_with};
use picture::layout::hits::{Bounds, BoxKind, HitBox};
use picture::layout::input::Part;
use picture::layout::input::{Config, Day, FileFacts, FileUse, Level, Memory, State, Times};
use picture::layout::js;
use picture::layout::parts::{part_has_file, part_is_file};
use picture::layout::text::{ApproxMeasure, MeasureText, tw};
use picture::layout::{
    Ctx, HOOKS_SOURCE, Picture, Readings, SelInfo, SourceReading, layout_picture_with,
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
use serde_json::{Map, Value, json};
use truth::{Known, Place, Starter, Status, Why};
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
/// A session ended this long ago still shows as ended (`ENDED_FOR` of `data.js`).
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
}

/// One session's starter and status now, each with how it is known.
struct SessionFacts {
    starter: Known<Starter>,
    status: Known<Status>,
}

/// How often the data is made again while live: the server's tick (`TICK_MS` of its `live.rs`), in minutes. A hooks
/// reading older than this is stale (I3).
const READ_INTERVAL_MIN: f64 = 0.25;

type PageFacts = (
    BTreeMap<String, SessionFacts>,
    BTreeMap<String, Vec<StatusChange>>,
    Vec<Value>,
);

/// The reader's facts of each session (`firstPage`): its starter and status now, its changes of status, and its
/// take-over. A fact the data does not carry stays absent, so the page says "not known"; one that is there and cannot
/// be read is an error, never a fact made up.
fn first_page_facts(d: &Value) -> Result<PageFacts, String> {
    let mut facts = BTreeMap::new();
    let mut history = BTreeMap::new();
    let mut takes = Vec::new();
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
        if let Some(c) = given("changes") {
            let changes: Vec<StatusChange> = serde_json::from_value(c)
                .map_err(|e| format!("firstPage {id}: changes are not readable: {e}"))?;
            history.insert(id.clone(), changes);
        }
        if let Some(t) = given("takes") {
            takes.push(json!({ "by": id, "from": str_of(&t, "from"), "rule": t.get("rule").cloned().unwrap_or(Value::Null) }));
        }
        facts.insert(id, SessionFacts { starter, status });
    }
    Ok((facts, history, takes))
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
    let (facts, history, take_overs) = first_page_facts(&d)?;
    let day_names: Vec<String> = (0..7).map(|i| day_name(f64::from(i) * WK_DAY)).collect();
    let day: Day = serde_json::from_value(json!({
        "wkDay": WK_DAY,
        "dayNames": day_names,
        "sessions": list_of(&d, "sessions"),
        "parts": parts,
        "away": away,
        "takeOvers": take_overs,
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
    Ok(Data {
        files: file_facts(d.get("measured"))?,
        raw,
        t0: num_of(&d, "replayStart"),
        t1: num_of(&d, "replayEnd"),
        part_order: list_of(&d, "parts")
            .iter()
            .map(|p| str_of(p, "id"))
            .collect(),
        facts,
        history,
        base_ms: d.get("baseMs").and_then(Value::as_f64),
        made_ms: d.get("madeMs").and_then(Value::as_f64),
        day,
        events,
        by_session,
    })
}

impl Data {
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
                Some((_, end)) if end.is_some_and(|e| m - e < ENDED_FOR) => ("ended", 3.0),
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

    /// The state at `m` with each session's starter and status: on Now the reader's status now, on History the status
    /// in force at that time from its changes (R-028). A session the reader did not list is not known.
    fn state_with_facts(&self, m: f64, history: bool) -> Result<State, String> {
        let mut st = self.state_at(m)?;
        if history {
            let at_ms = self.base_ms.map_or(0.0, |b| b + m * 60_000.0);
            query::statuses_at(&mut st, &self.history, at_ms);
        } else {
            for x in &mut st.sessions {
                x.status = self
                    .facts
                    .get(&x.id)
                    .map_or_else(truth::not_sent, |f| f.status.clone());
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

    /// What the reader read and when (I3): the hooks, at the time the data was made. Not known where the data does
    /// not say.
    fn readings(&self) -> Readings {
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
                interval: READ_INTERVAL_MIN,
            }],
        }
    }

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
    /// The page's text measure (`widths`), given once when the page loads; until then the approximate one.
    widths: Option<widths::Widths>,
}

impl Default for Glue {
    fn default() -> Self {
        Self {
            page: Page::default(),
            data: None,
            mems: BTreeMap::new(),
            arrows: Arrows::default(),
            pic: Picture::default(),
            top: Vec::new(),
            strs: Vec::new(),
            max_w: None,
            stage: Stage { w: 0.0, h: 0.0 },
            now_ms: 0.0,
            layout_version: 0.0,
            flags: 0.0,
            live_offset: None,
            widths: None,
        }
    }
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
        self.mems.clear();
        self.data = Some(data);
        Ok(())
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
        let history = self.page.view.page == PageName::History;
        let mut state = self.data()?.state_with_facts(m, history)?;
        query::overlay(&mut state, &self.page.answered, &self.page.stopped, m);
        self.page.set_waiting(&state.sessions);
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
            let readings = data.readings();
            let pic = layout_picture_with(&ctx, &mut mem, &readings).map_err(|e| e.to_string())?;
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
            self.page.boxes.clone_from(&pic.boxes);
            let cam = next_cam(
                self.page.cam.as_ref(),
                &pic.bb,
                self.stage,
                self.page.jump,
                self.page.instant_next,
            );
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
            self.pic = pic;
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
                    return Ok(json!({ "address": self.page.address() }));
                }
                self.page.apply_address(text)?;
                return Ok(json!({ "redraw": true, "address": self.page.address() }));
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
        let history = self.page.view.page == PageName::History;
        let state = data.state_with_facts(self.page.clock.m, history)?;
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
                "tags": h.tags },
            "view": { "page": v.page, "level": level_no(v.level), "open": v.open, "group": v.group, "sel": v.sel,
                "unfold": v.unfold },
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
        let now = data.state_with_facts(200.0, false)?;
        assert!(known(&now).iter().all(|(i, k)| *k == (*i == id)));
        assert!(now.sessions.iter().all(|x| !x.starter.is_known()));
        // History: no change by minute 10 is no record, never a word; after 50 it is quiet; after 80 it waits
        let at = |m: f64| -> Result<Vec<Known<Status>>, String> {
            let st = data.state_with_facts(m, true)?;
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
        let r = g.data()?.readings();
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
}
