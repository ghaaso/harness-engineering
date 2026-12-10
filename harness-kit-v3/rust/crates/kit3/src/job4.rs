//! Test step 4's jobs (4-S1): `kit2 step4 --config step4/config.json prepare`. For each job of the config (4-OD1 to
//! 4-OD3), its repository only read: the fixed folder (the parent's tree, read-only; a `no_tests` job's without its test
//! files, 4-no-tests), the reference tree and diff, the request (the commit's message, word for word), the whole
//! check's baseline at the parent with its failures set aside (part 9), the held-out tests with their results at the
//! reference and at the parent (4-heldout, 4-heldout-count), the Go build cache, and the user's code (4-user-code).
//! Writes `step4/jobs/<id>/` and `step4/S1-jobs.md`; the folders are in `<work>/<id>/`.

use crate::check::{clone_dir, remove, run_one};
use crate::config::Config;
use crate::go::{self, Go};
use crate::py::{self, Py};
use crate::rs::Kind;
use crate::util::{Res, cmd, iso, now, read, tree_hash, write, write_json};
use crate::{git, gosort, step3};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The longest one prepare check may run (a baseline or a held-out run).
const PREPARE_LIMIT_MS: u64 = 3_600_000;

/// A job's language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// Go: `go vet`, `go test`.
    Go,
    /// Python: `pytest`.
    Python,
}

/// A job as the config states it (`jobs`).
#[derive(Debug, Clone)]
pub struct Spec {
    /// `f1`, ...
    pub id: String,
    /// The repository (only read).
    pub repo: PathBuf,
    /// The commit as written.
    pub commit: String,
    /// Its language.
    pub lang: Lang,
    /// `wide`, `chain` or `small` (4-OD3).
    pub kind: String,
    /// The folder every arm gets has no test files (4-no-tests).
    pub no_tests: bool,
    /// The job's own environment settings (4-env).
    pub env: Vec<(String, String)>,
    /// A folder put before `PATH` (4-env).
    pub path_prepend: Option<String>,
    /// Go: extra `go vet` flags (4-env).
    pub vet_flags: Vec<String>,
    /// Go: extra `go test` flags (4-env).
    pub test_flags: Vec<String>,
    /// Python: the interpreter with the job's test tools.
    pub python: String,
    /// Python: extra `pytest` arguments.
    pub test_args: Vec<String>,
    /// Python: the repository's formatter, as a command to which files are added (4-py-checks).
    pub format: Vec<String>,
    /// Python: the repository's type checker, run with the repository's settings (4-py-checks).
    pub types: Vec<String>,
}

/// A list of strings from a json array.
fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default()
}

/// Sets `k` in an environment list, replacing an earlier value.
fn set(e: &mut Vec<(String, String)>, k: &str, v: &str) {
    if let Some(x) = e.iter_mut().find(|(a, _)| a == k) {
        v.clone_into(&mut x.1);
    } else {
        e.push((k.to_owned(), v.to_owned()));
    }
}

/// `head`, then `flags`, then `tail`, as owned strings.
fn argv(head: &[&str], flags: &[String], tail: &[String]) -> Vec<String> {
    head.iter().map(|s| (*s).to_owned()).chain(flags.iter().cloned()).chain(tail.iter().cloned()).collect()
}

impl Spec {
    fn of(v: &Value) -> Res<Self> {
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
        let id = s("id").ok_or("a job without an id")?;
        let lang = match s("lang").as_deref() {
            Some("go") => Lang::Go,
            Some("python") => Lang::Python,
            other => return Err(format!("job {id}: unknown lang {other:?}")),
        };
        let python = s("python").unwrap_or_default();
        if lang == Lang::Python && python.is_empty() {
            return Err(format!("job {id}: a Python job names its `python`"));
        }
        Ok(Self {
            repo: PathBuf::from(s("repo").ok_or_else(|| format!("job {id}: no repo"))?),
            commit: s("commit").ok_or_else(|| format!("job {id}: no commit"))?,
            kind: s("kind").unwrap_or_default(),
            no_tests: v.get("no_tests").and_then(Value::as_bool) == Some(true),
            env: v.get("env").and_then(Value::as_object).map(|o| o.iter().filter_map(|(k, x)| x.as_str().map(|x| (k.clone(), x.to_owned()))).collect()).unwrap_or_default(),
            path_prepend: s("path_prepend"),
            vet_flags: strings(v.get("vet_flags")),
            test_flags: strings(v.get("test_flags")),
            test_args: strings(v.get("test_args")),
            format: strings(v.get("format")),
            types: strings(v.get("types")),
            python,
            lang,
            id,
        })
    }

    /// Every job of the config, in order.
    pub fn all(cfg: &Config) -> Res<Vec<Self>> {
        cfg.v.get("jobs").and_then(Value::as_array).ok_or("step4/config.json has no `jobs`")?.iter().map(Self::of).collect()
    }

