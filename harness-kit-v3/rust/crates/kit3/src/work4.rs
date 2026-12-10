//! Test step 4's pieces of work that do not depend on order (4-S4 to 4-S6), for both languages through `lang4::Code`:
//! a worker's proposal applied and its shared items refused (2-OD10), joins put in and taken out of a folder, a place
//! set back, an entry checked, the landing line's three-way merge and its classes (4-conflict), the near-name flag
//! (4-near-name), the marker (4-marker), the hand-back in one step with the earlier state kept (rule 18, 4-OD12), and
//! the words sessions are sent.

use crate::check::remove;
use crate::gosort::{Edit, Proposal};
use crate::job4::{Lang, Spec};
use crate::lang4::Code;
use crate::plan3::{BoxSpec, JoinSpec, Plan, PlaceSpec};
use crate::step2;
use crate::util::{Res, read, write};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

/// The marker a session leaves for an open question (lane 1; part 11: "a marker left in the code fails it").
pub(crate) const MARKER: &str = "KIT2-OPEN:";

/// A place found while working (section 6, "Found work").
#[derive(Debug, Clone)]
pub(crate) struct Found {
    pub(crate) file: String,
    pub(crate) word: String,
    pub(crate) qual: String,
    /// Its text as it is, or as the worker wanted it.
    pub(crate) text: String,
    /// What was seen.
    pub(crate) why: String,
    /// Its header is new or changed.
    pub(crate) header: bool,
}

impl Found {
    /// Its place key (a function's or method's `file#qual`; another item's `file#word qual`).
    pub(crate) fn key(&self, code: &Code) -> String {
        if self.word == code.func() { PlaceSpec::key_of(&self.file, &self.qual) } else { format!("{}#{} {}", self.file, self.word, self.qual) }
    }
}

/// A path a session wrote, from the repository root.
fn rel_of(root: &Path, file: &str) -> String {
    let prefix = format!("{}/", root.to_string_lossy());
    file.trim().trim_start_matches(&prefix).trim_start_matches("./").to_owned()
}

/// Every item of `src` by `word qual`, with its texts and headers joined (a name defined twice keeps both).
fn items_of(code: &Code, src: &str) -> BTreeMap<String, (String, String, String, String)> {
    let mut m: BTreeMap<String, (String, String, String, String)> = BTreeMap::new();
    for i in code.items(src) {
        let (w, q) = (code.word(i.kind).to_owned(), code.qual(&i));
        let e = m.entry(format!("{w} {q}")).or_insert_with(|| (w, q, String::new(), String::new()));
        e.2 = format!("{}{}\n", e.2, i.text(src));
        e.3 = format!("{}{}\n", e.3, code.header(src, &i));
    }
    m
}

/// `src` without its items' texts (what is left: imports, comments between items).
fn between_items(code: &Code, src: &str) -> String {
    let mut out = String::new();
    let mut at = 0usize;
    for i in code.items(src) {
        if i.start >= at {
            out.push_str(src.get(at..i.start).unwrap_or_default());
            at = i.end;
        }
    }
    out.push_str(src.get(at..).unwrap_or_default());
    out
}

/// The texts `edits` make of `root`'s files: each old text must occur exactly once; an empty old text creates a file
/// that does not exist. Gives (file, before, after).
pub(crate) fn replaced(root: &Path, edits: &[Edit], strict: bool) -> Result<BTreeMap<String, (String, String)>, String> {
    let mut texts: BTreeMap<String, (String, String)> = BTreeMap::new();
    for (k, e) in edits.iter().enumerate() {
        let n = k.saturating_add(1);
        let rel = rel_of(root, &e.file);
        if rel.is_empty() || rel.starts_with('/') || rel.split('/').any(|p| p == "..") {
            if strict {
                return Err(format!("Replacement {n}: `{}` is not a file of this folder.", e.file));
            }
            continue;
        }
        let path = root.join(&rel);
        if !texts.contains_key(&rel) {
            let t = read(&path).unwrap_or_default();
            texts.insert(rel.clone(), (t.clone(), t));
        }
        let Some((_, cur)) = texts.get_mut(&rel) else { continue };
        if e.old.is_empty() {
            if path.is_file() || !cur.is_empty() {
                if strict {
                    return Err(format!("Replacement {n}: the text to replace is empty, but {rel} exists already."));
                }
                continue;
            }
            cur.clone_from(&e.new);
            continue;
        }
        let count = cur.matches(&e.old).count();
        if count != 1 {
            if strict {
                return Err(format!("Replacement {n}: the text to replace occurs {count} times in {rel} (it must occur exactly once, as the file is now in this folder)."));
            }
            continue;
        }
        *cur = cur.replacen(&e.old, &e.new, 1);
    }
    Ok(texts)
}

