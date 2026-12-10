//! Step 4's map columns and memory (part 1, 4-S5). Programs only. The map gains "which tests touch it" and "what
//! changed together in the repository's history"; memory keeps per codebase the plain facts earlier jobs left (joins
//! that held, checks tied to places, figures per kind of work), read only from runs of other jobs that finished
//! before the run that reads them (4-memory-guard).

use crate::lang4::Code;
use crate::rs::Kind;
use crate::util::{Res, append_jsonl, read};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Mean measured times (milliseconds) per kind of work: a load, an attempt from a fork, a cold attempt, a whole
/// check, and the gap between two landings. The first places of a job start from these (section 6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Figures {
    pub(crate) load: Option<u64>,
    pub(crate) fork: Option<u64>,
    pub(crate) cold: Option<u64>,
    pub(crate) whole: Option<u64>,
    pub(crate) gap: Option<u64>,
}

const KINDS: [&str; 5] = ["load", "fork", "cold", "whole", "gap"];

impl Figures {
    fn set(&mut self, k: &str, v: Option<u64>) {
        match k {
            "load" => self.load = v,
            "fork" => self.fork = v,
            "cold" => self.cold = v,
            "whole" => self.whole = v,
            _ => self.gap = v,
        }
    }

    pub(crate) fn json(&self) -> Value {
        json!({"load": self.load, "fork": self.fork, "cold": self.cold, "whole": self.whole, "gap": self.gap})
    }
}

/// What a run may know from earlier jobs on its codebase.
#[derive(Debug, Clone, Default)]
pub(crate) struct Memory {
    /// The runs it was read from.
    pub(crate) runs: Vec<String>,
    pub(crate) figures: Figures,
    /// Joins that held (the run ended with its whole check passed), one line each.
    pub(crate) joins: Vec<String>,
    /// Checks tied to places that passed on the result, one line each.
    pub(crate) checks: Vec<String>,
}

fn mean(xs: &[u64]) -> Option<u64> {
    xs.iter().fold(0u64, |a, x| a.saturating_add(*x)).checked_div(u64::try_from(xs.len()).unwrap_or(u64::MAX))
}

/// Memory for a run of `job` on `codebase` that starts at `before` (4-memory-guard): only records of other jobs on
/// the same codebase that ended before it. A missing file is an empty memory.
pub(crate) fn recall(path: &Path, codebase: &str, job: &str, before: u64) -> Memory {
    let text = read(path).unwrap_or_default();
    let s = |r: &Value, k: &str| r.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
    let rows: Vec<Value> = text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|r| s(r, "codebase") == codebase && s(r, "job") != job && r.get("t_end").and_then(Value::as_u64).is_some_and(|t| t < before))
        .collect();
    let mut m = Memory { runs: rows.iter().map(|r| s(r, "run")).collect(), ..Memory::default() };
    for k in KINDS {
        let xs: Vec<u64> = rows.iter().filter_map(|r| r.pointer(&format!("/figures/{k}")).and_then(Value::as_u64)).collect();
        m.figures.set(k, mean(&xs));
    }
    let lines = |k: &str| -> Vec<String> {
        let set: BTreeSet<String> = rows.iter().filter_map(|r| r.get(k).and_then(Value::as_array)).flatten().filter_map(Value::as_str).map(str::to_owned).collect();
        set.into_iter().collect()
    };
    m.joins = lines("joins");
    m.checks = lines("checks");
    m
}

/// Appends one finished run's record: `{codebase, job, run, t_end, figures, joins, checks}`, the last three from
/// `left` (the run row's `memory`: `{figures, joins, checks}`).
pub(crate) fn keep(path: &Path, codebase: &str, job: &str, run: &str, t_end: u64, left: &Value) -> Res<()> {
    let get = |k: &str| left.get(k).cloned().unwrap_or(Value::Null);
    append_jsonl(path, &json!({"codebase": codebase, "job": job, "run": run, "t_end": t_end, "figures": get("figures"), "joins": get("joins"), "checks": get("checks")}))
}

/// The map's column "what changed together" (part 1): for each area, the other areas changed in the same commits of
/// the repository's history at `repo` (the user's code, history up to the parent), with the number of commits. Empty
/// where `repo` holds no history.
pub(crate) fn co_changed(repo: &Path) -> BTreeMap<String, BTreeMap<String, usize>> {
    let mut out: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    let Ok(o) = std::process::Command::new("git").arg("-C").arg(repo).args(["log", "--name-only", "--format=%x00"]).env("GIT_NO_LAZY_FETCH", "1").output() else {
        return out;
    };
    if !o.status.success() {
        return out;
    }
    for commit in String::from_utf8_lossy(&o.stdout).split('\0') {
        let areas: BTreeSet<String> = commit.lines().map(str::trim).filter(|l| !l.is_empty()).map(Code::area_of).collect();
        for a in &areas {
            for b in areas.iter().filter(|b| *b != a) {
                let n = out.entry(a.clone()).or_default().entry(b.clone()).or_insert(0);
                *n = n.saturating_add(1);
            }
        }
    }
    out
}

/// The areas most often changed together with `area`, most first (ties by name).
pub(crate) fn partners(co: &BTreeMap<String, BTreeMap<String, usize>>, area: &str) -> Vec<(String, usize)> {
    let mut v: Vec<(String, usize)> = co.get(area).map(|m| m.iter().map(|(b, n)| (b.clone(), *n)).collect()).unwrap_or_default();
    v.sort_by(|x, y| y.1.cmp(&x.1).then_with(|| x.0.cmp(&y.0)));
    v
}