    /// The environment of the job's checks and of every arm's sessions (4-env): for Go the check basics with build
    /// cache `cache` (nothing downloaded), for Python a few basics; then the job's own settings, and `path_prepend`
    /// before `PATH`.
    #[must_use]
    pub fn env(&self, cache: &Path) -> Vec<(String, String)> {
        let mut e: Vec<(String, String)> = match self.lang {
            Lang::Go => gosort::env(cache),
            Lang::Python => {
                ["HOME", "USER", "LOGNAME", "PATH", "TMPDIR", "LANG"].iter().filter_map(|k| std::env::var(k).ok().map(|v| ((*k).to_owned(), v))).collect()
            }
        };
        for (k, v) in &self.env {
            set(&mut e, k, v);
        }
        if let Some(p) = &self.path_prepend {
            let old = e.iter().find(|(k, _)| k == "PATH").map(|(_, v)| v.clone()).unwrap_or_default();
            set(&mut e, "PATH", &format!("{p}:{old}"));
        }
        e
    }

    /// `go vet` with the job's flags, over a module.
    #[must_use]
    pub fn vet(&self) -> Vec<String> {
        argv(&["go", "vet"], &self.vet_flags, &["./...".to_owned()])
    }

    /// `go test` with the job's flags over `pkgs`; `-json` when results are read per test.
    #[must_use]
    pub fn go_test(&self, json: bool, pkgs: &[String]) -> Vec<String> {
        let mut head = vec!["go", "test", "-count=1", "-timeout", "10m"];
        if json {
            head.push("-json");
        }
        argv(&head, &self.test_flags, pkgs)
    }

    /// `pytest` with the job's arguments and a line per test (`-rA`), over `files`, or the repository's own test
    /// paths when there are none.
    #[must_use]
    pub fn pytest(&self, files: &[String]) -> Vec<String> {
        let mut flags = self.test_args.clone();
        flags.push("-rA".to_owned());
        argv(&[self.python.as_str(), "-m", "pytest"], &flags, files)
    }
}

/// The errors a mypy output names, each as `file: message [code]`, without the line number, which moves when code
/// above it changes (4-py-checks).
#[must_use]
pub fn mypy_errors(out: &str) -> BTreeSet<String> {
    out.lines()
        .filter_map(|l| {
            let (place, msg) = l.split_once(": error: ")?;
            let file = place.split(':').next()?;
            Some(format!("{file}: {}", msg.trim()))
        })
        .collect()
}

/// A test file of the job's language.
#[must_use]
pub fn is_test_file(lang: Lang, f: &str) -> bool {
    match lang {
        Lang::Go => f.ends_with("_test.go"),
        Lang::Python => py::is_test(f),
    }
}

/// A file pytest collects tests from by default.
fn pytest_file(f: &str) -> bool {
    let b = f.rsplit('/').next().unwrap_or(f);
    b.ends_with(".py") && (b.starts_with("test_") || b.ends_with("_test.py"))
}

/// A function `go test` runs: `TestX`, `ExampleX`, `FuzzX` (after the prefix, not a lower-case letter).
fn go_test_name(n: &str) -> bool {
    ["Test", "Example", "Fuzz"].iter().any(|p| n.strip_prefix(p).is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_lowercase())))
}

/// A Go test function's key: `folder/Name` (`Name` at the repository root).
fn go_key(dir: &str, name: &str) -> String {
    if dir.is_empty() { name.to_owned() } else { format!("{dir}/{name}") }
}

/// The test functions of a test file, key → text. Go: `TestX`, `ExampleX`, `FuzzX` (key `folder/Name`); Python:
/// pytest's `test*` functions and `Test*` classes' `test*` methods (key `file::Class::name`, as pytest names them).
fn functions(go: &Go, py: &Py, lang: Lang, file: &str, src: &str) -> BTreeMap<String, String> {
    match lang {
        Lang::Go => go
            .items(src)
            .into_iter()
            .filter(|i| i.kind == Kind::Fn && i.owner.is_none() && go_test_name(&i.name))
            .map(|i| (go_key(&go::package_of(file), &i.name), i.text(src).to_owned()))
            .collect(),
        Lang::Python => py::test_functions(py, src).into_iter().map(|(q, t)| (format!("{file}::{}", q.replace('.', "::")), t)).collect(),
    }
}

/// The held-out tests of a job (4-heldout), kept in `<work>/<id>/heldout` as at the reference, never in an arm's
/// folder.
#[derive(Debug, Clone, Default)]
pub struct Held {
    /// The files, from the repository root.
    pub files: Vec<String>,
    /// Go: the folders whose test files are replaced by the reference's. Python: the test files run.
    pub run: Vec<String>,
    /// The test functions counted: added or changed by the reference commit (every one for a `no_tests` job).
    pub counted: Vec<String>,
}

