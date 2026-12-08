//! One transcript file (a session's or a helper's) to what the session list needs: the port of `readTranscript`,
//! `placeCall`, `touchParts` and `visitsOf` of the read step.

use crate::cache::{Dec, Enc};
use crate::embedded::PartsIndex;
use crate::error::Diag;
use crate::js::{self, display, display_or_empty, get, truthy};
use crate::lines::{Nesting, parse_line_nesting, parse_line_slim};
use crate::model::{Card, Launch, LaunchVia, Place, PlanEntry, Said, SaidFacts, Wrap};
use crate::refusals::{MsgTokens, Ran, ShellWait};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// Where a transcript comes from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TranscriptCtx {
    /// The kind of the helper (`build`, `refute`, ...); none for a session.
    pub kind: Option<String>,
    /// The session ran in a research folder.
    pub research: bool,
}

/// A call that starts a session.
#[derive(Debug, Clone, Default)]
pub struct StartCall {
    pub t: f64,
    pub title: String,
    pub ok: bool,
}

/// A call that starts a helper: the id of the call (the key a helper's meta file and a hook log's line name it by), when
/// it was made, the description it gave and the line of the file it was read in.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentCall {
    pub id: String,
    pub t: f64,
    /// Empty when the call gave none.
    pub description: String,
    pub place: Place,
}

/// A stay at one place of the map, before the base is known: times in epoch ms.
#[derive(Debug, Clone, Default)]
pub struct RawVisit {
    pub t0: f64,
    pub t1: f64,
    pub place: String,
    pub tokens: f64,
    pub calls: f64,
}