/// Applies a worker's `edits` to `root`'s files (the site's view of the line). A place that is a whole file takes
/// replacements in its own file only. A function place may change its own item and the text between items (imports,
/// comments) of code files in its area; a change to any other item is refused (2-OD10: a shared item is a join).
pub(crate) fn apply(code: &Code, root: &Path, spec: &PlaceSpec, edits: &[Edit]) -> Result<Proposal, String> {
    let texts = replaced(root, edits, true)?;
    let mut p = Proposal::default();
    if spec.qual.is_empty() {
        for (rel, (_, after)) in texts {
            if rel != spec.file {
                return Err(format!("`{rel}` is not your place's file ({}).", spec.file));
            }
            p.texts.insert(rel, after);
        }
        return if p.texts.is_empty() { Err("Your replacements change nothing.".to_owned()) } else { Ok(p) };
    }
    let area = Code::area_of(&spec.file);
    let mine = format!("{} {}", code.func(), spec.qual);
    for (rel, (before, after)) in &texts {
        if !code.is_code(rel) || Code::area_of(rel) != area {
            return Err(format!("`{rel}` is not a {} file of your place's area ({area}).", code.name()));
        }
        if before == after {
            continue;
        }
        let (b, a) = (items_of(code, before), items_of(code, after));
        for k in b.keys().chain(a.keys()).collect::<BTreeSet<_>>() {
            if *rel == spec.file && *k == mine {
                continue;
            }
            if b.get(k).map(|x| &x.2) != a.get(k).map(|x| &x.2) {
                let what = if !b.contains_key(k) {
                    "adds"
                } else if !a.contains_key(k) {
                    "removes"
                } else {
                    "changes"
                };
                return Err(format!(
                    "Your change {what} `{k}` in {rel}, outside your place. A shared item is a join; only a planner adds one. Change only `{}`, and keep every other item as it is.",
                    spec.qual
                ));
            }
        }
        if *rel == spec.file && !a.contains_key(&mine) {
            return Err(format!("After your change, `{}` is no longer found in {rel}.", spec.qual));
        }
        if between_items(code, before) != between_items(code, after) {
            p.outside.push(format!("{rel}: text between the items changed (imports or comments)"));
        }
        p.texts.insert(rel.clone(), after.clone());
    }
    if p.texts.is_empty() {
        return Err("Your replacements change nothing.".to_owned());
    }
    Ok(p)
}

