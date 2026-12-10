//! 2-S3, the sorter for step 2's Go jobs (design part 7): "applies the proposal in the site's copy, runs the cheap
//! checks in order, keeps the first attempt that passes and sends a failure back in a few lines". The order is the
//! design's: "syntax; format and automatic fixes; build or types of the touched unit; the tests the map ties to the
//! place; the seam's check from the joins".
//!
//! Also here: a job's preparation (`kit2 step2 prepare`): its fixed folder, site record, joins, reference, and the
//! baseline Go build cache; and the whole check after the last place, with each failure traced to a place.
//!
//! The check copy of a proposal is the commit's tree with every landed change and the proposal applied; places that
//! have not landed keep the commit's text there, as in step 1 (decision `check-copy`). A proposal may change only its
//! own place: one that adds, removes or changes another package-level item is refused (2-OD10: a shared item is a
//! join; only a planner adds one).

use crate::check::{Run, Step, clone_dir, remove, run_one};
use crate::config::Config;
use crate::git;
use crate::go::{self, Go};
use crate::rs::Item;
use crate::site::udiff;
use crate::util::{Res, cmd, now, read, read_json, tree_hash, write, write_json};
use kit_core::regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// A place of a prepared job.
#[derive(Debug, Clone)]
pub struct PlaceDef {
    /// Its name, `Owner.name` or `name` (also its id).
    pub id: String,
    /// Its file, from the repository root.
    pub file: String,
    /// The whole function at the commit (the reference).
    pub commit_text: String,
}

/// A join of a prepared job.
#[derive(Debug, Clone)]
pub struct JoinDef {
    /// `func`, `type`, `var` or `const`.
    pub word: String,
    /// Its name.
    pub qual: String,
    /// Its file.
    pub file: String,
    /// Its signature at the commit (a function's header; a type's whole text).
    pub signature: String,
}

/// A prepared job (`step2/site/<id>/job.json`).
#[derive(Debug, Clone)]
pub struct Job {
    /// `j1`, `j2`.
    pub id: String,
    /// The commit.
    pub commit: String,
    /// The package folder, from the repository root.
    pub package: String,
    /// The module folder (holding `go.mod`).
    pub module: String,
    /// The package from the module folder.
    pub pkg_rel: String,
    /// The commit's tree (exported; never written).
    pub tree: PathBuf,
    /// The fixed folder: the commit with the usable places set back (read-only).
    pub fixed: PathBuf,
    /// Its content hash.
    pub fixed_hash: String,
    /// The places workers redo.
    pub places: Vec<PlaceDef>,
    /// The joins.
    pub joins: Vec<JoinDef>,
    /// The site record.
    pub record: String,
    /// The joins' diff, appended after the prefix.
    pub join_diff: String,
    /// The convention files named in the record.
    pub conventions: Vec<String>,
    /// The baseline Go build cache.
    pub gocache: PathBuf,
}

impl Job {
    /// The prepared job `id`.
    pub fn load(cfg: &Config, id: &str) -> Res<Self> {
        let dir = cfg.out(&format!("site/{id}"));
        let v = read_json(&dir.join("job.json"))?;
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        let list = |k: &str| v.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
        let g = |x: &Value, k: &str| x.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        Ok(Self {
            id: s("id"),
            commit: s("commit"),
            package: s("package"),
            module: s("module"),
            pkg_rel: s("pkg_rel"),
            tree: PathBuf::from(s("tree")),
            fixed: PathBuf::from(s("fixed")),
            fixed_hash: s("fixed_hash"),
            places: list("places")
                .iter()
                .map(|p| PlaceDef { id: g(p, "id"), file: g(p, "file"), commit_text: g(p, "commit_text") })
                .collect(),
            joins: list("joins")
                .iter()
                .map(|j| JoinDef { word: g(j, "word"), qual: g(j, "qual"), file: g(j, "file"), signature: g(j, "signature") })
                .collect(),
            record: read(&dir.join("record.md"))?,
            join_diff: read(&dir.join("join.diff"))?,
            conventions: list("conventions").iter().filter_map(Value::as_str).map(str::to_owned).collect(),
            gocache: PathBuf::from(s("gocache")),
        })
    }

    /// The place `id`.
    pub fn place(&self, id: &str) -> Res<&PlaceDef> {
        self.places.iter().find(|p| p.id == id).ok_or_else(|| format!("{}: no place `{id}`", self.id))
    }
}

/// The environment of every Go check: a few basics; nothing downloaded, `go.mod` never edited, the local toolchain,
/// and the build cache given.
#[must_use]
pub fn env(cache: &Path) -> Vec<(String, String)> {
    let mut e: Vec<(String, String)> = ["HOME", "USER", "LOGNAME", "PATH", "TMPDIR", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok().map(|v| ((*k).to_owned(), v)))
        .collect();
    for (k, v) in [("GOPROXY", "off"), ("GOFLAGS", "-mod=readonly"), ("GOTOOLCHAIN", "local"), ("GOWORK", "off")] {
        e.push((k.to_owned(), v.to_owned()));
    }
    e.push(("GOCACHE".to_owned(), cache.to_string_lossy().into_owned()));
    e
}