/// What the read step keeps of one transcript.
#[derive(Debug, Clone, Default)]
pub struct Transcript {
    pub t0: f64,
    pub t1: f64,
    pub title: String,
    pub model: String,
    pub cwd: String,
    pub launched_by: String,
    /// Every `derived-from` entry of the file read as a launch, fork, clear or compact, with its line (R-090: the
    /// starter rests on the record it was read in).
    pub launches: Vec<Launch>,
    /// `derived-from` entries of another kind (or none), counted, not read (FM-21).
    pub launches_other: u64,
    /// The first message of the file that is not a tool result and not marked meta, as `measure.mjs` takes it.
    pub first_message: Option<FirstMessage>,
    pub starts: Vec<StartCall>,
    /// The times of the calls that start a helper.
    pub agents: Vec<f64>,
    /// The calls that start a helper, each with its id and description (the label of the helper it started).
    pub agent_calls: Vec<AgentCall>,
    /// Every file the session wrote by a call, whatever the parts index names: (path as the call gave it, time, the
    /// tool: `Write`, `Edit`, `MultiEdit`, `NotebookEdit` or `shell` for a redirection of a command).
    pub wrote: Vec<(String, f64, &'static str)>,
    /// Every file or folder the session read by a call, whatever the parts index names: (path as the call gave it,
    /// time, the tool: `Read`, or `Grep` or `Glob` with the folder or file they searched). Shell text is not read.
    pub read: Vec<(String, f64, &'static str)>,
    /// The times of every tool call.
    pub calls: Vec<f64>,
    pub plan: Vec<PlanEntry>,
    pub steps: Vec<(f64, Option<Value>)>,
    pub wraps: Vec<Wrap>,
    pub humans: Vec<f64>,
    /// What the screens say: his words, question cards, the task list (ts-S2).
    pub said: SaidFacts,
    pub tokens: f64,
    /// (time, hook) of the calls a hook refused.
    pub deny_t: Vec<(f64, String)>,
    /// (time, hook) of a hook that failed.
    pub hook_fail_t: Vec<(f64, String)>,
    pub last_stop: Option<String>,
    /// The hook records of the transcript (attachments `hook_success`, `hook_blocking_error`, `hook_non_blocking_error`,
    /// `hook_cancelled`): (time, event, command, result `passed`, `refused` or `failed`).
    pub hooks_fired: Vec<(f64, String, String, String)>,
    /// Part id to [read, write, named, first use].
    pub uses: BTreeMap<String, [f64; 4]>,
    pub visits: Vec<RawVisit>,
    /// Its tokens per message, refused calls, commits, checks and meter readings (ts-S5).
    pub ran: Ran,
}

/// The first message of a transcript (`measure.mjs` `firstUser`): where it is and whether it is marked as typed by
/// him (`turnOrigin`, else `origin`, is `human`).
#[derive(Debug, Clone, PartialEq)]
pub struct FirstMessage {
    pub typed_by_you: bool,
    pub place: Place,
}

impl FirstMessage {
    /// Where it is marked as typed by him, when it is: the `typed_by_you` the starter rule reads.
    pub const fn typed_place(&self) -> Option<&Place> {
        if self.typed_by_you {
            Some(&self.place)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone)]
enum Pending {
    Usage,
    Start(usize),
    /// A shell call whose result tells a commit or a check's outcome.
    Shell(ShellWait),
}

#[derive(Debug, Clone)]
struct RawCall {
    t: f64,
    mid: Option<String>,
    place: String,
}

#[derive(Debug, Clone)]
struct Msg {
    t: f64,
    place: Option<String>,
}

// ---- text helpers -----------------------------------------------------------------------------------------

/// `norm`: backslashes to slashes, runs of slashes to one.
fn norm(s: &str) -> String {
    let mut out = String::new();
    let mut last = false;
    for c in s.chars() {
        let c = if c == '\\' { '/' } else { c };
        if c == '/' {
            if !last {
                out.push('/');
            }
            last = true;
        } else {
            last = false;
            out.push(c);
        }
    }
    out
}

fn is_sep(c: char) -> bool {
    js::is_ws(c)
        || matches!(
            c,
            '"' | '\''
                | '`'
                | '('
                | ')'
                | '='
                | ';'
                | '|'
                | '&'
                | '<'
                | '>'
                | ','
                | '{'
                | '}'
                | '['
                | ']'
                | '*'
                | '?'
        )
}

/// `lineText`: a text broken into path-like tokens, one per line, each also with a trailing slash.
fn line_text(s: &str) -> String {
    norm(s)
        .split(is_sep)
        .filter(|t| !t.is_empty())
        .map(|t| format!("{t}\n{t}/"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The truthy values among the keys of an input, joined with a space (`[...].filter(Boolean).join(' ')`).
fn join_truthy(vals: &[Option<&Value>]) -> String {
    vals.iter()
        .filter(|v| truthy(**v))
        .map(|v| display(*v))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `x.a || x.b || ''` as a string.
fn first_truthy(vals: &[Option<&Value>]) -> String {
    vals.iter()
        .find(|v| truthy(**v))
        .map_or_else(String::new, |v| display(*v))
}

fn is_check_kind(k: &str) -> bool {
    matches!(k, "refute" | "review" | "test" | "verify" | "check")
}

fn kind_place(k: &str, research: bool) -> &'static str {
    if research {
        if is_check_kind(k) { "G.2" } else { "G.1" }
    } else if k == "test" {
        "S4.0"
    } else if is_check_kind(k) {
        "S4.2"
    } else if k == "collect" {
        "G.1"
    } else {
        "S3.2"
    }
}

/// `^([a-z-]+):` at the start of a text: the word before the colon.
#[must_use]
pub fn word_before_colon(s: &str) -> Option<&str> {
    let end = s.find(|c: char| !(c.is_ascii_lowercase() || c == '-'))?;
    if end == 0 || !s.get(end..)?.starts_with(':') {
        return None;
    }
    s.get(..end)
}

/// `kindOf`: the word before the colon of the description, or the type after `lean-`.
fn kind_of(i: &Value) -> String {
    let desc = display_or_empty(get(i, "description").filter(|v| truthy(Some(v))));
    if let Some(w) = word_before_colon(&desc) {
        return w.to_string();
    }
    let sub = display_or_empty(get(i, "subagent_type").filter(|v| truthy(Some(v))));
    sub.strip_prefix("lean-")
        .filter(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_lowercase() || c == '-'))
        .map_or_else(String::new, str::to_string)
}

fn ends_with_any(name: &str, suffix: &str) -> bool {
    name.ends_with(suffix)
}

fn is_write_tool(name: &str) -> bool {
    matches!(name, "Write" | "Edit" | "MultiEdit" | "NotebookEdit")
}

/// The tool names a `wrote` entry carries: a write tool's, or `shell` for a redirection.
pub(crate) const WROTE_TOOLS: [&str; 5] = ["Write", "Edit", "MultiEdit", "NotebookEdit", "shell"];

/// The entry of [`WROTE_TOOLS`] for a tool's name.
fn wrote_tool(name: &str) -> Option<&'static str> {
    WROTE_TOOLS.iter().copied().find(|t| *t == name)
}

/// A redirection target that is not a file written: the null device.
fn is_null_device(target: &str) -> bool {
    let l = target.to_lowercase();
    l == "/dev/null" || l == "nul"
}

/// A redirection target kept as a file written: not the null device, not a value (`$null`, `$x`, `(...)`), and
/// path-like (it has a dot or a slash). A PowerShell comparison `$x > 2)` and `'x' > $null` make no entry.
fn is_file_target(target: &str) -> bool {
    !is_null_device(target)
        && !target.starts_with(['$', '(', '@', '%'])
        && !target.ends_with(')')
        && target.contains(['.', '/', '\\'])
}

/// The tool names a `read` entry carries.
pub(crate) const READ_TOOLS: [&str; 3] = ["Read", "Grep", "Glob"];

/// The entry of [`READ_TOOLS`] for a tool's name.
fn read_tool(name: &str) -> Option<&'static str> {
    READ_TOOLS.iter().copied().find(|t| *t == name)
}

fn is_read_tool(name: &str) -> bool {
    matches!(name, "Read" | "Grep" | "Glob")
}

fn is_shell(name: &str) -> bool {
    matches!(name, "Bash" | "PowerShell")
}

fn is_agent(name: &str) -> bool {
    matches!(name, "Agent" | "Task")
}

/// The redirection targets of a command (every match, in order).
fn redirects(px: &PartsIndex, cmd: &str) -> Vec<String> {
    px.rx
        .redir
        .captures_iter(cmd)
        .filter_map(|c| c.get(1).map(|m| m.as_str().to_string()))
        .collect()
}

/// `placeCall`: where a call moves the actor, if it does.
fn place_call(name: &str, i: &Value, ctx: &TranscriptCtx, px: &PartsIndex) -> Option<String> {
    let research = ctx.research;
    if ends_with_any(name, "update_plan") || name == "TodoWrite" || name.ends_with("PlanMode") {
        if !name.ends_with("update_plan") || truthy(get(i, "items")) {
            return Some("S1.2".to_string());
        }
        return None;
    }
    if name.ends_with("get_usage") {
        return Some("S2.0".to_string());
    }
    if is_agent(name) {
        return Some(kind_place(&kind_of(i), research).to_string());
    }
    if name.ends_with("start_session") {
        return Some(if research { "G.1" } else { "S3.0" }.to_string());
    }
    if is_shell(name) {
        let cmd = norm(js::text(get(i, "command")).unwrap_or(""));
        if px.rx.land.is_match(&cmd) {
            return Some("S5.1".to_string());
        }
        if px.rx.learn.is_match(&cmd) {
            return Some("S6.1".to_string());
        }
        if px.rx.test.is_match(&cmd) {
            return Some(if research { "G.4" } else { "S4.0" }.to_string());
        }
        let targets: Vec<String> = redirects(px, &cmd)
            .into_iter()
            .filter(|t| {
                let l = t.to_lowercase();
                !(l == "/dev/null"
                    || l == "nul"
                    || l.contains("tmp")
                    || l.contains("temp")
                    || l.contains("scratch"))
            })
            .collect();
        if targets.is_empty() {
            return None;
        }
        return px
            .steps_in(&line_text(&targets.join(" ")))
            .into_iter()
            .next();
    }
    if is_write_tool(name) {
        let p = first_truthy(&[get(i, "file_path"), get(i, "notebook_path")]);
        if let Some(first) = px.steps_in(&line_text(&p)).into_iter().next() {
            return Some(first);
        }
        let check = ctx.kind.as_deref().is_some_and(is_check_kind);
        return if research || check {
            None
        } else {
            Some("S3.2".to_string())
        };
    }
    None
}

/// Adds one hit for each part id: counts at `k`, and the first use time.
fn hit(uses: &mut BTreeMap<String, [f64; 4]>, ids: &[String], k: usize, t: f64) {
    for id in ids {
        let u = uses.entry(id.clone()).or_insert([0.0; 4]);
        if let Some(c) = u.get_mut(k) {
            *c += 1.0;
        }
        if let Some(first) = u.get_mut(3)
            && (!js::num_truthy(*first) || t < *first)
        {
            *first = t;
        }
    }
}

fn ids_by_path(px: &PartsIndex, text: &str) -> Vec<String> {
    px.by_path(text).iter().map(|p| p.id.clone()).collect()
}

/// `touchParts`: one tool call to the parts it touched.
fn touch_parts(
    uses: &mut BTreeMap<String, [f64; 4]>,
    name: &str,
    i: &Value,
    t: f64,
    px: &PartsIndex,
) {
    let mut by_name: Vec<String> = Vec::new();
    let mut push_unique = |ids: Vec<String>| {
        for id in ids {
            if !by_name.contains(&id) {
                by_name.push(id);
            }
        }
    };
    push_unique(
        px.parts
            .iter()
            .filter(|p| p.on_tool(name))
            .map(|p| p.id.clone())
            .collect(),
    );
    if is_agent(name)
        && let Some(kind) = js::text(get(i, "subagent_type"))
    {
        push_unique(
            px.parts
                .iter()
                .filter(|p| p.on_agent(kind))
                .map(|p| p.id.clone())
                .collect(),
        );
    }
    if is_shell(name)
        && let Some(cmd) = js::text(get(i, "command"))
    {
        push_unique(
            px.parts
                .iter()
                .filter(|p| p.on_command(cmd))
                .map(|p| p.id.clone())
                .collect(),
        );
    }
    hit(uses, &by_name, 0, t);
    let mut read: Vec<String> = Vec::new();
    let mut write: Vec<String> = Vec::new();
    let mut named: Vec<String> = Vec::new();
    if is_read_tool(name) {
        let pattern = if name == "Glob" {
            get(i, "pattern")
        } else {
            None
        };
        let txt = line_text(&join_truthy(&[
            get(i, "file_path"),
            get(i, "path"),
            pattern,
            get(i, "glob"),
        ]));
        read = ids_by_path(px, &txt);
    } else if is_write_tool(name) {
        let p = first_truthy(&[get(i, "file_path"), get(i, "notebook_path")]);
        write = ids_by_path(px, &line_text(&p));
    } else if is_shell(name) {
        let cmd = js::text(get(i, "command")).unwrap_or("");
        let targets = redirects(px, cmd);
        write = ids_by_path(px, &line_text(&targets.join(" ")));
        named = ids_by_path(px, &line_text(cmd))
            .into_iter()
            .filter(|id| !write.contains(id))
            .collect();
    } else if is_agent(name) || name.ends_with("start_session") {
        let parts: Vec<&str> = [
            "prompt",
            "description",
            "initial_prompt",
            "message",
            "title",
        ]
        .iter()
        .filter_map(|k| js::text(get(i, k)))
        .collect();
        named = ids_by_path(px, &line_text(&parts.join(" ")));
    }
    hit(uses, &read, 0, t);
    hit(uses, &write, 1, t);
    hit(uses, &named, 2, t);
}

/// A number from a number or a numeric string.
fn as_num(v: &Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str().and_then(|s| js::trim(s).parse::<f64>().ok()))
}

fn plan_index(n: f64) -> Option<usize> {
    js::to_usize(n - 1.0)
}

fn set_status(plan: &mut [PlanEntry], k: usize, status: &str) {
    if let Some(p) = plan.get_mut(k) {
        p.s = Some(Value::String(status.to_string()));
    }
}

fn is_in_progress(p: &PlanEntry) -> bool {
    p.s.as_ref().and_then(Value::as_str) == Some("in_progress")
}

/// The effect of an `update_plan` call on the plan and the steps.
fn update_plan(r: &mut Transcript, i: &Value, t: f64) {
    if truthy(get(i, "items"))
        && let Some(items) = get(i, "items").and_then(Value::as_array)
    {
        r.plan = items
            .iter()
            .map(|x| PlanEntry {
                c: get(x, "content").cloned(),
                s: get(x, "status").cloned(),
            })
            .collect();
    }
    if truthy(get(i, "advance"))
        && let Some(k) = r.plan.iter().position(is_in_progress)
    {
        set_status(&mut r.plan, k, "completed");
        set_status(&mut r.plan, k.saturating_add(1), "in_progress");
    }
    if let Some(done) = get(i, "done").and_then(Value::as_array) {
        for n in done {
            if let Some(k) = as_num(n).and_then(plan_index) {
                set_status(&mut r.plan, k, "completed");
            }
        }
    }
    if let Some(k) = get(i, "start")
        .filter(|v| truthy(Some(v)))
        .and_then(as_num)
        .and_then(plan_index)
    {
        set_status(&mut r.plan, k, "in_progress");
    }
    if let Some(cur) = r.plan.iter().find(|p| is_in_progress(p)) {
        let same = r.steps.last().is_some_and(|(_, c)| *c == cur.c);
        if !same {
            r.steps.push((t, cur.c.clone()));
        }
    }
}

/// `visitsOf`: raw call places and message tokens to visits (consecutive stays at one place merged).
fn visits_of(
    calls: &[RawCall],
    msgs: &[(String, Msg)],
    usage: &HashMap<String, f64>,
) -> Vec<RawVisit> {
    let mut by_mid: HashMap<&str, Vec<&RawCall>> = HashMap::new();
    for c in calls {
        if let Some(m) = &c.mid {
            by_mid.entry(m.as_str()).or_default().push(c);
        }
    }
    let mut ev: Vec<(f64, String, f64, f64)> = Vec::new();
    for (mid, m) in msgs {
        let tk = usage.get(mid).copied().unwrap_or(0.0);
        match by_mid.get(mid.as_str()).filter(|cs| !cs.is_empty()) {
            Some(cs) => {
                let share = tk / js::from_usize(cs.len());
                for c in cs {
                    ev.push((c.t, c.place.clone(), share, 1.0));
                }
            }
            None => ev.push((
                m.t,
                m.place.clone().unwrap_or_else(|| "S1.1".to_string()),
                tk,
                0.0,
            )),
        }
    }
    js::sort_num(&mut ev, |e| e.0);
    let mut out: Vec<RawVisit> = Vec::new();
    for (t, place, tokens, n) in ev {
        if place.is_empty() {
            continue;
        }
        match out.last_mut() {
            Some(l) if l.place == place && t - l.t1 < 30.0 * js::MIN_MS => {
                l.t1 = t;
                l.tokens += tokens;
                l.calls += n;
            }
            _ => out.push(RawVisit {
                t0: t,
                t1: t,
                place,
                tokens,
                calls: n,
            }),
        }
    }
    out
}

fn hook_name(px: &PartsIndex, text: &str) -> String {
    px.rx
        .hook
        .captures(text)
        .and_then(|c| c.get(1))
        .map_or_else(|| name_in_text(text), |m| m.as_str().to_string())
}

/// A hook named in a text that names no script of the regex: the command in its first brackets (`[node x.js]: ...`),
/// named as the settings name it; empty when the text holds none.
fn name_in_text(text: &str) -> String {
    text.split_once('[')
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(c, _)| c.trim())
        .filter(|c| !c.is_empty())
        .map_or_else(String::new, crate::settings_hooks::hook_name)
}

/// The result a transcript hook record says: `passed`, `refused` or `failed`; none for a record of another type.
fn fired_result(kind: &str) -> Option<&'static str> {
    match kind {
        "hook_success" => Some("passed"),
        "hook_blocking_error" => Some("refused"),
        "hook_non_blocking_error" | "hook_cancelled" => Some("failed"),
        _ => None,
    }
}

