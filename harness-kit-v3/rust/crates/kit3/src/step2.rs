//! Test step 2, "one site, many places" (design section 10): "Small workers against one worker along the same work:
//! faults per place found by the checks and by a lens; tokens per landed place, by kind." It adds the sorter
//! ([`crate::gosort`]), the ledger with claims ([`crate::ledger`]) and a lens.
//!
//! `kit2 step2 --config <step2/config.json> <prepare|selftest|calibrate|schedule|run|status>`:
//! - `prepare`: each job's fixed folder, site record, joins, reference and baseline build cache (2-S1 decided);
//! - `selftest` (2-S4, no model call): fake workers through both arms, covering every path;
//! - `calibrate` (2-S6): one real run per arm, apart from the results, to set the caps from a measured run;
//! - `schedule` (2-S7): the seeded order of the runs, saved before the first;
//! - `run`: the schedule from where it stopped, one run at a time;
//! - `status`: how far it is.
//!
//! One run = one job, one arm. Its own folder is a copy of the job's fixed folder, and every session of the run works
//! there; a landed change is written into it, so later places see it. The arms:
//! - **S, small workers:** one loader reads the site record once; each place is a copy (fork) of the loader, sent the
//!   joins, its place, and every entry landed so far at the site (A2's guard 2).
//! - **L, one worker:** the loader session itself is sent each place in turn (resume).
//!
//! Both use the same sorter: K attempts per worker, then a specialist that starts from the failed attempts and the
//! failing check, then the place leaves the loop. After the last place the whole check runs on the run's result, and
//! one lens reads the landed work. Workers propose and never write (rule 8): their tools only read.

use crate::check::{Run, clone_dir, remove};
use crate::config::Config;
use crate::go::{self, Go};
use crate::gosort::{self, Job, PlaceDef, Proposal, safe};
use crate::ledger::{Ledger, State};
use crate::machine;
use crate::prompts;
use crate::session::{self, Cap, Mode, Opts, Out, Usage};
use crate::site::udiff;
use crate::util::{Res, Rng, append_jsonl, cmd, fnv, iso, jsonl, last_json, now, read, read_json, tree_hash, uuid, write, write_json};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The severities a lens and a reviewer use (OD15).
pub const SEVERITIES: [&str; 3] = ["defect", "quality issue", "observation"];

/// Which kind of session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// Reads the site record once.
    Loader,
    /// Works one place.
    Worker,
    /// Takes a place after the worker's attempts failed.
    Specialist,
    /// Reads the landed work from one angle.
    Lens,
    /// Writes joins and rules (step 3's planners).
    Planner,
}

impl Who {
    /// Its name in the records.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Loader => "loader",
            Self::Worker => "worker",
            Self::Specialist => "specialist",
            Self::Lens => "lens",
            Self::Planner => "planner",
        }
    }
}

/// The two arms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arm {
    /// Small workers: a fork of the loader per place.
    S,
    /// One worker along the same work.
    L,
}