/// Whether `f` is a test file.
pub(crate) fn is_test_file(code: &Code, f: &str) -> bool {
    match code.ext() {
        "go" => f.ends_with("_test.go"),
        _ => crate::py::is_test(f),
    }
}

/// The map's column "which tests touch it" (part 1): the test functions under `root` whose text uses `name` (by
/// word; it over-reports, as the map is meant to), as `file: name`.
pub(crate) fn tests_touching(code: &Code, root: &Path, name: &str) -> Vec<String> {
    let mut out = Vec::new();
    for a in code.areas(root) {
        for f in code.files(root, &a).into_iter().filter(|f| is_test_file(code, f)) {
            let src = read(&root.join(&f)).unwrap_or_default();
            for i in code.items(&src) {
                let test = i.kind == Kind::Fn && (i.name.starts_with("Test") || i.name.starts_with("test"));
                if test && code.uses(i.text(&src), name) {
                    out.push(format!("{f}: {}", code.qual(&i)));
                }
            }
        }
    }
    out
}

/// The part of memory and history a model is shown beside the map (bounded): what earlier jobs here left, and for
/// each of `areas` the areas most often changed with it.
pub(crate) fn text(m: &Memory, co: &BTreeMap<String, BTreeMap<String, usize>>, areas: &[String]) -> String {
    let mut s = String::new();
    if !m.runs.is_empty() {
        s.push_str(&format!("## What earlier jobs on this repository left (memory: {} earlier run(s) of other jobs)\n\n", m.runs.len()));
        if !m.joins.is_empty() {
            s.push_str("Shared decisions (joins) that held:\n\n");
            for j in m.joins.iter().take(40) {
                s.push_str(&format!("- {j}\n"));
            }
            s.push('\n');
        }
        if !m.checks.is_empty() {
            s.push_str("Checks tied to places that passed:\n\n");
            for c in m.checks.iter().take(40) {
                s.push_str(&format!("- {c}\n"));
            }
            s.push('\n');
        }
    }
    let lines: Vec<String> = areas
        .iter()
        .take(30)
        .filter_map(|a| {
            let p = partners(co, a);
            (!p.is_empty()).then(|| format!("- `{a}`: {}", p.iter().take(3).map(|(b, n)| format!("`{b}` ({n})")).collect::<Vec<_>>().join(", ")))
        })
        .collect();
    if !lines.is_empty() {
        s.push_str("## Changed together in the repository's history (commits that changed both)\n\n");
        s.push_str(&lines.join("\n"));
        s.push_str("\n\n");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_reads_only_other_jobs_that_ended_before() -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!("kit2-mem-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).unwrap_or_default();
        let p = dir.join("m.jsonl");
        let f = |w: u64, j: &str, c: &[&str]| json!({"figures": Figures { whole: Some(w), ..Figures::default() }.json(), "joins": [j], "checks": c});
        keep(&p, "fomi", "f1", "r01", 100, &f(10, "j1", &[]))?;
        keep(&p, "fomi", "f2", "r02", 100, &f(30, "j2", &["c2"]))?;
        keep(&p, "fomi", "f2", "r03", 500, &f(90, "late", &[]))?;
        keep(&p, "expr", "e1", "r04", 100, &f(70, "other", &[]))?;
        let m = recall(&p, "fomi", "f1", 200);
        assert_eq!(m.runs, vec!["r02".to_owned()]);
        assert_eq!(m.figures.whole, Some(30));
        assert_eq!((m.joins, m.checks), (vec!["j2".to_owned()], vec!["c2".to_owned()]));
        let m = recall(&p, "fomi", "f3", 200);
        assert_eq!((m.runs.len(), m.figures.whole), (2, Some(20)));
        assert!(recall(&dir.join("none.jsonl"), "fomi", "f1", 200).runs.is_empty());
        std::fs::remove_dir_all(&dir).unwrap_or_default();
        Ok(())
    }

    #[test]
    fn co_change_and_tests_touching() -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!("kit2-co-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).unwrap_or_default();
        let git = |args: &[&str]| crate::util::cmd("git", &[&["-C", &dir.to_string_lossy()], args].concat(), None).map(drop);
        crate::util::write(&dir.join("a/a.go"), "package a\n\nfunc F() int {\n\treturn 1\n}\n")?;
        crate::util::write(&dir.join("b/b.go"), "package b\n")?;
        crate::util::write(&dir.join("c/c.go"), "package c\n")?;
        git(&["init", "-q"])?;
        for (files, n) in [(vec!["a/a.go", "b/b.go"], "1"), (vec!["a/a.go", "b/b.go", "c/c.go"], "2")] {
            for f in &files {
                crate::util::write(&dir.join(f), &format!("{}\n// {n}\n", read(&dir.join(f))?))?;
            }
            git(&[&["add"][..], &files].concat())?;
            git(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", n])?;
        }
        let co = co_changed(&dir);
        assert_eq!(partners(&co, "a"), vec![("b".to_owned(), 2), ("c".to_owned(), 1)]);
        assert!(!co_changed(&dir.join("a")).contains_key("zz"));
        crate::util::write(&dir.join("a/a_test.go"), "package a\n\nimport \"testing\"\n\nfunc TestF(t *testing.T) {\n\tif F() != 1 {\n\t\tt.Fatal(\"F\")\n\t}\n}\n\nfunc TestOther(t *testing.T) {}\n")?;
        let code = Code::new(crate::job4::Lang::Go)?;
        assert_eq!(tests_touching(&code, &dir, "F"), vec!["a/a_test.go: TestF".to_owned()]);
        std::fs::remove_dir_all(&dir).unwrap_or_default();
        Ok(())
    }
}
