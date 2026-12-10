//! The program looks at one change (D116, the first two looks: "programs at the place (it parses; it builds or types;
//! every name it uses exists ...); the tests that reach the place"), on a copy of a base tree, in the machine's check
//! slots. Failures that the base has without the change are set aside, as kit2 did with the parent's (part 9).
//!
//! Go only. Steps in order: parse (`gofmt -e`); format and automatic fixes (`gofmt -w`, then the import fix); build
//! and types of each touched package (`go vet`); the tests (each touched package's, or the named tests that reach the
//! place). Names the build says do not exist are kept apart: they are the look that "catches made-up names".

use crate::check::{Step, clone_dir, remove, run_one};
use crate::gosort::{self, safe};
use crate::job4::Spec;
use crate::step3::{failures, module_of};
use crate::util::{Res, now, read, write};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex};

/// The limit of one program check.
const LIMIT_MS: u64 = 1_800_000;

/// Which tests a look runs.
#[derive(Debug, Clone)]
pub(crate) enum Tests {
    /// Every test of each touched package.
    Package,
    /// These test functions, by package folder.
    Named(BTreeMap<String, Vec<String>>),
}

/// What the program looks found.
#[derive(Debug, Clone, Default)]
pub(crate) struct Looked {
    /// Every step passed.
    pub(crate) passed: bool,
    /// The steps that ran.
    pub(crate) steps: Vec<Step>,
    /// The few lines a worker is sent back.
    pub(crate) brief: String,
    /// The changed texts after the automatic fixes (what lands).
    pub(crate) texts: BTreeMap<String, String>,
    /// Names the build said do not exist.
    pub(crate) undefined: Vec<String>,
    /// Failures set aside (the base has them too).
    pub(crate) set_aside: Vec<String>,
    /// Which look failed: `parse`, `build`, `tests`.
    pub(crate) failed: Option<String>,
    /// Milliseconds, all steps.
    pub(crate) ms: u64,
}

impl Looked {
    /// The record kept (D121).
    pub(crate) fn json(&self) -> Value {
        json!({"passed": self.passed, "failed": self.failed, "ms": self.ms, "undefined": self.undefined,
               "set_aside": self.set_aside, "brief": self.brief,
               "steps": self.steps.iter().map(|s| json!({"name": s.name, "ok": s.ok, "ms": s.ms})).collect::<Vec<_>>()})
    }
}

/// The machine's check slots (D120: one of the three limits).
#[derive(Debug)]
pub(crate) struct Slots {
    used: Mutex<usize>,
    cv: Condvar,
    max: usize,
}

/// A slot held until dropped.
pub(crate) struct Slot<'a>(&'a Slots);

impl Drop for Slot<'_> {
    fn drop(&mut self) {
        if let Ok(mut u) = self.0.used.lock() {
            *u = u.saturating_sub(1);
        }
        self.0.cv.notify_one();
    }
}

impl Slots {
    pub(crate) fn new(max: usize) -> Self {
        Self { used: Mutex::new(0), cv: Condvar::new(), max: max.max(1) }
    }

    /// Waits for a free slot.
    pub(crate) fn take(&self) -> Slot<'_> {
        let mut u = match self.used.lock() {
            Ok(u) => u,
            Err(p) => p.into_inner(),
        };
        while *u >= self.max {
            u = match self.cv.wait(u) {
                Ok(u) => u,
                Err(p) => p.into_inner(),
            };
        }
        *u = u.saturating_add(1);
        Slot(self)
    }
}

/// Looks between two fresh starts of the shared build cache.
const CACHE_EVERY: usize = 24;

/// Starts the shared build cache again from the job's own every `every` looks, when no look runs. Each look adds the
/// packages it compiled to the shared cache (about 85 MB in f2) and Go trims it only after days, so f2's first round
/// alone wrote 17 GB (NOTES.md item 50).
pub(crate) struct Gate {
    /// The job's starting cache, and the shared cache made from it.
    from: Option<(PathBuf, PathBuf)>,
    every: usize,
    /// (looks since the shared cache was made, looks running)
    st: Mutex<(usize, usize)>,
    cv: Condvar,
}

/// A look inside the gate, until dropped.
pub(crate) struct Using<'a>(&'a Gate);

impl Drop for Using<'_> {
    fn drop(&mut self) {
        let mut g = match self.0.st.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        g.1 = g.1.saturating_sub(1);
        drop(g);
        self.0.cv.notify_all();
    }
}

