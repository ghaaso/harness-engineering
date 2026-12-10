//! Step 4's gate and lanes 1 and 3 (part 2; section 5; rule 1; D102; 4-S5). The gate is a program and the first
//! turn: a session answers the questions of kind and names the areas, a program reads the codebase and picks the
//! lane. Lanes 1 and 3 use the pipeline's parts (`pipe4`); they add none.

use crate::check::{clone_dir, remove};
use crate::check4::{Checked, Ctx};
use crate::config::Config;
use crate::dispatch4::{self, Ctl, Free, Halt, Policy, Slot, Work};
use crate::gosort::{self, safe};
use crate::lang4::Code;
use crate::memory4::{self, Memory};
use crate::pipe4::{self, Ask, Asker, Knobs, LANE1, Pipe, Script};
use crate::session::{Mode, Out};
use crate::step2;
use crate::util::{Res, cmd, last_json, now, read, uuid, write};
use crate::work4;
use serde_json::{Value, json};
use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The three lanes (section 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lane {
    One,
    Pipeline,
    Search,
}

impl Lane {
    const fn name(self) -> &'static str {
        match self {
            Self::One => "1",
            Self::Pipeline => "2",
            Self::Search => "3",
        }
    }
}

/// What the gate knows: the first turn's answers, and the program's facts about the codebase.
#[derive(Debug, Clone, Default)]
pub(crate) struct GateRead {
    /// The areas the first turn expects the job to change.
    pub(crate) areas: Vec<String>,
    /// The job's worth is judgment: no check tells a right result from a wrong one.
    pub(crate) judgment: bool,
    /// The shared decisions can be written before the work is divided.
    pub(crate) joins_first: bool,
    pub(crate) target_known: bool,
    /// A failing case, `(test file, test name)`, that fails at the start (the program tried it).
    pub(crate) failing: Option<(String, String)>,
    /// Where the target may be (lane 3's starting areas).
    pub(crate) candidates: Vec<String>,
    /// The program: the codebase has tests.
    pub(crate) tests: bool,
    /// The program: the kit can bring a check (syntax, format, build or types).
    pub(crate) can_bring: bool,
    pub(crate) why: String,
    pub(crate) note: String,
}

/// Rule 1 (`4-lanes`): the lane, by kind and then by size, with the reason.
pub(crate) fn lane(g: &GateRead) -> (Lane, &'static str) {
    if !g.tests && !g.can_bring {
        return (Lane::One, "no check exists and the kit can bring none (section 5, compiler's note)");
    }
    if g.judgment {
        return (Lane::One, "a job whose worth is judgment");
    }
    if !g.target_known {
        return if g.failing.is_some() || g.tests {
            (Lane::Search, "the target is found while working, and a signal selects")
        } else {
            (Lane::One, "the target is not known and nothing selects (section 5)")
        };
    }
    if g.areas.len() <= 1 {
        return (Lane::One, "a small job: the estimate names one area");
    }
    if !g.joins_first {
        return (Lane::One, "the shared decisions cannot be written before the split");
    }
    (Lane::Pipeline, "the shared decisions can be written first and the places checked")
}

/// What every lane of one run shares.
pub(crate) struct Job {
    pub(crate) ctx: Arc<Ctx>,
    pub(crate) asker: Arc<dyn Asker>,
    pub(crate) kn: Knobs,
    pub(crate) request: String,
    /// The run's folder; each lane works in its own folder under it.
    pub(crate) dir: PathBuf,
    pub(crate) out: PathBuf,
    pub(crate) user_template: Option<PathBuf>,
    pub(crate) sessions: usize,
    pub(crate) checks: usize,
    pub(crate) memory: Memory,
    pub(crate) co: BTreeMap<String, BTreeMap<String, usize>>,
}

impl Job {
    fn code(&self) -> &Code {
        &self.ctx.code
    }

    /// The map's model outlet: the ranked, bounded part, with memory and the history of joint change beside it.
    fn map(&self, root: &Path) -> String {
        let words = crate::plan3::request_words(&self.request);
        let areas: Vec<String> = self.code().areas(root).into_iter().filter(|a| words.iter().any(|w| a.to_lowercase().contains(w.as_str()))).collect();
        format!("{}\n\n{}", self.code().map_text(root, &self.request, self.kn.map_bound), memory4::text(&self.memory, &self.co, &areas)).trim_end().to_owned()
    }
}

fn session_rec(kind: &str, label: &str, o: &Out) -> Value {
    json!({"kind": kind, "label": label, "session": o.session_id, "stop": step2::stop_of(o), "usage": o.usage().json(), "out": o.json()})
}

fn tokens(sessions: &[Value]) -> u64 {
    sessions.iter().map(|s| step2::usage_json(s.get("usage").unwrap_or(&Value::Null)).sum()).fold(0, u64::saturating_add)
}

/// A copy of `from` at `to`, writable.
fn copy(from: &Path, to: &Path) -> Res<()> {
    remove(to)?;
    if let Some(p) = to.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    clone_dir(from, to)?;
    cmd("chmod", &["-R", "u+w", &to.to_string_lossy()], None).map(drop)
}

// ---------------------------------------------------------------------------------------------------------------
// The gate.
// ---------------------------------------------------------------------------------------------------------------

const GATE_FORM: &str = "Answer with one fenced block tagged json, and nothing after it:\n\n```json\n\
{\"areas\": [\"<an area (folder) the job will change>\"],\n \"judgment\": <true when no program check can tell a right \
result from a wrong one, so the job's worth is a matter of judgment>,\n \"joins_first\": <true when the decisions \
several places share (names, signatures, data shapes) can be written down before the work is divided>,\n \
\"target_known\": <true when it is known which code must change; false when it must be found while working>,\n \
\"failing_case\": {\"file\": \"<a test file>\", \"test\": \"<one test function in it that fails now and shows the \
target>\"} or null,\n \"candidates\": [\"<an area where the target may be, most likely first>\"],\n \
\"why\": \"<one or two sentences>\"}\n```";

fn gate_body(job: &Job, root: &Path, found: Option<&str>) -> String {
    let found = found.map_or_else(String::new, |f| format!("## Found while working\n\n{f}\n\n"));
    format!(
        "You are the gate of one job in this repository: you read the job before any work is done and answer a few \
         questions about its size and kind, which decide how the job is run. You do not plan it in detail and you \
         write nothing (your tools only read).\n\n## The request\n\n{}\n\n{found}## Part of the map\n\n{}\n\n{GATE_FORM}",
        job.request.trim(),
        job.map(root)
    )
}

