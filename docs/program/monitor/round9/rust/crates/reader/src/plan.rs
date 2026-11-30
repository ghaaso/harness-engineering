//! The plan view's reader: a group of session transcripts to the plan structure of the approved second drawing
//! (owner: r58-0039). The JavaScript is the truth: `C:/planview-poc/v2/extract2.mjs` and `structure.mjs`, frozen
//! unchanged in `oracle/plan/` with the fixture they are compared on (`tests/plan.rs`).
//!
//! "The plan" is a session's task list as every `update_plan` call recorded it (items, advance, done, start). A step's
//! work is the tool calls made while that step was in progress, matched by time; calls sent in the same message as a
//! plan change count for the step that change starts. Every field of the drawing's `data.json` but `made` comes from
//! the transcripts; `made` is the `now` given.
//!
//! Known differences from the JavaScript, all on inputs no transcript holds: a line with no time sorts after the timed
//! ones (the JavaScript reads it as 0); a text cut in the middle of a surrogate pair ends in U+FFFD (the JavaScript keeps
//! the lone half); `JSON.stringify` of a send call with no addressee field orders keys by name; a step range wider than
//! `RANGE_MAX` numbers is cut there; a malformed field the JavaScript would stop on is read as empty.

use crate::error::ReadError;
use crate::js;
use regex::Regex;
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// A reworded step is the same step when more than half of its words stay (the drawing's value, not measured).
const RENAME_MIN: f64 = 0.5;
/// A session whose transcript, or a helper's, was written in the last 6 minutes is running.
const LIVE_MS: f64 = 6.0 * 60_000.0;
/// Two times this close count as one start (who started whom).
const NEAR_MS: f64 = 10.0 * 60_000.0;
/// A helper still working this long before its end counts as working into a later step.
const LATE_MS: f64 = 60_000.0;
/// Two step windows overlapping this long run at once.
const PARALLEL_MS: f64 = 1000.0;
/// The most step numbers one written range yields.
const RANGE_MAX: f64 = 10_000.0;

// ---- the result: the drawing's data.json ------------------------------------------------------------------

/// The plans of one group of sessions and how the sessions and their steps link.
#[derive(Debug, Serialize)]
pub struct PlanData {
    /// Who started whom across the group.
    pub structure: GroupStructure,
    /// "Now" of the read, epoch ms.
    pub made: f64,
    /// The group's name.
    pub group: String,
    /// The sessions, in the order given.
    pub sessions: Vec<Session>,
}

/// One session and its plan.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: String,
    pub short: String,
    pub title: String,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<f64>,
    /// Written to in the last six minutes.
    pub live: bool,
    /// The owner's first message, cut to 160 characters.
    pub first_said: String,
    /// Helpers whose starting call is not in the transcripts.
    pub orphan_helpers: usize,
    pub started_all: Vec<StartCall>,
    pub sent: Vec<Sent>,
    pub plan: Plan,
    /// The work after the last plan change.
    pub after_plan: AfterPlan,
    /// The work while no step was in progress.
    pub extras: Extras,
    pub helpers: Vec<HelperBrief>,
    pub tokens: f64,
    /// The owner's messages, the first 60, each cut to 90 characters.
    pub said: Vec<Said>,
    /// The session before it in the group that started it, handed over to it or wrote its brief.
    pub parent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// The structure of its plan, measured.
    #[serde(rename = "struct")]
    pub structure: SessionStructure,
}

/// A `start_session` call.
#[derive(Debug, Serialize)]
pub struct StartCall {
    pub title: Value,
    pub t: f64,
    pub refused: bool,
}

/// A message sent.
#[derive(Debug, Serialize)]
pub struct Sent {
    pub t: f64,
    pub name: String,
    pub to: String,
}

/// The owner's message.
#[derive(Debug, Serialize)]
pub struct Said {
    pub t: f64,
    pub text: String,
}

/// The plan: its lists in order and its steps.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub calls: usize,
    pub versions: Vec<Version>,
    pub last_change: Option<f64>,
    pub steps: Vec<StepOut>,
}

/// One full list (a rewrite of the plan); `items` are step numbers in plan order.
#[derive(Debug, Serialize)]
pub struct Version {
    pub items: Vec<usize>,
    pub t: f64,
    pub scope: Value,
    pub added: usize,
    pub renamed: usize,
    pub dropped: usize,
    pub size: usize,
    pub said: String,
}

/// What happened to a step on the way.
#[derive(Debug, Default, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Flags {
    #[serde(skip_serializing_if = "is_false")]
    pub reopened: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub no_start: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub put_back: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub renamed: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub added_later: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub brought_back: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub out_of_order: bool,
}

/// serde's `skip_serializing_if` passes a reference.
fn is_false(b: &bool) -> bool {
    !*b
}

/// One step with its windows and the work in them. `state`: done, doneOnly (ticked without starting), dropped, now,
/// open (left in progress), next, notReached.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepOut {
    pub n: usize,
    pub text: String,
    pub names: Vec<String>,
    pub ver: usize,
    pub state: &'static str,
    pub flags: Flags,
    pub was_open: bool,
    pub added_at: f64,
    pub spans: Vec<[f64; 2]>,
    pub first_at: Option<f64>,
    pub done_at: Option<f64>,
    pub dropped_at: Option<f64>,
    pub ms: f64,
    pub tokens: StepTokens,
    pub calls: usize,
    pub files: Vec<FileOut>,
    pub commands: Vec<Command>,
    pub reads: usize,
    pub helpers: Vec<Helper>,
    pub events: Vec<Event>,
    pub named_work: Vec<Value>,
    pub sent_to: Vec<String>,
}

/// Tokens in a step's windows.
#[derive(Debug, Serialize)]
pub struct StepTokens {
    pub own: f64,
    pub helpers: f64,
}

/// A file changed.
#[derive(Debug, Clone, Serialize)]
pub struct FileOut {
    pub path: String,
    pub short: String,
    pub how: &'static str,
    pub times: usize,
    /// Of the changes, how many by `Write` and how many by `Edit` (the step up close names each way, C-085).
    pub writes: usize,
    pub edits: usize,
    pub add: usize,
    pub del: usize,
}

/// A shell command.
#[derive(Debug, Clone, Serialize)]
pub struct Command {
    pub t: f64,
    /// What it did, in words: its description, or the start of its command line (the drawing's `workOf`).
    pub text: String,
    /// The command line as it was run (the step up close shows every command, C-085).
    pub line: String,
    pub check: bool,
    pub failed: bool,
}

/// A helper started in a step, with its own work.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Helper {
    pub agent_id: Value,
    pub desc: Value,
    #[serde(rename = "type")]
    pub kind: Value,
    pub model: Value,
    pub t: f64,
    pub refused: bool,
    pub why: String,
    pub finished: bool,
    pub t1: Option<f64>,
    pub tokens: f64,
    pub files: Vec<FileOut>,
    pub commands: Vec<Command>,
    pub reads: usize,
    pub calls: usize,
}

/// A helper, session start, question or page shown.
#[derive(Debug, Serialize)]
pub struct Event {
    pub t: f64,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused: Option<bool>,
}

/// The work after the last plan change.
#[derive(Debug, Serialize)]
pub struct AfterPlan {
    pub helpers: usize,
    pub sessions: usize,
    pub writes: usize,
    pub calls: usize,
    pub last: Option<f64>,
}

/// The work while no step was in progress.
#[derive(Debug, Serialize)]
pub struct Extras {
    pub calls: usize,
    pub first: Option<f64>,
    pub last: Option<f64>,
    pub files: Vec<FileOut>,
    pub commands: Vec<Command>,
    pub events: Vec<Event>,
}

/// A helper, briefly.
#[derive(Debug, Serialize)]
pub struct HelperBrief {
    pub desc: Value,
    pub t: f64,
    pub t1: Option<f64>,
    pub refused: bool,
    pub finished: bool,
}

/// The measured structure of one session's plan (structure.mjs `measureSession`). A part is one rewrite that added
/// steps; a rewrite that only reworded belongs to the part before. `seq` is the order in time (each start, or tick
/// without a start, repeats in a row folded); `returns` counts moves back to a step already started.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStructure {
    pub lists: usize,
    pub parts: Vec<Part>,
    pub step_part: BTreeMap<usize, usize>,
    pub carried: Vec<Carried>,
    pub seq: Vec<SeqEvent>,
    pub edges: Vec<Edge>,
    pub returns: usize,
    pub two_preds: Vec<usize>,
    pub never_touched: Vec<usize>,
    pub parallel: Vec<[usize; 2]>,
    pub shared_files: Vec<SharedFile>,
    pub late_helpers: Vec<LateHelper>,
    pub resumed: Vec<Resumed>,
    pub part_seq: Vec<usize>,
    pub part_edges: Vec<PartEdge>,
    pub part_returns: usize,
    pub two_authors: Vec<usize>,
    pub helpers_of_helpers: usize,
}

/// A part of a plan.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    pub n: usize,
    pub ver: usize,
    pub t: f64,
    pub said: String,
    pub steps: Vec<usize>,
    pub reworded_at: Vec<f64>,
}

/// A step carried into other parts.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Carried {
    pub step: usize,
    pub from: usize,
    pub into: Vec<usize>,
    pub into_unfinished: Vec<usize>,
    pub lists: usize,
}