/// The items a refused proposal changed outside its place, as found places.
pub(crate) fn outside_items(code: &Code, root: &Path, spec: &PlaceSpec, edits: &[Edit]) -> Vec<Found> {
    let Ok(texts) = replaced(root, edits, false) else { return Vec::new() };
    let mut out = Vec::new();
    let mine = format!("{} {}", code.func(), spec.qual);
    for (file, (before, after)) in texts {
        if !code.is_code(&file) || before == after {
            continue;
        }
        let (b, a) = (items_of(code, &before), items_of(code, &after));
        for k in b.keys().chain(a.keys()).collect::<BTreeSet<_>>() {
            if file == spec.file && *k == mine {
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

/// Section 4.7's "format and automatic fixes" on a file the program wrote (a join in or out): Go's `gofmt -w` and the
/// import fix; Python's formatter. A fixer that cannot run is no check: the build after it says what is wrong.
pub(crate) fn tidy(code: &Code, spec: &Spec, import_fix: Option<&str>, root: &Path, file: &str, env: &[(String, String)]) {
    let path = root.join(file);
    if !code.is_code(file) || !path.is_file() {
        return;
    }
    let run = |argv: &[String], cwd: &Path| {
        let Some((p, rest)) = argv.split_first() else { return };
        let mut c = Command::new(p);
        c.args(rest).current_dir(cwd).env_clear().envs(env.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        if c.output().is_err() {}
    };
    let at = path.to_string_lossy().into_owned();
    match code.lang {
        Lang::Go => {
            run(&["gofmt".to_owned(), "-w".to_owned(), at.clone()], root);
            if let Some(fixer) = import_fix {
                let module = crate::step3::module_of(root, &Code::area_of(file)).map(crate::job4::module_name).unwrap_or_default();
                run(&[fixer.to_owned(), "imports".to_owned(), "-w".to_owned(), at], &root.join(module));
            }
        }
        Lang::Python if !spec.format.is_empty() => run(&[spec.format.clone(), vec![at]].concat(), root),
        Lang::Python => {}
    }
}

/// A join put into a folder, and what was there before (to take it out again).
#[derive(Debug, Clone)]
pub(crate) struct Applied {
    pub(crate) spec: JoinSpec,
    pub(crate) before: Option<String>,
}

/// Puts join `j` into `root` and tidies the file. A join that does not parse after it is applied is taken out again.
pub(crate) fn put_join(code: &Code, root: &Path, j: &JoinSpec, tidy_file: &dyn Fn(&Path, &str)) -> Res<Applied> {
    let path = root.join(&j.file);
    let whole = read(&path).ok();
    let before = if j.word == "file" { whole.clone() } else { whole.as_deref().and_then(|s| code.find(s, &j.word, &j.qual).map(|i| i.text(s).to_owned())) };
    code.apply_join(root, j)?;
    tidy_file(root, &j.file);
    if j.word != "file" && j.action != "remove" && code.is_code(&j.file) && code.find(&read(&path).unwrap_or_default(), &j.word, &j.qual).is_none() {
        match &whole {
            Some(t) => write(&path, t)?,
            None => std::fs::remove_file(&path).map_err(|e| e.to_string())?,
        }
        return Err(format!("join `{}` is not found as `{}` after it is applied (it does not parse as written)", j.id, j.key()));
    }
    Ok(Applied { spec: j.clone(), before })
}

/// Takes an applied join out of `root` again: what was there before comes back.
pub(crate) fn take_join(code: &Code, root: &Path, a: &Applied, tidy_file: &dyn Fn(&Path, &str)) -> Res<()> {
    let s = &a.spec;
    let path = root.join(&s.file);
    if s.word == "file" {
        return match &a.before {
            Some(t) => write(&path, t),
            None if path.is_file() => std::fs::remove_file(&path).map_err(|e| e.to_string()),
            None => Ok(()),
        };
    }
    let there = code.find(&read(&path).unwrap_or_default(), &s.word, &s.qual).is_some();
    let undo = |action: &str, text: &str| JoinSpec { action: action.to_owned(), text: text.to_owned(), ..s.clone() };
    match (&a.before, there) {
        (Some(t), true) => code.apply_join(root, &undo("change", t)).map(drop)?,
        (Some(t), false) => code.apply_join(root, &undo("add", t)).map(drop)?,
        (None, true) => code.apply_join(root, &undo("remove", "")).map(drop)?,
        (None, false) => {}
    }
    tidy_file(root, &s.file);
    Ok(())
}

/// A place set back in `root` to the fixed folder's text (a place that is a join's item gets the join's text).
pub(crate) fn set_back(code: &Code, root: &Path, fixed: &Path, p: &PlaceSpec, joins: &[JoinSpec]) -> Res<()> {
    let path = root.join(&p.file);
    let was = read(&fixed.join(&p.file)).ok();
    if p.qual.is_empty() {
        return match was {
            Some(t) => write(&path, &t),
            None if path.is_file() => std::fs::remove_file(&path).map_err(|e| e.to_string()),
            None => Ok(()),
        };
    }
    if let Some(j) = joins.iter().find(|j| j.word == code.func() && j.qual == p.qual && j.file == p.file) {
        return code.apply_join(root, &JoinSpec { action: "change".to_owned(), ..j.clone() }).map(drop);
    }
    let cur = read(&path).unwrap_or_default();
    let Some(i) = code.find(&cur, code.func(), &p.qual) else { return Ok(()) };
    let old = was.and_then(|f| code.find(&f, code.func(), &p.qual).map(|x| x.text(&f).to_owned()));
    let next = match old {
        Some(t) => crate::gosort::splice(&cur, i.start, i.end, &t),
        None => {
            let end = if cur.get(i.end..).is_some_and(|r| r.starts_with('\n')) { i.end.saturating_add(1) } else { i.end };
            crate::gosort::splice(&cur, i.start, end, "")
        }
    };
    write(&path, &next)
}

/// A worker's entry checked by a program (section 6: "checkable items only"): each item's `at` must name a file:line
/// in `root` or an item defined in the place's area; anything else is marked a hint. Gives the entry and its problems.
pub(crate) fn check_entry(code: &Code, root: &Path, area: &str, e: Option<&Value>) -> (Value, Vec<String>) {
    let Some(e) = e.filter(|v| v.is_object()) else { return (json!({"decided": [], "found": [], "half_done": []}), vec!["no entry".to_owned()]) };
    let mut names: BTreeSet<String> = BTreeSet::new();
    for f in code.files(root, area) {
        let src = read(&root.join(&f)).unwrap_or_default();
        names.extend(code.items(&src).into_iter().flat_map(|i| [i.name.clone(), code.qual(&i)]));
    }
    let mut problems = Vec::new();
    let mut out = serde_json::Map::new();
    for k in ["decided", "found", "half_done"] {
        let mut list = Vec::new();
        for i in e.get(k).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
            let at = i.get("at").and_then(Value::as_str).unwrap_or_default().trim().to_owned();
            let text = i.get("text").and_then(Value::as_str).unwrap_or_default().to_owned();
            let file_line = at.rsplit_once(':').is_some_and(|(f, l)| l.trim().parse::<usize>().is_ok_and(|n| read(&root.join(f.trim())).is_ok_and(|t| n >= 1 && t.lines().count() >= n)));
            let checked = if file_line || names.contains(at.trim_matches('`')) { "checked" } else { "hint" };
            if checked == "hint" {
                problems.push(format!("{k}: `{at}` names nothing a program can check"));
            }
            list.push(json!({"at": at, "text": text, "checked": checked}));
        }
        out.insert(k.to_owned(), Value::Array(list));
    }
    (Value::Object(out), problems)
}

// ---------------------------------------------------------------------------------------------------------------
// The landing line (part 8).
// ---------------------------------------------------------------------------------------------------------------

/// How a shared file merged (4-conflict).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Merged {
    /// The two changes touched different lines.
    Clean(String),
    /// Both sides only added lines at the same point: a list that combines (both kept, the line's first).
    Lists(String),
    /// A lock or sum file: the later writer's text stands.
    LastWriter(String),
    /// A true conflict (the merge's text with its markers, for a merger).
    Conflict(String),
}

/// A lock or sum file (4-conflict's last-writer case).
fn lock_file(file: &str) -> bool {
    let b = file.rsplit('/').next().unwrap_or(file);
    b == "go.sum" || b.ends_with(".lock") || b == "package-lock.json" || b == "yarn.lock" || b == "pnpm-lock.yaml"
}

/// `git merge-file -p` of `ours` (the line now) and `theirs` (the place's change) over `base` (what the place started
/// from), with extra flags. Gives the exit code and the text.
fn merge_file(scratch: &Path, base: &str, ours: &str, theirs: &str, flags: &[&str]) -> Res<(i32, String)> {
    std::fs::create_dir_all(scratch).map_err(|e| e.to_string())?;
    let (o, b, t) = (scratch.join("ours"), scratch.join("base"), scratch.join("theirs"));
    write(&o, ours)?;
    write(&b, base)?;
    write(&t, theirs)?;
    let mut c = Command::new("git");
    c.args(["merge-file", "-p", "-L", "line", "-L", "base", "-L", "change"]).args(flags).arg(&o).arg(&b).arg(&t);
    let out = c.output().map_err(|e| format!("git merge-file: {e}"))?;
    let code = out.status.code().unwrap_or(-1);
    if code < 0 {
        return Err(format!("git merge-file failed: {}", String::from_utf8_lossy(&out.stderr)));
    }
    Ok((code, String::from_utf8_lossy(&out.stdout).into_owned()))
}

/// The three-way merge of one shared file, classed (4-conflict). In every conflict hunk of a `diff3` merge an empty
/// base part means both sides only added lines.
pub(crate) fn merge3(scratch: &Path, file: &str, base: &str, ours: &str, theirs: &str) -> Res<Merged> {
    if ours == base {
        return Ok(Merged::Clean(theirs.to_owned()));
    }
    if theirs == base || theirs == ours {
        return Ok(Merged::Clean(ours.to_owned()));
    }
    let (code, text) = merge_file(scratch, base, ours, theirs, &["--diff3"])?;
    if code == 0 {
        return Ok(Merged::Clean(text));
    }
    if lock_file(file) {
        return Ok(Merged::LastWriter(theirs.to_owned()));
    }
    let mut only_adds = true;
    let mut in_base = false;
    for l in text.lines() {
        if l.starts_with("|||||||") {
            in_base = true;
        } else if l.starts_with("=======") {
            in_base = false;
        } else if in_base {
            only_adds = false;
        }
    }
    if only_adds {
        let (_, union) = merge_file(scratch, base, ours, theirs, &["--union"])?;
        return Ok(Merged::Lists(union));
    }
    Ok(Merged::Conflict(text))
}

/// The edit distance of two names (Levenshtein), stopping early past `cap`.
fn distance(a: &str, b: &str, cap: usize) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len().abs_diff(b.len()) > cap {
        return cap.saturating_add(1);
    }
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i.saturating_add(1)];
        for (j, cb) in b.iter().enumerate() {
            let del = prev.get(j.saturating_add(1)).copied().unwrap_or(usize::MAX).saturating_add(1);
            let ins = cur.get(j).copied().unwrap_or(usize::MAX).saturating_add(1);
            let sub = prev.get(j).copied().unwrap_or(usize::MAX).saturating_add(usize::from(ca != cb));
            cur.push(del.min(ins).min(sub));
        }
        prev = cur;
    }
    prev.last().copied().unwrap_or(usize::MAX)
}

