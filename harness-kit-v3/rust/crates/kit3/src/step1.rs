//! S5 and S6: the loader, the three workers, the program that applies and checks their proposals, the schedule, and
//! the runs of test step 1 (design section 10: "time to a first correct write and to a passed place for (a) a worker
//! copied from a loaded prefix, (b) a cold worker handed joins and locations, (c) a long-lived worker's next place.
//! With the cache warm and lapsed. Several starts per arm.").
//!
//! `kit2 step1 --config <step1/config.json> <selftest|schedule|run|status>`:
//! - `selftest` (S5's check, no model call): the reference proposal of every task passes, a wrong one fails and its
//!   few lines go back to the worker, the attempt limit ends a run, the fixed folder is unchanged, and two checks of
//!   the same proposal from fresh build-cache clones are timed;
//! - `calibrate` runs one real worker in the twin of the fixed folder, apart from the results, to try the rig end to
//!   end and to measure what a run costs (the step-1 cap is set from it);
//! - `schedule` saves the seeded schedule before the first run (`step1/schedule.json`);
//! - `run` carries out the schedule from where it stopped, one step at a time (rows in `step1/runs/<date>.jsonl`,
//!   every attempt's answer, proposal and diff in `step1/diffs/<run>/`, every session invocation in
//!   `step1/calls.jsonl`);
//! - `status` says how far the schedule is.
//!
//! Workers propose and never write (rule 8): their tools only read, and a program applies their exact-text
//! replacements in a fresh check copy that holds the commit with only the timed place set back (implementation
//! detail 2), runs the checks, and sends a failure back in a few lines (rule 9).

use crate::check::{self, Run};
use crate::config::Config;
use crate::machine;
use crate::prompts;
use crate::rs::{Kind, Scanner};
use crate::session::{self, Cap, Mode, Opts, Out, Usage};
use crate::site::{checks_md, udiff};
use crate::util::{Res, Rng, append_jsonl, iso, jsonl, now, read, read_json, secs, tree_hash, uuid, write, write_json};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// One task: a suitable place of the site.
#[derive(Debug, Clone)]
struct Task {
    id: String,
    file: String,
    /// 1-based line of the place in the fixed folder (what the worker sees).
    line: usize,
    qual: String,
}

/// One exact-text replacement of a proposal.
#[derive(Debug, Clone)]
struct Edit {
    file: String,
    old: String,
    new: String,
}

/// What every worker is handed, and what the program checks against.
struct Site {
    tasks: Vec<Task>,
    join: String,
    checks: String,
    record: String,
    bare: u64,
    fixed: PathBuf,
    scanner: Scanner,
}

impl Site {
    fn load(cfg: &Config) -> Res<Self> {
        let t = read_json(&cfg.out("site/tasks.json"))?;
        let tasks = t
            .get("order")
            .and_then(Value::as_array)
            .ok_or("step1/site/tasks.json has no order")?
            .iter()
            .map(|v| {
                let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
                Task {
                    id: s("id"),
                    file: s("file"),
                    line: v.get("line").and_then(Value::as_u64).and_then(|x| usize::try_from(x).ok()).unwrap_or(0),
                    qual: s("qual"),
                }
            })
            .collect();
        let facts = read_json(&cfg.out("probe/facts.json")).unwrap_or_else(|_| json!({}));
        Ok(Self {
            tasks,
            join: read(&cfg.out("reference/join.diff"))?,
            checks: checks_md(cfg),
            record: read(&cfg.out("site/record.md"))?,
            bare: facts.get("bare_prefix").and_then(Value::as_u64).unwrap_or(0),
            fixed: cfg.w("fixed"),
            scanner: Scanner::new()?,
        })
    }

    fn task(&self, id: &str) -> Res<&Task> {
        self.tasks.iter().find(|t| t.id == id).ok_or_else(|| format!("no task `{id}`"))
    }

    /// The task's file as the check copy holds it before any proposal: the commit with only this place set back.
    fn setback(cfg: &Config, task: &Task) -> Res<String> {
        let v = read_json(&cfg.w(&format!("setback/{}.json", task.id)))?;
        v.get("text").and_then(Value::as_str).map(str::to_owned).ok_or_else(|| format!("setback/{}.json has no text", task.id))
    }

    /// The worker's message for a task (the same for every arm, under a new random run tag).
    fn message(&self, task: &Task) -> Res<String> {
        let tag = uuid()?.get(..8).unwrap_or_default().to_owned();
        Ok(prompts::worker(&tag, &self.join, &self.checks, &task.qual, &task.file, task.line))
    }

    /// The whole text of the place's function in `src`.
    fn function(&self, src: &str, qual: &str) -> Option<String> {
        self.scanner
            .items(src)
            .into_iter()
            .find(|i| i.kind == Kind::Fn && i.qual() == qual)
            .map(|i| i.text(src).to_owned())
    }

    /// The place's function in `src`: where its body starts and ends, and the body.
    fn place<'s>(&self, src: &'s str, qual: &str) -> Option<(usize, usize, &'s str)> {
        self.scanner
            .items(src)
            .into_iter()
            .find(|i| i.kind == Kind::Fn && i.qual() == qual)
            .map(|i| (i.head_end.saturating_sub(1), i.end, i.body_of(src)))
    }
}

/// Asks a worker; a live session, or the self-test's fake.
trait Worker {
    /// Sends `prompt` in `mode` and gives what came back.
    fn ask(&mut self, label: &str, prompt: &str, mode: Mode, deadline: u64) -> Res<Out>;
}

/// A real `claude -p` session in the fixed folder.
struct Live<'a> {
    cfg: &'a Config,
    /// The folder sessions run in (the fixed folder; its twin for the calibration run).
    cwd: PathBuf,
    /// Where every invocation is logged.
    log: PathBuf,
    cap: Cap,
    /// The run (or step) the next invocations belong to.
    run: String,
    /// The last API response of any invocation in the fixed folder (the last hit on the shared system layer).
    last_hit: u64,
}

impl Worker for Live<'_> {
    fn ask(&mut self, label: &str, prompt: &str, mode: Mode, deadline: u64) -> Res<Out> {
        let stream = self.cfg.out(&format!("streams/{}/{label}.stream", self.run));
        let model = self.cfg.s("model")?;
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
        if let Some(t) = out.last_hit() {
            self.last_hit = self.last_hit.max(t);
        }
        append_jsonl(
            &self.log,
            &json!({"run": self.run, "label": label, "mode": mode_json, "prompt_chars": prompt.len(), "out": out.json()}),
        )?;
        Ok(out)
    }
}

/// The self-test's worker: canned answers, and the messages it was sent.
struct Fake {
    answers: Vec<String>,
    sent: Vec<String>,
}