impl Arm {
    fn of(s: &str) -> Res<Self> {
        match s {
            "S" => Ok(Self::S),
            "L" => Ok(Self::L),
            _ => Err(format!("unknown arm `{s}`")),
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::S => "S",
            Self::L => "L",
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The words every session is sent (the same in both arms, except the entries a small worker's start gets).
// ---------------------------------------------------------------------------------------------------------------

/// The answer form: replacements and the entry.
pub(crate) const FORM: &str = "Answer with one fenced block tagged json, and nothing after it:\n\n```json\n\
{\"edits\": [{\"file\": \"<path from the repository root>\", \"old\": \"<text exactly as it is in the file now; it must occur exactly once in the file>\", \"new\": \"<the text to put in its place>\"}],\n \
\"entry\": {\"decided\": [{\"at\": \"<file:line, or the name of an item of the package>\", \"text\": \"<what you decided that the join does not say>\"}],\n           \
\"found\": [{\"at\": \"...\", \"text\": \"<what you found about neighbouring places>\"}],\n           \
\"half_done\": [{\"at\": \"...\", \"text\": \"<what is left half done>\"}]}}\n```\n\n\
The entry is your account of this place, for the workers at the next places. Each item must name something a program \
can check: a file:line in this folder, or an item of the package. A list may be empty.";

/// A worker's message after the run tag: the joins, the entries (small workers), its place, the checks, the rule on
/// shared items, an account when it takes over a stalled place, and the form.
pub(crate) fn worker_body(job: &Job, place: &PlaceDef, line: usize, entries: &str, status: &str, account: &str) -> String {
    format!(
        "You are a worker for one place in this repository. Propose a change; do not write any file (your tools only read).\n\n\
         {status}The join: a shared decision that is already made and is already in the code. It is the commit's change \
         at the shared definitions:\n\n```diff\n{}```\n\n{entries}\
         Each place must pass the site's checks. {}\n\
         Your place: `{}` in {}, starting at line {line}. Change this place, and only this place, so that it fits the \
         join and passes the checks. A shared item (a package-level function, type, variable or constant) is a join: do \
         not add, remove or change one outside your place; only a planner adds one.\n\n{account}{FORM}",
        job.join_diff,
        gosort::checks_md(&job.module, &job.pkg_rel),
        place.id,
        place.file
    )
}

/// What a worker is sent after a failed attempt (rule 9: a failure goes back to its worker in a few lines).
pub(crate) fn feedback(applied: bool, what: &str, note: &str) -> String {
    let head = if applied { "Your change was applied and checked." } else { "Your change could not be applied." };
    format!(
        "{head} {what}{note}\n\nPropose a corrected change in the same form: one json block with `edits` and `entry`, \
         against the files as they are in this folder (your earlier change is not in them)."
    )
}

/// The note on line numbers when other places in the checked files had not landed.
const LINES_NOTE: &str = "\n(In the checked copy, places other than yours that have not landed hold their finished \
                          text, so line numbers outside your place can differ from this folder.)";

/// The entries landed so far, as a small worker's start gets them (A2's guard 2).
pub(crate) fn entries_text(entries: &[(String, Value)]) -> String {
    if entries.is_empty() {
        return String::new();
    }
    let mut r = "Entries from earlier places at this site. Each was written by the worker of a landed place, about its \
                 own work; an item marked (hint) names nothing a program could check.\n\n"
        .to_owned();
    for (place, e) in entries {
        r.push_str(&format!("- `{place}`:\n"));
        let mut any = false;
        for (k, label) in [("decided", "decided"), ("found", "found"), ("half_done", "half done")] {
            for i in e.get(k).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
                let g = |f: &str| i.get(f).and_then(Value::as_str).unwrap_or_default().to_owned();
                let hint = if g("checked") == "hint" { " (hint)" } else { "" };
                r.push_str(&format!("  - {label}: {} — at {}{hint}\n", g("text"), g("at")));
                any = true;
            }
        }
        if !any {
            r.push_str("  - (empty)\n");
        }
    }
    r.push('\n');
    r
}

/// The specialist's message: the site record, the place's message, and every failed attempt with its check.
pub(crate) fn specialist_body(job: &Job, body: &str, failed: &[&Attempt]) -> String {
    let mut r = format!(
        "You are a specialist for one place in this repository. A worker tried this place {} times and every attempt \
         failed. Start from its attempts and the failing check below; do not start blank.\n\n{}\n\n---\n\n{body}\n\n\
         ## The worker's failed attempts\n\n",
        failed.len(),
        job.record
    );
    for a in failed {
        r.push_str(&format!("### Attempt {}: {}\n\n", a.n, a.failed_at()));
        if a.diff.is_empty() {
            r.push_str(&format!("Its answer:\n\n````\n{}\n````\n\n", a.out.result_text.trim()));
        } else {
            r.push_str(&format!("Its change:\n\n```diff\n{}```\n\n", a.diff));
        }
        r.push_str(&format!("What it was told:\n\n````\n{}\n````\n\n", a.feedback.trim()));
    }
    r
}

/// The lens's message (design part 10: a second look that shares no context with the writer, from one angle).
fn lens_body(job: &Job, places: &str, diff: &str) -> String {
    let conv = if job.conventions.is_empty() {
        "none is stated at this commit; the conventions are the code around the places".to_owned()
    } else {
        job.conventions.join(", ")
    };
    format!(
        "You are a lens: a second look at finished work, from one angle. You share no context with the workers who wrote \
         it. Do not change anything (your tools only read).\n\n\
         The request: a join, below, is already in the code; each place listed had to change to fit it. Workers changed \
         the places one at a time, and a program checked each change before it landed in this folder.\n\n\
         Your angle: coherence. Do the landed changes agree with each other (the same decision made the same way at \
         every place where it applies) and with the site's conventions (the code around the places, and the \
         repository's stated rules: {conv})?\n\n## The join\n\n```diff\n{}```\n\n## The places\n\n{places}\n\
         ## The landed changes (this folder against the folder before the work)\n\n```diff\n{diff}```\n\n\
         List every fault you find from your angle. Give each finding the place it is at and one severity:\n\
         - defect: behaviour differs from what the request needs, for an input or call path the callers can reach, or \
         the join is used in a way that changes behaviour;\n\
         - quality issue: behaviour is right, but the change is inconsistent with the other places or the conventions, \
         or needlessly complex;\n\
         - observation: worth noting; affects neither.\n\n\
         Answer with one fenced block tagged json, and nothing after it:\n\n```json\n{{\"findings\": [{{\"place\": \"<a \
         place's name, or \\\"\\\" for several>\", \"severity\": \"defect | quality issue | observation\", \"at\": \
         \"<file:line>\", \"note\": \"...\"}}]}}\n```",
        job.join_diff
    )
}

// ---------------------------------------------------------------------------------------------------------------
// Sessions: real, or the self-test's fakes.
// ---------------------------------------------------------------------------------------------------------------

/// Something that answers a message.
pub trait Agent {
    /// Sends `prompt` in `mode` to a session of kind `who`.
    fn ask(&mut self, who: Who, label: &str, prompt: &str, mode: Mode, deadline: u64) -> Res<Out>;
}

/// A real `claude -p` session in the run's folder.
pub(crate) struct Live<'a> {
    pub(crate) cfg: &'a Config,
    pub(crate) cwd: PathBuf,
    pub(crate) out: PathBuf,
    pub(crate) cap: Cap,
}

impl Agent for Live<'_> {
    fn ask(&mut self, who: Who, label: &str, prompt: &str, mode: Mode, deadline: u64) -> Res<Out> {
        let model = match who {
            Who::Loader | Who::Worker => self.cfg.s("model")?,
            Who::Specialist => self.cfg.s("specialist_model")?,
            Who::Lens => self.cfg.s("lens_model")?,
            Who::Planner => self.cfg.s("planner_model")?,
        };
        let stream = self.out.join(format!("streams/{label}.stream"));
        let mode_json = format!("{mode:?}");
        let o = Opts {
            cwd: &self.cwd,
            prompt,
            mode,
            model: &model,
            tools: self.cfg.list("tools"),
            deadline,
            stream: &stream,
            stop_after_calls: None,
        };
        let out = session::run(self.cfg, &o, &mut self.cap)?;
        append_jsonl(
            &self.out.join("calls.jsonl"),
            &json!({"who": who.name(), "label": label, "model": model, "mode": mode_json, "prompt_chars": prompt.len(), "out": out.json()}),
        )?;
        Ok(out)
    }
}

/// The self-test's sessions: answers from a function of (kind, label, message); every message kept.
pub(crate) struct Fake<F: FnMut(Who, &str, &str) -> Out> {
    pub(crate) answer: F,
    pub(crate) sent: Vec<(Who, String, String)>,
}

impl<F: FnMut(Who, &str, &str) -> Out> Agent for Fake<F> {
    fn ask(&mut self, who: Who, label: &str, prompt: &str, mode: Mode, _deadline: u64) -> Res<Out> {
        self.sent.push((who, label.to_owned(), prompt.to_owned()));
        let mut out = (self.answer)(who, label, prompt);
        if out.session_id.is_empty() {
            out.session_id = match mode {
                Mode::New(id) | Mode::Fork(_, id) | Mode::Resume(id) => id,
            };
        }
        Ok(out)
    }
}

/// A fake answer that came back whole.
pub(crate) fn said(text: &str) -> Out {
    let t = now();
    Out { t_spawn: t, t_first_line: Some(t), t_result: Some(t), t_exit: t, result_text: text.to_owned(), ..Out::default() }
}

/// Why an invocation gave no answer to use: the watchdog, the cap, a platform stop; `None` when it answered.
pub(crate) fn stop_of(out: &Out) -> Option<String> {
    match out.stopped.as_deref() {
        Some(s) => Some(s.to_owned()),
        None if out.t_result.is_none() => Some(format!("session ended without an answer (exit {:?})", out.exit_code)),
        None if out.result.get("is_error").and_then(Value::as_bool) == Some(true) => Some(format!(
            "platform stop: {}",
            out.result.get("subtype").and_then(Value::as_str).unwrap_or("error")
        )),
        None => None,
    }
}

/// The files a session asked to read, at file grain, from its stream (registered reads, design section 6).
pub(crate) fn reads_of(stream: &Path, root: &Path) -> Vec<String> {
    let prefix = format!("{}/", root.to_string_lossy());
    let mut out: BTreeSet<String> = BTreeSet::new();
    for line in read(stream).unwrap_or_default().lines() {
        let Some((_, j)) = line.split_once('\t') else { continue };
        let Ok(v) = serde_json::from_str::<Value>(j) else { continue };
        if v.get("type").and_then(Value::as_str) != Some("assistant") {
            continue;
        }
        for b in v.pointer("/message/content").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
            if b.get("type").and_then(Value::as_str) != Some("tool_use") {
                continue;
            }
            let input = b.get("input").cloned().unwrap_or_default();
            let g = |k: &str| input.get(k).and_then(Value::as_str).map(|s| s.trim_start_matches(&prefix).to_owned());
            let name = b.get("name").and_then(Value::as_str).unwrap_or_default();
            let what = match name {
                "Read" => g("file_path"),
                "Grep" => Some(format!("{} (grep {})", g("path").unwrap_or_else(|| ".".to_owned()), g("pattern").unwrap_or_default())),
                "Glob" => Some(format!("{} (glob {})", g("path").unwrap_or_else(|| ".".to_owned()), g("pattern").unwrap_or_default())),
                _ => None,
            };
            if let Some(w) = what {
                out.insert(w);
            }
        }
    }
    out.into_iter().collect()
}

// ---------------------------------------------------------------------------------------------------------------
// The entry: its fixed form, checked by a program; what it cannot check is a hint (design section 6).
// ---------------------------------------------------------------------------------------------------------------