/// A step started (or ticked) at a time.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct SeqEvent {
    pub t: f64,
    pub n: usize,
    #[serde(skip_serializing_if = "is_false")]
    pub tick: bool,
}

/// From one step worked to the next: `back` to a step already started, `plan` the next in plan order.
#[derive(Debug, Serialize)]
pub struct Edge {
    pub a: usize,
    pub b: usize,
    pub t: f64,
    pub back: bool,
    pub plan: bool,
}

/// A file changed under several steps.
#[derive(Debug, Serialize)]
pub struct SharedFile {
    pub file: String,
    pub steps: Vec<usize>,
}

/// A helper still working while later steps were in progress.
#[derive(Debug, Serialize)]
pub struct LateHelper {
    pub step: usize,
    pub desc: Value,
    pub into: Vec<usize>,
}

/// A helper of one step sent a message from another.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Resumed {
    pub helper_of: usize,
    pub from: usize,
}

/// From one part worked to the next.
#[derive(Debug, Serialize)]
pub struct PartEdge {
    pub a: usize,
    pub b: usize,
    pub back: bool,
}

/// Who started whom in the group (structure.mjs `measureGroup`): a DAG, several parents kept.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupStructure {
    pub nodes: usize,
    pub links: Vec<Link>,
    pub two_parents: Vec<String>,
    pub roots: Vec<String>,
    pub leaving: Vec<Leaving>,
    pub messages: Vec<Message>,
    pub refused_starts: usize,
}

/// One session to a later one.
#[derive(Debug, Serialize)]
pub struct Link {
    pub from: String,
    pub to: String,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<String>>,
}

/// A start leaving the group.
#[derive(Debug, Serialize)]
pub struct Leaving {
    pub from: String,
    pub title: Value,
    pub t: f64,
}

/// A message, with the group's session it went to when known.
#[derive(Debug, Serialize)]
pub struct Message {
    pub from: String,
    pub to: String,
    pub raw: String,
    pub name: String,
    pub t: f64,
}

// ---- patterns ---------------------------------------------------------------------------------------------

/// The patterns of the extractor, compiled once per read.
struct Pats {
    reminder: Regex,
    pasted: Regex,
    ws: Regex,
    check: Regex,
    nums: Regex,
}

fn compile(pattern: &str) -> Result<Regex, ReadError> {
    Regex::new(pattern).map_err(|e| ReadError::Regex {
        pattern: pattern.to_string(),
        message: e.to_string(),
    })
}

/// `isCheck`'s pattern: JavaScript's `.` stops at the four line ends; `\b` and the `i` flag (no `u`) are ASCII.
const CHECK: &str = r"(?-u:\b)(?i-u:run|ran|runs|take|took|re-?run|shoot)(?-u:\b)[^\n\r\x{2028}\x{2029}]*(?-u:\b)(?i-u:tests?|checks?|screenshots?|shots?|frames?)(?-u:\b)|(?-u:\b)(?i-u:verify|lint|smoke|clippy)(?-u:\b)";

impl Pats {
    fn new() -> Result<Self, ReadError> {
        Ok(Self {
            reminder: compile(r"(?s)<system-reminder>.*?</system-reminder>")?,
            pasted: compile(r"<pasted_content[^>]*>")?,
            ws: js::regex(r"\s+", "")?,
            check: compile(CHECK)?,
            nums: js::regex(r"(\d+)\.(\d+)(?:\s*(?:-|to)\s*(\d+)\.(\d+))?", "")?,
        })
    }

    /// `plain`: reminders and pasted-content tags out, whitespace folded, trimmed.
    fn plain(&self, s: &str) -> String {
        let a = self.reminder.replace_all(s, "");
        let b = self.pasted.replace_all(&a, "");
        let c = self.ws.replace_all(&b, " ");
        js::trim(&c).to_string()
    }

    /// `nums`: the step numbers a text names (`2.3`, `2.3 to 2.5`, `step 4` as `4.*`).
    fn nums(&self, s: &str) -> HashSet<String> {
        let mut out = HashSet::new();
        for x in self.nums.captures_iter(s) {
            let g = |k: usize| x.get(k).map_or("", |m| m.as_str());
            if x.get(3).is_some() {
                let from = number(g(2));
                let to = number(g(4));
                let mut k = from;
                while k <= to && k - from < RANGE_MAX {
                    out.insert(format!("{}.{}", g(1), js::num_str(k)));
                    k += 1.0;
                }
            } else {
                out.insert(format!("{}.{}", g(1), g(2)));
            }
        }
        if let Some(w) = step_word_number(s) {
            out.insert(format!("{w}.*"));
        }
        out
    }
}

/// `+s` of a string of digits.
fn number(s: &str) -> f64 {
    s.parse::<f64>().unwrap_or(f64::NAN)
}

/// `s.match(/\bsteps? (\d+)(?![.\d])/i)[1]`: the digits after the first "step " or "steps " (ASCII case, at a word
/// start) whose run of digits is not followed by a dot or a digit. A shorter run never helps: a digit would follow it.
fn step_word_number(s: &str) -> Option<&str> {
    let b = s.as_bytes();
    let word = |c: &u8| c.is_ascii_alphanumeric() || *c == b'_';
    for (i, _) in s.char_indices() {
        if i.checked_sub(1).and_then(|k| b.get(k)).is_some_and(word) {
            continue;
        }
        if !b
            .get(i..i.saturating_add(4))
            .is_some_and(|h| h.eq_ignore_ascii_case(b"step"))
        {
            continue;
        }
        let after = i.saturating_add(4);
        let plural = b.get(after).is_some_and(|c| c.eq_ignore_ascii_case(&b's'));
        let space = if plural {
            after.saturating_add(1)
        } else {
            after
        };
        if b.get(space) != Some(&b' ') {
            continue;
        }
        let d0 = space.saturating_add(1);
        let mut d1 = d0;
        while b.get(d1).is_some_and(u8::is_ascii_digit) {
            d1 = d1.saturating_add(1);
        }
        if d1 > d0 && !b.get(d1).is_some_and(|&c| c == b'.' || c.is_ascii_digit()) {
            return s.get(d0..d1);
        }
    }
    None
}

/// `s.replace(/.*step/i, '')`: from the start of the first line holding "step" (ASCII case) to the end of that line's
/// last "step", taken out.
fn strip_through_step(s: &str) -> String {
    let ends = |c: char| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}');
    let mut start = 0usize;
    loop {
        let rest = s.get(start..).unwrap_or("");
        let line_len = rest.find(ends).unwrap_or(rest.len());
        let line = rest.get(..line_len).unwrap_or("");
        if let Some(at) = line.to_ascii_lowercase().rfind("step") {
            let cut = start.saturating_add(at).saturating_add(4);
            let mut out = s.get(..start).unwrap_or("").to_string();
            out.push_str(s.get(cut..).unwrap_or(""));
            return out;
        }
        if line_len >= rest.len() {
            return s.to_string();
        }
        let sep = rest
            .get(line_len..)
            .and_then(|r| r.chars().next())
            .map_or(1, char::len_utf8);
        start = start.saturating_add(line_len).saturating_add(sep);
    }
}

/// `words`: lower case, every character but `a-z0-9. ` a space, words over three letters, one closing `s` off.
fn words(s: &str) -> HashSet<String> {
    let low: String = s
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == ' ' {
                c
            } else {
                ' '
            }
        })
        .collect();
    low.split(' ')
        .filter(|w| w.len() > 3)
        .map(|w| w.strip_suffix('s').unwrap_or(w).to_string())
        .collect()
}

/// `overlap`: the share of the smaller set of words found in the other.
fn overlap(a: &str, b: &str) -> f64 {
    let wa = words(a);
    let wb = words(b);
    let n = wa.iter().filter(|w| wb.contains(*w)).count();
    js::from_usize(n) / js::from_usize(wa.len().min(wb.len()).max(1))
}

/// `shortPath`: the last two parts of a path, with forward slashes.
fn short_path(p: &str) -> String {
    let s = p.replace('\\', "/");
    let parts: Vec<&str> = s.split('/').collect();
    let from = parts.len().saturating_sub(2);
    parts.get(from..).unwrap_or(&[]).join("/")
}

/// `path.basename` as Node reads it on Windows.
fn basename(p: &str) -> String {
    let sep = |c: char| c == '/' || c == '\\';
    let b = p.as_bytes();
    let s = if b.first().is_some_and(u8::is_ascii_alphabetic) && b.get(1) == Some(&b':') {
        p.get(2..).unwrap_or("")
    } else {
        p
    };
    s.trim_end_matches(sep)
        .rsplit(sep)
        .next()
        .unwrap_or("")
        .to_string()
}

/// `x || ''`.
fn or_empty(v: Option<&Value>) -> Value {
    match v {
        Some(x) if js::truthy(Some(x)) => x.clone(),
        _ => Value::String(String::new()),
    }
}

/// `String(x || '')`.
fn text_or_empty(v: Option<&Value>) -> String {
    if js::truthy(v) {
        js::display(v)
    } else {
        String::new()
    }
}

