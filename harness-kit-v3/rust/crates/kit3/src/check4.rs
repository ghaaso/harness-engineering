//! Test step 4's checks (4-S4), run by programs, each piece of check work in its own folder so that checks run side by
//! side (4-check-pool): the sorter (part 7, in section 4.7's order: syntax; format and automatic fixes; build or types
//! of the touched unit; the tests tied to the place; the seam's check from the joins), gate 2 (part 8: the same checks
//! sized to what a batch can reach), the whole check (part 9, on a snapshot of the line, with the baseline set aside),
//! and tracing a failure to the items it points at. Go by its own tools; Python by `4-py-checks`.

use crate::check::{Run, Step, clone_dir, remove};
use crate::config::Config;
use crate::dispatch4::{Halt, STOPPED};
use crate::gosort::{self, safe};
use crate::job4::{Lang, Spec, module_name, mypy_errors, py_outcomes};
use crate::lang4::Code;
use crate::py;
use crate::step3::{self, failures};
use crate::util::{Res, cmd, iso, last_lines, now, read, read_json, write, write_json};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

/// The limit of one program check (`3-check-limit`, carried over): a step that reaches it says nothing about the code.
pub(crate) const CHECK_LIMIT_MS: u64 = 3_600_000;

/// What a step's brief says when its time limit ended it.
const TIMED_OUT: &str = "the run's time limit was reached during this check";

/// A join's header as applied (the seam's check compares it with the code).
#[derive(Debug, Clone)]
pub(crate) struct Seam {
    /// File from the repository root.
    pub(crate) file: String,
    /// `word qual`.
    pub(crate) key: String,
    /// The header as the join fixed it.
    pub(crate) header: String,
}

/// What a check made of a state of the files.
#[derive(Debug, Clone)]
pub(crate) struct Checked {
    /// The steps, in order, to the first failure.
    pub(crate) run: Run,
    /// The texts given, after the automatic fixes (what lands when it passes).
    pub(crate) texts: BTreeMap<String, String>,
    /// Files the automatic fixes changed.
    pub(crate) fixed: Vec<String>,
    /// The failing step's whole output (for tracing).
    pub(crate) output: String,
    /// The step that ended by its time limit, if one did (the run stops with the reason; no worker is told).
    pub(crate) timed_out: Option<String>,
    /// The dispatcher stopped it.
    pub(crate) stopped: bool,
    /// Failures set aside because they failed at the parent too (part 9).
    pub(crate) set_aside: Vec<String>,
}

impl Checked {
    /// The record kept per check.
    pub(crate) fn json(&self) -> Value {
        let mut v = self.run.json();
        if let Some(o) = v.as_object_mut() {
            o.insert("fixed".to_owned(), json!(self.fixed));
            o.insert("timed_out".to_owned(), json!(self.timed_out));
            o.insert("stopped".to_owned(), json!(self.stopped));
            o.insert("set_aside".to_owned(), json!(self.set_aside));
        }
        v
    }
}

/// One piece of check work's folder: the copy, its Go build cache, its output file.
pub(crate) struct Folder {
    root: PathBuf,
    /// The check copy.
    pub(crate) check: PathBuf,
    cache: PathBuf,
    out: PathBuf,
}

impl Folder {
    /// The copy made again from `base`, and the build cache from the job's; the milliseconds it took.
    fn fresh(&self, base: &Path, gocache: &Path) -> Res<u64> {
        let t = now();
        remove(&self.root)?;
        std::fs::create_dir_all(&self.root).map_err(|e| format!("{}: {e}", self.root.display()))?;
        clone_dir(base, &self.check)?;
        cmd("chmod", &["-R", "u+w", &self.check.to_string_lossy()], None)?;
        if gocache.exists() {
            clone_dir(gocache, &self.cache)?;
        }
        Ok(now().saturating_sub(t))
    }

    /// Removes the folder once its check is read.
    pub(crate) fn clear(&self) -> Res<()> {
        remove(&self.root)
    }
}

/// The checks of one job, shared by every check thread of a run.
pub(crate) struct Ctx {
    /// The job as the config states it.
    pub(crate) spec: Spec,
    /// The job's language reader.
    pub(crate) code: Code,
    /// The fixed folder (the parent's tree, read-only).
    pub(crate) fixed: PathBuf,
    pub(crate) gocache: PathBuf,
    /// Go: the modules the reference touched (one name each, `job4::module_name`).
    pub(crate) modules: Vec<String>,
    /// Go: failures at the parent per module; Python: `tests`, `types`, `format`.
    baseline: Mutex<BTreeMap<String, BTreeSet<String>>>,
    /// Where late baselines are kept beside the job's (`step4/jobs/<id>`).
    job_dir: PathBuf,
    /// Where check folders go.
    scratch: PathBuf,
    /// Go's import fixer (`3-import-fix`, carried over as `4-import-fix`).
    pub(crate) import_fix: Option<String>,
}

/// A list of strings from a json array.
fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default()
}