impl Worker for Fake {
    fn ask(&mut self, _label: &str, prompt: &str, _mode: Mode, _deadline: u64) -> Res<Out> {
        let answer = self.answers.get(self.sent.len()).cloned().unwrap_or_default();
        self.sent.push(prompt.to_owned());
        let t = now();
        Ok(Out {
            session_id: "fake".to_owned(),
            t_spawn: t,
            t_first_line: Some(t),
            t_result: Some(t),
            t_exit: t,
            result_text: answer,
            ..Out::default()
        })
    }
}

/// The replacements in an answer: its last fenced block tagged json (the form the worker was asked for).
fn parse(answer: &str) -> Result<Vec<Edit>, String> {
    let v = crate::util::last_json(answer).map_err(|e| {
        if e.is_empty() { "Your answer has no ```json block of replacements.".to_owned() } else { format!("Your json block does not parse: {e}.") }
    })?;
    let list = v.as_array().ok_or("Your json block is not a list of replacements.")?;
    if list.is_empty() {
        return Err("Your json block has no replacement in it.".to_owned());
    }
    list.iter()
        .enumerate()
        .map(|(k, e)| {
            let g = |f: &str| {
                e.get(f)
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .ok_or_else(|| format!("Replacement {} has no text field `{f}`.", k.saturating_add(1)))
            };
            Ok(Edit { file: g("file")?, old: g("old")?, new: g("new")? })
        })
        .collect()
}

/// A proposal applied: the changed files' texts, and what changed outside the place (L3, the program's part).
struct Applied {
    files: Vec<(String, String)>,
    outside: Vec<String>,
    diff: String,
    /// The place's whole function after the change (for the blinded review).
    place: String,
}

/// Applies `edits` to the check copy's texts (L1). A replacement must name a file of the site and its old text must
/// occur exactly once (implementation detail 1).
fn apply(cfg: &Config, site: &Site, task: &Task, edits: &[Edit]) -> Result<Applied, String> {
    let start = Site::setback(cfg, task)?;
    let base = cfg.w("check-base");
    let dirs = cfg.list("check_dirs");
    let fixed_prefix = format!("{}/", site.fixed.to_string_lossy());
    let mut texts: BTreeMap<String, (String, String)> = BTreeMap::new();
    texts.insert(task.file.clone(), (start.clone(), start));
    for (k, e) in edits.iter().enumerate() {
        let n = k.saturating_add(1);
        let rel = e.file.trim().trim_start_matches(&fixed_prefix).trim_start_matches("./").to_owned();
        let inside = dirs.iter().any(|d| rel.starts_with(&format!("{d}/")));
        if rel.starts_with('/') || rel.split('/').any(|p| p == "..") || !inside || !base.join(&rel).is_file() {
            return Err(format!("Replacement {n}: `{}` is not a file of this site.", e.file));
        }
        if e.old.is_empty() {
            return Err(format!("Replacement {n}: the text to replace is empty."));
        }
        if !texts.contains_key(&rel) {
            let t = read(&base.join(&rel))?;
            texts.insert(rel.clone(), (t.clone(), t));
        }
        let Some((_, cur)) = texts.get_mut(&rel) else {
            return Err(format!("Replacement {n}: `{rel}` could not be read."));
        };
        let count = cur.matches(&e.old).count();
        if count != 1 {
            return Err(format!(
                "Replacement {n}: the text to replace occurs {count} times in {rel} (it must occur exactly once). The \
                 checked copy holds this folder's text of your place; text elsewhere in the file can differ."
            ));
        }
        *cur = cur.replacen(&e.old, &e.new, 1);
    }
    let mut outside = Vec::new();
    let mut diff = String::new();
    let mut files = Vec::new();
    let place = texts.get(&task.file).and_then(|(_, after)| site.function(after, &task.qual)).unwrap_or_default();
    for (rel, (before, after)) in &texts {
        if before == after {
            continue;
        }
        diff.push_str(&udiff(&cfg.work, rel, before, after)?);
        files.push((rel.clone(), after.clone()));
        if *rel != task.file {
            outside.push(format!("{rel} changed"));
            continue;
        }
        match (site.place(before, &task.qual), site.place(after, &task.qual)) {
            (Some((b0, b1, _)), Some((a0, a1, _))) => {
                if before.get(..b0) != after.get(..a0) {
                    outside.push(format!("{rel}: text before the body of `{}` changed", task.qual));
                }
                if before.get(b1..) != after.get(a1..) {
                    outside.push(format!("{rel}: text after the body of `{}` changed", task.qual));
                }
            }
            _ => outside.push(format!("{rel}: `{}` is no longer found as a function", task.qual)),
        }
    }
    Ok(Applied { files, outside, diff, place })
}

/// One attempt: the worker's answer, the program's L1, L2 and L3 results, and its timings.
struct Attempt {
    n: usize,
    out: Out,
    /// The proposal did not parse or apply (L1 failed): what the worker is told.
    problem: Option<String>,
    edits: usize,
    outside: Vec<String>,
    check: Option<Run>,
    apply_ms: u64,
    diff: String,
    /// The answer (with its proposal) was complete.
    t_proposal: u64,
    /// What the next attempt is sent, when this one failed.
    feedback: String,
}

impl Attempt {
    fn passed(&self) -> bool {
        self.check.as_ref().is_some_and(|c| c.passed)
    }

    /// When this attempt's work ended (its check, or its answer).
    fn t_end(&self) -> u64 {
        self.check.as_ref().map_or_else(|| self.out.t_exit.max(self.t_proposal), |c| c.t1)
    }

    fn json(&self) -> Value {
        json!({
            "n": self.n, "session": self.out.session_id, "t_spawn": self.out.t_spawn, "t_first_line": self.out.t_first_line,
            "t_proposal": self.t_proposal, "startup_ms": self.out.t_first_line.map(|t| t.saturating_sub(self.out.t_spawn)),
            "model_ms": self.t_proposal.saturating_sub(self.out.t_spawn), "apply_ms": self.apply_ms,
            "l1_applied": self.problem.is_none(), "l1_problem": self.problem, "edits": self.edits,
            "l2_passed": self.passed(), "l3_outside_the_place": self.outside,
            "check": self.check.as_ref().map(Run::json), "feedback_sent": self.feedback,
            "usage": self.out.usage().json(), "first_call": self.out.first().map(|u| u.json()),
            "calls": self.out.calls.len(), "tools": self.out.tools, "stopped": self.out.stopped,
            "exit_code": self.out.exit_code, "events": self.out.events,
            "result": {"subtype": self.out.result.get("subtype"), "is_error": self.out.result.get("is_error")},
        })
    }
}

/// One task worked to its end: passed, attempts used, the watchdog, the cap, or a platform stop.
struct TaskRun {
    task: String,
    attempts: Vec<Attempt>,
    passed_at: Option<usize>,
    end: String,
    session: String,
}

impl TaskRun {
    fn t_start(&self) -> u64 {
        self.attempts.first().map_or(0, |a| a.out.t_spawn)
    }

    fn t_end(&self) -> u64 {
        self.attempts.last().map_or(0, Attempt::t_end)
    }

    fn passing(&self) -> Option<&Attempt> {
        self.passed_at.and_then(|n| self.attempts.iter().find(|a| a.n == n))
    }