/// New item names in `after` (against `before`) that are within edit distance 2 of a name in `known` without being
/// it (4-near-name): (new, near).
pub(crate) fn near_names(code: &Code, before: &str, after: &str, known: &BTreeSet<String>) -> Vec<(String, String)> {
    let old: BTreeSet<String> = code.items(before).into_iter().map(|i| i.name).collect();
    let mut out = Vec::new();
    for i in code.items(after) {
        if old.contains(&i.name) || known.contains(&i.name) {
            continue;
        }
        if let Some(k) = known.iter().find(|k| distance(&i.name, k, 2) <= 2) {
            out.push((i.name.clone(), k.clone()));
        }
    }
    out.sort();
    out.dedup();
    out
}

// ---------------------------------------------------------------------------------------------------------------
// The hand-back (part 11, rule 18).
// ---------------------------------------------------------------------------------------------------------------

/// The lines of `files` in `root` that hold the marker (4-marker), as `file:line`.
pub(crate) fn markers(root: &Path, files: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for f in files {
        for (n, l) in read(&root.join(f)).unwrap_or_default().lines().enumerate() {
            if l.contains(MARKER) {
                out.push(format!("{f}:{}: {}", n.saturating_add(1), l.trim()));
            }
        }
    }
    out
}

/// The files that differ between `a` and `b` (added, changed or removed), from `git diff --no-index`.
pub(crate) fn changed_files(a: &Path, b: &Path) -> Res<Vec<String>> {
    let out = Command::new("git")
        .args(["diff", "--no-index", "--name-only", "--no-renames"])
        .arg(a)
        .arg(b)
        .output()
        .map_err(|e| format!("git diff: {e}"))?;
    let (pa, pb) = (format!("{}/", a.to_string_lossy()), format!("{}/", b.to_string_lossy()));
    let mut files: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.trim().trim_start_matches(&pa).trim_start_matches(&pb).to_owned())
        .filter(|l| !l.is_empty() && !l.split('/').any(|p| p == ".git"))
        .collect();
    files.sort();
    files.dedup();
    Ok(files)
}