impl Gate {
    pub(crate) fn new(from: Option<(PathBuf, PathBuf)>, every: usize) -> Self {
        Self { from, every, st: Mutex::new((0, 0)), cv: Condvar::new() }
    }

    /// Lets a look in. When the shared cache is due, waits until no look runs and makes it again first.
    pub(crate) fn enter(&self) -> Res<Using<'_>> {
        let mut g = match self.st.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if let Some((base, work)) = &self.from
            && self.every > 0
        {
            while g.0 >= self.every && g.1 > 0 {
                g = match self.cv.wait(g) {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
            }
            if g.0 >= self.every {
                let old = work.with_extension(format!("old{}", now()));
                std::fs::rename(work, &old).map_err(|e| format!("{}: {e}", work.display()))?;
                if let Err(e) = clone_dir(base, work) {
                    return Err(match std::fs::rename(&old, work) {
                        Ok(()) => e,
                        Err(r) => format!("{e}; and the old cache could not be put back: {r}"),
                    });
                }
                std::thread::spawn(move || remove(&old));
                g.0 = 0;
            }
            g.0 = g.0.saturating_add(1);
        }
        g.1 = g.1.saturating_add(1);
        Ok(Using(self))
    }
}

/// One job's program looks.
pub(crate) struct Bench {
    /// The job (its environment and flags).
    pub(crate) spec: Spec,
    /// The job's starting Go build cache.
    pub(crate) gocache: PathBuf,
    /// Where look folders go.
    pub(crate) scratch: PathBuf,
    /// Go's import fixer.
    pub(crate) import_fix: Option<String>,
    /// The check slots.
    pub(crate) slots: Slots,
    /// Failures of a base without any change, by (base key, module, package, tests).
    aside: Mutex<BTreeMap<String, BTreeSet<String>>>,
    /// Every look builds with `gocache` itself rather than a copy of it (Go's build cache is safe for builds at once;
    /// tests run with `-count=1`, so it never answers for one). A copy per look wrote about a gigabyte of small files
    /// each time and loaded the machine for other work (NOTES.md item 49).
    share: bool,
    /// Keeps the shared cache small (item 50).
    gate: Gate,
}

/// A package folder's module and its path inside it (`./x/y`).
pub(crate) fn go_pkg(root: &Path, area: &str) -> Option<(String, String)> {
    let m = module_of(root, area)?;
    let rel = if m.is_empty() || m == "." { area.to_owned() } else { area.strip_prefix(&m).unwrap_or(area).trim_start_matches('/').to_owned() };
    Some((if m == "." { String::new() } else { m }, if rel.is_empty() || rel == "." { ".".to_owned() } else { format!("./{rel}") }))
}

/// A file's package folder.
pub(crate) fn area_of(file: &str) -> String {
    crate::go::package_of(file)
}

/// Names the build says do not exist.
pub(crate) fn undefined_names(out: &str) -> Vec<String> {
    let (Ok(a), Ok(b)) = (Regex::new(r"undefined: ([A-Za-z_][A-Za-z0-9_.]*)"), Regex::new(r"has no field or method ([A-Za-z_][A-Za-z0-9_]*)")) else { return Vec::new() };
    let mut v: Vec<String> = a.captures_iter(out).chain(b.captures_iter(out)).filter_map(|c| c.get(1).map(|m| m.as_str().to_owned())).collect();
    v.sort();
    v.dedup();
    v
}

impl Bench {
    pub(crate) fn new(spec: Spec, gocache: PathBuf, scratch: PathBuf, import_fix: Option<String>, slots: usize) -> Self {
        Self { spec, gocache, scratch, import_fix, slots: Slots::new(slots), aside: Mutex::new(BTreeMap::new()), share: false, gate: Gate::new(None, 0) }
    }

    /// The looks share one build cache, `gocache`, made again from `base` every few looks (items 49, 50).
    pub(crate) fn shared(mut self, base: PathBuf) -> Self {
        self.share = true;
        self.gate = Gate::new(Some((base, self.gocache.clone())), CACHE_EVERY);
        self
    }

    /// A fresh copy of `base` and its build cache for the look `id`: (folder, check copy, cache).
    fn fresh(&self, id: &str, base: &Path) -> Res<(PathBuf, PathBuf, PathBuf)> {
        let root = self.scratch.join(safe(id));
        remove(&root)?;
        std::fs::create_dir_all(&root).map_err(|e| format!("{}: {e}", root.display()))?;
        let check = root.join("check");
        let cache = if self.share { self.gocache.clone() } else { root.join("cache") };
        clone_dir(base, &check)?;
        crate::util::cmd("chmod", &["-R", "u+w", &check.to_string_lossy()], None)?;
        if !self.share && self.gocache.exists() {
            clone_dir(&self.gocache, &cache)?;
        }
        Ok((root, check, cache))
    }