    fn usage(&self) -> Usage {
        self.attempts.iter().fold(Usage::default(), |u, a| u.plus(&a.out.usage()))
    }

    fn json(&self) -> Value {
        let start = self.t_start();
        let feedback_ms: Vec<u64> = self
            .attempts
            .windows(2)
            .filter_map(|w| match w {
                [a, b] => Some(b.out.t_spawn.saturating_sub(a.t_end())),
                _ => None,
            })
            .collect();
        json!({
            "task": self.task, "session": self.session, "end": self.end, "passed": self.passed_at.is_some(),
            "passed_at_attempt": self.passed_at, "attempts_used": self.attempts.len(),
            "t_start": start, "t_end": self.t_end(),
            "first_correct_write_ms": self.passing().map(|a| a.t_proposal.saturating_sub(start)),
            "passed_place_ms": self.passing().map(|a| a.t_end().saturating_sub(start)),
            "run_ms": self.t_end().saturating_sub(start),
            "model_ms": self.attempts.iter().map(|a| a.t_proposal.saturating_sub(a.out.t_spawn)).sum::<u64>(),
            "check_ms": self.attempts.iter().filter_map(|a| a.check.as_ref()).map(|c| c.t1.saturating_sub(c.t0)).sum::<u64>(),
            "feedback_ms": feedback_ms,
            "usage": self.usage().json(),
            "window_after": self.attempts.last().and_then(|a| a.out.last()).map(|u| u.prompt()),
            "last_hit": self.attempts.last().and_then(|a| a.out.last_hit()),
            "attempts": self.attempts.iter().map(Attempt::json).collect::<Vec<_>>(),
        })
    }
}

/// Works `task` to its end: the first message in `first`, then the failure lines in the same session, within the
/// attempt limit (OD9) and the run's watchdog (`deadline`). Every answer, proposal and diff is saved under `dir`.
fn run_task(cfg: &Config, site: &Site, w: &mut dyn Worker, task: &Task, first: Mode, deadline: u64, dir: &Path) -> Res<TaskRun> {
    let max = usize::try_from(cfg.need("attempts", "OD9 (the attempt limit)")?).unwrap_or(1);
    let mut tr = TaskRun { task: task.id.clone(), attempts: Vec::new(), passed_at: None, end: String::new(), session: String::new() };
    let mut mode = first;
    let mut prompt = site.message(task)?;
    loop {
        let n = tr.attempts.len().saturating_add(1);
        let label = format!("{}-{n}", task.id);
        let out = w.ask(&label, &prompt, mode, deadline)?;
        if !out.session_id.is_empty() {
            tr.session.clone_from(&out.session_id);
        }
        write(&dir.join(format!("{label}.answer.md")), &out.result_text)?;
        let t_proposal = out.t_result.unwrap_or(out.t_exit);
        let stop = match out.stopped.as_deref() {
            Some(s) => Some(s.to_owned()),
            None if out.t_result.is_none() => Some(format!("session ended without an answer (exit {:?})", out.exit_code)),
            None if out.result.get("is_error").and_then(Value::as_bool) == Some(true) => Some(format!(
                "platform stop: {}",
                out.result.get("subtype").and_then(Value::as_str).unwrap_or("error")
            )),
            None => None,
        };
        let mut a = Attempt {
            n,
            out,
            problem: None,
            edits: 0,
            outside: Vec::new(),
            check: None,
            apply_ms: 0,
            diff: String::new(),
            t_proposal,
            feedback: String::new(),
        };
        if let Some(s) = stop {
            // B11: a stopped worker is never retried or reworded.
            tr.attempts.push(a);
            tr.end = s;
            return Ok(tr);
        }
        let t0 = Instant::now();
        let applied = parse(&a.out.result_text).and_then(|edits| {
            a.edits = edits.len();
            write_json(
                &dir.join(format!("{label}.proposal.json")),
                &json!(edits.iter().map(|e| json!({"file": e.file, "old": e.old, "new": e.new})).collect::<Vec<_>>()),
            )?;
            apply(cfg, site, task, &edits)
        });
        a.apply_ms = u64::try_from(t0.elapsed().as_millis()).unwrap_or(u64::MAX);
        match applied {
            Err(p) => {
                a.feedback.clone_from(&p);
                a.problem = Some(p);
            }
            Ok(ap) => {
                write(&dir.join(format!("{label}.diff")), &ap.diff)?;
                write(&dir.join(format!("{label}.place.rs")), &ap.place)?;
                a.diff = ap.diff;
                a.outside = ap.outside;
                let run = check::check(cfg, &ap.files, deadline)?;
                a.feedback = run.feedback();
                a.check = Some(run);
            }
        }
        let passed = a.passed();
        tr.attempts.push(a);
        if passed {
            tr.passed_at = Some(n);
            tr.end = "passed".to_owned();
            return Ok(tr);
        }
        if now() >= deadline {
            tr.end = "watchdog".to_owned();
            return Ok(tr);
        }
        if n >= max {
            tr.end = "attempts used".to_owned();
            return Ok(tr);
        }
        let (applied, fb) = tr.attempts.last().map(|x| (x.problem.is_none(), x.feedback.clone())).unwrap_or_default();
        prompt = prompts::feedback(applied, &fb);
        mode = Mode::Resume(tr.session.clone());
    }
}

/// The reference proposal of a task: the place's body as set back, replaced by the commit's.
fn reference(cfg: &Config, site: &Site, task: &Task) -> Res<Edit> {
    let back = Site::setback(cfg, task)?;
    let commit = read(&cfg.w("commit-tree").join(&task.file))?;
    let (_, _, old) = site.place(&back, &task.qual).ok_or_else(|| format!("`{}` not found set back", task.qual))?;
    let (_, _, new) = site.place(&commit, &task.qual).ok_or_else(|| format!("`{}` not found at the commit", task.qual))?;
    Ok(Edit { file: task.file.clone(), old: old.to_owned(), new: new.to_owned() })
}

/// An answer in the form workers are asked for.
fn answer(edits: &[Edit]) -> String {
    let v: Vec<Value> = edits.iter().map(|e| json!({"file": e.file, "old": e.old, "new": e.new})).collect();
    format!("Here is the change.\n\n```json\n{}\n```", serde_json::to_string_pretty(&v).unwrap_or_default())
}