/// Lines of `text`, owned.
fn lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_owned).collect()
}

/// The held-out set (4-heldout, 4-heldout-count). Test files the commit adds or changes (a `no_tests` job: every test
/// file at the commit). Go runs whole test packages, so every test file of their folders at the commit is held out
/// and replaces the folder's own; Python runs the files themselves.
fn held_set(go: &Go, py: &Py, spec: &Spec, commit: &str, parent: &str) -> Res<Held> {
    let r = &spec.repo;
    let at_commit = lines(&git::git(r, &["ls-tree", "-r", "--name-only", commit])?);
    let source = if spec.no_tests { at_commit.clone() } else { lines(&git::git(r, &["diff", "--name-only", "--diff-filter=AMR", parent, commit])?) };
    let tests: Vec<String> = source.into_iter().filter(|f| is_test_file(spec.lang, f)).collect();
    let mut h = Held::default();
    let count_in: Vec<String> = match spec.lang {
        Lang::Go => {
            let dirs: BTreeSet<String> = tests.iter().map(|f| go::package_of(f)).collect();
            h.files = at_commit.into_iter().filter(|f| f.ends_with("_test.go") && dirs.contains(&go::package_of(f))).collect();
            h.run = dirs.into_iter().collect();
            tests
        }
        Lang::Python => {
            h.run = tests.iter().filter(|f| pytest_file(f)).cloned().collect();
            h.files = tests;
            h.run.clone()
        }
    };
    for f in &count_in {
        let new = git::show(r, commit, f).unwrap_or_default();
        let old = if spec.no_tests { String::new() } else { git::show(r, parent, f).unwrap_or_default() };
        let before = functions(go, py, spec.lang, f, &old);
        h.counted.extend(functions(go, py, spec.lang, f, &new).into_iter().filter(|(k, t)| before.get(k) != Some(t)).map(|(k, _)| k));
    }
    h.counted.sort();
    h.counted.dedup();
    Ok(h)
}

/// Puts the held-out tests into `tree` (a writable copy) from `from`: Go: every test file of each held-out folder is
/// replaced by the reference's; Python: the held-out files are copied in.
pub fn put_heldout(lang: Lang, held: &Held, from: &Path, tree: &Path) -> Res<()> {
    if lang == Lang::Go {
        for d in &held.run {
            let Ok(rd) = std::fs::read_dir(tree.join(d)) else { continue };
            for e in rd.filter_map(Result::ok) {
                if e.file_name().to_string_lossy().ends_with("_test.go") && e.path().is_file() {
                    std::fs::remove_file(e.path()).map_err(|x| format!("{}: {x}", e.path().display()))?;
                }
            }
        }
    }
    for f in &held.files {
        let to = tree.join(f);
        if let Some(p) = to.parent() {
            std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
        }
        std::fs::copy(from.join(f), &to).map_err(|e| format!("{f}: {e}"))?;
    }
    Ok(())
}

/// What a held-out run found.
#[derive(Debug, Clone, Default)]
pub struct HeldRun {
    /// Per test function: `pass`, `fail` or `skip`.
    pub outcomes: BTreeMap<String, String>,
    /// Go folders or Python files that did not build or load.
    pub unbuilt: BTreeSet<String>,
    /// How long it took.
    pub ms: u64,
    /// The whole output.
    pub text: String,
}

impl HeldRun {
    /// The outcome of function `k`: its own; `no build` when its folder or file did not build; else `missing`.
    #[must_use]
    pub fn of(&self, lang: Lang, k: &str) -> String {
        if let Some(o) = self.outcomes.get(k) {
            return o.clone();
        }
        let home = match lang {
            Lang::Go => k.rsplit_once('/').map_or("", |(d, _)| d),
            Lang::Python => k.split("::").next().unwrap_or_default(),
        };
        if self.unbuilt.contains(home) { "no build".to_owned() } else { "missing".to_owned() }
    }
}

/// Keeps the worse outcome per function: fail over pass over skip.
fn merge(out: &mut BTreeMap<String, String>, k: String, o: &str) {
    let rank = |x: &str| match x {
        "fail" => 2u8,
        "pass" => 1,
        _ => 0,
    };
    let e = out.entry(k).or_insert_with(|| o.to_owned());
    if rank(o) > rank(e) {
        o.clone_into(e);
    }
}

