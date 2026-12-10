//! Test step 3, "planning by levels on real jobs" (design section 10): "Borders changed after release; found places
//! that touched a join; the share of the work on the longest chain of dependent decisions." It adds planners, rules
//! that list places ([`crate::plan3`]), and registration.
//!
//! `kit2 step3 --config <step3/config.json> <prepare|selftest|calibrate|schedule|run|status>`.
//!
//! One run = one job (a real commit's message as the request; the parent's tree as the fixed folder), in its own copy:
//! 1. The top planner fixes boxes, joins, rules and the places it can name (part 4); a box marked too large for one
//!    write gets a planner of its own.
//! 2. The `first` joins are applied and the border check runs (gofmt, then `go vet ./...` on every module the joins
//!    reach); a failure goes back to the planner. Rules list places; a listed place outside every box goes to the
//!    planner. Then every box is released (rule 3: all boxes named before any is given away).
//! 3. Places are worked one at a time, as step 2's small-workers arm, per site (a package): a loader per site, a worker
//!    per place copied from it, a chain kept with one worker, the sorter, the specialist; a place that leaves the loop
//!    goes to its box's planner.
//! 4. Registration: each landed change is classified as staying inside its body or escaping; a loaded site whose
//!    sources meet an escaping change is loaded again before its next worker, and a live worker session that read it is
//!    told in its next message (design section 6).
//! 5. Found work: a shared item a worker needed, a rule's place outside every box, or a whole-check failure at a
//!    function that is not a place. One that touches no join is added by the program; one that does goes to the
//!    planner. A join changed after its boxes were released re-opens the landed places built on it.
//! 6. The `last` joins (the old interface removed), the whole check over the modules, found work again (up to the
//!    rounds set), and one lens.

use crate::check::{Run, Step, clone_dir, remove, run_one};
use crate::config::Config;
use crate::git;
use crate::go::{self, Go};
use crate::gosort::{self, Edit, Job, PlaceDef, Proposal, safe};
use crate::ledger::{Ledger, State};
use crate::machine;
use crate::plan3::{self, BoxSpec, JoinSpec, PLAN_FORM, Plan, PlaceSpec};
use crate::prompts;
use crate::session::{Cap, Mode, Out, Usage};
use crate::site::udiff;
use crate::step2::{self, Agent, Attempt, Fake, Live, PlaceRun, Tally, Who, said, stop_of};
use crate::util::{Res, Rng, append_jsonl, cmd, iso, jsonl, last_json, now, read, read_json, tree_hash, uuid, write, write_json};
use kit_core::regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------------------------------------------
// The prepared job (3-S1).
// ---------------------------------------------------------------------------------------------------------------

/// A prepared job (`step3/jobs/<id>/job.json`).
#[derive(Debug, Clone)]
pub struct Job3 {
    /// `k1`, ...
    pub id: String,
    /// The commit (full id): its message is the request, its diff the reference.
    pub commit: String,
    /// Its parent (full id): the fixed folder's tree.
    pub parent: String,
    /// The fixed folder (read-only).
    pub fixed: PathBuf,
    /// Its content hash.
    pub fixed_hash: String,
    /// The request, word for word.
    pub request: String,
    /// The planner's ranked part of the map.
    pub map: String,
    /// The modules the reference commit touched.
    pub modules: Vec<String>,
    /// The convention files named in every site record.
    pub conventions: Vec<String>,
    /// The baseline Go build cache.
    pub gocache: PathBuf,
    /// Per module, the test failures at the parent (set aside by the whole check, part 9).
    pub baseline: BTreeMap<String, BTreeSet<String>>,
}

impl Job3 {
    /// The prepared job `id`.
    pub fn load(cfg: &Config, id: &str) -> Res<Self> {
        let dir = cfg.out(&format!("jobs/{id}"));
        let v = read_json(&dir.join("job.json"))?;
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        let list = |x: Option<&Value>| -> Vec<String> {
            x.and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default()
        };
        let baseline = v
            .get("baseline")
            .and_then(Value::as_object)
            .map(|o| o.iter().map(|(m, b)| (m.clone(), list(b.get("failures")).into_iter().collect())).collect())
            .unwrap_or_default();
        Ok(Self {
            id: s("id"),
            commit: s("commit"),
            parent: s("parent"),
            fixed: PathBuf::from(s("fixed")),
            fixed_hash: s("fixed_hash"),
            request: read(&dir.join("request.md"))?,
            map: read(&dir.join("map.md"))?,
            modules: list(v.get("modules")),
            conventions: list(v.get("conventions")),
            gocache: PathBuf::from(s("gocache")),
            baseline,
        })
    }
}

/// The module folder (holding `go.mod`) of a folder, from the repository root.
pub(crate) fn module_of(root: &Path, folder: &str) -> Option<String> {
    Path::new(folder)
        .ancestors()
        .find(|a| root.join(a).join("go.mod").is_file())
        .map(|a| a.to_string_lossy().into_owned())
}

/// Every module folder under `root`.
fn modules_in(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![String::new()];
    while let Some(rel) = stack.pop() {
        if root.join(&rel).join("go.mod").is_file() {
            out.push(rel.clone());
        }
        let Ok(rd) = std::fs::read_dir(root.join(&rel)) else { continue };
        for e in rd.filter_map(Result::ok) {
            let n = e.file_name().to_string_lossy().into_owned();
            if e.path().is_dir() && !n.starts_with('.') && n != "vendor" && n != "node_modules" && n != "testdata" {
                stack.push(if rel.is_empty() { n } else { format!("{rel}/{n}") });
            }
        }
    }
    out.sort();
    out
}

/// `a/b/../c` as `a/c`.
fn normal(p: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for x in p.split('/') {
        match x {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(x),
        }
    }
    parts.join("/")
}