/// S5's check, with no model call.
fn selftest(cfg: &Config) -> Res<String> {
    let site = Site::load(cfg)?;
    let made = read_json(&cfg.out("site/fixed.json"))?;
    let (h0, _) = tree_hash(&site.fixed)?;
    let dir = cfg.out("selftest");
    let far = || now().saturating_add(3_600_000);
    let mut rows = Vec::new();
    let mut md = String::from("# S5 self-test (no model call)\n\n| task | check | result | check time (clone + steps) |\n|---|---|---|---|\n");
    let mut ok_all = true;
    for task in &site.tasks {
        let r = reference(cfg, &site, task)?;
        let commit = read(&cfg.w("commit-tree").join(&task.file))?;
        // The reference proposal, checked twice from fresh build-cache clones.
        let mut times = Vec::new();
        let mut ref_ok = true;
        for k in 1..=2 {
            let ap = apply(cfg, &site, task, std::slice::from_ref(&r))?;
            let same_as_commit = ap.files.iter().any(|(f, t)| *f == task.file && *t == commit);
            let run = check::check(cfg, &ap.files, far())?;
            ref_ok = ref_ok && run.passed && ap.outside.is_empty() && same_as_commit;
            times.push(run.json());
            md.push_str(&format!(
                "| {} | reference, run {k} | {} (outside the place: {}; equals the commit: {same_as_commit}) | {} s ({} ms + {}) |\n",
                task.id,
                if run.passed { "pass" } else { "FAIL" },
                if ap.outside.is_empty() { "nothing".to_owned() } else { ap.outside.join("; ") },
                secs(run.t1.saturating_sub(run.t0)),
                run.clone_ms,
                run.steps.iter().map(|s| format!("{} {} ms", s.name, s.ms)).collect::<Vec<_>>().join(", ")
            ));
        }
        // A wrong proposal: applies, changes nothing that matters, must fail with a few lines.
        let wrong = Edit {
            file: task.file.clone(),
            old: r.old.clone(),
            new: r.old.replacen('{', "{\n    // a change that does not fit the join", 1),
        };
        let ap = apply(cfg, &site, task, std::slice::from_ref(&wrong))?;
        let run = check::check(cfg, &ap.files, far())?;
        let wrong_ok = !run.passed && !run.feedback().is_empty();
        md.push_str(&format!(
            "| {} | a wrong proposal | {} | {} s |\n",
            task.id,
            if run.passed { "PASSED (wrong)".to_owned() } else { format!("fails as it should; sent back: {}", run.feedback().replace('\n', " / ")) },
            secs(run.t1.saturating_sub(run.t0))
        ));
        ok_all = ok_all && ref_ok && wrong_ok;
        rows.push(json!({"task": task.id, "reference_ok": ref_ok, "reference_checks": times, "wrong_fails": wrong_ok, "wrong_feedback": run.feedback()}));
    }
    // The loop, with a fake worker: no json, then the reference (passes at attempt 2, attempt 1's problem sent back);
    // and wrong every time (ends at the attempt limit).
    let task = site.tasks.first().ok_or("no task")?;
    let r = reference(cfg, &site, task)?;
    let wrong = Edit { file: task.file.clone(), old: r.old.clone(), new: r.old.replacen('{', "{\n    // wrong", 1) };
    let mut f1 = Fake { answers: vec!["I would change the place.".to_owned(), answer(std::slice::from_ref(&r))], sent: Vec::new() };
    let t1 = run_task(cfg, &site, &mut f1, task, Mode::New("fake".to_owned()), far(), &dir.join("loop-1"))?;
    let loop1 = t1.passed_at == Some(2) && f1.sent.get(1).is_some_and(|m| m.starts_with("Your change could not be applied.") && m.contains("no ```json block"));
    let max = usize::try_from(cfg.need("attempts", "OD9")?).unwrap_or(1);
    let mut f2 = Fake { answers: vec![answer(std::slice::from_ref(&wrong)); max.saturating_add(2)], sent: Vec::new() };
    let t2 = run_task(cfg, &site, &mut f2, task, Mode::New("fake".to_owned()), far(), &dir.join("loop-2"))?;
    let loop2 = t2.passed_at.is_none() && t2.attempts.len() == max && t2.end == "attempts used" && f2.sent.len() == max;
    let fed_back = f2.sent.get(1).cloned().unwrap_or_default();
    // An edit outside the place and a file outside the site.
    let out_edit = Edit { file: task.file.clone(), old: "//! kit-count-gate".to_owned(), new: "//! kit-count-gate (x)".to_owned() };
    let outside = apply(cfg, &site, task, &[r, out_edit]).map(|a| a.outside).unwrap_or_default();
    let not_site = apply(cfg, &site, task, &[Edit { file: "../etc/passwd".to_owned(), old: "a".to_owned(), new: "b".to_owned() }]).err();
    let (h1, _) = tree_hash(&site.fixed)?;
    let fixed_same = h0 == h1 && made.get("hash").and_then(Value::as_str) == Some(h1.as_str());
    let checks_ok = !outside.is_empty() && not_site.is_some();
    ok_all = ok_all && loop1 && loop2 && fixed_same && checks_ok;
    md.push_str(&format!(
        "\nThe attempt loop with a fake worker:\n\n\
         - an answer with no json block, then the reference: {} (passed at attempt {:?}; attempt 2 was sent: \"{}\")\n\
         - wrong every time: {} (ended \"{}\" after {} attempts; the limit is {max}; attempt 2 was sent: \"{}\")\n\
         - an edit outside the place is flagged: {}\n\
         - a file outside the site is refused: {}\n\
         - the fixed folder is unchanged: {fixed_same} ({h1})\n\n**{}**\n",
        if loop1 { "ok" } else { "FAILED" },
        t1.passed_at,
        f1.sent.get(1).map(|m| m.replace('\n', " ")).unwrap_or_default(),
        if loop2 { "ok" } else { "FAILED" },
        t2.end,
        t2.attempts.len(),
        fed_back.replace('\n', " / "),
        if outside.is_empty() { "NO".to_owned() } else { outside.join("; ") },
        not_site.unwrap_or_else(|| "NO".to_owned()),
        if ok_all { "Self-test passed." } else { "Self-test FAILED." }
    ));
    write_json(
        &cfg.out("selftest.json"),
        &json!({"t": now(), "ok": ok_all, "tasks": rows, "loop_feedback_then_pass": t1.json(), "loop_attempt_limit": t2.json(),
                "outside_flagged": outside, "fixed": {"before": h0, "after": h1, "same": fixed_same}}),
    )?;
    write(&cfg.out("selftest.md"), &md)?;
    if ok_all { Ok(md) } else { Err(md) }
}

/// The cells, listed (the order they run in is the seeded schedule).
const CELLS: [(&str, &str); 6] = [
    ("a", "warm"),
    ("a", "expired"),
    ("b", "warm"),
    ("b", "expired"),
    ("c", "warm"),
    ("c", "expired"),
];

/// The lifetime the probe measured, in minutes.
fn lifetime(cfg: &Config) -> Res<u64> {
    let f = read_json(&cfg.out("probe/facts.json"))?;
    if f.get("silence").is_none() {
        return Err("the S4 probe has not finished (no silence fact yet)".to_owned());
    }
    f.get("lifetime_min").and_then(Value::as_u64).ok_or_else(|| "the S4 probe measured no lifetime".to_owned())
}