/// The item `word qual` in `src`.
#[must_use]
pub fn find(go: &Go, src: &str, word: &str, qual: &str) -> Option<Item> {
    go.items(src).into_iter().find(|i| go::word(i.kind) == word && go::qual(i) == qual)
}

/// `text` with the byte range `a..z` replaced by `with`.
#[must_use]
pub fn splice(text: &str, a: usize, z: usize, with: &str) -> String {
    format!("{}{with}{}", text.get(..a).unwrap_or_default(), text.get(z..).unwrap_or_default())
}

/// `src` with the function `qual` replaced by `with` (unchanged when it is not found).
#[must_use]
pub fn put_fn(go: &Go, src: &str, qual: &str, with: &str) -> String {
    find(go, src, "func", qual).map_or_else(|| src.to_owned(), |i| splice(src, i.start, i.end, with))
}

/// The few lines of a failed Go check a worker is sent: compiler and vet errors with their locations (and the
/// indented lines under them), failed tests and their messages, panics; otherwise the last lines.
#[must_use]
pub fn gobrief(out: &str) -> String {
    let loc = |l: &str| {
        l.split(':').collect::<Vec<_>>().windows(3).any(|w| match w {
            [a, b, c] => a.ends_with(".go") && b.trim().parse::<u64>().is_ok() && c.trim().parse::<u64>().is_ok(),
            _ => false,
        })
    };
    let keep = |l: &str| {
        let t = l.trim_start();
        loc(l) || t.starts_with("--- FAIL") || t.starts_with("panic:") || t.contains("_test.go:")
    };
    let mut picked: Vec<&str> = Vec::new();
    let mut under = false;
    for l in out.lines() {
        if picked.len() >= 16 {
            break;
        }
        if keep(l) {
            picked.push(l);
            under = true;
        } else if under && l.starts_with('\t') && !l.trim().is_empty() {
            picked.push(l);
        } else {
            under = false;
        }
    }
    if picked.is_empty() { crate::util::last_lines(out, 10) } else { picked.join("\n") }
}

/// One exact-text replacement of a proposal.
#[derive(Debug, Clone)]
pub struct Edit {
    /// File from the repository root.
    pub file: String,
    /// Text to replace (must occur exactly once).
    pub old: String,
    /// Its replacement.
    pub new: String,
}

/// A worker's answer: its replacements and its entry.
#[derive(Debug, Clone)]
pub struct Answer {
    /// The replacements.
    pub edits: Vec<Edit>,
    /// The entry, as written (checked apart).
    pub entry: Option<Value>,
}

/// The answer's last fenced json block: `{"edits": [...], "entry": {...}}`.
pub fn parse(answer: &str) -> Result<Answer, String> {
    let v = crate::util::last_json(answer).map_err(|e| {
        if e.is_empty() { "Your answer has no ```json block.".to_owned() } else { format!("Your json block does not parse: {e}.") }
    })?;
    let list = v
        .get("edits")
        .and_then(Value::as_array)
        .ok_or("Your json block has no `edits` list.")?;
    if list.is_empty() {
        return Err("Your `edits` list is empty.".to_owned());
    }
    let edits = list
        .iter()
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
        .collect::<Result<Vec<_>, String>>()?;
    Ok(Answer { edits, entry: v.get("entry").cloned() })
}

/// A proposal applied in the run's view of the files.
#[derive(Debug, Clone, Default)]
pub struct Proposal {
    /// The changed files' texts after the replacements.
    pub texts: BTreeMap<String, String>,
    /// Changes outside the place that are not items (imports, comments): recorded, not refused.
    pub outside: Vec<String>,
}

/// Each package-level item of `src` by `word qual`, with its texts.
fn items_by_key(go: &Go, src: &str) -> BTreeMap<String, Vec<String>> {
    let mut m: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for i in go.items(src) {
        m.entry(format!("{} {}", go::word(i.kind), go::qual(&i))).or_default().push(i.text(src).to_owned());
    }
    for v in m.values_mut() {
        v.sort();
    }
    m
}

/// `src` without its items' texts (what is left: the package line, imports, comments between items).
fn between_items(go: &Go, src: &str) -> String {
    let mut out = String::new();
    let mut at = 0usize;
    for i in go.items(src) {
        out.push_str(src.get(at..i.start).unwrap_or_default());
        at = i.end.max(at);
    }
    out.push_str(src.get(at..).unwrap_or_default());
    out
}