/// `Number(x)` for an index.
fn js_number(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Null => 0.0,
        Value::String(s) => {
            let t = js::trim(s);
            if t.is_empty() {
                0.0
            } else {
                t.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
        Value::Array(_) | Value::Object(_) => f64::NAN,
    }
}

/// `list[k - 1]` for a JavaScript index value.
fn at_one_based<T: Copy>(list: &[T], k: &Value) -> Option<T> {
    let i = js::to_usize(js_number(k) - 1.0)?;
    list.get(i).copied()
}

/// The order of `Object.keys`: array-index keys by value, then the others as inserted.
fn js_key_order(keys: Vec<String>) -> Vec<String> {
    let index = |k: &str| -> Option<u64> {
        if k.is_empty()
            || (k.len() > 1 && k.starts_with('0'))
            || !k.bytes().all(|c| c.is_ascii_digit())
        {
            return None;
        }
        k.parse::<u64>().ok().filter(|&v| v < 4_294_967_295)
    };
    let mut nums: Vec<(u64, String)> = Vec::new();
    let mut rest = Vec::new();
    for k in keys {
        match index(&k) {
            Some(v) => nums.push((v, k)),
            None => rest.push(k),
        }
    }
    nums.sort_by_key(|(v, _)| *v);
    nums.into_iter().map(|(_, k)| k).chain(rest).collect()
}

/// `if (t)` of a time: neither 0 nor `NaN`.
fn time_truthy(t: f64) -> bool {
    js::num_truthy(t)
}

// ---- one transcript ---------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Call {
    id: String,
    name: String,
    input: Value,
    t: f64,
    msg: String,
    plan: bool,
    after_plan: bool,
}

#[derive(Debug)]
struct ToolRes {
    err: bool,
    text: String,
    r: Value,
}

#[derive(Debug, Clone, Copy)]
struct Usage {
    t: f64,
    n: f64,
}

/// What a transcript holds (`readTranscript`).
#[derive(Debug, Default)]
struct Tr {
    calls: Vec<Call>,
    results: HashMap<String, ToolRes>,
    usage: Vec<Usage>,
    humans: Vec<Said>,
    first: Option<f64>,
    last: Option<f64>,
    title: String,
    model: String,
}

fn io_err(path: &Path, source: std::io::Error) -> ReadError {
    ReadError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// `readLines`: the lines that parse, each truthy.
fn read_lines(f: &Path) -> Result<Vec<Value>, ReadError> {
    let bytes = std::fs::read(f).map_err(|e| io_err(f, e))?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(text
        .split('\n')
        .filter(|l| !l.is_empty())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| js::truthy(Some(v)))
        .collect())
}

/// `tok`: every token of a message's usage.
fn tok(u: &Value) -> f64 {
    [
        "input_tokens",
        "cache_creation_input_tokens",
        "cache_read_input_tokens",
        "output_tokens",
    ]
    .iter()
    .map(|k| js::num(js::get(u, k)))
    .sum()
}

/// The text of a tool result's body.
fn result_text(body: Option<&Value>) -> String {
    match body {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => a
            .iter()
            .map(|x| text_or_empty(js::get(x, "text")))
            .collect::<Vec<_>>()
            .join(" "),
        _ => String::new(),
    }
}

/// The text an owner's message holds, before `plain`.
fn human_text(cont: Option<&Value>) -> String {
    match cont {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => a
            .iter()
            .filter(|c| js::text(js::get(c, "type")) == Some("text"))
            .map(|c| js::display_or_empty(js::get(c, "text")))
            .collect::<Vec<_>>()
            .join(" "),
        _ => String::new(),
    }
}

/// One assistant message: its tokens, model and tool calls.
fn read_assistant(
    tr: &mut Tr,
    m: &Value,
    t: f64,
    usage_at: &mut HashMap<String, usize>,
    seen: &mut HashSet<String>,
) {
    let id = js::get(m, "id");
    if let Some(u) = js::get(m, "usage").filter(|u| js::truthy(Some(u)))
        && js::truthy(id)
    {
        let key = js::display(id);
        let entry = Usage { t, n: tok(u) };
        if let Some(slot) = usage_at.get(&key).and_then(|&k| tr.usage.get_mut(k)) {
            *slot = entry;
        } else {
            usage_at.insert(key, tr.usage.len());
            tr.usage.push(entry);
        }
    }
    if let Some(model) = js::text(js::get(m, "model"))
        && !model.is_empty()
        && !model.contains("synthetic")
    {
        tr.model = model.to_string();
    }
    for c in js::get(m, "content")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if js::text(js::get(c, "type")) != Some("tool_use") {
            continue;
        }
        let cid = js::display(js::get(c, "id"));
        if !seen.insert(cid.clone()) {
            continue;
        }
        let input = js::get(c, "input")
            .filter(|i| js::truthy(Some(i)))
            .cloned()
            .unwrap_or_else(|| Value::Object(Map::new()));
        tr.calls.push(Call {
            id: cid,
            name: js::display(js::get(c, "name")),
            input,
            t,
            msg: js::display(id),
            plan: false,
            after_plan: false,
        });
    }
}

/// One user line: tool results, and the owner's words when it is not a result or a note.
fn read_user(tr: &mut Tr, o: &Value, m: &Value, t: f64, pats: &Pats) {
    let cont = js::get(m, "content");
    for c in cont.and_then(Value::as_array).into_iter().flatten() {
        if js::text(js::get(c, "type")) != Some("tool_result") {
            continue;
        }
        tr.results.insert(
            js::display(js::get(c, "tool_use_id")),
            ToolRes {
                err: js::truthy(js::get(c, "is_error")),
                text: js::slice16(&result_text(js::get(c, "content")), 220),
                r: js::get(o, "toolUseResult").cloned().unwrap_or(Value::Null),
            },
        );
    }
    if js::truthy(js::get(o, "toolUseResult")) || js::truthy(js::get(o, "isMeta")) {
        return;
    }
    let txt = pats.plain(&human_text(cont));
    let tagged = ["Request interrupted", "Tool", "Caveat"]
        .iter()
        .any(|p| txt.starts_with(p) || txt.strip_prefix('[').is_some_and(|r| r.starts_with(p)));
    if !txt.is_empty() && !txt.starts_with('<') && !tagged {
        tr.humans.push(Said { t, text: txt });
    }
}

fn read_transcript(files: &[PathBuf], pats: &Pats) -> Result<Tr, ReadError> {
    let mut tr = Tr::default();
    let mut usage_at: HashMap<String, usize> = HashMap::new();
    let mut seen: HashSet<String> = HashSet::new();
    for f in files {
        for o in read_lines(f)? {
            let ts = js::get(&o, "timestamp");
            let t = if js::truthy(ts) {
                js::text(ts).map_or(f64::NAN, js::parse_time)
            } else {
                f64::NAN
            };
            let kind = js::text(js::get(&o, "type")).unwrap_or("");
            if time_truthy(t) && kind != "custom-title" {
                tr.first = Some(tr.first.map_or(t, |a| a.min(t)));
                tr.last = Some(tr.last.map_or(t, |a| a.max(t)));
            }
            if js::truthy(js::get(&o, "customTitle")) {
                tr.title = js::display(js::get(&o, "customTitle"));
            }
            let Some(m) = js::get(&o, "message").filter(|m| js::truthy(Some(m))) else {
                continue;
            };
            match kind {
                "assistant" => read_assistant(&mut tr, m, t, &mut usage_at, &mut seen),
                "user" => read_user(&mut tr, &o, m, t, pats),
                _ => {}
            }
        }
    }
    // a plan call takes the earliest time of the calls sent in its message, and is applied before them
    let mut by_msg: HashMap<String, f64> = HashMap::new();
    for c in &tr.calls {
        let e = by_msg.entry(c.msg.clone()).or_insert(f64::INFINITY);
        *e = js::min_of([*e, c.t]);
    }
    for c in &mut tr.calls {
        c.plan = c.name.ends_with("update_plan");
        if c.plan {
            c.t = by_msg.get(&c.msg).copied().unwrap_or(c.t);
        }
    }
    tr.calls
        .sort_by(|a, b| js::cmp_num(a.t, b.t).then(b.plan.cmp(&a.plan)));
    Ok(tr)
}

// ---- the work in a list of calls --------------------------------------------------------------------------

/// Files changed, commands, reads (`workOf`).
struct Work {
    files: Vec<FileOut>,
    commands: Vec<Command>,
    reads: usize,
}