/// `step1/schedule.json`: every run with its task (OD2's rule) and the seeded order of steps under the cache
/// constraints, saved before the first run.
///
/// Block i holds run i of every cell. Its expired runs need their prefix untouched for the lifetime + 2 minutes
/// (OD10), and (b)'s expired run needs every session in the folder to have been silent that long, because all arms
/// share the system layer. So a block is: the preparations of its expired (a) and (c) runs (the loader; task P) in
/// seeded order; a silence; (b)'s expired run; the expired (a) fork and (c) task T in seeded order; then the warm
/// runs of the three arms in seeded order (each prepares itself just before: a loader, a warm-up session, task P).
fn schedule(cfg: &Config) -> Res<String> {
    let path = cfg.out("schedule.json");
    if !jsonl(&cfg.out("runs/steps.jsonl")).is_empty() {
        return Err("steps have run already; the saved schedule is kept as it is".to_owned());
    }
    let site = Site::load(cfg)?;
    let t = site.tasks.len();
    if t == 0 {
        return Err("no task".to_owned());
    }
    let n = usize::try_from(cfg.need("runs_per_cell", "runs per cell")?).unwrap_or(0);
    let life = lifetime(cfg)?;
    let seed = cfg.need("seed", "the seed")?;
    let mut rng = Rng::new(seed);
    let mut runs = Vec::new();
    let mut steps: Vec<Value> = Vec::new();
    let id = |arm: &str, state: &str, i: usize, task: &str| format!("{arm}-{state}-{}-{task}", i.saturating_add(1));
    for i in 0..n {
        // OD2: run i of every cell uses task ((i − 1) mod T) + 1 of the seeded order; P is the task before it.
        let ti = i.checked_rem(t).unwrap_or(0);
        let task = site.tasks.get(ti).ok_or("task index")?;
        let p = site.tasks.get(ti.saturating_add(t).saturating_sub(1).checked_rem(t).unwrap_or(0)).ok_or("task index")?;
        for (arm, state) in CELLS {
            runs.push(json!({"id": id(arm, state, i, &task.id), "arm": arm, "state": state, "i": i.saturating_add(1),
                             "task": task.id, "p": if arm == "c" { Some(p.id.clone()) } else { None }}));
        }
        let mut preps = vec![("prep-loader", id("a", "expired", i, &task.id)), ("prep-p", id("c", "expired", i, &task.id))];
        rng.shuffle(&mut preps);
        let mut expired = vec![id("a", "expired", i, &task.id), id("c", "expired", i, &task.id)];
        rng.shuffle(&mut expired);
        let mut warm = vec![id("a", "warm", i, &task.id), id("b", "warm", i, &task.id), id("c", "warm", i, &task.id)];
        rng.shuffle(&mut warm);
        let block = i.saturating_add(1);
        for (kind, r) in preps {
            steps.push(json!({"kind": kind, "run": r, "block": block}));
        }
        steps.push(json!({"kind": "silence", "run": id("b", "expired", i, &task.id), "block": block}));
        steps.push(json!({"kind": "run", "run": id("b", "expired", i, &task.id), "block": block}));
        for r in expired.into_iter().chain(warm) {
            steps.push(json!({"kind": "run", "run": r, "block": block}));
        }
    }
    for (k, s) in steps.iter_mut().enumerate() {
        if let Some(m) = s.as_object_mut() {
            m.insert("n".to_owned(), json!(k.saturating_add(1)));
        }
    }
    let v = json!({
        "made": now(), "made_iso": iso(now()), "seed": seed, "T": t, "runs_per_cell": n,
        "tasks_in_order": site.tasks.iter().map(|x| x.id.clone()).collect::<Vec<_>>(),
        "lifetime_min": life, "expired_after_min": life.saturating_add(2),
        "cli": machine::cli_version(cfg)?, "model": cfg.s("model")?, "runs": runs, "steps": steps,
    });
    write_json(&path, &v)?;
    let mut md = format!(
        "Schedule saved: {} runs in {} steps, {} blocks; lifetime {life} min, expired after {} min.\n\n",
        v.get("runs").and_then(Value::as_array).map_or(0, Vec::len),
        steps.len(),
        n,
        life.saturating_add(2)
    );
    for s in &steps {
        md.push_str(&format!(
            "{:>3} {:<12} {}\n",
            s.get("n").and_then(Value::as_u64).unwrap_or(0),
            s.get("kind").and_then(Value::as_str).unwrap_or_default(),
            s.get("run").and_then(Value::as_str).unwrap_or_default()
        ));
    }
    Ok(md)
}

/// The last hit on the folder's shared system layer, from every logged invocation (the probe's and step 1's).
fn last_hit_logged(cfg: &Config) -> u64 {
    let last = |v: &Value| {
        v.pointer("/out/calls")
            .and_then(Value::as_array)
            .and_then(|a| a.last())
            .and_then(|c| c.get("t"))
            .and_then(Value::as_u64)
    };
    // The system layer is shared across folders (S4), so the calibration run in the twin folder counts too.
    jsonl(&cfg.out("probe/calls.jsonl"))
        .iter()
        .chain(jsonl(&cfg.out("calls.jsonl")).iter())
        .chain(jsonl(&cfg.out("calibration/calls.jsonl")).iter())
        .filter_map(last)
        .max()
        .unwrap_or(0)
}

/// Progress, to standard error and `step1/runs/progress.log`.
fn say(cfg: &Config, line: &str) {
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

/// Whether a step waits for mains power and a power change stops the set (OD14); config `require_mains`, default on.
fn needs_mains(cfg: &Config) -> bool {
    cfg.v.get("require_mains").and_then(Value::as_bool).unwrap_or(true)
}

/// The machine checks before a step (fairness controls, OD14): mains power, the same CLI, no unrelated heavy process.
fn ready(cfg: &Config, sched: &Value) -> Res<Value> {
    let t0 = now();
    let mut said = false;
    while needs_mains(cfg) && !machine::on_mains() {
        if !said {
            say(cfg, "waiting for mains power before the next step");
            said = true;
        }
        std::thread::sleep(Duration::from_secs(60));
    }
    let mains_wait = now().saturating_sub(t0);
    let cli = machine::cli_version(cfg)?;
    if sched.get("cli").and_then(Value::as_str) != Some(cli.as_str()) {
        return Err(format!("the CLI version changed to {cli}; the set stops (fairness controls)"));
    }
    let limit = cfg.need("heavy_wait_min", "OD14 (the longest wait)")?.saturating_mul(60_000);
    let t1 = now();
    let mut seen = Vec::new();
    loop {
        let h = machine::heavy(cfg, &[])?;
        if h.is_empty() {
            break;
        }
        if seen.is_empty() {
            say(cfg, &format!("unrelated heavy processes, waiting: {}", h.join(", ")));
        }
        seen.push(json!({"t": now(), "found": h}));
        if now().saturating_sub(t1) >= limit {
            return Err(format!(
                "unrelated heavy processes persisted past {} min: {}; the set stops (OD14)",
                limit.checked_div(60_000).unwrap_or(0),
                h.join(", ")
            ));
        }
        std::thread::sleep(Duration::from_secs(50));
    }
    Ok(json!({"mains_wait_ms": mains_wait, "heavy_seen": seen, "heavy_wait_ms": now().saturating_sub(t1), "snapshot": machine::snapshot(cfg)}))
}

/// The steps already done, by number.
fn done_steps(cfg: &Config) -> BTreeMap<u64, Value> {
    jsonl(&cfg.out("runs/steps.jsonl"))
        .into_iter()
        .filter_map(|v| v.get("n").and_then(Value::as_u64).map(|n| (n, v)))
        .collect()
}

/// A run's settings from the schedule.
fn run_of<'v>(sched: &'v Value, id: &str) -> Res<&'v Value> {
    sched
        .get("runs")
        .and_then(Value::as_array)
        .and_then(|a| a.iter().find(|r| r.get("id").and_then(Value::as_str) == Some(id)))
        .ok_or_else(|| format!("run `{id}` is not in the schedule"))
}