/// Per test function its outcome in `go test -json` output (a `Test` without `/`, so subtests count in their
/// function), and the folders whose package reported at all (it built). `imports`: import path → folder.
pub(crate) fn go_outcomes(text: &str, imports: &BTreeMap<String, String>) -> (BTreeMap<String, String>, BTreeSet<String>) {
    let mut out = BTreeMap::new();
    let mut built = BTreeSet::new();
    for v in text.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
        let action = v.get("Action").and_then(Value::as_str).unwrap_or_default();
        let Some(dir) = v.get("Package").and_then(Value::as_str).and_then(|p| imports.get(p)) else { continue };
        match v.get("Test").and_then(Value::as_str) {
            Some(t) if !t.contains('/') && matches!(action, "pass" | "fail" | "skip") => {
                built.insert(dir.clone());
                merge(&mut out, go_key(dir, t), action);
            }
            None if action == "pass" => {
                built.insert(dir.clone());
            }
            _ => {}
        }
    }
    (out, built)
}

/// Per test function its outcome in pytest's `-rA` lines (parameters folded into their function), and the files
/// pytest could not load (`ERROR <file>` with no test named).
pub(crate) fn py_outcomes(text: &str) -> (BTreeMap<String, String>, BTreeSet<String>) {
    let mut out = BTreeMap::new();
    let mut unloaded = BTreeSet::new();
    for l in text.lines() {
        let Some((word, rest)) = l.split_once(' ') else { continue };
        let o = match word {
            "PASSED" | "XPASS" => "pass",
            "FAILED" | "ERROR" => "fail",
            "XFAIL" => "skip",
            _ => continue,
        };
        let id: String = rest.chars().take_while(|c| *c != '[' && !c.is_whitespace()).collect();
        if id.contains("::") {
            merge(&mut out, id, o);
        } else if word == "ERROR" && !id.is_empty() {
            unloaded.insert(id);
        }
    }
    (out, unloaded)
}

/// The import path a module's `go.mod` declares.
fn module_path(module_dir: &Path) -> Res<String> {
    let text = read(&module_dir.join("go.mod"))?;
    text.lines()
        .find_map(|l| l.strip_prefix("module "))
        .map(|m| m.trim().trim_matches('"').to_owned())
        .ok_or_else(|| format!("{}: no module line", module_dir.display()))
}

/// Runs the held-out tests in `tree` (with them put in), build cache `cache`, output to `out`.
pub fn run_heldout(spec: &Spec, held: &Held, tree: &Path, cache: &Path, out: &Path) -> Res<HeldRun> {
    let env = spec.env(cache);
    let deadline = now().saturating_add(PREPARE_LIMIT_MS);
    let t = now();
    let mut r = HeldRun::default();
    let limit = |s: &crate::check::Step| if s.brief.starts_with("the run's time limit") { Err(format!("{}: the held-out run reached its time limit", spec.id)) } else { Ok(()) };
    match spec.lang {
        Lang::Go => {
            let mut by_module: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for d in &held.run {
                by_module.entry(step3::module_of(tree, d).unwrap_or_default()).or_default().push(d.clone());
            }
            for (m, dirs) in by_module {
                let path = module_path(&tree.join(&m))?;
                let mut imports = BTreeMap::new();
                let mut pkgs = Vec::new();
                for d in &dirs {
                    let rel = if m.is_empty() { d.as_str() } else { d.strip_prefix(m.as_str()).unwrap_or(d).trim_start_matches('/') };
                    imports.insert(if rel.is_empty() { path.clone() } else { format!("{path}/{rel}") }, d.clone());
                    pkgs.push(if rel.is_empty() { ".".to_owned() } else { format!("./{rel}") });
                }
                limit(&run_one("held-out tests", &spec.go_test(true, &pkgs), &tree.join(&m), &env, deadline, out)?)?;
                let text = read(out).unwrap_or_default();
                let (o, built) = go_outcomes(&text, &imports);
                r.unbuilt.extend(dirs.into_iter().filter(|d| !built.contains(d)));
                r.outcomes.extend(o);
                r.text.push_str(&text);
            }
        }
        Lang::Python => {
            limit(&run_one("held-out tests", &spec.pytest(&held.run), tree, &env, deadline, out)?)?;
            let text = read(out).unwrap_or_default();
            let (o, unloaded) = py_outcomes(&text);
            r.unbuilt = held.run.iter().filter(|f| !o.keys().any(|k| k.split("::").next() == Some(f.as_str()))).cloned().chain(unloaded).collect();
            r.outcomes = o;
            r.text = text;
        }
    }
    r.ms = now().saturating_sub(t);
    Ok(r)
}

/// `rev` as a full id.
/// One name per Go module: `step3::module_of` gives "." for the top folder's own files and "" for its subfolders'.
pub(crate) fn module_name(m: String) -> String {
    if m == "." { String::new() } else { m }
}

fn rev(repo: &Path, rev: &str) -> Res<String> {
    Ok(git::git(repo, &["rev-parse", rev])?.trim().to_owned())
}