fn work_of<'a>(
    calls: impl IntoIterator<Item = &'a Call>,
    results: &HashMap<String, ToolRes>,
    pats: &Pats,
) -> Work {
    let mut files: Vec<FileOut> = Vec::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    let mut commands = Vec::new();
    let mut reads = 0usize;
    for c in calls {
        let res = results.get(&c.id);
        match c.name.as_str() {
            "Write" | "Edit" => {
                if res.is_some_and(|r| r.err) {
                    continue;
                }
                let (path, how, add, del) = file_change(c, res);
                let key = path.to_lowercase();
                let k = if let Some(&k) = at.get(&key) {
                    k
                } else {
                    at.insert(key, files.len());
                    files.push(FileOut {
                        short: short_path(&path),
                        path,
                        how,
                        times: 0,
                        writes: 0,
                        edits: 0,
                        add: 0,
                        del: 0,
                    });
                    files.len().saturating_sub(1)
                };
                if let Some(e) = files.get_mut(k) {
                    e.times = e.times.saturating_add(1);
                    if c.name == "Write" {
                        e.writes = e.writes.saturating_add(1);
                    } else {
                        e.edits = e.edits.saturating_add(1);
                    }
                    e.add = e.add.saturating_add(add);
                    e.del = e.del.saturating_add(del);
                    if how == "edited" && e.how != "created" {
                        e.how = "edited";
                    }
                }
            }
            "Bash" | "PowerShell" => {
                let d = if js::truthy(js::get(&c.input, "description")) {
                    js::display(js::get(&c.input, "description"))
                } else {
                    js::slice16(&text_or_empty(js::get(&c.input, "command")), 70)
                };
                commands.push(Command {
                    t: c.t,
                    check: pats.check.is_match(&d),
                    text: d,
                    line: text_or_empty(js::get(&c.input, "command")),
                    failed: res.is_some_and(|r| r.err),
                });
            }
            "Read" | "Grep" | "Glob" => reads = reads.saturating_add(1),
            _ => {}
        }
    }
    Work {
        files,
        commands,
        reads,
    }
}

/// `fileChange`: the path, how, lines added and taken out.
fn file_change(c: &Call, res: Option<&ToolRes>) -> (String, &'static str, usize, usize) {
    let r = res.map_or(&Value::Null, |x| &x.r);
    let path = if js::truthy(js::get(&c.input, "file_path")) {
        js::display(js::get(&c.input, "file_path"))
    } else {
        text_or_empty(js::get(&c.input, "notebook_path"))
    };
    if c.name == "Write" {
        let how = if js::text(js::get(r, "type")) == Some("update") {
            "rewritten"
        } else {
            "created"
        };
        let add = text_or_empty(js::get(&c.input, "content"))
            .split('\n')
            .count();
        return (path, how, add, 0);
    }
    let (mut add, mut del) = (0usize, 0usize);
    for h in js::get(r, "structuredPatch")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        for l in js::get(h, "lines")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            match l.as_str().and_then(|s| s.chars().next()) {
                Some('+') => add = add.saturating_add(1),
                Some('-') => del = del.saturating_add(1),
                _ => {}
            }
        }
    }
    (path, "edited", add, del)
}

/// A helper's own transcript, read.
#[derive(Debug)]
struct HelperRead {
    finished: bool,
    t1: Option<f64>,
    tokens: f64,
    files: Vec<FileOut>,
    commands: Vec<Command>,
    reads: usize,
    calls: usize,
}

/// The names in a folder, sorted.
fn names_in(dir: &Path) -> Result<Vec<String>, ReadError> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).map_err(|e| io_err(dir, e))? {
        let e = e.map_err(|x| io_err(dir, x))?;
        out.push(e.file_name().to_string_lossy().into_owned());
    }
    out.sort();
    Ok(out)
}

/// `readHelpers`: a session's helper transcripts, keyed by the tool call that started them.
fn read_helpers(
    dir: &Path,
    pats: &Pats,
    into: &mut HashMap<String, HelperRead>,
) -> Result<(), ReadError> {
    for f in names_in(dir)? {
        if !f.ends_with(".meta.json") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(dir.join(&f)) else {
            continue;
        };
        let Ok(meta) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        let tf = dir.join(f.replacen(".meta.json", ".jsonl", 1));
        if !tf.exists() || !js::truthy(js::get(&meta, "toolUseId")) {
            continue;
        }
        let tr = read_transcript(std::slice::from_ref(&tf), pats)?;
        let w = work_of(&tr.calls, &tr.results, pats);
        into.insert(
            js::display(js::get(&meta, "toolUseId")),
            HelperRead {
                finished: js::truthy(js::get(&meta, "finished")),
                t1: tr.last,
                tokens: tr.usage.iter().map(|u| u.n).sum(),
                files: w.files,
                commands: w.commands,
                reads: w.reads,
                calls: tr.calls.len(),
            },
        );
    }
    Ok(())
}

// ---- the plan, change by change ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Pending,
    InProgress,
    Completed,
    Dropped,
}

#[derive(Debug)]
struct Step {
    text: String,
    names: Vec<String>,
    ver: usize,
    added_at: f64,
    starts: Vec<f64>,
    spans: Vec<(f64, Option<f64>)>,
    done_at: Option<f64>,
    dropped_at: Option<f64>,
    status: Status,
    flags: Flags,
    was_open: bool,
}

impl Step {
    fn new(text: String, t: f64, ver: usize) -> Self {
        Self {
            names: vec![text.clone()],
            text,
            ver,
            added_at: t,
            starts: Vec::new(),
            spans: Vec::new(),
            done_at: None,
            dropped_at: None,
            status: Status::Pending,
            flags: Flags::default(),
            was_open: false,
        }
    }

    fn start(&mut self, t: f64) {
        if self.status == Status::InProgress {
            return;
        }
        if self.status == Status::Completed {
            self.flags.reopened = true;
        }
        self.status = Status::InProgress;
        self.starts.push(t);
        self.spans.push((t, None));
        self.done_at = None;
    }

    fn close_span(&mut self, t: f64) {
        if let Some(sp) = self.spans.last_mut()
            && sp.1.is_none()
        {
            sp.1 = Some(t);
        }
    }

    fn done(&mut self, t: f64) {
        if self.status == Status::Completed {
            return;
        }
        if self.status != Status::InProgress && self.starts.is_empty() {
            self.flags.no_start = true;
        }
        self.close_span(t);
        self.status = Status::Completed;
        self.done_at = Some(t);
    }

    fn pend(&mut self, t: f64) {
        if self.status == Status::InProgress {
            self.close_span(t);
            self.flags.put_back = true;
        }
        self.status = Status::Pending;
    }
}

/// The steps in plan order (`order` holds indices into `arena`).
#[derive(Debug, Default)]
struct Steps {
    arena: Vec<Step>,
    order: Vec<usize>,
}

impl Steps {
    fn get(&self, id: usize) -> Option<&Step> {
        self.arena.get(id)
    }
    fn get_mut(&mut self, id: usize) -> Option<&mut Step> {
        self.arena.get_mut(id)
    }
    fn pos(&self, id: usize) -> Option<usize> {
        self.order.iter().position(|&x| x == id)
    }
    fn status(&self, id: usize) -> Option<Status> {
        self.get(id).map(|s| s.status)
    }
    fn insert(&mut self, step: Step, at: usize) -> usize {
        let id = self.arena.len();
        self.arena.push(step);
        self.order.insert(at.min(self.order.len()), id);
        id
    }
}

struct VersionIn {
    items: Vec<usize>,
    t: f64,
    scope: Value,
    added: usize,
    renamed: usize,
    dropped: usize,
    said: String,
}

struct ListChange {
    added: usize,
    renamed: usize,
    dropped: usize,
    next: Vec<usize>,
}

/// Applies one full list (`items`) to the plan: 1 the same text, 2 a rewording, 3 a new step; then the statuses, and
/// the steps the list left out are dropped unless done.
fn apply_list(
    steps: &mut Steps,
    cur: &mut Vec<usize>,
    items: &[Value],
    t: f64,
    ver: usize,
) -> ListChange {
    let content = |it: &Value| js::display(js::get(it, "content"));
    let status = |it: &Value| js::text(js::get(it, "status")).unwrap_or("").to_string();
    let mut used: HashSet<usize> = HashSet::new();
    let mut matched: Vec<Option<usize>> = Vec::with_capacity(items.len());
    for it in items {
        let text = content(it);
        let done_now = status(it) == "completed";
        let in_cur = cur.iter().copied().find(|&id| {
            steps.get(id).is_some_and(|s| {
                !used.contains(&id)
                    && s.text == text
                    && !(s.status == Status::Completed && !done_now)
            })
        });
        let found = in_cur.or_else(|| {
            steps.order.iter().copied().find(|&id| {
                steps.get(id).is_some_and(|s| {
                    !used.contains(&id)
                        && s.text == text
                        && s.status != Status::Completed
                        && s.dropped_at.is_some()
                })
            })
        });
        if let Some(id) = found {
            used.insert(id);
        }
        matched.push(found);
    }
    let mut renamed = 0usize;
    for (k, it) in items.iter().enumerate() {
        if matched.get(k).copied().flatten().is_some() {
            continue;
        }
        let text = content(it);
        let mut best: Option<usize> = None;
        let mut bv = 0.0;
        for &id in cur.iter() {
            let Some(s) = steps.get(id) else { continue };
            if used.contains(&id) || s.status == Status::Completed {
                continue;
            }
            let v = overlap(&s.text, &text);
            if v > bv {
                bv = v;
                best = Some(id);
            }
        }
        if let Some(id) = best
            && bv > RENAME_MIN
            && let Some(s) = steps.get_mut(id)
        {
            used.insert(id);
            s.text.clone_from(&text);
            s.names.push(text);
            s.flags.renamed = true;
            if let Some(slot) = matched.get_mut(k) {
                *slot = Some(id);
            }
            renamed = renamed.saturating_add(1);
        }
    }
    let mut added = 0usize;
    let mut next: Vec<usize> = Vec::with_capacity(items.len());
    for (k, it) in items.iter().enumerate() {
        let id = if let Some(id) = matched.get(k).copied().flatten() {
            id
        } else {
            let at = if let Some(prev) = k.checked_sub(1).and_then(|p| next.get(p)) {
                steps.pos(*prev).map_or(0, |p| p.saturating_add(1))
            } else if let Some(later) = matched.iter().copied().flatten().next() {
                steps.pos(later).unwrap_or(0)
            } else {
                steps.order.len()
            };
            let mut s = Step::new(content(it), t, ver);
            if ver > 0 {
                s.flags.added_later = true;
            }
            added = added.saturating_add(1);
            steps.insert(s, at)
        };
        if let Some(s) = steps.get_mut(id) {
            if s.dropped_at.is_some() {
                s.dropped_at = None;
                s.flags.brought_back = true;
            }
            match status(it).as_str() {
                "in_progress" => s.start(t),
                "completed" => s.done(t),
                _ => s.pend(t),
            }
        }
        next.push(id);
    }
    let mut dropped = 0usize;
    for &id in cur.iter() {
        if next.contains(&id) {
            continue;
        }
        let Some(s) = steps.get_mut(id) else { continue };
        if s.status == Status::Completed {
            continue;
        }
        s.close_span(t);
        s.dropped_at = Some(t);
        s.was_open = s.status == Status::InProgress;
        s.status = Status::Dropped;
        dropped = dropped.saturating_add(1);
    }
    cur.clone_from(&next);
    ListChange {
        added,
        renamed,
        dropped,
        next,
    }
}