/// Applies `edits` to the run folder's texts. A replacement must name a Go file of the package, and its old text must
/// occur exactly once. A change to any package-level item other than the place is refused (2-OD10).
pub fn apply(go: &Go, job: &Job, run_dir: &Path, place: &PlaceDef, edits: &[Edit]) -> Result<Proposal, String> {
    let prefix = format!("{}/", run_dir.to_string_lossy());
    let mut texts: BTreeMap<String, (String, String)> = BTreeMap::new();
    for (k, e) in edits.iter().enumerate() {
        let n = k.saturating_add(1);
        let rel = e.file.trim().trim_start_matches(&prefix).trim_start_matches("./").to_owned();
        let ok = rel.ends_with(".go")
            && go::package_of(&rel) == job.package
            && !rel.split('/').any(|p| p == "..")
            && run_dir.join(&rel).is_file();
        if !ok {
            return Err(format!("Replacement {n}: `{}` is not a Go file of package {}.", e.file, job.package));
        }
        if e.old.is_empty() {
            return Err(format!("Replacement {n}: the text to replace is empty."));
        }
        if !texts.contains_key(&rel) {
            let t = read(&run_dir.join(&rel))?;
            texts.insert(rel.clone(), (t.clone(), t));
        }
        let Some((_, cur)) = texts.get_mut(&rel) else {
            return Err(format!("Replacement {n}: `{rel}` could not be read."));
        };
        let count = cur.matches(&e.old).count();
        if count != 1 {
            return Err(format!(
                "Replacement {n}: the text to replace occurs {count} times in {rel} (it must occur exactly once, as the \
                 file is now in this folder)."
            ));
        }
        *cur = cur.replacen(&e.old, &e.new, 1);
    }
    let mine = format!("func {}", place.id);
    let mut p = Proposal::default();
    for (rel, (before, after)) in &texts {
        if before == after {
            continue;
        }
        let (b, a) = (items_by_key(go, before), items_by_key(go, after));
        let keys: BTreeSet<&String> = b.keys().chain(a.keys()).collect();
        for k in keys {
            if *rel == place.file && **k == mine {
                continue;
            }
            if b.get(k) != a.get(k) {
                let what = if !b.contains_key(k) {
                    "adds"
                } else if !a.contains_key(k) {
                    "removes"
                } else {
                    "changes"
                };
                return Err(format!(
                    "Your change {what} `{k}` in {rel}, outside your place. A shared item is a join; only a planner adds \
                     one. Change only `{}`, and keep every other item of the package as it is.",
                    place.id
                ));
            }
        }
        if *rel == place.file && !a.contains_key(&mine) {
            return Err(format!("After your change, `{}` is no longer found as a function in {rel}.", place.id));
        }
        if between_items(go, before) != between_items(go, after) {
            p.outside.push(format!("{rel}: text between the items changed (imports or comments)"));
        }
        p.texts.insert(rel.clone(), after.clone());
    }
    if p.texts.is_empty() {
        return Err("Your replacements change nothing.".to_owned());
    }
    Ok(p)
}

/// The texts written into the check copy: the run's view of each place file (with `texts` over it), where every
/// place other than `current` that has not landed is given the commit's text.
pub fn check_texts(go: &Go, job: &Job, run_dir: &Path, landed: &BTreeSet<String>, current: &str, texts: &BTreeMap<String, String>) -> Res<Vec<(String, String)>> {
    let files: BTreeSet<&String> = texts.keys().chain(job.places.iter().map(|p| &p.file)).collect();
    let mut out = Vec::new();
    for f in files {
        let mut t = match texts.get(f) {
            Some(t) => t.clone(),
            None => read(&run_dir.join(f))?,
        };
        for p in job.places.iter().filter(|p| p.file == *f && p.id != current && !landed.contains(&p.id)) {
            t = put_fn(go, &t, &p.id, &p.commit_text);
        }
        out.push((f.clone(), t));
    }
    Ok(out)
}

/// A step run, with its full output.
fn step(name: &str, argv: &[String], cwd: &Path, env: &[(String, String)], deadline: u64, out: &Path) -> Res<(Step, String)> {
    let mut s = run_one(name, argv, cwd, env, deadline, out)?;
    let text = read(out).unwrap_or_default();
    if !s.brief.starts_with("the run's time limit") {
        s.brief = gobrief(&text);
    }
    Ok((s, text))
}

/// The seam's check: every join's signature in `texts` (by file) equals the commit's.
fn seam(go: &Go, job: &Job, text_of: &dyn Fn(&str) -> Res<String>) -> Res<Step> {
    let t = Instant::now();
    let mut bad = Vec::new();
    for j in &job.joins {
        let src = text_of(&j.file)?;
        match find(go, &src, &j.word, &j.qual) {
            Some(i) if i.signature(&src) == j.signature => {}
            Some(i) => bad.push(format!(
                "the join `{} {}` in {} differs from the join as given:\n{}",
                j.word,
                j.qual,
                j.file,
                i.signature(&src)
            )),
            None => bad.push(format!("the join `{} {}` is no longer found in {}", j.word, j.qual, j.file)),
        }
    }
    let ok = bad.is_empty();
    Ok(Step {
        name: "seam".to_owned(),
        ms: u64::try_from(t.elapsed().as_millis()).unwrap_or(u64::MAX),
        ok,
        tail: bad.join("\n"),
        brief: if ok { String::new() } else { format!("{}\nA join is fixed; only a planner changes it.", bad.join("\n")) },
    })
}

/// The paths of the check copy and its build cache, and where outputs go.
struct Paths {
    check: PathBuf,
    cache: PathBuf,
    fmt: PathBuf,
    out: PathBuf,
}