fn parse_gate(text: &str) -> Result<GateRead, String> {
    let v = last_json(text).map_err(|e| if e.is_empty() { "Your answer has no ```json block.".to_owned() } else { format!("Your json block does not parse: {e}.") })?;
    let b = |k: &str| v.get(k).and_then(Value::as_bool).ok_or_else(|| format!("`{k}` must be true or false."));
    let list = |k: &str| v.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>()).ok_or_else(|| format!("`{k}` must be a list of areas."));
    let failing = match v.get("failing_case") {
        None | Some(Value::Null) => None,
        Some(f) => Some((
            f.get("file").and_then(Value::as_str).ok_or("`failing_case.file` is missing.")?.to_owned(),
            f.get("test").and_then(Value::as_str).ok_or("`failing_case.test` is missing.")?.to_owned(),
        )),
    };
    Ok(GateRead {
        areas: list("areas")?,
        judgment: b("judgment")?,
        joins_first: b("joins_first")?,
        target_known: b("target_known")?,
        failing,
        candidates: list("candidates")?,
        why: v.get("why").and_then(Value::as_str).unwrap_or_default().to_owned(),
        ..GateRead::default()
    })
}

/// The gate at `level` on the code at `root` (`found`: what a search found, when the job re-enters with its target
/// known). The first turn answers once, with one repair; then the program adds its facts and tries the failing case.
fn gate(job: &Job, root: &Path, found: Option<&str>, level: usize, sessions: &mut Vec<Value>) -> Res<GateRead> {
    let cwd = job.dir.join(format!("gate-{level}"));
    copy(root, &cwd)?;
    let halt = Halt::default();
    let sid = uuid()?;
    let label = format!("gate-{level}");
    let ask = Ask { kind: "gate", model_key: "planner_model", label: label.clone(), prompt: gate_body(job, root, found), mode: Mode::New(sid.clone()), cwd: cwd.clone() };
    let o = job.asker.ask(&ask, &halt)?;
    sessions.push(session_rec("gate", &label, &o));
    let mut g = match parse_gate(&o.result_text) {
        Ok(g) => g,
        Err(e) => {
            let fix = Ask { label: format!("{label}-repair"), prompt: format!("Your answer could not be used: {e}\n\nGive it again, corrected.\n\n{GATE_FORM}"), mode: Mode::Resume(sid), ..ask };
            let o = job.asker.ask(&fix, &halt)?;
            sessions.push(session_rec("gate", &fix.label, &o));
            parse_gate(&o.result_text).map_err(|e| format!("the gate's answer did not fit the form after one repair: {e}"))?
        }
    };
    remove(&cwd)?;
    let code = job.code();
    g.tests = !job.ctx.spec.no_tests && code.areas(root).iter().any(|a| code.files(root, a).iter().any(|f| memory4::is_test_file(code, f)));
    // shortcut: the kit reads Go and Python only, and brings at least syntax and format for both; a third language
    // without a reader would need this asked of its checks.
    g.can_bring = true;
    if found.is_some() {
        g.target_known = true;
        g.note = "re-entered after a search, with the target known (section 5)".to_owned();
    }
    if let Some((file, test)) = g.failing.clone() {
        let text = read(&root.join(&file)).unwrap_or_default();
        let c = job.ctx.accept(&job.ctx.folder(&format!("gate-{level}-signal")), root, &BTreeMap::new(), &[(file.clone(), text.clone(), vec![test.clone()])], &halt)?;
        if text.is_empty() || c.run.passed {
            g.note = format!("the failing case `{test}` in `{file}` does not fail at the start, so it is no signal");
            g.failing = None;
        }
    }
    Ok(g)
}

fn gate_json(g: &GateRead, l: Lane, why: &str) -> Value {
    json!({"areas": g.areas, "judgment": g.judgment, "joins_first": g.joins_first, "target_known": g.target_known,
        "failing": g.failing, "candidates": g.candidates, "tests": g.tests, "can_bring": g.can_bring, "why_session": g.why,
        "note": g.note, "lane": l.name(), "why": why})
}

// ---------------------------------------------------------------------------------------------------------------
// Lane 1: one long-lived session.
// ---------------------------------------------------------------------------------------------------------------

fn lane1_body(job: &Job, start: &Path, plan: Option<&Value>, note: Option<&str>) -> String {
    let plan = plan.map_or_else(String::new, |p| {
        format!("## The top plan\n\nA planner wrote this plan for the job. It lies in one area, so the job came to one session (rule 1). Use it as a guide; you may depart from it.\n\n```json\n{p:#}\n```\n\n")
    });
    let note = note.map_or_else(String::new, |n| format!("## Found before you\n\n{n}\n\n"));
    let conv = if job.kn.conv.is_empty() { "those of the code around the change".to_owned() } else { job.kn.conv.join(", ") };
    format!(
        "You do this job alone, from start to end, in this folder (a copy of the repository): read, write the change, \
         and run what you need.\n\n## The request\n\n{}\n\n{plan}{note}## Part of the map (made by programs: ranked by \
         the request's words and bounded; read the rest yourself)\n\n{}\n\n## How you work\n\n\
         - Run long commands (builds, test runs) in the background, and go on with the next ready work while they run.\n\
         - If you are blocked on an open question, write a comment `{} <the question>` where it applies and go on past \
         it. Before you end, settle each one you can and remove its comment: one left in the code fails the hand-back.\n\
         - Write only in this folder; nothing outside it can be written, and there is no network.\n\
         - The conventions: {conv}.\n\n## What the kit does when you end\n\n\
         A reviewer with a clean window may read your change and advise you once. Then the kit runs the whole check on \
         exactly your result ({}); a failure comes back to you. Then your change goes to the user's code in one step.\n\n\
         When you are done, answer in a few lines: what you changed, and what you did not do.",
        job.request.trim(),
        job.map(start),
        work4::MARKER,
        if job.ctx.spec.no_tests { "syntax, format and build: this repository has no tests (A13)" } else { "format, build and types, and the tests, with the failures that were there before set aside" }
    )
}

/// The hand-back gate (part 11) for a result folder: a marker fails it; otherwise the user's code at `dir/user` is
/// changed in one step and the earlier state kept.
fn hand_back(job: &Job, dir: &Path, result: &Path) -> Res<Value> {
    let files = work4::changed_files(&job.ctx.fixed, result)?;
    let marks = work4::markers(result, &files);
    if !marks.is_empty() {
        return Ok(json!({"handed_back": false, "why": "a marker is left in the result (4-marker)", "markers": marks, "files": files}));
    }
    let user = dir.join("user");
    if !user.exists() {
        return Ok(json!({"handed_back": false, "why": "no user's code in this run", "files": files}));
    }
    work4::hand_back(result, &job.ctx.fixed, &user, &dir.join("user-kept"), &dir.join("user-next"), &files)
}