/// The modules a change in `module` can reach: itself, and every module whose `go.mod` replaces a requirement with it.
pub(crate) fn reached(root: &Path, module: &str) -> Vec<String> {
    let mut out = vec![module.to_owned()];
    for m in modules_in(root) {
        let text = read(&root.join(&m).join("go.mod")).unwrap_or_default();
        let hit = text.lines().filter_map(|l| l.split_once("=>")).any(|(_, rhs)| {
            let path = rhs.split_whitespace().next().unwrap_or_default();
            path.starts_with('.') && normal(&format!("{m}/{path}")) == module
        });
        if hit && !out.contains(&m) {
            out.push(m);
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Go checks over modules: the border check and the whole check.
// ---------------------------------------------------------------------------------------------------------------

/// The check copy, its build cache, and the output file.
struct CheckPaths {
    check: PathBuf,
    cache: PathBuf,
    out: PathBuf,
}

fn cpaths(cfg: &Config) -> CheckPaths {
    CheckPaths { check: cfg.w("s3/check"), cache: cfg.w("s3/check-gocache"), out: cfg.w("s3/check-out.txt") }
}

/// A fresh check copy of `from` and a build cache cloned from `gocache`; the milliseconds it took.
fn fresh(p: &CheckPaths, from: &Path, gocache: &Path) -> Res<u64> {
    let t = now();
    remove(&p.check)?;
    remove(&p.cache)?;
    if let Some(d) = p.check.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    clone_dir(from, &p.check)?;
    cmd("chmod", &["-R", "u+w", &p.check.to_string_lossy()], None)?;
    if gocache.exists() {
        clone_dir(gocache, &p.cache)?;
    }
    Ok(now().saturating_sub(t))
}

/// One command, with its whole output and a Go brief.
pub(crate) fn step(name: &str, argv: &[String], cwd: &Path, env: &[(String, String)], deadline: u64, out: &Path) -> Res<(Step, String)> {
    let mut s = run_one(name, argv, cwd, env, deadline, out)?;
    let text = read(out).unwrap_or_default();
    if !s.brief.starts_with("the run's time limit") {
        s.brief = gosort::gobrief(&text);
    }
    Ok((s, text))
}

/// The failures a `go test` output names: `test <name>` and `package <path>`.
pub(crate) fn failures(out: &str) -> BTreeSet<String> {
    let mut f = BTreeSet::new();
    for l in out.lines() {
        if let Some(n) = l.trim_start().strip_prefix("--- FAIL: ") {
            f.insert(format!("test {}", n.split_whitespace().next().unwrap_or_default()));
        }
        if let Some(r) = l.strip_prefix("FAIL\t").or_else(|| l.strip_prefix("FAIL ")) {
            f.insert(format!("package {}", r.split_whitespace().next().unwrap_or_default()));
        }
    }
    f
}

/// What a set of checks is run on.
struct Scope<'a> {
    /// The tree copied for the check.
    from: &'a Path,
    /// The modules, from the repository root.
    modules: &'a [String],
    /// Go files that get the syntax and format checks.
    files: &'a [String],
    /// Whether the tests run (the whole check) or only the build (the border check).
    tests: bool,
}

/// The time limit of a program check over modules (the border check and the whole check); a session's lease is for
/// sessions (`3-check-limit`).
const CHECK_LIMIT_MS: u64 = 3_600_000;

/// The name of the step that ended by its time limit, if one did: that says nothing about the code.
fn timed_out(run: &Run) -> Option<&str> {
    run.steps.iter().find(|s| !s.ok && s.brief.starts_with("the run's time limit")).map(|s| s.name.as_str())
}

/// The Go checks over `scope`, in the design's order, to the first failure: syntax and format on the files, then
/// `go vet ./...` per module, then `go test` per module. Test failures that existed at the parent are set aside (part
/// 9). Gives the run and the failing step's whole output.
fn go_checks(cfg: &Config, job: &Job3, scope: &Scope, deadline: u64) -> Res<(Run, String)> {
    let p = cpaths(cfg);
    let t0 = now();
    let clone_ms = fresh(&p, scope.from, &job.gocache)?;
    let e = gosort::env(&p.cache);
    let mut steps: Vec<Step> = Vec::new();
    let done = |steps: Vec<Step>, text: String| {
        let passed = steps.iter().all(|s| s.ok);
        (Run { clone_ms, steps, passed, t0, t1: now() }, text)
    };
    let files: Vec<String> = scope.files.iter().filter(|f| p.check.join(f).is_file()).cloned().collect();
    if !files.is_empty() {
        let mut syntax = vec!["gofmt".to_owned(), "-e".to_owned(), "-l".to_owned()];
        syntax.extend(files.iter().cloned());
        let fmt = "out=$(gofmt -l \"$@\") || exit 1; [ -z \"$out\" ] || { echo \"not gofmt-formatted:\"; echo \"$out\"; exit 1; }";
        let mut format = vec!["sh".to_owned(), "-c".to_owned(), fmt.to_owned(), "format".to_owned()];
        format.extend(files.iter().cloned());
        for (name, argv) in [("syntax", syntax), ("format", format)] {
            let (s, text) = step(name, &argv, &p.check, &e, deadline, &p.out)?;
            let ok = s.ok;
            steps.push(s);
            if !ok {
                return Ok(done(steps, text));
            }
        }
    }
    for m in scope.modules.iter().filter(|m| p.check.join(m).join("go.mod").is_file()) {
        let cwd = p.check.join(m);
        let (mut s, text) = step(&format!("build and types ({m})"), &["go".into(), "vet".into(), "./...".into()], &cwd, &e, deadline, &p.out)?;
        s.name = format!("build and types ({m})");
        let ok = s.ok;
        steps.push(s);
        if !ok {
            return Ok(done(steps, text));
        }
    }
    if scope.tests {
        for m in scope.modules.iter().filter(|m| p.check.join(m).join("go.mod").is_file()) {
            let cwd = p.check.join(m);
            let argv = vec!["go".into(), "test".into(), "-count=1".into(), "-timeout".into(), "10m".into(), "./...".into()];
            let (mut s, text) = step(&format!("tests ({m})"), &argv, &cwd, &e, deadline, &p.out)?;
            if !s.ok && !s.brief.starts_with("the run's time limit") {
                let now_failing = failures(&text);
                let before = baseline_for(cfg, job, m)?;
                if !now_failing.is_empty() && now_failing.is_subset(&before) {
                    s.ok = true;
                    s.tail = format!("set aside (they failed at the parent too): {}", now_failing.into_iter().collect::<Vec<_>>().join(", "));
                }
            }
            let ok = s.ok;
            steps.push(s);
            if !ok {
                return Ok(done(steps, text));
            }
        }
    }
    Ok(done(steps, String::new()))
}

/// The test failures at the parent in module `m` (part 9: "hold a baseline of what failed before the job"). `prepare`
/// made the baseline for the modules the reference commit touched; a run may change more than the reference did, so a
/// module without one gets it the first time a check fails there, from the fixed folder, kept beside the others.
fn baseline_for(cfg: &Config, job: &Job3, m: &str) -> Res<BTreeSet<String>> {
    if let Some(b) = job.baseline.get(m) {
        return Ok(b.clone());
    }
    let dir = cfg.out(&format!("jobs/{}", job.id));
    let kept = dir.join(format!("baseline-late-{}.json", safe(m)));
    let list = |v: &Value| -> BTreeSet<String> { v.get("failures").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default() };
    if let Ok(v) = read_json(&kept) {
        return Ok(list(&v));
    }
    if !job.fixed.join(m).join("go.mod").is_file() {
        return Ok(BTreeSet::new());
    }
    let p = CheckPaths { check: cfg.w("s3/base-check"), cache: cfg.w("s3/base-gocache"), out: cfg.w("s3/base-out.txt") };
    fresh(&p, &job.fixed, &job.gocache)?;
    let argv = vec!["go".into(), "test".into(), "-count=1".into(), "-timeout".into(), "10m".into(), "./...".into()];
    let (test, text) = step("tests", &argv, &p.check.join(m), &gosort::env(&p.cache), now().saturating_add(1_800_000), &p.out)?;
    write(&dir.join(format!("baseline-test-{}.txt", safe(m))), &text)?;
    let f = if test.ok { BTreeSet::new() } else { failures(&text) };
    let v = json!({"module": m, "made": iso(now()), "why": "a check reached a module the reference commit did not touch", "tests_passed": test.ok, "test_ms": test.ms, "failures": f});
    write_json(&kept, &v)?;
    remove(&p.check)?;
    remove(&p.cache)?;
    Ok(list(&v))
}

/// The items a failing check points at: (file, word, qual).
type Traced = Vec<(String, String, String)>;

/// The package-level items a failing check's output points at in `root`: (file, word, qual), each once.
fn trace(go: &Go, root: &Path, modules: &[String], output: &str) -> Traced {
    let Ok(re) = Regex::new(r"([A-Za-z0-9_./-]+\.go):(\d+)") else { return Vec::new() };
    let mut out: Traced = Vec::new();
    for c in re.captures_iter(output) {
        let (Some(path), Some(line)) = (c.get(1), c.get(2).and_then(|l| l.as_str().parse::<usize>().ok())) else { continue };
        let path = path.as_str().trim_start_matches("./");
        let file = std::iter::once(path.to_owned())
            .chain(modules.iter().map(|m| format!("{m}/{path}")))
            .find(|f| root.join(f).is_file());
        let Some(file) = file else { continue };
        let src = read(&root.join(&file)).unwrap_or_default();
        if let Some(i) = go.items(&src).into_iter().find(|i| (i.line..=i.last_line).contains(&line)) {
            let hit = (file, go::word(i.kind).to_owned(), go::qual(&i));
            if !out.contains(&hit) {
                out.push(hit);
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// The words sessions are sent.
// ---------------------------------------------------------------------------------------------------------------

/// The top planner's first message (part 4).
fn top_body(job: &Job3) -> String {
    format!(
        "You are the top planner of one job in this repository (a planner by levels). You plan; you do not write code, \
         and your tools only read.\n\n## The request\n\n{}\n\n## Part of the map\n\n{}\n\n## What you do\n\n\
         Fix the boxes of this job and what crosses their borders. Name every box: a part of the job with a border, as \
         one or more package folders (for files that are not Go, their folder). Everything that crosses a border is a \
         join: write every join exactly. Write the rules that make places (\"every user of a name\"); a program lists \
         those places. Name the places you can name directly (new or changed functions, files that are not Go, \
         tests). Mark each join standard or doubtful (doubtful: no precedent in this codebase, an obstacle the map \
         shows, or a step applied to a large assembled change), and give the second route for a doubtful one. Mark a \
         box too large for one write `large`: it gets its own planner. Name all boxes and borders now: no box is given \
         away before every border is named.\n\n{PLAN_FORM}",
        job.request.trim(),
        job.map
    )
}

/// A box planner's first message (part 4: a box too large for one write gets its own planner).
fn box_body(job: &Job3, plan: &Value, b: &BoxSpec, map_part: &str) -> String {
    format!(
        "You are the planner of one box of a job in this repository (a planner by levels). You plan; you do not write \
         code, and your tools only read.\n\n## The request\n\n{}\n\n## The top plan\n\n```json\n{}\n```\n\n\
         ## Your box: `{}`\n\n{} (packages: {})\n\n## Part of the map: your box's packages\n\n{map_part}\n\n\
         ## What you do\n\nName your box's inner joins and its places, exactly, in the form below. Give only your box's \
         part: joins whose `boxes` are only `{}`, rules within it, places in it. A change you need at the border (a join \
         that crosses into another box, or a change to a join of the top plan) is not yours to write: put it in \
         `joins` with every box it crosses, and it goes to the top planner.\n\n{PLAN_FORM}",
        job.request.trim(),
        serde_json::to_string_pretty(plan).unwrap_or_default(),
        b.id,
        b.what,
        b.packages.join(", "),
        b.id
    )
}

/// A finding sent to a planner (design section 6: a finding that touches a join goes to the box's planner).
fn finding_body(fid: &str, finding: &str, plan: &Value) -> String {
    format!(
        "A finding for your plan (`{fid}`).\n\n{finding}\n\n## The plan as it is now\n\n```json\n{}\n```\n\n\
         Answer with a change to the plan, in the same form: give only what changes; a join with an existing id \
         replaces it; `drop_joins` and `drop_places` remove; answer the finding in `decisions` with `finding` \
         `{fid}`. If you change nothing, give empty lists and say why in `decisions`.\n\n{PLAN_FORM}",
        serde_json::to_string_pretty(plan).unwrap_or_default()
    )
}

/// The worker's answer form: step 2's, plus the answer for a place that needs no change (a rule over-reports).
fn form3() -> String {
    format!(
        "{}\n\nIf your place needs no change for the request (a rule lists every user of a name, and some need \
         nothing), answer `{{\"edits\": [], \"no_change\": \"<why>\", \"entry\": {{...}}}}`: the program checks the \
         place as it is.",
        step2::FORM
    )
}

/// The joins a place is given (those of its box), exactly, each with its state.
fn joins_md(plan: &Plan, applied: &BTreeMap<String, Applied>, box_id: &str) -> String {
    let mut r = String::new();
    for j in plan.joins.iter().filter(|j| j.boxes.iter().any(|b| b == box_id)) {
        let state = if applied.contains_key(&j.id) {
            "in the code now".to_owned()
        } else if j.stage == "last" {
            "applied by the program after the places (the old interface goes away then)".to_owned()
        } else {
            "not applied yet".to_owned()
        };
        let item = if j.word == "file" { "the whole file".to_owned() } else { format!("`{} {}`", j.word, j.qual) };
        let doubt = if j.doubtful { format!(" Doubtful; second route: {}.", j.second_route) } else { String::new() };
        r.push_str(&format!("- `{}`: {} {item} in {} ({state}). Each place keeps: {}.{doubt}\n", j.id, j.action, j.file, j.check));
        if !j.text.trim().is_empty() {
            let lang = if j.file.ends_with(".go") { "go" } else { "" };
            r.push_str(&format!("```{lang}\n{}\n```\n", j.text.trim_end()));
        }
    }
    if r.is_empty() { "(no join is given for this box)\n".to_owned() } else { r }
}

/// A worker's message after the run tag (step 2's, with the planner's joins and what to change here).
fn worker_body(spec: &PlaceSpec, joins: &str, entries: &str, checks: &str, line: usize, account: &str) -> String {
    let at = if !spec.is_go() {
        format!("the file `{}` (one file that is not Go; if it does not exist yet, create it with one replacement whose `old` is empty)", spec.file)
    } else if line == 0 {
        format!("`{}` in {} (not in the code yet: add it)", spec.qual, spec.file)
    } else {
        format!("`{}` in {}, starting at line {line}", spec.qual, spec.file)
    };
    format!(
        "You are a worker for one place in this repository. Propose a change; do not write any file (your tools only read).\n\n\
         The joins: shared decisions a planner made. Only a planner changes them.\n\n{joins}\n{entries}\
         Each place must pass the site's checks. {checks}\n\
         Your place: {at}. What to change here, as the planner wrote it: {}\n\n\
         Change this place, and only this place, so that it fits the joins and passes the checks. A shared item (a \
         package-level function, type, variable or constant) is a join: do not add, remove or change one outside your \
         place. If your place needs one, propose it with your change: the program holds the change and sends the item \
         to the planner, or adds it as a place of its own.\n\n{account}{}",
        spec.what,
        form3()
    )
}

/// The lens's message (part 10), against the request.
fn lens_body(job: &Job3, places: &str, diff: &str) -> String {
    let conv = if job.conventions.is_empty() { "none is stated".to_owned() } else { job.conventions.join(", ") };
    format!(
        "You are a lens: a second look at finished work, from one angle. You share no context with the planners and \
         workers who made it. Do not change anything (your tools only read).\n\n## The request\n\n{}\n\n\
         Your angle: coherence. Do the landed changes agree with each other (the same decision made the same way at \
         every place where it applies), with the request, and with the site's conventions (the code around the places, \
         and the repository's stated rules: {conv})?\n\n## The places\n\n{places}\n\
         ## The landed changes (this folder against the folder before the work)\n\n```diff\n{diff}```\n\n\
         List every fault you find from your angle. Give each finding the place it is at and one severity:\n\
         - defect: behaviour differs from what the request needs, for an input or call path the callers can reach;\n\
         - quality issue: behaviour is right, but the change is inconsistent with the other places or the conventions, \
         or needlessly complex;\n- observation: worth noting; affects neither.\n\n\
         Answer with one fenced block tagged json, and nothing after it:\n\n```json\n{{\"findings\": [{{\"place\": \"<a \
         place's key as listed, or \\\"\\\" for several>\", \"severity\": \"defect | quality issue | observation\", \"at\": \
         \"<file:line>\", \"note\": \"...\"}}]}}\n```",
        job.request.trim()
    )
}

// ---------------------------------------------------------------------------------------------------------------
// Site records, registration, found work.
// ---------------------------------------------------------------------------------------------------------------

/// A site's record (section 2), made by programs: its places' exact text, the signatures of what they use (defined in
/// the same package, cut out by the reader), its conventions and checks. Gives it and its source files.
fn site_record(go: &Go, root: &Path, site: &str, places: &[&PlaceSpec], conv: &[String]) -> Res<(String, BTreeSet<String>)> {
    let mut sources: BTreeSet<String> = BTreeSet::new();
    let mut text_places = String::new();
    let mut used: BTreeSet<String> = BTreeSet::new();
    let mut mine: BTreeSet<String> = BTreeSet::new();
    for p in places {
        sources.insert(p.file.clone());
        let src = read(&root.join(&p.file)).unwrap_or_default();
        if !p.is_go() {
            let shown = if src.is_empty() { "(it does not exist yet)".to_owned() } else { format!("````\n{}\n````", src.trim_end()) };
            text_places.push_str(&format!("### the file {}\n\n{shown}\n\n", p.file));
            continue;
        }
        mine.insert(p.qual.clone());
        match gosort::find(go, &src, "func", &p.qual) {
            Some(i) => {
                text_places.push_str(&format!("### `{}`, {}:{}\n\n```go\n{}\n```\n\n", p.qual, p.file, i.line, i.text(&src)));
                used.extend(go.uses(i.text(&src)).into_iter().map(|u| u.name));
            }
            None => text_places.push_str(&format!("### `{}`, {} (not in the code yet)\n\n", p.qual, p.file)),
        }
    }
    let mut sigs = String::new();
    let mut n = 0usize;
    for f in plan3::go_files(root, site) {
        let src = read(&root.join(&f)).unwrap_or_default();
        for i in go.items(&src) {
            if !used.contains(&i.name) || mine.contains(&go::qual(&i)) || n >= 80 {
                continue;
            }
            sigs.push_str(&format!("### {} {}, {f}:{}\n\n```go\n{}\n```\n\n", go::word(i.kind), go::qual(&i), i.line, i.signature(&src).trim_end()));
            sources.insert(f.clone());
            n = n.saturating_add(1);
        }
    }
    let mut conv_text = String::new();
    for f in conv {
        if let Ok(t) = read(&root.join(f)) {
            conv_text.push_str(&format!("### {f}\n\n````\n{}\n````\n\n", t.trim_end()));
            sources.insert(f.clone());
        }
    }
    if conv_text.is_empty() {
        conv_text.push_str("The repository states no conventions file. The conventions are the code around the places.\n\n");
    }
    let module = module_of(root, site).unwrap_or_default();
    let checks = if module.is_empty() {
        "The kit brings no check for these files beyond applying the change (A13).\n".to_owned()
    } else {
        gosort::checks_md(&module, &rel_to(site, &module))
    };
    let record = format!(
        "# Site record: `{site}` (this folder, as it is now)\n\nMade by programs (`kit2 step3`). The texts below are exact \
         copies of the files in this folder.\n\n## Places\n\n{text_places}## Signatures of what the places use (defined in \
         this package; cut out by a program)\n\n{}## Conventions\n\n{conv_text}## Checks\n\n{checks}\n## Account\n\n(empty)\n",
        if sigs.is_empty() { "(none found)\n\n".to_owned() } else { sigs }
    );
    Ok((record, sources))
}

/// `folder` from `module` (`.` when they are the same).
fn rel_to(folder: &str, module: &str) -> String {
    let r = Path::new(folder).strip_prefix(module).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    if r.is_empty() { ".".to_owned() } else { r }
}

/// A registered read meets `file`: the file itself, or a search over a folder holding it.
fn read_meets(read_rec: &str, file: &str) -> bool {
    let p = read_rec.split(" (").next().unwrap_or_default().trim_end_matches('/');
    p == file || p == "." || p.is_empty() || file.starts_with(&format!("{p}/"))
}

/// Each package-level item of Go `src` by `word qual`: its header for a function, else its whole text.
fn headers(go: &Go, src: &str) -> BTreeMap<String, Vec<String>> {
    let mut m: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for i in go.items(src) {
        m.entry(format!("{} {}", go::word(i.kind), go::qual(&i))).or_default().push(i.signature(src).to_owned());
    }
    m
}

/// How a landed change to `file` escapes its body (empty: it stays inside): an item added or removed, a header
/// changed, or a file that is not Go (section 6).
fn escapes(go: &Go, file: &str, before: &str, after: &str) -> Vec<String> {
    if before == after {
        return Vec::new();
    }
    if !file.ends_with(".go") {
        return vec!["a file that is not Go changed".to_owned()];
    }
    let (b, a) = (headers(go, before), headers(go, after));
    let keys: BTreeSet<&String> = b.keys().chain(a.keys()).collect();
    keys.into_iter()
        .filter_map(|k| match (b.get(k), a.get(k)) {
            (None, Some(_)) => Some(format!("adds `{k}`")),
            (Some(_), None) => Some(format!("removes `{k}`")),
            (Some(x), Some(y)) if x != y => Some(format!("changes the header of `{k}`")),
            _ => None,
        })
        .collect()
}

/// A place found while working.
#[derive(Debug, Clone)]
struct Found {
    file: String,
    word: String,
    qual: String,
    /// Its text as it is, or as the worker wanted it.
    text: String,
    /// What was seen.
    why: String,
    /// Its header is new or changed (a worker added or changed a shared item's header).
    header: bool,
}

impl Found {
    fn key(&self) -> String {
        if self.word == "func" { PlaceSpec::key_of(&self.file, &self.qual) } else { format!("{}#{} {}", self.file, self.word, self.qual) }
    }
}

/// The items a refused proposal changed outside its place, as found places.
fn outside_items(go: &Go, root: &Path, spec: &PlaceSpec, edits: &[Edit]) -> Vec<Found> {
    let prefix = format!("{}/", root.to_string_lossy());
    let mut texts: BTreeMap<String, (String, String)> = BTreeMap::new();
    for e in edits {
        let rel = e.file.trim().trim_start_matches(&prefix).trim_start_matches("./").to_owned();
        let Ok(t) = read(&root.join(&rel)) else { continue };
        let cur = texts.entry(rel).or_insert_with(|| (t.clone(), t));
        if !e.old.is_empty() && cur.1.matches(&e.old).count() == 1 {
            cur.1 = cur.1.replacen(&e.old, &e.new, 1);
        }
    }
    let mut out = Vec::new();
    for (file, (before, after)) in texts {
        if !file.ends_with(".go") || before == after {
            continue;
        }
        // Every item by `word qual`; a name defined twice keeps both texts, so a second definition is seen.
        let item_texts = |src: &str| -> BTreeMap<String, (String, String, String, String)> {
            let mut m: BTreeMap<String, (String, String, String, String)> = BTreeMap::new();
            for i in go.items(src) {
                let w = go::word(i.kind).to_owned();
                let q = go::qual(&i);
                let e = m.entry(format!("{w} {q}")).or_insert_with(|| (w, q, String::new(), String::new()));
                e.2 = format!("{}{}\n", e.2, i.text(src));
                e.3 = format!("{}{}\n", e.3, i.signature(src));
            }
            m
        };
        let (b, a) = (item_texts(&before), item_texts(&after));
        let keys: BTreeSet<&String> = b.keys().chain(a.keys()).collect();
        for k in keys {
            if file == spec.file && *k == format!("func {}", spec.qual) {
                continue;
            }
            let (x, y) = (b.get(k), a.get(k));
            if x == y {
                continue;
            }
            let Some((w, q, text, _)) = y.or(x).cloned() else { continue };
            let (why, header) = match (x, y) {
                (None, _) => (format!("the worker at `{}` added it", spec.key), true),
                (_, None) => (format!("the worker at `{}` removed it", spec.key), true),
                (Some(p), Some(n)) => (format!("the worker at `{}` changed it", spec.key), p.3 != n.3),
            };
            out.push(Found { file: file.clone(), word: w, qual: q, text, why, header });
        }
    }
    out
}

/// A non-Go place's proposal: replacements in its own file only; an empty `old` creates a file that does not exist.
fn apply_text(root: &Path, spec: &PlaceSpec, edits: &[Edit]) -> Result<Proposal, String> {
    let prefix = format!("{}/", root.to_string_lossy());
    let path = root.join(&spec.file);
    let mut cur = read(&path).unwrap_or_default();
    let exists = path.is_file();
    for (k, e) in edits.iter().enumerate() {
        let n = k.saturating_add(1);
        let rel = e.file.trim().trim_start_matches(&prefix).trim_start_matches("./");
        if rel != spec.file {
            return Err(format!("Replacement {n}: `{}` is not your place's file ({}).", e.file, spec.file));
        }
        if e.old.is_empty() {
            if exists || !cur.is_empty() {
                return Err(format!("Replacement {n}: the text to replace is empty, but {} exists already.", spec.file));
            }
            cur.clone_from(&e.new);
            continue;
        }
        let count = cur.matches(&e.old).count();
        if count != 1 {
            return Err(format!("Replacement {n}: the text to replace occurs {count} times in {} (it must occur exactly once).", spec.file));
        }
        cur = cur.replacen(&e.old, &e.new, 1);
    }
    let mut p = Proposal::default();
    p.texts.insert(spec.file.clone(), cur);
    Ok(p)
}

// ---------------------------------------------------------------------------------------------------------------
// A run.
// ---------------------------------------------------------------------------------------------------------------

/// An applied join, and what was there before (to take it out again).
#[derive(Debug, Clone)]
struct Applied {
    spec: JoinSpec,
    before: Option<String>,
}

/// A site: a package (or a folder of non-Go files) prepared for work.
#[derive(Debug, Clone, Default)]
struct Site {
    loader: String,
    sources: BTreeSet<String>,
    stale: bool,
    record: String,
    loads: usize,
}

/// What became of a worker's shared item.
enum Routed {
    /// The program added found places; the worker waits for them (with a planner's answer to tell it, if any).
    Waits(String),
    /// A planner answered; the worker is told.
    Answered(String),
}

/// A run in progress.
struct Ctx<'a> {
    cfg: &'a Config,
    go: &'a Go,
    job: &'a Job3,
    run: String,
    run_dir: PathBuf,
    out: PathBuf,
    ledger: Ledger,
    dispatcher: String,
    plan: Plan,
    applied: BTreeMap<String, Applied>,
    /// Every file a join or a place touched (for the final diff).
    touched: BTreeSet<String>,
    released: BTreeMap<String, u64>,
    sites: BTreeMap<String, Site>,
    top: String,
    box_planners: BTreeMap<String, String>,
    /// Every planner message: who, phase, time, tokens.
    planner_log: Vec<Value>,
    asks: usize,
    places: Vec<PlaceRun>,
    /// The worker session that landed each place (a chain continues in it).
    last_session: BTreeMap<String, String>,
    /// A place waiting for found places: its worker's session, and what it is told when it goes on.
    waiting: BTreeMap<String, (String, String)>,
    /// What a session is told in its next message.
    notices_for: BTreeMap<String, Vec<String>>,
    /// An account a place starts from (a fault the whole check found there).
    accounts: BTreeMap<String, String>,
    no_change: BTreeSet<String>,
    found: Vec<Value>,
    border_changes: Vec<Value>,
    inner_changes: Vec<Value>,
    notices: Vec<Value>,
    gates: Vec<Value>,
    whole: Vec<Value>,
    extra: Vec<Value>,
    lease_ms: u64,
    k: usize,
    ks: usize,
    kp: usize,
    stopped: Option<String>,
}

impl Ctx<'_> {
    fn ask(&self, agent: &mut dyn Agent, who: Who, label: &str, prompt: &str, mode: Mode, deadline: u64) -> Res<Out> {
        write(&self.out.join(format!("prompts/{label}.md")), prompt)?;
        agent.ask(who, label, prompt, mode, deadline)
    }

    fn deadline(&self) -> u64 {
        now().saturating_add(self.lease_ms)
    }

    fn tag() -> Res<String> {
        Ok(uuid()?.get(..8).unwrap_or_default().to_owned())
    }

    fn spec(&self, key: &str) -> Res<&PlaceSpec> {
        self.plan.places.iter().find(|p| p.key == key).ok_or_else(|| format!("no place `{key}` in the plan"))
    }

    fn box_of(&self, file: &str) -> Option<String> {
        let folder = go::package_of(file);
        self.plan.boxes.iter().find(|b| b.packages.contains(&folder)).map(|b| b.id.clone())
    }

    fn released_phase(&self) -> &'static str {
        if self.released.is_empty() { "plan" } else { "work" }
    }

    // --- planners -------------------------------------------------------------------------------------------

    /// Asks a planner (the top one, or box `b`'s) and gives the plan or change in its answer. An answer that does not
    /// fit the form is sent back to the same session, up to twice. `base`: the plan a change is merged into for its
    /// check; `None` for a whole plan.
    fn ask_plan(&mut self, agent: &mut dyn Agent, b: Option<&str>, kind: &str, prompt: &str, mode: Mode, base: Option<&Plan>) -> Res<Plan> {
        let mut mode = mode;
        let mut prompt = format!("Run {}.\n\n{prompt}", Self::tag()?);
        for repair in 0..3usize {
            self.asks = self.asks.saturating_add(1);
            let label = format!("planner-{}-{}", b.unwrap_or("top"), self.asks);
            let o = self.ask(agent, Who::Planner, &label, &prompt, mode.clone(), self.deadline())?;
            write(&self.out.join(format!("planners/{label}.answer.md")), &o.result_text)?;
            let stop = stop_of(&o);
            let (delta, mut problems) = match last_json(&o.result_text) {
                Ok(v) => plan3::parse_plan(&v),
                Err(e) => (Plan::default(), vec![if e.is_empty() { "no ```json block".to_owned() } else { format!("the json block does not parse: {e}") }]),
            };
            if stop.is_none() {
                let mut whole = base.cloned().unwrap_or_default();
                plan3::merge(&mut whole, &delta);
                problems.extend(plan3::plan_problems(&whole));
                if let Some(bid) = b {
                    problems.extend(delta.places.iter().filter(|p| p.box_id != bid).map(|p| format!("place `{}` is not in your box `{bid}`", p.key)));
                }
            }
            self.planner_log.push(json!({
                "label": label, "box": b.unwrap_or("top"), "kind": kind, "repair": repair, "phase": self.released_phase(),
                "session": o.session_id, "t_spawn": o.t_spawn, "t_result": o.t_result, "stop": stop,
                "usage": o.usage().json(), "problems": problems,
            }));
            match b {
                Some(bid) => {
                    self.box_planners.insert(bid.to_owned(), o.session_id.clone());
                }
                None => self.top.clone_from(&o.session_id),
            }
            if let Some(s) = stop {
                return Err(format!("the planner stopped: {s}"));
            }
            if problems.is_empty() {
                return Ok(delta);
            }
            prompt = format!(
                "Your answer could not be used:\n- {}\n\nGive the whole answer again, corrected, in the same form.\n\n{PLAN_FORM}",
                problems.join("\n- ")
            );
            mode = Mode::Resume(o.session_id);
        }
        Err(format!("the planner's answer did not fit the form after two repairs ({kind})"))
    }

    /// Sends a finding to the box's planner (a box planner when the box has one, else the top planner). A box
    /// planner's join that crosses its border goes on to the top planner. Merges what comes back.
    fn finding(&mut self, agent: &mut dyn Agent, b: Option<&str>, text: &str) -> Res<Plan> {
        let fid = format!("f{}", self.asks.saturating_add(1));
        let target = b.filter(|x| self.box_planners.contains_key(*x)).map(str::to_owned);
        let base = self.plan.clone();
        let body = finding_body(&fid, text, &plan3::plan_json(&self.plan));
        let delta = match &target {
            Some(bid) => {
                let s = self.box_planners.get(bid).cloned().unwrap_or_default();
                let d = self.ask_plan(agent, Some(bid), "finding", &body, Mode::Resume(s), Some(&base))?;
                self.take_box_answer(agent, bid, d, &base, &fid)?
            }
            None => {
                let top = self.top.clone();
                let d = self.ask_plan(agent, None, "finding", &body, Mode::Resume(top), Some(&base))?;
                self.merge_delta(&d, "the top planner's answer")?;
                d
            }
        };
        Ok(delta)
    }

    /// A box planner's change: its own part is merged; joins that cross its border, with the rules it wrote on new ones,
    /// go up to the top planner, which alone writes them (part 4). Gives the change with the top planner's answer.
    fn take_box_answer(&mut self, agent: &mut dyn Agent, bid: &str, mut d: Plan, base: &Plan, fid: &str) -> Res<Plan> {
        let (inner, border): (Vec<JoinSpec>, Vec<JoinSpec>) = d.joins.drain(..).partition(|j| j.boxes.iter().all(|x| x == bid) && !base.joins.iter().any(|o| o.id == j.id && o.border()));
        d.joins = inner;
        let new_ids: BTreeSet<String> = border.iter().filter(|j| !base.joins.iter().any(|o| o.id == j.id)).map(|j| j.id.clone()).collect();
        let (held, kept): (Vec<plan3::RuleSpec>, Vec<plan3::RuleSpec>) = d.rules.drain(..).partition(|r| new_ids.contains(&r.join));
        d.rules = kept;
        self.merge_delta(&d, "a box planner's answer")?;
        if border.is_empty() {
            return Ok(d);
        }
        let up = plan3::plan_json(&Plan { joins: border, rules: held.clone(), ..Plan::default() });
        let ask = format!(
            "The planner of box `{bid}` needs these joins at its border, which only you write (with the rules it wrote on them):\n```json\n{}\n```",
            serde_json::to_string_pretty(&json!({"joins": up.get("joins"), "rules": up.get("rules")})).unwrap_or_default()
        );
        let cur = self.plan.clone();
        let top = self.top.clone();
        let d2 = self.ask_plan(agent, None, "finding", &finding_body(&format!("{fid}-up"), &ask, &plan3::plan_json(&cur)), Mode::Resume(top), Some(&cur))?;
        self.merge_delta(&d2, "the top planner's answer")?;
        // A rule on a border join stands once the top planner has written that join.
        for r in held {
            if self.plan.joins.iter().any(|j| j.id == r.join) && !self.plan.rules.contains(&r) {
                self.plan.rules.push(r);
            }
        }
        d.joins.extend(d2.joins.iter().cloned());
        d.decisions.extend(d2.decisions.iter().cloned());
        Ok(d)
    }

    /// Merges a planner's change. After release: a changed or dropped join is taken out (to be applied again by the
    /// gate), the joins' version moves, and the landed places built on it are set back and re-opened (3-OD7); a join
    /// that crosses the border of a released box is a border changed after release.
    fn merge_delta(&mut self, delta: &Plan, why: &str) -> Res<()> {
        let before = self.plan.clone();
        let (changed, dropped) = plan3::merge(&mut self.plan, delta);
        // A changed or dropped join that is in the code comes out now; the gate applies the new text.
        for id in changed.iter().chain(dropped.iter()) {
            if self.applied.contains_key(id) {
                self.revert(id)?;
            }
        }
        if self.released.is_empty() {
            return Ok(());
        }
        let t = now();
        for p in &delta.places {
            if self.ledger.place(&p.key).is_err() {
                self.ledger.add(&p.key, t)?;
            }
        }
        for k in &delta.drop_places {
            if self.ledger.place(k).is_ok_and(|p| p.state == State::Ready) {
                let g = self.ledger.claim(k, "planner", self.lease_ms, now())?;
                self.ledger.leave(k, g, "dropped by the planner", now())?;
            }
        }
        for id in changed.iter().chain(dropped.iter()) {
            let old = before.joins.iter().find(|j| j.id == *id).cloned();
            let new = self.plan.joins.iter().find(|j| j.id == *id).cloned();
            let Some(spec) = new.clone().or_else(|| old.clone()) else { continue };
            let version = self.ledger.joins(&json!({"join": id, "why": why, "old": old.as_ref().map(|j| j.text.clone()), "new": new.as_ref().map(|j| j.text.clone())}), now())?;
            let boxes: BTreeSet<String> = spec.boxes.iter().chain(old.iter().flat_map(|o| o.boxes.iter())).cloned().collect();
            let rel: Vec<String> = boxes.iter().filter(|b| self.released.contains_key(*b)).cloned().collect();
            let names: BTreeSet<String> = [Some(&spec), old.as_ref()].into_iter().flatten().map(|j| j.qual.rsplit('.').next().unwrap_or_default().to_owned()).filter(|n| !n.is_empty()).collect();
            let mut reopened = Vec::new();
            let mut redo = Usage::default();
            let landed: Vec<String> = self.ledger.places.iter().filter(|(_, p)| p.state == State::Landed).map(|(k, _)| k.clone()).collect();
            for key in landed {
                let Ok(p) = self.spec(&key).cloned() else { continue };
                let text = read(&self.run_dir.join(&p.file)).unwrap_or_default();
                let body = if p.is_go() { gosort::find(self.go, &text, "func", &p.qual).map(|i| i.text(&text).to_owned()).unwrap_or_default() } else { text };
                let uses = self.go.idents(&body).into_iter().any(|x| names.contains(&x));
                if p.source == format!("rule {id}") || (p.is_go() && uses) {
                    self.set_back(&p)?;
                    self.ledger.reopen(&key, &format!("join `{id}` changed ({why})"), now())?;
                    redo = self.places.iter().filter(|r| r.place == key).flat_map(|r| r.attempts.iter()).fold(redo, |u, a| u.plus(&a.out.usage()));
                    reopened.push(key);
                }
            }
            let rec = json!({"join": id, "t": now(), "why": why, "version": version, "boxes": boxes, "released_boxes": rel,
                "crosses_border": boxes.len() > 1, "action": if new.is_none() { "dropped" } else if old.is_none() { "added" } else { "changed" },
                "reopened": reopened, "redo_usage": redo.json(), "redo_tokens": redo.sum()});
            if boxes.len() > 1 && !rel.is_empty() { self.border_changes.push(rec) } else { self.inner_changes.push(rec) }
        }
        Ok(())
    }

    // --- joins ------------------------------------------------------------------------------------------------

    /// Applies join `id` in the run's copy, keeping what was there.
    fn apply_join(&mut self, id: &str) -> Res<()> {
        let spec = self.plan.joins.iter().find(|j| j.id == id).cloned().ok_or_else(|| format!("no join `{id}`"))?;
        let path = self.run_dir.join(&spec.file);
        let src = read(&path).ok();
        let before = if spec.word == "file" {
            src
        } else {
            src.and_then(|s| gosort::find(self.go, &s, &spec.word, &spec.qual).map(|i| i.text(&s).to_owned()))
        };
        let whole = read(&path).ok();
        plan3::apply_join(self.go, &self.run_dir, &spec)?;
        if let Err(e) = self.gofmt(&spec.file) {
            match whole {
                Some(t) => write(&path, &t)?,
                None => std::fs::remove_file(&path).map_err(|x| x.to_string())?,
            }
            return Err(format!("join `{id}` does not parse after it is applied (gofmt): {e}"));
        }
        self.touched.insert(spec.file.clone());
        self.applied.insert(id.to_owned(), Applied { spec, before });
        Ok(())
    }

    /// Takes join `id` out again: what was there before comes back.
    fn revert(&mut self, id: &str) -> Res<()> {
        let Some(a) = self.applied.remove(id) else { return Ok(()) };
        let s = &a.spec;
        let path = self.run_dir.join(&s.file);
        if s.word == "file" {
            return match &a.before {
                Some(t) => write(&path, t),
                None => {
                    if path.is_file() {
                        std::fs::remove_file(&path).map_err(|e| e.to_string())?;
                    }
                    Ok(())
                }
            };
        }
        let src = read(&path).unwrap_or_default();
        let now_there = gosort::find(self.go, &src, &s.word, &s.qual).is_some();
        let undo = |action: &str, text: &str| JoinSpec { action: action.to_owned(), text: text.to_owned(), ..s.clone() };
        match (&a.before, now_there) {
            (Some(t), true) => plan3::apply_join(self.go, &self.run_dir, &undo("change", t)).map(|_| ())?,
            (Some(t), false) => plan3::apply_join(self.go, &self.run_dir, &undo("add", t)).map(|_| ())?,
            (None, true) => plan3::apply_join(self.go, &self.run_dir, &undo("remove", "")).map(|_| ())?,
            (None, false) => {}
        }
        self.gofmt(&s.file)
    }

    /// Section 4.7's "format and automatic fixes" for a Go file the program wrote (a join in or out).
    fn gofmt(&self, file: &str) -> Res<()> {
        let path = self.run_dir.join(file);
        if !file.ends_with(".go") || !path.is_file() {
            return Ok(());
        }
        cmd("gofmt", &["-w", &path.to_string_lossy()], None)?;
        // The import fix where the config names one (`3-import-fix`): a join that removes the last use of an import,
        // or adds the first, leaves the file building. It runs where the file's module is.
        if let Ok(fixer) = self.cfg.s("import_fix") {
            let module = module_of(&self.run_dir, &go::package_of(file)).unwrap_or_default();
            // A fixer that cannot run is no check: the build after it says what is wrong.
            let _fixed = fix_imports(&fixer, &self.run_dir.join(&module), &path, &cpaths(self.cfg).cache);
        }
        Ok(())
    }

    /// The modules the joins `ids` reach.
    fn modules_of_joins(&self, ids: &[String]) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for id in ids {
            let Some(j) = self.plan.joins.iter().find(|j| j.id == *id) else { continue };
            if let Some(m) = module_of(&self.run_dir, &go::package_of(&j.file)).filter(|_| j.file.ends_with(".go")) {
                for r in reached(&self.run_dir, &m) {
                    if !out.contains(&r) {
                        out.push(r);
                    }
                }
            }
        }
        out
    }

    /// The gate before work spreads on joins (part 4: "its seams built as stubs against their users"): the plan's
    /// `stage` joins not applied yet are applied, then the border check. A `first` failure goes back to the planner
    /// that wrote the joins, up to the planner attempts. Gives whether it passed, the brief, and the items the
    /// failure points at (traced before the joins are taken out).
    fn gate(&mut self, agent: &mut dyn Agent, stage: &str) -> Res<(bool, String, Traced)> {
        let tries = if stage == "first" { self.kp } else { 1 };
        let mut last = (String::new(), Vec::new());
        for attempt in 1..=tries {
            let ids: Vec<String> = self.plan.joins.iter().filter(|j| j.stage == stage && !self.applied.contains_key(&j.id)).map(|j| j.id.clone()).collect();
            if ids.is_empty() {
                return Ok((true, String::new(), Vec::new()));
            }
            let mut fail = String::new();
            let mut done: Vec<String> = Vec::new();
            for id in &ids {
                match self.apply_join(id) {
                    Ok(()) => done.push(id.clone()),
                    Err(e) => {
                        fail = e;
                        break;
                    }
                }
            }
            let mut traced = Vec::new();
            if fail.is_empty() {
                let modules = self.modules_of_joins(&ids);
                let files: Vec<String> = ids.iter().filter_map(|id| self.plan.joins.iter().find(|j| j.id == *id)).filter(|j| j.file.ends_with(".go")).map(|j| j.file.clone()).collect();
                let scope = Scope { from: &self.run_dir, modules: &modules, files: &files, tests: false };
                let (run, text) = go_checks(self.cfg, self.job, &scope, now().saturating_add(CHECK_LIMIT_MS))?;
                self.gates.push(json!({"stage": stage, "attempt": attempt, "joins": ids, "modules": modules, "phase": self.released_phase(), "run": run.json()}));
                if run.passed {
                    return Ok((true, String::new(), Vec::new()));
                }
                if let Some(step) = timed_out(&run) {
                    return Err(format!(
                        "the border check of joins {} did not finish within its time limit (one hour) at `{step}`; a time \
                         limit says nothing about the joins, so it is not sent to the planner, and the run stops (`3-check-limit`)",
                        ids.join(", ")
                    ));
                }
                fail = run.feedback();
                traced = trace(self.go, &self.run_dir, &modules, &text);
            } else {
                self.gates.push(json!({"stage": stage, "attempt": attempt, "joins": ids, "phase": self.released_phase(), "apply_failed": fail}));
            }
            for id in done.iter().rev() {
                self.revert(id)?;
            }
            last = (fail.clone(), traced);
            if stage != "first" || attempt == tries {
                break;
            }
            let text = format!(
                "The border check failed after the program applied the joins {} (stage `first`), so they were taken out \
                 again:\n\n{fail}\n\nChange them so that they build with every existing user. A join that changes an \
                 existing interface is staged: add the new (`first`), move the users (places), remove the old (`last`).",
                ids.join(", ")
            );
            let author = ids.iter().filter_map(|id| self.plan.joins.iter().find(|j| j.id == *id)).flat_map(|j| j.boxes.iter()).find(|b| self.box_planners.contains_key(*b)).cloned();
            self.finding(agent, author.as_deref(), &text)?;
        }
        Ok((false, last.0, last.1))
    }

    // --- places ------------------------------------------------------------------------------------------------

    /// A place's function (or file) set back to the fixed folder's text; a function that is a join's item gets the
    /// join's text.
    fn set_back(&mut self, p: &PlaceSpec) -> Res<()> {
        let path = self.run_dir.join(&p.file);
        let fixed = read(&self.job.fixed.join(&p.file)).ok();
        if !p.is_go() {
            return match fixed {
                Some(t) => write(&path, &t),
                None if path.is_file() => std::fs::remove_file(&path).map_err(|e| e.to_string()),
                None => Ok(()),
            };
        }
        if let Some(j) = self.applied.values().map(|a| a.spec.clone()).find(|j| j.word == "func" && j.qual == p.qual && j.file == p.file) {
            return plan3::apply_join(self.go, &self.run_dir, &JoinSpec { action: "change".to_owned(), ..j }).map(|_| ());
        }
        let cur = read(&path).unwrap_or_default();
        let old = fixed.and_then(|f| gosort::find(self.go, &f, "func", &p.qual).map(|i| i.text(&f).to_owned()));
        let Some(i) = gosort::find(self.go, &cur, "func", &p.qual) else { return Ok(()) };
        let next = match old {
            Some(t) => gosort::splice(&cur, i.start, i.end, &t),
            None => {
                let end = if cur.get(i.end..).is_some_and(|r| r.starts_with('\n')) { i.end.saturating_add(1) } else { i.end };
                gosort::splice(&cur, i.start, end, "")
            }
        };
        write(&path, &next)
    }

    /// The step-2 sorter's view of a place's site: its package, module, the joins now in the code, the site record.
    fn site_job(&self, spec: &PlaceSpec) -> Res<Job> {
        let site = go::package_of(&spec.file);
        let module = module_of(&self.run_dir, &site).unwrap_or_default();
        let applied: Vec<JoinSpec> = self.applied.values().map(|a| a.spec.clone()).collect();
        let joins = plan3::seam_defs(self.go, &self.run_dir, &applied)?;
        Ok(Job {
            id: format!("{}:{site}", self.job.id),
            commit: self.job.commit.clone(),
            package: site.clone(),
            pkg_rel: rel_to(&site, &module),
            module,
            tree: self.run_dir.clone(),
            fixed: self.job.fixed.clone(),
            fixed_hash: self.job.fixed_hash.clone(),
            places: vec![PlaceDef { id: spec.qual.clone(), file: spec.file.clone(), commit_text: String::new() }],
            joins,
            record: self.sites.get(&site).map(|s| s.record.clone()).unwrap_or_default(),
            join_diff: joins_md(&self.plan, &self.applied, &spec.box_id),
            conventions: self.job.conventions.clone(),
            gocache: self.job.gocache.clone(),
        })
    }

    /// The place's site loaded (rule 2): a loader reads its record once; a stale site is loaded again. Gives the
    /// loader's session.
    fn loaded(&mut self, agent: &mut dyn Agent, spec: &PlaceSpec, deadline: u64) -> Res<String> {
        let site = go::package_of(&spec.file);
        let cur = self.sites.get(&site).cloned().unwrap_or_default();
        if !cur.loader.is_empty() && !cur.stale {
            return Ok(cur.loader);
        }
        let places: Vec<&PlaceSpec> = self.plan.places.iter().filter(|p| go::package_of(&p.file) == site).collect();
        let (record, mut sources) = site_record(self.go, &self.run_dir, &site, &places, &self.job.conventions)?;
        let n = cur.loads.saturating_add(1);
        let label = format!("loader-{}-{n}", safe(&site));
        let o = self.ask(agent, Who::Loader, &label, &format!("Run {}.\n\n{}", Self::tag()?, prompts::loader(&record)), Mode::New(uuid()?), deadline)?;
        let stop = stop_of(&o);
        self.extra.push(json!({"who": "loader", "label": label, "site": site, "why": if cur.stale { "stale" } else { "first" }, "session": o.session_id, "stop": stop, "usage": o.usage().json(), "t_spawn": o.t_spawn, "t_result": o.t_result}));
        if let Some(s) = stop {
            return Err(format!("the loader stopped: {s}"));
        }
        sources.extend(step2::reads_of(&self.out.join(format!("streams/{label}.stream")), &self.run_dir).into_iter().map(|r| r.split(" (").next().unwrap_or_default().to_owned()));
        self.sites.insert(site, Site { loader: o.session_id.clone(), sources, stale: false, record, loads: n });
        Ok(o.session_id)
    }

    /// Registration (section 6): each landed file is classified; an escaping change makes every loaded site that read
    /// it stale (loaded again before its next worker) and tells every live worker session that read it.
    fn register(&mut self, key: &str, changes: &[(String, String, String)]) -> Res<()> {
        for (file, before, after) in changes {
            let what = escapes(self.go, file, before, after);
            let site_readers: Vec<String> = self.sites.iter().filter(|(_, s)| !s.loader.is_empty() && !s.stale && s.sources.iter().any(|r| read_meets(r, file))).map(|(k, _)| k.clone()).collect();
            let waiting_after: BTreeSet<String> = self.plan.places.iter().filter(|p| self.ledger.place(&p.key).is_ok_and(|x| x.state == State::Ready)).flat_map(|p| p.after.iter().cloned()).collect();
            let live: Vec<(String, String)> = self
                .last_session
                .iter()
                .filter(|(k, _)| waiting_after.contains(*k))
                .chain(self.waiting.iter().map(|(k, (s, _))| (k, s)))
                .filter(|(k, _)| k.as_str() != key)
                .filter(|(k, _)| self.ledger.place(k).is_ok_and(|p| p.reads.iter().any(|r| read_meets(r, file))))
                .map(|(k, s)| (k.clone(), s.clone()))
                .collect::<BTreeSet<(String, String)>>()
                .into_iter()
                .collect();
            if what.is_empty() {
                self.notices.push(json!({"place": key, "file": file, "class": "inside", "released_sites": site_readers, "released_sessions": live.iter().map(|x| &x.0).collect::<Vec<_>>()}));
                self.ledger.note(&json!({"registration": key, "file": file, "class": "inside"}), now())?;
                continue;
            }
            for s in &site_readers {
                if let Some(x) = self.sites.get_mut(s) {
                    x.stale = true;
                }
            }
            let text = format!("Since you read it, `{key}` landed a change in {file} that reaches outside its body: {}. Read it again before you rely on it.", what.join("; "));
            for (_, s) in &live {
                self.notices_for.entry(s.clone()).or_default().push(text.clone());
            }
            let in_flight = self.sites.values().filter(|x| !x.loader.is_empty()).count().saturating_add(live.len());
            self.notices.push(json!({"place": key, "file": file, "class": "escaping", "what": what, "reloaded_sites": site_readers, "told_sessions": live.iter().map(|x| &x.0).collect::<Vec<_>>(), "in_flight": in_flight}));
            self.ledger.note(&json!({"registration": key, "file": file, "class": "escaping", "what": what, "stale": site_readers, "told": live}), now())?;
        }
        Ok(())
    }

    /// The notices waiting for session `s`, as text, taken.
    fn take_notices(&mut self, s: &str) -> String {
        self.notices_for.remove(s).map(|v| format!("{}\n\n", v.join("\n"))).unwrap_or_default()
    }

    /// The program's or the planner's handling of found places (section 6). One that touches no join is added by the
    /// program (or its landed place re-opened); the others go to the box's planner in one finding. Gives the
    /// planner's answers as text (empty when none was asked), and the keys the program added or re-opened.
    fn route_found(&mut self, agent: &mut dyn Agent, from: &str, b: Option<&str>, found: Vec<Found>) -> Res<(String, Vec<String>)> {
        let mut to_planner: Vec<Found> = Vec::new();
        let mut added = Vec::new();
        for f in found {
            let join_item = self.plan.joins.iter().any(|j| j.file == f.file && j.word == f.word && j.qual == f.qual);
            let uses = plan3::touches(self.go, &f.text, &self.plan.joins);
            let box_id = self.box_of(&f.file);
            let state = self.ledger.place(&f.key()).ok().map(|p| p.state);
            let touches = f.word != "func" || f.header || join_item || !uses.is_empty() || box_id.is_none() || state == Some(State::Left);
            self.found.push(json!({"key": f.key(), "from": from, "why": f.why, "touches_join": touches, "joins_used": uses, "join_item": join_item, "header": f.header, "outside_every_box": box_id.is_none(), "routed": if touches { "planner" } else { "program" }, "phase": self.released_phase()}));
            if touches {
                to_planner.push(f);
                continue;
            }
            let key = f.key();
            match state {
                Some(State::Landed) => {
                    self.accounts.insert(key.clone(), format!("This place was re-opened: {}.\n\n", f.why));
                    self.ledger.reopen(&key, &f.why, now())?;
                }
                Some(_) => {}
                None => {
                    let what = format!("{} (a found place, added by the program). As it is now or as wanted:\n```go\n{}\n```", f.why, f.text);
                    let spec = PlaceSpec { key: key.clone(), file: f.file.clone(), qual: f.qual.clone(), box_id: box_id.unwrap_or_default(), what, after: Vec::new(), source: format!("found: {from}") };
                    self.plan.places.push(spec);
                    if !self.released.is_empty() {
                        self.ledger.add(&key, now())?;
                    }
                }
            }
            added.push(key);
        }
        if to_planner.is_empty() {
            return Ok((String::new(), added));
        }
        let mut text = format!("Found while working ({from}). Each touches a join: it is a shared item, a new or changed header, outside every box, or it uses a join's name. Add or change joins, add places, or refuse each, and say what to do instead.\n\n");
        if from.starts_with("the worker at") {
            // Seen in the second calibration: a planner "accepted as written" a held change and dropped its place.
            text.push_str("The worker's change is held: none of it is in the code. If its place stays, the worker is given your answer and proposes again. If you drop its place, the change is thrown away; to keep any of it, give it a place.\n\n");
        }
        for f in &to_planner {
            text.push_str(&format!("- `{}` {} in {}: {}\n```go\n{}\n```\n", f.word, f.qual, f.file, f.why, f.text.trim_end()));
        }
        let d = self.finding(agent, b, &text)?;
        let answers: Vec<String> = d.decisions.iter().filter_map(|x| x.get("answer").and_then(Value::as_str)).map(|a| format!("- {a}")).collect();
        let (ok, brief, _) = self.gate(agent, "first")?;
        if !ok {
            self.stopped = Some(format!("stopped: the plan did not build after a finding ({brief})"));
        }
        let ans = if answers.is_empty() { "- The planner changed the plan; the joins below are as they are now.".to_owned() } else { answers.join("\n") };
        Ok((ans, added))
    }

    // --- one place ---------------------------------------------------------------------------------------------

    /// A place's check when the worker says it needs no change: the place as it is now.
    fn unchanged(&self, spec: &PlaceSpec) -> Proposal {
        let mut p = Proposal::default();
        p.texts.insert(spec.file.clone(), read(&self.run_dir.join(&spec.file)).unwrap_or_default());
        p
    }

    /// Asks once, applies, sorts, lands and registers what came back. Gives the attempt and the replacements.
    #[allow(clippy::too_many_arguments)]
    fn attempt(&mut self, agent: &mut dyn Agent, who: Who, spec: &PlaceSpec, job: &Job, generation: u64, n: usize, prompt: &str, mode: Mode, deadline: u64) -> Res<(Attempt, Vec<Edit>)> {
        let tag = if who == Who::Specialist { "s" } else { "w" };
        let label = format!("{}-{tag}{generation}-{n}", safe(&spec.key));
        let out = self.ask(agent, who, &label, prompt, mode, deadline)?;
        let reads = step2::reads_of(&self.out.join(format!("streams/{label}.stream")), &self.run_dir);
        self.ledger.reads(&spec.key, generation, &reads, now())?;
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
            return Ok((a, Vec::new()));
        }
        let v = last_json(&a.out.result_text).ok();
        let no_change = v
            .as_ref()
            .filter(|v| v.get("edits").and_then(Value::as_array).is_some_and(Vec::is_empty))
            .and_then(|v| v.get("no_change").and_then(Value::as_str))
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned);
        let parsed: Result<(Vec<Edit>, Option<Value>), String> = if no_change.is_some() {
            Ok((Vec::new(), v.as_ref().and_then(|x| x.get("entry").cloned())))
        } else {
            gosort::parse(&a.out.result_text).map(|x| (x.edits, x.entry))
        };
        let edits = parsed.as_ref().map(|x| x.0.clone()).unwrap_or_default();
        a.edits = edits.len();
        write_json(&dir.join(format!("{label}.proposal.json")), &json!({"edits": edits.iter().map(|e| json!({"file": e.file, "old": e.old, "new": e.new})).collect::<Vec<_>>(), "no_change": no_change}))?;
        let applied: Result<(Proposal, Option<Value>), String> = parsed.and_then(|(edits, entry)| {
            if edits.is_empty() {
                Ok((self.unchanged(spec), entry))
            } else if spec.is_go() {
                let place = PlaceDef { id: spec.qual.clone(), file: spec.file.clone(), commit_text: String::new() };
                gosort::apply(self.go, job, &self.run_dir, &place, &edits).map(|p| (p, entry))
            } else {
                apply_text(&self.run_dir, spec, &edits).map(|p| (p, entry))
            }
        });
        let (prop, entry) = match applied {
            Err(p) => {
                a.refused = p.contains("only a planner adds one");
                a.feedback.clone_from(&p);
                a.problem = Some(p);
                self.ledger.result(&spec.key, generation, &json!({"label": label, "failed_at": a.failed_at()}), now())?;
                return Ok((a, edits));
            }
            Ok(x) => x,
        };
        a.outside.clone_from(&prop.outside);
        (a.entry, a.entry_problems) = step2::check_entry(self.go, job, &self.run_dir, entry.as_ref());
        let sorted = if spec.is_go() {
            gosort::sort(self.cfg, self.go, job, &self.run_dir, &BTreeSet::new(), &spec.qual, &prop, deadline)?
        } else {
            let t = now();
            let applies = Step { name: "applies".to_owned(), ms: 0, ok: true, tail: String::new(), brief: String::new() };
            gosort::Sorted { run: Run { clone_ms: 0, steps: vec![applies], passed: true, t0: t, t1: t }, texts: prop.texts.clone(), fixed_by_format: Vec::new() }
        };
        for (rel, text) in &sorted.texts {
            a.diff.push_str(&udiff(&self.cfg.work, rel, &read(&self.run_dir.join(rel)).unwrap_or_default(), text)?);
        }
        write(&dir.join(format!("{label}.diff")), &a.diff)?;
        a.feedback = step2::feedback(true, &sorted.run.feedback(), "");
        a.fixed_by_format.clone_from(&sorted.fixed_by_format);
        self.ledger.result(&spec.key, generation, &json!({"label": label, "failed_at": a.failed_at(), "check": sorted.run.json()}), now())?;
        let passed = sorted.run.passed;
        a.check = Some(sorted.run.clone());
        if passed {
            self.ledger.entry(&spec.key, generation, &a.entry, now())?;
            let output = format!("{}/{}/g{generation}/{n}", self.run, spec.key);
            let given = self.ledger.place(&spec.key)?.joins_version;
            match self.ledger.land(&spec.key, generation, &output, given, &self.dispatcher, now()) {
                Ok(()) => {
                    if no_change.is_some() {
                        self.no_change.insert(spec.key.clone());
                    } else {
                        let mut changes = Vec::new();
                        for (rel, text) in &sorted.texts {
                            let before = read(&self.run_dir.join(rel)).unwrap_or_default();
                            write(&self.run_dir.join(rel), text)?;
                            self.touched.insert(rel.clone());
                            changes.push((rel.clone(), before, text.clone()));
                        }
                        self.register(&spec.key, &changes)?;
                    }
                }
                Err(why) => a.landing_refused = Some(why),
            }
        }
        Ok((a, edits))
    }

    /// The session a chain continues in: the worker that landed a place this one needs first, or the last place of
    /// a `last` box worked before it (one hand).
    fn chain_session(&self, spec: &PlaceSpec) -> Option<String> {
        let last_box = self.plan.boxes.iter().any(|b| b.id == spec.box_id && b.last);
        spec.after
            .iter()
            .rev()
            .find_map(|a| self.last_session.get(a).cloned())
            .or_else(|| {
                if !last_box {
                    return None;
                }
                self.ledger.landed.iter().rev().find(|k| self.spec(k).is_ok_and(|p| p.box_id == spec.box_id)).and_then(|k| self.last_session.get(k).cloned())
            })
    }

    /// A failure's or stall's account, as step 2 gives it.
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

    /// Works one place (step 2's loop, with found work and chains): the worker's attempts, a successor after a
    /// stall, the specialist, then the box's planner.
    fn work(&mut self, agent: &mut dyn Agent, key: &str) -> Res<PlaceRun> {
        let mut pr = PlaceRun { place: key.to_owned(), end: String::new(), landed_by: None, attempts: Vec::new(), stalls: 0, t0: now(), t1: 0 };
        let mut left = self.k;
        let mut account = self.accounts.remove(key).unwrap_or_default();
        let mut cont: Option<(String, String)> = match self.waiting.remove(key) {
            Some((s, note)) => Some((s, format!("{note}The places you needed were added to the plan and worked; their text is in this folder now.\n\n"))),
            None => self.chain_session(self.spec(key)?).map(|s| (s, String::new())),
        };
        'claims: while left > 0 {
            let spec = self.spec(key)?.clone();
            let t = now();
            let generation = self.ledger.claim(key, "worker", self.lease_ms, t)?;
            if self.ledger.place(key)?.joins_version != self.ledger.joins_version {
                self.ledger.bring_up(key, now())?;
            }
            let deadline = t.saturating_add(self.lease_ms);
            let (mut prompt, mut mode) = match cont.take() {
                Some((s, status)) => (status, Mode::Resume(s)),
                None => {
                    let loader = self.loaded(agent, &spec, deadline)?;
                    (String::new(), Mode::Fork(loader, uuid()?))
                }
            };
            let job = self.site_job(&spec)?;
            let site = go::package_of(&spec.file);
            let entries: Vec<(String, Value)> = self.ledger.landed_entries().into_iter().filter(|(k, _)| self.spec(k).is_ok_and(|p| go::package_of(&p.file) == site)).collect();
            let checks = if job.module.is_empty() || !spec.is_go() { "The kit brings no check for this file beyond applying your change (A13).".to_owned() } else { gosort::checks_md(&job.module, &job.pkg_rel) };
            let line = read(&self.run_dir.join(&spec.file)).ok().and_then(|t| gosort::find(self.go, &t, "func", &spec.qual).map(|i| i.line)).unwrap_or(0);
            let body = worker_body(&spec, &job.join_diff, &step2::entries_text(&entries), &checks, line, &account);
            let notices = match &mode {
                Mode::Resume(s) => self.take_notices(s),
                _ => String::new(),
            };
            prompt = format!("Run {}.\n\n{notices}{prompt}{body}", Self::tag()?);
            loop {
                let n = pr.attempts.len().saturating_add(1);
                let (a, edits) = self.attempt(agent, Who::Worker, &spec, &job, generation, n, &prompt, mode.clone(), deadline)?;
                let session = a.out.session_id.clone();
                let (stop, passed, fb, applied, refused) = (a.stop.clone(), a.passed(), a.feedback.clone(), a.problem.is_none(), a.refused);
                pr.attempts.push(a);
                let landed = self.ledger.place(key)?.state == State::Landed;
                if let Some(s) = stop.as_deref() {
                    if s == "token cap" {
                        pr.end = s.to_owned();
                        pr.t1 = now();
                        return Ok(pr);
                    }
                    if s != "watchdog" {
                        self.ledger.leave(key, generation, s, now())?;
                        pr.end = s.to_owned();
                        pr.t1 = now();
                        return Ok(pr);
                    }
                }
                if landed {
                    pr.end = "landed".to_owned();
                    pr.landed_by = Some(Who::Worker);
                    self.last_session.insert(key.to_owned(), session);
                    pr.t1 = now();
                    return Ok(pr);
                }
                left = left.saturating_sub(1);
                if refused {
                    let found = outside_items(self.go, &self.run_dir, &spec, &edits);
                    self.ledger.fence(key, generation, "a shared item it needed went to found work", &json!(fb), now())?;
                    match self.route_worker_found(agent, &spec, found)? {
                        Routed::Waits(note) => {
                            self.waiting.insert(key.to_owned(), (session, note));
                            pr.end = "waits for found places".to_owned();
                            pr.t1 = now();
                            return Ok(pr);
                        }
                        Routed::Answered(text) => {
                            if self.stopped.is_some() {
                                pr.end = "stopped".to_owned();
                                pr.t1 = now();
                                return Ok(pr);
                            }
                            if self.spec(key).is_err() || self.ledger.place(key)?.state != State::Ready {
                                pr.end = "dropped by the planner".to_owned();
                                pr.t1 = now();
                                return Ok(pr);
                            }
                            if left == 0 {
                                break 'claims;
                            }
                            cont = Some((session, format!("{fb}\n\nThe planner's answer:\n{text}\n\n")));
                            account = String::new();
                            continue 'claims;
                        }
                    }
                }
                if stop.is_some() || now() > deadline || (passed && !landed) {
                    pr.stalls = pr.stalls.saturating_add(1);
                    account = Self::account(&pr);
                    self.ledger.fence(key, generation, "stall", &json!(account), now())?;
                    continue 'claims;
                }
                if left == 0 {
                    break 'claims;
                }
                prompt = if applied { fb } else { step2::feedback(false, &fb, "") };
                mode = Mode::Resume(session);
            }
        }
        // The place leaves the worker's loop: to a specialist on the strongest model, from the failed attempts.
        let spec = self.spec(key)?.clone();
        let t = now();
        let generation = self.ledger.claim(key, "specialist", self.lease_ms, t)?;
        if self.ledger.place(key)?.joins_version != self.ledger.joins_version {
            self.ledger.bring_up(key, now())?;
        }
        let deadline = t.saturating_add(self.lease_ms);
        if self.sites.get(&go::package_of(&spec.file)).is_none_or(|s| s.record.is_empty()) {
            self.loaded(agent, &spec, deadline)?;
        }
        let job = self.site_job(&spec)?;
        let checks = if job.module.is_empty() || !spec.is_go() { "The kit brings no check for this file beyond applying your change (A13).".to_owned() } else { gosort::checks_md(&job.module, &job.pkg_rel) };
        let line = read(&self.run_dir.join(&spec.file)).ok().and_then(|t| gosort::find(self.go, &t, "func", &spec.qual).map(|i| i.line)).unwrap_or(0);
        let body = worker_body(&spec, &job.join_diff, "", &checks, line, "");
        let failed: Vec<&Attempt> = pr.attempts.iter().filter(|a| a.who == Who::Worker && a.stop.is_none()).collect();
        let mut prompt = format!("Run {}.\n\n{}", Self::tag()?, step2::specialist_body(&job, &body, &failed));
        let mut mode = Mode::New(uuid()?);
        for n in 1..=self.ks {
            let (a, _) = self.attempt(agent, Who::Specialist, &spec, &job, generation, n, &prompt, mode.clone(), deadline)?;
            let (stop, session, fb, applied) = (a.stop.clone(), a.out.session_id.clone(), a.feedback.clone(), a.problem.is_none());
            pr.attempts.push(a);
            if self.ledger.place(key)?.state == State::Landed {
                pr.end = "landed".to_owned();
                pr.landed_by = Some(Who::Specialist);
                self.last_session.insert(key.to_owned(), session);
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
            prompt = if applied { fb } else { step2::feedback(false, &fb, "") };
            mode = Mode::Resume(session);
        }
        // Then to the box's planner (part 7).
        let last = pr.attempts.iter().rev().find(|a| a.stop.is_none()).map(|a| a.feedback.clone()).unwrap_or_default();
        self.ledger.leave(key, generation, "left the loop: to the box's planner", now())?;
        pr.end = "left the loop".to_owned();
        pr.t1 = now();
        let text = format!("The place `{key}` left the loop: the worker's and the specialist's attempts did not pass. The last check:\n\n{last}\n\nChange the plan (joins, places) or say what is to be done; the place is not worked again under this key.");
        let b = spec.box_id.clone();
        self.route_found_text(agent, &b, &text)?;
        Ok(pr)
    }

    /// A worker's refused change: its found places, routed. The program's places make the worker wait for them.
    fn route_worker_found(&mut self, agent: &mut dyn Agent, spec: &PlaceSpec, found: Vec<Found>) -> Res<Routed> {
        if found.is_empty() {
            return Ok(Routed::Answered("- Nothing outside your place could be read from your change; change only your place.".to_owned()));
        }
        let from = format!("the worker at `{}`", spec.key);
        let (ans, added) = self.route_found(agent, &from, Some(&spec.box_id), found)?;
        let added: Vec<String> = added.into_iter().filter(|k| *k != spec.key && self.ledger.place(k).is_ok_and(|p| p.state != State::Landed)).collect();
        if added.is_empty() {
            return Ok(Routed::Answered(ans));
        }
        if let Some(p) = self.plan.places.iter_mut().find(|p| p.key == spec.key) {
            for k in added {
                if !p.after.contains(&k) {
                    p.after.push(k);
                }
            }
        }
        let note = if ans.is_empty() { String::new() } else { format!("The planner's answer:\n{ans}\n\n") };
        Ok(Routed::Waits(note))
    }

    /// A finding as text to the box's planner, then the gate on whatever it changed.
    fn route_found_text(&mut self, agent: &mut dyn Agent, b: &str, text: &str) -> Res<()> {
        self.found.push(json!({"key": "", "from": "a place that left the loop", "why": text, "touches_join": true, "routed": "planner", "phase": self.released_phase()}));
        self.finding(agent, Some(b), text)?;
        let (ok, brief, _) = self.gate(agent, "first")?;
        if !ok {
            self.stopped = Some(format!("stopped: the plan did not build after a finding ({brief})"));
        }
        Ok(())
    }

    // --- the dispatcher's order ---------------------------------------------------------------------------------

    /// The next ready place: places of doubtful joins first (4a), then the plan's order with every place after those
    /// it needs, the `last` boxes at the end.
    fn next_ready(&self) -> Option<String> {
        let doubtful: Vec<JoinSpec> = self.plan.joins.iter().filter(|j| j.doubtful).cloned().collect();
        let first: BTreeSet<String> = self
            .plan
            .places
            .iter()
            .filter(|p| {
                doubtful.iter().any(|j| p.source == format!("rule {}", j.id))
                    || (!doubtful.is_empty() && !plan3::touches(self.go, &p.what, &doubtful).is_empty())
            })
            .map(|p| p.key.clone())
            .collect();
        let last_boxes: BTreeSet<&str> = self.plan.boxes.iter().filter(|b| b.last).map(|b| b.id.as_str()).collect();
        let mut seq = plan3::order(&self.plan.places, &first);
        seq.sort_by_key(|k| self.spec(k).is_ok_and(|p| last_boxes.contains(p.box_id.as_str())));
        let ready = |k: &String| self.ledger.place(k).is_ok_and(|p| p.state == State::Ready);
        let worked = |k: &String| self.places.iter().filter(|r| r.place == *k).count();
        let free = |k: &String| {
            self.spec(k).is_ok_and(|p| p.after.iter().all(|a| self.ledger.place(a).map_or(true, |x| matches!(x.state, State::Landed | State::Left))))
        };
        seq.iter().find(|k| ready(k) && free(k) && worked(k) < 4).or_else(|| seq.iter().find(|k| ready(k) && worked(k) < 4)).cloned()
    }

    /// Works every ready place. Gives whether the run must stop (the cap, or the plan).
    fn work_all(&mut self, agent: &mut dyn Agent) -> Res<bool> {
        while let Some(key) = self.next_ready() {
            let pr = self.work(agent, &key)?;
            let capped = pr.end == "token cap";
            self.places.push(pr);
            if capped {
                self.stopped = Some("stopped: token cap".to_owned());
            }
            if self.stopped.is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    // --- planning, release, rounds -----------------------------------------------------------------------------

    /// Rules list places (part 1's program outlet: every user of a name; it over-reports). A user outside every box,
    /// or one that is not a function, goes to the planner.
    fn list_rules(&mut self, agent: &mut dyn Agent) -> Res<()> {
        let all = plan3::packages(&self.run_dir);
        let mut seen_rules: BTreeSet<String> = BTreeSet::new();
        for _round in 0..2 {
            let rules: Vec<plan3::RuleSpec> = self.plan.rules.iter().filter(|r| !seen_rules.contains(&format!("{}:{}", r.join, r.name))).cloned().collect();
            if rules.is_empty() {
                break;
            }
            let mut outside: Vec<Found> = Vec::new();
            for r in &rules {
                seen_rules.insert(format!("{}:{}", r.join, r.name));
                let skip: BTreeSet<(String, String)> = self.plan.joins.iter().map(|j| (j.file.clone(), format!("{} {}", j.word, j.qual))).collect();
                for u in plan3::users(self.go, &self.run_dir, &all, &r.name, &skip) {
                    let box_id = self.box_of(&u.file);
                    let in_area = r.boxes.is_empty() || box_id.as_ref().is_some_and(|b| r.boxes.contains(b));
                    let key = PlaceSpec::key_of(&u.file, if u.word == "func" { &u.qual } else { "" });
                    if box_id.is_some() && !in_area {
                        continue;
                    }
                    if u.word != "func" || box_id.is_none() {
                        let src = read(&self.run_dir.join(&u.file)).unwrap_or_default();
                        let text = gosort::find(self.go, &src, &u.word, &u.qual).map(|i| i.text(&src).to_owned()).unwrap_or_default();
                        outside.push(Found { file: u.file.clone(), word: u.word.clone(), qual: u.qual, text, why: format!("rule `{}` lists it as a user of `{}`", r.join, r.name), header: false });
                        continue;
                    }
                    if self.plan.places.iter().any(|p| p.key == key) {
                        continue;
                    }
                    self.plan.places.push(PlaceSpec { key, file: u.file.clone(), qual: u.qual, box_id: box_id.unwrap_or_default(), what: r.what.clone(), after: Vec::new(), source: format!("rule {}", r.join) });
                }
            }
            if !outside.is_empty() {
                let mut text = "Rules listed these users outside every box, or users that are not functions (a shared item). Each touches a join. Add boxes, joins or places, or refuse each.\n\n".to_owned();
                for f in &outside {
                    self.found.push(json!({"key": f.key(), "from": "a rule", "why": f.why, "touches_join": true, "outside_every_box": self.box_of(&f.file).is_none(), "routed": "planner", "phase": self.released_phase()}));
                    text.push_str(&format!("- `{} {}` in {}: {}\n", f.word, f.qual, f.file, f.why));
                }
                self.finding(agent, None, &text)?;
                let (ok, brief, _) = self.gate(agent, "first")?;
                if !ok {
                    self.stopped = Some(format!("stopped: the plan did not build ({brief})"));
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    /// The whole plan: the top planner, then a planner per `large` box; a box planner's border join goes up.
    fn make_plan(&mut self, agent: &mut dyn Agent) -> Res<()> {
        let p = self.ask_plan(agent, None, "plan", &top_body(self.job), Mode::New(uuid()?), None)?;
        self.plan = p;
        let large: Vec<BoxSpec> = self.plan.boxes.iter().filter(|b| b.large).cloned().collect();
        for b in large {
            let bound = usize::try_from(self.cfg.n("map_bound").unwrap_or(400)).unwrap_or(400);
            let part = plan3::map_text(self.go, &self.run_dir, &self.job.request, bound, Some(&b.packages));
            let base = self.plan.clone();
            let body = box_body(self.job, &plan3::plan_json(&base), &b, &part);
            let d = self.ask_plan(agent, Some(&b.id), "box plan", &body, Mode::New(uuid()?), Some(&base))?;
            self.take_box_answer(agent, &b.id, d, &base, &format!("box-{}", b.id))?;
        }
        Ok(())
    }

    /// The run: plan, gate, rules, release, work, the `last` joins and the whole check in rounds. Gives how it ended.
    fn go(&mut self, agent: &mut dyn Agent) -> Res<String> {
        self.make_plan(agent)?;
        let (ok, brief, _) = self.gate(agent, "first")?;
        if !ok {
            return Ok(format!("stopped: the plan did not build ({brief})"));
        }
        self.list_rules(agent)?;
        if let Some(s) = &self.stopped {
            return Ok(s.clone());
        }
        let t = now();
        for p in &self.plan.places {
            self.ledger.add(&p.key, t)?;
        }
        for b in &self.plan.boxes {
            self.released.insert(b.id.clone(), t);
            self.ledger.note(&json!({"release": b.id, "joins_version": self.ledger.joins_version}), t)?;
        }
        write_json(&self.out.join("plan-at-release.json"), &plan3::plan_json(&self.plan))?;
        let rounds = usize::try_from(self.cfg.n("rounds").unwrap_or(2)).unwrap_or(2);
        for round in 0..=rounds {
            if self.work_all(agent)? {
                return Ok(self.stopped.clone().unwrap_or_default());
            }
            let (ok, brief, traced) = self.gate(agent, "last")?;
            if !ok {
                self.whole.push(json!({"round": round, "what": "the `last` joins' border check", "passed": false, "brief": brief}));
                if round == rounds {
                    break;
                }
                self.found_from_check(agent, "the `last` joins' border check", &brief, traced)?;
                if let Some(s) = &self.stopped {
                    return Ok(s.clone());
                }
                continue;
            }
            let mut modules: Vec<String> = self.job.modules.clone();
            for f in &self.touched {
                if let Some(m) = module_of(&self.run_dir, &go::package_of(f)).filter(|_| f.ends_with(".go"))
                    && !modules.contains(&m)
                {
                    modules.push(m);
                }
            }
            let files: Vec<String> = self.touched.iter().filter(|f| f.ends_with(".go")).cloned().collect();
            let scope = Scope { from: &self.run_dir, modules: &modules, files: &files, tests: true };
            let (run, text) = go_checks(self.cfg, self.job, &scope, now().saturating_add(CHECK_LIMIT_MS))?;
            let traced = if run.passed { Vec::new() } else { trace(self.go, &self.run_dir, &modules, &text) };
            self.whole.push(json!({"round": round, "what": "the whole check", "passed": run.passed, "run": run.json(), "traced": traced}));
            if run.passed || round == rounds {
                break;
            }
            let brief = run.feedback();
            self.found_from_check(agent, "the whole check", &brief, traced)?;
            if let Some(s) = &self.stopped {
                return Ok(s.clone());
            }
        }
        Ok("done".to_owned())
    }

    /// A failing check's items: a place's re-opened with the failure; others are found places.
    fn found_from_check(&mut self, agent: &mut dyn Agent, what: &str, brief: &str, traced: Traced) -> Res<()> {
        let mut found = Vec::new();
        for (file, word, qual) in traced {
            let src = read(&self.run_dir.join(&file)).unwrap_or_default();
            let text = gosort::find(self.go, &src, &word, &qual).map(|i| i.text(&src).to_owned()).unwrap_or_default();
            found.push(Found { file, word, qual, text, why: format!("{what} failed here:\n{brief}"), header: false });
        }
        if found.is_empty() {
            self.found.push(json!({"key": "", "from": what, "why": brief, "touches_join": true, "routed": "planner", "untraced": true, "phase": self.released_phase()}));
            self.finding(agent, None, &format!("{what} failed, and the failure points at no function the program can name:\n\n{brief}"))?;
            let (ok, b, _) = self.gate(agent, "first")?;
            if !ok {
                self.stopped = Some(format!("stopped: the plan did not build after a finding ({b})"));
            }
            return Ok(());
        }
        self.route_found(agent, what, None, found)?;
        Ok(())
    }

    // --- the lens ----------------------------------------------------------------------------------------------

    fn lens(&mut self, agent: &mut dyn Agent, diff: &str) -> Res<Value> {
        let list: String = self
            .plan
            .places
            .iter()
            .map(|p| {
                let st = self.ledger.place(&p.key).map(|x| format!("{:?}", x.state)).unwrap_or_default();
                format!("- `{}`: {}\n", p.key, if st == "Landed" { "landed".to_owned() } else { format!("not landed ({st})") })
            })
            .collect();
        let o = self.ask(agent, Who::Lens, "lens", &format!("Run {}.\n\n{}", Self::tag()?, lens_body(self.job, &list, diff)), Mode::New(uuid()?), self.deadline())?;
        write(&self.out.join("lens.answer.md"), &o.result_text)?;
        let parsed = last_json(&o.result_text);
        let v = parsed.clone().unwrap_or(Value::Null);
        let keys: BTreeSet<&str> = self.plan.places.iter().map(|p| p.key.as_str()).collect();
        let mut problems = Vec::new();
        if let Err(e) = &parsed {
            problems.push(if e.is_empty() { "no json block".to_owned() } else { format!("json: {e}") });
        }
        let findings = v.get("findings").and_then(Value::as_array).cloned().unwrap_or_default();
        for (k, f) in findings.iter().enumerate() {
            let sev = f.get("severity").and_then(Value::as_str).unwrap_or_default();
            if !step2::SEVERITIES.contains(&sev) {
                problems.push(format!("finding {}: severity `{sev}`", k.saturating_add(1)));
            }
            let pl = f.get("place").and_then(Value::as_str).unwrap_or_default();
            if !pl.is_empty() && !keys.contains(pl) {
                problems.push(format!("finding {}: `{pl}` is not a place", k.saturating_add(1)));
            }
        }
        self.extra.push(json!({"who": "lens", "label": "lens", "session": o.session_id, "usage": o.usage().json()}));
        Ok(json!({"session": o.session_id, "stop": stop_of(&o), "usage": o.usage().json(), "findings": findings, "form_problems": problems}))
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The measures (3-OD8, 3-OD9).
// ---------------------------------------------------------------------------------------------------------------

/// Milliseconds a planner message took.
fn ms_of(v: &Value) -> u64 {
    let s = v.get("t_spawn").and_then(Value::as_u64).unwrap_or(0);
    v.get("t_result").and_then(Value::as_u64).unwrap_or(s).saturating_sub(s)
}

/// Go's import fix on one file (`gopls imports -w`), run in its module's folder, offline. True when it ran.
fn fix_imports(fixer: &str, module_dir: &Path, file: &Path, cache: &Path) -> bool {
    let mut c = std::process::Command::new(fixer);
    c.args(["imports", "-w", &file.to_string_lossy()]).current_dir(module_dir).stdin(std::process::Stdio::null()).env_clear();
    c.envs(gosort::env(cache));
    c.output().is_ok_and(|o| o.status.success())
}

/// The chain share s, by measured time and by places, with the tokens on and off the longest path (top planner →
/// deepest box planner → longest chain of places).
fn chain_share(c: &Ctx) -> Value {
    let tok = |v: &Value| v.pointer("/usage/sum").and_then(Value::as_u64).unwrap_or(0);
    // A planner's plan-phase time and tokens (its messages before release).
    let plan_phase = |b: &str| -> (u64, u64) {
        c.planner_log
            .iter()
            .filter(|v| v.get("phase").and_then(Value::as_str) == Some("plan") && v.get("box").and_then(Value::as_str) == Some(b))
            .fold((0u64, 0u64), |(m, t), v| (m.saturating_add(ms_of(v)), t.saturating_add(tok(v))))
    };
    let (top_ms, top_tok) = plan_phase("top");
    let (box_ms, box_tok, deepest) = c
        .box_planners
        .keys()
        .map(|b| {
            let (m, t) = plan_phase(b);
            (m, t, b.clone())
        })
        .max_by_key(|x| x.0)
        .unwrap_or_default();
    let mut weight_ms: BTreeMap<String, u64> = BTreeMap::new();
    let mut weight_tok: BTreeMap<String, u64> = BTreeMap::new();
    for r in &c.places {
        let e = weight_ms.entry(r.place.clone()).or_insert(0);
        *e = e.saturating_add(r.t1.saturating_sub(r.t0));
        let u = r.attempts.iter().fold(Usage::default(), |u, a| u.plus(&a.out.usage())).sum();
        let e = weight_tok.entry(r.place.clone()).or_insert(0);
        *e = e.saturating_add(u);
    }
    // A `last` box is one hand: its places in series, in the order they landed.
    let mut places = c.plan.places.clone();
    let last_boxes: BTreeSet<&str> = c.plan.boxes.iter().filter(|b| b.last).map(|b| b.id.as_str()).collect();
    let mut prev: Option<String> = None;
    for k in c.ledger.landed.iter().filter(|k| c.spec(k).is_ok_and(|p| last_boxes.contains(p.box_id.as_str()))) {
        if let (Some(p), Some(x)) = (prev.clone(), places.iter_mut().find(|x| x.key == *k))
            && !x.after.contains(&p)
        {
            x.after.push(p);
        }
        prev = Some(k.clone());
    }
    let (chain, chain_ms) = plan3::longest_chain(&places, &weight_ms);
    let chain_tok: u64 = chain.iter().filter_map(|k| weight_tok.get(k)).sum();
    // A planner asked while a place was being worked is inside that place's time already; counted once.
    let inside = |v: &Value| {
        let s = v.get("t_spawn").and_then(Value::as_u64).unwrap_or(0);
        let e = v.get("t_result").and_then(Value::as_u64).unwrap_or(s);
        c.places.iter().any(|r| r.t0 <= s && e <= r.t1)
    };
    let all_planner_ms: u64 = c.planner_log.iter().filter(|v| !inside(v)).map(ms_of).sum();
    let all_planner_tok: u64 = c.planner_log.iter().map(tok).sum();
    let all_place_ms: u64 = weight_ms.values().sum();
    let all_place_tok: u64 = weight_tok.values().sum();
    let path_ms = top_ms.saturating_add(box_ms).saturating_add(chain_ms);
    let total_ms = all_planner_ms.saturating_add(all_place_ms);
    let path_tok = top_tok.saturating_add(box_tok).saturating_add(chain_tok);
    let total_tok = all_planner_tok.saturating_add(all_place_tok);
    let worked = weight_ms.len();
    let planners = 1usize.saturating_add(c.box_planners.len());
    let chain_worked = chain.iter().filter(|k| weight_ms.contains_key(*k)).count();
    let path_places = 1usize.saturating_add(usize::from(!c.box_planners.is_empty())).saturating_add(chain_worked);
    let total_places = planners.saturating_add(worked);
    let ratio = |a: u64, b: u64| if b == 0 { Value::Null } else { json!(crate::util::f(a) / crate::util::f(b)) };
    json!({
        "path": {"top_ms": top_ms, "deepest_box": deepest, "box_ms": box_ms, "chain": chain, "chain_ms": chain_ms, "ms": path_ms, "tokens": path_tok, "units": path_places},
        "total": {"ms": total_ms, "planner_ms": all_planner_ms, "place_ms": all_place_ms, "tokens": total_tok, "units": total_places, "places_worked": worked, "planners": planners},
        "s_time": ratio(path_ms, total_ms), "s_places": ratio(u64::try_from(path_places).unwrap_or(0), u64::try_from(total_places).unwrap_or(0)),
        "off_chain_tokens": total_tok.saturating_sub(path_tok),
    })
}

/// The run's result against the fixed folder.
fn final_diff(c: &Ctx) -> Res<String> {
    let mut files: BTreeSet<String> = c.touched.clone();
    files.extend(c.plan.places.iter().map(|p| p.file.clone()));
    let mut d = String::new();
    for f in files {
        let a = read(&c.job.fixed.join(&f)).unwrap_or_default();
        let b = read(&c.run_dir.join(&f)).unwrap_or_default();
        if a != b {
            d.push_str(&udiff(&c.cfg.work, &f, &a, &b)?);
        }
    }
    write(&c.out.join("final.diff"), &d)?;
    Ok(d)
}

/// One run of a job: its own copy, the plan, the work, the whole check, the lens. The row.
fn one_run(cfg: &Config, go: &Go, job: &Job3, agent: &mut dyn Agent, id: &str, out: &Path) -> Res<Value> {
    let t0 = now();
    let (h0, _) = tree_hash(&job.fixed)?;
    if h0 != job.fixed_hash {
        return Err(format!("{}: the fixed folder's hash is {h0}, not {}", job.id, job.fixed_hash));
    }
    let run_dir = cfg.w(&format!("s3/runs/{id}/tree"));
    remove(&run_dir)?;
    if let Some(d) = run_dir.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    clone_dir(&job.fixed, &run_dir)?;
    cmd("chmod", &["-R", "u+w", &run_dir.to_string_lossy()], None)?;
    let ledger_path = out.join("ledger.jsonl");
    if ledger_path.exists() {
        return Err(format!("{id}: a ledger is there already ({}); a run is never restarted silently", ledger_path.display()));
    }
    let dispatcher = format!("kit2-step3:{}:{id}", std::process::id());
    let lease_ms = cfg.need("watchdog_min", "2-OD11")?.saturating_mul(60_000);
    let n = |k: &str, d: &str| -> Res<usize> { Ok(usize::try_from(cfg.need(k, d)?).unwrap_or(1)) };
    let mut c = Ctx {
        cfg,
        go,
        job,
        run: id.to_owned(),
        run_dir: run_dir.clone(),
        out: out.to_path_buf(),
        ledger: Ledger::open(&ledger_path, &dispatcher, 1)?,
        dispatcher,
        plan: Plan::default(),
        applied: BTreeMap::new(),
        touched: BTreeSet::new(),
        released: BTreeMap::new(),
        sites: BTreeMap::new(),
        top: String::new(),
        box_planners: BTreeMap::new(),
        planner_log: Vec::new(),
        asks: 0,
        places: Vec::new(),
        last_session: BTreeMap::new(),
        waiting: BTreeMap::new(),
        notices_for: BTreeMap::new(),
        accounts: BTreeMap::new(),
        no_change: BTreeSet::new(),
        found: Vec::new(),
        border_changes: Vec::new(),
        inner_changes: Vec::new(),
        notices: Vec::new(),
        gates: Vec::new(),
        whole: Vec::new(),
        extra: Vec::new(),
        lease_ms,
        k: n("attempts", "3-OD6")?,
        ks: n("specialist_attempts", "3-OD6")?,
        kp: n("planner_attempts", "3-OD6")?,
        stopped: None,
    };
    let end = match c.go(agent) {
        Ok(e) => e,
        Err(e) => format!("stopped: {e}"),
    };
    let mut after_errors: Vec<String> = Vec::new();
    let diff = final_diff(&c).unwrap_or_else(|e| {
        after_errors.push(format!("final diff: {e}"));
        String::new()
    });
    let lens = if end == "done" {
        c.lens(agent, &diff).unwrap_or_else(|e| {
            after_errors.push(format!("lens: {e}"));
            Value::Null
        })
    } else {
        Value::Null
    };
    let h1 = tree_hash(&job.fixed).map(|x| x.0).unwrap_or_else(|e| {
        after_errors.push(format!("fixed folder hash: {e}"));
        String::new()
    });
    let state = |s: State| c.ledger.places.values().filter(|p| p.state == s).count();
    let by = |w: Who| c.places.iter().flat_map(|p| p.attempts.iter()).filter(|a| a.who == w).fold(Usage::default(), |u, a| u.plus(&a.out.usage()));
    let usage_of = |list: &[Value], w: &str| list.iter().filter(|e| e.get("who").and_then(Value::as_str) == Some(w)).filter_map(|e| e.get("usage")).fold(Usage::default(), |u, x| u.plus(&step2::usage_json(x)));
    let planner_usage = c.planner_log.iter().filter_map(|e| e.get("usage")).fold(Usage::default(), |u, x| u.plus(&step2::usage_json(x)));
    let border_redo: u64 = c.border_changes.iter().filter_map(|b| b.get("redo_tokens").and_then(Value::as_u64)).sum();
    let found_touch = c.found.iter().filter(|f| f.get("touches_join").and_then(Value::as_bool) == Some(true)).count();
    let escaping = c.notices.iter().filter(|x| x.get("class").and_then(Value::as_str) == Some("escaping")).count();
    let reloads = c.notices.iter().filter_map(|x| x.get("reloaded_sites").and_then(Value::as_array)).map(Vec::len).sum::<usize>();
    let told = c.notices.iter().filter_map(|x| x.get("told_sessions").and_then(Value::as_array)).map(Vec::len).sum::<usize>();
    let whole_passed = c.whole.last().and_then(|w| w.get("passed")).and_then(Value::as_bool) == Some(true) && c.whole.last().and_then(|w| w.get("what")).and_then(Value::as_str) == Some("the whole check");
    let share = chain_share(&c);
    let not_worked: Vec<String> = c.ledger.places.iter().filter(|(_, p)| matches!(p.state, State::Ready | State::Claimed)).map(|(k, _)| k.clone()).collect();
    let mut row = json!({
        "run": id, "job": job.id, "commit": job.commit, "parent": job.parent, "end": end, "t0": t0, "t1": now(), "started": iso(t0),
        "run_dir": run_dir, "dispatcher": c.dispatcher, "fixed_hash_before": h0, "fixed_hash_after": h1, "fixed_unchanged": h0 == h1,
        "released": !c.released.is_empty(), "plan": plan3::plan_json(&c.plan), "boxes": c.plan.boxes.len(), "joins": c.plan.joins.len(), "rules": c.plan.rules.len(),
        "places_total": c.plan.places.len(), "landed": state(State::Landed), "left": state(State::Left), "no_change": c.no_change,
        "places": c.places.iter().map(PlaceRun::json).collect::<Vec<_>>(),
        "sources": c.plan.places.iter().map(|p| json!({"key": p.key, "source": p.source, "box": p.box_id, "after": p.after})).collect::<Vec<_>>(),
        "planners": c.planner_log, "gates": c.gates, "whole_check": {"rounds": c.whole, "passed": whole_passed},
        "measures": {
            "borders_changed_after_release": c.border_changes, "border_changes": c.border_changes.len(), "border_redo_tokens": border_redo,
            "inner_joins_changed_after_release": c.inner_changes,
            "found": c.found, "found_total": c.found.len(), "found_touching_a_join": found_touch,
            "registration": c.notices, "escaping_changes": escaping, "sites_reloaded": reloads, "sessions_told": told,
            "chain_share": share,
        },
        "sites": c.sites.iter().map(|(k, s)| json!({"site": k, "loads": s.loads, "sources": s.sources.len()})).collect::<Vec<_>>(),
        "lens": lens, "sessions": c.extra,
        "usage": {"planner": planner_usage.json(), "loader": usage_of(&c.extra, "loader").json(), "worker": by(Who::Worker).json(), "specialist": by(Who::Specialist).json(), "lens": usage_of(&c.extra, "lens").json()},
    });
    if let Some(o) = row.as_object_mut() {
        o.insert("not_worked".into(), json!(not_worked));
        o.insert("after_errors".into(), json!(after_errors));
    }
    Ok(row)
}

// ---------------------------------------------------------------------------------------------------------------
// Preparation (3-S1).
// ---------------------------------------------------------------------------------------------------------------

/// `prepare`: each job's fixed folder (the parent's tree), request, reference, map, and baseline (vet and tests per
/// module at the parent, with the build cache they leave).
fn prepare(cfg: &Config) -> Res<String> {
    let go = Go::new()?;
    let mut said_lines = Vec::new();
    let mut table = String::from("| job | commit | parent | fixed folder | files | modules | changed files | request words | map lines | baseline |\n|---|---|---|---|---|---|---|---|---|---|\n");
    for jc in cfg.v.get("jobs").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
        let s = |k: &str| jc.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        let (id, short) = (s("id"), s("commit"));
        let commit = git::git(&cfg.repo, &["rev-parse", &format!("{short}^{{commit}}")])?.trim().to_owned();
        let parent = git::git(&cfg.repo, &["rev-parse", &format!("{commit}^")])?.trim().to_owned();
        let dir = cfg.out(&format!("jobs/{id}"));
        let fixed = cfg.w(&format!("{id}/fixed"));
        if !fixed.exists() {
            std::fs::create_dir_all(&fixed).map_err(|e| e.to_string())?;
            cmd("sh", &["-c", "git -C \"$1\" archive \"$2\" | tar -x -C \"$3\"", "export", &cfg.repo.to_string_lossy(), &parent, &fixed.to_string_lossy()], None)?;
            cmd("chmod", &["-R", "a-w", &fixed.to_string_lossy()], None)?;
        }
        let (fixed_hash, nfiles) = tree_hash(&fixed)?;
        let request = git::git(&cfg.repo, &["log", "-1", "--format=%B", &commit])?;
        write(&dir.join("request.md"), &request)?;
        let reference = git::git(&cfg.repo, &["diff", "--no-color", "--no-ext-diff", &parent, &commit])?;
        write(&dir.join("reference.diff"), &reference)?;
        let changed: Vec<String> = git::git(&cfg.repo, &["diff", "--name-only", &parent, &commit])?.lines().map(str::to_owned).collect();
        let mut modules: Vec<String> = Vec::new();
        for f in changed.iter().filter(|f| f.ends_with(".go")) {
            if let Some(m) = module_of(&fixed, &go::package_of(f))
                && !modules.contains(&m)
            {
                modules.push(m);
            }
        }
        let bound = usize::try_from(cfg.need("map_bound", "3-OD4")?).unwrap_or(400);
        let map = plan3::map_text(&go, &fixed, &request, bound, None);
        write(&dir.join("map.md"), &map)?;
        let conventions: Vec<String> = jc
            .get("conventions")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).filter(|f| fixed.join(f).is_file()).map(str::to_owned).collect())
            .unwrap_or_default();
        // The baseline: at the parent, every module the commit touched builds; its test failures are recorded and set
        // aside later (part 9: "hold a baseline of what failed before the job").
        let gocache = cfg.w(&format!("{id}/gocache-base"));
        let old = read_json(&dir.join("job.json")).ok();
        let mut baseline = old.as_ref().and_then(|v| v.get("baseline").cloned()).unwrap_or(Value::Null);
        if !gocache.exists() || !baseline.is_object() {
            let p = cpaths(cfg);
            fresh(&p, &fixed, Path::new("/nonexistent"))?;
            let e = gosort::env(&gocache);
            let deadline = now().saturating_add(7_200_000);
            let mut b = serde_json::Map::new();
            for m in &modules {
                let cwd = p.check.join(m);
                let (vet, vtext) = step("build and types", &["go".into(), "vet".into(), "./...".into()], &cwd, &e, deadline, &p.out)?;
                write(&dir.join(format!("baseline-vet-{}.txt", safe(m))), &vtext)?;
                if !vet.ok {
                    return Err(format!("{id}: `go vet ./...` fails at the parent in {m}: {}", vet.brief));
                }
                let argv = vec!["go".into(), "test".into(), "-count=1".into(), "-timeout".into(), "10m".into(), "./...".into()];
                let (test, ttext) = step("tests", &argv, &cwd, &e, deadline, &p.out)?;
                write(&dir.join(format!("baseline-test-{}.txt", safe(m))), &ttext)?;
                let f: Vec<String> = if test.ok { Vec::new() } else { failures(&ttext).into_iter().collect() };
                b.insert(m.clone(), json!({"vet_ms": vet.ms, "test_ms": test.ms, "tests_passed": test.ok, "failures": f}));
            }
            baseline = Value::Object(b);
        }
        let base_note: Vec<String> = baseline
            .as_object()
            .map(|o| {
                o.iter()
                    .map(|(m, v)| {
                        let passed = v.get("tests_passed").and_then(Value::as_bool) == Some(true);
                        format!("{m}: tests {} ({} set aside)", if passed { "pass" } else { "fail" }, v.get("failures").and_then(Value::as_array).map_or(0, Vec::len))
                    })
                    .collect()
            })
            .unwrap_or_default();
        write_json(
            &dir.join("job.json"),
            &json!({"id": id, "commit": commit, "parent": parent, "fixed": fixed, "fixed_hash": fixed_hash, "fixed_files": nfiles,
                "changed": changed, "modules": modules, "conventions": conventions, "gocache": gocache, "baseline": baseline,
                "map_lines": map.lines().count(), "request_words": request.split_whitespace().count()}),
        )?;
        table.push_str(&format!(
            "| {id} | `{}` | `{}` | `{fixed_hash}` | {nfiles} | {} | {} | {} | {} | {} |\n",
            commit.get(..9).unwrap_or_default(),
            parent.get(..9).unwrap_or_default(),
            modules.join(", "),
            changed.len(),
            request.split_whitespace().count(),
            map.lines().count(),
            base_note.join("; ")
        ));
        said_lines.push(format!("{id}: {nfiles} files, fixed {fixed_hash}, modules {modules:?}, {} changed files", changed.len()));
    }
    write(
        &cfg.out("S1-jobs.md"),
        &format!(
            "# Step 3 jobs (3-S1)\n\nMade by `kit2 step3 prepare`. Each job is a real fomi-backend commit (3-OD1): its message \
             is the request, word for word (`jobs/<id>/request.md`); the fixed folder is its parent's tree, exported with \
             `git archive` and made read-only; the reference is the commit's diff (`jobs/<id>/reference.diff`). The \
             planner's part of the map is `jobs/<id>/map.md` (3-OD4). The baseline ran `go vet ./...` and `go test ./...` \
             in each module the commit touched, at the parent, with `GOPROXY=off`.\n\n{table}"
        ),
    )?;
    Ok(said_lines.join("\n"))
}

// ---------------------------------------------------------------------------------------------------------------
// Schedule, runs, status.
// ---------------------------------------------------------------------------------------------------------------

fn job_ids(cfg: &Config) -> Vec<String> {
    cfg.v.get("jobs").and_then(Value::as_array).map(|a| a.iter().filter_map(|j| j.get("id").and_then(Value::as_str).map(str::to_owned)).collect()).unwrap_or_default()
}

/// `schedule`: every job × repetition in a seeded order, saved before the first run.
fn schedule(cfg: &Config) -> Res<String> {
    let path = cfg.out("schedule.json");
    if path.exists() {
        return Err("step3/schedule.json is there already; it is never made again".to_owned());
    }
    let reps = cfg.need("runs_per_job", "3-OD2")?;
    let mut runs = Vec::new();
    for rep in 1..=reps {
        for jid in job_ids(cfg) {
            runs.push(json!({"job": jid, "rep": rep}));
        }
    }
    Rng::new(cfg.need("seed", "the seed")?).shuffle(&mut runs);
    for (k, r) in runs.iter_mut().enumerate() {
        if let Some(o) = r.as_object_mut() {
            o.insert("id".to_owned(), json!(format!("r{:02}", k.saturating_add(1))));
        }
    }
    write_json(&path, &json!({"seed": cfg.n("seed"), "cli": machine::cli_version(cfg)?, "made": iso(now()), "runs": runs}))?;
    Ok(format!("{} runs scheduled in step3/schedule.json", runs.len()))
}

/// Runs `(id, job)` with real sessions under `dir`, rows to `dir/rows.jsonl`, within cap `cap_key`.
fn live_runs(cfg: &Config, dir: &Path, runs: &[(String, String)], cap_key: &str, cli: &str) -> Res<String> {
    let go = Go::new()?;
    let limit = cfg.need(cap_key, "3-OD10 (the cap)")?;
    let done: BTreeSet<String> = jsonl(&dir.join("rows.jsonl")).iter().filter_map(|r| r.get("run").and_then(Value::as_str).map(str::to_owned)).collect();
    let mut n = 0usize;
    for (id, jid) in runs {
        if done.contains(id) {
            continue;
        }
        let machine = step2::ready(cfg, cli)?;
        let job = Job3::load(cfg, jid)?;
        let out = dir.join(id);
        let spent = step2::spent_under(dir);
        if spent >= limit {
            return Err(format!("the cap `{cap_key}` ({limit}) is reached ({spent}); the set stops"));
        }
        step2::say(cfg, &format!("run {id}: job {jid}; tokens so far {spent} of {limit}"));
        let mut live = Live { cfg, cwd: cfg.w(&format!("s3/runs/{id}/tree")), out: out.clone(), cap: Cap { limit, spent } };
        let mut row = one_run(cfg, &go, &job, &mut live, id, &out)?;
        if let Some(o) = row.as_object_mut() {
            o.insert("machine".to_owned(), machine);
            o.insert("cap".to_owned(), json!({"key": cap_key, "limit": limit, "spent_after": live.cap.spent}));
        }
        write_json(&out.join("row.json"), &row)?;
        append_jsonl(&dir.join("rows.jsonl"), &row)?;
        n = n.saturating_add(1);
        let m = |p: &str| row.pointer(p).cloned().unwrap_or(Value::Null);
        step2::say(cfg, &format!(
            "run {id} {}: landed {} of {}, whole check {}, borders changed after release {}, found {} ({} touch a join), s_time {}, tokens {}",
            row.get("end").and_then(Value::as_str).unwrap_or_default(),
            m("/landed"), m("/places_total"),
            if m("/whole_check/passed").as_bool() == Some(true) { "passed" } else { "failed" },
            m("/measures/border_changes"), m("/measures/found_total"), m("/measures/found_touching_a_join"),
            m("/measures/chain_share/s_time"),
            live.cap.spent.saturating_sub(spent)
        ));
        if live.cap.spent >= limit {
            return Err(format!("the cap `{cap_key}` ({limit}) is reached; the set stops"));
        }
    }
    Ok(format!("{n} runs done under {}", dir.display()))
}

/// `calibrate`: one real run on the smallest job, apart from the results (3-OD10).
fn calibrate(cfg: &Config) -> Res<String> {
    let jid = cfg.s("calibration_job")?;
    live_runs(cfg, &cfg.out("calibration"), &[("cal".to_owned(), jid)], "cap_calibration", &machine::cli_version(cfg)?)
}

/// `run`: the schedule from where it stopped.
fn run(cfg: &Config) -> Res<String> {
    let sched = read_json(&cfg.out("schedule.json"))?;
    let cli = sched.get("cli").and_then(Value::as_str).unwrap_or_default().to_owned();
    let runs: Vec<(String, String)> = sched
        .get("runs")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .map(|r| {
            let s = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
            (s("id"), s("job"))
        })
        .collect();
    live_runs(cfg, &cfg.out("runs"), &runs, "cap_step3", &cli)
}

fn status(cfg: &Config) -> Res<String> {
    let total = read_json(&cfg.out("schedule.json")).ok().and_then(|s| s.get("runs").and_then(Value::as_array).map(Vec::len)).unwrap_or(0);
    Ok(format!(
        "calibration rows {}; runs {} of {total}; tokens: calibration {}, runs {}",
        jsonl(&cfg.out("calibration/rows.jsonl")).len(),
        jsonl(&cfg.out("runs/rows.jsonl")).len(),
        step2::spent_under(&cfg.out("calibration")),
        step2::spent_under(&cfg.out("runs"))
    ))
}

// ---------------------------------------------------------------------------------------------------------------
// The self-test (3-S5): fake sessions, real checks on a real job, every path.
// ---------------------------------------------------------------------------------------------------------------

/// The self-test: a scripted run (`step3/selftest-script.json`: the planner's answers in order, each place's worker
/// answers in order, and what the row must show) on a real prepared job, with real checks and no model call.
fn selftest(cfg: &Config) -> Res<String> {
    let go = Go::new()?;
    let script = read_json(&cfg.out("selftest-script.json"))?;
    let jid = script.get("job").and_then(Value::as_str).unwrap_or_default().to_owned();
    let job = Job3::load(cfg, &jid)?;
    let base = cfg.out("selftest");
    remove(&base)?;
    let planner: Vec<String> = script.get("planner").and_then(Value::as_array).map(|a| a.iter().map(|v| format!("```json\n{v}\n```")).collect()).unwrap_or_default();
    let workers: BTreeMap<String, Vec<Value>> = script.get("workers").and_then(Value::as_object).map(|o| o.iter().map(|(k, v)| (k.clone(), v.as_array().cloned().unwrap_or_default())).collect()).unwrap_or_default();
    let mut pn = 0usize;
    let mut wn: BTreeMap<String, usize> = BTreeMap::new();
    let id = "selftest".to_owned();
    let out = base.join(&id);
    let streams = out.join("streams");
    let answer = |who: Who, label: &str, _prompt: &str| -> Out {
        match who {
            Who::Loader => said("loaded"),
            Who::Lens => said("```json\n{\"findings\": []}\n```"),
            Who::Planner => {
                let a = planner.get(pn).cloned().unwrap_or_else(|| "```json\n{\"decisions\": [{\"finding\": \"\", \"answer\": \"no change\"}]}\n```".to_owned());
                pn = pn.saturating_add(1);
                said(&a)
            }
            Who::Worker | Who::Specialist => {
                let Some((key, list)) = workers.iter().find(|(k, _)| label.starts_with(&format!("{}-", safe(k)))) else { return said("no place") };
                let c = wn.entry(key.clone()).or_insert(0);
                let a = list.get(*c).or_else(|| list.last()).cloned().unwrap_or(Value::Null);
                *c = c.saturating_add(1);
                if a.get("stall").is_some() {
                    return Out { stopped: Some("watchdog".to_owned()), ..Out::default() };
                }
                // A scripted read: one Read call in the session's stream, as the CLI writes it.
                let reads: Vec<String> = a.get("reads").and_then(Value::as_array).map(|r| r.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default();
                let lines: String = reads
                    .iter()
                    .map(|f| {
                        let call = match f.strip_prefix("grep ") {
                            Some(dir) => json!({"type": "tool_use", "name": "Grep", "input": {"path": dir, "pattern": "jobCost"}}),
                            None => json!({"type": "tool_use", "name": "Read", "input": {"file_path": f}}),
                        };
                        format!("0\t{}\n", json!({"type": "assistant", "message": {"content": [call]}}))
                    })
                    .collect();
                if !lines.is_empty() && write(&streams.join(format!("{label}.stream")), &lines).is_err() {
                    return said("the self-test could not write a stream");
                }
                said(&format!("```json\n{a}\n```"))
            }
        }
    };
    let mut fake = Fake { answer, sent: Vec::new() };
    let row = one_run(cfg, &go, &job, &mut fake, &id, &out)?;
    write_json(&out.join("row.json"), &row)?;
    let mut t = Tally { lines: Vec::new(), ok: true };
    let sent = &fake.sent;
    for c in script.get("expect").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
        let what = c.get("what").and_then(Value::as_str).unwrap_or_default();
        let ok = if let Some(p) = c.get("pointer").and_then(Value::as_str) {
            let got = row.pointer(p).cloned().unwrap_or(Value::Null);
            match (c.get("equals"), c.get("at_least").and_then(Value::as_u64)) {
                (Some(e), _) => got == *e,
                (None, Some(n)) => got.as_u64().is_some_and(|g| g >= n) || got.as_array().is_some_and(|a| u64::try_from(a.len()).unwrap_or(0) >= n),
                _ => !got.is_null(),
            }
        } else if let Some(s) = c.get("sent_contains").and_then(Value::as_str) {
            let who = c.get("to").and_then(Value::as_str).unwrap_or_default();
            sent.iter().any(|(w, _, m)| w.name() == who && m.contains(s))
        } else {
            false
        };
        t.note(ok, what);
    }
    t.note(row.get("fixed_unchanged").and_then(Value::as_bool) == Some(true), "the fixed folder is unchanged");
    let text = format!(
        "# Step 3 self-test (3-S5)\n\n{}. Fake sessions from `step3/selftest-script.json`, real checks on job {jid}, no model call. End: `{}`.\n\n{}\n",
        if t.ok { "Passed" } else { "FAILED" },
        row.get("end").and_then(Value::as_str).unwrap_or_default(),
        t.lines.join("\n")
    );
    write(&cfg.out("selftest.md"), &text)?;
    if t.ok { Ok(text) } else { Err(text) }
}

/// `kit2 step3 --config <step3/config.json> <prepare|selftest|calibrate|schedule|run|status>`.
/// One step-3 command that works in the scratch folder at a time: the sorter's check copy, its Go cache and the diff
/// files there are shared, and two commands at once spoil each other's checks (seen 4 Dec: the self-test stopped the
/// first calibration). Held while the command runs; a lock whose process is gone is taken over.
struct Lock(PathBuf);

impl Lock {
    fn take(cfg: &Config) -> Res<Self> {
        let p = cfg.w("step3.lock");
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        if let Ok(held) = read(&p) {
            let pid = held.trim();
            if !pid.is_empty() && cmd("kill", &["-0", pid], None).is_ok() {
                return Err(format!("another step-3 command (process {pid}) is working in {}; one at a time", p.display()));
            }
        }
        write(&p, &std::process::id().to_string())?;
        Ok(Self(p))
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        if std::fs::remove_file(&self.0).is_err() {}
    }
}

pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    let cmd_name = args.iter().map(String::as_str).find(|a| ["prepare", "selftest", "calibrate", "schedule", "run", "status"].contains(a));
    let _lock = if matches!(cmd_name, Some("prepare" | "selftest" | "calibrate" | "run")) { Some(Lock::take(&cfg)?) } else { None };
    match cmd_name {
        Some("prepare") => prepare(&cfg),
        Some("selftest") => selftest(&cfg),
        Some("calibrate") => calibrate(&cfg),
        Some("schedule") => schedule(&cfg),
        Some("run") => run(&cfg),
        Some("status") => status(&cfg),
        _ => Err("usage: kit2 step3 --config <step3/config.json> <prepare|selftest|calibrate|schedule|run|status>".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_change_stays_inside_and_a_header_change_escapes() -> Result<(), String> {
        let go = Go::new()?;
        let a = "package p\n\nfunc F(x int) int {\n\treturn x\n}\n";
        assert!(escapes(&go, "p/a.go", a, &a.replace("return x", "return x + 1")).is_empty());
        let e = escapes(&go, "p/a.go", a, &a.replace("F(x int)", "F(x, y int)"));
        assert_eq!(e, vec!["changes the header of `func F`".to_owned()]);
        assert_eq!(escapes(&go, "p/a.go", a, &format!("{a}\nfunc G() {{}}\n")), vec!["adds `func G`".to_owned()]);
        assert_eq!(escapes(&go, "m/1.sql", "a", "b").len(), 1);
        Ok(())
    }

    #[test]
    fn the_import_fix_drops_an_unused_import_and_adds_a_missing_one() -> Result<(), String> {
        let fixer = format!("{}/go/bin/gopls", std::env::var("HOME").unwrap_or_default());
        if !Path::new(&fixer).is_file() {
            return Ok(()); // shortcut: skipped where gopls is not installed; the self-test then shows the build failing
        }
        let d = std::env::temp_dir().join(format!("kit2-import-fix-{}", std::process::id()));
        remove(&d)?;
        write(&d.join("go.mod"), "module example.com/t\n\ngo 1.24\n")?;
        let f = d.join("a.go");
        write(&f, "package t\n\nimport (\n\t\"fmt\"\n\t\"strings\"\n)\n\nfunc F() string { return strings.TrimSpace(\" x \") + filepath.Base(\"/a\") }\n")?;
        assert!(fix_imports(&fixer, &d, &f, &d.join("cache")));
        let after = read(&f)?;
        remove(&d)?;
        assert!(!after.contains("\"fmt\"") && after.contains("\"path/filepath\"") && after.contains("\"strings\""), "{after}");
        Ok(())
    }

    #[test]
    fn a_check_that_ran_out_of_time_is_told_apart_from_a_failure() {
        let st = |name: &str, ok: bool, brief: &str| Step { name: name.to_owned(), ms: 1, ok, tail: String::new(), brief: brief.to_owned() };
        let run = |steps: Vec<Step>| Run { clone_ms: 0, passed: steps.iter().all(|s| s.ok), steps, t0: 0, t1: 1 };
        let slow = run(vec![st("syntax", true, ""), st("build and types (m)", false, "the run's time limit was reached during this check")]);
        assert_eq!(timed_out(&slow), Some("build and types (m)"));
        assert_eq!(timed_out(&run(vec![st("build and types (m)", false, "m.go:3: undefined: X")])), None);
        assert_eq!(timed_out(&run(vec![st("syntax", true, "")])), None);
    }

    #[test]
    fn a_module_without_a_baseline_gets_one_from_the_fixed_folder() -> Result<(), String> {
        let t = std::env::temp_dir().join(format!("kit2-late-baseline-{}", std::process::id()));
        remove(&t)?;
        write(&t.join("fixed/m/go.mod"), "module example.com/m\n\ngo 1.24\n")?;
        write(&t.join("fixed/m/a_test.go"), "package m\n\nimport \"testing\"\n\nfunc TestAlreadyBroken(t *testing.T) { t.Fatal(\"broken at the parent\") }\n\nfunc TestFine(t *testing.T) {}\n")?;
        let cfg = Config { v: json!({}), step1: t.join("out"), repo: t.clone(), commit: String::new(), krate: String::new(), work: t.join("work") };
        let job = Job3 { id: "kx".into(), commit: String::new(), parent: String::new(), fixed: t.join("fixed"), fixed_hash: String::new(), request: String::new(), map: String::new(), modules: Vec::new(), conventions: Vec::new(), gocache: t.join("none"), baseline: BTreeMap::new() };
        let f = baseline_for(&cfg, &job, "m")?;
        assert_eq!(f.into_iter().collect::<Vec<_>>(), vec!["package example.com/m".to_owned(), "test TestAlreadyBroken".to_owned()]);
        assert!(t.join("out/jobs/kx/baseline-late-m.json").is_file());
        assert!(baseline_for(&cfg, &job, "absent")?.is_empty());
        remove(&t)?;
        Ok(())
    }

    #[test]
    fn reads_meet_files_and_searched_folders() {
        assert!(read_meets("p/a.go", "p/a.go"));
        assert!(read_meets("p (grep Price)", "p/a.go"));
        assert!(read_meets(". (glob *.go)", "p/a.go"));
        assert!(!read_meets("q (grep Price)", "p/a.go"));
        assert!(!read_meets("p/b.go", "p/a.go"));
    }

    #[test]
    fn test_failures_and_module_paths_are_read() {
        let out = "--- FAIL: TestA (0.00s)\nFAIL\tx/p\t0.1s\nok  \tx/q\t0.1s\nFAIL x/r [build failed]\n";
        let f: Vec<String> = failures(out).into_iter().collect();
        assert_eq!(f, vec!["package x/p".to_owned(), "package x/r".to_owned(), "test TestA".to_owned()]);
        assert_eq!(normal("services/a/../../pkg"), "pkg");
        assert_eq!(rel_to("m/src/p", "m"), "src/p");
        assert_eq!(rel_to("m", "m"), ".");
    }

    #[test]
    fn a_refused_change_names_the_items_outside_the_place() -> Result<(), String> {
        let go = Go::new()?;
        let d = std::env::temp_dir().join(format!("kit2-step3-out-{}", std::process::id()));
        std::fs::remove_dir_all(&d).unwrap_or_default();
        write(&d.join("p/a.go"), "package p\n\nfunc A() int {\n\treturn 1\n}\n\nfunc B() int {\n\treturn 2\n}\n")?;
        let spec = PlaceSpec { key: "p/a.go#A".into(), file: "p/a.go".into(), qual: "A".into(), box_id: "b1".into(), what: String::new(), after: Vec::new(), source: String::new() };
        let edits = vec![
            Edit { file: "p/a.go".into(), old: "return 1".into(), new: "return B() + h()".into() },
            Edit { file: "p/a.go".into(), old: "return 2".into(), new: "return 3".into() },
            Edit { file: "p/a.go".into(), old: "func B() int {".into(), new: "func h() int { return 0 }\n\nfunc B() int {".into() },
        ];
        let f = outside_items(&go, &d, &spec, &edits);
        let got: Vec<(String, bool)> = f.iter().map(|x| (x.qual.clone(), x.header)).collect();
        assert_eq!(got, vec![("B".to_owned(), false), ("h".to_owned(), true)]);
        let s = PlaceSpec { key: "m/1.sql".into(), file: "m/1.sql".into(), qual: String::new(), ..spec };
        let p = apply_text(&d, &s, &[Edit { file: "m/1.sql".into(), old: String::new(), new: "SELECT 1;\n".into() }])?;
        assert_eq!(p.texts.get("m/1.sql").map(String::as_str), Some("SELECT 1;\n"));
        Ok(())
    }
}