fn paths(cfg: &Config) -> Paths {
    Paths {
        check: cfg.w("s2/check"),
        cache: cfg.w("s2/check-gocache"),
        fmt: cfg.w("s2/fmt"),
        out: cfg.w("s2/check-out.txt"),
    }
}

/// Makes the check copy from `from` and its build cache from the job's baseline; the milliseconds it took.
fn fresh(p: &Paths, from: &Path, gocache: &Path) -> Res<u64> {
    let t = Instant::now();
    remove(&p.check)?;
    remove(&p.cache)?;
    clone_dir(from, &p.check)?;
    cmd("chmod", &["-R", "u+w", &p.check.to_string_lossy()], None)?;
    if gocache.exists() {
        clone_dir(gocache, &p.cache)?;
    }
    Ok(u64::try_from(t.elapsed().as_millis()).unwrap_or(u64::MAX))
}

/// What the sorter made of one proposal.
#[derive(Debug, Clone)]
pub struct Sorted {
    /// The checks, in order, to the first failure.
    pub run: Run,
    /// The proposal's texts after the automatic fix (what lands when it passes).
    pub texts: BTreeMap<String, String>,
    /// Files the automatic fix changed.
    pub fixed_by_format: Vec<String>,
}

/// Runs the sorter's checks on a proposal, in the design's order, to the first failure.
#[allow(clippy::too_many_arguments)]
pub fn sort(cfg: &Config, go: &Go, job: &Job, run_dir: &Path, landed: &BTreeSet<String>, current: &str, prop: &Proposal, deadline: u64) -> Res<Sorted> {
    let p = paths(cfg);
    let t0 = now();
    let mut steps = Vec::new();
    let rels: Vec<String> = prop.texts.keys().cloned().collect();
    let done = |steps: Vec<Step>, texts: BTreeMap<String, String>, fixed: Vec<String>, clone_ms: u64| {
        let passed = steps.iter().all(|s| s.ok);
        Sorted { run: Run { clone_ms, steps, passed, t0, t1: now() }, texts, fixed_by_format: fixed }
    };
    // Syntax, then format and automatic fixes, on the proposal's files as the worker sees them.
    remove(&p.fmt)?;
    for (rel, text) in &prop.texts {
        write(&p.fmt.join(rel), text)?;
    }
    let mut argv = vec!["gofmt".to_owned(), "-e".to_owned(), "-l".to_owned()];
    argv.extend(rels.iter().cloned());
    let e = env(&p.cache);
    let (s, _) = step("syntax", &argv, &p.fmt, &e, deadline, &p.out)?;
    let ok = s.ok;
    steps.push(s);
    if !ok {
        return Ok(done(steps, prop.texts.clone(), Vec::new(), 0));
    }
    let mut argv = vec!["gofmt".to_owned(), "-w".to_owned()];
    argv.extend(rels.iter().cloned());
    let (s, _) = step("format and automatic fixes", &argv, &p.fmt, &e, deadline, &p.out)?;
    let ok = s.ok;
    steps.push(s);
    let mut texts = BTreeMap::new();
    let mut fixed = Vec::new();
    for (rel, before) in &prop.texts {
        let after = read(&p.fmt.join(rel))?;
        if after != *before {
            fixed.push(rel.clone());
        }
        texts.insert(rel.clone(), after);
    }
    if !ok {
        return Ok(done(steps, texts, fixed, 0));
    }
    // Build and types, then the tests, in the check copy.
    let clone_ms = fresh(&p, &job.tree, &job.gocache)?;
    let mut files = check_texts(go, job, run_dir, landed, current, &texts)?;
    for (rel, text) in &files {
        write(&p.check.join(rel), text)?;
    }
    let cwd = p.check.join(&job.module);
    // The import fix, an automatic fix of section 4.7, where the config names a fixer (step 3 on; step 2 had none).
    // It runs in the check copy, where the module is, and what it changes is what lands.
    if let Ok(fixer) = cfg.s("import_fix") {
        for rel in texts.keys().filter(|r| r.ends_with(".go")).cloned().collect::<Vec<_>>() {
            let argv = vec![fixer.clone(), "imports".to_owned(), "-w".to_owned(), p.check.join(&rel).to_string_lossy().into_owned()];
            let (mut s, _) = step("automatic fixes (imports)", &argv, &cwd, &e, deadline, &p.out)?;
            // A fixer that cannot run is no check: the build after it says what is wrong.
            s.ok = true;
            steps.push(s);
            let after = read(&p.check.join(&rel))?;
            if texts.get(&rel) != Some(&after) {
                if !fixed.contains(&rel) {
                    fixed.push(rel.clone());
                }
                for f in files.iter_mut().filter(|f| f.0 == rel) {
                    f.1 = after.clone();
                }
                texts.insert(rel, after);
            }
        }
    }
    let target = format!("./{}", job.pkg_rel);
    let plan: [(&str, Vec<String>); 2] = [
        ("build and types", vec!["go".into(), "vet".into(), target.clone()]),
        ("tests", vec!["go".into(), "test".into(), "-count=1".into(), "-timeout".into(), "10m".into(), target]),
    ];
    for (name, argv) in plan {
        let (s, _) = step(name, &argv, &cwd, &e, deadline, &p.out)?;
        let ok = s.ok;
        steps.push(s);
        if !ok {
            return Ok(done(steps, texts, fixed, clone_ms));
        }
    }
    let by_file: BTreeMap<String, String> = files.into_iter().collect();
    let text_of = |f: &str| by_file.get(f).cloned().map_or_else(|| read(&p.check.join(f)), Ok);
    steps.push(seam(go, job, &text_of)?);
    Ok(done(steps, texts, fixed, clone_ms))
}