/// Lane 1 from the code at `start`: one session with a packet made by a program; one helper that reads and
/// advises; the whole check on exactly the result, in rounds; the hand-back.
fn lane1(job: &Job, start: &Path, plan: Option<&Value>, note: Option<&str>) -> Res<Value> {
    let t0 = now();
    let dir = job.dir.join("one");
    remove(&dir)?;
    let work = dir.join("work");
    copy(start, &work)?;
    if let Some(t) = &job.user_template {
        copy(t, &dir.join("user"))?;
        write(&dir.join("user/kit2-user-note.txt"), "The user's own uncommitted work, made by the program before the job (4-OD12).\n")?;
    }
    let halt = Halt::default();
    let sid = uuid()?;
    let mut sessions = Vec::new();
    let mut n = 0usize;
    let mut say = |prompt: String, sessions: &mut Vec<Value>| -> Res<Option<String>> {
        n = n.saturating_add(1);
        let mode = if n == 1 { Mode::New(sid.clone()) } else { Mode::Resume(sid.clone()) };
        let label = format!("lane1-{n}");
        let o = job.asker.ask(&Ask { kind: LANE1, model_key: "lane1_model", label: label.clone(), prompt, mode, cwd: work.clone() }, &halt)?;
        sessions.push(session_rec(LANE1, &label, &o));
        Ok(step2::stop_of(&o))
    };
    let row = |ended: String, sessions: &[Value], lens: Value, wholes: Vec<Value>, hb: Value| {
        json!({"lane": "1", "ended": ended, "t0": t0, "t1": now(), "ms": now().saturating_sub(t0), "tokens": tokens(sessions),
            "sessions": sessions, "lens": lens, "wholes": wholes, "hand_back": hb, "user": dir.join("user"), "result": work})
    };
    if let Some(s) = say(lane1_body(job, start, plan, note), &mut sessions)? {
        return Ok(row(format!("stopped: lane 1's session stopped ({s})"), &sessions, Value::Null, Vec::new(), Value::Null));
    }
    // The helper (section 5: helpers only read, review and advise).
    let files = work4::changed_files(start, &work)?;
    let mut lens = Value::Null;
    if !files.is_empty() {
        let lcwd = dir.join("lens");
        copy(&work, &lcwd)?;
        let body = work4::lens_body(&job.request, &job.kn.conv, "the whole job (one session made it)", "The whole job is one place.\n", &pipe4::udiff(start, &work, &files));
        let o = job.asker.ask(&Ask { kind: "lens", model_key: "lens_model", label: "lens-one".to_owned(), prompt: body, mode: Mode::New(uuid()?), cwd: lcwd.clone() }, &halt)?;
        sessions.push(session_rec("lens", "lens-one", &o));
        remove(&lcwd)?;
        lens = last_json(&o.result_text).ok().and_then(|v| v.get("findings").cloned()).unwrap_or(Value::Null);
        if lens.as_array().is_some_and(|a| !a.is_empty()) {
            let m = format!(
                "A reviewer with a clean window read your change against the request. It only advises: act on what you agree \
                 with.\n\n```json\n{lens:#}\n```\n\nSay in one line per finding what you did."
            );
            if let Some(s) = say(m, &mut sessions)? {
                return Ok(row(format!("stopped: lane 1's session stopped ({s})"), &sessions, lens, Vec::new(), Value::Null));
            }
        }
    }
    // The whole check on exactly the result (part 11), in rounds (4-carry).
    let mut wholes = Vec::new();
    let mut round = 0usize;
    loop {
        let changed = work4::changed_files(&job.ctx.fixed, &work)?;
        let c = job.ctx.whole(&job.ctx.folder(&format!("one-whole-{round}")), &work, &changed, &halt)?;
        let brief = c.run.feedback();
        wholes.push(json!({"passed": c.run.passed, "ms": c.run.t1.saturating_sub(c.run.t0), "set_aside": c.set_aside, "brief": if c.run.passed { "" } else { brief.as_str() }}));
        if let Some(t) = c.timed_out {
            return Ok(row(format!("stopped: a whole check reached its limit ({t})"), &sessions, lens, wholes, Value::Null));
        }
        if c.run.passed {
            break;
        }
        round = round.saturating_add(1);
        if round >= job.kn.rounds {
            return Ok(row(format!("stopped: the final whole check failed after {} rounds: {brief}", job.kn.rounds), &sessions, lens, wholes, Value::Null));
        }
        if let Some(s) = say(format!("The kit's whole check failed on your result:\n\n{brief}\n\nFix it in this folder, then answer as before."), &mut sessions)? {
            return Ok(row(format!("stopped: lane 1's session stopped ({s})"), &sessions, lens, wholes, Value::Null));
        }
    }
    let hb = hand_back(job, &dir, &work)?;
    let ended = if hb.get("handed_back").and_then(Value::as_bool) == Some(true) {
        "done".to_owned()
    } else {
        format!("stopped: the hand-back failed: {}", hb.get("why").and_then(Value::as_str).unwrap_or_default())
    };
    Ok(row(ended, &sessions, lens, wholes, hb))
}

// ---------------------------------------------------------------------------------------------------------------
// Lane 3: search.
// ---------------------------------------------------------------------------------------------------------------

/// One variant: started from its own area's loaded site.
struct Variant {
    area: String,
    site: PathBuf,
    session: String,
    tries: usize,
    /// loading, asking, checking, failed, won, stopped.
    state: &'static str,
}

enum Pend {
    Loader(usize),
    Ask(usize, bool),
    Check(usize, bool),
}

enum Got {
    Session(Res<Out>),
    Checked(Res<Checked>),
}

/// Lane 3 as a policy on the engine: a loader and then a variant per starting area, side by side; each change through
/// the sorter's checks and then the signal; the first to pass wins and the others are stopped; the winner is
/// refined near itself (`4-search`).
struct Search<'a> {
    job: &'a Job,
    start: PathBuf,
    failing: Option<(String, String)>,
    vars: Vec<Variant>,
    pending: BTreeMap<String, Pend>,
    mail: Arc<Mutex<BTreeMap<String, Got>>>,
    todo: VecDeque<Work>,
    seq: usize,
    winner: Option<(usize, BTreeMap<String, String>)>,
    refined: Option<bool>,
    done: bool,
    sessions: Vec<Value>,
    events: Vec<Value>,
}