/// The result put into the user's code in one step, the earlier state kept (rule 18, 4-OD12): `files` (changed
/// between `fixed` and `line`) are written into a copy of `user`; a file the user changed since the parent is not
/// overwritten (the hand-back fails and says so); then `user` is renamed to `kept` and the copy takes its place.
pub(crate) fn hand_back(line: &Path, fixed: &Path, user: &Path, kept: &Path, next: &Path, files: &[String]) -> Res<Value> {
    let mut clash = Vec::new();
    for f in files {
        if read(&user.join(f)).ok() != read(&fixed.join(f)).ok() {
            clash.push(f.clone());
        }
    }
    if !clash.is_empty() {
        return Ok(json!({"handed_back": false, "why": "the user's code differs from the parent in files the result changes; nothing was written", "files": clash}));
    }
    remove(next)?;
    crate::check::clone_dir(user, next)?;
    for f in files {
        match read(&line.join(f)) {
            Ok(t) => write(&next.join(f), &t)?,
            Err(_) if next.join(f).is_file() => std::fs::remove_file(next.join(f)).map_err(|e| e.to_string())?,
            Err(_) => {}
        }
    }
    if kept.exists() {
        return Err(format!("{} exists already; the earlier state would be lost", kept.display()));
    }
    std::fs::rename(user, kept).map_err(|e| format!("{}: {e}", user.display()))?;
    std::fs::rename(next, user).map_err(|e| format!("{}: {e}", next.display()))?;
    Ok(json!({"handed_back": true, "files": files, "kept": kept}))
}

// ---------------------------------------------------------------------------------------------------------------
// The words sessions are sent.
// ---------------------------------------------------------------------------------------------------------------

/// What an area is called in this language.
const fn unit(code: &Code) -> &'static str {
    match code.lang {
        Lang::Go => "package folders (for files that are not Go, their folder)",
        Lang::Python => "folders (for files that are not Python, their folder)",
    }
}

/// The top planner's first message (part 4).
pub(crate) fn top_body(code: &Code, request: &str, map: &str) -> String {
    format!(
        "You are the top planner of one job in this repository (a planner by levels). You plan; you do not write code, \
         and your tools only read.\n\n## The request\n\n{}\n\n## Part of the map\n\n{map}\n\n## What you do\n\n\
         Fix the boxes of this job and what crosses their borders. Name every box: a part of the job with a border, as \
         one or more {}. Everything that crosses a border is a join: write every join exactly. Write the rules that \
         make places (\"every user of a name\"); a program lists those places. Name the places you can name directly. \
         Mark each join standard or doubtful (doubtful: no precedent in this codebase, an obstacle the map shows, or a \
         step applied to a large assembled change), and give the second route for a doubtful one: a doubtful join is \
         tried first and small, before anything is built on it. Mark a box too large for one write `large`: it gets its \
         own planner, at the same time as the other boxes. Name all boxes and borders now.\n\n{}",
        request.trim(),
        unit(code),
        code.plan_form()
    )
}