/// The entry in its fixed form, each item marked `file:line`, `item` or `hint`, and the form's problems.
pub(crate) fn check_entry(go: &Go, job: &Job, run_dir: &Path, e: Option<&Value>) -> (Value, Vec<String>) {
    let mut problems = Vec::new();
    let Some(e) = e.filter(|v| v.is_object()) else {
        return (json!({"decided": [], "found": [], "half_done": []}), vec!["no entry".to_owned()]);
    };
    let mut names: BTreeSet<String> = BTreeSet::new();
    if let Ok(rd) = std::fs::read_dir(run_dir.join(&job.package)) {
        for f in rd.filter_map(Result::ok) {
            let n = f.file_name().to_string_lossy().into_owned();
            if n.ends_with(".go") {
                for i in go.items(&read(&f.path()).unwrap_or_default()) {
                    names.insert(go::qual(&i));
                    names.insert(i.name);
                }
            }
        }
    }
    let prefix = format!("{}/", run_dir.to_string_lossy());
    let check = |at: &str| -> &'static str {
        let at = at.trim().trim_matches('`').trim_start_matches(&prefix);
        if let Some((path, rest)) = at.rsplit_once(':') {
            let line: Option<usize> = rest.split('-').next().and_then(|x| x.trim().parse().ok());
            let p = run_dir.join(path);
            if let (Some(l), true) = (line, p.is_file()) {
                let count = read(&p).unwrap_or_default().lines().count();
                return if l >= 1 && l <= count { "file:line" } else { "hint" };
            }
        }
        let bare = at.trim_start_matches("func ").trim_start_matches("type ").trim_end_matches("()");
        if names.contains(bare) { "item" } else { "hint" }
    };
    let mut out = serde_json::Map::new();
    for k in ["decided", "found", "half_done"] {
        let Some(list) = e.get(k).and_then(Value::as_array) else {
            problems.push(format!("`{k}` is not a list"));
            out.insert(k.to_owned(), json!([]));
            continue;
        };
        let items: Vec<Value> = list
            .iter()
            .map(|i| {
                let at = i.get("at").and_then(Value::as_str).unwrap_or_default();
                let text = i.get("text").and_then(Value::as_str).unwrap_or_default();
                if at.is_empty() || text.is_empty() {
                    problems.push(format!("an item of `{k}` lacks `at` or `text`"));
                }
                json!({"at": at, "text": text, "checked": check(at)})
            })
            .collect();
        out.insert(k.to_owned(), Value::Array(items));
    }
    (Value::Object(out), problems)
}

// ---------------------------------------------------------------------------------------------------------------
// One attempt, one place.
// ---------------------------------------------------------------------------------------------------------------

/// One answer and what the program made of it.
pub struct Attempt {
    pub(crate) who: Who,
    pub(crate) generation: u64,
    pub(crate) n: usize,
    pub(crate) label: String,
    pub(crate) out: Out,
    pub(crate) stop: Option<String>,
    pub(crate) problem: Option<String>,
    pub(crate) refused: bool,
    pub(crate) edits: usize,
    pub(crate) outside: Vec<String>,
    pub(crate) check: Option<Run>,
    pub(crate) fixed_by_format: Vec<String>,
    pub(crate) diff: String,
    pub(crate) feedback: String,
    pub(crate) entry: Value,
    pub(crate) entry_problems: Vec<String>,
    pub(crate) reads: Vec<String>,
    pub(crate) landing_refused: Option<String>,
}

impl Attempt {
    pub(crate) fn passed(&self) -> bool {
        self.check.as_ref().is_some_and(|c| c.passed)
    }

    /// Where it failed: a stop, the apply step, the refusal of a shared item, or a check's name.
    pub(crate) fn failed_at(&self) -> String {
        if let Some(s) = &self.stop {
            return s.clone();
        }
        if self.refused {
            return "refused: a shared item outside the place".to_owned();
        }
        if self.problem.is_some() {
            return "could not be applied".to_owned();
        }
        if let Some(r) = &self.landing_refused {
            return format!("passed, landing refused: {r}");
        }
        self.check
            .as_ref()
            .and_then(|c| c.steps.iter().find(|s| !s.ok))
            .map_or_else(|| if self.passed() { "passed".to_owned() } else { "not checked".to_owned() }, |s| format!("failed at {}", s.name))
    }

    pub(crate) fn json(&self) -> Value {
        json!({
            "who": self.who.name(), "generation": self.generation, "n": self.n, "label": self.label,
            "session": self.out.session_id, "t_spawn": self.out.t_spawn, "t_result": self.out.t_result,
            "stop": self.stop, "problem": self.problem, "refused_shared_item": self.refused, "edits": self.edits,
            "outside": self.outside, "fixed_by_format": self.fixed_by_format, "passed": self.passed(),
            "failed_at": self.failed_at(), "check": self.check.as_ref().map(Run::json), "feedback": self.feedback,
            "entry": self.entry, "entry_problems": self.entry_problems, "reads": self.reads,
            "landing_refused": self.landing_refused, "usage": self.out.usage().json(),
            "first_call": self.out.first().map(|u| u.json()), "calls": self.out.calls.len(), "tools": self.out.tools,
        })
    }
}

/// A place worked to its end.
pub(crate) struct PlaceRun {
    pub(crate) place: String,
    pub(crate) end: String,
    pub(crate) landed_by: Option<Who>,
    pub(crate) attempts: Vec<Attempt>,
    pub(crate) stalls: usize,
    pub(crate) t0: u64,
    pub(crate) t1: u64,
}

impl PlaceRun {
    pub(crate) fn json(&self) -> Value {
        let by = |w: Who| self.attempts.iter().filter(|a| a.who == w).fold(Usage::default(), |u, a| u.plus(&a.out.usage()));
        json!({
            "place": self.place, "end": self.end, "landed": self.end == "landed",
            "landed_by": self.landed_by.map(Who::name), "stalls": self.stalls, "t0": self.t0, "t1": self.t1,
            "worker_attempts": self.attempts.iter().filter(|a| a.who == Who::Worker).count(),
            "specialist_attempts": self.attempts.iter().filter(|a| a.who == Who::Specialist).count(),
            "failed_attempts_by_check": self.attempts.iter().filter(|a| !a.passed()).map(Attempt::failed_at).collect::<Vec<_>>(),
            "usage_worker": by(Who::Worker).json(), "usage_specialist": by(Who::Specialist).json(),
            "attempts": self.attempts.iter().map(Attempt::json).collect::<Vec<_>>(),
        })
    }
}

/// A run in progress.
struct Ctx<'a> {
    cfg: &'a Config,
    go: &'a Go,
    job: &'a Job,
    run: String,
    arm: Arm,
    run_dir: PathBuf,
    out: PathBuf,
    ledger: Ledger,
    dispatcher: String,
    landed: BTreeSet<String>,
    /// S: the loader every worker is a copy of. L: the one worker's session.
    session: String,
    /// L: the one worker's session can be sent the next place (false after a stall).
    live: bool,
    /// L: what happened to its last place, when someone else ended it.
    status: String,
    lease_ms: u64,
    k: usize,
    ks: usize,
    /// Sessions that are not a place's: loaders (and the L arm's new sessions), the lens.
    extra: Vec<Value>,
}