/// A failure of the whole check traced to a place (or not).
fn trace(go: &Go, job: &Job, run_dir: &Path, output: &str) -> (Vec<Value>, Vec<String>) {
    let re = Regex::new(r"([\w./-]+\.go):(\d+):\d+").ok();
    let mut traced = Vec::new();
    let mut untraced = Vec::new();
    for l in output.lines() {
        let refs: Vec<(String, usize)> = re
            .as_ref()
            .map(|r| {
                r.captures_iter(l)
                    .filter_map(|c| Some((c.get(1)?.as_str().to_owned(), c.get(2)?.as_str().parse().ok()?)))
                    .collect()
            })
            .unwrap_or_default();
        if let Some(name) = l.trim_start().strip_prefix("--- FAIL: ") {
            untraced.push(format!("test {}", name.split_whitespace().next().unwrap_or_default()));
        }
        for (path, line) in refs {
            let file = if path.starts_with(&job.package) { path } else { format!("{}/{path}", job.module) };
            let text = read(&run_dir.join(&file)).unwrap_or_default();
            let hit = job.places.iter().filter(|p| p.file == file).find(|p| {
                find(go, &text, "func", &p.id).is_some_and(|i| (i.line..=i.last_line).contains(&line))
            });
            match hit {
                Some(p) => traced.push(json!({"place": p.id, "at": format!("{file}:{line}"), "line": l.trim()})),
                None => untraced.push(format!("{file}:{line}: {}", l.trim())),
            }
        }
    }
    (traced, untraced)
}

/// The whole check after the last place, on exactly the run's result (its folder: landed changes, and the places
/// that did not land as they were set back): every check in order, the format checked but not fixed. Gives the run
/// and the failures traced to places and not traced.
pub fn whole(cfg: &Config, go: &Go, job: &Job, run_dir: &Path, deadline: u64) -> Res<(Run, Vec<Value>, Vec<String>)> {
    let p = paths(cfg);
    let t0 = now();
    let clone_ms = fresh(&p, run_dir, &job.gocache)?;
    let e = env(&p.cache);
    let files: BTreeSet<String> = job.places.iter().map(|x| x.file.clone()).collect();
    let fmt = "out=$(gofmt -l \"$@\") || exit 1; [ -z \"$out\" ] || { echo \"not gofmt-formatted:\"; echo \"$out\"; exit 1; }";
    let mut syntax = vec!["gofmt".to_owned(), "-e".to_owned(), "-l".to_owned()];
    syntax.extend(files.iter().cloned());
    let mut format = vec!["sh".to_owned(), "-c".to_owned(), fmt.to_owned(), "format".to_owned()];
    format.extend(files.iter().cloned());
    let target = format!("./{}", job.pkg_rel);
    let module = p.check.join(&job.module);
    let plan: [(&str, Vec<String>, &Path); 4] = [
        ("syntax", syntax, &p.check),
        ("format", format, &p.check),
        ("build and types", vec!["go".into(), "vet".into(), target.clone()], &module),
        ("tests", vec!["go".into(), "test".into(), "-count=1".into(), "-timeout".into(), "10m".into(), target], &module),
    ];
    let mut steps = Vec::new();
    let mut traced = Vec::new();
    let mut untraced = Vec::new();
    for (name, argv, cwd) in plan {
        let (s, text) = step(name, &argv, cwd, &e, deadline, &p.out)?;
        let ok = s.ok;
        steps.push(s);
        if !ok {
            (traced, untraced) = trace(go, job, run_dir, &text);
            break;
        }
    }
    if steps.iter().all(|s| s.ok) {
        let text_of = |f: &str| read(&run_dir.join(f));
        let s = seam(go, job, &text_of)?;
        if !s.ok {
            untraced.push(s.brief.clone());
        }
        steps.push(s);
    }
    let passed = steps.iter().all(|s| s.ok);
    Ok((Run { clone_ms, steps, passed, t0, t1: now() }, traced, untraced))
}

/// The places' function texts with the parent's bodies, set back in `text` (every place of `quals` in this file).
fn set_back(go: &Go, text: &str, parent: &str, quals: &[&str]) -> Res<String> {
    let mut cuts: Vec<(usize, usize, String)> = Vec::new();
    for q in quals {
        let c = find(go, text, "func", q).ok_or_else(|| format!("`{q}` is not found at the commit"))?;
        let pi = find(go, parent, "func", q).ok_or_else(|| format!("`{q}` is not found in the parent"))?;
        cuts.push((c.head_end.saturating_sub(1), c.end, pi.body_of(parent).to_owned()));
    }
    cuts.sort_by_key(|(a, _, _)| std::cmp::Reverse(*a));
    let mut t = text.to_owned();
    for (a, z, body) in cuts {
        t = splice(&t, a, z, &body);
    }
    Ok(t)
}