/// A box planner's first message.
pub(crate) fn box_body(code: &Code, request: &str, plan: &Value, b: &BoxSpec, map_part: &str) -> String {
    format!(
        "You are the planner of one box of a job in this repository (a planner by levels). You plan; you do not write \
         code, and your tools only read.\n\n## The request\n\n{}\n\n## The top plan\n\n```json\n{}\n```\n\n\
         ## Your box: `{}`\n\n{} (areas: {})\n\n## Part of the map: your box's areas\n\n{map_part}\n\n## What you do\n\n\
         Name your box's inner joins and its places, exactly, in the form below. Give only your box's part: joins whose \
         `boxes` are only `{}`, rules within it, places in it. A change you need at the border is not yours to write: put \
         it in `joins` with every box it crosses, and it goes to the top planner.\n\n{}",
        request.trim(),
        serde_json::to_string_pretty(plan).unwrap_or_default(),
        b.id,
        b.what,
        b.packages.join(", "),
        b.id,
        code.plan_form()
    )
}

/// A finding sent to a planner (section 6: a finding that touches a join goes to the box's planner).
pub(crate) fn finding_body(code: &Code, fid: &str, finding: &str, plan: &Value) -> String {
    format!(
        "A finding for your plan (`{fid}`).\n\n{finding}\n\n## The plan as it is now\n\n```json\n{}\n```\n\n\
         Answer with a change to the plan, in the same form: give only what changes; a join with an existing id \
         replaces it; `drop_joins` and `drop_places` remove; answer the finding in `decisions` with `finding` \
         `{fid}`. If you change nothing, give empty lists and say why in `decisions`.\n\n{}",
        serde_json::to_string_pretty(plan).unwrap_or_default(),
        code.plan_form()
    )
}

/// The joins a place is given (those of its box), exactly, each with its state.
pub(crate) fn joins_md(plan: &Plan, applied: &BTreeSet<String>, box_id: &str, ext: &str) -> String {
    let mut r = String::new();
    for j in plan.joins.iter().filter(|j| j.boxes.iter().any(|b| b == box_id)) {
        let state = if applied.contains(&j.id) {
            "in the code now"
        } else if j.stage == "last" {
            "applied by the program after the places (the old interface goes away then)"
        } else {
            "not applied yet"
        };
        let item = if j.word == "file" { "the whole file".to_owned() } else { format!("`{} {}`", j.word, j.qual) };
        let doubt = if j.doubtful { format!(" Doubtful; second route: {}.", j.second_route) } else { String::new() };
        r.push_str(&format!("- `{}`: {} {item} in {} ({state}). Each place keeps: {}.{doubt}\n", j.id, j.action, j.file, j.check));
        if !j.text.trim().is_empty() {
            let lang = if j.file.ends_with(&format!(".{ext}")) { ext } else { "" };
            r.push_str(&format!("```{lang}\n{}\n```\n", j.text.trim_end()));
        }
    }
    if r.is_empty() { "(no join is given for this box)\n".to_owned() } else { r }
}

/// The checks a place must pass, in the sorter's order (section 4.7), in this language's words.
pub(crate) fn checks_md(code: &Code, spec: &Spec, place_file: &str) -> String {
    if !code.is_code(place_file) {
        return format!("The kit brings no check for a file that is not {} beyond applying your change (A13).", code.name());
    }
    let area = Code::area_of(place_file);
    match code.lang {
        Lang::Go => format!(
            "The checks, in order: syntax (`gofmt -e`); format and automatic fixes (`gofmt -w`, then the import fix); \
             build and types (`go vet` of package `{area}`); the tests of that package{}; the seam's check (every join's \
             header as given).",
            if spec.no_tests { " (this repository has none: the kit brings syntax, build and the seams only)" } else { "" }
        ),
        Lang::Python => format!(
            "The checks, in order: syntax (Python's parser); format and automatic fixes ({}); types ({}); the test files \
             that use a name your change touches; the seam's check (every join's header as given).",
            if spec.format.is_empty() { "none in this repository" } else { "the repository's formatter, black" },
            if spec.types.is_empty() { "none in this repository" } else { "mypy with the repository's settings" }
        ),
    }
}

/// The worker's answer form, with the answer for a place that needs no change (a rule over-reports).
pub(crate) fn form4() -> String {
    format!(
        "{}\n\nIf your place needs no change for the request (a rule lists every user of a name, and some need \
         nothing), answer `{{\"edits\": [], \"no_change\": \"<why>\", \"entry\": {{...}}}}`: the program checks the \
         place as it is.",
        step2::FORM
    )
}