/// `rev`'s tree in `to` by `git archive`, without the files `strip`, then read-only; made once.
fn export(repo: &Path, rev: &str, to: &Path, strip: &[String]) -> Res<()> {
    if to.exists() {
        return Ok(());
    }
    let part = to.with_extension("part");
    remove(&part)?;
    std::fs::create_dir_all(&part).map_err(|e| format!("{}: {e}", part.display()))?;
    let script = "set -o pipefail; git -C \"$1\" archive \"$2\" | tar -x -C \"$3\"";
    cmd("bash", &["-c", script, "export", &repo.to_string_lossy(), rev, &part.to_string_lossy()], None)?;
    for f in strip {
        std::fs::remove_file(part.join(f)).map_err(|e| format!("{f}: {e}"))?;
    }
    std::fs::rename(&part, to).map_err(|e| format!("{}: {e}", to.display()))?;
    cmd("chmod", &["-R", "a-w", &to.to_string_lossy()], None).map(drop)
}

/// A fresh writable copy of `from` at `to`.
fn copy_tree(from: &Path, to: &Path) -> Res<()> {
    remove(to)?;
    clone_dir(from, to)?;
    cmd("chmod", &["-R", "u+w", &to.to_string_lossy()], None).map(drop)
}

/// The user's code (4-user-code): a git repository with the history up to `parent` only, made once with `git
/// fast-export` and `git fast-import`, checked out at the parent. Fast-export names no branch for a commit id, so the
/// branch is set from the commit's mark in the two marks files. Fast-import runs with `core.ignorecase` off: on this
/// Mac's case-insensitive disk `git init` turns it on, and fast-import then keeps a path's old case across a rename
/// that changes only case (fomi's `Internal` → `internal`). Its commit ids differ where fast-export drops signatures;
/// its tree must be the parent's.
fn user_code(repo: &Path, parent: &str, to: &Path) -> Res<Value> {
    if !to.exists() {
        let part = to.with_extension("part");
        remove(&part)?;
        let (src, dst) = (to.with_extension("marks-src"), to.with_extension("marks-dst"));
        cmd("git", &["init", "-q", "-b", "main", &part.to_string_lossy()], None)?;
        let script = "set -o pipefail; git -C \"$1\" fast-export --export-marks=\"$3\" \"$2\" | git -c core.ignorecase=false -C \"$4\" fast-import --quiet --export-marks=\"$5\"";
        cmd("bash", &["-c", script, "user-code", &repo.to_string_lossy(), parent, &src.to_string_lossy(), &part.to_string_lossy(), &dst.to_string_lossy()], None)?;
        let field = |file: &Path, col: usize, want: &str, give: usize| -> Option<String> {
            read(file).ok()?.lines().find_map(|l| {
                let w: Vec<&str> = l.split_whitespace().collect();
                (w.get(col) == Some(&want)).then(|| w.get(give).map(|x| (*x).to_owned())).flatten()
            })
        };
        let mark = field(&src, 1, parent, 0).ok_or_else(|| format!("{}: the parent has no mark in {}", repo.display(), src.display()))?;
        let head = field(&dst, 0, &mark, 1).ok_or_else(|| format!("mark {mark} is not in {}", dst.display()))?;
        git::git(&part, &["update-ref", "refs/heads/main", &head])?;
        git::git(&part, &["checkout", "-q", "-f", "main"])?;
        std::fs::rename(&part, to).map_err(|e| format!("{}: {e}", to.display()))?;
        for m in [src, dst] {
            if std::fs::remove_file(&m).is_err() {}
        }
    }
    let head = rev(to, "HEAD")?;
    let tree = rev(to, "HEAD^{tree}")?;
    let want = rev(repo, &format!("{parent}^{{tree}}"))?;
    if tree != want {
        return Err(format!("{}: its tree {tree} is not the parent's {want}", to.display()));
    }
    let clean = git::git(to, &["status", "--porcelain"])?.trim().is_empty();
    let commits = git::git(to, &["rev-list", "--count", "HEAD"])?.trim().parse::<u64>().unwrap_or(0);
    Ok(json!({"template": to, "head": head, "tree": tree, "commits": commits, "clean": clean}))
}