/// The line of `needle` in `text` (1-based) when it occurs exactly once.
fn line_of_once(text: &str, needle: &str) -> Option<usize> {
    let mut hits = text.match_indices(needle);
    let (at, _) = hits.next()?;
    if hits.next().is_some() {
        return None;
    }
    Some(text.get(..at).unwrap_or_default().matches('\n').count().saturating_add(1))
}

/// `kit2 step2 prepare`: each job's fixed folder, site record, joins, reference and baseline build cache.
pub fn prepare(cfg: &Config) -> Res<String> {
    let go = Go::new()?;
    let all = read_json(&cfg.out("site/jobs.json"))?;
    let mut said = Vec::new();
    for jc in cfg.v.get("jobs").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
        let s = |k: &str| jc.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        let (id, commit, package, view) = (s("id"), s("commit"), s("package"), s("view"));
        let rec = all
            .as_array()
            .and_then(|a| {
                a.iter().find(|j| {
                    j.get("commit").and_then(Value::as_str) == Some(commit.as_str())
                        && j.get("package").and_then(Value::as_str) == Some(package.as_str())
                })
            })
            .ok_or_else(|| format!("{id}: {commit} {package} is not in site/jobs.json"))?;
        said.push(prepare_job(cfg, &go, &id, &commit, &package, &view, &jc_list(jc, "conventions"), rec)?);
    }
    Ok(said.join("\n"))
}

fn jc_list(v: &Value, k: &str) -> Vec<String> {
    v.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default()
}