/// The result of an earlier preparation step for `run`.
fn prep_of(done: &BTreeMap<u64, Value>, kind: &str, run: &str) -> Option<Value> {
    done.values()
        .find(|v| v.get("kind").and_then(Value::as_str) == Some(kind) && v.get("run").and_then(Value::as_str) == Some(run))
        .and_then(|v| v.get("result").cloned())
}

/// A loader: one session that reads the site record once (design part 3).
fn loader(site: &Site, live: &mut Live, deadline: u64) -> Res<Value> {
    // A random run tag first, as in every worker's message, so each loader's prefix is its own in the cache.
    let tag = uuid()?.get(..8).unwrap_or_default().to_owned();
    let o = live.ask("loader", &format!("Run {tag}.\n\n{}", prompts::loader(&site.record)), Mode::New(uuid()?), deadline)?;
    let first = o.first().unwrap_or_default();
    Ok(json!({
        "session": o.session_id, "t_spawn": o.t_spawn, "t_exit": o.t_exit, "last_hit": o.last_hit(),
        "answer": o.result_text, "usage": o.usage().json(), "first_call": first.json(),
        "record_tokens": first.prompt().saturating_sub(site.bare), "stopped": o.stopped,
    }))
}

/// `x / y` rounded to 3 places, 0 when `y` is 0.
fn ratio(x: u64, y: u64) -> f64 {
    crate::probe::ratio(x, y)
}

/// The row of a run whose preparation failed before its worker could start (no run is left out).
fn setup_failed(mut row: Value, prep: Value, why: &str) -> Value {
    if let Some(m) = row.as_object_mut() {
        m.insert("prep".to_owned(), prep);
        m.insert("setup_failed".to_owned(), json!(why));
        m.insert("t".to_owned(), json!({"end": format!("setup failed: {why}"), "passed": false, "attempts_used": 0}));
    }
    row
}

/// Runs one scheduled run and gives its row.
fn one_run(cfg: &Config, site: &Site, live: &mut Live, done: &BTreeMap<u64, Value>, r: &Value) -> Res<Value> {
    let s = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
    let (id, arm, state) = (s("id"), s("arm"), s("state"));
    let task = site.task(&s("task"))?.clone();
    let dir = cfg.out(&format!("diffs/{id}"));
    let watchdog = cfg.need("watchdog_min", "OD9 (the watchdog)")?.saturating_mul(60_000);
    let last_any_before = live.last_hit;
    let mut prep = Value::Null;
    let mut row = json!({"run": id, "arm": arm, "state": state, "i": r.get("i"), "task": task.id, "intended_state": state});
    let (tr, cache) = match arm.as_str() {
        "a" => {
            let l = if state == "warm" {
                loader(site, live, now().saturating_add(watchdog))?
            } else {
                prep_of(done, "prep-loader", &id).ok_or("the expired loader was not prepared")?
            };
            prep = l.clone();
            let from = l.get("session").and_then(Value::as_str).unwrap_or_default().to_owned();
            if from.is_empty() || l.get("stopped").is_some_and(|x| !x.is_null()) {
                return Ok(setup_failed(row, prep, "the loader did not finish; no worker was started"));
            }
            let tr = run_task(cfg, site, live, &task, Mode::Fork(from, uuid()?), now().saturating_add(watchdog), &dir)?;
            let rec = l.get("record_tokens").and_then(Value::as_u64).unwrap_or(0);
            let read_ = tr.attempts.first().and_then(|a| a.out.first()).map_or(0, |u| u.cache_read);
            let since = tr.t_start().saturating_sub(l.get("last_hit").and_then(Value::as_u64).unwrap_or(0));
            let cache = json!({"ratio_name": "(cache read − bare prefix) ÷ the loader's record tokens", "ratio": ratio(read_.saturating_sub(site.bare), rec),
                               "cache_read": read_, "bare": site.bare, "base": rec, "since_prefix_last_hit_ms": since});
            (tr, cache)
        }
        "b" => {
            if state == "warm" {
                let o = live.ask("warm-up", prompts::OK, Mode::New(uuid()?), now().saturating_add(watchdog))?;
                prep = json!({"kind": "warm-up", "session": o.session_id, "usage": o.usage().json(), "last_hit": o.last_hit()});
            }
            let before = live.last_hit;
            let tr = run_task(cfg, site, live, &task, Mode::New(uuid()?), now().saturating_add(watchdog), &dir)?;
            let read_ = tr.attempts.first().and_then(|a| a.out.first()).map_or(0, |u| u.cache_read);
            let cache = json!({"ratio_name": "cache read ÷ bare prefix", "ratio": ratio(read_, site.bare), "cache_read": read_,
                               "bare": site.bare, "base": site.bare, "since_prefix_last_hit_ms": tr.t_start().saturating_sub(before),
                               "last_any_before_run": last_any_before});
            (tr, cache)
        }
        _ => {
            let p_id = s("p");
            let p_task = site.task(&p_id)?.clone();
            let pj = if state == "warm" {
                let p = run_task(cfg, site, live, &p_task, Mode::New(uuid()?), now().saturating_add(watchdog), &dir.join("P"))?;
                p.json()
            } else {
                prep_of(done, "prep-p", &id).ok_or("the expired run's task P was not prepared")?
            };
            prep = pj.clone();
            let session = pj.get("session").and_then(Value::as_str).unwrap_or_default().to_owned();
            if session.is_empty() {
                return Ok(setup_failed(row, prep, "task P has no session to continue; task T was not sent"));
            }
            let tr = run_task(cfg, site, live, &task, Mode::Resume(session), now().saturating_add(watchdog), &dir)?;
            let window = pj.get("window_after").and_then(Value::as_u64).unwrap_or(0);
            let read_ = tr.attempts.first().and_then(|a| a.out.first()).map_or(0, |u| u.cache_read);
            let since = tr.t_start().saturating_sub(pj.get("last_hit").and_then(Value::as_u64).unwrap_or(0));
            let cache = json!({"ratio_name": "cache read ÷ the window before T", "ratio": ratio(read_, window), "cache_read": read_,
                               "bare": site.bare, "base": window, "since_prefix_last_hit_ms": since,
                               "own_part": ratio(read_.saturating_sub(site.bare), window.saturating_sub(site.bare))});
            (tr, cache)
        }
    };
    let tj = tr.json();
    // The final diff: the accepted one, or else the last proposal that applied (none when none applied).
    let last = tr.passing().or_else(|| tr.attempts.iter().rev().find(|a| a.problem.is_none()));
    let final_n = last.map(|a| a.n);
    write(&dir.join("final.diff"), &last.map(|a| a.diff.clone()).unwrap_or_default())?;
    let place_file = dir.join(format!("{}-{}.place.rs", task.id, final_n.unwrap_or(0)));
    write(&dir.join("final.place.rs"), &read(&place_file).unwrap_or_default())?;
    if let Some(m) = row.as_object_mut() {
        m.insert("prep".to_owned(), prep.clone());
        m.insert("cache".to_owned(), cache);
        m.insert(
            "final_diff".to_owned(),
            json!({"file": format!("step1/diffs/{id}/final.diff"), "accepted": tr.passed_at.is_some(), "from_attempt": final_n}),
        );
        m.insert("transcript".to_owned(), json!(session::transcript_path(&site.fixed, &tr.session)));
        if arm == "c" {
            let p_ok = prep.get("passed").and_then(Value::as_bool) == Some(true);
            let p_start = prep.get("t_start").and_then(Value::as_u64).unwrap_or(0);
            let p_end = prep.get("t_end").and_then(Value::as_u64).unwrap_or(0);
            let p_usage = prep.pointer("/usage").cloned().unwrap_or(Value::Null);
            let num = |v: &Value, k: &str| v.get(k).and_then(Value::as_u64).unwrap_or(0);
            let tu = tr.usage();
            m.insert("c_setup_failed".to_owned(), json!(!p_ok));
            m.insert("invalid_c".to_owned(), json!(!p_ok));
            m.insert(
                "c".to_owned(),
                json!({
                    "p_task": prep.get("task"), "p_passed": p_ok, "p_attempts": prep.get("attempts_used"),
                    "p_ms": p_end.saturating_sub(p_start), "gap_p_to_t_ms": tr.t_start().saturating_sub(p_end),
                    "p_plus_t_ms": p_end.saturating_sub(p_start).saturating_add(tj.get("run_ms").and_then(Value::as_u64).unwrap_or(0)),
                    "p_plus_t_usage": {
                        "input": num(&p_usage, "input").saturating_add(tu.input),
                        "cache_write": num(&p_usage, "cache_write").saturating_add(tu.cache_write),
                        "cache_read": num(&p_usage, "cache_read").saturating_add(tu.cache_read),
                        "output": num(&p_usage, "output").saturating_add(tu.output),
                    },
                }),
            );
        }
        m.insert("t".to_owned(), tj);
    }
    Ok(row)
}