/// A path in the reader's display form (FM-22): forward slashes, no verbatim prefix.
fn display_path(path: &Path) -> String {
    let s = path.display().to_string().replace('\\', "/");
    s.strip_prefix("//?/")
        .map_or_else(|| s.clone(), str::to_string)
}

/// The text of a transcript as `lines::JsonLines` holds it: bytes that are not UTF-8 replaced; a missing file is
/// empty; a file that cannot be read is noted.
fn transcript_text(path: &Path, diag: &mut Diag) -> String {
    match std::fs::read(path) {
        Ok(b) => String::from_utf8(b)
            .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()),
        Err(e) => {
            if e.kind() != std::io::ErrorKind::NotFound {
                diag.note(format!("{}: not read: {e}", path.display()));
            }
            String::new()
        }
    }
}

/// The kind of a `derived-from` entry's `via`, when it is one the reader knows.
fn launch_via(via: Option<&str>) -> Option<LaunchVia> {
    match via {
        Some("launch") => Some(LaunchVia::Launch),
        Some("fork") => Some(LaunchVia::Fork),
        Some("clear") => Some(LaunchVia::Clear),
        Some("compact") => Some(LaunchVia::Compact),
        _ => None,
    }
}

/// Whether a `user` line is a message (not a tool result, not marked meta), as `measure.mjs` tells its first message.
fn is_message(o: &Value, message: Option<&Value>) -> bool {
    let Some(m) = message else {
        return false;
    };
    let is_result = get(m, "content")
        .and_then(Value::as_array)
        .is_some_and(|c| {
            c.iter()
                .any(|x| js::text(get(x, "type")) == Some("tool_result"))
        });
    !is_result && !truthy(get(o, "isMeta"))
}

/// The parts of a message's content, read in place (none when the content is not a list).
fn content_of(message: Option<&Value>) -> &[Value] {
    message
        .and_then(|m| get(m, "content"))
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

/// A tool call's input, read in place: `null` when it has none or it is falsy (`c.input || null`).
fn input_of<'a>(call: &'a Value, null: &'a Value) -> &'a Value {
    get(call, "input")
        .filter(|v| truthy(Some(v)))
        .unwrap_or(null)
}

/// Who it is marked as typed by: `turnOrigin`, else `origin` (`o.turnOrigin || o.origin` of `measure.mjs`).
fn origin_of(o: &Value) -> Option<&Value> {
    get(o, "turnOrigin")
        .filter(|v| truthy(Some(v)))
        .or_else(|| get(o, "origin"))
}

/// Reads one transcript file.
pub fn read_transcript(
    path: &Path,
    ctx: &TranscriptCtx,
    px: &PartsIndex,
    diag: &mut Diag,
) -> Transcript {
    read_transcript_seen(path, ctx, px, diag, &mut |_, _, _| {})
}

/// Reads one transcript file, and shows `seen` each object read, in order, with its line number and how it was read:
/// a caller that needs more of the same lines reads them from this one read of the file, not from a second.
pub fn read_transcript_seen(
    path: &Path,
    ctx: &TranscriptCtx,
    px: &PartsIndex,
    diag: &mut Diag,
    seen: &mut dyn FnMut(u64, &Value, Nesting),
) -> Transcript {
    let text = transcript_text(path, diag);
    let file = display_path(path);
    let at = FoldAt {
        path,
        file: &file,
        ctx,
        px,
    };
    let mut fold = Fold::new(ctx);
    fold.lines(&text, &at, diag, seen);
    fold.into_transcript()
}

/// Where the lines being folded come from and how their calls are placed.
pub struct FoldAt<'a> {
    pub path: &'a Path,
    /// The file in the reader's display form (FM-22): the `file` of every place read from it.
    pub file: &'a str,
    pub ctx: &'a TranscriptCtx,
    pub px: &'a PartsIndex,
}

/// The read of a transcript as a left fold over its lines: what is kept from one line to the next. Folding a file's
/// lines in two parts, the second from where the first ended, gives what folding them at once gives, so a read can go
/// on from where the last one stopped (the read cache, `cache.rs`).
#[derive(Debug, Clone)]
pub struct Fold {
    r: Transcript,
    /// Message id to its tokens.
    usage: HashMap<String, f64>,
    /// Call id to the call waiting for its result.
    pend: HashMap<String, Pending>,
    /// The place of the map the actor is at.
    cur: Option<String>,
    raw_calls: Vec<RawCall>,
    msgs: Vec<(String, Msg)>,
    msg_ix: HashMap<String, usize>,
    /// A message read within serde_json's limit was read whole for the first page's first text.
    first_text: bool,
    /// The lines folded (the number of the last one).
    lines: u64,
}

impl Fold {
    /// A fold before the first line of a transcript of `ctx`.
    #[must_use]
    pub fn new(ctx: &TranscriptCtx) -> Self {
        Self {
            r: Transcript::default(),
            usage: HashMap::new(),
            pend: HashMap::new(),
            cur: match &ctx.kind {
                Some(k) if !k.is_empty() => Some(kind_place(k, ctx.research).to_string()),
                _ if ctx.research => Some("G.1".to_string()),
                _ => None,
            },
            raw_calls: Vec::new(),
            msgs: Vec::new(),
            msg_ix: HashMap::new(),
            first_text: false,
            lines: 0,
        }
    }