impl Ctx<'_> {
    /// Sends one message, keeping its text with the run's records.
    fn ask(&self, agent: &mut dyn Agent, who: Who, label: &str, prompt: &str, mode: Mode, deadline: u64) -> Res<Out> {
        write(&self.out.join(format!("prompts/{label}.md")), prompt)?;
        agent.ask(who, label, prompt, mode, deadline)
    }

    /// The place's line in the run's folder now.
    fn line(&self, p: &PlaceDef) -> usize {
        let t = read(&self.run_dir.join(&p.file)).unwrap_or_default();
        gosort::find(self.go, &t, "func", &p.id).map_or(0, |i| i.line)
    }

    /// Starts a loader (S), or the one worker's session (L), on the site record.
    fn load(&mut self, agent: &mut dyn Agent, label: &str, deadline: u64) -> Res<()> {
        let tag = uuid()?.get(..8).unwrap_or_default().to_owned();
        let o = self.ask(agent, Who::Loader, label, &format!("Run {tag}.\n\n{}", prompts::loader(&self.job.record)), Mode::New(uuid()?), deadline)?;
        let stop = stop_of(&o);
        self.extra.push(json!({"who": "loader", "label": label, "session": o.session_id, "stop": stop, "usage": o.usage().json(), "first_call": o.first().map(|u| u.json()), "answer": o.result_text}));
        if let Some(s) = stop {
            return Err(format!("the loader stopped: {s}"));
        }
        self.session = o.session_id;
        self.live = true;
        Ok(())
    }

    /// Asks once, saves the answer, and applies, sorts and records what came back.
    #[allow(clippy::too_many_arguments)]
    fn attempt(&mut self, agent: &mut dyn Agent, who: Who, place: &PlaceDef, generation: u64, n: usize, prompt: &str, mode: Mode, deadline: u64) -> Res<Attempt> {
        let tag = if who == Who::Specialist { "s" } else { "w" };
        let label = format!("{}-{tag}{generation}-{n}", safe(&place.id));
        let out = self.ask(agent, who, &label, prompt, mode, deadline)?;
        let reads = reads_of(&self.out.join(format!("streams/{label}.stream")), &self.run_dir);
        self.ledger.reads(&place.id, generation, &reads, now())?;
        let dir = self.out.join("attempts");
        write(&dir.join(format!("{label}.answer.md")), &out.result_text)?;
        let stop = stop_of(&out);
        let mut a = Attempt {
            who,
            generation,
            n,
            label: label.clone(),
            out,
            stop,
            problem: None,
            refused: false,
            edits: 0,
            outside: Vec::new(),
            check: None,
            fixed_by_format: Vec::new(),
            diff: String::new(),
            feedback: String::new(),
            entry: Value::Null,
            entry_problems: Vec::new(),
            reads,
            landing_refused: None,
        };
        if a.stop.is_some() {
            return Ok(a);
        }
        let parsed = gosort::parse(&a.out.result_text);
        let applied: Result<(Proposal, Option<Value>), String> = parsed.and_then(|ans| {
            a.edits = ans.edits.len();
            write_json(
                &dir.join(format!("{label}.proposal.json")),
                &json!({"edits": ans.edits.iter().map(|e| json!({"file": e.file, "old": e.old, "new": e.new})).collect::<Vec<_>>(), "entry": ans.entry}),
            )?;
            gosort::apply(self.go, self.job, &self.run_dir, place, &ans.edits).map(|p| (p, ans.entry))
        });
        let (prop, entry) = match applied {
            Err(p) => {
                a.refused = p.contains("only a planner adds one");
                a.feedback.clone_from(&p);
                a.problem = Some(p);
                self.ledger.result(&place.id, generation, &json!({"label": label, "failed_at": a.failed_at()}), now())?;
                return Ok(a);
            }
            Ok(x) => x,
        };
        a.outside.clone_from(&prop.outside);
        (a.entry, a.entry_problems) = check_entry(self.go, self.job, &self.run_dir, entry.as_ref());
        let sorted = gosort::sort(self.cfg, self.go, self.job, &self.run_dir, &self.landed, &place.id, &prop, deadline)?;
        for (rel, text) in &sorted.texts {
            a.diff.push_str(&udiff(&self.cfg.work, rel, &read(&self.run_dir.join(rel))?, text)?);
        }
        write(&dir.join(format!("{label}.diff")), &a.diff)?;
        let shares_file = self.job.places.iter().any(|p| p.id != place.id && !self.landed.contains(&p.id) && sorted.texts.contains_key(&p.file));
        let note = if shares_file && !sorted.run.passed { LINES_NOTE } else { "" };
        a.feedback = feedback(true, &sorted.run.feedback(), note);
        a.fixed_by_format.clone_from(&sorted.fixed_by_format);
        self.ledger.result(&place.id, generation, &json!({"label": label, "failed_at": a.failed_at(), "check": sorted.run.json()}), now())?;
        let passed = sorted.run.passed;
        a.check = Some(sorted.run.clone());
        if passed {
            self.ledger.entry(&place.id, generation, &a.entry, now())?;
            let output = format!("{}/{}/g{generation}/{n}", self.run, place.id);
            // The joins' version this place was given (step 2's joins never change: version 1).
            let given = self.ledger.place(&place.id)?.joins_version;
            match self.ledger.land(&place.id, generation, &output, given, &self.dispatcher, now()) {
                Ok(()) => {
                    for (rel, text) in &sorted.texts {
                        write(&self.run_dir.join(rel), text)?;
                    }
                    self.landed.insert(place.id.clone());
                }
                Err(why) => a.landing_refused = Some(why),
            }
        }
        Ok(a)
    }

    /// The account a successor starts from after a stall: the partial change, the last check, the entry so far.
    fn account(pr: &PlaceRun) -> String {
        let last = pr.attempts.iter().rev().find(|a| a.stop.is_none());
        let change = last.filter(|a| !a.diff.is_empty()).map_or_else(|| "none applied".to_owned(), |a| format!("\n```diff\n{}```", a.diff));
        let check = last.map_or_else(|| "none".to_owned(), |a| a.feedback.clone());
        let entry = last.map_or_else(|| "none".to_owned(), |a| a.entry.to_string());
        format!(
            "The worker before you at this place stalled and was stopped; its place came back to the ready set. Its \
             account:\n- its last change: {change}\n- the last check: {check}\n- its entry so far: {entry}\n\n"
        )
    }

    /// Works one place to its end (rule 9): the worker's attempts, a successor after a stall, the specialist, or the
    /// place leaves the loop.
    fn place(&mut self, agent: &mut dyn Agent, pid: &str) -> Res<PlaceRun> {
        let place = self.job.place(pid)?.clone();
        let mut pr = PlaceRun { place: pid.to_owned(), end: String::new(), landed_by: None, attempts: Vec::new(), stalls: 0, t0: now(), t1: 0 };
        let mut left = self.k;
        let mut account = String::new();
        'claims: while left > 0 {
            let t = now();
            let generation = self.ledger.claim(pid, &format!("worker:{}", self.arm.name()), self.lease_ms, t)?;
            let deadline = t.saturating_add(self.lease_ms);
            if self.arm == Arm::L && !self.live {
                let label = format!("loader-{}", safe(pid));
                self.load(agent, &label, deadline)?;
            }
            let entries = if self.arm == Arm::S { entries_text(&self.ledger.landed_entries()) } else { String::new() };
            let status = std::mem::take(&mut self.status);
            let body = worker_body(self.job, &place, self.line(&place), &entries, &status, &account);
            let tag = uuid()?.get(..8).unwrap_or_default().to_owned();
            let mut prompt = format!("Run {tag}.\n\n{body}");
            let mut mode = match self.arm {
                Arm::S => Mode::Fork(self.session.clone(), uuid()?),
                Arm::L => Mode::Resume(self.session.clone()),
            };
            loop {
                let n = pr.attempts.len().saturating_add(1);
                let a = self.attempt(agent, Who::Worker, &place, generation, n, &prompt, mode.clone(), deadline)?;
                let session = a.out.session_id.clone();
                let (stop, passed, landed, fb, applied) =
                    (a.stop.clone(), a.passed(), self.landed.contains(pid), a.feedback.clone(), a.problem.is_none());
                pr.attempts.push(a);
                if let Some(s) = stop.as_deref() {
                    if s == "token cap" {
                        pr.end = s.to_owned();
                        pr.t1 = now();
                        return Ok(pr);
                    }
                    if s != "watchdog" {
                        // B11: a platform-stopped worker is never retried or reworded.
                        self.ledger.leave(pid, generation, s, now())?;
                        pr.end = s.to_owned();
                        pr.t1 = now();
                        return Ok(pr);
                    }
                }
                if landed {
                    pr.end = "landed".to_owned();
                    pr.landed_by = Some(Who::Worker);
                    pr.t1 = now();
                    return Ok(pr);
                }
                left = left.saturating_sub(1);
                if stop.is_some() || now() > deadline || (passed && !landed) {
                    // A stall: the worker is fenced and the place returns to the ready set with its account.
                    pr.stalls = pr.stalls.saturating_add(1);
                    account = Self::account(&pr);
                    self.ledger.fence(pid, generation, "stall", &json!(account), now())?;
                    if self.arm == Arm::L {
                        self.live = false;
                    }
                    continue 'claims;
                }
                if left == 0 {
                    break 'claims;
                }
                if self.arm == Arm::L {
                    self.session.clone_from(&session);
                }
                prompt = if applied { fb } else { feedback(false, &fb, "") };
                mode = Mode::Resume(session);
            }
        }
        // The place leaves the worker's loop: to a specialist on the strongest model, which starts from the failed
        // attempts and the failing check. Ownership moves in one commit.
        let t = now();
        let generation = self.ledger.claim(pid, "specialist", self.lease_ms, t)?;
        let deadline = t.saturating_add(self.lease_ms);
        let body = worker_body(self.job, &place, self.line(&place), "", "", "");
        let failed: Vec<&Attempt> = pr.attempts.iter().filter(|a| a.who == Who::Worker && a.stop.is_none()).collect();
        let tag = uuid()?.get(..8).unwrap_or_default().to_owned();
        let mut prompt = format!("Run {tag}.\n\n{}", specialist_body(self.job, &body, &failed));
        let mut mode = Mode::New(uuid()?);
        for n in 1..=self.ks {
            let a = self.attempt(agent, Who::Specialist, &place, generation, n, &prompt, mode.clone(), deadline)?;
            let (stop, session, fb, applied) = (a.stop.clone(), a.out.session_id.clone(), a.feedback.clone(), a.problem.is_none());
            pr.attempts.push(a);
            if self.landed.contains(pid) {
                pr.end = "landed".to_owned();
                pr.landed_by = Some(Who::Specialist);
                self.status = format!("Your last place, `{pid}`, was finished by a specialist after your attempts; its landed text is in this folder.\n\n");
                pr.t1 = now();
                return Ok(pr);
            }
            if let Some(s) = stop {
                if s == "token cap" {
                    pr.end = s;
                    pr.t1 = now();
                    return Ok(pr);
                }
                break;
            }
            if now() > deadline {
                break;
            }
            prompt = if applied { fb } else { feedback(false, &fb, "") };
            mode = Mode::Resume(session);
        }
        let why = "left the loop: the specialist's attempts did not pass; it would go to the box's planner, which step 2 does not have";
        self.ledger.leave(pid, generation, why, now())?;
        self.status = format!("Your last place, `{pid}`, left the loop: no attempt passed the checks, so it stays as it was set back.\n\n");
        pr.end = "left the loop".to_owned();
        pr.t1 = now();
        Ok(pr)
    }

    /// The lens: one clean session on the landed work, from one angle (2-OD8); recorded only (2-OD9).
    fn lens(&mut self, agent: &mut dyn Agent, places: &[PlaceRun], diff: &str, deadline: u64) -> Res<Value> {
        let list: String = places
            .iter()
            .map(|p| format!("- `{}` in {}: {}\n", p.place, self.job.place(&p.place).map(|d| d.file.clone()).unwrap_or_default(), if p.end == "landed" { "landed".to_owned() } else { format!("not landed ({})", p.end) }))
            .collect();
        let tag = uuid()?.get(..8).unwrap_or_default().to_owned();
        let o = self.ask(agent, Who::Lens, "lens", &format!("Run {tag}.\n\n{}", lens_body(self.job, &list, diff)), Mode::New(uuid()?), deadline)?;
        write(&self.out.join("lens.answer.md"), &o.result_text)?;
        let parsed = last_json(&o.result_text);
        let v = parsed.clone().unwrap_or(Value::Null);
        let ids: BTreeSet<&str> = self.job.places.iter().map(|p| p.id.as_str()).collect();
        let mut problems = Vec::new();
        if let Err(e) = &parsed {
            problems.push(if e.is_empty() { "no json block".to_owned() } else { format!("json: {e}") });
        }
        let findings = v.get("findings").and_then(Value::as_array).cloned().unwrap_or_default();
        if parsed.is_ok() && v.get("findings").and_then(Value::as_array).is_none() {
            problems.push("no `findings` list".to_owned());
        }
        for (k, f) in findings.iter().enumerate() {
            let sev = f.get("severity").and_then(Value::as_str).unwrap_or_default();
            if !SEVERITIES.contains(&sev) {
                problems.push(format!("finding {}: severity `{sev}`", k.saturating_add(1)));
            }
            let pl = f.get("place").and_then(Value::as_str).unwrap_or_default();
            if !pl.is_empty() && !ids.contains(pl) {
                problems.push(format!("finding {}: `{pl}` is not a place", k.saturating_add(1)));
            }
        }
        let r = json!({"session": o.session_id, "stop": stop_of(&o), "usage": o.usage().json(), "first_call": o.first().map(|u| u.json()), "findings": findings, "form_problems": problems});
        self.extra.push(json!({"who": "lens", "label": "lens", "session": o.session_id, "usage": o.usage().json()}));
        Ok(r)
    }
}