/// The baseline at the parent (part 9: "a baseline of what failed before the job"), in a copy of the fixed folder. Go:
/// in each module the commit touched, `go vet` (which must pass) and `go test`, the build cache made on the way;
/// Python: the repository's own tests. Gives per module (Python: `tests`) the failures set aside.
fn baseline(spec: &Spec, wd: &Path, fixed: &Path, gocache: &Path, modules: &[String], changed: &[String], dir: &Path) -> Res<Value> {
    let check = wd.join("check");
    copy_tree(fixed, &check)?;
    let out = wd.join("check-out.txt");
    let deadline = now().saturating_add(PREPARE_LIMIT_MS);
    let env = spec.env(gocache);
    let mut b = serde_json::Map::new();
    match spec.lang {
        Lang::Go => {
            for m in modules {
                let name = if m.is_empty() { "root".to_owned() } else { gosort::safe(m) };
                let cwd = check.join(m);
                let (vet, vtext) = step3::step("build and types", &spec.vet(), &cwd, &env, deadline, &out)?;
                write(&dir.join(format!("baseline-vet-{name}.txt")), &vtext)?;
                if !vet.ok {
                    return Err(format!("{}: `go vet` fails at the parent in module `{m}`: {}", spec.id, vet.brief));
                }
                let (test, ttext) = step3::step("tests", &spec.go_test(false, &["./...".to_owned()]), &cwd, &env, deadline, &out)?;
                write(&dir.join(format!("baseline-test-{name}.txt")), &ttext)?;
                let f: Vec<String> = if test.ok { Vec::new() } else { step3::failures(&ttext).into_iter().collect() };
                b.insert(m.clone(), json!({"vet_ms": vet.ms, "test_ms": test.ms, "tests_passed": test.ok, "failures": f, "brief": if test.ok { String::new() } else { test.brief }}));
            }
        }
        Lang::Python => {
            let st = run_one("tests", &spec.pytest(&[]), &check, &env, deadline, &out)?;
            let text = read(&out).unwrap_or_default();
            write(&dir.join("baseline-test.txt"), &text)?;
            let (o, unloaded) = py_outcomes(&text);
            let f: Vec<String> = o.iter().filter(|(_, x)| x.as_str() == "fail").map(|(k, _)| k.clone()).chain(unloaded).collect();
            b.insert("tests".to_owned(), json!({"test_ms": st.ms, "tests_passed": st.ok, "functions": o.len(), "failures": f}));
            let files: Vec<String> = changed.iter().filter(|f| f.ends_with(".py") && fixed.join(f).is_file()).cloned().collect();
            if !spec.format.is_empty() && !files.is_empty() {
                let fm = run_one("format", &argv(&[], &spec.format, &[vec!["--check".to_owned()], files.clone()].concat()), &check, &env, deadline, &out)?;
                write(&dir.join("baseline-format.txt"), &read(&out).unwrap_or_default())?;
                let failures = if fm.ok { Vec::new() } else { files.clone() };
                b.insert("format".to_owned(), json!({"files": files, "format_ms": fm.ms, "format_passed": fm.ok, "failures": failures}));
            }
            if !spec.types.is_empty() {
                let ty = run_one("types", &spec.types, &check, &env, deadline, &out)?;
                let text = read(&out).unwrap_or_default();
                write(&dir.join("baseline-types.txt"), &text)?;
                b.insert("types".to_owned(), json!({"types_ms": ty.ms, "types_passed": ty.ok, "failures": mypy_errors(&text)}));
            }
        }
    }
    remove(&check)?;
    Ok(Value::Object(b))
}

/// The held-out tests at the reference (its own tree) and at the parent (the fixed folder with them put in).
fn heldout_runs(spec: &Spec, held: &Held, wd: &Path, trees: [&Path; 2], gocache: &Path) -> Res<[HeldRun; 2]> {
    let (check, cache, out) = (wd.join("check"), wd.join("check-gocache"), wd.join("check-out.txt"));
    let mut runs: [HeldRun; 2] = Default::default();
    for (k, (tree, slot)) in trees.into_iter().zip(runs.iter_mut()).enumerate() {
        copy_tree(tree, &check)?;
        remove(&cache)?;
        if gocache.exists() {
            clone_dir(gocache, &cache)?;
        }
        if k == 1 {
            put_heldout(spec.lang, held, &wd.join("heldout"), &check)?;
        }
        *slot = run_heldout(spec, held, &check, &cache, &out)?;
    }
    remove(&check)?;
    remove(&cache)?;
    Ok(runs)
}