/// Carries out the saved schedule from where it stopped.
fn run(cfg: &Config) -> Res<String> {
    let sched = read_json(&cfg.out("schedule.json")).map_err(|e| format!("no saved schedule ({e}); run `kit2 step1 schedule` first"))?;
    let site = Site::load(cfg)?;
    let life = sched.get("lifetime_min").and_then(Value::as_u64).ok_or("the schedule has no lifetime")?;
    let made = read_json(&cfg.out("site/fixed.json"))?;
    let want_hash = made.get("hash").and_then(Value::as_str).unwrap_or_default().to_owned();
    let rows_file = cfg.out(&format!(
        "runs/{}.jsonl",
        sched.get("made_iso").and_then(Value::as_str).and_then(|s| s.get(..10)).unwrap_or("runs")
    ));
    let limit = cfg.need("cap_step1", "OD13 (the step-1 cap)")?;
    let gap_ms = cfg.need("sleep_gap_ms", "the sleep test's tolerance")?;
    let spent = jsonl(&cfg.out("calls.jsonl"))
        .iter()
        .filter_map(|v| v.pointer("/out/usage/sum").and_then(Value::as_u64))
        .fold(0u64, u64::saturating_add);
    let mut live = Live {
        cfg,
        cwd: cfg.w("fixed"),
        log: cfg.out("calls.jsonl"),
        cap: Cap { limit, spent },
        run: String::new(),
        last_hit: last_hit_logged(cfg),
    };
    let steps = sched.get("steps").and_then(Value::as_array).cloned().unwrap_or_default();
    let total = steps.len();
    for st in &steps {
        let done = done_steps(cfg);
        let n = st.get("n").and_then(Value::as_u64).unwrap_or(0);
        if done.contains_key(&n) {
            continue;
        }
        let kind = st.get("kind").and_then(Value::as_str).unwrap_or_default().to_owned();
        let rid = st.get("run").and_then(Value::as_str).unwrap_or_default().to_owned();
        live.run = if kind == "run" { rid.clone() } else { format!("{kind}-{rid}") };
        if kind == "silence" {
            let due = live.last_hit.saturating_add(life.saturating_add(2).saturating_mul(60_000));
            say(cfg, &format!("step {n}/{total}: silence until {} (lifetime {life} + 2 min after the last hit)", iso(due)));
            let t = now();
            if due > t {
                std::thread::sleep(Duration::from_millis(due.saturating_sub(t)));
            }
            append_jsonl(&cfg.out("runs/steps.jsonl"), &json!({"n": n, "kind": kind, "run": rid, "t0": t, "t1": now(), "last_hit": live.last_hit}))?;
            continue;
        }
        let machine_before = ready(cfg, &sched)?;
        let (h0, _) = tree_hash(&site.fixed)?;
        let mains0 = machine::on_mains();
        let wall0 = now();
        let mono = Instant::now();
        say(cfg, &format!("step {n}/{total}: {kind} {rid}"));
        let deadline = now().saturating_add(cfg.need("watchdog_min", "OD9")?.saturating_mul(60_000));
        let result = match kind.as_str() {
            "prep-loader" => loader(&site, &mut live, deadline)?,
            "prep-p" => {
                let r = run_of(&sched, &rid)?;
                let p = site.task(r.get("p").and_then(Value::as_str).unwrap_or_default())?.clone();
                run_task(cfg, &site, &mut live, &p, Mode::New(uuid()?), deadline, &cfg.out(&format!("diffs/{rid}/P")))?.json()
            }
            _ => one_run(cfg, &site, &mut live, &done, run_of(&sched, &rid)?)?,
        };
        let wall = now().saturating_sub(wall0);
        let mono_ms = u64::try_from(mono.elapsed().as_millis()).unwrap_or(u64::MAX);
        let slept = wall.saturating_sub(mono_ms);
        let mains1 = machine::on_mains();
        let (h1, _) = tree_hash(&site.fixed)?;
        let fixed = json!({"before": h0, "after": h1, "same": h0 == h1 && h1 == want_hash});
        let stopped_by_cap = live.cap.spent >= live.cap.limit;
        let machine_json = json!({"before": machine_before, "mains_before": mains0, "mains_after": mains1, "slept_ms": slept, "cap_spent": live.cap.spent});
        if kind == "run" {
            let mut row = result.clone();
            if let Some(m) = row.as_object_mut() {
                m.insert("step".to_owned(), json!(n));
                m.insert("fixed".to_owned(), fixed.clone());
                m.insert("machine".to_owned(), machine_json.clone());
            }
            append_jsonl(&rows_file, &row)?;
            let t = row.get("t").cloned().unwrap_or(Value::Null);
            say(
                cfg,
                &format!(
                    "  {} {}: {} after {} attempt(s); ratio {}; {} s",
                    rid,
                    row.pointer("/c/p_passed").map_or(String::new(), |p| format!("(P passed: {p})")),
                    t.get("end").and_then(Value::as_str).unwrap_or_default(),
                    t.get("attempts_used").and_then(Value::as_u64).unwrap_or(0),
                    row.pointer("/cache/ratio").and_then(Value::as_f64).unwrap_or(-1.0),
                    secs(t.get("run_ms").and_then(Value::as_u64).unwrap_or(0))
                ),
            );
        }
        append_jsonl(
            &cfg.out("runs/steps.jsonl"),
            &json!({"n": n, "kind": kind, "run": rid, "t0": wall0, "t1": now(), "fixed": fixed, "machine": machine_json,
                    "result": if kind == "run" { Value::Null } else { result }}),
        )?;
        if stopped_by_cap {
            return Err(format!("the step-1 token cap ({limit}) was reached in step {n}; the set stops (OD13)"));
        }
        if h0 != h1 || h1 != want_hash {
            return Err(format!("the fixed folder changed in step {n}; the set stops"));
        }
        if slept > gap_ms || (needs_mains(cfg) && (mains0 != mains1 || !mains1)) {
            return Err(format!("the machine slept or its power changed during step {n}; the set stops (fairness controls)"));
        }
    }
    Ok(format!("All {total} steps are done. Rows: {}", rows_file.display()))
}