/// The run's result against the fixed folder: the whole diff, and each place's function as it ended.
fn final_diff(cfg: &Config, go: &Go, job: &Job, run_dir: &Path, out: &Path) -> Res<String> {
    let files: BTreeSet<&String> = job.places.iter().map(|p| &p.file).collect();
    let mut d = String::new();
    for f in files {
        d.push_str(&udiff(&cfg.work, f, &read(&job.fixed.join(f))?, &read(&run_dir.join(f))?)?);
    }
    write(&out.join("final.diff"), &d)?;
    for p in &job.places {
        let t = read(&run_dir.join(&p.file))?;
        let text = gosort::find(go, &t, "func", &p.id).map(|i| i.text(&t).to_owned()).unwrap_or_default();
        write(&out.join(format!("final/{}.go", safe(&p.id))), &text)?;
    }
    Ok(d)
}

/// One run: a copy of the fixed folder, the loader, every place in `order`, the whole check, the lens. The row.
#[allow(clippy::too_many_arguments)]
fn one_run(cfg: &Config, go: &Go, job: &Job, agent: &mut dyn Agent, id: &str, arm: Arm, order: &[String], out: &Path) -> Res<Value> {
    let t0 = now();
    let (h0, _) = tree_hash(&job.fixed)?;
    if h0 != job.fixed_hash {
        return Err(format!("{}: the fixed folder's hash is {h0}, not {}", job.id, job.fixed_hash));
    }
    let run_dir = cfg.w(&format!("s2/runs/{id}/tree"));
    remove(&run_dir)?;
    if let Some(d) = run_dir.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    clone_dir(&job.fixed, &run_dir)?;
    cmd("chmod", &["-R", "u+w", &run_dir.to_string_lossy()], None)?;
    let dispatcher = format!("kit2-step2:{}:{id}", std::process::id());
    let lease_ms = cfg.need("watchdog_min", "2-OD11")?.saturating_mul(60_000);
    let ledger_path = out.join("ledger.jsonl");
    if ledger_path.exists() {
        return Err(format!("{id}: a ledger is there already ({}); a run is never restarted silently", ledger_path.display()));
    }
    let mut ctx = Ctx {
        cfg,
        go,
        job,
        run: id.to_owned(),
        arm,
        run_dir: run_dir.clone(),
        out: out.to_path_buf(),
        ledger: Ledger::open(&ledger_path, &dispatcher, 1)?,
        dispatcher,
        landed: BTreeSet::new(),
        session: String::new(),
        live: false,
        status: String::new(),
        lease_ms,
        k: usize::try_from(cfg.need("attempts", "2-OD6")?).unwrap_or(1),
        ks: usize::try_from(cfg.need("specialist_attempts", "2-OD6")?).unwrap_or(1),
        extra: Vec::new(),
    };
    for p in order {
        ctx.ledger.add(p, now())?;
    }
    ctx.load(agent, "loader", now().saturating_add(lease_ms))?;
    let mut places = Vec::new();
    let mut end = "done".to_owned();
    for p in order {
        let pr = ctx.place(agent, p)?;
        let capped = pr.end == "token cap";
        places.push(pr);
        if capped {
            end = "stopped: token cap".to_owned();
            break;
        }
    }
    let deadline = now().saturating_add(lease_ms);
    let (whole, traced, untraced) = gosort::whole(cfg, go, job, &run_dir, deadline)?;
    let diff = final_diff(cfg, go, job, &run_dir, out)?;
    let lens = if end == "done" { ctx.lens(agent, &places, &diff, deadline)? } else { Value::Null };
    let (h1, _) = tree_hash(&job.fixed)?;
    let state = |s: State| ctx.ledger.places.values().filter(|p| p.state == s).count();
    let usage_of = |w: &str| {
        ctx.extra
            .iter()
            .filter(|e| e.get("who").and_then(Value::as_str) == Some(w))
            .filter_map(|e| e.get("usage"))
            .fold(Usage::default(), |u, x| u.plus(&usage_json(x)))
    };
    let by = |w: Who| places.iter().flat_map(|p| p.attempts.iter()).filter(|a| a.who == w).fold(Usage::default(), |u, a| u.plus(&a.out.usage()));
    Ok(json!({
        "run": id, "job": job.id, "commit": job.commit, "arm": arm.name(), "order": order, "end": end, "t0": t0, "t1": now(),
        "started": iso(t0), "run_dir": run_dir, "dispatcher": ctx.dispatcher,
        "fixed_hash_before": h0, "fixed_hash_after": h1, "fixed_unchanged": h0 == h1,
        "landed": state(State::Landed), "left": state(State::Left), "places_total": order.len(),
        "places": places.iter().map(PlaceRun::json).collect::<Vec<_>>(),
        "whole_check": {"run": whole.json(), "passed": whole.passed, "traced": traced, "untraced": untraced},
        "lens": lens, "sessions": ctx.extra,
        "usage": {"loader": usage_of("loader").json(), "worker": by(Who::Worker).json(), "specialist": by(Who::Specialist).json(), "lens": usage_of("lens").json()},
    }))
}