impl Search<'_> {
    fn id(&mut self, p: &str) -> String {
        self.seq = self.seq.saturating_add(1);
        format!("{p}{}", self.seq)
    }

    fn event(&mut self, what: &str, v: Value) {
        let mut e = serde_json::Map::new();
        e.insert("t".to_owned(), json!(now()));
        e.insert("what".to_owned(), json!(what));
        e.insert("detail".to_owned(), v);
        self.events.push(Value::Object(e));
    }

    fn ask(&mut self, ask: Ask, pend: Pend) {
        let id = self.id("s");
        let (asker, mail, wid) = (Arc::clone(&self.job.asker), Arc::clone(&self.mail), id.clone());
        let why = ask.kind.to_owned();
        let place = ask.label.clone();
        self.pending.insert(id.clone(), pend);
        self.todo.push_back(Work {
            id,
            slot: Slot::Session,
            why,
            place,
            job: Box::new(move |halt: &Halt| {
                let r = asker.ask(&ask, halt);
                if let Ok(mut m) = mail.lock() {
                    m.insert(wid, Got::Session(r));
                }
                json!({})
            }),
        });
    }

    fn variant_body(&self, area: &str) -> String {
        let code = self.job.code();
        let signal = self.failing.as_ref().map_or_else(
            || "No failing case was named: the checks below select.".to_owned(),
            |(f, t)| format!("The test `{t}` in `{f}` fails now. The program runs it on your change: the first variant whose change passes the checks and makes it pass is kept, and the others are stopped."),
        );
        format!(
            "You are one of several variants searching for the target of this job: it is found while working (lane 3). \
             Each variant starts from a different area of the repository.\n\n## The request\n\n{}\n\n## Your area\n\n\
             You start from `{area}`, whose site record you have read. Look for the target there first; if it is \
             elsewhere, you may change any {} file of the repository.\n\n## The signal\n\n{signal}\n\n{}\n\n{}",
            self.job.request.trim(),
            code.name(),
            work4::checks_md(code, &self.job.ctx.spec, &format!("{area}/x.{}", code.ext())),
            step2::FORM
        )
    }

    fn check(&mut self, i: usize, refine: bool, texts: BTreeMap<String, String>) {
        let id = self.id("c");
        let (ctx, mail, wid, base, failing) = (Arc::clone(&self.job.ctx), Arc::clone(&self.mail), id.clone(), self.start.clone(), self.failing.clone());
        let reach: Vec<String> = failing.iter().map(|(f, _)| Code::area_of(f)).collect();
        self.pending.insert(id.clone(), Pend::Check(i, refine));
        self.todo.push_back(Work {
            id,
            slot: Slot::Check,
            why: "search check".to_owned(),
            place: self.vars.get(i).map(|v| v.area.clone()).unwrap_or_default(),
            job: Box::new(move |halt: &Halt| {
                let r = (|| -> Res<Checked> {
                    let c = ctx.checks(&ctx.folder(&wid), &base, &texts, &[], &reach, &[], halt)?;
                    let Some((file, test)) = failing.filter(|_| c.run.passed) else { return Ok(c) };
                    let text = c.texts.get(&file).cloned().unwrap_or_else(|| read(&base.join(&file)).unwrap_or_default());
                    ctx.accept(&ctx.folder(&format!("{wid}-signal")), &base, &c.texts, &[(file, text, vec![test])], halt)
                })();
                let v = r.as_ref().map_or_else(|e| json!({"error": e}), |c| json!({"passed": c.run.passed}));
                if let Ok(mut m) = mail.lock() {
                    m.insert(wid, Got::Checked(r));
                }
                v
            }),
        });
    }

    fn resume(&mut self, i: usize, refine: bool, text: String) {
        let Some(v) = self.vars.get_mut(i) else { return };
        v.state = "asking";
        let label = format!("{}-{}-{}", if refine { "refine" } else { "variant" }, safe(&v.area), v.tries.saturating_add(1));
        let ask = Ask { kind: "worker", model_key: "model", label, prompt: text, mode: Mode::Resume(v.session.clone()), cwd: v.site.clone() };
        self.ask(ask, Pend::Ask(i, refine));
    }

    fn fail(&mut self, i: usize, feedback: &str, applied: bool) {
        let k = self.job.kn.k;
        let Some(v) = self.vars.get_mut(i) else { return };
        v.tries = v.tries.saturating_add(1);
        if v.tries < k {
            self.resume(i, false, step2::feedback(applied, feedback, ""));
            return;
        }
        v.state = "failed";
        let area = v.area.clone();
        self.event("variant left the search", json!({"area": area, "tries": k}));
    }

    fn on(&mut self, id: &str, got: Got, ctl: &mut Ctl) -> Res<()> {
        let Some(p) = self.pending.remove(id) else { return Ok(()) };
        match (p, got) {
            (Pend::Loader(i), Got::Session(r)) => {
                let o = r?;
                let label = self.vars.get(i).map(|v| format!("loader-{}", safe(&v.area))).unwrap_or_default();
                self.sessions.push(session_rec("loader", &label, &o));
                if self.winner.is_some() || step2::stop_of(&o).is_some() {
                    if let Some(v) = self.vars.get_mut(i) {
                        v.state = "stopped";
                    }
                    return Ok(());
                }
                let Some(v) = self.vars.get(i) else { return Ok(()) };
                let (area, site) = (v.area.clone(), v.site.clone());
                let sid = uuid()?;
                if let Some(v) = self.vars.get_mut(i) {
                    v.session.clone_from(&sid);
                    v.state = "asking";
                }
                let ask = Ask { kind: "worker", model_key: "model", label: format!("variant-{}-1", safe(&area)), prompt: self.variant_body(&area), mode: Mode::Fork(o.session_id, sid), cwd: site };
                self.ask(ask, Pend::Ask(i, false));
            }
            (Pend::Ask(i, refine), Got::Session(r)) => {
                let o = r?;
                let label = self.vars.get(i).map(|v| format!("{}-{}", if refine { "refine" } else { "variant" }, safe(&v.area))).unwrap_or_default();
                self.sessions.push(session_rec("worker", &label, &o));
                if let Some(s) = step2::stop_of(&o) {
                    if refine {
                        self.refined = Some(false);
                        self.done = true;
                    } else if let Some(v) = self.vars.get_mut(i) {
                        v.state = if s == dispatch4::STOPPED { "stopped" } else { "failed" };
                    }
                    return Ok(());
                }
                if !refine && self.winner.is_some() {
                    return Ok(());
                }
                let site = self.vars.get(i).map(|v| v.site.clone()).unwrap_or_default();
                let texts = gosort::parse(&o.result_text).and_then(|a| work4::replaced(&site, &a.edits, true)).map(|m| m.into_iter().map(|(f, (_, after))| (f, after)).collect::<BTreeMap<_, _>>());
                match texts {
                    Ok(t) if !t.is_empty() => {
                        if let Some(v) = self.vars.get_mut(i) {
                            v.state = "checking";
                        }
                        self.check(i, refine, t);
                    }
                    Ok(_) | Err(_) if refine => {
                        self.refined = Some(false);
                        self.done = true;
                    }
                    Ok(_) => self.fail(i, "Your answer changes nothing.", false),
                    Err(e) => self.fail(i, &e, false),
                }
            }
            (Pend::Check(i, refine), Got::Checked(r)) => {
                let c = r?;
                let area = self.vars.get(i).map(|v| v.area.clone()).unwrap_or_default();
                self.event("checked", json!({"area": area, "refine": refine, "passed": c.run.passed, "steps": c.run.steps.len()}));
                if refine {
                    if c.run.passed {
                        self.winner = Some((i, c.texts));
                    }
                    if let Some(v) = self.vars.get_mut(i) {
                        v.state = "won";
                    }
                    self.refined = Some(c.run.passed);
                    self.done = true;
                    return Ok(());
                }
                if self.winner.is_some() || c.stopped {
                    return Ok(());
                }
                if c.run.passed {
                    self.event("winner", json!({"area": area}));
                    self.winner = Some((i, c.texts));
                    if let Some(v) = self.vars.get_mut(i) {
                        v.state = "won";
                    }
                    let others: Vec<String> = self.pending.iter().filter(|(_, p)| !matches!(p, Pend::Ask(j, _) | Pend::Check(j, _) | Pend::Loader(j) if *j == i)).map(|(id, _)| id.clone()).collect();
                    for id in &others {
                        ctl.stop(id);
                    }
                    self.todo.retain(|w| !others.contains(&w.id));
                    for (j, v) in self.vars.iter_mut().enumerate() {
                        if j != i && !matches!(v.state, "failed") {
                            v.state = "stopped";
                        }
                    }
                    let m = "Your change passed the checks and made the failing case pass: it was kept, and the other variants were stopped. Now \
                             refine it near itself: look at the code around your change for the same fault elsewhere, and make the change as small \
                             and clean as it can be. Propose the whole refined change in the same form, against the files as they are in this folder \
                             (your earlier change is not in them); if it needs nothing more, propose the same change again.";
                    self.resume(i, true, m.to_owned());
                } else {
                    self.fail(i, &c.run.feedback(), true);
                }
            }
            _ => {}
        }
        if self.winner.is_none() && self.vars.iter().all(|v| matches!(v.state, "failed" | "stopped")) {
            self.done = true;
        }
        Ok(())
    }
}