impl Ctx {
    /// The job's checks, from `step4/jobs/<id>/job.json`; check folders go under `scratch`.
    pub(crate) fn load(cfg: &Config, spec: Spec, scratch: &Path) -> Res<Self> {
        let job_dir = cfg.out(&format!("jobs/{}", spec.id));
        let j = read_json(&job_dir.join("job.json"))?;
        let path = |k: &str| j.get(k).and_then(Value::as_str).map(PathBuf::from).ok_or_else(|| format!("{}: job.json has no `{k}`", spec.id));
        let mut modules: Vec<String> = Vec::new();
        for m in strings(j.get("modules")).into_iter().map(module_name) {
            if !modules.contains(&m) {
                modules.push(m);
            }
        }
        let mut baseline: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (k, v) in j.get("baseline").and_then(Value::as_object).into_iter().flatten() {
            baseline.entry(module_name(k.clone())).or_default().extend(strings(v.get("failures")));
        }
        Ok(Self {
            code: Code::new(spec.lang)?,
            fixed: path("fixed")?,
            gocache: path("gocache")?,
            modules,
            baseline: Mutex::new(baseline),
            job_dir,
            scratch: scratch.to_path_buf(),
            import_fix: cfg.s("import_fix").ok(),
            spec,
        })
    }

    /// A job's checks made by hand (the pipeline's self-test, on a made-up module).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(spec: Spec, fixed: PathBuf, gocache: PathBuf, modules: Vec<String>, job_dir: PathBuf, scratch: &Path, import_fix: Option<String>) -> Res<Self> {
        Ok(Self { code: Code::new(spec.lang)?, fixed, gocache, modules, baseline: Mutex::new(BTreeMap::new()), job_dir, scratch: scratch.to_path_buf(), import_fix, spec })
    }

    /// The acceptance checks (4-acceptance) on `texts` over a copy of `base`: the test files written in, then Go's
    /// `go test -run` of their functions per package, or pytest on the files. Passed when every named test passed.
    pub(crate) fn accept(&self, f: &Folder, base: &Path, texts: &BTreeMap<String, String>, tests: &[(String, String, Vec<String>)], halt: &Halt) -> Res<Checked> {
        let t0 = now();
        let deadline = t0.saturating_add(CHECK_LIMIT_MS);
        let clone_ms = f.fresh(base, &self.gocache)?;
        for (rel, text) in texts.iter().chain(tests.iter().map(|(a, b, _)| (a, b))) {
            write(&f.check.join(rel), text)?;
        }
        let e = self.env(f);
        let mut c = Checked { run: Run { clone_ms, steps: Vec::new(), passed: false, t0, t1: t0 }, texts: texts.clone(), fixed: Vec::new(), output: String::new(), timed_out: None, stopped: false, set_aside: Vec::new() };
        match self.spec.lang {
            Lang::Go => {
                let mut by: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
                for (file, _, names) in tests {
                    if let Some((m, p)) = Self::go_pkg(&f.check, &Code::area_of(file)) {
                        by.entry((m, p)).or_default().extend(names.iter().cloned());
                    }
                }
                for ((m, p), names) in by {
                    let argv = [vec!["go".to_owned(), "test".to_owned(), "-count=1".to_owned(), "-run".to_owned(), format!("^({})$", names.join("|"))], self.spec.test_flags.clone(), vec![p]].concat();
                    if !self.step(&mut c, &format!("acceptance ({})", show(&m)), &argv, &f.check.join(&m), &e, deadline, f, halt)? {
                        return Ok(done(c));
                    }
                }
            }
            Lang::Python => {
                let files: Vec<String> = tests.iter().map(|t| t.0.clone()).collect();
                self.step(&mut c, "acceptance", &self.spec.pytest(&files), &f.check, &e, deadline, f, halt)?;
            }
        }
        Ok(done(c))
    }

    /// Go: the late baselines of every module of the fixed folder, made ahead (part 9: "a baseline run is started
    /// ahead, during planning"). Gives the modules made.
    pub(crate) fn baselines_ahead(&self, halt: &Halt) -> Res<Vec<String>> {
        if self.spec.lang != Lang::Go {
            return Ok(Vec::new());
        }
        let mut made = Vec::new();
        for a in self.code.areas(&self.fixed) {
            let Some((m, _)) = Self::go_pkg(&self.fixed, &a) else { continue };
            if made.contains(&m) || halt.is_set() {
                continue;
            }
            self.go_baseline(&m, halt)?;
            made.push(m);
        }
        Ok(made)
    }

    /// The folder of the check work `id`.
    pub(crate) fn folder(&self, id: &str) -> Folder {
        let root = self.scratch.join(safe(id));
        Folder { check: root.join("check"), cache: root.join("cache"), out: root.join("out.txt"), root }
    }

    fn env(&self, f: &Folder) -> Vec<(String, String)> {
        self.spec.env(&f.cache)
    }

    /// The failures set aside under `key` (a Go module; Python `tests`, `types`, `format`).
    fn known(&self, key: &str) -> BTreeSet<String> {
        self.baseline.lock().map(|b| b.get(key).cloned().unwrap_or_default()).unwrap_or_default()
    }

    /// Go: the test failures at the parent in module `m` (part 9). `prepare` made them for the modules the reference
    /// touched; another module gets them the first time a check reaches it, from the fixed folder (`3-late-baseline`,
    /// carried over), kept beside the others.
    fn go_baseline(&self, m: &str, halt: &Halt) -> Res<BTreeSet<String>> {
        let Ok(mut b) = self.baseline.lock() else { return Err("the baseline's lock is poisoned".to_owned()) };
        if let Some(x) = b.get(m) {
            return Ok(x.clone());
        }
        let kept = self.job_dir.join(format!("baseline-late-{}.json", if m.is_empty() { "root".to_owned() } else { safe(m) }));
        let list = |v: &Value| -> BTreeSet<String> { strings(v.get("failures")).into_iter().collect() };
        if let Ok(v) = read_json(&kept) {
            let x = list(&v);
            b.insert(m.to_owned(), x.clone());
            return Ok(x);
        }
        if !self.fixed.join(m).join("go.mod").is_file() {
            return Ok(BTreeSet::new());
        }
        let f = self.folder(&format!("baseline-{}", if m.is_empty() { "root" } else { m }));
        f.fresh(&self.fixed, &self.gocache)?;
        let s = run_step("tests", &self.spec.go_test(false, &["./...".to_owned()]), &f.check.join(m), &self.env(&f), now().saturating_add(CHECK_LIMIT_MS), &f.out, halt)?;
        let text = read(&f.out).unwrap_or_default();
        f.clear()?;
        if s.brief == STOPPED || s.brief == TIMED_OUT {
            return Err(format!("the late baseline of module `{m}` did not finish: {}", s.brief));
        }
        write(&self.job_dir.join(format!("baseline-late-test-{}.txt", if m.is_empty() { "root".to_owned() } else { safe(m) })), &text)?;
        let fails = if s.ok { BTreeSet::new() } else { failures(&text) };
        let v = json!({"module": m, "made": iso(now()), "why": "a check reached a module the reference commit did not touch", "tests_passed": s.ok, "test_ms": s.ms, "failures": fails});
        write_json(&kept, &v)?;
        let x = list(&v);
        b.insert(m.to_owned(), x.clone());
        Ok(x)
    }

    /// Go: whether module `m` builds and types at the parent (the fixed folder), made once per job and kept beside the
    /// late baselines (kit3's `3-module-aside`).
    fn go_builds_at_parent(&self, m: &str, halt: &Halt) -> Res<bool> {
        let name = if m.is_empty() { "root".to_owned() } else { safe(m) };
        let kept = self.job_dir.join(format!("builds-at-parent-{name}.json"));
        if let Ok(v) = read_json(&kept) {
            return Ok(v.get("builds").and_then(Value::as_bool).unwrap_or(true));
        }
        let f = self.folder(&format!("parent-build-{name}"));
        f.fresh(&self.fixed, &self.gocache)?;
        let s = run_step("build and types", &self.spec.vet(), &f.check.join(m), &self.env(&f), now().saturating_add(CHECK_LIMIT_MS), &f.out, halt)?;
        let text = read(&f.out).unwrap_or_default();
        f.clear()?;
        if s.brief == STOPPED || s.brief == TIMED_OUT {
            return Err(format!("the parent's build of module `{m}` did not finish: {}", s.brief));
        }
        write_json(&kept, &json!({"module": m, "made": iso(now()), "builds": s.ok, "tail": crate::util::last_lines(&text, 20)}))?;
        Ok(s.ok)
    }

    /// Go: the module of an area (`""` for the top folder) and the package's path in it (`.`, `./x`).
    fn go_pkg(root: &Path, area: &str) -> Option<(String, String)> {
        let m = step3::module_of(root, area).map(module_name)?;
        let a = if area == "." { "" } else { area };
        let rel = if m.is_empty() { a } else { a.strip_prefix(m.as_str()).unwrap_or(a).trim_start_matches('/') };
        Some((m, if rel.is_empty() { ".".to_owned() } else { format!("./{rel}") }))
    }

    /// The names of items `texts` adds, changes or removes against `root` (the names whose tests are tied to them).
    fn changed_names(&self, root: &Path, texts: &BTreeMap<String, String>) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for (f, after) in texts.iter().filter(|(f, _)| self.code.is_code(f)) {
            let before = read(&root.join(f)).unwrap_or_default();
            let text_of = |src: &str| -> BTreeMap<String, String> { self.code.items(src).into_iter().map(|i| (self.code.key(&i), i.text(src).to_owned())).collect() };
            let (b, a) = (text_of(&before), text_of(after));
            for i in self.code.items(after).into_iter().chain(self.code.items(&before)) {
                let k = self.code.key(&i);
                if b.get(&k) != a.get(&k) {
                    out.insert(i.name);
                }
            }
        }
        out
    }

    /// Python: the test files in `root` tied to `names` (they use one; section 4's map: "which tests touch it"), the
    /// test files in `areas`, and the test files `texts` changes.
    fn py_tests(&self, root: &Path, names: &BTreeSet<String>, areas: &[String], texts: &BTreeMap<String, String>) -> Vec<String> {
        let mut out: BTreeSet<String> = texts.keys().filter(|f| py::is_test(f) && root.join(f).is_file()).cloned().collect();
        for a in self.code.areas(root) {
            for f in self.code.files(root, &a).into_iter().filter(|f| py::is_test(f)) {
                let src = read(&root.join(&f)).unwrap_or_default();
                if areas.contains(&a) || names.iter().any(|n| self.code.uses(&src, n)) {
                    out.insert(f);
                }
            }
        }
        out.into_iter().collect()
    }

    /// The sorter (part 7) or gate 2 (part 8) on `texts` written over a copy of `base`: syntax; format and automatic
    /// fixes (Go also its import fix); build or types; the tests tied to the change; the seam's check. The touched
    /// unit is the areas of the code files in `texts`, plus `reach` (gate 2: the areas that use an escaping change).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn checks(&self, f: &Folder, base: &Path, texts: &BTreeMap<String, String>, gone: &[String], reach: &[String], seams: &[Seam], halt: &Halt) -> Res<Checked> {
        let t0 = now();
        let deadline = t0.saturating_add(CHECK_LIMIT_MS);
        let names = self.changed_names(base, texts);
        let clone_ms = f.fresh(base, &self.gocache)?;
        for (rel, text) in texts {
            write(&f.check.join(rel), text)?;
        }
        for rel in gone {
            if f.check.join(rel).is_file() {
                std::fs::remove_file(f.check.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
            }
        }
        let e = self.env(f);
        let code: Vec<String> = texts.keys().filter(|r| self.code.is_code(r)).cloned().collect();
        let mut c = Checked { run: Run { clone_ms, steps: Vec::new(), passed: false, t0, t1: t0 }, texts: texts.clone(), fixed: Vec::new(), output: String::new(), timed_out: None, stopped: false, set_aside: Vec::new() };
        if !code.is_empty() {
            let syntax = self.syntax(&code);
            if !self.step(&mut c, "syntax", &syntax, &f.check, &e, deadline, f, halt)? {
                return Ok(done(c));
            }
            let fmt: Option<Vec<String>> = match self.spec.lang {
                Lang::Go => Some([vec!["gofmt".to_owned(), "-w".to_owned()], code.clone()].concat()),
                Lang::Python => (!self.spec.format.is_empty()).then(|| [self.spec.format.clone(), code.clone()].concat()),
            };
            if let Some(argv) = fmt
                && !self.step(&mut c, "format and automatic fixes", &argv, &f.check, &e, deadline, f, halt)?
            {
                return Ok(done(c));
            }
            if let (Lang::Go, Some(fixer)) = (self.spec.lang, &self.import_fix) {
                for rel in &code {
                    let Some((m, _)) = Self::go_pkg(&f.check, &Code::area_of(rel)) else { continue };
                    let argv = vec![fixer.clone(), "imports".to_owned(), "-w".to_owned(), f.check.join(rel).to_string_lossy().into_owned()];
                    // A fixer that cannot run is no check: the build after it says what is wrong.
                    self.step(&mut c, "automatic fixes (imports)", &argv, &f.check.join(&m), &e, deadline, f, halt)?;
                    if let Some(s) = c.run.steps.last_mut() {
                        s.ok = true;
                    }
                    if c.stopped || c.timed_out.is_some() {
                        return Ok(done(c));
                    }
                }
            }
            for rel in &code {
                let after = read(&f.check.join(rel)).unwrap_or_default();
                if texts.get(rel) != Some(&after) {
                    c.fixed.push(rel.clone());
                    c.texts.insert(rel.clone(), after);
                }
            }
        }
        let mut areas: Vec<String> = code.iter().map(|r| Code::area_of(r)).collect();
        areas.extend(reach.iter().cloned());
        areas.sort();
        areas.dedup();
        match self.spec.lang {
            Lang::Go => {
                let mut by_module: BTreeMap<String, Vec<String>> = BTreeMap::new();
                for a in areas.iter().filter(|a| !self.code.files(&f.check, a).is_empty()) {
                    if let Some((m, p)) = Self::go_pkg(&f.check, a) {
                        by_module.entry(m).or_default().push(p);
                    }
                }
                for (m, pkgs) in &by_module {
                    let argv = [vec!["go".to_owned(), "vet".to_owned()], self.spec.vet_flags.clone(), pkgs.clone()].concat();
                    if !self.step(&mut c, &format!("build and types ({})", show(m)), &argv, &f.check.join(m), &e, deadline, f, halt)? {
                        return Ok(done(c));
                    }
                }
                for (m, pkgs) in &by_module {
                    if !self.go_tests(&mut c, m, &self.spec.go_test(false, pkgs), f, &e, deadline, halt)? {
                        return Ok(done(c));
                    }
                }
            }
            Lang::Python => {
                if !self.spec.types.is_empty() && !self.py_types(&mut c, f, &e, deadline, halt)? {
                    return Ok(done(c));
                }
                let tests = self.py_tests(&f.check, &names, reach, texts);
                if !tests.is_empty() && !self.py_run_tests(&mut c, &tests, f, &e, deadline, halt)? {
                    return Ok(done(c));
                }
            }
        }
        c.run.steps.push(self.seam(&f.check, seams));
        Ok(done(c))
    }

    /// The whole check (part 9) on `snap`, a snapshot of the line, with the failures that existed at the parent set
    /// aside: Go: syntax and format on `changed`, then per module `go vet ./...` and `go test ./...`, over the modules
    /// the reference touched, the modules `changed` is in, and the modules that use them; Python: syntax and format
    /// (checked, not fixed) on `changed`, the types, every test.
    pub(crate) fn whole(&self, f: &Folder, snap: &Path, changed: &[String], halt: &Halt) -> Res<Checked> {
        let t0 = now();
        let deadline = t0.saturating_add(CHECK_LIMIT_MS);
        let clone_ms = f.fresh(snap, &self.gocache)?;
        let e = self.env(f);
        let mut c = Checked { run: Run { clone_ms, steps: Vec::new(), passed: false, t0, t1: t0 }, texts: BTreeMap::new(), fixed: Vec::new(), output: String::new(), timed_out: None, stopped: false, set_aside: Vec::new() };
        let code: Vec<String> = changed.iter().filter(|r| self.code.is_code(r) && f.check.join(r).is_file()).cloned().collect();
        if !code.is_empty() {
            if !self.step(&mut c, "syntax", &self.syntax(&code), &f.check, &e, deadline, f, halt)? {
                return Ok(done(c));
            }
            match self.spec.lang {
                Lang::Go => {
                    let script = "out=$(gofmt -l \"$@\") || exit 1; [ -z \"$out\" ] || { echo \"not gofmt-formatted:\"; echo \"$out\"; exit 1; }";
                    let argv = [vec!["sh".to_owned(), "-c".to_owned(), script.to_owned(), "format".to_owned()], code.clone()].concat();
                    if !self.step(&mut c, "format", &argv, &f.check, &e, deadline, f, halt)? {
                        return Ok(done(c));
                    }
                }
                Lang::Python if !self.spec.format.is_empty() => {
                    let argv = [self.spec.format.clone(), vec!["--check".to_owned()], code.clone()].concat();
                    let ok = self.step(&mut c, "format", &argv, &f.check, &e, deadline, f, halt)?;
                    let would = reformat_files(&c.output);
                    if !ok && !self.aside(&mut c, "format", would)? {
                        return Ok(done(c));
                    }
                }
                Lang::Python => {}
            }
        }
        match self.spec.lang {
            Lang::Go => {
                let mut mods: Vec<String> = self.modules.clone();
                for r in &code {
                    if let Some((m, _)) = Self::go_pkg(&f.check, &Code::area_of(r)) {
                        for x in step3::reached(&f.check, &m) {
                            if !mods.contains(&x) {
                                mods.push(x);
                            }
                        }
                    }
                }
                mods.retain(|m| f.check.join(m).join("go.mod").is_file());
                let mut aside: Vec<String> = Vec::new();
                for m in &mods {
                    if !self.step(&mut c, &format!("build and types ({})", show(m)), &self.spec.vet(), &f.check.join(m), &e, deadline, f, halt)? {
                        // A module the job does not own that does not build at the parent either (e1's `debug`: its
                        // dependencies are not in the offline cache) can tell nothing; it is set aside whole (part 9,
                        // kit3's `3-module-aside`).
                        if c.stopped || c.timed_out.is_some() || self.modules.contains(m) || self.go_builds_at_parent(m, halt)? {
                            return Ok(done(c));
                        }
                        if let Some(s) = c.run.steps.last_mut() {
                            s.ok = true;
                            s.tail = format!("set aside: module {} does not build at the parent either", show(m));
                        }
                        c.set_aside.push(format!("module {}", show(m)));
                        c.output.clear();
                        aside.push(m.clone());
                    }
                }
                mods.retain(|m| !aside.contains(m));
                for m in &mods {
                    if !self.go_tests(&mut c, m, &self.spec.go_test(false, &["./...".to_owned()]), f, &e, deadline, halt)? {
                        return Ok(done(c));
                    }
                }
            }
            Lang::Python => {
                if !self.spec.types.is_empty() && !self.py_types(&mut c, f, &e, deadline, halt)? {
                    return Ok(done(c));
                }
                if !self.py_run_tests(&mut c, &[], f, &e, deadline, halt)? {
                    return Ok(done(c));
                }
            }
        }
        Ok(done(c))
    }

    /// The syntax check over `files`, in the check copy.
    fn syntax(&self, files: &[String]) -> Vec<String> {
        match self.spec.lang {
            Lang::Go => [vec!["gofmt".to_owned(), "-e".to_owned(), "-l".to_owned()], files.to_vec()].concat(),
            Lang::Python => {
                let prog = "import ast, sys\nfor f in sys.argv[1:]:\n    ast.parse(open(f, encoding='utf-8').read(), f)\n";
                [vec![self.spec.python.clone(), "-c".to_owned(), prog.to_owned()], files.to_vec()].concat()
            }
        }
    }

    /// Runs one step into `c`; true when it passed. Its output is kept when it failed.
    #[allow(clippy::too_many_arguments)]
    fn step(&self, c: &mut Checked, name: &str, argv: &[String], cwd: &Path, env: &[(String, String)], deadline: u64, f: &Folder, halt: &Halt) -> Res<bool> {
        let mut s = run_step(name, argv, cwd, env, deadline, &f.out, halt)?;
        let text = read(&f.out).unwrap_or_default().replace(&format!("{}/", f.check.display()), "");
        if s.brief == STOPPED {
            c.stopped = true;
        } else if s.brief == TIMED_OUT {
            c.timed_out = Some(name.to_owned());
        } else if !s.ok {
            s.brief = match self.spec.lang {
                Lang::Go => gosort::gobrief(&text),
                Lang::Python => pybrief(&text),
            };
        }
        let ok = s.ok;
        c.run.steps.push(s);
        if !ok {
            c.output = text;
        }
        Ok(ok)
    }

    /// When every failure of the last step is in the baseline under `key`, the step passes with them set aside.
    fn aside(&self, c: &mut Checked, key: &str, now_failing: BTreeSet<String>) -> Res<bool> {
        if c.stopped || c.timed_out.is_some() || now_failing.is_empty() {
            return Ok(false);
        }
        let known = if self.spec.lang == Lang::Go { self.go_baseline(key, &Halt::default())? } else { self.known(key) };
        if !now_failing.is_subset(&known) {
            return Ok(false);
        }
        if let Some(s) = c.run.steps.last_mut() {
            s.ok = true;
            s.tail = format!("set aside (they failed at the parent too): {}", now_failing.iter().cloned().collect::<Vec<_>>().join(", "));
        }
        c.set_aside.extend(now_failing);
        c.output.clear();
        Ok(true)
    }

    /// Go tests in module `m`, the parent's failures set aside.
    #[allow(clippy::too_many_arguments)]
    fn go_tests(&self, c: &mut Checked, m: &str, argv: &[String], f: &Folder, e: &[(String, String)], deadline: u64, halt: &Halt) -> Res<bool> {
        if self.step(c, &format!("tests ({})", show(m)), argv, &f.check.join(m), e, deadline, f, halt)? {
            return Ok(true);
        }
        if c.stopped || c.timed_out.is_some() {
            return Ok(false);
        }
        let now_failing = failures(&c.output);
        let known = self.go_baseline(m, halt)?;
        if now_failing.is_empty() || !now_failing.is_subset(&known) {
            return Ok(false);
        }
        self.aside(c, m, now_failing)
    }

    /// Python types (the repository's checker with its own settings), the parent's errors set aside.
    fn py_types(&self, c: &mut Checked, f: &Folder, e: &[(String, String)], deadline: u64, halt: &Halt) -> Res<bool> {
        if self.step(c, "types", &self.spec.types, &f.check, e, deadline, f, halt)? {
            return Ok(true);
        }
        let errs = mypy_errors(&c.output);
        self.aside(c, "types", errs)
    }

    /// Python tests (`files`, or the repository's own test paths when empty), the parent's failures set aside.
    fn py_run_tests(&self, c: &mut Checked, files: &[String], f: &Folder, e: &[(String, String)], deadline: u64, halt: &Halt) -> Res<bool> {
        if self.step(c, "tests", &self.spec.pytest(files), &f.check, e, deadline, f, halt)? {
            return Ok(true);
        }
        let (o, unloaded) = py_outcomes(&c.output);
        let fails: BTreeSet<String> = o.into_iter().filter(|(_, x)| x == "fail").map(|(k, _)| k).chain(unloaded).collect();
        self.aside(c, "tests", fails)
    }

    /// The seam's check: every applied join's header is found in the code as the join fixed it.
    fn seam(&self, root: &Path, seams: &[Seam]) -> Step {
        let t = now();
        let mut bad = Vec::new();
        for s in seams {
            let src = read(&root.join(&s.file)).unwrap_or_default();
            match self.code.headers(&src).get(&s.key) {
                Some(h) if h.contains(&s.header) => {}
                Some(h) => bad.push(format!("the join `{}` in {} differs from the join as given:\n{}", s.key, s.file, h.join("\n"))),
                None => bad.push(format!("the join `{}` is no longer found in {}", s.key, s.file)),
            }
        }
        let ok = bad.is_empty();
        Step {
            name: "seam".to_owned(),
            ms: now().saturating_sub(t),
            ok,
            tail: bad.join("\n"),
            brief: if ok { String::new() } else { format!("{}\nA join is fixed; only a planner changes it.", bad.join("\n")) },
        }
    }

    /// The items a failing check's output points at in `root`, each once: (file, word, qual). Go paths are tried as
    /// given and under each module; Python's as given and in tracebacks (`File "x.py", line n`).
    pub(crate) fn trace(&self, root: &Path, output: &str) -> Vec<(String, String, String)> {
        // shortcut: a Go test's bare file name (`x_test.go:12`) is found only when it resolves under a module; the
        // failing test's name is still in the output for the planner.
        let (Ok(a), Ok(b)) = (Regex::new(r"([A-Za-z0-9_./-]+\.(?:go|py)):(\d+)"), Regex::new(r#"File "([^"]+\.py)", line (\d+)"#)) else { return Vec::new() };
        let mut out: Vec<(String, String, String)> = Vec::new();
        let mods: Vec<String> = self.modules.iter().filter(|m| !m.is_empty()).cloned().collect();
        for c in a.captures_iter(output).chain(b.captures_iter(output)) {
            let (Some(path), Some(line)) = (c.get(1), c.get(2).and_then(|l| l.as_str().parse::<usize>().ok())) else { continue };
            let path = path.as_str().trim_start_matches("./");
            let Some(file) = std::iter::once(path.to_owned()).chain(mods.iter().map(|m| format!("{m}/{path}"))).find(|f| root.join(f).is_file()) else { continue };
            let src = read(&root.join(&file)).unwrap_or_default();
            if let Some(i) = self.code.items(&src).into_iter().rev().find(|i| (i.line..=i.last_line).contains(&line)) {
                let hit = (file, self.code.word(i.kind).to_owned(), self.code.qual(&i));
                if !out.contains(&hit) {
                    out.push(hit);
                }
            }
        }
        out
    }
}

/// A module's name in a step's name.
fn show(m: &str) -> &str {
    if m.is_empty() { "." } else { m }
}

/// The record closed: passed when every step did, and the end time.
fn done(mut c: Checked) -> Checked {
    c.run.passed = !c.run.steps.is_empty() && c.run.steps.iter().all(|s| s.ok) && !c.stopped && c.timed_out.is_none();
    c.run.t1 = now();
    c
}

/// The files `black --check` would reformat.
fn reformat_files(out: &str) -> BTreeSet<String> {
    out.lines().filter_map(|l| l.strip_prefix("would reformat ")).map(|f| f.trim().to_owned()).collect()
}

/// The few lines of a failed Python check a worker is sent: failed tests, assertion lines, errors with their
/// locations; otherwise the last lines.
fn pybrief(out: &str) -> String {
    let keep = |l: &str| {
        let t = l.trim_start();
        t.starts_with("FAILED") || t.starts_with("ERROR") || t.starts_with("E ") || t.contains("Error") || t.starts_with("would reformat") || t.contains(": error:") || t.starts_with("File \"")
    };
    let picked: Vec<&str> = out.lines().filter(|l| keep(l)).take(16).collect();
    if picked.is_empty() { last_lines(out, 10) } else { picked.join("\n") }
}

/// One command, output to `out`, its process group ended at `deadline` or when `halt` is set (`check::run_one` with the
/// dispatcher's stop flag).
fn run_step(name: &str, argv: &[String], cwd: &Path, env: &[(String, String)], deadline: u64, out: &Path, halt: &Halt) -> Res<Step> {
    let (prog, rest) = argv.split_first().ok_or_else(|| format!("check `{name}` has no command"))?;
    if let Some(d) = out.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let file = std::fs::File::create(out).map_err(|e| e.to_string())?;
    let err = file.try_clone().map_err(|e| e.to_string())?;
    let mut c = Command::new(prog);
    c.args(rest).current_dir(cwd).env_clear().envs(env.iter().map(|(k, v)| (k.as_str(), v.as_str()))).stdin(Stdio::null()).stdout(Stdio::from(file)).stderr(Stdio::from(err));
    kit_queue::sys::prepare(&mut c);
    let t = now();
    let mut child = c.spawn().map_err(|e| format!("check `{name}`: {e}"))?;
    let mut ended: Option<&str> = None;
    let status = loop {
        if let Some(s) = child.try_wait().map_err(|e| e.to_string())? {
            break Some(s);
        }
        if halt.is_set() || now() > deadline {
            kit_queue::sys::kill_tree(&mut child);
            child.wait().map(drop).unwrap_or_default();
            ended = Some(if halt.is_set() { STOPPED } else { TIMED_OUT });
            break None;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let text = read(out).unwrap_or_default();
    Ok(Step {
        name: name.to_owned(),
        ms: now().saturating_sub(t),
        ok: status.is_some_and(|s| s.success()),
        tail: last_lines(&text, 60),
        brief: ended.map_or_else(|| last_lines(&text, 10), str::to_owned),
    })
}

/// A short self-check of the Python checks on the c1 job's fixed folder: a clean change passes the sorter; a syntax
/// error, a type error and a failing tied test each fail at their own step; the whole check on the fixed folder passes
/// with the parent's failures set aside; a failure is traced to its item. Gives the lines and whether all held.
pub(crate) fn selftest_py(cfg: &Config, spec: Spec, scratch: &Path) -> Res<(Vec<String>, bool)> {
    let ctx = Ctx::load(cfg, spec, scratch)?;
    let halt = Halt::default();
    let mut lines = Vec::new();
    let mut all = true;
    let mut say = |ok: bool, what: String| {
        all = all && ok;
        lines.push(format!("- {} {what}", if ok { "held:" } else { "DID NOT HOLD:" }));
    };
    let file = "src/click/utils.py";
    let src = read(&ctx.fixed.join(file))?;
    let Some(item) = ctx.code.find(&src, "def", "format_filename") else { return Err(format!("{file}: no `format_filename`")) };
    let body = item.text(&src).to_owned();
    let with = |new: &str| -> BTreeMap<String, String> { BTreeMap::from([(file.to_owned(), gosort::splice(&src, item.start, item.end, new))]) };
    let header = ctx.code.header(&src, &item);
    let seam = Seam { file: file.to_owned(), key: "def format_filename".to_owned(), header: header.clone() };
    let f = ctx.folder("selftest-py");
    let ok = ctx.checks(&f, &ctx.fixed, &with(&body.replacen("    \"\"\"", "    # kit2 selftest: a comment changes no behaviour\n    \"\"\"", 1)), &[], &[], std::slice::from_ref(&seam), &halt)?;
    say(ok.run.passed && ok.run.steps.iter().any(|s| s.name == "tests"), format!("a comment-only change passes the sorter, its tied tests included ({} steps: {})", ok.run.steps.len(), ok.run.steps.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(", ")));
    let bad = ctx.checks(&f, &ctx.fixed, &with(&body.replacen("    \"\"\"", "    x = (\n    \"\"\"", 1)), &[], &[], &[], &halt)?;
    say(!bad.run.passed && bad.run.steps.last().is_some_and(|s| s.name == "syntax"), "a syntax error fails at `syntax`".to_owned());
    let typed = body.replacen("    \"\"\"", "    x: int = \"a\"\n    \"\"\"", 1);
    let ty = ctx.checks(&f, &ctx.fixed, &with(&typed), &[], &[], &[], &halt)?;
    say(!ty.run.passed && ty.run.steps.last().is_some_and(|s| s.name == "types"), format!("a type error fails at `types` (last step `{}`)", ty.run.steps.last().map_or("", |s| s.name.as_str())));
    let broken = format!("{header}\n    raise RuntimeError(\"kit2 selftest\")\n");
    let te = ctx.checks(&f, &ctx.fixed, &with(&broken), &[], &[], &[], &halt)?;
    let traced = ctx.trace(&ctx.fixed, &te.output);
    say(
        !te.run.passed && te.run.steps.last().is_some_and(|s| s.name == "tests"),
        format!("a broken body fails the tests tied to `format_filename` (last step `{}`), traced to {} items", te.run.steps.last().map_or("", |s| s.name.as_str()), traced.len()),
    );
    say(traced.iter().any(|(fl, _, q)| fl == file && q == "format_filename"), format!("the failure is traced to `def format_filename` (traced: {})", traced.iter().map(|t| format!("{} {}", t.1, t.2)).collect::<Vec<_>>().join(", ")));
    let changed_header = body.replacen("shorten: bool = False", "shorten: bool = False, kit2: int = 0", 1);
    let sm = ctx.checks(&f, &ctx.fixed, &with(&changed_header), &[], &[], std::slice::from_ref(&seam), &halt)?;
    say(!sm.run.passed && sm.run.steps.last().is_some_and(|s| s.name == "seam"), format!("a changed join header fails at `seam` (last step `{}`)", sm.run.steps.last().map_or("", |s| s.name.as_str())));
    let w = ctx.whole(&f, &ctx.fixed, &[file.to_owned()], &halt)?;
    say(w.run.passed && !w.set_aside.is_empty(), format!("the whole check on the fixed folder passes with the parent's failures set aside ({})", w.set_aside.join("; ")));
    f.clear()?;
    Ok((lines, all))
}

/// The Go self-check on a Go job's fixed folder: the whole check passes on the fixed folder, a broken body fails the
/// sorter at build and types, and the failure is traced to its function.
pub(crate) fn selftest_go(cfg: &Config, spec: Spec, scratch: &Path) -> Res<(Vec<String>, bool)> {
    let ctx = Ctx::load(cfg, spec, scratch)?;
    let halt = Halt::default();
    let mut lines = Vec::new();
    let mut all = true;
    let mut say = |ok: bool, what: String| {
        all = all && ok;
        lines.push(format!("- {} {what}", if ok { "held:" } else { "DID NOT HOLD:" }));
    };
    let m = ctx.modules.first().cloned().unwrap_or_default();
    let area = ctx.code.areas(&ctx.fixed).into_iter().find(|a| m.is_empty() || a.starts_with(&m)).ok_or("no Go area")?;
    let file = ctx.code.files(&ctx.fixed, &area).into_iter().find(|f| !f.ends_with("_test.go")).ok_or("no Go file")?;
    let src = read(&ctx.fixed.join(&file))?;
    let item = ctx.code.items(&src).into_iter().find(|i| ctx.code.word(i.kind) == "func" && i.text(&src).contains("{\n")).ok_or("no function")?;
    let Some(open) = src.get(item.start..item.end).and_then(|t| t.find("{\n")) else { return Err("no body".to_owned()) };
    let at = item.start.saturating_add(open).saturating_add(1);
    let broken = BTreeMap::from([(file.clone(), gosort::splice(&src, at, at, "\n\tvar kit2Unused int\n"))]);
    let f = ctx.folder("selftest-go");
    let c = ctx.checks(&f, &ctx.fixed, &broken, &[], &[], &[], &halt)?;
    let traced = ctx.trace(&ctx.fixed, &c.output);
    say(!c.run.passed && c.run.steps.last().is_some_and(|s| s.name.starts_with("build and types")), format!("an unused variable in `{}` fails the sorter at build and types (last step `{}`)", ctx.code.qual(&item), c.run.steps.last().map_or("", |s| s.name.as_str())));
    say(traced.iter().any(|(fl, _, q)| *fl == file && *q == ctx.code.qual(&item)), format!("the failure is traced to `func {}` ({} items)", ctx.code.qual(&item), traced.len()));
    let w = ctx.whole(&f, &ctx.fixed, &[file], &halt)?;
    say(w.run.passed, format!("the whole check on the fixed folder passes ({} steps; set aside: {})", w.run.steps.len(), if w.set_aside.is_empty() { "none".to_owned() } else { w.set_aside.join(", ") }));
    f.clear()?;
    Ok((lines, all))
}