/// A usage record back from its JSON.
pub(crate) fn usage_json(v: &Value) -> Usage {
    let g = |k: &str| v.get(k).and_then(Value::as_u64).unwrap_or(0);
    Usage { input: g("input"), cache_write: g("cache_write"), cache_read: g("cache_read"), output: g("output") }
}

// ---------------------------------------------------------------------------------------------------------------
// The self-test (2-S4): fake sessions through both arms; real checks; no model call.
// ---------------------------------------------------------------------------------------------------------------

/// The place a worker's message names.
fn named_place(prompt: &str) -> String {
    prompt
        .split_once("Your place: `")
        .and_then(|(_, r)| r.split_once('`'))
        .map(|(p, _)| p.to_owned())
        .unwrap_or_default()
}

/// A fake answer: replace the place's text as set back by `new`, with an entry.
fn fake_answer(p: &PlaceDef, old: &str, new: &str, entry: &Value) -> String {
    let v = json!({"edits": [{"file": p.file, "old": old, "new": new}], "entry": entry});
    format!("Here it is.\n\n```json\n{}\n```", serde_json::to_string_pretty(&v).unwrap_or_default())
}

/// The self-test's checks, as they pass or fail.
pub(crate) struct Tally {
    pub(crate) lines: Vec<String>,
    pub(crate) ok: bool,
}

impl Tally {
    pub(crate) fn note(&mut self, cond: bool, what: &str) {
        self.ok &= cond;
        self.lines.push(format!("- {} {what}", if cond { "PASS" } else { "FAIL" }));
    }
}