impl Policy for Search<'_> {
    fn next(&mut self, free: &Free, ctl: &mut Ctl) {
        let (mut s, mut c) = (free.sessions, free.checks);
        let mut keep = VecDeque::new();
        while let Some(w) = self.todo.pop_front() {
            let n = if w.slot == Slot::Session { &mut s } else { &mut c };
            if *n > 0 {
                *n = n.saturating_sub(1);
                ctl.start(w);
            } else {
                keep.push_back(w);
            }
        }
        self.todo = keep;
    }

    fn done(&mut self, id: &str, _result: Value, ctl: &mut Ctl) {
        let got = self.mail.lock().ok().and_then(|mut m| m.remove(id));
        if let Some(g) = got
            && let Err(e) = self.on(id, g, ctl)
        {
            self.event("error", json!(e));
            self.done = true;
        }
    }

    fn over(&self) -> bool {
        self.done
    }
}

/// Lane 3 from the code at `start`: gives its row, and the winner's files (refined when that passed), if any.
fn search(job: &Job, start: &Path, g: &GateRead) -> Res<(Value, Option<BTreeMap<String, String>>)> {
    let t0 = now();
    let dir = job.dir.join("search");
    remove(&dir)?;
    let mut areas: Vec<String> = g.candidates.iter().chain(g.areas.iter()).cloned().collect();
    let mut seen = std::collections::BTreeSet::new();
    areas.retain(|a| seen.insert(a.clone()) && start.join(a).is_dir());
    areas.truncate(job.sessions.max(1));
    let mut s = Search {
        job,
        start: start.to_path_buf(),
        failing: g.failing.clone(),
        vars: Vec::new(),
        pending: BTreeMap::new(),
        mail: Arc::new(Mutex::new(BTreeMap::new())),
        todo: VecDeque::new(),
        seq: 0,
        winner: None,
        refined: None,
        done: areas.is_empty(),
        sessions: Vec::new(),
        events: Vec::new(),
    };
    let checks = work4::checks_md(job.code(), &job.ctx.spec, &format!("x.{}", job.code().ext()));
    for (i, a) in areas.iter().enumerate() {
        let site = dir.join(format!("sites/{}", safe(a)));
        copy(start, &site)?;
        let (record, _) = job.code().site_record(&site, a, &[], &job.kn.conv, &checks);
        s.vars.push(Variant { area: a.clone(), site: site.clone(), session: String::new(), tries: 0, state: "loading" });
        let ask = Ask { kind: "loader", model_key: "model", label: format!("loader-{}", safe(a)), prompt: crate::prompts::loader(&record), mode: Mode::New(uuid()?), cwd: site };
        s.ask(ask, Pend::Loader(i));
    }
    let timeline = if s.done { Vec::new() } else { dispatch4::drive(&mut s, job.sessions, job.checks)? };
    let winner = s.winner.as_ref().map(|(i, t)| (s.vars.get(*i).map(|v| v.area.clone()).unwrap_or_default(), t.clone()));
    let row = json!({"lane": "3", "t0": t0, "t1": now(), "ms": now().saturating_sub(t0), "tokens": tokens(&s.sessions), "areas": areas,
        "failing": g.failing, "winner": winner.as_ref().map(|w| &w.0), "refined": s.refined,
        "variants": s.vars.iter().map(|v| json!({"area": v.area, "state": v.state, "tries": v.tries})).collect::<Vec<_>>(),
        "events": s.events, "sessions": s.sessions, "timeline": timeline});
    Ok((row, winner.map(|w| w.1)))
}