    /// Folds the lines of `text`, the file's text from the end of the lines folded so far: whole lines, each ended by
    /// a newline, and last the file's unended line if it has one. Lines are numbered on from those folded (from 1); the
    /// number is the place a fact read from the line rests on (R-090). As `lines::JsonLines` reads a transcript: `\r`
    /// stripped, blank lines passed over, a line that is not one JSON object dropped, and counted with its file and
    /// line when it does not parse (FM-11, FM-21). Each line is read by the typed parse (`lines::parse_line_slim`) and
    /// read again whole only for a fact that rests on what that parse passes over ([`Self::wants_whole`]); `seen` is
    /// shown each object with its line number and how it was read.
    pub fn lines(
        &mut self,
        text: &str,
        at: &FoldAt<'_>,
        diag: &mut Diag,
        seen: &mut dyn FnMut(u64, &Value, Nesting),
    ) {
        for raw in text.split_terminator('\n') {
            self.lines = self.lines.saturating_add(1);
            let line = self.lines;
            let raw = raw.trim_end_matches('\r');
            if raw.trim().is_empty() {
                continue;
            }
            match parse_line_slim(raw) {
                Ok((o, nesting)) if o.is_object() => {
                    let o = if self.wants_whole(&o, nesting) {
                        parse_line_nesting(raw).map_or(o, |(whole, _)| whole)
                    } else {
                        o
                    };
                    seen(line, &o, nesting);
                    self.line(&o, line, at);
                }
                Ok(_) => {}
                Err(e) => Diag::skip(
                    diag,
                    at.path,
                    usize::try_from(line).unwrap_or(usize::MAX),
                    &format!("bad JSON line: {e}"),
                ),
            }
        }
    }

    /// Whether a line read by the typed parse is read again whole, for one of the three facts that rest on what that
    /// parse passes over: a call a hook refused (its message's content is searched for the hook's name), the result of
    /// a call that starts a session (its text is searched for "Started session"), and the first message read within
    /// serde_json's limit (the first page's first text, `snapshot::Pulse`; marked as taken).
    fn wants_whole(&mut self, o: &Value, nesting: Nesting) -> bool {
        if truthy(get(o, "toolDenialKind")) {
            return true;
        }
        // a hook record (`attachment`): which hook fired, read from the record itself
        if js::text(get(o, "type")) == Some("attachment") {
            return true;
        }
        // a stop's hook summary: which of its errors are refusals (`failedHookErrorIndexes`, ts-S5)
        if js::text(get(o, "subtype")) == Some("stop_hook_summary") {
            return true;
        }
        if js::text(get(o, "type")) != Some("user") {
            return false;
        }
        let Some(m) = get(o, "message").filter(|m| truthy(Some(m))) else {
            return false;
        };
        let results: Vec<&Value> = content_of(Some(m))
            .iter()
            .filter(|x| js::text(get(x, "type")) == Some("tool_result"))
            .collect();
        if !results.is_empty() {
            // a result read for its text: a session's start, the meter's reading, a commit or a check's outcome
            return results
                .iter()
                .any(|x| self.pend.contains_key(&display(get(x, "tool_use_id"))));
        }
        if truthy(get(o, "isMeta")) {
            return false;
        }
        if !self.first_text && nesting == Nesting::Within {
            self.first_text = true;
            return true;
        }
        // his own messages are read whole: the screens quote his last words
        js::text(get(o, "turnOrigin")) == Some("human")
    }

    /// The transcript the lines folded so far give.
    #[must_use]
    pub fn finish(&self) -> Transcript {
        let mut r = self.r.clone();
        r.tokens = self.usage.values().sum();
        r.visits = visits_of(&self.raw_calls, &self.msgs, &self.usage);
        r.ran.msg_tokens = self.msg_tokens();
        r
    }

    /// [`Self::finish`], the fold let go.
    #[must_use]
    pub fn into_transcript(self) -> Transcript {
        let msg_tokens = self.msg_tokens();
        let mut r = self.r;
        r.tokens = self.usage.values().sum();
        r.visits = visits_of(&self.raw_calls, &self.msgs, &self.usage);
        r.ran.msg_tokens = msg_tokens;
        r
    }