/// Applies a short plan call (advance, done, start).
fn apply_moves(steps: &mut Steps, cur: &[usize], i: &Value, t: f64) {
    if js::truthy(js::get(i, "advance")) {
        if let Some(a) = cur
            .iter()
            .copied()
            .find(|&id| steps.status(id) == Some(Status::InProgress))
            && let Some(s) = steps.get_mut(a)
        {
            s.done(t);
        }
        if let Some(n) = cur
            .iter()
            .copied()
            .find(|&id| steps.status(id) == Some(Status::Pending))
            && let Some(s) = steps.get_mut(n)
        {
            s.start(t);
        }
    }
    // `for (const k of i.done || [])`: a string is walked letter by letter
    let done: Vec<Value> = match js::get(i, "done") {
        Some(Value::Array(a)) => a.clone(),
        Some(Value::String(s)) => s.chars().map(|c| Value::String(c.to_string())).collect(),
        _ => Vec::new(),
    };
    for k in &done {
        if let Some(id) = at_one_based(cur, k)
            && let Some(s) = steps.get_mut(id)
        {
            s.done(t);
        }
    }
    if let Some(k) = js::get(i, "start").filter(|v| js::truthy(Some(v)))
        && let Some(id) = at_one_based(cur, k)
        && let Some(s) = steps.get_mut(id)
    {
        s.start(t);
    }
}

/// The step in progress most recently started (a tie goes to the later in the list).
fn step_at(steps: &Steps, cur: &[usize]) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for &id in cur {
        let Some(s) = steps.get(id) else { continue };
        if s.status != Status::InProgress {
            continue;
        }
        let last = s.starts.last().copied().unwrap_or(f64::NAN);
        if best.is_none_or(|(_, b)| last >= b) {
            best = Some((id, last));
        }
    }
    best.map(|(id, _)| id)
}

/// The context `helperOf` and `eventOf` read.
struct Ctx<'a> {
    results: &'a HashMap<String, ToolRes>,
    helpers: &'a HashMap<String, HelperRead>,
    pats: &'a Pats,
}

impl Ctx<'_> {
    fn err(&self, c: &Call) -> bool {
        self.results.get(&c.id).is_some_and(|r| r.err)
    }

    fn helper_of(&self, c: &Call) -> Helper {
        let res = self.results.get(&c.id);
        let h = self.helpers.get(&c.id);
        let agent = res.and_then(|r| js::get(&r.r, "agentId"));
        let refused = res.is_some_and(|r| r.err) || (h.is_none() && !js::truthy(agent));
        let why = if refused {
            let t = res.map_or("", |r| r.text.as_str());
            js::slice16(&self.pats.ws.replace_all(t, " "), 110)
        } else {
            String::new()
        };
        let kind = js::get(&c.input, "subagent_type");
        Helper {
            agent_id: or_empty(agent),
            desc: or_empty(js::get(&c.input, "description")),
            kind: if js::truthy(kind) {
                or_empty(kind)
            } else {
                Value::String("general-purpose".to_string())
            },
            model: or_empty(js::get(&c.input, "model")),
            t: c.t,
            refused,
            why,
            finished: h.is_some_and(|x| x.finished),
            t1: h.and_then(|x| x.t1),
            tokens: h.map_or(0.0, |x| x.tokens),
            files: h.map(|x| x.files.clone()).unwrap_or_default(),
            commands: h.map(|x| x.commands.clone()).unwrap_or_default(),
            reads: h.map_or(0, |x| x.reads),
            calls: h.map_or(0, |x| x.calls),
        }
    }

    fn event_of(&self, c: &Call) -> Option<Event> {
        let i = &c.input;
        let ev = |kind, text, refused| {
            Some(Event {
                t: c.t,
                kind,
                text,
                refused,
            })
        };
        if c.name == "Agent" {
            return ev("helper", None, None);
        }
        if c.name.ends_with("start_session") {
            return ev(
                "session",
                Some(or_empty(js::get(i, "title"))),
                Some(self.err(c)),
            );
        }
        if c.name == "AskUserQuestion" {
            let q = js::get(i, "questions")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .and_then(|q| js::get(q, "question"));
            return ev(
                "ask",
                Some(Value::String(js::slice16(&text_or_empty(q), 100))),
                None,
            );
        }
        if c.name == "Artifact" || c.name == "SendUserFile" {
            let first_file = js::get(i, "files")
                .and_then(Value::as_array)
                .and_then(|a| a.first());
            let p = [js::get(i, "file_path"), js::get(i, "path"), first_file]
                .into_iter()
                .find(|v| js::truthy(*v))
                .flatten();
            return ev(
                "show",
                Some(Value::String(short_path(&text_or_empty(p)))),
                None,
            );
        }
        None
    }
}

fn is_skipped_tool(name: &str) -> bool {
    ["wrap_up", "ToolSearch", "get_usage", "mark_chapter"]
        .iter()
        .any(|x| name.contains(x))
}

fn is_send(name: &str) -> bool {
    name.ends_with("send_message") || name.ends_with("SendMessage")
}

/// The modified time of a file or folder, epoch ms.
fn mtime_ms(p: &Path) -> Result<f64, ReadError> {
    let m = std::fs::metadata(p).map_err(|e| io_err(p, e))?;
    let t = m.modified().map_err(|e| io_err(p, e))?;
    Ok(t.duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0))
}

/// Everything about one session the group step needs, beyond its output.
struct Built {
    out: Session,
    first_said_full: String,
    first_said: String,
    started: Vec<String>,
    written: Vec<String>,
}

/// The plan walked call by call: steps, lists, which step each call counts for.
struct Walk {
    steps: Steps,
    versions: Vec<VersionIn>,
    plan_calls: usize,
    last_plan_t: Option<f64>,
    attributed: HashMap<usize, Vec<usize>>,
    extras: Vec<usize>,
}

fn walk_plan(tr: &Tr, calls: &mut [Call]) -> Walk {
    let mut w = Walk {
        steps: Steps::default(),
        versions: Vec::new(),
        plan_calls: 0,
        last_plan_t: None,
        attributed: HashMap::new(),
        extras: Vec::new(),
    };
    let mut cur: Vec<usize> = Vec::new();
    for (ci, c) in calls.iter_mut().enumerate() {
        if c.plan {
            if tr.results.get(&c.id).is_some_and(|r| r.err) {
                continue;
            }
            w.plan_calls = w.plan_calls.saturating_add(1);
            w.last_plan_t = Some(c.t);
            let i = &c.input;
            if let Some(items) = js::get(i, "items").and_then(Value::as_array) {
                let ver = w.versions.len();
                let human = tr.humans.iter().rfind(|h| h.t <= c.t);
                let prev_t = w.versions.last().map_or(0.0, |v| v.t);
                let ch = apply_list(&mut w.steps, &mut cur, items, c.t, ver);
                let said = match human {
                    Some(h) if h.t > prev_t => js::slice16(&h.text, 90),
                    _ => String::new(),
                };
                w.versions.push(VersionIn {
                    items: ch.next,
                    t: c.t,
                    scope: or_empty(js::get(i, "scope")),
                    added: ch.added,
                    renamed: ch.renamed,
                    dropped: ch.dropped,
                    said,
                });
            } else {
                apply_moves(&mut w.steps, &cur, i, c.t);
            }
            continue;
        }
        if is_skipped_tool(&c.name) {
            continue;
        }
        match step_at(&w.steps, &cur) {
            Some(s) => w.attributed.entry(s).or_default().push(ci),
            None => w.extras.push(ci),
        }
        c.after_plan = true;
    }
    w
}

/// What a step's output is read from, beyond the step.
struct StepCtx<'a> {
    tr: &'a Tr,
    ctx: &'a Ctx<'a>,
    all_helpers: &'a [Helper],
    live: bool,
}