fn selftest(cfg: &Config) -> Res<String> {
    let go = Go::new()?;
    let base = cfg.out("selftest");
    remove(&base)?;
    let mut t = Tally { lines: Vec::new(), ok: true };
    for (jid, arm) in [("j1", Arm::S), ("j2", Arm::L)] {
        let job = Job::load(cfg, jid)?;
        let set_back: BTreeMap<String, String> = job
            .places
            .iter()
            .map(|p| {
                let t = read(&job.fixed.join(&p.file)).unwrap_or_default();
                (p.id.clone(), gosort::find(&go, &t, "func", &p.id).map(|i| i.text(&t).to_owned()).unwrap_or_default())
            })
            .collect();
        let ids: Vec<String> = job.places.iter().map(|p| p.id.clone()).collect();
        let pick = |k: usize| ids.get(k).cloned().unwrap_or_default();
        let (p1, p2, p3, p4) = (pick(0), pick(1), pick(2), pick(3));
        let first_file = job.places.first().map(|p| p.file.clone()).unwrap_or_default();
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        let places = job.places.clone();
        let answer = |who: Who, label: &str, _prompt: &str| -> Out {
            match who {
                Who::Loader => return said("loaded"),
                Who::Lens => return said(&format!("```json\n{{\"findings\": [{{\"place\": \"{p1}\", \"severity\": \"observation\", \"at\": \"{first_file}:1\", \"note\": \"self-test\"}}]}}\n```")),
                Who::Worker | Who::Specialist | Who::Planner => {}
            }
            // The place, from the attempt's label (`<place>-w<generation>-<n>`): a follow-up message does not name it.
            let Some(p) = places.iter().find(|p| label.starts_with(&format!("{}-", safe(&p.id)))) else {
                return said("no place");
            };
            let n = {
                let c = counts.entry(format!("{who:?}{}", p.id)).or_insert(0);
                *c = c.saturating_add(1);
                *c
            };
            let old = set_back.get(&p.id).cloned().unwrap_or_default();
            let right = fake_answer(p, &old, &p.commit_text, &json!({"decided": [{"at": format!("{}:1", p.file), "text": format!("SELFTEST-ENTRY {}", p.id)}], "found": [{"at": "somewhere vague", "text": "a hint"}], "half_done": []}));
            if arm == Arm::L {
                return said(&right);
            }
            if p.id == p2 && who == Who::Worker && n == 1 {
                return said(&fake_answer(p, &old, &format!("{}\n\nfunc kit2SelftestHelper() {{}}", p.commit_text), &json!({})));
            }
            if p.id == p3 && who == Who::Worker && n == 1 {
                return Out { stopped: Some("watchdog".to_owned()), ..Out::default() };
            }
            if p.id == p4 && who == Who::Worker {
                return said(&fake_answer(p, &old, &old.replacen('{', "{\n\tvar _ = kit2SelftestUndefined", 1), &json!({})));
            }
            said(&right)
        };
        let mut fake = Fake { answer, sent: Vec::new() };
        let id = format!("selftest-{jid}");
        let out = base.join(&id);
        let row = one_run(cfg, &go, &job, &mut fake, &id, arm, &ids, &out)?;
        write_json(&out.join("row.json"), &row)?;
        let sent = &fake.sent;
        let place_row = |pid: &str| row.get("places").and_then(Value::as_array).and_then(|a| a.iter().find(|p| p.get("place").and_then(Value::as_str) == Some(pid))).cloned().unwrap_or_default();
        t.lines.push(format!("\n### {jid}, arm {}\n", arm.name()));
        t.note(row.get("landed").and_then(Value::as_u64) == u64::try_from(ids.len()).ok(), &format!("every place landed ({} of {})", row.get("landed").and_then(Value::as_u64).unwrap_or(0), ids.len()));
        t.note(row.pointer("/whole_check/passed").and_then(Value::as_bool) == Some(true), "the whole check passes on the run's result");
        t.note(row.get("fixed_unchanged").and_then(Value::as_bool) == Some(true), "the fixed folder is unchanged");
        t.note(row.pointer("/lens/form_problems").and_then(Value::as_array).is_some_and(Vec::is_empty) && row.pointer("/lens/findings").and_then(Value::as_array).is_some_and(|f| f.len() == 1), "a fake lens answer is parsed and fits the form");
        if arm == Arm::S {
            let to_p2: Vec<&(Who, String, String)> = sent.iter().filter(|(w, _, p)| *w == Who::Worker && named_place(p) == p2).collect();
            t.note(to_p2.first().is_some_and(|(_, _, m)| m.contains(&format!("SELFTEST-ENTRY {p1}")) && m.contains("(hint)")), "an entry reaches the next start (an unchecked item is marked a hint)");
            let a2 = place_row(&p2);
            t.note(a2.pointer("/attempts/0/refused_shared_item").and_then(Value::as_bool) == Some(true) && a2.pointer("/attempts/1/passed").and_then(Value::as_bool) == Some(true) && a2.get("landed_by").and_then(Value::as_str) == Some("worker"), "a new shared helper outside the place is refused, and the worker's next attempt lands");
            let a3 = place_row(&p3);
            t.note(a3.get("stalls").and_then(Value::as_u64) == Some(1) && a3.pointer("/attempts/1/generation").and_then(Value::as_u64) == Some(2), "a stall is fenced and the successor holds the next generation");
            t.note(sent.iter().any(|(w, _, m)| *w == Who::Worker && named_place(m) == p3 && m.contains("stalled and was stopped")), "the successor starts from the stalled worker's account");
            let mut l = Ledger::open(&out.join("ledger.jsonl"), "selftest-reader", 1)?;
            t.note(l.result(&p3, 1, &json!({"late": true}), now()).is_err(), "a late result from the old generation is refused");
            let a4 = place_row(&p4);
            let at_vet = a4.get("failed_attempts_by_check").and_then(Value::as_array).is_some_and(|f| f.len() == 3 && f.iter().all(|x| x.as_str() == Some("failed at build and types")));
            t.note(a4.get("landed_by").and_then(Value::as_str) == Some("specialist") && a4.get("worker_attempts").and_then(Value::as_u64) == Some(3) && at_vet, "after 3 worker attempts that fail the build check, the specialist lands the place");
            t.note(sent.iter().any(|(w, _, m)| *w == Who::Specialist && m.contains("Attempt 3: failed at build and types") && m.contains("kit2SelftestUndefined")), "the specialist starts from the failed attempts and the failing check");
        } else {
            let resumed = sent.iter().filter(|(w, _, _)| *w == Who::Worker).count();
            t.note(resumed == ids.len() && sent.iter().filter(|(w, _, _)| *w == Who::Loader).count() == 1, "one session: one loader, then every place sent to it in turn");
        }
    }
    let text = format!("# Step 2 self-test (2-S4)\n\n{}. Fake sessions, real checks, no model call.\n{}\n", if t.ok { "Passed" } else { "FAILED" }, t.lines.join("\n"));
    write(&cfg.out("selftest.md"), &text)?;
    if t.ok { Ok(text) } else { Err(text) }
}

// ---------------------------------------------------------------------------------------------------------------
// The schedule and the runs.
// ---------------------------------------------------------------------------------------------------------------

/// Progress, to standard error and `step2/runs/progress.log`.
pub(crate) fn say(cfg: &Config, line: &str) {
    use std::io::Write as _;
    let l = format!("{} {line}\n", iso(now()));
    kit_queue::sys::err(&l);
    let path = cfg.out("runs/progress.log");
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).unwrap_or_default();
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        f.write_all(l.as_bytes()).unwrap_or_default();
    }
}

/// The machine's state before a run, recorded (2-OD14 as changed on 4 Dec): the same CLI is required; unrelated heavy
/// processes are recorded but do not stop the set, because step 2 measures faults and tokens, not time.
pub(crate) fn ready(cfg: &Config, cli: &str) -> Res<Value> {
    let now_cli = machine::cli_version(cfg)?;
    if now_cli != cli {
        return Err(format!("the CLI version changed to {now_cli}; the set stops"));
    }
    let heavy = machine::heavy(cfg, &[])?;
    if !heavy.is_empty() {
        say(cfg, &format!("unrelated heavy processes, recorded: {}", heavy.join(", ")));
    }
    Ok(json!({"heavy": heavy, "snapshot": machine::snapshot(cfg)}))
}

/// The job ids of the config.
fn job_ids(cfg: &Config) -> Vec<String> {
    cfg.v
        .get("jobs")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|j| j.get("id").and_then(Value::as_str).map(str::to_owned)).collect())
        .unwrap_or_default()
}

/// The seeded order of a job's places for repetition `rep` (both arms use it: 2-OD4).
fn order_of(cfg: &Config, job: &Job, rep: u64) -> Res<Vec<String>> {
    let seed = cfg.need("seed", "the seed")?;
    let mut ids: Vec<String> = job.places.iter().map(|p| p.id.clone()).collect();
    Rng::new(fnv(seed, format!("{}-{rep}", job.id).as_bytes())).shuffle(&mut ids);
    Ok(ids)
}