    /// One command in the look's folder.
    fn step(&self, name: &str, argv: &[String], cwd: &Path, cache: &Path, out: &Path) -> Res<(Step, String)> {
        let s = run_one(name, argv, cwd, &self.spec.env(cache), now().saturating_add(LIMIT_MS), out)?;
        let text = read(out).unwrap_or_default();
        Ok((s, text))
    }

    /// The test command for package `pkg` with the selection.
    fn test_argv(&self, area: &str, pkg: &str, sel: &Tests) -> Option<Vec<String>> {
        let mut a = self.spec.go_test(false, &[]);
        match sel {
            Tests::Package => {}
            Tests::Named(m) => {
                let names = m.get(area)?;
                if names.is_empty() {
                    return None;
                }
                a.push("-run".to_owned());
                a.push(format!("^({})$", names.join("|")));
            }
        }
        a.push(pkg.to_owned());
        Some(a)
    }

    /// The failures of `aside_base` without any change, for the given package and tests (kept by `aside_key`).
    fn base_failures(&self, aside_key: &str, aside_base: &Path, area: &str, sel: &Tests) -> Res<BTreeSet<String>> {
        let key = format!("{aside_key}|{area}|{sel:?}");
        if let Some(f) = self.aside.lock().ok().and_then(|a| a.get(&key).cloned()) {
            return Ok(f);
        }
        let Some((m, pkg)) = go_pkg(aside_base, area) else { return Ok(BTreeSet::new()) };
        let Some(argv) = self.test_argv(area, &pkg, sel) else { return Ok(BTreeSet::new()) };
        let (root, check, cache) = self.fresh(&format!("aside-{}", crate::util::fnv(0xcbf2_9ce4_8422_2325, key.as_bytes())), aside_base)?;
        let (s, text) = self.step("tests (base)", &argv, &check.join(&m), &cache, &root.join("out.txt"))?;
        let f = if s.ok { BTreeSet::new() } else { failures(&text) };
        remove(&root)?;
        if let Ok(mut a) = self.aside.lock() {
            a.insert(key, f.clone());
        }
        Ok(f)
    }

    /// The program looks at `texts` (files from the root, whole) written over a copy of `base`, with the files in
    /// `gone` removed. Test failures that `aside_base` has without the change are set aside.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn look(&self, id: &str, base: &Path, texts: &BTreeMap<String, String>, gone: &[String], sel: &Tests, aside_base: &Path, aside_key: &str) -> Res<Looked> {
        let _slot = self.slots.take();
        let _using = self.gate.enter()?;
        let t0 = now();
        let (root, check, cache) = self.fresh(id, base)?;
        let out = root.join("out.txt");
        for (rel, text) in texts {
            write(&check.join(rel), text)?;
        }
        for rel in gone {
            if check.join(rel).is_file() {
                std::fs::remove_file(check.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
            }
        }
        let mut l = Looked { texts: texts.clone(), ..Looked::default() };
        let code: Vec<String> = texts.keys().filter(|r| r.ends_with(".go")).cloned().collect();
        let fail = |l: &mut Looked, which: &str, s: Step, text: &str| {
            l.failed = Some(which.to_owned());
            l.brief = if s.brief.is_empty() { gosort::gobrief(text) } else { s.brief.clone() };
            l.undefined = undefined_names(text);
            l.steps.push(s);
        };
        if !code.is_empty() {
            let (s, text) = self.step("parse", &[vec!["gofmt".to_owned(), "-e".to_owned(), "-l".to_owned()], code.clone()].concat(), &check, &cache, &out)?;
            if !s.ok {
                fail(&mut l, "parse", s, &text);
                return self.end(l, &root, t0);
            }
            l.steps.push(s);
            let (s, _) = self.step("format", &[vec!["gofmt".to_owned(), "-w".to_owned()], code.clone()].concat(), &check, &cache, &out)?;
            l.steps.push(s);
            if let Some(fixer) = &self.import_fix {
                for rel in &code {
                    let Some((m, _)) = go_pkg(&check, &area_of(rel)) else { continue };
                    let argv = vec![fixer.clone(), "imports".to_owned(), "-w".to_owned(), check.join(rel).to_string_lossy().into_owned()];
                    let (mut s, _) = self.step("imports", &argv, &check.join(&m), &cache, &out)?;
                    s.ok = true; // a fixer that cannot run is no check: the build says what is wrong
                    l.steps.push(s);
                }
            }
            for rel in &code {
                let after = read(&check.join(rel)).unwrap_or_default();
                l.texts.insert(rel.clone(), after);
            }
        }
        let mut areas: Vec<String> = code.iter().map(|r| area_of(r)).collect();
        if let Tests::Named(m) = sel {
            areas.extend(m.keys().cloned());
        }
        areas.sort();
        areas.dedup();
        let pkgs: Vec<(String, String, String)> = areas.iter().filter_map(|a| go_pkg(&check, a).map(|(m, p)| (a.clone(), m, p))).collect();
        for (_, m, p) in &pkgs {
            let argv = [vec!["go".to_owned(), "vet".to_owned()], self.spec.vet_flags.clone(), vec![p.clone()]].concat();
            let (s, text) = self.step(&format!("build ({p})"), &argv, &check.join(m), &cache, &out)?;
            if !s.ok {
                fail(&mut l, "build", s, &text);
                return self.end(l, &root, t0);
            }
            l.steps.push(s);
        }
        for (a, m, p) in &pkgs {
            let Some(argv) = self.test_argv(a, p, sel) else { continue };
            let (s, text) = self.step(&format!("tests ({p})"), &argv, &check.join(m), &cache, &out)?;
            if s.ok {
                l.steps.push(s);
                continue;
            }
            let now_failing = failures(&text);
            let known = self.base_failures(aside_key, aside_base, a, sel)?;
            if !now_failing.is_empty() && now_failing.is_subset(&known) {
                l.set_aside.extend(now_failing);
                let mut s = s;
                s.ok = true;
                l.steps.push(s);
                continue;
            }
            fail(&mut l, "tests", s, &text);
            return self.end(l, &root, t0);
        }
        l.passed = true;
        self.end(l, &root, t0)
    }