/// A step's output: its windows closed at the session's end, the work in them, its state.
fn step_out(idx: usize, s: &Step, mine: &[&Call], sc: &StepCtx<'_>) -> StepOut {
    let (tr, ctx) = (sc.tr, sc.ctx);
    let w = work_of(mine.iter().copied(), &tr.results, ctx.pats);
    let helpers: Vec<Helper> = mine
        .iter()
        .filter(|c| c.name == "Agent")
        .map(|c| ctx.helper_of(c))
        .collect();
    let events: Vec<Event> = mine.iter().filter_map(|c| ctx.event_of(c)).collect();
    let spans: Vec<[f64; 2]> = s
        .spans
        .iter()
        .map(|&(a, b)| [a, b.or(tr.last).unwrap_or(f64::NAN)])
        .collect();
    let own: f64 = tr
        .usage
        .iter()
        .filter(|u| spans.iter().any(|&[a, b]| u.t >= a && u.t <= b))
        .map(|u| u.n)
        .sum();
    let state = match s.status {
        Status::Completed if s.flags.no_start => "doneOnly",
        Status::Completed => "done",
        Status::Dropped => "dropped",
        Status::InProgress if sc.live => "now",
        Status::InProgress => "open",
        Status::Pending if sc.live => "next",
        Status::Pending => "notReached",
    };
    let my_nums = ctx.pats.nums(&s.text);
    let named_work =
        if matches!(state, "notReached" | "next" | "dropped" | "open") && !my_nums.is_empty() {
            sc.all_helpers
                .iter()
                .filter(|h| {
                    let theirs = ctx.pats.nums(&format!(
                        "step {}",
                        strip_through_step(&js::display(Some(&h.desc)))
                    ));
                    !h.refused
                        && theirs.iter().any(|n| {
                            let head = n.split('.').next().unwrap_or("");
                            my_nums.contains(n) || my_nums.contains(&format!("{head}.*"))
                        })
                })
                .map(|h| h.desc.clone())
                .collect()
        } else {
            Vec::new()
        };
    StepOut {
        n: idx.saturating_add(1),
        text: s.text.clone(),
        names: s.names.clone(),
        ver: s.ver,
        state,
        flags: s.flags.clone(),
        was_open: s.was_open,
        added_at: s.added_at,
        first_at: s.starts.first().copied().or(s.done_at),
        done_at: s.done_at,
        dropped_at: s.dropped_at,
        ms: spans.iter().map(|[x, y]| y - x).sum(),
        tokens: StepTokens {
            own,
            helpers: helpers.iter().map(|h| h.tokens).sum(),
        },
        calls: mine.len(),
        files: w.files,
        commands: w.commands,
        reads: w.reads,
        helpers,
        events,
        named_work,
        sent_to: mine
            .iter()
            .filter(|c| c.name == "SendMessage")
            .map(|c| text_or_empty(js::get(&c.input, "to")))
            .collect(),
        spans,
    }
}

/// `sent`: a send call's addressee, or the start of its input as JSON.
fn sent_of(c: &Call) -> Sent {
    let i = &c.input;
    let named = ["session_id", "sessionId", "to", "target"]
        .iter()
        .map(|k| js::get(i, k))
        .find(|v| js::truthy(*v))
        .flatten();
    let to = match named {
        Some(v) => js::display(Some(v)),
        None => js::slice16(&serde_json::to_string(i).unwrap_or_default(), 80),
    };
    Sent {
        t: c.t,
        name: c.name.clone(),
        to,
    }
}

/// `buildSession`.
fn build_session(
    root: &Path,
    all: &[String],
    ids: &[&str],
    now: f64,
    pats: &Pats,
) -> Result<Built, ReadError> {
    let file_of = |id: &str| -> Result<String, ReadError> {
        all.iter()
            .find(|x| x.starts_with(id) && x.ends_with(".jsonl"))
            .cloned()
            .ok_or_else(|| {
                io_err(
                    &root.join(id),
                    std::io::Error::new(std::io::ErrorKind::NotFound, "no transcript"),
                )
            })
    };
    let names: Vec<String> = ids.iter().map(|i| file_of(i)).collect::<Result<_, _>>()?;
    let files: Vec<PathBuf> = names.iter().map(|n| root.join(n)).collect();
    let id = names
        .first()
        .map(|n| n.replacen(".jsonl", "", 1))
        .unwrap_or_default();
    let tr = read_transcript(&files, pats)?;
    let mut helpers_by_call: HashMap<String, HelperRead> = HashMap::new();
    let mut mt: Vec<f64> = Vec::new();
    for f in &files {
        mt.push(mtime_ms(f)?);
    }
    for n in &names {
        let d = root.join(n.replacen(".jsonl", "", 1)).join("subagents");
        if d.exists() {
            read_helpers(&d, pats, &mut helpers_by_call)?;
            for x in names_in(&d)? {
                mt.push(mtime_ms(&d.join(x))?);
            }
        }
    }
    let live = now - js::max_of(mt) < LIVE_MS;

    let mut calls = tr.calls.clone();
    let walk = walk_plan(&tr, &mut calls);
    let ctx = Ctx {
        results: &tr.results,
        helpers: &helpers_by_call,
        pats,
    };
    let pick =
        |list: &[usize]| -> Vec<&Call> { list.iter().filter_map(|&k| calls.get(k)).collect() };
    let all_helpers: Vec<Helper> = calls
        .iter()
        .filter(|c| c.name == "Agent")
        .map(|c| ctx.helper_of(c))
        .collect();
    let sc = StepCtx {
        tr: &tr,
        ctx: &ctx,
        all_helpers: &all_helpers,
        live,
    };
    let mut out_steps: Vec<StepOut> = Vec::new();
    for (idx, &sid) in walk.steps.order.iter().enumerate() {
        let Some(s) = walk.steps.get(sid) else {
            continue;
        };
        let mine = pick(walk.attributed.get(&sid).map_or(&[][..], Vec::as_slice));
        out_steps.push(step_out(idx, s, &mine, &sc));
    }
    // done before an earlier step of the same plan was started
    let marks: Vec<bool> = out_steps
        .iter()
        .enumerate()
        .map(|(i, s)| {
            s.first_at.is_some_and(|f| {
                out_steps
                    .get(..i)
                    .unwrap_or(&[])
                    .iter()
                    .any(|p| p.first_at.is_some_and(|pf| pf > f) && p.added_at <= f)
            })
        })
        .collect();
    for (s, m) in out_steps.iter_mut().zip(marks) {
        if m {
            s.flags.out_of_order = true;
        }
    }

    let last_plan_t = walk.last_plan_t;
    let after: Vec<&Call> = calls
        .iter()
        .filter(|c| !c.plan && last_plan_t.is_some_and(|l| c.t > l) && c.after_plan)
        .collect();
    let ex = pick(&walk.extras);
    let w_ex = work_of(ex.iter().copied(), &tr.results, pats);
    let hum = tr
        .humans
        .first()
        .map(|h| h.text.clone())
        .unwrap_or_default();
    let started_all: Vec<StartCall> = calls
        .iter()
        .filter(|c| c.name.ends_with("start_session"))
        .map(|c| StartCall {
            title: or_empty(js::get(&c.input, "title")),
            t: c.t,
            refused: ctx.err(c),
        })
        .collect();
    let orphan_helpers = helpers_by_call
        .keys()
        .filter(|k| !calls.iter().any(|c| &&c.id == k))
        .count();
    let started = started_all
        .iter()
        .map(|x| js::display(Some(&x.title)))
        .collect();
    let written = calls
        .iter()
        .filter(|c| c.name == "Write")
        .map(|c| basename(&text_or_empty(js::get(&c.input, "file_path"))))
        .collect();
    let steps = &walk.steps;
    let versions: Vec<Version> = walk
        .versions
        .into_iter()
        .map(|v| Version {
            size: v.items.len(),
            items: v
                .items
                .iter()
                .map(|&x| steps.pos(x).map_or(0, |p| p.saturating_add(1)))
                .collect(),
            t: v.t,
            scope: v.scope,
            added: v.added,
            renamed: v.renamed,
            dropped: v.dropped,
            said: v.said,
        })
        .collect();
    let mut out = Session {
        short: js::slice16(&id, 8),
        id,
        title: tr.title.clone(),
        model: tr.model.clone(),
        start: tr.first,
        end: tr.last,
        live,
        first_said: String::new(),
        orphan_helpers,
        started_all,
        sent: calls
            .iter()
            .filter(|c| is_send(&c.name))
            .map(sent_of)
            .collect(),
        plan: Plan {
            calls: walk.plan_calls,
            versions,
            last_change: last_plan_t,
            steps: out_steps,
        },
        after_plan: AfterPlan {
            helpers: after
                .iter()
                .filter(|c| c.name == "Agent" && !ctx.err(c))
                .count(),
            sessions: after
                .iter()
                .filter(|c| c.name.ends_with("start_session"))
                .count(),
            writes: after
                .iter()
                .filter(|c| c.name == "Write" || c.name == "Edit")
                .count(),
            calls: after.len(),
            last: after.last().map(|c| c.t),
        },
        extras: Extras {
            calls: ex.len(),
            first: ex.first().map(|c| c.t),
            last: ex.last().map(|c| c.t),
            files: w_ex.files,
            commands: w_ex.commands,
            events: ex.iter().filter_map(|c| ctx.event_of(c)).collect(),
        },
        helpers: all_helpers
            .iter()
            .map(|h| HelperBrief {
                desc: h.desc.clone(),
                t: h.t,
                t1: h.t1,
                refused: h.refused,
                finished: h.finished,
            })
            .collect(),
        tokens: tr.usage.iter().map(|u| u.n).sum(),
        said: tr
            .humans
            .iter()
            .take(60)
            .map(|h| Said {
                t: h.t,
                text: js::slice16(&h.text, 90),
            })
            .collect(),
        parent: None,
        link: None,
        structure: SessionStructure::default(),
    };
    out.structure = measure_session(&out);
    Ok(Built {
        first_said: js::slice16(&hum, 400),
        first_said_full: hum,
        out,
        started,
        written,
    })
}