/// A worker's message: the joins, the entries at its site, its place with its exact text, the checks, the rule on
/// shared items, an account, and the form.
#[allow(clippy::too_many_arguments)]
pub(crate) fn worker_body(code: &Code, spec: &PlaceSpec, text: Option<(usize, &str)>, joins: &str, entries: &str, checks: &str, account: &str) -> String {
    let at = match (spec.qual.is_empty(), text) {
        (true, _) => format!("the file `{}` (if it does not exist yet, create it with one replacement whose `old` is empty)", spec.file),
        (false, None) => format!("`{}` in {} (not in the code yet: add it)", spec.qual, spec.file),
        (false, Some((line, t))) => format!("`{}` in {}, starting at line {line}, as it is now:\n\n```{}\n{t}\n```\n", spec.qual, spec.file, code.ext()),
    };
    format!(
        "You are a worker for one place in this repository. Propose a change; do not write any file (your tools only read).\n\n\
         The joins: shared decisions a planner made. Only a planner changes them.\n\n{joins}\n{entries}\
         Each place must pass the site's checks. {checks}\n\nYour place: {at}\nWhat to change here, as the planner wrote \
         it: {}\n\nChange this place, and only this place, so that it fits the joins and passes the checks. A shared item \
         (a {} at the top level of a file) is a join: do not add, remove or change one outside your place. If your place \
         needs one, propose it with your change: the program holds the change and sends the item to the planner, or adds \
         it as a place of its own.\n\n{account}{}",
        spec.what,
        if code.lang == Lang::Go { "function, type, variable or constant" } else { "function, class or variable" },
        form4()
    )
}

/// A lens's message (part 10): one angle, on landed work, against the request.
pub(crate) fn lens_body(request: &str, conv: &[String], scope: &str, places: &str, diff: &str) -> String {
    let conv = if conv.is_empty() { "none is stated".to_owned() } else { conv.join(", ") };
    format!(
        "You are a lens: a second look at landed work, from one angle. You share no context with the planners and \
         workers who made it. Do not change anything (your tools only read).\n\n## The request\n\n{}\n\n\
         Your angle: coherence. Do the landed changes of {scope} agree with each other (the same decision made the same \
         way at every place where it applies), with the request, and with the site's conventions (the code around the \
         places, and the repository's stated rules: {conv})?\n\n## The places\n\n{places}\n\
         ## The landed changes (the kit's line against the folder before the work)\n\n```diff\n{diff}```\n\n\
         List every fault you find from your angle. Give each finding the place it is at and one severity:\n\
         - defect: behaviour differs from what the request needs, for an input or call path the callers can reach;\n\
         - quality issue: behaviour is right, but the change is inconsistent with the other places or the conventions, \
         or needlessly complex;\n- observation: worth noting; affects neither.\n\n\
         Answer with one fenced block tagged json, and nothing after it:\n\n```json\n{{\"findings\": [{{\"place\": \"<a \
         place's key as listed, or \\\"\\\" for several>\", \"severity\": \"defect | quality issue | observation\", \"at\": \
         \"<file:line>\", \"note\": \"...\"}}]}}\n```",
        request.trim()
    )
}

/// A fresh reader's message (the first design, 4-OD8): `what` (the joins, or the whole change) read against the
/// request by a session that wrote none of it. The findings form is the lens's.
pub(crate) fn reader_body(request: &str, conv: &[String], scope: &str, what: &str) -> String {
    let conv = if conv.is_empty() { "none is stated".to_owned() } else { conv.join(", ") };
    format!(
        "You are a fresh reader: you wrote none of what you read, and you share no context with those who did. Do not \
         change anything (your tools only read).\n\n## The request\n\n{}\n\nRead {scope} against the request. Does it \
         do what the request asks, no more and no less, at every place where it applies, and does it fit the code \
         around it and the repository's stated rules ({conv})?\n\n{what}\n\
         List every fault you find. Give each finding the place or join it is at and one severity:\n\
         - defect: behaviour differs from what the request needs, for an input or call path the callers can reach;\n\
         - quality issue: behaviour is right, but the change is inconsistent or needlessly complex;\n\
         - observation: worth noting; affects neither.\n\n\
         Answer with one fenced block tagged json, and nothing after it:\n\n```json\n{{\"findings\": [{{\"place\": \"<a \
         place's key or a join's id, or \\\"\\\" for several>\", \"severity\": \"defect | quality issue | observation\", \
         \"at\": \"<file:line>\", \"note\": \"...\"}}]}}\n```",
        request.trim()
    )
}

/// The acceptance session's message (gate 1, 4-acceptance): tests written from the request, by a session that writes
/// nothing else, each tied to the places it exercises.
pub(crate) fn acceptance_body(code: &Code, request: &str, plan: &Value, places: &str) -> String {
    let (lang_rule, name_rule) = match code.lang {
        Lang::Go => (
            "Each test file is a Go test file in the package folder of what it tests (its name ends in `_test.go`), in that package or its `_test` package, using only the standard library and what the module already requires.",
            "Name each file `kit2_accept_<n>_test.go` and each test function `TestKit2Accept<N>...`.",
        ),
        Lang::Python => (
            "Each test file is a pytest file in the repository's test folder, using only what the repository's tests already import.",
            "Name each file `tests/kit2_accept_<n>_test.py` and each test function `test_kit2_accept_<n>_...`.",
        ),
    };
    format!(
        "You write acceptance checks for one job in this repository, from the request alone, before any of the work is \
         done. You write nothing else: no part of the work, no change to existing files (your tools only read).\n\n\
         ## The request\n\n{}\n\n## The plan (joins and places)\n\n```json\n{}\n```\n\n## The places\n\n{places}\n\n\
         Write a few small tests that pass once the request is done as asked, and fail before. Test behaviour the \
         request states, through the joins as written; do not test what the request leaves open. {lang_rule} {name_rule} \
         Tie each test to the places it exercises (their keys as listed).\n\nAnswer with one fenced block tagged json, \
         and nothing after it:\n\n```json\n{{\"tests\": [{{\"file\": \"<path from the repository root>\", \"text\": \"<the \
         whole file>\", \"names\": [\"<each test function's name>\"], \"places\": [\"<place keys>\"], \"why\": \"<the \
         sentence of the request it checks>\"}}]}}\n```",
        request.trim(),
        serde_json::to_string_pretty(plan).unwrap_or_default()
    )
}