/// One job's preparation.
#[allow(clippy::too_many_arguments)]
fn prepare_job(cfg: &Config, go: &Go, id: &str, commit: &str, package: &str, view: &str, conv: &[String], rec: &Value) -> Res<String> {
    let site = cfg.out(&format!("site/{id}"));
    let tree = PathBuf::from(rec.get("tree").and_then(Value::as_str).ok_or("jobs.json: no tree")?);
    let module = rec.get("module").and_then(Value::as_str).unwrap_or_default().to_owned();
    let pkg_rel = Path::new(package).strip_prefix(&module).map(|p| p.to_string_lossy().into_owned()).map_err(|e| e.to_string())?;
    let parent = format!("{commit}^");
    let places_rec: Vec<&Value> = rec
        .get("places")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter(|p| p.get(view).and_then(Value::as_bool) == Some(true)).collect())
        .unwrap_or_default();
    let g = |x: &Value, k: &str| x.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
    // The fixed folder: the commit's tree with the usable places set back to the parent's bodies.
    let fixed = cfg.w(&format!("s2/{id}/fixed"));
    std::fs::create_dir_all(cfg.w(&format!("s2/{id}"))).map_err(|e| e.to_string())?;
    let mut by_file: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for p in &places_rec {
        by_file.entry(g(p, "file")).or_default().push(g(p, "place"));
    }
    if !fixed.exists() {
        clone_dir(&tree, &fixed)?;
        cmd("chmod", &["-R", "u+w", &fixed.to_string_lossy()], None)?;
        for (file, quals) in &by_file {
            let c = read(&tree.join(file))?;
            let pt = git::show(&cfg.repo, &parent, file).ok_or_else(|| format!("{file} is not in the parent"))?;
            let q: Vec<&str> = quals.iter().map(String::as_str).collect();
            write(&fixed.join(file), &set_back(go, &c, &pt, &q)?)?;
        }
        cmd("chmod", &["-R", "a-w", &fixed.to_string_lossy()], None)?;
    }
    let (fixed_hash, nfiles) = tree_hash(&fixed)?;
    // Places, with the commit's text and the fixed folder's text and line.
    let mut places = Vec::new();
    let mut record_places = String::new();
    let mut refs = String::new();
    let mut all_diff = String::new();
    for p in &places_rec {
        let (file, q) = (g(p, "file"), g(p, "place"));
        let c = read(&tree.join(&file))?;
        let f = read(&fixed.join(&file))?;
        let ci = find(go, &c, "func", &q).ok_or_else(|| format!("`{q}` not at the commit"))?;
        let fi = find(go, &f, "func", &q).ok_or_else(|| format!("`{q}` not in the fixed folder"))?;
        let ctext = ci.text(&c).to_owned();
        let diff = udiff(&cfg.work, &file, &f, &put_fn(go, &f, &q, &ctext))?;
        write(&site.join(format!("reference/{}.diff", safe(&q))), &diff)?;
        refs.push_str(&diff);
        record_places.push_str(&format!("### `{q}`, {file}:{}\n\n```go\n{}\n```\n\n", fi.line, fi.text(&f)));
        places.push(json!({"id": q, "file": file, "line_fixed": fi.line, "commit_text": ctext}));
    }
    for file in by_file.keys() {
        all_diff.push_str(&udiff(&cfg.work, file, &read(&fixed.join(file))?, &read(&tree.join(file))?)?);
    }
    write(&site.join("reference/all.diff"), &all_diff)?;
    // Joins: the signature at the commit; the diff from the parent.
    let mut joins = Vec::new();
    let mut join_diff = String::new();
    let place_ids: BTreeSet<String> = places_rec.iter().map(|p| g(p, "place")).collect();
    for j in rec.get("joins").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
        let (word, qual, file) = (g(j, "kind"), g(j, "qual"), g(j, "file"));
        let c = read(&tree.join(&file))?;
        let ci = find(go, &c, &word, &qual).ok_or_else(|| format!("join `{qual}` not at the commit"))?;
        let pt = git::show(&cfg.repo, &parent, &file).unwrap_or_default();
        let pi = find(go, &pt, &word, &qual);
        // A function that is also a place: its header is the join and its body is the place's work.
        let shown = |i: &Item, src: &str| {
            if word == "func" && place_ids.contains(&qual) { i.signature(src).to_owned() } else { i.text(src).to_owned() }
        };
        let before = pi.as_ref().map(|i| shown(i, &pt)).unwrap_or_default();
        let after = shown(&ci, &c);
        join_diff.push_str(&format!("`{word} {qual}`, {file}:{}\n", ci.line));
        join_diff.push_str(&udiff(&cfg.work, &file, &format!("{before}\n"), &format!("{after}\n"))?);
        joins.push(json!({"word": word, "qual": qual, "file": file, "signature": ci.signature(&c), "new": pi.is_none()}));
    }
    write(&site.join("join.diff"), &join_diff)?;
    // Signatures: from 2-S1, each found again, once, in the fixed folder and re-read there (detail 3).
    let mut sigs = String::new();
    let mut seen = BTreeSet::new();
    for p in &places_rec {
        for s in p.get("signatures").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
            let (file, item, sig) = (g(s, "file"), g(s, "item"), g(s, "signature"));
            if !seen.insert((file.clone(), item.clone())) {
                continue;
            }
            let text = read(&fixed.join(&file))?;
            let line = line_of_once(&text, &sig).ok_or_else(|| format!("{id}: the signature of `{item}` is not found once in {file}"))?;
            let several = s.get("one_of_several").and_then(Value::as_str).map(|n| format!(" (one of several definitions of `{n}`)")).unwrap_or_default();
            sigs.push_str(&format!("### {item}, {file}:{line}{several}\n\n```go\n{sig}\n```\n\n"));
        }
    }
    let mut conventions = Vec::new();
    let mut conv_text = String::new();
    for f in conv {
        let path = fixed.join(f);
        if path.is_file() {
            conv_text.push_str(&format!("### {f}\n\n````\n{}\n````\n\n", read(&path)?.trim_end()));
            conventions.push(f.clone());
        }
    }
    if conventions.is_empty() {
        conv_text.push_str(
            "The repository states no conventions file at this commit. The conventions are the code shown above and the \
             code around the places in this folder.\n\n",
        );
    }
    let record = format!(
        "# Site record: package `{package}` (repository at {}, its places as they are now)\n\nMade by programs (`kit2 step2 \
         prepare`). The place texts and signatures below are exact copies of the files in this folder.\n\n## Places\n\n\
         {record_places}## Signatures of what the places use (cut out by a program, each checked against its source)\n\n{sigs}\
         ## Conventions\n\n{conv_text}## Checks\n\n{}\n## Account\n\n(empty)\n",
        commit.get(..9).unwrap_or_default(),
        checks_md(&module, &pkg_rel)
    );
    write(&site.join("record.md"), &record)?;
    // The baseline build cache: the checks at the commit, in the check copy, from an empty cache; they must pass.
    let p = paths(cfg);
    let gocache = cfg.w(&format!("s2/{id}/gocache-base"));
    let mut baseline = Value::Null;
    if !gocache.exists() {
        fresh(&p, &tree, Path::new("/nonexistent"))?;
        let e = env(&p.cache);
        let cwd = p.check.join(&module);
        let target = format!("./{pkg_rel}");
        let deadline = now().saturating_add(3_600_000);
        let mut steps = Vec::new();
        for (name, argv) in [
            ("build and types", vec!["go".to_owned(), "vet".to_owned(), target.clone()]),
            ("tests", vec!["go".into(), "test".into(), "-count=1".into(), "-timeout".into(), "10m".into(), target]),
        ] {
            let (s, _) = step(name, &argv, &cwd, &e, deadline, &p.out)?;
            if !s.ok {
                return Err(format!("{id}: the checks fail at the commit ({name}): {}", s.brief));
            }
            steps.push(json!({"name": s.name, "ms": s.ms}));
        }
        clone_dir(&p.cache, &gocache)?;
        baseline = json!(steps);
    }
    write_json(
        &site.join("job.json"),
        &json!({
            "id": id, "commit": commit, "package": package, "module": module, "pkg_rel": pkg_rel, "view": view,
            "tree": tree, "fixed": fixed, "fixed_hash": fixed_hash, "fixed_files": nfiles, "places": places,
            "joins": joins, "conventions": conventions, "gocache": gocache, "baseline": baseline,
            "kept_at_commit": rec.get("places").and_then(Value::as_array).map(|a| a.iter()
                .filter(|p| p.get(view).and_then(Value::as_bool) != Some(true)).map(|p| g(p, "place")).collect::<Vec<_>>()),
        }),
    )?;
    Ok(format!(
        "{id}: {} places, {} joins, fixed folder {fixed_hash} ({nfiles} files), record {} chars, conventions {:?}",
        places.len(),
        joins.len(),
        record.len(),
        conventions
    ))
}