// ---- the structure, measured (structure.mjs) --------------------------------------------------------------

/// Unique values, first seen first.
fn unique(xs: impl IntoIterator<Item = usize>) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for x in xs {
        if !out.contains(&x) {
            out.push(x);
        }
    }
    out
}

/// `partOfVer`: the part (1-based) a list belongs to.
fn part_of_ver(part_vers: &[usize], v: usize) -> usize {
    part_vers
        .iter()
        .rposition(|&pv| pv <= v)
        .unwrap_or(0)
        .saturating_add(1)
}

/// Parts: the rewrites that added steps, each with the rewordings after it.
fn parts_of(steps: &[StepOut], vers: &[Version]) -> (Vec<usize>, Vec<Part>) {
    let mut part_vers: Vec<usize> = unique(steps.iter().map(|p| p.ver));
    part_vers.sort_unstable();
    let mut parts: Vec<Part> = part_vers
        .iter()
        .enumerate()
        .map(|(i, &v)| Part {
            n: i.saturating_add(1),
            ver: v,
            t: vers.get(v).map_or(f64::NAN, |x| x.t),
            said: vers.get(v).map(|x| x.said.clone()).unwrap_or_default(),
            steps: steps.iter().filter(|p| p.ver == v).map(|p| p.n).collect(),
            reworded_at: Vec::new(),
        })
        .collect();
    for (k, v) in vers.iter().enumerate() {
        if !part_vers.contains(&k)
            && let Some(p) = part_of_ver(&part_vers, k)
                .checked_sub(1)
                .and_then(|i| parts.get_mut(i))
        {
            p.reworded_at.push(v.t);
        }
    }
    (part_vers, parts)
}

/// Steps held by lists of other parts.
fn carried_of(
    s: &Session,
    part_vers: &[usize],
    parts: &[Part],
    step_part: &BTreeMap<usize, usize>,
) -> Vec<Carried> {
    let vers = &s.plan.versions;
    let mut carried = Vec::new();
    for p in &s.plan.steps {
        let held: Vec<usize> = vers
            .iter()
            .enumerate()
            .filter(|(_, v)| v.items.contains(&p.n))
            .map(|(k, _)| k)
            .collect();
        let from = step_part.get(&p.n).copied();
        let into: Vec<usize> = unique(held.iter().map(|&k| part_of_ver(part_vers, k)))
            .into_iter()
            .filter(|&n| Some(n) != from)
            .collect();
        if into.is_empty() {
            continue;
        }
        let into_unfinished = into
            .iter()
            .copied()
            .filter(|&n| {
                let t = n
                    .checked_sub(1)
                    .and_then(|i| parts.get(i))
                    .map_or(f64::NAN, |x| x.t);
                !p.done_at.is_some_and(|d| time_truthy(d) && d <= t)
            })
            .collect();
        carried.push(Carried {
            step: p.n,
            from: from.unwrap_or(0),
            into,
            into_unfinished,
            lists: held.len(),
        });
    }
    carried
}

/// Order in time: every start (or tick without a start) in clock order, repeats in a row folded.
fn seq_of(steps: &[StepOut]) -> Vec<SeqEvent> {
    let mut ev: Vec<SeqEvent> = Vec::new();
    for p in steps {
        for sp in &p.spans {
            ev.push(SeqEvent {
                t: sp[0],
                n: p.n,
                tick: false,
            });
        }
        if p.spans.is_empty()
            && let Some(d) = p.done_at.filter(|&d| time_truthy(d))
        {
            ev.push(SeqEvent {
                t: d,
                n: p.n,
                tick: true,
            });
        }
    }
    ev.sort_by(|a, b| js::cmp_num(a.t, b.t).then(a.n.cmp(&b.n)));
    let mut seq: Vec<SeqEvent> = Vec::new();
    for e in ev {
        if seq.last().is_none_or(|l| l.n != e.n) {
            seq.push(e);
        }
    }
    seq
}

/// Files changed under more than one step (by the session or its helpers).
fn shared_files_of(steps: &[StepOut]) -> Vec<SharedFile> {
    let mut file_steps: Vec<(String, String, Vec<usize>)> = Vec::new();
    for p in steps {
        for f in p
            .files
            .iter()
            .chain(p.helpers.iter().flat_map(|h| h.files.iter()))
        {
            let k = f.path.to_lowercase();
            let slot = if let Some(i) = file_steps.iter().position(|x| x.0 == k) {
                i
            } else {
                file_steps.push((k, f.short.clone(), Vec::new()));
                file_steps.len().saturating_sub(1)
            };
            if let Some(x) = file_steps.get_mut(slot)
                && !x.2.contains(&p.n)
            {
                x.2.push(p.n);
            }
        }
    }
    file_steps
        .into_iter()
        .filter(|x| x.2.len() > 1)
        .map(|(_, file, steps)| SharedFile { file, steps })
        .collect()
}

/// Per step, how many of its files two authors (the session and a helper, or two helpers) changed.
fn two_authors_of(steps: &[StepOut]) -> Vec<usize> {
    steps
        .iter()
        .map(|p| {
            let mut m: Vec<(String, Vec<String>)> = Vec::new();
            let mut add = |path: &str, who: String| {
                let k = path.to_lowercase();
                match m.iter_mut().find(|x| x.0 == k) {
                    Some(x) => {
                        if !x.1.contains(&who) {
                            x.1.push(who);
                        }
                    }
                    None => m.push((k, vec![who])),
                }
            };
            for f in &p.files {
                add(&f.path, "session".to_string());
            }
            for (i, h) in p.helpers.iter().enumerate() {
                for f in &h.files {
                    add(&f.path, format!("h{i}"));
                }
            }
            m.iter().filter(|x| x.1.len() > 1).count()
        })
        .collect()
}

/// Helpers working into later steps, and helpers of one step sent to from another.
fn helper_links(steps: &[StepOut], seq: &[SeqEvent]) -> (Vec<LateHelper>, Vec<Resumed>) {
    let mut late = Vec::new();
    for p in steps {
        for h in &p.helpers {
            let Some(t1) = h.t1.filter(|&t| time_truthy(t)) else {
                continue;
            };
            if h.refused {
                continue;
            }
            let into = unique(
                seq.iter()
                    .filter(|e| e.n != p.n && e.t > h.t && e.t < t1 - LATE_MS)
                    .map(|e| e.n),
            );
            if !into.is_empty() {
                late.push(LateHelper {
                    step: p.n,
                    desc: h.desc.clone(),
                    into,
                });
            }
        }
    }
    let mut agent_step: HashMap<String, usize> = HashMap::new();
    for p in steps {
        for h in &p.helpers {
            if js::truthy(Some(&h.agent_id)) {
                agent_step.insert(js::display(Some(&h.agent_id)), p.n);
            }
        }
    }
    let mut resumed = Vec::new();
    for p in steps {
        for m in &p.sent_to {
            if let Some(&of) = agent_step.get(m)
                && of != p.n
            {
                resumed.push(Resumed {
                    helper_of: of,
                    from: p.n,
                });
            }
        }
    }
    (late, resumed)
}

/// Moves along a sequence: each move with whether it went back, and how many went back.
fn moves(seq: &[usize]) -> (Vec<(usize, usize, bool)>, usize) {
    let mut seen: HashSet<usize> = HashSet::new();
    let mut out = Vec::new();
    let mut back_count = 0usize;
    let mut prev: Option<usize> = None;
    for &k in seq {
        let back = seen.contains(&k);
        if back {
            back_count = back_count.saturating_add(1);
        }
        if let Some(a) = prev {
            out.push((a, k, back));
        }
        seen.insert(k);
        prev = Some(k);
    }
    (out, back_count)
}

/// Pairs of steps whose windows overlap by more than `PARALLEL_MS`.
fn parallel_of(steps: &[StepOut]) -> Vec<[usize; 2]> {
    let mut parallel = Vec::new();
    for (i, a) in steps.iter().enumerate() {
        for b in steps.get(i.saturating_add(1)..).unwrap_or(&[]) {
            let overlaps = a.spans.iter().any(|x| {
                b.spans
                    .iter()
                    .any(|y| js::min_of([x[1], y[1]]) - js::max_of([x[0], y[0]]) > PARALLEL_MS)
            });
            if overlaps {
                parallel.push([a.n, b.n]);
            }
        }
    }
    parallel
}