/// The probe's message (4-probe): the smallest place built on a doubtful join, written in a scratch copy.
pub(crate) fn probe_body(join: &str, body: &str) -> String {
    format!(
        "You probe a doubtful join before anything is built on it (part 4a): write the smallest place built on it, so \
         that the program can try it small, in a scratch copy. The join is in this folder already.\n\n{join}\n\n{body}"
    )
}

/// The merger's message (rule 16: a true conflict on a large place goes to a neutral merger session).
pub(crate) fn merger_body(file: &str, merged: &str, a: &str, b: &str) -> String {
    format!(
        "You merge two changes to one file of this repository. You made neither; both passed their checks alone. The \
         kit's line holds the first ({a}); the second ({b}) was made from an earlier state of the file. Keep what each \
         change does.\n\nThe file `{file}`, with the conflict marked (ours: the line; theirs: the second change; the \
         middle part: the text both started from):\n\n````\n{merged}\n````\n\nAnswer with one fenced block tagged json, \
         and nothing after it:\n\n```json\n{{\"text\": \"<the whole merged file>\", \"note\": \"<what you kept from each>\"}}\n```"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_are_classed_and_names_measured() -> Res<()> {
        let dir = std::env::temp_dir().join(format!("kit2-work4-{}", std::process::id()));
        assert_eq!(merge3(&dir, "x.go", "a\nb\nc\nd\ne\n", "a\nB\nc\nd\ne\n", "a\nb\nc\nd\nE\n")?, Merged::Clean("a\nB\nc\nd\nE\n".to_owned()));
        let base = "a\nb\nc\n";
        let lists = merge3(&dir, "x.go", base, "a\nb\nc\nd1\n", "a\nb\nc\nd2\n")?;
        assert_eq!(lists, Merged::Lists("a\nb\nc\nd1\nd2\n".to_owned()));
        assert_eq!(merge3(&dir, "go.sum", base, "a\nX\nc\n", "a\nY\nc\n")?, Merged::LastWriter("a\nY\nc\n".to_owned()));
        assert!(matches!(merge3(&dir, "x.go", base, "a\nX\nc\n", "a\nY\nc\n")?, Merged::Conflict(_)));
        assert_eq!(distance("Price", "Prices", 2), 1);
        assert!(distance("Price", "Total", 2) > 2);
        remove(&dir)?;
        Ok(())
    }

    #[test]
    fn a_marker_is_found_and_the_hand_back_keeps_the_earlier_state() -> Res<()> {
        let d = std::env::temp_dir().join(format!("kit2-handback-{}", std::process::id()));
        let (line, fixed, user, kept, next) = (d.join("line"), d.join("fixed"), d.join("user"), d.join("kept"), d.join("next"));
        write(&fixed.join("a.txt"), "old\n")?;
        write(&user.join("a.txt"), "old\n")?;
        write(&user.join("mine.txt"), "uncommitted\n")?;
        write(&line.join("a.txt"), &format!("new // {MARKER} check this\n"))?;
        let files = changed_files(&fixed, &line)?;
        assert_eq!(files, vec!["a.txt".to_owned()]);
        assert_eq!(markers(&line, &files).len(), 1);
        write(&line.join("a.txt"), "new\n")?;
        let v = hand_back(&line, &fixed, &user, &kept, &next, &files)?;
        assert_eq!(v.get("handed_back"), Some(&Value::Bool(true)));
        assert_eq!(read(&user.join("a.txt"))?, "new\n");
        assert_eq!(read(&user.join("mine.txt"))?, "uncommitted\n");
        assert_eq!(read(&kept.join("a.txt"))?, "old\n");
        write(&user.join("a.txt"), "changed by the user\n")?;
        remove(&kept)?;
        let v = hand_back(&line, &fixed, &user, &kept, &next, &files)?;
        assert_eq!(v.get("handed_back"), Some(&Value::Bool(false)));
        remove(&d)?;
        Ok(())
    }
}