/// The checks as the record states them.
pub fn checks_md(module: &str, pkg_rel: &str) -> String {
    format!(
        "In this order, run by a program; the first failure is sent back:\n\
         1. syntax: `gofmt -e` on the changed files;\n\
         2. format and automatic fixes: `gofmt -w` rewrites the changed files (the fix is applied, not sent back);\n\
         3. build and types: `go vet ./{pkg_rel}` in `{module}` (no downloads: `GOPROXY=off`, `GOFLAGS=-mod=readonly`);\n\
         4. tests: `go test -count=1 -timeout 10m ./{pkg_rel}` in `{module}`;\n\
         5. the seam: every join's signature is as the join states it.\n"
    )
}

/// A place name as a file name.
#[must_use]
pub fn safe(q: &str) -> String {
    q.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "package p\n\nimport \"fmt\"\n\ntype T struct{}\n\nfunc (t *T) A(x int) int {\n\treturn x\n}\n\nfunc B() {\n\tfmt.Println(1)\n}\n";

    fn job() -> Job {
        Job {
            id: "t".into(),
            commit: String::new(),
            package: "p".into(),
            module: String::new(),
            pkg_rel: String::new(),
            tree: PathBuf::new(),
            fixed: PathBuf::new(),
            fixed_hash: String::new(),
            places: vec![PlaceDef { id: "T.A".into(), file: "p/a.go".into(), commit_text: String::new() }],
            joins: Vec::new(),
            record: String::new(),
            join_diff: String::new(),
            conventions: Vec::new(),
            gocache: PathBuf::new(),
        }
    }

    fn dir() -> Result<PathBuf, String> {
        let d = std::env::temp_dir().join(format!("kit2-gosort-{}", std::process::id()));
        write(&d.join("p/a.go"), SRC)?;
        Ok(d)
    }

    #[test]
    fn a_change_inside_the_place_applies_and_one_outside_is_refused() -> Result<(), String> {
        let go = Go::new()?;
        let (j, d) = (job(), dir()?);
        let place = j.place("T.A")?.clone();
        let inside = Edit { file: "p/a.go".into(), old: "\treturn x\n".into(), new: "\treturn x + 1\n".into() };
        let p = apply(&go, &j, &d, &place, std::slice::from_ref(&inside))?;
        assert!(p.texts.get("p/a.go").is_some_and(|t| t.contains("x + 1")));
        assert!(p.outside.is_empty());
        let helper = Edit { file: "p/a.go".into(), old: "func B() {".into(), new: "func helper() {}\n\nfunc B() {".into() };
        let e = apply(&go, &j, &d, &place, &[inside.clone(), helper]).err().unwrap_or_default();
        assert!(e.contains("adds `func helper`") && e.contains("only a planner adds"), "{e}");
        let other = Edit { file: "p/a.go".into(), old: "fmt.Println(1)".into(), new: "fmt.Println(2)".into() };
        assert!(apply(&go, &j, &d, &place, &[other]).is_err());
        let import = Edit { file: "p/a.go".into(), old: "import \"fmt\"".into(), new: "import (\n\t\"fmt\"\n\t\"os\"\n)".into() };
        let p = apply(&go, &j, &d, &place, &[inside, import])?;
        assert_eq!(p.outside.len(), 1);
        let twice = Edit { file: "p/a.go".into(), old: "x".into(), new: "y".into() };
        assert!(apply(&go, &j, &d, &place, &[twice]).is_err());
        Ok(())
    }

    #[test]
    fn a_go_brief_keeps_locations_and_failed_tests() {
        let out = "# pkg\nvet: src/a.go:12:3: not enough arguments in call to f\n\thave (int)\n\twant (int, string)\nnoise\n--- FAIL: TestX (0.00s)\n    a_test.go:9: got 1\nFAIL\n";
        assert_eq!(
            gobrief(out),
            "vet: src/a.go:12:3: not enough arguments in call to f\n\thave (int)\n\twant (int, string)\n--- FAIL: TestX (0.00s)\n    a_test.go:9: got 1"
        );
    }

    #[test]
    fn a_set_back_keeps_the_header_and_takes_the_parents_body() -> Result<(), String> {
        let go = Go::new()?;
        let parent = SRC.replace("func (t *T) A(x int) int {\n\treturn x\n}", "func (t *T) A() int {\n\treturn 0\n}");
        let commit = SRC;
        let t = set_back(&go, commit, &parent, &["T.A"])?;
        assert!(t.contains("func (t *T) A(x int) int {\n\treturn 0\n}"));
        assert_eq!(line_of_once(SRC, "func B()"), Some(11));
        Ok(())
    }
}