    /// Each message's tokens, once per message id, with the time of its first line (ts-S5): the count `tokens` sums.
    fn msg_tokens(&self) -> Vec<MsgTokens> {
        let mut out: Vec<MsgTokens> = self
            .usage
            .iter()
            .map(|(id, tokens)| MsgTokens {
                id: id.clone(),
                ms: self
                    .msg_ix
                    .get(id)
                    .and_then(|k| self.msgs.get(*k))
                    .map_or(f64::NAN, |(_, m)| m.t),
                tokens: *tokens,
            })
            .collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    /// Folds one object of the file, read at line `line`.
    fn line(&mut self, o: &Value, line: u64, at: &FoldAt<'_>) {
        let (ctx, px) = (at.ctx, at.px);
        let null = Value::Null;
        let t = js::ms_of(get(o, "timestamp"));
        let typ = js::text(get(o, "type")).unwrap_or("");
        let message = get(o, "message").filter(|m| truthy(Some(m)));
        let mid = message
            .and_then(|m| get(m, "id"))
            .filter(|v| truthy(Some(v)))
            .map(|v| display(Some(v)));
        if typ == "system"
            && js::text(get(o, "subtype")) == Some("stop_hook_summary")
            && let Some(errs) = get(o, "hookErrors").and_then(Value::as_array)
        {
            for e in errs {
                self.r
                    .hook_fail_t
                    .push((t, hook_name(px, &norm(&display(Some(e))))));
            }
        }
        if typ == "system" && js::text(get(o, "subtype")) == Some("stop_hook_summary") {
            let place = Place::SessionLine {
                file: at.file.to_string(),
                line,
            };
            self.r.ran.stop_summary(o, t, &place);
        }
        if typ == "attachment"
            && let Some(a) = get(o, "attachment")
            && let Some(result) = fired_result(js::text(get(a, "type")).unwrap_or(""))
        {
            let command = js::text(get(a, "command"))
                .or_else(|| js::text(js::path(a, &["blockingError", "command"])))
                .unwrap_or("");
            let event = js::text(get(a, "hookEvent"))
                .or_else(|| js::text(get(a, "hookName")).map(|n| n.split(':').next().unwrap_or(n)))
                .unwrap_or("");
            if !command.is_empty() {
                self.r.hooks_fired.push((
                    t,
                    event.to_string(),
                    command.to_string(),
                    result.to_string(),
                ));
            }
        }
        if typ == "assistant" {
            if let (Some(_), Some(id)) = (message, &mid)
                && !self.msg_ix.contains_key(id)
            {
                self.msg_ix.insert(id.clone(), self.msgs.len());
                self.msgs.push((
                    id.clone(),
                    Msg {
                        t,
                        place: self.cur.clone(),
                    },
                ));
            }
            for c in content_of(message) {
                if js::text(get(c, "type")) != Some("tool_use") {
                    continue;
                }
                let name = js::text(get(c, "name")).unwrap_or("");
                let input = input_of(c, &null);
                if let Some(mv) = place_call(name, input, ctx, px) {
                    self.cur = Some(mv);
                } else if self.cur.is_none() {
                    self.cur = Some("S1.1".to_string());
                }
                self.raw_calls.push(RawCall {
                    t,
                    mid: mid.clone(),
                    place: self.cur.clone().unwrap_or_default(),
                });
                if let Some(m) = mid
                    .as_ref()
                    .and_then(|id| self.msg_ix.get(id))
                    .and_then(|k| self.msgs.get_mut(*k))
                    && m.1.place.is_none()
                {
                    m.1.place = self.cur.clone();
                }
            }
        }
        if js::num_truthy(t) {
            if !js::num_truthy(self.r.t0) {
                self.r.t0 = t;
            }
            self.r.t1 = js::max_of([self.r.t1, t]);
        }
        if self.r.cwd.is_empty() && truthy(get(o, "cwd")) {
            self.r.cwd = display(get(o, "cwd"));
        }
        if typ == "custom-title" && truthy(get(o, "customTitle")) {
            self.r.title = display(get(o, "customTitle"));
        }
        if typ == "agent-name" && truthy(get(o, "agentName")) && self.r.title.is_empty() {
            self.r.title = display(get(o, "agentName"));
        }
        if typ == "derived-from"
            && let Some(list) = get(o, "sessions").and_then(Value::as_array)
        {
            for s in list {
                if js::text(get(s, "via")) == Some("launch")
                    && get(s, "started") == get(o, "sessionId")
                {
                    self.r.launched_by = display_or_empty(get(s, "id"));
                }
                let via = launch_via(js::text(get(s, "via")));
                // a fork, clear or compact continues another file: the messages it copies are that file's (ts-S5)
                if via.is_some_and(|v| v != LaunchVia::Launch) {
                    self.r.ran.derived = true;
                }
                match via {
                    Some(via) => self.r.launches.push(Launch {
                        via,
                        id: display_or_empty(get(s, "id")),
                        started: display_or_empty(get(s, "started")),
                        place: Place::SessionLine {
                            file: at.file.to_string(),
                            line,
                        },
                    }),
                    None => self.r.launches_other = self.r.launches_other.saturating_add(1),
                }
            }
        }
        if typ == "user" && js::text(get(o, "turnOrigin")) == Some("human") {
            self.r.humans.push(t);
            if is_message(o, message) {
                let text = message_words(message, HUMAN_UNITS);
                if !text.is_empty() {
                    self.r.said.last_human = Some(Said {
                        t,
                        text,
                        place: Some(Place::SessionLine {
                            file: at.file.to_string(),
                            line,
                        }),
                    });
                }
            }
        }
        if typ == "user" && self.r.first_message.is_none() && is_message(o, message) {
            let text = message_words(message, FIRST_UNITS);
            if !text.is_empty() {
                self.r.said.first = Some(Said {
                    t,
                    text,
                    place: Some(Place::SessionLine {
                        file: at.file.to_string(),
                        line,
                    }),
                });
            }
            self.r.first_message = Some(FirstMessage {
                typed_by_you: js::text(origin_of(o)) == Some("human"),
                place: Place::SessionLine {
                    file: at.file.to_string(),
                    line,
                },
            });
        }
        if truthy(get(o, "toolDenialKind")) {
            let by_hook = js::path(o, &["permissionDecision", "source"]).and_then(Value::as_str)
                == Some("hook");
            if by_hook {
                let content = message
                    .and_then(|m| get(m, "content"))
                    .filter(|v| truthy(Some(v)));
                let txt = content.map_or_else(|| "\"\"".to_string(), Value::to_string);
                let h = hook_name(px, &txt);
                if !h.is_empty() {
                    self.r.deny_t.push((t, h));
                }
                let place = Place::SessionLine {
                    file: at.file.to_string(),
                    line,
                };
                self.r.ran.denial(o, t, &place);
            }
        }
        if typ == "user" && message.is_some() && !truthy(get(o, "isMeta")) {
            self.r.last_stop = Some("user".to_string());
        }
        if typ == "assistant"
            && let Some(m) = message
        {
            self.r.last_stop = Some(match get(m, "stop_reason") {
                Some(Value::String(s)) if !s.is_empty() => s.clone(),
                other if truthy(other) => display(other),
                _ => "open".to_string(),
            });
            if let Some(model) =
                js::text(get(m, "model")).filter(|s| !s.is_empty() && !s.contains("synthetic"))
            {
                self.r.model = model.replacen("claude-", "", 1);
            }
            if let (Some(u), Some(id)) = (get(m, "usage").filter(|v| truthy(Some(v))), &mid) {
                let n = |k: &str| js::num(get(u, k));
                self.usage.insert(
                    id.clone(),
                    n("input_tokens")
                        + n("cache_creation_input_tokens")
                        + n("cache_read_input_tokens")
                        + n("output_tokens"),
                );
            }
            for c in content_of(message) {
                if js::text(get(c, "type")) != Some("tool_use") {
                    continue;
                }
                let name = js::text(get(c, "name")).unwrap_or("");
                let i = input_of(c, &null);
                self.r.calls.push(t);
                touch_parts(&mut self.r.uses, name, i, t, px);
                let cid = display(get(c, "id"));
                self.r.ran.call(name, &cid, i, t);
                if is_agent(name) {
                    self.r.agents.push(t);
                    self.r.agent_calls.push(AgentCall {
                        id: cid.clone(),
                        t,
                        description: first_truthy(&[get(i, "description")]),
                        place: Place::SessionLine {
                            file: at.file.to_string(),
                            line,
                        },
                    });
                }
                if let Some(tool) = wrote_tool(name) {
                    let path = first_truthy(&[get(i, "file_path"), get(i, "notebook_path")]);
                    if !path.is_empty() {
                        self.r.wrote.push((path, t, tool));
                    }
                } else if is_shell(name) {
                    let cmd = js::text(get(i, "command")).unwrap_or("");
                    for target in redirects(px, cmd) {
                        if is_file_target(&target) {
                            self.r.wrote.push((target, t, "shell"));
                        }
                    }
                    let place = Place::SessionLine {
                        file: at.file.to_string(),
                        line,
                    };
                    if let Some(wait) = self.r.ran.shell(cmd, t, &place) {
                        self.pend.insert(cid.clone(), Pending::Shell(wait));
                    }
                }
                if let Some(tool) = read_tool(name) {
                    let path = first_truthy(&[get(i, "file_path"), get(i, "path")]);
                    if !path.is_empty() {
                        self.r.read.push((path, t, tool));
                    }
                }
                if name.ends_with("start_session") {
                    self.pend
                        .insert(cid.clone(), Pending::Start(self.r.starts.len()));
                    self.r.starts.push(StartCall {
                        t,
                        title: if truthy(get(i, "title")) {
                            display(get(i, "title"))
                        } else {
                            String::new()
                        },
                        ok: false,
                    });
                }
                if name.ends_with("get_usage") {
                    self.pend.insert(cid, Pending::Usage);
                }
                let place = Place::SessionLine {
                    file: at.file.to_string(),
                    line,
                };
                if name.ends_with("update_plan") {
                    update_plan(&mut self.r, i, t);
                    self.r.said.plan_place = Some(place.clone());
                }
                if name == "TodoWrite"
                    && let Some(todos) = get(i, "todos").and_then(Value::as_array)
                {
                    self.r.said.todos = todos
                        .iter()
                        .map(|x| PlanEntry {
                            c: get(x, "content").cloned(),
                            s: get(x, "status").cloned(),
                        })
                        .collect();
                    self.r.said.todos_place = Some(place.clone());
                }
                if name.ends_with("wrap_up") && truthy(get(i, "recap")) {
                    self.r.wraps.push(Wrap {
                        t,
                        text: display(get(i, "recap")),
                        ask: truthy(get(i, "ask")),
                        ask_text: js::text(get(i, "ask")).unwrap_or("").to_string(),
                        actions: labels_of(get(i, "actions")),
                        place: Some(place.clone()),
                    });
                }
                if crate::asks::is_question_tool(name) {
                    self.r.said.cards.extend(cards_of(i, t, &place));
                }
            }
        }
        if typ == "user" {
            for c in content_of(message) {
                if js::text(get(c, "type")) != Some("tool_result") {
                    continue;
                }
                let key = display(get(c, "tool_use_id"));
                let here = || Place::SessionLine {
                    file: at.file.to_string(),
                    line,
                };
                match self.pend.get(&key) {
                    Some(Pending::Usage) => self.r.ran.usage_result(c, t, &here()),
                    // a refused call did not run: its result says nothing of a commit or a check
                    Some(Pending::Shell(wait)) if !truthy(get(o, "toolDenialKind")) => {
                        let wait = *wait;
                        self.pend.remove(&key);
                        self.r.ran.shell_result(wait, c, t, &here());
                    }
                    _ => {}
                }
                if let Some(Pending::Start(k)) = self.pend.get(&key) {
                    let txt = match get(c, "content") {
                        Some(Value::String(s)) => s.clone(),
                        Some(v) => v.to_string(),
                        None => "undefined".to_string(),
                    };
                    if txt.contains("Started session")
                        && let Some(s) = self.r.starts.get_mut(*k)
                    {
                        s.ok = true;
                    }
                }
            }
        }
    }
}

// ---- What the screens quote (ts-S2) -----------------------------------------------------------------------------

/// The most of his messages kept, in UTF-16 units (the first page's first message is kept to 14,000).
const HUMAN_UNITS: usize = 14_000;
const FIRST_UNITS: usize = 14_000;

/// `message` with its system reminders taken out.
fn strip_reminders(s: &str) -> String {
    const OPEN: &str = "<system-reminder>";
    const CLOSE: &str = "</system-reminder>";
    let mut out = String::new();
    let mut rest = s;
    while let Some((before, after)) = rest.split_once(OPEN) {
        out.push_str(before);
        rest = after.split_once(CLOSE).map_or("", |(_, tail)| tail);
    }
    out.push_str(rest);
    out
}

/// A message's words: its text parts joined by a space, system reminders out, trimmed, at most `units` UTF-16 units.
fn message_words(message: Option<&Value>, units: usize) -> String {
    let mut parts: Vec<&str> = Vec::new();
    match message.and_then(|m| get(m, "content")) {
        Some(Value::String(s)) => parts.push(s),
        Some(Value::Array(items)) => {
            for p in items {
                match p {
                    Value::String(s) => parts.push(s),
                    _ if js::text(get(p, "type")) == Some("text") => {
                        parts.extend(js::text(get(p, "text")));
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    js::slice16(js::trim(&strip_reminders(&parts.join(" "))), units)
}

/// The labels of a list of answers or options: a string is its own label, an object's `label`, else its `action`.
fn labels_of(list: Option<&Value>) -> Vec<String> {
    list.and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|x| match x {
                    Value::String(s) => Some(s.clone()),
                    _ => js::text(get(x, "label"))
                        .or_else(|| js::text(get(x, "action")))
                        .map(str::to_string),
                })
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// The question cards of one question-tool call: one per question, each with its options.
fn cards_of(i: &Value, t: f64, place: &Place) -> Vec<Card> {
    let card = |q: &Value| Card {
        t,
        question: js::text(get(q, "question")).unwrap_or("").to_string(),
        options: labels_of(get(q, "options")),
        place: Some(place.clone()),
    };
    match get(i, "questions").and_then(Value::as_array) {
        Some(qs) if !qs.is_empty() => qs
            .iter()
            .map(card)
            .filter(|c| !c.question.is_empty())
            .collect(),
        _ => Some(card(i))
            .filter(|c| !c.question.is_empty())
            .into_iter()
            .collect(),
    }
}

fn put_opt_place(e: &mut Enc, p: Option<&Place>) {
    e.bool(p.is_some());
    if let Some(p) = p {
        put_place(e, p);
    }
}

fn take_opt_place(d: &mut Dec<'_>) -> Option<Option<Place>> {
    if d.bool()? {
        take_place(d).map(Some)
    } else {
        Some(None)
    }
}

fn put_said(e: &mut Enc, s: Option<&Said>) {
    e.bool(s.is_some());
    if let Some(s) = s {
        e.f64(s.t);
        e.str(&s.text);
        put_opt_place(e, s.place.as_ref());
    }
}

fn take_said(d: &mut Dec<'_>) -> Option<Option<Said>> {
    if d.bool()? {
        Some(Some(Said {
            t: d.f64()?,
            text: d.str()?,
            place: take_opt_place(d)?,
        }))
    } else {
        Some(None)
    }
}

fn put_facts(e: &mut Enc, f: &SaidFacts) {
    put_said(e, f.first.as_ref());
    put_said(e, f.last_human.as_ref());
    e.len(f.cards.len());
    for c in &f.cards {
        e.f64(c.t);
        e.str(&c.question);
        e.strs(&c.options);
        put_opt_place(e, c.place.as_ref());
    }
    e.len(f.todos.len());
    for p in &f.todos {
        e.value(p.c.as_ref());
        e.value(p.s.as_ref());
    }
    put_opt_place(e, f.todos_place.as_ref());
    put_opt_place(e, f.plan_place.as_ref());
}

fn take_facts(d: &mut Dec<'_>) -> Option<SaidFacts> {
    Some(SaidFacts {
        first: take_said(d)?,
        last_human: take_said(d)?,
        cards: d.list(|d| {
            Some(Card {
                t: d.f64()?,
                question: d.str()?,
                options: d.strs()?,
                place: take_opt_place(d)?,
            })
        })?,
        todos: d.list(|d| {
            Some(PlanEntry {
                c: d.value()?,
                s: d.value()?,
            })
        })?,
        todos_place: take_opt_place(d)?,
        plan_place: take_opt_place(d)?,
    })
}

// ---- The fold in the cache file (`cache.rs`): written and read back field by field, in this order --------------------

fn put_place(e: &mut Enc, p: &Place) {
    if let Place::SessionLine { file, line } = p {
        e.bool(true);
        e.str(file);
        e.u64(*line);
    } else {
        e.bool(false);
        e.opt_str(serde_json::to_string(p).ok().as_deref());
    }
}

fn take_place(d: &mut Dec<'_>) -> Option<Place> {
    if d.bool()? {
        Some(Place::SessionLine {
            file: d.str()?,
            line: d.u64()?,
        })
    } else {
        serde_json::from_str(&d.opt_str()??).ok()
    }
}

const VIAS: [LaunchVia; 4] = [
    LaunchVia::Launch,
    LaunchVia::Fork,
    LaunchVia::Clear,
    LaunchVia::Compact,
];

fn put_marks(e: &mut Enc, v: &[(f64, String)]) {
    e.len(v.len());
    for (t, h) in v {
        e.f64(*t);
        e.str(h);
    }
}

fn take_marks(d: &mut Dec<'_>) -> Option<Vec<(f64, String)>> {
    d.list(|d| Some((d.f64()?, d.str()?)))
}

/// A transcript as the fold holds it: its `tokens` and `visits` are made by [`Fold::finish`], not kept.
fn put_transcript(e: &mut Enc, r: &Transcript) {
    e.f64(r.t0);
    e.f64(r.t1);
    for s in [&r.title, &r.model, &r.cwd, &r.launched_by] {
        e.str(s);
    }
    e.len(r.launches.len());
    for l in &r.launches {
        e.len(VIAS.iter().position(|v| *v == l.via).unwrap_or(0));
        e.str(&l.id);
        e.str(&l.started);
        put_place(e, &l.place);
    }
    e.u64(r.launches_other);
    e.bool(r.first_message.is_some());
    if let Some(m) = &r.first_message {
        e.bool(m.typed_by_you);
        put_place(e, &m.place);
    }
    e.len(r.starts.len());
    for s in &r.starts {
        e.f64(s.t);
        e.str(&s.title);
        e.bool(s.ok);
    }
    e.f64s(&r.agents);
    e.len(r.agent_calls.len());
    for c in &r.agent_calls {
        e.str(&c.id);
        e.f64(c.t);
        e.str(&c.description);
        put_place(e, &c.place);
    }
    e.len(r.wrote.len());
    for (path, t, tool) in &r.wrote {
        e.str(path);
        e.f64(*t);
        e.str(tool);
    }
    e.len(r.read.len());
    for (path, t, tool) in &r.read {
        e.str(path);
        e.f64(*t);
        e.str(tool);
    }
    e.f64s(&r.calls);
    e.len(r.plan.len());
    for p in &r.plan {
        e.value(p.c.as_ref());
        e.value(p.s.as_ref());
    }
    e.len(r.steps.len());
    for (t, c) in &r.steps {
        e.f64(*t);
        e.value(c.as_ref());
    }
    e.len(r.wraps.len());
    for w in &r.wraps {
        e.f64(w.t);
        e.str(&w.text);
        e.bool(w.ask);
        e.str(&w.ask_text);
        e.strs(&w.actions);
        put_opt_place(e, w.place.as_ref());
    }
    e.f64s(&r.humans);
    put_facts(e, &r.said);
    put_marks(e, &r.deny_t);
    put_marks(e, &r.hook_fail_t);
    e.opt_str(r.last_stop.as_deref());
    e.len(r.hooks_fired.len());
    for (t, ev, c, res) in &r.hooks_fired {
        e.f64(*t);
        e.str(ev);
        e.str(c);
        e.str(res);
    }
    e.len(r.uses.len());
    for (k, u) in &r.uses {
        e.str(k);
        for x in u {
            e.f64(*x);
        }
    }
    crate::refusals::put_ran(e, &r.ran);
}

fn take_transcript(d: &mut Dec<'_>) -> Option<Transcript> {
    Some(Transcript {
        t0: d.f64()?,
        t1: d.f64()?,
        title: d.str()?,
        model: d.str()?,
        cwd: d.str()?,
        launched_by: d.str()?,
        launches: d.list(|d| {
            Some(Launch {
                via: *VIAS.get(d.len()?)?,
                id: d.str()?,
                started: d.str()?,
                place: take_place(d)?,
            })
        })?,
        launches_other: d.u64()?,
        first_message: if d.bool()? {
            Some(FirstMessage {
                typed_by_you: d.bool()?,
                place: take_place(d)?,
            })
        } else {
            None
        },
        starts: d.list(|d| {
            Some(StartCall {
                t: d.f64()?,
                title: d.str()?,
                ok: d.bool()?,
            })
        })?,
        agents: d.f64s()?,
        agent_calls: d.list(|d| {
            Some(AgentCall {
                id: d.str()?,
                t: d.f64()?,
                description: d.str()?,
                place: take_place(d)?,
            })
        })?,
        wrote: d.list(|d| Some((d.str()?, d.f64()?, wrote_tool(&d.str()?)?)))?,
        read: d.list(|d| Some((d.str()?, d.f64()?, read_tool(&d.str()?)?)))?,
        calls: d.f64s()?,
        plan: d.list(|d| {
            Some(PlanEntry {
                c: d.value()?,
                s: d.value()?,
            })
        })?,
        steps: d.list(|d| Some((d.f64()?, d.value()?)))?,
        wraps: d.list(|d| {
            Some(Wrap {
                t: d.f64()?,
                text: d.str()?,
                ask: d.bool()?,
                ask_text: d.str()?,
                actions: d.strs()?,
                place: take_opt_place(d)?,
            })
        })?,
        humans: d.f64s()?,
        said: take_facts(d)?,
        tokens: 0.0,
        deny_t: take_marks(d)?,
        hook_fail_t: take_marks(d)?,
        last_stop: d.opt_str()?,
        hooks_fired: d.list(|d| Some((d.f64()?, d.str()?, d.str()?, d.str()?)))?,
        uses: d
            .list(|d| Some((d.str()?, [d.f64()?, d.f64()?, d.f64()?, d.f64()?])))?
            .into_iter()
            .collect(),
        visits: Vec::new(),
        ran: crate::refusals::take_ran(d)?,
    })
}

impl Fold {
    /// Writes the fold into the cache file.
    pub(crate) fn put(&self, e: &mut Enc) {
        put_transcript(e, &self.r);
        e.len(self.usage.len());
        for (k, v) in &self.usage {
            e.str(k);
            e.f64(*v);
        }
        e.len(self.pend.len());
        for (k, p) in &self.pend {
            e.str(k);
            match p {
                Pending::Usage => e.len(0),
                Pending::Start(n) => {
                    e.len(1);
                    e.len(*n);
                }
                Pending::Shell(ShellWait::Commit) => e.len(2),
                Pending::Shell(ShellWait::Check(n)) => {
                    e.len(3);
                    e.len(*n);
                }
            }
        }
        e.opt_str(self.cur.as_deref());
        e.len(self.raw_calls.len());
        for c in &self.raw_calls {
            e.f64(c.t);
            e.opt_str(c.mid.as_deref());
            e.str(&c.place);
        }
        e.len(self.msgs.len());
        for (id, m) in &self.msgs {
            e.str(id);
            e.f64(m.t);
            e.opt_str(m.place.as_deref());
        }
        e.bool(self.first_text);
        e.u64(self.lines);
    }

    /// Reads back a fold written by [`Self::put`].
    pub(crate) fn take(d: &mut Dec<'_>) -> Option<Self> {
        let r = take_transcript(d)?;
        let usage = d.list(|d| Some((d.str()?, d.f64()?)))?;
        let pend = d.list(|d| {
            let k = d.str()?;
            let p = match d.len()? {
                0 => Pending::Usage,
                1 => Pending::Start(d.len()?),
                2 => Pending::Shell(ShellWait::Commit),
                3 => Pending::Shell(ShellWait::Check(d.len()?)),
                _ => return None,
            };
            Some((k, p))
        })?;
        let cur = d.opt_str()?;
        let raw_calls = d.list(|d| {
            Some(RawCall {
                t: d.f64()?,
                mid: d.opt_str()?,
                place: d.str()?,
            })
        })?;
        let msgs: Vec<(String, Msg)> = d.list(|d| {
            Some((
                d.str()?,
                Msg {
                    t: d.f64()?,
                    place: d.opt_str()?,
                },
            ))
        })?;
        let msg_ix = msgs
            .iter()
            .enumerate()
            .map(|(k, (id, _))| (id.clone(), k))
            .collect();
        Some(Self {
            r,
            usage: usage.into_iter().collect(),
            pend: pend.into_iter().collect(),
            cur,
            raw_calls,
            msgs,
            msg_ix,
            first_text: d.bool()?,
            lines: d.u64()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::embedded::parts_index;
    use serde_json::json;

    #[test]
    fn a_text_breaks_into_path_tokens() {
        assert_eq!(line_text("a\\b c"), "a/b\na/b/\nc\nc/");
    }

    #[test]
    fn the_word_before_a_colon_is_read() {
        assert_eq!(word_before_colon("refute: the plan"), Some("refute"));
        assert_eq!(word_before_colon("Refute: x"), None);
        assert_eq!(word_before_colon(": x"), None);
        assert_eq!(word_before_colon(""), None);
    }

    #[test]
    fn a_helper_kind_places_the_call() {
        assert_eq!(kind_place("test", false), "S4.0");
        assert_eq!(kind_place("review", false), "S4.2");
        assert_eq!(kind_place("review", true), "G.2");
        assert_eq!(kind_place("build", false), "S3.2");
        assert_eq!(
            kind_of(&json!({"description": "collect: notes"})),
            "collect"
        );
        assert_eq!(kind_of(&json!({"subagent_type": "lean-build"})), "build");
    }

    #[test]
    fn a_commit_moves_to_landing() {
        let px = parts_index();
        let ctx = TranscriptCtx::default();
        let moved = px
            .as_ref()
            .map(|px| place_call("Bash", &json!({"command": "git commit -m x"}), &ctx, px));
        assert!(matches!(moved, Ok(Some(ref p)) if p == "S5.1"));
    }

    #[test]
    fn a_plan_advances() {
        let mut r = Transcript::default();
        update_plan(
            &mut r,
            &json!({"items": [{"content": "a", "status": "in_progress"}, {"content": "b", "status": "pending"}]}),
            1.0,
        );
        update_plan(&mut r, &json!({"advance": true}), 2.0);
        assert_eq!(r.steps.len(), 2);
        assert!(r.plan.get(1).is_some_and(is_in_progress));
    }

    #[test]
    fn visits_merge_calls_at_one_place() {
        let calls = vec![
            RawCall {
                t: 1000.0,
                mid: Some("m".to_string()),
                place: "S1.1".to_string(),
            },
            RawCall {
                t: 2000.0,
                mid: Some("m".to_string()),
                place: "S1.1".to_string(),
            },
        ];
        let msgs = vec![(
            "m".to_string(),
            Msg {
                t: 1000.0,
                place: None,
            },
        )];
        let usage = HashMap::from([("m".to_string(), 10.0)]);
        let v = visits_of(&calls, &msgs, &usage);
        assert_eq!(v.len(), 1);
        assert!(
            v.first()
                .is_some_and(|x| js::feq(x.tokens, 10.0) && js::feq(x.calls, 2.0))
        );
    }

    #[test]
    fn a_missing_transcript_is_empty() {
        let px = parts_index();
        let mut d = Diag::default();
        let t = px.as_ref().map(|px| {
            read_transcript(
                Path::new("no-such-file.jsonl"),
                &TranscriptCtx::default(),
                px,
                &mut d,
            )
        });
        assert!(t.is_ok_and(|t| t.calls.is_empty()));
    }

    /// A made-up transcript in a folder of its own under the system's temp folder; the folder is removed after.
    fn read_lines(name: &str, lines: &[&str]) -> Option<(Transcript, String, u64)> {
        let dir =
            std::env::temp_dir().join(format!("fp-r2-transcript-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).ok()?;
        let path = dir.join("a.jsonl");
        std::fs::write(&path, lines.join("\n")).ok()?;
        let px = parts_index().ok()?;
        let mut d = Diag::default();
        let t = read_transcript(&path, &TranscriptCtx::default(), &px, &mut d);
        std::fs::remove_dir_all(&dir).ok()?;
        Some((t, display_path(&path), d.skipped))
    }

    fn at(file: &str, line: u64) -> Place {
        Place::SessionLine {
            file: file.to_string(),
            line,
        }
    }

    fn tool_line(id: &str, name: &str, input: &Value) -> String {
        json!({"type": "assistant", "timestamp": "2026-12-01T10:00:00.000Z",
               "message": {"id": format!("m{id}"), "role": "assistant", "model": "claude-x",
                           "content": [{"type": "tool_use", "id": id, "name": name, "input": input}],
                           "stop_reason": "tool_use"}})
        .to_string()
    }

    #[test]
    fn a_write_to_an_unnamed_file_is_kept() {
        let line = tool_line("u1", "Write", &json!({"file_path": "C:/x/report.md"}));
        let got = read_lines("wrote", &[&line]);
        assert!(got.is_some());
        let Some((t, _, _)) = got else {
            return;
        };
        let at_ms = js::ms_of(Some(&json!("2026-12-01T10:00:00.000Z")));
        assert_eq!(
            t.wrote,
            vec![("C:/x/report.md".to_string(), at_ms, "Write")]
        );
        // the parts index names no part for it, so nothing else counts it
        assert!(t.uses.values().all(|u| js::feq(u[1], 0.0)));
    }

    #[test]
    fn an_edit_and_a_shell_redirect_are_kept_by_path_and_the_null_device_is_not() {
        let edit = tool_line("u1", "Edit", &json!({"file_path": "/home/a/notes.txt"}));
        let nb = tool_line(
            "u2",
            "NotebookEdit",
            &json!({"notebook_path": "/n/b.ipynb"}),
        );
        let sh = tool_line(
            "u3",
            "Bash",
            &json!({"command": "echo hi > /tmp/out.txt && ls > /dev/null"}),
        );
        let got = read_lines("wrote2", &[&edit, &nb, &sh]);
        assert!(got.is_some());
        let Some((t, _, _)) = got else {
            return;
        };
        let seen: Vec<(&str, &str)> = t.wrote.iter().map(|(p, _, k)| (p.as_str(), *k)).collect();
        assert_eq!(
            seen,
            vec![
                ("/home/a/notes.txt", "Edit"),
                ("/n/b.ipynb", "NotebookEdit"),
                ("/tmp/out.txt", "shell"),
            ]
        );
    }

    #[test]
    fn an_agent_call_keeps_its_id_description_and_line() {
        let a = tool_line("toolu_a", "Agent", &json!({"description": "Collect texts"}));
        let b = tool_line("toolu_b", "Task", &json!({"prompt": "no description"}));
        let got = read_lines("agents", &[&a, &b]);
        assert!(got.is_some());
        let Some((t, file, _)) = got else {
            return;
        };
        let got: Vec<(&str, &str, &Place)> = t
            .agent_calls
            .iter()
            .map(|c| (c.id.as_str(), c.description.as_str(), &c.place))
            .collect();
        let (p1, p2) = (at(&file, 1), at(&file, 2));
        assert_eq!(
            got,
            vec![("toolu_a", "Collect texts", &p1), ("toolu_b", "", &p2)]
        );
    }

    #[test]
    fn launch_fork_clear_and_compact_are_read_with_their_line() {
        let got = read_lines(
            "vias",
            &[
                r#"{"type":"custom-title","customTitle":"x","sessionId":"B"}"#,
                "",
                r#"{"type":"derived-from","sessionId":"B","sessions":[{"via":"launch","id":"A","started":"B"},{"via":"fork","id":"F","started":"B"}]}"#,
                "not json",
                r#"{"type":"derived-from","sessionId":"B","sessions":[{"via":"clear","id":"C"},{"via":"compact","id":"D","started":"B"},{"via":"other","id":"E"}]}"#,
            ],
        );
        assert!(got.is_some());
        let Some((t, file, skipped)) = got else {
            return;
        };
        let want = vec![
            Launch {
                via: LaunchVia::Launch,
                id: "A".to_string(),
                started: "B".to_string(),
                place: at(&file, 3),
            },
            Launch {
                via: LaunchVia::Fork,
                id: "F".to_string(),
                started: "B".to_string(),
                place: at(&file, 3),
            },
            Launch {
                via: LaunchVia::Clear,
                id: "C".to_string(),
                started: String::new(),
                place: at(&file, 5),
            },
            Launch {
                via: LaunchVia::Compact,
                id: "D".to_string(),
                started: "B".to_string(),
                place: at(&file, 5),
            },
        ];
        assert_eq!(t.launches, want);
        assert_eq!(t.launches_other, 1);
        assert_eq!(t.launched_by, "A");
        assert_eq!(skipped, 1);
        assert!(!file.contains('\\'));
    }

    #[test]
    fn the_first_message_is_marked_as_typed_by_him_or_not() {
        let typed = read_lines(
            "typed",
            &[
                r#"{"type":"user","isMeta":true,"turnOrigin":"human","message":{"content":"meta"}}"#,
                r#"{"type":"user","message":{"content":[{"type":"tool_result","content":"r"}]}}"#,
                r#"{"type":"user","turnOrigin":"human","message":{"content":"go"}}"#,
                r#"{"type":"user","message":{"content":"later"}}"#,
            ],
        );
        assert!(typed.as_ref().is_some_and(|(t, file, _)| t.first_message
            == Some(FirstMessage {
                typed_by_you: true,
                place: at(file, 3)
            })));
        let by_origin = read_lines(
            "origin",
            &[r#"{"type":"user","turnOrigin":"","origin":"human","message":{"content":"go"}}"#],
        );
        assert!(by_origin.as_ref().is_some_and(|(t, _, _)| {
            t.first_message
                .as_ref()
                .is_some_and(|m| m.typed_place().is_some())
        }));
        let told = read_lines(
            "told",
            &[
                r#"{"type":"user","message":{"content":"you were started"}}"#,
                r#"{"type":"user","turnOrigin":"human","message":{"content":"go"}}"#,
            ],
        );
        assert!(told.as_ref().is_some_and(|(t, file, _)| {
            t.first_message
                == Some(FirstMessage {
                    typed_by_you: false,
                    place: at(file, 1),
                })
                && t.first_message
                    .as_ref()
                    .is_some_and(|m| m.typed_place().is_none())
        }));
    }

    fn user_line(origin: &str, text: &str) -> String {
        json!({"type": "user", "timestamp": "2026-12-01T10:00:00.000Z", "turnOrigin": origin,
               "message": {"role": "user", "content": text}})
        .to_string()
    }

    #[test]
    fn a_report_keeps_its_question_its_offered_answers_and_its_line() {
        let wrap = tool_line(
            "w1",
            "mcp__ccd_turn__wrap_up",
            &json!({"recap": "Built it.", "ask": "Start P0?",
                    "actions": [{"label": "Yes, start P0"}, {"action": "Not yet"}, "Later"]}),
        );
        let got = read_lines("wrapask", &[&user_line("human", "go"), &wrap]);
        assert!(got.is_some());
        let Some((t, file, _)) = got else {
            return;
        };
        assert_eq!(t.wraps.len(), 1);
        let w = t.wraps.first();
        assert_eq!(w.map(|w| w.text.as_str()), Some("Built it."));
        assert_eq!(w.map(|w| w.ask_text.as_str()), Some("Start P0?"));
        assert_eq!(
            w.map(|w| w.actions.clone()),
            Some(vec![
                "Yes, start P0".to_string(),
                "Not yet".to_string(),
                "Later".to_string()
            ])
        );
        assert_eq!(w.and_then(|w| w.place.clone()), Some(at(&file, 2)));
    }

    #[test]
    fn a_question_card_keeps_its_options_in_order() {
        let card = tool_line(
            "q1",
            "AskUserQuestion",
            &json!({"questions": [{"question": "Which store?",
                    "options": [{"label": "Local"}, {"label": "Shared"}]}]}),
        );
        let got = read_lines("card", &[&card]);
        assert!(got.is_some());
        let Some((t, file, _)) = got else {
            return;
        };
        let c = t.said.cards.first();
        assert_eq!(t.said.cards.len(), 1);
        assert_eq!(c.map(|c| c.question.as_str()), Some("Which store?"));
        assert_eq!(
            c.map(|c| c.options.clone()),
            Some(vec!["Local".to_string(), "Shared".to_string()])
        );
        assert_eq!(c.and_then(|c| c.place.clone()), Some(at(&file, 1)));
    }

    #[test]
    fn his_first_and_last_words_are_kept_without_system_reminders() {
        let first = r#"{"type":"user","timestamp":"2026-12-01T09:00:00.000Z","turnOrigin":"human","message":{"content":[{"type":"text","text":"Start the build. <system-reminder>hidden</system-reminder>"}]}}"#;
        let result = r#"{"type":"user","timestamp":"2026-12-01T09:30:00.000Z","message":{"content":[{"type":"tool_result","tool_use_id":"x","content":"ok"}]}}"#;
        let last = r#"{"type":"user","timestamp":"2026-12-01T10:00:00.000Z","turnOrigin":"human","message":{"content":"Now stop."}}"#;
        let got = read_lines("words", &[first, result, last]);
        assert!(got.is_some());
        let Some((t, file, _)) = got else {
            return;
        };
        let f = t.said.first.as_ref();
        assert_eq!(f.map(|f| f.text.as_str()), Some("Start the build."));
        assert_eq!(f.and_then(|f| f.place.clone()), Some(at(&file, 1)));
        let l = t.said.last_human.as_ref();
        assert_eq!(l.map(|l| l.text.as_str()), Some("Now stop."));
        assert_eq!(l.and_then(|l| l.place.clone()), Some(at(&file, 3)));
        assert_eq!(
            l.map(|l| l.t),
            Some(js::ms_of(Some(&json!("2026-12-01T10:00:00.000Z"))))
        );
    }

    #[test]
    fn a_task_list_is_kept_as_it_was_last_written() {
        let one = tool_line(
            "t1",
            "TodoWrite",
            &json!({"todos": [{"content": "a", "status": "in_progress"}, {"content": "b", "status": "pending"}]}),
        );
        let two = tool_line(
            "t2",
            "TodoWrite",
            &json!({"todos": [{"content": "a", "status": "completed"}, {"content": "b", "status": "in_progress"}]}),
        );
        let got = read_lines("todos", &[&one, &two]);
        assert!(got.is_some());
        let Some((t, file, _)) = got else {
            return;
        };
        assert_eq!(t.said.todos.len(), 2);
        assert_eq!(
            t.said.todos.iter().map(|p| p.s.clone()).collect::<Vec<_>>(),
            vec![Some(json!("completed")), Some(json!("in_progress"))]
        );
        assert_eq!(t.said.todos_place, Some(at(&file, 2)));
    }
}