/// `kit2 step4 prepare`: every job's folders and facts, then `step4/S1-jobs.md`.
pub fn prepare(cfg: &Config) -> Res<String> {
    let (go, py) = (Go::new()?, Py::new()?);
    let mut table = String::from(
        "| job | language | kind | commit | parent | fixed folder | files | test files taken out | changed files | request words | baseline at the parent | held-out files | held-out functions | pass at the reference | at the parent: pass / fail / no build / other | user's code |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    let mut said = Vec::new();
    for spec in Spec::all(cfg)? {
        let r = &spec.repo;
        let commit = rev(r, &format!("{}^{{commit}}", spec.commit))?;
        let parent = rev(r, &format!("{commit}^"))?;
        let dir = cfg.out(&format!("jobs/{}", spec.id));
        let wd = cfg.w(&spec.id);
        std::fs::create_dir_all(&wd).map_err(|e| format!("{}: {e}", wd.display()))?;
        let at_parent = lines(&git::git(r, &["ls-tree", "-r", "--name-only", &parent])?);
        let stripped: Vec<String> = if spec.no_tests { at_parent.iter().filter(|f| is_test_file(spec.lang, f)).cloned().collect() } else { Vec::new() };
        let (fixed, reference) = (wd.join("fixed"), wd.join("reference"));
        export(r, &parent, &fixed, &stripped)?;
        export(r, &commit, &reference, &[])?;
        let (fixed_hash, nfiles) = tree_hash(&fixed)?;
        let listed = u64::try_from(at_parent.len().saturating_sub(stripped.len())).unwrap_or(0);
        let request = git::git(r, &["log", "-1", "--format=%B", &commit])?;
        write(&dir.join("request.md"), &request)?;
        write(&dir.join("reference.diff"), &git::git(r, &["diff", "--no-color", "--no-ext-diff", &parent, &commit])?)?;
        let changed = lines(&git::git(r, &["diff", "--name-only", &parent, &commit])?);
        let mut modules: Vec<String> = Vec::new();
        if spec.lang == Lang::Go {
            for f in changed.iter().filter(|f| f.ends_with(".go")) {
                if let Some(m) = step3::module_of(&fixed, &go::package_of(f)).map(module_name)
                    && !modules.contains(&m)
                {
                    modules.push(m);
                }
            }
        }
        let held = held_set(&go, &py, &spec, &commit, &parent)?;
        let held_dir = wd.join("heldout");
        if !held_dir.exists() {
            let part = held_dir.with_extension("part");
            remove(&part)?;
            put_heldout(Lang::Python, &held, &reference, &part)?;
            std::fs::rename(&part, &held_dir).map_err(|e| format!("{}: {e}", held_dir.display()))?;
        }
        let gocache = wd.join("gocache-base");
        let base = baseline(&spec, &wd, &fixed, &gocache, &modules, &changed, &dir)?;
        let [at_ref, at_par] = heldout_runs(&spec, &held, &wd, [&reference, &fixed], &gocache)?;
        write(&dir.join("heldout-reference.txt"), &at_ref.text)?;
        write(&dir.join("heldout-parent.txt"), &at_par.text)?;
        let outcomes = |h: &HeldRun| -> BTreeMap<String, String> { held.counted.iter().map(|k| (k.clone(), h.of(spec.lang, k))).collect() };
        let (ref_o, par_o) = (outcomes(&at_ref), outcomes(&at_par));
        let pass_ref: Vec<String> = ref_o.iter().filter(|(_, o)| o.as_str() == "pass").map(|(k, _)| k.clone()).collect();
        let tally = |want: &str| pass_ref.iter().filter(|k| par_o.get(*k).map(String::as_str) == Some(want)).count();
        let (pp, pf, pn) = (tally("pass"), tally("fail"), tally("no build"));
        let other = pass_ref.len().saturating_sub(pp.saturating_add(pf).saturating_add(pn));
        let user = user_code(r, &parent, &wd.join("user-template"))?;
        let base_note: Vec<String> = base
            .as_object()
            .map(|o| {
                o.iter()
                    .map(|(m, v)| {
                        let passed = v.get("tests_passed").and_then(Value::as_bool) == Some(true);
                        let n = v.get("failures").and_then(Value::as_array).map_or(0, Vec::len);
                        let what = match m.as_str() {
                            "types" => "errors",
                            "format" => "files",
                            _ => "tests",
                        };
                        let passed = passed || [v.get("types_passed"), v.get("format_passed")].iter().any(|x| x.and_then(Value::as_bool) == Some(true));
                        format!("{}: {what} {} ({n} set aside)", if m.is_empty() { "(root)" } else { m.as_str() }, if passed { "pass" } else { "fail" })
                    })
                    .collect()
            })
            .unwrap_or_default();
        write_json(
            &dir.join("job.json"),
            &json!({"id": spec.id, "repo": r, "lang": if spec.lang == Lang::Go { "go" } else { "python" }, "kind": spec.kind,
                "commit": commit, "parent": parent, "made": iso(now()),
                "fixed": fixed, "fixed_hash": fixed_hash, "fixed_files": nfiles, "listed_files": listed, "stripped": stripped,
                "reference": reference, "changed": changed, "modules": modules, "gocache": gocache, "baseline": base,
                "heldout": {"dir": held_dir, "files": held.files, "run": held.run, "counted": held.counted,
                    "at_reference": ref_o, "at_parent": par_o, "pass_at_reference": pass_ref,
                    "unbuilt_reference": at_ref.unbuilt, "unbuilt_parent": at_par.unbuilt, "ms_reference": at_ref.ms, "ms_parent": at_par.ms},
                "user": user, "request_words": request.split_whitespace().count()}),
        )?;
        let short = |s: &str| s.get(..9).unwrap_or(s).to_owned();
        table.push_str(&format!(
            "| {} | {} | {} | `{}` | `{}` | `{fixed_hash}` | {nfiles}{} | {} | {} | {} | {} | {} | {} | {} | {pp} / {pf} / {pn} / {other} | {} commits, tree = parent's{} |\n",
            spec.id,
            if spec.lang == Lang::Go { "Go" } else { "Python" },
            spec.kind,
            short(&commit),
            short(&parent),
            if nfiles == listed { String::new() } else { format!(" (git lists {listed})") },
            stripped.len(),
            changed.len(),
            request.split_whitespace().count(),
            base_note.join("; "),
            held.files.len(),
            held.counted.len(),
            pass_ref.len(),
            user.get("commits").and_then(Value::as_u64).unwrap_or(0),
            if user.get("clean") == Some(&Value::Bool(true)) { "" } else { ", NOT clean" },
        ));
        said.push(format!("{}: {nfiles} files, {} held-out functions ({} pass at the reference), baseline {}", spec.id, held.counted.len(), pass_ref.len(), base_note.join("; ")));
    }
    write(
        &cfg.out("S1-jobs.md"),
        &format!(
            "# Step 4 jobs (4-S1)\n\nMade by `kit2 step4 prepare`. Each job is a real commit (4-OD1 to 4-OD3). The request \
             is its message, word for word (`jobs/<id>/request.md`); the reference is its diff (`jobs/<id>/reference.diff`). \
             The fixed folder is the parent's tree, exported with `git archive` and made read-only; for t1 every test file \
             is taken out (4-no-tests). The baseline ran the whole check at the parent, offline: Go's `go vet` and `go \
             test` in each module the commit touched (with the job's flags, 4-env); click's own tests with pytest. Its \
             failures are set aside (part 9).\n\nThe held-out tests (4-heldout) are the test files the commit adds or \
             changes (t1: every test file at the commit), kept in `<work>/<id>/heldout` and never in an arm's folder. Go \
             runs whole test packages, so each held-out folder's test files are all the reference's. The functions \
             counted are the test functions the commit adds or changes (t1: all of them; 4-heldout-count). Only those \
             that pass at the reference can count as faults later. The parent's column shows what each job must change: \
             most fail or do not build there, because they test what the commit adds.\n\nThe user's code (4-user-code) \
             is a git repository with the history up to the parent only, checked out at the parent; its tree is \
             checked equal to the parent's.\n\n{table}"
        ),
    )?;
    Ok(said.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_results_are_read_per_function_with_build_failures_apart() {
        let imports: BTreeMap<String, String> = [("ex.com/m/a".to_owned(), "a".to_owned()), ("ex.com/m".to_owned(), String::new())].into_iter().collect();
        let text = [
            r#"{"Action":"run","Package":"ex.com/m/a","Test":"TestX"}"#,
            r#"{"Action":"pass","Package":"ex.com/m/a","Test":"TestX/one"}"#,
            r#"{"Action":"fail","Package":"ex.com/m/a","Test":"TestX/two"}"#,
            r#"{"Action":"fail","Package":"ex.com/m/a","Test":"TestX"}"#,
            r#"{"Action":"pass","Package":"ex.com/m/a","Test":"TestY"}"#,
            r#"{"Action":"fail","Package":"ex.com/m"}"#,
            "not json",
        ]
        .join("\n");
        let (o, built) = go_outcomes(&text, &imports);
        assert_eq!(o.get("a/TestX").map(String::as_str), Some("fail"));
        assert_eq!(o.get("a/TestY").map(String::as_str), Some("pass"));
        assert!(built.contains("a") && !built.contains(""));
        let run = HeldRun { outcomes: o, unbuilt: [String::new()].into_iter().collect(), ..HeldRun::default() };
        assert_eq!(run.of(Lang::Go, "TestRoot"), "no build");
        assert_eq!(run.of(Lang::Go, "a/TestZ"), "missing");

        let text = "PASSED tests/test_a.py::test_x[1]\nFAILED tests/test_a.py::test_x[2] - boom\nPASSED tests/test_a.py::TestC::test_m\nERROR tests/test_b.py - ImportError\nSKIPPED [1] tests/test_a.py:9: no";
        let (o, unloaded) = py_outcomes(text);
        assert_eq!(o.get("tests/test_a.py::test_x").map(String::as_str), Some("fail"));
        assert_eq!(o.get("tests/test_a.py::TestC::test_m").map(String::as_str), Some("pass"));
        assert!(unloaded.contains("tests/test_b.py"));
        assert!(go_test_name("TestX") && go_test_name("Test") && go_test_name("Example_x") && !go_test_name("Testing") && !go_test_name("helper"));
        assert!(pytest_file("tests/test_a.py") && !pytest_file("tests/conftest.py"));
        let m = mypy_errors("src/click/utils.py:463: error: Statement is unreachable  [unreachable]\nsrc/a.py:1: note: x\nFound 1 error in 1 file");
        assert_eq!(m.into_iter().collect::<Vec<_>>(), vec!["src/click/utils.py: Statement is unreachable  [unreachable]".to_owned()]);
    }
}