/// `measureSession`: the real structure of one session's plan.
fn measure_session(s: &Session) -> SessionStructure {
    let steps = &s.plan.steps;
    let (part_vers, parts) = parts_of(steps, &s.plan.versions);
    let mut step_part: BTreeMap<usize, usize> = BTreeMap::new();
    for p in &parts {
        for &n in &p.steps {
            step_part.insert(n, p.n);
        }
    }
    let carried = carried_of(s, &part_vers, &parts, &step_part);
    let seq = seq_of(steps);
    let seq_n: Vec<usize> = seq.iter().map(|e| e.n).collect();
    let (step_moves, returns) = moves(&seq_n);
    let edges: Vec<Edge> = step_moves
        .iter()
        .zip(seq.get(1..).unwrap_or(&[]))
        .map(|(&(a, b, back), e)| Edge {
            a,
            b,
            t: e.t,
            back,
            plan: Some(b) == a.checked_add(1),
        })
        .collect();
    let mut preds: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for e in &edges {
        let v = preds.entry(e.b).or_default();
        if !v.contains(&e.a) {
            v.push(e.a);
        }
    }
    let seen: HashSet<usize> = seq_n.iter().copied().collect();
    let (late_helpers, resumed) = helper_links(steps, &seq);
    let mut part_seq: Vec<usize> = Vec::new();
    for e in &seq {
        let k = step_part.get(&e.n).copied().unwrap_or(0);
        if part_seq.last() != Some(&k) {
            part_seq.push(k);
        }
    }
    let (part_moves, part_returns) = moves(&part_seq);
    SessionStructure {
        lists: s.plan.versions.len(),
        carried,
        edges,
        returns,
        two_preds: preds
            .iter()
            .filter(|(_, v)| v.len() > 1)
            .map(|(k, _)| *k)
            .collect(),
        never_touched: steps
            .iter()
            .filter(|p| !seen.contains(&p.n))
            .map(|p| p.n)
            .collect(),
        parallel: parallel_of(steps),
        shared_files: shared_files_of(steps),
        late_helpers,
        resumed,
        part_edges: part_moves
            .into_iter()
            .map(|(a, b, back)| PartEdge { a, b, back })
            .collect(),
        part_seq,
        part_returns,
        two_authors: two_authors_of(steps),
        helpers_of_helpers: s.orphan_helpers,
        parts,
        step_part,
        seq,
    }
}

/// Two starts this close are one.
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < NEAR_MS
}

/// A session's first time; `NaN` when it has none.
fn start_of(b: &Built) -> f64 {
    b.out.start.unwrap_or(f64::NAN)
}

/// `measureGroup`'s links: started, named as the one before, names a file it wrote.
fn group_links(built: &[Built]) -> Vec<Link> {
    let link = |p: &Built, s: &Built, kind, files| Link {
        from: p.out.short.clone(),
        to: s.out.short.clone(),
        kind,
        files,
    };
    let mut links = Vec::new();
    for s in built {
        for p in built {
            if std::ptr::eq(p, s) {
                continue;
            }
            if p.out.started_all.iter().any(|x| {
                !x.refused && js::display(Some(&x.title)) == s.out.title && near(x.t, start_of(s))
            }) {
                links.push(link(p, s, "started", None));
            }
            if s.first_said_full.contains(&p.out.short) && start_of(p) < start_of(s) {
                links.push(link(p, s, "named as the one before", None));
            }
            if start_of(p) < start_of(s) {
                let mut b: Vec<String> = Vec::new();
                for w in &p.written {
                    if w.ends_with(".md")
                        && s.first_said_full.contains(w.as_str())
                        && !b.contains(w)
                    {
                        b.push(w.clone());
                    }
                }
                if !b.is_empty() {
                    links.push(link(p, s, "names a file it wrote", Some(b)));
                }
            }
        }
    }
    links
}

/// `measureGroup`: who started whom (a DAG, several parents kept), starts leaving the group, messages.
fn measure_group(built: &[Built]) -> GroupStructure {
    let links = group_links(built);
    let mut leaving = Vec::new();
    let mut messages = Vec::new();
    for p in built {
        for x in &p.out.started_all {
            let title = js::display(Some(&x.title));
            let inside = built
                .iter()
                .any(|s| !std::ptr::eq(s, p) && s.out.title == title && near(x.t, start_of(s)));
            if !x.refused && !inside {
                leaving.push(Leaving {
                    from: p.out.short.clone(),
                    title: x.title.clone(),
                    t: x.t,
                });
            }
        }
        for m in &p.out.sent {
            let to = built.iter().find(|s| {
                !m.to.is_empty()
                    && (s.out.id == m.to || m.to.contains(&s.out.short) || m.to.contains(&s.out.id))
            });
            messages.push(Message {
                from: p.out.short.clone(),
                to: to.map(|s| s.out.short.clone()).unwrap_or_default(),
                raw: if to.is_some() {
                    String::new()
                } else {
                    js::slice16(&m.to, 40)
                },
                name: m.name.clone(),
                t: m.t,
            });
        }
    }
    let mut parents: Vec<(String, Vec<String>)> = Vec::new();
    for l in &links {
        match parents.iter_mut().find(|x| x.0 == l.to) {
            Some(x) => {
                if !x.1.contains(&l.from) {
                    x.1.push(l.from.clone());
                }
            }
            None => parents.push((l.to.clone(), vec![l.from.clone()])),
        }
    }
    let two = parents
        .iter()
        .filter(|x| x.1.len() > 1)
        .map(|x| x.0.clone())
        .collect();
    GroupStructure {
        nodes: built.len(),
        roots: built
            .iter()
            .filter(|s| !parents.iter().any(|x| x.0 == s.out.short))
            .map(|s| s.out.short.clone())
            .collect(),
        two_parents: js_key_order(two),
        links,
        leaving,
        messages,
        refused_starts: built
            .iter()
            .map(|p| p.out.started_all.iter().filter(|x| x.refused).count())
            .sum(),
    }
}

/// The parent of a session: the nearest session before it that started it, that its first message names, or whose
/// brief its first message names.
fn parent_of(built: &[Built], i: usize) -> (Option<String>, Option<String>) {
    let Some(s) = built.get(i) else {
        return (None, None);
    };
    for p in built.get(..i).unwrap_or(&[]).iter().rev() {
        let found = if p.started.contains(&s.out.title) {
            Some("started it")
        } else if s.first_said.contains(&p.out.short) {
            Some("handed over to it")
        } else if p
            .written
            .iter()
            .any(|w| w.ends_with(".md") && s.first_said.contains(w.as_str()))
        {
            Some("wrote its brief")
        } else {
            None
        };
        if let Some(link) = found {
            return (Some(p.out.short.clone()), Some(link.to_string()));
        }
    }
    (None, None)
}

/// Reads a group of sessions from the transcripts folder `root` (a `.claude/projects/<project>` folder). Each entry of
/// `group` is one session: the starts of its transcript names (a session that ran out of window continues in a second
/// file). `now` is epoch ms: a session written within six minutes of it is running.
///
/// # Errors
/// `ReadError::Io` when the folder, a named transcript or a helper folder cannot be read; `ReadError::Regex` never in
/// practice (the patterns are fixed).
pub fn read_group(
    root: &Path,
    group: &[Vec<&str>],
    name: &str,
    now: f64,
) -> Result<PlanData, ReadError> {
    let pats = Pats::new()?;
    let all = names_in(root)?;
    let mut built: Vec<Built> = Vec::new();
    for ids in group {
        built.push(build_session(root, &all, ids, now, &pats)?);
    }
    let parents: Vec<(Option<String>, Option<String>)> =
        (0..built.len()).map(|i| parent_of(&built, i)).collect();
    let structure = measure_group(&built);
    let sessions = built
        .into_iter()
        .zip(parents)
        .map(|(b, (parent, link))| {
            let mut out = b.out;
            out.parent = parent;
            out.link = link;
            out.first_said = js::slice16(&b.first_said, 160);
            out
        })
        .collect();
    Ok(PlanData {
        structure,
        made: now,
        group: name.to_string(),
        sessions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_step_word_needs_a_whole_number() {
        assert_eq!(
            step_word_number("see Step 12.3 and steps 4, then"),
            Some("4")
        );
    }

    #[test]
    fn plan_step_word_needs_a_word_start() {
        assert_eq!(step_word_number("footstep 5"), None);
    }

    #[test]
    fn plan_strip_takes_out_through_the_last_step_of_the_first_line_holding_one() {
        assert_eq!(
            strip_through_step("build\nRust step 2, STEP 3 end\nstep 9"),
            "build\n 3 end\nstep 9"
        );
    }

    #[test]
    fn plan_nums_reads_ranges_and_single_numbers() -> Result<(), ReadError> {
        let mut got: Vec<String> = Pats::new()?
            .nums("steps 2.1 to 2.3, 4.5")
            .into_iter()
            .collect();
        got.sort();
        assert_eq!(got, ["2.1", "2.2", "2.3", "4.5"]);
        Ok(())
    }

    #[test]
    fn plan_object_keys_put_index_keys_first() {
        let keys = vec![
            "2161cf88".to_string(),
            "51234567".to_string(),
            "0a".to_string(),
        ];
        assert_eq!(js_key_order(keys), ["51234567", "2161cf88", "0a"]);
    }

    #[test]
    fn plan_basename_reads_both_slashes() {
        assert_eq!(basename("C:\\a/b\\BRIEF.md"), "BRIEF.md");
    }
}