// ---------------------------------------------------------------------------------------------------------------
// One job through the gate and its lanes.
// ---------------------------------------------------------------------------------------------------------------

/// The job: the gate, then its lane; a search re-enters at the gate with its target known; a pipeline the gate
/// narrows after the top plan goes on in lane 1. Gives the run's row; `memory` in it is what the run leaves.
pub(crate) fn run_job(job: &Job) -> Res<Value> {
    let t0 = now();
    let mut start = job.ctx.fixed.clone();
    let (mut gates, mut rows, mut lanes, mut gate_sessions) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut found: Option<String> = None;
    let mut memory = json!(null);
    for level in 0..2 {
        let g = gate(job, &start, found.as_deref(), level, &mut gate_sessions)?;
        let (l, why) = lane(&g);
        gates.push(gate_json(&g, l, why));
        lanes.push(l.name());
        match l {
            Lane::Search => {
                let (row, winner) = search(job, &start, &g)?;
                rows.push(row);
                let Some(texts) = winner else {
                    lanes.push("1");
                    rows.push(lane1(job, &start, None, Some("A search (lane 3) found no change that passes the checks and the failing case; the job came to one session (section 5)."))?);
                    break;
                };
                let next = job.dir.join("found");
                copy(&start, &next)?;
                for (f, t) in &texts {
                    write(&next.join(f), t)?;
                }
                let files: Vec<String> = texts.keys().cloned().collect();
                let test = g.failing.as_ref().map_or_else(|| "the checks".to_owned(), |(_, t)| format!("the failing case `{t}`"));
                found = Some(format!(
                    "A search (lane 3) found the target: the change below passes the checks and makes {test} pass. It is in the code now.\n\n```diff\n{}```",
                    pipe4::udiff(&start, &next, &files)
                ));
                start = next;
            }
            Lane::Pipeline => {
                let mut p = Pipe::new(Arc::clone(&job.ctx), Arc::clone(&job.asker), job.kn.clone(), &job.request, &start, &job.dir.join("pipe"), &job.out.join("pipe"), job.user_template.as_deref(), job.sessions, job.checks)?;
                p.prior = job.memory.figures;
                p.map_extra = memory4::text(&job.memory, &job.co, &job.code().areas(&start));
                p.co = job.co.clone();
                p.narrow = true;
                let row = p.go()?;
                let (f, j, c) = p.memory_out();
                memory = json!({"figures": f.json(), "joins": j, "checks": c});
                let narrowed = p.narrowed.clone();
                rows.push(row);
                if let Some(plan) = narrowed {
                    lanes.push("1");
                    rows.push(lane1(job, &start, Some(&plan), found.as_deref())?);
                }
                break;
            }
            Lane::One => {
                rows.push(lane1(job, &start, None, found.as_deref())?);
                break;
            }
        }
    }
    let last = rows.last().cloned().unwrap_or(Value::Null);
    let ended = last.get("ended").cloned().unwrap_or_else(|| json!("stopped: no lane ran"));
    if memory.is_null() {
        let whole: Vec<u64> = last.get("wholes").and_then(Value::as_array).map(|a| a.iter().filter_map(|w| w.get("ms").and_then(Value::as_u64)).collect()).unwrap_or_default();
        let figures = memory4::Figures { whole: whole.iter().fold(0u64, |a, x| a.saturating_add(*x)).checked_div(u64::try_from(whole.len()).unwrap_or(u64::MAX)), ..memory4::Figures::default() };
        memory = json!({"figures": figures.json(), "joins": [], "checks": []});
    }
    let tokens = rows.iter().filter_map(|r| r.get("tokens").and_then(Value::as_u64)).fold(tokens(&gate_sessions), u64::saturating_add);
    Ok(json!({"ended": ended, "t0": t0, "t1": now(), "ms": now().saturating_sub(t0), "lanes": lanes, "gates": gates, "gate_sessions": gate_sessions,
        "tokens": tokens, "rows": rows, "memory": memory}))
}

// ---------------------------------------------------------------------------------------------------------------
// The self-test (4-S5): each lane taken on a made-up job, with scripted sessions and real checks.
// ---------------------------------------------------------------------------------------------------------------

fn gate_answer(areas: &[&str], target_known: bool, failing: Option<(&str, &str)>, candidates: &[&str]) -> Out {
    let f = failing.map_or(Value::Null, |(file, test)| json!({"file": file, "test": test}));
    step2::said(&format!(
        "```json\n{}\n```",
        json!({"areas": areas, "judgment": false, "joins_first": true, "target_known": target_known, "failing_case": f, "candidates": candidates, "why": "scripted"})
    ))
}

fn edit(file: &str, old: &str, new: &str) -> Out {
    step2::said(&format!("```json\n{}\n```", json!({"edits": [{"file": file, "old": old, "new": new}], "entry": {"decided": [], "found": [], "half_done": []}})))
}

/// The made-up job of lane 3: `a.Sum` subtracts, and a test in package `c` shows it.
const SUM: [(&str, &str); 2] = [
    ("a/sum.go", "package a\n\n// Sum adds two numbers.\nfunc Sum(x, y int) int {\n\treturn x - y\n}\n"),
    ("c/sum_test.go", "package c\n\nimport (\n\t\"testing\"\n\n\t\"kit2sample/a\"\n)\n\nfunc TestSum(t *testing.T) {\n\tif a.Sum(2, 3) != 5 {\n\t\tt.Fatal(\"Sum\")\n\t}\n}\n"),
];

type Prompts = Arc<Mutex<Vec<(String, String)>>>;

fn job_of(ctx: &Arc<Ctx>, root: &Path, script: Script, sessions: usize) -> Job {
    Job {
        ctx: Arc::clone(ctx),
        asker: Arc::new(script),
        kn: Knobs { k: 2, ks: 1, kp: 2, lease_ms: 120_000, map_bound: 100, rounds: 2, conv: Vec::new(), bound: None, load_ahead: 0 },
        request: String::new(),
        dir: root.join("run"),
        out: root.join("out"),
        user_template: Some(ctx.fixed.clone()),
        sessions,
        checks: 1,
        memory: Memory::default(),
        co: BTreeMap::new(),
    }
}