    fn end(&self, mut l: Looked, root: &Path, t0: u64) -> Res<Looked> {
        l.ms = now().saturating_sub(t0);
        remove(root)?;
        Ok(l)
    }
}

/// The text of `file` with the item spanning lines `line..=last_line` replaced by `new` (or `new` appended when
/// `line` is 0). Lines are 1-based.
pub(crate) fn splice(file_text: &str, line: usize, last_line: usize, new: &str) -> String {
    if line == 0 {
        let mut s = file_text.trim_end().to_owned();
        s.push_str("\n\n");
        s.push_str(new.trim_end());
        s.push('\n');
        return s;
    }
    let lines: Vec<&str> = file_text.split_inclusive('\n').collect();
    let mut out = String::new();
    for (k, l) in lines.iter().enumerate() {
        let n = k.saturating_add(1);
        if n == line {
            out.push_str(new.trim_end_matches('\n'));
            out.push('\n');
        }
        if n >= line && n <= last_line {
            continue;
        }
        out.push_str(l);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splice_replaces_and_appends() {
        let f = "package a\n\nfunc A() int {\n\treturn 1\n}\n\nfunc B() {}\n";
        assert_eq!(splice(f, 3, 5, "func A() int {\n\treturn 2\n}"), "package a\n\nfunc A() int {\n\treturn 2\n}\n\nfunc B() {}\n");
        assert_eq!(splice(f, 0, 0, "func C() {}"), "package a\n\nfunc A() int {\n\treturn 1\n}\n\nfunc B() {}\n\nfunc C() {}\n");
        assert_eq!(undefined_names("x.go:3:2: undefined: Foo\nx.go:4: y.Bar undefined (type T has no field or method Bar)"), vec!["Bar".to_owned(), "Foo".to_owned()]);
    }

    #[test]
    fn the_shared_cache_starts_again_every_few_looks() -> Res<()> {
        let t = std::env::temp_dir().join(format!("kit3-gate-{}", std::process::id()));
        remove(&t)?;
        let (base, work) = (t.join("base"), t.join("work"));
        write(&base.join("a"), "a")?;
        clone_dir(&base, &work)?;
        let g = Gate::new(Some((base, work.clone())), 2);
        for _ in 0..2 {
            let _u = g.enter()?;
            write(&work.join("grown"), "x")?;
        }
        assert!(work.join("grown").exists());
        {
            let _u = g.enter()?;
        }
        assert!(!work.join("grown").exists() && work.join("a").exists());
        assert_eq!(g.st.lock().map(|s| *s).unwrap_or((9, 9)), (1, 0));
        remove(&t)
    }
}