/// One real worker run, (b)'s way, in the twin of the fixed folder: the rig end to end with a real model (answer,
/// proposal, application, checks), and the measured cost of a run that the step-1 cap is set from (OD13). Not a
/// result of step 1; logged apart in `step1/calibration/`.
fn calibrate(cfg: &Config) -> Res<String> {
    if cfg.out("calibration/result.json").exists() {
        return Err("the calibration run is done; see step1/calibration/result.json".to_owned());
    }
    let mut site = Site::load(cfg)?;
    let twin = cfg.w("fixed-twin");
    let (h, _) = tree_hash(&twin)?;
    let made = read_json(&cfg.out("site/fixed.json"))?;
    if made.get("hash").and_then(Value::as_str) != Some(h.as_str()) {
        return Err(format!("the twin folder differs from the fixed folder ({h})"));
    }
    site.fixed.clone_from(&twin);
    let task = site.tasks.first().cloned().ok_or("no task")?;
    let limit = cfg.need("cap_calibration", "OD13 (the calibration cap)")?;
    let mut live = Live {
        cfg,
        cwd: twin,
        log: cfg.out("calibration/calls.jsonl"),
        cap: Cap { limit, spent: 0 },
        run: "calibration".to_owned(),
        last_hit: 0,
    };
    let deadline = now().saturating_add(cfg.need("watchdog_min", "OD9")?.saturating_mul(60_000));
    let tr = run_task(cfg, &site, &mut live, &task, Mode::New(uuid()?), deadline, &cfg.out("calibration/diffs"))?;
    let j = tr.json();
    write_json(&cfg.out("calibration/result.json"), &json!({"task": task.id, "folder": live.cwd, "run": j, "machine": machine::snapshot(cfg)}))?;
    let per: Vec<String> = tr
        .attempts
        .iter()
        .map(|a| {
            format!(
                "attempt {}: {} calls, tools {:?}, {} tokens, L1 {}, L2 {}, model {} s",
                a.n,
                a.out.calls.len(),
                a.out.tools,
                a.out.usage().sum(),
                a.problem.as_deref().unwrap_or("ok"),
                a.passed(),
                secs(a.t_proposal.saturating_sub(a.out.t_spawn))
            )
        })
        .collect();
    Ok(format!(
        "Calibration ({}): ended \"{}\" after {} attempt(s) in {} s; tokens {} (input {}, cache write {}, cache read {}, output {}).\n{}",
        task.id,
        tr.end,
        tr.attempts.len(),
        secs(tr.t_end().saturating_sub(tr.t_start())),
        tr.usage().sum(),
        tr.usage().input,
        tr.usage().cache_write,
        tr.usage().cache_read,
        tr.usage().output,
        per.join("\n")
    ))
}

/// How far the schedule is.
fn status(cfg: &Config) -> Res<String> {
    let sched = read_json(&cfg.out("schedule.json"))?;
    let total = sched.get("steps").and_then(Value::as_array).map_or(0, Vec::len);
    let done = done_steps(cfg);
    let spent = jsonl(&cfg.out("calls.jsonl"))
        .iter()
        .filter_map(|v| v.pointer("/out/usage/sum").and_then(Value::as_u64))
        .fold(0u64, u64::saturating_add);
    let last = read(&cfg.out("runs/progress.log")).map(|t| crate::util::last_lines(&t, 6)).unwrap_or_default();
    Ok(format!("{} of {total} steps done; step-1 tokens {spent} of {}.\n{last}", done.len(), cfg.n("cap_step1").unwrap_or(0)))
}

/// `kit2 step1 --config <...> <selftest|schedule|run|status>`.
pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    let what = args
        .iter()
        .find(|a| ["selftest", "calibrate", "schedule", "run", "status"].contains(&a.as_str()))
        .map(String::as_str);
    match what {
        Some("selftest") => selftest(&cfg),
        Some("calibrate") => calibrate(&cfg),
        Some("schedule") => schedule(&cfg),
        Some("run") => run(&cfg),
        Some("status") => status(&cfg),
        _ => Err("usage: kit2 step1 --config <step1/config.json> <selftest|calibrate|schedule|run|status>".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_json_block_is_the_proposal() -> Result<(), String> {
        let a = "First idea:\n```json\n[{\"file\":\"x\",\"old\":\"a\",\"new\":\"b\"}]\n```\nBetter:\n```json\n[{\"file\":\"y\",\"old\":\"/// ```rust\",\"new\":\"c\"}]\n```";
        let e = parse(a)?;
        assert_eq!(e.len(), 1);
        assert_eq!(e.first().map(|x| x.file.as_str()), Some("y"));
        assert_eq!(e.first().map(|x| x.old.as_str()), Some("/// ```rust"));
        assert!(parse("no block").is_err());
        assert!(parse("```json\n{}\n```").is_err());
        assert!(parse("```json\n[{\"file\":\"x\"}]\n```").is_err());
        Ok(())
    }
}