/// `schedule`: every job × arm × repetition, in a seeded order, saved before the first run.
fn schedule(cfg: &Config) -> Res<String> {
    let path = cfg.out("schedule.json");
    if path.exists() {
        return Err("step2/schedule.json is there already; it is never made again".to_owned());
    }
    let reps = cfg.need("runs_per_arm", "2-OD3")?;
    let mut runs = Vec::new();
    for rep in 1..=reps {
        for jid in job_ids(cfg) {
            let job = Job::load(cfg, &jid)?;
            let order = order_of(cfg, &job, rep)?;
            for arm in ["S", "L"] {
                runs.push(json!({"job": jid, "arm": arm, "rep": rep, "order": order}));
            }
        }
    }
    Rng::new(cfg.need("seed", "the seed")?).shuffle(&mut runs);
    for (k, r) in runs.iter_mut().enumerate() {
        if let Some(o) = r.as_object_mut() {
            o.insert("id".to_owned(), json!(format!("r{:02}", k.saturating_add(1))));
        }
    }
    let v = json!({"seed": cfg.n("seed"), "cli": machine::cli_version(cfg)?, "made": iso(now()), "runs": runs});
    write_json(&path, &v)?;
    Ok(format!("{} runs scheduled in step2/schedule.json", runs.len()))
}

/// Tokens already spent by the sessions logged under `dir` (every `calls.jsonl` below it).
pub(crate) fn spent_under(dir: &Path) -> u64 {
    let mut total = 0u64;
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.filter_map(Result::ok) {
            let calls = e.path().join("calls.jsonl");
            total = jsonl(&calls)
                .iter()
                .filter_map(|v| v.pointer("/out/usage/sum").and_then(Value::as_u64))
                .fold(total, u64::saturating_add);
        }
    }
    total
}

/// Runs `(id, job, arm, order)` with real sessions under `dir`, rows to `dir/rows.jsonl`, within cap `cap_key`.
fn live_runs(cfg: &Config, dir: &Path, runs: &[(String, String, Arm, Vec<String>)], cap_key: &str, cli: &str) -> Res<String> {
    let go = Go::new()?;
    let limit = cfg.need(cap_key, "2-OD13 (the cap)")?;
    let done: BTreeSet<String> = jsonl(&dir.join("rows.jsonl")).iter().filter_map(|r| r.get("run").and_then(Value::as_str).map(str::to_owned)).collect();
    let mut n = 0usize;
    for (id, jid, arm, order) in runs {
        if done.contains(id) {
            continue;
        }
        let machine = ready(cfg, cli)?;
        let job = Job::load(cfg, jid)?;
        let out = dir.join(id);
        let spent = spent_under(dir);
        if spent >= limit {
            return Err(format!("the cap `{cap_key}` ({limit}) is reached ({spent}); the set stops"));
        }
        say(cfg, &format!("run {id}: job {jid}, arm {}, {} places; tokens so far {spent} of {limit}", arm.name(), order.len()));
        let mut live = Live { cfg, cwd: cfg.w(&format!("s2/runs/{id}/tree")), out: out.clone(), cap: Cap { limit, spent } };
        let mut row = one_run(cfg, &go, &job, &mut live, id, *arm, order, &out)?;
        if let Some(o) = row.as_object_mut() {
            o.insert("machine".to_owned(), machine);
            o.insert("cap".to_owned(), json!({"key": cap_key, "limit": limit, "spent_after": live.cap.spent}));
        }
        append_jsonl(&dir.join("rows.jsonl"), &row)?;
        n = n.saturating_add(1);
        say(cfg, &format!(
            "run {id} {}: landed {} of {}, whole check {}, tokens {}",
            row.get("end").and_then(Value::as_str).unwrap_or_default(),
            row.get("landed").and_then(Value::as_u64).unwrap_or(0),
            order.len(),
            if row.pointer("/whole_check/passed").and_then(Value::as_bool) == Some(true) { "passed" } else { "failed" },
            live.cap.spent.saturating_sub(spent)
        ));
        if row.get("end").and_then(Value::as_str) != Some("done") {
            return Err(format!("run {id} ended `{}`; the set stops", row.get("end").and_then(Value::as_str).unwrap_or_default()));
        }
    }
    Ok(format!("{n} runs done under {}", dir.display()))
}

/// `calibrate`: one real run per arm on the first job, apart from the results (2-S6).
fn calibrate(cfg: &Config) -> Res<String> {
    let jid = job_ids(cfg).into_iter().next().ok_or("no job")?;
    let job = Job::load(cfg, &jid)?;
    let order = order_of(cfg, &job, 0)?;
    let runs = vec![
        ("cal-S".to_owned(), jid.clone(), Arm::S, order.clone()),
        ("cal-L".to_owned(), jid, Arm::L, order),
    ];
    live_runs(cfg, &cfg.out("calibration"), &runs, "cap_calibration", &machine::cli_version(cfg)?)
}

/// `run`: the schedule from where it stopped.
fn run(cfg: &Config) -> Res<String> {
    let sched = read_json(&cfg.out("schedule.json"))?;
    let cli = sched.get("cli").and_then(Value::as_str).unwrap_or_default().to_owned();
    let runs: Vec<(String, String, Arm, Vec<String>)> = sched
        .get("runs")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .map(|r| {
            let s = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
            let order = r.get("order").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default();
            Ok((s("id"), s("job"), Arm::of(&s("arm"))?, order))
        })
        .collect::<Res<_>>()?;
    live_runs(cfg, &cfg.out("runs"), &runs, "cap_step2", &cli)
}

/// `status`: how far the runs are.
fn status(cfg: &Config) -> Res<String> {
    let sched = read_json(&cfg.out("schedule.json")).unwrap_or_default();
    let total = sched.get("runs").and_then(Value::as_array).map_or(0, Vec::len);
    let rows = jsonl(&cfg.out("runs/rows.jsonl"));
    let cal = jsonl(&cfg.out("calibration/rows.jsonl"));
    Ok(format!(
        "calibration rows {}; runs {} of {total}; tokens: calibration {}, runs {}",
        cal.len(),
        rows.len(),
        spent_under(&cfg.out("calibration")),
        spent_under(&cfg.out("runs"))
    ))
}

/// `kit2 step2 --config <step2/config.json> <prepare|selftest|calibrate|schedule|run|status>`.
pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    match args.iter().map(String::as_str).find(|a| ["prepare", "selftest", "calibrate", "schedule", "run", "status"].contains(a)) {
        Some("prepare") => gosort::prepare(&cfg),
        Some("selftest") => selftest(&cfg),
        Some("calibrate") => calibrate(&cfg),
        Some("schedule") => schedule(&cfg),
        Some("run") => run(&cfg),
        Some("status") => status(&cfg),
        _ => Err("usage: kit2 step2 --config <step2/config.json> <prepare|selftest|calibrate|schedule|run|status>".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_place_is_read_from_a_workers_message() {
        assert_eq!(named_place("x\nYour place: `Engine.jobCost` in a.go"), "Engine.jobCost");
        assert_eq!(named_place("no place"), "");
    }

    #[test]
    fn entries_mark_hints_and_show_every_list() {
        let e = json!({"decided": [{"at": "a.go:3", "text": "kept x", "checked": "file:line"}], "found": [{"at": "vague", "text": "y", "checked": "hint"}], "half_done": []});
        let t = entries_text(&[("P".to_owned(), e)]);
        assert!(t.contains("decided: kept x — at a.go:3\n"));
        assert!(t.contains("found: y — at vague (hint)"));
        assert_eq!(entries_text(&[]), "");
    }
}