/// The lanes' self-test: job A goes to lane 1 (one area) and is advised, fails a whole check once and is handed back;
/// job B goes to lane 2, whose top plan lies in one area, so the gate narrows it to lane 1, whose session leaves a
/// marker that fails the hand-back; job C goes to lane 3 (a failing test, the target not known), where the variant
/// from the right area wins, is refined, and the job re-enters at the gate.
pub(crate) fn selftest(cfg: &Config, scratch: &Path) -> Res<(String, bool)> {
    let mut lines: Vec<String> = Vec::new();
    let mut ok = true;
    let mut note = |cond: bool, what: String| {
        ok = ok && cond;
        lines.push(format!("- {}: {what}", if cond { "held" } else { "DID NOT HOLD" }));
    };
    let seen: Prompts = Arc::new(Mutex::new(Vec::new()));
    let log = |s: &Prompts, a: &Ask| {
        if let Ok(mut v) = s.lock() {
            v.push((a.label.clone(), a.prompt.clone()));
        }
    };
    let rows_of = |r: &Value| r.get("rows").and_then(Value::as_array).cloned().unwrap_or_default();

    // Job A: lane 1.
    let root = scratch.join("lanes/a");
    let ctx = pipe4::sample_ctx(cfg, &root.join("job"), &pipe4::SAMPLE, true)?;
    let s2 = Arc::clone(&seen);
    let script = Script(Box::new(move |a: &Ask| {
        log(&s2, a);
        let file = a.cwd.join("b/b.go");
        let g = a.cwd.join("a/a.go");
        match (a.kind, a.label.as_str()) {
            ("gate", _) => gate_answer(&["b"], true, None, &[]),
            ("lens", _) => step2::said("```json\n{\"findings\": [{\"place\": \"\", \"severity\": \"quality issue\", \"at\": \"b/b.go:7\", \"note\": \"say why two\"}]}\n```"),
            (LANE1, "lane1-1") => {
                write(&file, "package b\n\nimport \"kit2sample/a\"\n\n// H uses F.\nfunc H() int {\n\treturn a.F(1) + 2 // KIT2-OPEN: why two?\n}\n").unwrap_or_default();
                write(&g, &read(&g).unwrap_or_default().replace("\treturn 2\n", "\treturn 3\n")).unwrap_or_default();
                step2::said("H adds two; G changed too.")
            }
            (LANE1, "lane1-2") => {
                write(&file, "package b\n\nimport \"kit2sample/a\"\n\n// H uses F, plus two as the request asks.\nfunc H() int {\n\treturn a.F(1) + 2\n}\n").unwrap_or_default();
                step2::said("The reason is now in the comment; the marker is gone.")
            }
            (LANE1, _) => {
                write(&g, &read(&g).unwrap_or_default().replace("\treturn 3\n", "\treturn 2\n")).unwrap_or_default();
                step2::said("G is back to two.")
            }
            _ => step2::said("?"),
        }
    }));
    let mut job = job_of(&ctx, &root, script, 3);
    job.request = "Make H return two more than F(1).".to_owned();
    let r = run_job(&job)?;
    let one = rows_of(&r).last().cloned().unwrap_or(Value::Null);
    let wholes = one.get("wholes").and_then(Value::as_array).cloned().unwrap_or_default();
    let user_b = read(&root.join("run/one/user/b/b.go")).unwrap_or_default();
    note(r.get("lanes") == Some(&json!(["1"])) && r.pointer("/gates/0/why").and_then(Value::as_str) == Some("a small job: the estimate names one area"), format!("job A: the gate chose lane 1 ({})", r.pointer("/gates/0/why").cloned().unwrap_or(Value::Null)));
    let advised = seen.lock().map(|v| v.iter().any(|(l, p)| l == "lane1-2" && p.contains("say why two"))).unwrap_or(false);
    let fed_back = seen.lock().map(|v| v.iter().any(|(l, p)| l == "lane1-3" && p.contains("TestG"))).unwrap_or(false);
    note(advised, "job A: the helper read the change and its advice reached the session".to_owned());
    note(
        wholes.len() == 2 && wholes.first().and_then(|w| w.get("passed")) == Some(&json!(false)) && wholes.get(1).and_then(|w| w.get("passed")) == Some(&json!(true)) && fed_back,
        format!("job A: the whole check failed once on the result (c's test pins G), its failure went back to the session, and the second passed ({} checks)", wholes.len()),
    );
    note(
        r.get("ended") == Some(&json!("done")) && user_b.contains("a.F(1) + 2") && !user_b.contains("KIT2-OPEN") && read(&root.join("run/one/user-kept/b/b.go")).ok() == read(&ctx.fixed.join("b/b.go")).ok(),
        format!("job A: handed back in one step, the earlier state kept ({})", r.get("ended").cloned().unwrap_or(Value::Null)),
    );

    // Job B: lane 2, narrowed to lane 1 after the top plan; the marker fails the hand-back.
    let root = scratch.join("lanes/b");
    let ctx = pipe4::sample_ctx(cfg, &root.join("job"), &pipe4::SAMPLE, true)?;
    let s2 = Arc::clone(&seen);
    let plan = r#"{"boxes": [{"id": "b1", "packages": ["a"], "what": "package a", "large": false, "last": false}], "joins": [], "rules": [],
 "places": [{"box": "b1", "file": "a/a.go", "item": "func F", "what": "as asked", "after": []}, {"box": "b1", "file": "a/a.go", "item": "func G", "what": "as asked", "after": []}],
 "drop_joins": [], "drop_places": [], "decisions": [], "notes": ""}"#;
    let script = Script(Box::new(move |a: &Ask| {
        log(&s2, a);
        match a.kind {
            "gate" => gate_answer(&["a", "b"], true, None, &[]),
            "planner" => step2::said(&format!("```json\n{plan}\n```")),
            "lens" => step2::said("```json\n{\"findings\": []}\n```"),
            LANE1 => {
                let g = a.cwd.join("a/a.go");
                write(&g, &read(&g).unwrap_or_default().replace("// G gives two.\n", "// G gives two. KIT2-OPEN: keep two?\n")).unwrap_or_default();
                step2::said("left one question open")
            }
            _ => step2::said("```json\n{\"findings\": []}\n```"),
        }
    }));
    let mut job = job_of(&ctx, &root, script, 3);
    job.request = "Tidy F and G in package a; package b may need a look.".to_owned();
    let r = run_job(&job)?;
    let packet = seen.lock().map(|v| v.iter().any(|(l, p)| l == "lane1-1" && p.contains("## The top plan") && p.contains("func G"))).unwrap_or(false);
    note(r.get("lanes") == Some(&json!(["2", "1"])) && packet, format!("job B: the gate chose lane 2, the top plan lay in one area, the gate narrowed the job to lane 1, and the plan was in its packet (lanes {})", r.get("lanes").cloned().unwrap_or(Value::Null)));
    let last = rows_of(&r).last().cloned().unwrap_or(Value::Null);
    note(
        last.pointer("/hand_back/handed_back") == Some(&json!(false)) && last.pointer("/hand_back/markers").and_then(Value::as_array).is_some_and(|m| !m.is_empty()) && read(&root.join("run/one/user/a/a.go")).ok() == read(&ctx.fixed.join("a/a.go")).ok(),
        format!("job B: the marker failed the hand-back and the user's code was left as it was ({})", r.get("ended").cloned().unwrap_or(Value::Null)),
    );

    // Job C: lane 3, then the gate again with the target known.
    let root = scratch.join("lanes/c");
    let files: Vec<(&str, &str)> = pipe4::SAMPLE.iter().chain(SUM.iter()).copied().collect();
    let ctx = pipe4::sample_ctx(cfg, &root.join("job"), &files, false)?;
    let s2 = Arc::clone(&seen);
    let script = Script(Box::new(move |a: &Ask| {
        log(&s2, a);
        let l = a.label.as_str();
        match a.kind {
            "gate" if a.prompt.contains("## Found while working") => gate_answer(&["a"], true, None, &[]),
            "gate" => gate_answer(&["a", "b"], false, Some(("c/sum_test.go", "TestSum")), &["b", "a"]),
            "loader" => step2::said("loaded"),
            "worker" if l.starts_with("variant-b") => edit("b/b.go", "\treturn a.F(1)\n", "\treturn a.F(1) + 0\n"),
            "worker" if l.starts_with("variant-a") => {
                // Later than b's, so b's first check runs first and its failure goes back to it.
                std::thread::sleep(std::time::Duration::from_millis(1500));
                edit("a/sum.go", "\treturn x - y\n", "\treturn x + y\n")
            }
            "worker" if l.starts_with("refine-a") => edit("a/sum.go", "// Sum adds two numbers.\nfunc Sum(x, y int) int {\n\treturn x - y\n}", "// Sum gives x plus y.\nfunc Sum(x, y int) int {\n\treturn x + y\n}"),
            LANE1 => step2::said("The search's change is the whole job; nothing more to do."),
            "lens" => step2::said("```json\n{\"findings\": []}\n```"),
            _ => step2::said("?"),
        }
    }));
    let mut job = job_of(&ctx, &root, script, 2);
    job.request = "TestSum fails. Find the fault and fix it.".to_owned();
    let r = run_job(&job)?;
    let search = rows_of(&r).first().cloned().unwrap_or(Value::Null);
    let states = search.get("variants").cloned().unwrap_or(Value::Null);
    note(r.pointer("/gates/0/lane") == Some(&json!("3")) && r.pointer("/gates/0/failing/1") == Some(&json!("TestSum")), format!("job C: the gate chose lane 3: the target is not known and `TestSum` fails at the start ({})", r.pointer("/gates/0/why").cloned().unwrap_or(Value::Null)));
    let fed = seen.lock().map(|v| v.iter().any(|(l, p)| l.starts_with("variant-b") && l != "variant-b-1" && p.contains("Sum"))).unwrap_or(false);
    note(
        search.get("winner") == Some(&json!("a")) && states.as_array().is_some_and(|v| v.len() == 2) && fed,
        format!("job C: variants started from areas b and a; b's change did not make the failing case pass and got the failure back; a's won ({states})"),
    );
    note(search.get("refined") == Some(&json!(true)), "job C: the winner was refined near itself, and the refined change passed and was kept".to_owned());
    let user_sum = read(&root.join("run/one/user/a/sum.go")).unwrap_or_default();
    note(
        r.get("lanes") == Some(&json!(["3", "1"])) && r.pointer("/gates/1/target_known") == Some(&json!(true)) && r.get("ended") == Some(&json!("done")) && user_sum.contains("x + y") && user_sum.contains("Sum gives x plus y"),
        format!("job C: the job re-entered at the gate with its target known, went on in lane 1, and the refined fix was handed back (lanes {}, {})", r.get("lanes").cloned().unwrap_or(Value::Null), r.get("ended").cloned().unwrap_or(Value::Null)),
    );
    let mut md = String::from(
        "# Step 4: self-test of the gate and lanes 1 and 3 (4-S5)\n\nMade by `kit2 step4 selftest lanes`: three made-up Go jobs (package `b` uses `a.F`; a test in package `c` pins `a.G`; job C adds `a.Sum`, which subtracts, and a test in `c` that shows it), with scripted sessions and real checks. A scripted lane-1 session writes its files itself, as a real one does.\n\n",
    );
    md.push_str(&lines.join("\n"));
    md.push('\n');
    Ok((md, ok))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lane_by_kind_then_size() {
        let base = GateRead { areas: vec!["a".to_owned(), "b".to_owned()], joins_first: true, target_known: true, tests: true, can_bring: true, ..GateRead::default() };
        assert_eq!(lane(&base).0, Lane::Pipeline);
        assert_eq!(lane(&GateRead { areas: vec!["a".to_owned()], ..base.clone() }).0, Lane::One);
        assert_eq!(lane(&GateRead { judgment: true, ..base.clone() }).0, Lane::One);
        assert_eq!(lane(&GateRead { joins_first: false, ..base.clone() }).0, Lane::One);
        assert_eq!(lane(&GateRead { tests: false, can_bring: false, ..base.clone() }).0, Lane::One);
        assert_eq!(lane(&GateRead { target_known: false, ..base.clone() }).0, Lane::Search);
        let no_signal = GateRead { target_known: false, tests: false, ..base };
        assert_eq!(lane(&no_signal).0, Lane::One);
        assert_eq!(lane(&GateRead { failing: Some(("c/x_test.go".to_owned(), "TestX".to_owned())), ..no_signal }).0, Lane::Search);
    }

    #[test]
    fn the_gate_answer_is_read() {
        let g = parse_gate("```json\n{\"areas\": [\"a\"], \"judgment\": false, \"joins_first\": true, \"target_known\": false, \"failing_case\": {\"file\": \"c/c_test.go\", \"test\": \"TestG\"}, \"candidates\": [\"a\"], \"why\": \"w\"}\n```");
        assert!(g.is_ok_and(|g| g.failing == Some(("c/c_test.go".to_owned(), "TestG".to_owned())) && !g.target_known));
        assert!(parse_gate("```json\n{\"areas\": [\"a\"]}\n```").is_err());
    }
}
