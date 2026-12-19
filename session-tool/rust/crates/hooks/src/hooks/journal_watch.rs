//! journal-watch: the port of `.claude/hooks/journal-watch.mjs`, run as `harness-hooks journal-watch` (unit
//! `l3-journal-watch`). Not ported before: written from the JavaScript and its test file.
//! Oracle: `node crates/hooks/oracle/run.mjs journal-watch` (the hook's `journal-watch.test.mjs` run against this
//! program) and the recorded payloads of FM-01.hooks.
//!
//! A `PostToolUse` hook for Bash and PowerShell. Every file under `library/journal` of the session's checkout and of
//! the clone must be in the state `tools/journal.mjs` last wrote, or, where the tool has not written it since HEAD
//! moved, the state HEAD holds (`tools/journal-rules.mjs`, `judgeFile`). A file in any other state is reported once
//! (exit 2, its text on standard error). The fast path is one stat per journal file against the sizes and times last
//! seen consistent (the seal's `known`); git runs only when one differs. An unreadable input, or an error of the watch
//! itself, lets the session go on and is logged to `journal-watch.jsonl`.
//!
//! The parts of `tools/journal-rules.mjs` the watch uses are ported here: `findCheckout`, `listJournal`, `headState`,
//! `headText`, the seal (`readSeal`, `checkoutOf`, `writeSeal`, `readCopy`), the lock, `judgeFile` and `lineDiff`.
//! The seal is shared with the JavaScript tool and the commit check, so it is read and written as `JSON.parse` and
//! `JSON.stringify` do: keys keep their order ([`Json`]), numbers are written as JavaScript writes them. SHA-256 and
//! git's SHA-1 blob id are computed here with std alone (FM-26).

use crate::shared::context::Context;
use crate::shared::guard;
use crate::shared::input::{self, Input};
use crate::shared::js;
use crate::shared::log::{self, Record};
use crate::shared::outcome::Outcome;
use crate::shared::paths;
use serde_json::Value;
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io::{Read, Write};
use std::num::FpCategory;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The hook's log file in the logs folder.
const LOG: &str = "journal-watch.jsonl";
/// The journal folder below a checkout, as git names it.
const JOURNAL: &str = "library/journal";
/// The seal, its copies and its lock, in the git common folder.
const SEAL: &str = "journal-seal.json";
const COPIES: &str = "journal-seal.d";
const LOCK: &str = "journal-seal.lock";
/// `STALE_MS` of journal-rules.mjs: 21 holds of `HOLD_MAX_MS` = 281 ms (t8-0104, t7-0603).
const STALE: Duration = Duration::from_millis(5_901);
/// `LOCK_WAIT_MS`: two stale periods.
const LOCK_WAIT: Duration = Duration::from_millis(11_802);
/// The wait between two tries at the lock or the rename.
const NAP: Duration = Duration::from_millis(50);
/// `execFileSync`'s `timeout` and `maxBuffer` for git.
const GIT_TIMEOUT: Duration = Duration::from_secs(30);
const GIT_MAX: usize = 1 << 28;
/// How deep `listJournal` walks, and how far `findCheckout` climbs.
const MAX_DEPTH: u32 = 8;
const MAX_CLIMB: u32 = 256;
/// How deep the seal's JSON may nest before it is taken as unreadable.
const MAX_NEST: u32 = 512;

/// An error of the watch itself: logged as `watch error: <text>` and the call let through.
#[derive(Debug, Clone, PartialEq, Eq)]
struct WatchError(String);

impl fmt::Display for WatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<std::io::Error> for WatchError {
    fn from(e: std::io::Error) -> Self {
        Self(e.to_string())
    }
}

type Result<T> = std::result::Result<T, WatchError>;

/// The hook's work for one call: it reads its input, environment and clock itself, as the JavaScript hook does, and
/// gives the outcome `main` ends with.
#[must_use]
pub fn entry(ctx: &Context) -> Outcome {
    run(ctx, input::read_stdin())
}

/// The hook on a given input.
fn run(ctx: &Context, input: Input) -> Outcome {
    let logs = ctx.logs();
    let j = match input {
        Input::Json(v) => v,
        Input::Unreadable => {
            note(&logs, "hook input unreadable", "", 0);
            return Outcome::Pass;
        }
    };
    if j.is_null() {
        // `j.hook_event_name` on null throws; Node exits 1.
        return Outcome::Fail(
            "TypeError: Cannot read properties of null (reading 'hook_event_name')".to_owned(),
        );
    }
    if j.get("hook_event_name").and_then(Value::as_str) != Some("PostToolUse") {
        return Outcome::Pass;
    }
    let rules = ctx.clone.join("tools").join("journal-rules.mjs");
    if !rules.is_file() {
        let why = format!(
            "Cannot find module '{}' imported from {}",
            rules.display(),
            ctx.hooks_dir().join("journal-watch.mjs").display()
        );
        note(
            &logs,
            "tools/journal-rules.mjs cannot be loaded: ",
            &why,
            200,
        );
        return Outcome::Pass;
    }
    match watch(ctx, &j, &logs) {
        Ok(reports) if reports.is_empty() => Outcome::Pass,
        Ok(reports) => Outcome::Refuse(reports.join("\n")),
        Err(e) => {
            note(&logs, "watch error: ", &e.to_string(), 300);
            Outcome::Pass
        }
    }
}

/// Logs `{ t, note: head + tail.slice(0, units) }`.
fn note(logs: &Path, head: &str, tail: &str, units: usize) {
    let mut text = js::utf16(head);
    text.extend(js::utf16(tail).into_iter().take(units));
    let rec = Record::new()
        .int("t", js::now_ms())
        .raw("note", js::quote_utf16(&text));
    log::append(logs, LOG, &rec);
}

/// A checkout: its real top folder, its key (forward slashes, lower case) and the git common folder.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Checkout {
    top: PathBuf,
    key: String,
    common: PathBuf,
}

/// A journal file as seen: `[size, mtimeMs]`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Stat {
    size: u64,
    mtime_ms: f64,
}

/// The journal files of a checkout in the order they were listed.
type Listing = Vec<(String, Stat)>;

fn stat_of<'a>(present: &'a Listing, rel: &str) -> Option<&'a Stat> {
    present.iter().find(|(r, _)| r == rel).map(|(_, s)| s)
}

/// The watch over the session's checkout and the clone's; the reports, one per file in a foreign state.
fn watch(ctx: &Context, j: &Value, logs: &Path) -> Result<Vec<String>> {
    let cwd = j
        .get("cwd")
        .and_then(Value::as_str)
        .filter(|c| !c.is_empty())
        .map(|c| paths::resolve(&ctx.cwd, &[c]));
    let mut tops: Vec<Checkout> = Vec::new();
    for dir in [cwd, Some(ctx.clone.clone())].into_iter().flatten() {
        if let Some(c) = find_checkout(&dir)
            && !tops.iter().any(|t| t.key == c.key)
        {
            tops.push(c);
        }
    }
    let own = find_checkout(&ctx.clone).map(|c| c.key);
    let mut reports = Vec::new();
    for ck in &tops {
        check(ck, j, logs, own.as_deref(), &mut reports)?;
    }
    Ok(reports)
}

/// A file found in a state the journal may not be in.
struct Bad {
    rel: String,
    judged: Judged,
    /// `String(entry.sha)` when the seal has a (truthy) entry for the file.
    entry_sha: Option<String>,
    diff: Diff,
}

/// The paths of `present` and of the seal's `known` whose size or time differ from what was last seen consistent.
fn changed(present: &Listing, c: &Json) -> Vec<String> {
    let known = c.get("known");
    let mut rels: Vec<String> = present.iter().map(|(r, _)| r.clone()).collect();
    if let Some(Json::Obj(fields)) = known {
        for (k, _) in fields {
            if !rels.contains(k) {
                rels.push(k.clone());
            }
        }
    }
    rels.into_iter()
        .filter(|rel| !same(stat_of(present, rel), known.and_then(|k| k.get(rel))))
        .collect()
}

/// `same(st && [st.size, st.mtimeMs], c.known[rel])`: both there, and the first two elements equal as JavaScript's
/// `===` compares numbers.
fn same(st: Option<&Stat>, seen: Option<&Json>) -> bool {
    let (Some(st), Some(seen)) = (st, seen.filter(|s| s.truthy())) else {
        return false;
    };
    let num = |i: usize| match seen.at(i) {
        Some(Json::Num(x)) => Some(js::number_to_string(*x)),
        _ => None,
    };
    num(0) == Some(st.size.to_string()) && num(1) == Some(js::number_to_string(st.mtime_ms))
}

/// One checkout: judge the files that changed, mark the seal, add a report for each foreign state.
fn check(
    ck: &Checkout,
    j: &Value,
    logs: &Path,
    own: Option<&str>,
    reports: &mut Vec<String>,
) -> Result<()> {
    let mut present = list_journal(&ck.top);
    if present.is_empty() {
        return Ok(());
    }
    let mut seal = read_seal(&ck.common);
    let mut todo = changed(&present, checkout_of(&mut seal, &ck.key)?);
    if todo.is_empty() {
        return Ok(());
    }
    if lock_held(&ck.common) {
        // An append is running: judge after it.
        drop(lock(&ck.common, LOCK_WAIT)?);
        present = list_journal(&ck.top);
        seal = read_seal(&ck.common);
        todo = changed(&present, checkout_of(&mut seal, &ck.key)?);
        if todo.is_empty() {
            return Ok(());
        }
    }
    let c = checkout_of(&mut seal, &ck.key)?;
    let (head, blobs) = head_state(&ck.top);
    let mut ok: Vec<String> = Vec::new();
    let mut bad: Vec<Bad> = Vec::new();
    for rel in todo {
        let buf = if stat_of(&present, &rel).is_some() {
            fs::read(ck.top.join(&rel)).ok()
        } else {
            None
        };
        let entry = c
            .get("files")
            .and_then(|f| f.get(&rel))
            .filter(|e| e.truthy());
        let judged = judge_file(
            &rel,
            buf.as_deref(),
            entry,
            blobs.get(&rel).map(String::as_str),
            head.as_deref(),
            || head_text(&ck.top, &rel),
        );
        if judged.ok {
            ok.push(rel);
            continue;
        }
        let mark = judged.sha.as_deref().unwrap_or("removed");
        if c.get("flagged").and_then(|f| f.get(&rel)) == Some(&Json::Str(mark.to_owned())) {
            continue; // reported already
        }
        let entry_sha = entry.map(|e| {
            e.get("sha")
                .map_or_else(|| "undefined".to_owned(), Json::to_js_string)
        });
        let sealed_now = entry.is_some_and(|e| head_is(e, head.as_deref()));
        let base = match &entry_sha {
            Some(sha) if sealed_now => read_copy(&ck.common, sha),
            _ => head_text(&ck.top, &rel),
        };
        let diff = line_diff(base.as_deref(), buf.as_deref());
        bad.push(Bad {
            rel,
            judged,
            entry_sha,
            diff,
        });
    }
    if let Some(held) = lock(&ck.common, LOCK_WAIT)? {
        let mut seal = read_seal(&ck.common);
        mark_seal(&mut seal, &ck.key, &present, &ok, &bad)?;
        write_seal(&ck.common, &seal)?;
        drop(held);
    }
    for b in &bad {
        reports.push(report(ck, own, b));
        let mut rec = Record::new().int("t", js::now_ms());
        rec = match j.get("session_id").and_then(Value::as_str) {
            Some(s) => rec.cut("session", s, 8),
            None => rec.null("session"),
        };
        if let Some(tool) = j.get("tool_name") {
            rec = rec.raw("tool", value_json(tool));
        }
        let rec = rec
            .str("rel", &b.rel)
            .str("why", b.judged.why)
            .int("lost", u64::try_from(b.diff.lost.len()).unwrap_or(u64::MAX))
            .int(
                "added",
                u64::try_from(b.diff.added.len()).unwrap_or(u64::MAX),
            );
        log::append(logs, LOG, &rec);
    }
    Ok(())
}

/// The seal, re-read under the lock, marked: files judged right are known at their present size and time and no
/// longer flagged; files in a foreign state are flagged with that state.
fn mark_seal(
    seal: &mut Json,
    key: &str,
    present: &Listing,
    ok: &[String],
    bad: &[Bad],
) -> Result<()> {
    let c = checkout_of(seal, key)?;
    for rel in ok {
        let known = c.obj_mut("known")?;
        match stat_of(present, rel) {
            Some(st) => set(
                known,
                rel,
                Json::Arr(vec![Json::Num(size_f64(st.size)), Json::Num(st.mtime_ms)]),
            ),
            None => known.retain(|(k, _)| k != rel),
        }
        c.obj_mut("flagged")?.retain(|(k, _)| k != rel);
    }
    for b in bad {
        let mark = b.judged.sha.clone().unwrap_or_else(|| "removed".to_owned());
        set(c.obj_mut("flagged")?, &b.rel, Json::Str(mark));
    }
    Ok(())
}

/// A file size as a JavaScript number (exact below 2^53, as in JavaScript).
fn size_f64(size: u64) -> f64 {
    let high = f64::from(u32::try_from(size >> 32).unwrap_or(u32::MAX));
    let low = f64::from(u32::try_from(size & 0xFFFF_FFFF).unwrap_or(0));
    high * 4_294_967_296.0 + low
}

/// The text of one report, as the JavaScript hook writes it.
fn report(ck: &Checkout, own: Option<&str>, b: &Bad) -> String {
    let d = &b.diff;
    let place = if own == Some(ck.key.as_str()) {
        b.rel.clone()
    } else {
        format!("{} (in {})", b.rel, ck.top.display())
    };
    let state = if b.judged.why == "removed" {
        "removed"
    } else {
        "changed"
    };
    let list = |xs: &[String]| {
        if xs.is_empty() {
            String::new()
        } else {
            let first: Vec<&str> = xs.iter().take(6).map(String::as_str).collect();
            format!(" ({})", first.join(", "))
        }
    };
    let copy = b.entry_sha.as_ref().map_or_else(String::new, |sha| {
        let mut name = sha.clone();
        name.push_str(".jsonl");
        format!(
            " The tool's last state of it is kept at {}; git holds the committed part.",
            ck.common.join(COPIES).join(name).display()
        )
    });
    let before = if b.entry_sha.is_none() && b.judged.why != "removed" {
        format!(
            " If these are records written before tools/journal.mjs existed (before 2026-11-24), the top session \
             adopts them once: node tools/journal.mjs --adopt {} (a dry run), then with --apply.",
            b.rel
        )
    } else {
        String::new()
    };
    format!(
        "journal watch (library/README.md rule 1): the last command left {place} {state} outside node \
         tools/journal.mjs: {} line(s) of its last good state gone or changed{}, {} line(s) added by another \
         route{}. The journal is only added to, and only through the tool.{copy}{before} Do not write the file \
         again by hand; tell the top session, which tells the owner (putting lines back or taking them out needs \
         his word, as in r57-0055). The commit check refuses the file as it is.",
        d.lost.len(),
        list(&d.lost),
        d.added.len(),
        list(&d.added)
    )
}

/// `JSON.stringify(v)` for a value of the input (strings exactly; other values as `serde_json` writes them).
fn value_json(v: &Value) -> String {
    match v {
        Value::String(s) => js::quote(s),
        other => serde_json::to_string(other).unwrap_or_else(|_| "null".to_owned()),
    }
}

// ---- checkouts ----

/// `findCheckout(dir)`: the nearest folder at or above `dir` holding `.git` (a folder, or a file naming the git
/// folder), or `None`.
fn find_checkout(dir: &Path) -> Option<Checkout> {
    let mut d = paths::normalize(dir);
    for _ in 0..MAX_CLIMB {
        let g = d.join(".git");
        match fs::metadata(&g) {
            Ok(m) if m.is_dir() => return Some(info(&d, &g)),
            Ok(m) if m.is_file() => {
                let text = fs::read(&g).map(|b| String::from_utf8_lossy(&b).into_owned());
                if let Some(target) = text.ok().as_deref().and_then(gitdir_of) {
                    let gitdir = paths::resolve(&d, &[&target]);
                    let common = fs::read(gitdir.join("commondir")).map_or_else(
                        |_| gitdir.clone(),
                        |b| paths::resolve(&gitdir, &[js::trim(&String::from_utf8_lossy(&b))]),
                    );
                    return Some(info(&d, &common));
                }
            }
            _ => {}
        }
        let up = d.parent()?.to_path_buf();
        if up == d {
            return None;
        }
        d = up;
    }
    None
}

fn real_or(p: &Path) -> PathBuf {
    guard::real_path(p).unwrap_or_else(|_| p.to_path_buf())
}

fn info(top: &Path, common: &Path) -> Checkout {
    let top = real_or(top);
    Checkout {
        key: paths::slashes(&top).to_lowercase(),
        top,
        common: real_or(common),
    }
}

/// `/^gitdir:\s*(.+?)\s*$/m.exec(text)[1]`: on the first line starting `gitdir:` that has something after it, the
/// rest trimmed of JavaScript white space; a rest of white space alone gives its last character, as the lazy group
/// does.
fn gitdir_of(text: &str) -> Option<String> {
    for line in text.split(['\n', '\r', '\u{2028}', '\u{2029}']) {
        let Some(rest) = line.strip_prefix("gitdir:") else {
            continue;
        };
        let trimmed = js::trim(rest);
        if !trimmed.is_empty() {
            return Some(trimmed.to_owned());
        }
        if let Some(last) = rest.chars().last() {
            return Some(last.to_string());
        }
    }
    None
}

/// `listJournal(top)`: every file under `library/journal`, its path from the top with forward slashes, in the order
/// the folders list them.
fn list_journal(top: &Path) -> Listing {
    let mut out = Vec::new();
    let root = JOURNAL.split('/').fold(top.to_path_buf(), |p, n| p.join(n));
    walk(&root, JOURNAL, 0, &mut out);
    out
}

fn walk(dir: &Path, rel: &str, depth: u32, out: &mut Listing) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let path = e.path();
        let mut child = rel.to_owned();
        child.push('/');
        child.push_str(&e.file_name().to_string_lossy());
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            if depth < MAX_DEPTH {
                walk(&path, &child, depth.saturating_add(1), out);
            }
            continue;
        }
        if let Ok(m) = fs::metadata(&path) {
            let mtime_ms = m.modified().map_or(0.0, ms_of);
            out.push((
                child,
                Stat {
                    size: m.len(),
                    mtime_ms,
                },
            ));
        }
    }
}

/// Node's `mtimeMs`: `sec * 1e3 + nsec / 1e6`, rounded as JavaScript rounds each step.
fn ms_of(t: SystemTime) -> f64 {
    let ms = |d: Duration| {
        let secs = f64::from(u32::try_from(d.as_secs()).unwrap_or(u32::MAX));
        secs * 1e3 + f64::from(d.subsec_nanos()) / 1e6
    };
    match t.duration_since(UNIX_EPOCH) {
        Ok(d) => ms(d),
        Err(e) => -ms(e.duration()),
    }
}

// ---- git ----

/// Runs `git -C <top> <args>` as `execFileSync` does (no window, standard error dropped, 30 s, 256 MB); its
/// standard output, or an error where `execFileSync` throws.
fn git(top: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(top)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    hide_window(&mut cmd);
    let mut child = cmd.spawn()?;
    let mut pipe = child
        .stdout
        .take()
        .ok_or_else(|| WatchError("git: no output pipe".to_owned()))?;
    let (tx, rx) = mpsc::channel();
    let reader = std::thread::Builder::new().spawn(move || {
        let mut buf = Vec::new();
        let read = pipe.read_to_end(&mut buf).map(|_| buf);
        tx.send(read).unwrap_or_default();
    })?;
    drop(reader);
    let Ok(read) = rx.recv_timeout(GIT_TIMEOUT) else {
        child.kill().unwrap_or_default();
        child.wait()?;
        return Err(WatchError("git: timed out".to_owned()));
    };
    let status = child.wait()?;
    let out = read?;
    if !status.success() {
        return Err(WatchError(format!("git {}: {status}", args.join(" "))));
    }
    if out.len() > GIT_MAX {
        return Err(WatchError("git: maxBuffer exceeded".to_owned()));
    }
    Ok(out)
}

#[cfg(windows)]
fn hide_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_window(_cmd: &mut Command) {}

/// `headState(top)`: HEAD's commit and the blob ids of its journal files.
fn head_state(top: &Path) -> (Option<String>, HashMap<String, String>) {
    let head = git(top, &["rev-parse", "-q", "--verify", "HEAD"])
        .ok()
        .map(|b| js::trim(&String::from_utf8_lossy(&b)).to_owned())
        .filter(|h| !h.is_empty());
    let mut blobs = HashMap::new();
    if head.is_some()
        && let Ok(out) = git(top, &["ls-tree", "-r", "-z", "HEAD", "--", JOURNAL])
    {
        for ln in String::from_utf8_lossy(&out).split('\0') {
            if let Some((blob, path)) = ls_tree_line(ln) {
                blobs.insert(path.to_owned(), blob.to_owned());
            }
        }
    }
    (head, blobs)
}

/// `/^\d+ blob ([0-9a-f]+)\t(.+)$/`: the blob id and the path of one `ls-tree` line.
fn ls_tree_line(ln: &str) -> Option<(&str, &str)> {
    let (mode, rest) = ln.split_once(' ')?;
    if mode.is_empty() || !mode.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (blob, path) = rest.strip_prefix("blob ")?.split_once('\t')?;
    let hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
    let line_end = |c: char| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}');
    if blob.is_empty() || !blob.bytes().all(hex) || path.is_empty() || path.contains(line_end) {
        return None;
    }
    Some((blob, path))
}

/// `headText(top, rel)`: the file's bytes at HEAD, or `None`.
fn head_text(top: &Path, rel: &str) -> Option<Vec<u8>> {
    let mut spec = "HEAD:".to_owned();
    spec.push_str(rel);
    git(top, &["show", &spec]).ok()
}

// ---- the seal ----

/// `readSeal(common)`: the seal, `{}` where it is missing or not JSON, with `version` 1 and `issued`, `lines` and
/// `checkouts` made objects where they are falsy.
fn read_seal(common: &Path) -> Json {
    let parsed = fs::read(common.join(SEAL))
        .ok()
        .and_then(|b| Json::parse(&String::from_utf8_lossy(&b)));
    let mut fields = match parsed {
        Some(Json::Obj(fields)) => fields,
        _ => Vec::new(),
    };
    set(&mut fields, "version", Json::Num(1.0));
    for k in ["issued", "lines", "checkouts"] {
        or_object(&mut fields, k);
    }
    Json::Obj(fields)
}

/// `checkoutOf(seal, key)`: the checkout's part of the seal, with `known`, `files` and `flagged` made objects where
/// they are falsy. Where JavaScript would throw (setting a field of a value that is not an object) it is an error.
fn checkout_of<'a>(seal: &'a mut Json, key: &str) -> Result<&'a mut Json> {
    let all = seal.obj_mut("checkouts")?;
    or_object(all, key);
    let c = all
        .iter_mut()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
        .ok_or_else(|| WatchError("the seal lost its checkout".to_owned()))?;
    let Json::Obj(fields) = c else {
        return Err(WatchError(format!(
            "TypeError: Cannot create property 'known' on the seal's checkout {key}"
        )));
    };
    for k in ["known", "files", "flagged"] {
        or_object(fields, k);
    }
    Ok(c)
}

/// `writeSeal(common, seal)`: written to `<seal>.<pid>.tmp` and renamed over the seal, retried 20 times.
fn write_seal(common: &Path, seal: &Json) -> Result<()> {
    let file = common.join(SEAL);
    let mut tmp_name = SEAL.to_owned();
    tmp_name.push('.');
    tmp_name.push_str(&std::process::id().to_string());
    tmp_name.push_str(".tmp");
    let tmp = common.join(tmp_name);
    fs::write(&tmp, seal.to_json())?;
    let mut tries = 0_u32;
    loop {
        match fs::rename(&tmp, &file) {
            Ok(()) => return Ok(()),
            Err(e) if tries >= 20 => {
                fs::remove_file(&tmp).unwrap_or_default();
                return Err(e.into());
            }
            Err(_) => {
                tries = tries.saturating_add(1);
                std::thread::sleep(NAP);
            }
        }
    }
}

/// `readCopy(common, sha)`.
fn read_copy(common: &Path, sha: &str) -> Option<Vec<u8>> {
    let mut name = sha.to_owned();
    name.push_str(".jsonl");
    fs::read(common.join(COPIES).join(name)).ok()
}

/// `lockHeld(common)`: the lock file exists and is younger than the stale age.
fn lock_held(common: &Path) -> bool {
    fs::metadata(common.join(LOCK))
        .and_then(|m| m.modified())
        .is_ok_and(|t| {
            SystemTime::now()
                .duration_since(t)
                .map_or(true, |age| age < STALE)
        })
}

/// The lock while held; dropping it removes the lock file (the JavaScript's `release`).
struct Lock(PathBuf);

impl Drop for Lock {
    fn drop(&mut self) {
        fs::remove_file(&self.0).unwrap_or_default();
    }
}

/// `lock(common, waitMs)`: the lock file made with exclusive create; a stale one is taken over; `None` after the
/// wait; an error other than "exists" is an error, as it throws in JavaScript.
fn lock(common: &Path, wait: Duration) -> Result<Option<Lock>> {
    let p = common.join(LOCK);
    let start = Instant::now();
    loop {
        match fs::OpenOptions::new().write(true).create_new(true).open(&p) {
            Ok(mut f) => {
                let now = i64::try_from(js::now_ms()).unwrap_or(i64::MAX);
                let line = format!(
                    "{} {}\n",
                    std::process::id(),
                    js::iso_string(now).unwrap_or_default()
                );
                f.write_all(line.as_bytes())?;
                return Ok(Some(Lock(p)));
            }
            Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => return Err(e.into()),
            Err(_) => {}
        }
        let stale = fs::metadata(&p).and_then(|m| m.modified()).is_ok_and(|t| {
            SystemTime::now()
                .duration_since(t)
                .is_ok_and(|age| age >= STALE)
        });
        if stale && fs::remove_file(&p).is_ok() {
            continue;
        }
        if start.elapsed() >= wait {
            return Ok(None);
        }
        std::thread::sleep(NAP);
    }
}

// ---- judging a file ----

/// What `judgeFile` returns.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Judged {
    ok: bool,
    sha: Option<String>,
    why: &'static str,
}

impl Judged {
    fn ok(sha: Option<String>) -> Self {
        Self {
            ok: true,
            sha,
            why: "",
        }
    }

    fn bad(sha: Option<String>, why: &'static str) -> Self {
        Self {
            ok: false,
            sha,
            why,
        }
    }
}

/// `entry.head === head` (`head` `None` is JavaScript's `null`).
fn head_is(entry: &Json, head: Option<&str>) -> bool {
    match (entry.get("head"), head) {
        (Some(Json::Str(a)), Some(b)) => a == b,
        (Some(Json::Null), None) => true,
        _ => false,
    }
}

/// `judgeFile(rel, buf, entry, headBlob, head, headBuf)`: whether the file's bytes (`None`: missing) are a state the
/// journal may be in: the state the tool last wrote, or HEAD's when HEAD has moved since the tool wrote it or the
/// tool never wrote it.
fn judge_file(
    rel: &str,
    buf: Option<&[u8]>,
    entry: Option<&Json>,
    head_blob: Option<&str>,
    head: Option<&str>,
    head_buf: impl FnOnce() -> Option<Vec<u8>>,
) -> Judged {
    let sealed_now = entry.is_some_and(|e| head_is(e, head));
    let Some(buf) = buf else {
        if head_blob.is_none() && !sealed_now {
            return Judged::ok(None);
        }
        return Judged::bad(None, "removed");
    };
    let sha = sha256_hex(buf);
    if entry.is_some_and(|e| e.get("sha") == Some(&Json::Str(sha.clone()))) {
        return Judged::ok(Some(sha));
    }
    if !rel.to_ascii_lowercase().ends_with(".jsonl") {
        return Judged::bad(Some(sha), "not a journal file");
    }
    if let Some(head_blob) = head_blob {
        let crlf = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
        let at_head =
            blob_sha(buf) == head_blob || head_buf().is_some_and(|hb| crlf(&hb) == crlf(buf));
        if at_head && sealed_now {
            return Judged::bad(Some(sha), "set back to the last commit");
        }
        if at_head {
            return Judged::ok(Some(sha));
        }
        return Judged::bad(Some(sha), "changed");
    }
    let why = if entry.is_some() { "changed" } else { "new" };
    Judged::bad(Some(sha), why)
}

/// What differs between a base text and the present one, by lines.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Diff {
    lost: Vec<String>,
    added: Vec<String>,
}

/// `linesOf(text)`: split at `\r?\n`, the empty piece after the last newline dropped.
fn lines_of(text: &str) -> Vec<&str> {
    let mut pieces: Vec<&str> = text.split('\n').collect();
    let last = pieces.len().saturating_sub(1);
    for (i, p) in pieces.iter_mut().enumerate() {
        if i < last {
            *p = p.strip_suffix('\r').unwrap_or(p);
        }
    }
    if pieces.last() == Some(&"") {
        pieces.pop();
    }
    pieces
}

/// `idOfLine(line)`: the id by JSON, else by the first `"id"\s*:\s*"([^"]+)"` the text holds.
fn id_of_line(line: &str) -> Option<String> {
    if let Some(Value::Object(o)) = input::parse_text(line)
        && let Some(Value::String(id)) = o.get("id")
    {
        return Some(id.clone());
    }
    line.match_indices("\"id\"").find_map(|(at, _)| {
        let rest = line.get(at.saturating_add(4)..)?;
        let rest = rest.trim_start_matches(js::is_space).strip_prefix(':')?;
        let rest = rest.trim_start_matches(js::is_space).strip_prefix('"')?;
        let (id, _) = rest.split_once('"')?;
        (!id.is_empty()).then(|| id.to_owned())
    })
}

/// A line's name in a report: its id, else `JSON.stringify(line.slice(0, 40))`.
fn name_of(line: &str) -> String {
    id_of_line(line)
        .filter(|id| !id.is_empty())
        .unwrap_or_else(|| {
            let mut units = js::utf16(line);
            units.truncate(40);
            js::quote_utf16(&units)
        })
}

/// The names of the lines of `from` that `against` does not hold, counted with repeats.
fn missing(from: &[&str], against: &[&str]) -> Vec<String> {
    let mut count: HashMap<&str, usize> = HashMap::new();
    for l in against {
        let n = count.entry(l).or_insert(0);
        *n = n.saturating_add(1);
    }
    let mut out = Vec::new();
    for l in from {
        match count.get_mut(l) {
            Some(n) if *n > 0 => *n = n.saturating_sub(1),
            _ => out.push(name_of(l)),
        }
    }
    out
}

/// `lineDiff(baseBuf, buf)`: the lines of the base missing from the present text, and the lines added.
fn line_diff(base: Option<&[u8]>, now: Option<&[u8]>) -> Diff {
    let text = |b: Option<&[u8]>| {
        b.map(|b| String::from_utf8_lossy(b).into_owned())
            .unwrap_or_default()
    };
    let (base_text, now_text) = (text(base), text(now));
    let (base, now) = (lines_of(&base_text), lines_of(&now_text));
    Diff {
        lost: missing(&base, &now),
        added: missing(&now, &base),
    }
}

// ---- JSON that keeps its key order ----

/// A JSON value as `JSON.parse` gives it and `JSON.stringify` writes it: object keys in their order, a repeated key
/// keeping its first place and its last value.
#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    /// `JSON.parse(text)`, or `None` where it throws.
    fn parse(text: &str) -> Option<Self> {
        let mut p = Parser { s: text, i: 0 };
        let v = p.value(0)?;
        p.ws();
        (p.i == text.len()).then_some(v)
    }

    /// `JSON.stringify(value)`.
    fn to_json(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Self::Num(x) if x.is_finite() => out.push_str(&js::number_to_string(*x)),
            Self::Num(_) => out.push_str("null"),
            Self::Str(s) => out.push_str(&js::quote(s)),
            Self::Arr(xs) => {
                out.push('[');
                for (i, x) in xs.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    x.write(out);
                }
                out.push(']');
            }
            Self::Obj(fields) => {
                out.push('{');
                for (i, (k, v)) in fields.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(&js::quote(k));
                    out.push(':');
                    v.write(out);
                }
                out.push('}');
            }
        }
    }

    /// JavaScript truthiness.
    fn truthy(&self) -> bool {
        match self {
            Self::Null => false,
            Self::Bool(b) => *b,
            Self::Num(x) => !matches!(x.classify(), FpCategory::Zero | FpCategory::Nan),
            Self::Str(s) => !s.is_empty(),
            Self::Arr(_) | Self::Obj(_) => true,
        }
    }

    /// `value[key]` for an object.
    fn get(&self, key: &str) -> Option<&Self> {
        match self {
            Self::Obj(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// `value[i]` for an array, or an object's key `"<i>"`.
    fn at(&self, i: usize) -> Option<&Self> {
        match self {
            Self::Arr(xs) => xs.get(i),
            Self::Obj(_) => self.get(&i.to_string()),
            _ => None,
        }
    }

    /// The object at `key` of this object, to change; an error where JavaScript would throw on setting a field.
    fn obj_mut(&mut self, key: &str) -> Result<&mut Vec<(String, Self)>> {
        let Self::Obj(fields) = self else {
            return Err(WatchError(format!(
                "TypeError: Cannot set properties of a non-object ({key})"
            )));
        };
        match fields.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v) {
            Some(Self::Obj(inner)) => Ok(inner),
            _ => Err(WatchError(format!(
                "TypeError: Cannot create property on the seal's {key}"
            ))),
        }
    }

    /// `String(value)`.
    fn to_js_string(&self) -> String {
        match self {
            Self::Null => "null".to_owned(),
            Self::Bool(b) => b.to_string(),
            Self::Num(x) => js::number_to_string(*x),
            Self::Str(s) => s.clone(),
            Self::Arr(xs) => xs
                .iter()
                .map(|x| {
                    if matches!(x, Self::Null) {
                        String::new()
                    } else {
                        x.to_js_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(","),
            Self::Obj(_) => "[object Object]".to_owned(),
        }
    }
}

/// `o[key] = v`: in place where the key is there, else at the end.
fn set(fields: &mut Vec<(String, Json)>, key: &str, v: Json) {
    match fields.iter_mut().find(|(k, _)| k == key) {
        Some(field) => field.1 = v,
        None => fields.push((key.to_owned(), v)),
    }
}

/// `o[key] ||= {}`.
fn or_object(fields: &mut Vec<(String, Json)>, key: &str) {
    let falsy = fields
        .iter()
        .find(|(k, _)| k == key)
        .is_none_or(|(_, v)| !v.truthy());
    if falsy {
        set(fields, key, Json::Obj(Vec::new()));
    }
}

/// A strict JSON reader (RFC 8259, as `JSON.parse`).
struct Parser<'a> {
    s: &'a str,
    i: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.s.as_bytes().get(self.i).copied()
    }

    fn bump(&mut self) {
        self.i = self.i.saturating_add(1);
    }

    fn ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.bump();
        }
    }

    fn eat(&mut self, word: &str) -> Option<()> {
        let rest = self.s.get(self.i..)?;
        rest.starts_with(word).then(|| {
            self.i = self.i.saturating_add(word.len());
        })
    }

    fn digits(&mut self) -> bool {
        let from = self.i;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.bump();
        }
        self.i > from
    }

    fn value(&mut self, depth: u32) -> Option<Json> {
        if depth > MAX_NEST {
            return None;
        }
        self.ws();
        match self.peek()? {
            b'{' => self.object(depth),
            b'[' => self.array(depth),
            b'"' => self.string().map(Json::Str),
            b't' => self.eat("true").map(|()| Json::Bool(true)),
            b'f' => self.eat("false").map(|()| Json::Bool(false)),
            b'n' => self.eat("null").map(|()| Json::Null),
            _ => self.number(),
        }
    }

    fn object(&mut self, depth: u32) -> Option<Json> {
        self.bump();
        let mut fields: Vec<(String, Json)> = Vec::new();
        self.ws();
        if self.peek() == Some(b'}') {
            self.bump();
            return Some(Json::Obj(fields));
        }
        loop {
            self.ws();
            if self.peek() != Some(b'"') {
                return None;
            }
            let key = self.string()?;
            self.ws();
            self.eat(":")?;
            let v = self.value(depth.saturating_add(1))?;
            set(&mut fields, &key, v);
            self.ws();
            match self.peek()? {
                b',' => self.bump(),
                b'}' => {
                    self.bump();
                    return Some(Json::Obj(fields));
                }
                _ => return None,
            }
        }
    }

    fn array(&mut self, depth: u32) -> Option<Json> {
        self.bump();
        let mut xs = Vec::new();
        self.ws();
        if self.peek() == Some(b']') {
            self.bump();
            return Some(Json::Arr(xs));
        }
        loop {
            xs.push(self.value(depth.saturating_add(1))?);
            self.ws();
            match self.peek()? {
                b',' => self.bump(),
                b']' => {
                    self.bump();
                    return Some(Json::Arr(xs));
                }
                _ => return None,
            }
        }
    }

    /// A string literal at the cursor, decoded (escapes through `serde_json`, lone surrogates mended).
    fn string(&mut self) -> Option<String> {
        let start = self.i;
        self.bump();
        let mut escaped = false;
        loop {
            match self.peek()? {
                b'"' => break,
                b'\\' => {
                    escaped = true;
                    self.bump();
                    self.bump();
                }
                c if c < 0x20 => return None,
                _ => self.bump(),
            }
        }
        self.bump();
        let raw = self.s.get(start..self.i)?;
        if !escaped {
            return raw.get(1..raw.len().saturating_sub(1)).map(str::to_owned);
        }
        match input::parse_text(raw)? {
            Value::String(s) => Some(s),
            _ => None,
        }
    }

    /// `-? (0 | [1-9][0-9]*) (. [0-9]+)? ([eE] [+-]? [0-9]+)?`.
    fn number(&mut self) -> Option<Json> {
        let start = self.i;
        if self.peek() == Some(b'-') {
            self.bump();
        }
        if self.peek() == Some(b'0') {
            self.bump();
        } else if !self.digits() {
            return None;
        }
        if self.peek() == Some(b'.') {
            self.bump();
            if !self.digits() {
                return None;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.bump();
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.bump();
            }
            if !self.digits() {
                return None;
            }
        }
        self.s
            .get(start..self.i)?
            .parse::<f64>()
            .ok()
            .map(Json::Num)
    }
}

// ---- hashing (FIPS 180-4) ----

const H256: [u32; 8] = [
    0x6a09_e667,
    0xbb67_ae85,
    0x3c6e_f372,
    0xa54f_f53a,
    0x510e_527f,
    0x9b05_688c,
    0x1f83_d9ab,
    0x5be0_cd19,
];

const K256: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// The message padded to whole 64-byte blocks: a 1 bit, zeros, and the length in bits, big-endian.
fn padded(data: &[u8]) -> Vec<u8> {
    let bits = u64::try_from(data.len())
        .unwrap_or(u64::MAX)
        .wrapping_mul(8);
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend_from_slice(&bits.to_be_bytes());
    m
}

/// The 16 big-endian words of a 64-byte block.
fn words(block: &[u8]) -> [u32; 16] {
    let mut w = [0_u32; 16];
    for (slot, four) in w.iter_mut().zip(block.as_chunks::<4>().0) {
        *slot = u32::from_be_bytes(*four);
    }
    w
}

fn hex(state: &[u32]) -> String {
    state.iter().map(|x| format!("{x:08x}")).collect()
}

/// `sha256(buf)` as lower-case hex. The message schedule is a window of 16 words: `w[0]` is the round's word.
fn sha256_hex(data: &[u8]) -> String {
    let mut h = H256;
    for block in padded(data).as_chunks::<64>().0 {
        let mut w = words(block);
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for &kt in &K256 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(kt)
                .wrapping_add(w[0]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(s0.wrapping_add(maj));
            // W[t+16] = σ1(W[t+14]) + W[t+9] + σ0(W[t+1]) + W[t]; then the window moves on by one.
            let sig0 = w[1].rotate_right(7) ^ w[1].rotate_right(18) ^ (w[1] >> 3);
            let sig1 = w[14].rotate_right(17) ^ w[14].rotate_right(19) ^ (w[14] >> 10);
            let next = sig1
                .wrapping_add(w[9])
                .wrapping_add(sig0)
                .wrapping_add(w[0]);
            w.rotate_left(1);
            w[15] = next;
        }
        for (s, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *s = s.wrapping_add(v);
        }
    }
    hex(&h)
}

/// SHA-1 as lower-case hex, with the same 16-word window.
fn sha1_hex(data: &[u8]) -> String {
    let mut h: [u32; 5] = [
        0x6745_2301,
        0xefcd_ab89,
        0x98ba_dcfe,
        0x1032_5476,
        0xc3d2_e1f0,
    ];
    for block in padded(data).as_chunks::<64>().0 {
        let mut w = words(block);
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for t in 0..80_u32 {
            let (f, k) = match t {
                0..=19 => ((b & c) | (!b & d), 0x5a82_7999),
                20..=39 => (b ^ c ^ d, 0x6ed9_eba1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc),
                _ => (b ^ c ^ d, 0xca62_c1d6),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[0]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
            let next = (w[13] ^ w[8] ^ w[2] ^ w[0]).rotate_left(1);
            w.rotate_left(1);
            w[15] = next;
        }
        for (s, v) in h.iter_mut().zip([a, b, c, d, e]) {
            *s = s.wrapping_add(v);
        }
    }
    hex(&h)
}

/// `blobSha(buf)`: git's blob id, SHA-1 of `blob <length>\0` and the bytes.
fn blob_sha(buf: &[u8]) -> String {
    let mut m = format!("blob {}\0", buf.len()).into_bytes();
    m.extend_from_slice(buf);
    sha1_hex(&m)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO_BLOCKS: &[u8] = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";

    #[test]
    fn sha256_matches_the_fips_examples() {
        assert_eq!(
            [sha256_hex(b"abc"), sha256_hex(TWO_BLOCKS)],
            [
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".to_owned(),
                "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1".to_owned()
            ]
        );
    }

    #[test]
    fn sha256_of_nothing_is_the_known_digest() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn sha1_matches_the_fips_examples() {
        assert_eq!(
            [sha1_hex(b"abc"), sha1_hex(TWO_BLOCKS)],
            [
                "a9993e364706816aba3e25717850c26c9cd0d89d".to_owned(),
                "84983e441c3bd26ebaae4aa1f95129e5e54670f1".to_owned()
            ]
        );
    }

    #[test]
    fn blob_ids_are_the_ones_git_gives() {
        assert_eq!(
            [blob_sha(b""), blob_sha(b"hello\n")],
            [
                "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391".to_owned(),
                "ce013625030ba8dba906f756967f9e9ca394464a".to_owned()
            ]
        );
    }

    #[test]
    fn lines_split_at_crlf_and_lf_but_not_a_lone_cr() {
        assert_eq!(lines_of("a\r\nb\rc\n"), vec!["a", "b\rc"]);
    }

    #[test]
    fn an_empty_text_has_no_lines() {
        assert!(lines_of("").is_empty());
    }

    #[test]
    fn a_broken_line_is_named_by_its_id_text() {
        assert_eq!(
            id_of_line(r#"{"id" : "r57-0104","kind":"#),
            Some("r57-0104".to_owned())
        );
    }

    #[test]
    fn a_line_without_an_id_is_named_by_its_first_40_units_quoted() {
        let line = r#"{"kind":"fact","claim":"a long claim that runs on past forty"}"#;
        assert_eq!(
            name_of(line),
            r#""{\"kind\":\"fact\",\"claim\":\"a long claim tha""#
        );
    }

    #[test]
    fn line_diff_counts_repeated_lines() {
        let d = line_diff(
            Some(b"{\"id\":\"a-0001\"}\n{\"id\":\"a-0001\"}\nx\n"),
            Some(b"{\"id\":\"a-0001\"}\ny\n"),
        );
        assert_eq!(
            d,
            Diff {
                lost: vec!["a-0001".to_owned(), "\"x\"".to_owned()],
                added: vec!["\"y\"".to_owned()]
            }
        );
    }

    #[test]
    fn gitdir_is_trimmed_and_a_blank_one_keeps_its_last_space() {
        assert_eq!(
            [
                gitdir_of("x\ngitdir:  ../w/x \r\n"),
                gitdir_of("gitdir:  \n")
            ],
            [Some("../w/x".to_owned()), Some(" ".to_owned())]
        );
    }

    #[test]
    fn ls_tree_lines_give_blob_and_path() {
        assert_eq!(
            ls_tree_line("100644 blob 0a1b\tlibrary/journal/x.jsonl"),
            Some(("0a1b", "library/journal/x.jsonl"))
        );
    }

    #[test]
    fn a_tree_line_is_not_a_blob() {
        assert_eq!(ls_tree_line("040000 tree 0a1b\tlibrary/journal"), None);
    }

    fn entry(sha: &str, head: Json) -> Json {
        Json::Obj(vec![
            ("sha".to_owned(), Json::Str(sha.to_owned())),
            ("head".to_owned(), head),
        ])
    }

    const REL: &str = "library/journal/a.jsonl";

    #[test]
    fn a_missing_file_head_holds_is_removed() {
        let j = judge_file(REL, None, None, Some("b1"), Some("h"), || None);
        assert_eq!(j.why, "removed");
    }

    #[test]
    fn a_missing_file_nobody_wrote_is_fine() {
        assert!(judge_file(REL, None, None, None, Some("h"), || None).ok);
    }

    #[test]
    fn the_state_the_tool_wrote_is_fine() {
        let e = entry(&sha256_hex(b"x\n"), Json::Str("h".to_owned()));
        assert!(judge_file(REL, Some(b"x\n"), Some(&e), None, Some("h"), || None).ok);
    }

    #[test]
    fn heads_state_after_the_tool_wrote_at_this_head_is_set_back() {
        let e = entry("other", Json::Null);
        let blob = blob_sha(b"x\n");
        let j = judge_file(REL, Some(b"x\n"), Some(&e), Some(&blob), None, || None);
        assert_eq!(j.why, "set back to the last commit");
    }

    #[test]
    fn heads_state_with_crlf_line_ends_is_fine() {
        let j = judge_file(
            REL,
            Some(b"x\r\ny\r\n"),
            None,
            Some("0000"),
            Some("h"),
            || Some(b"x\ny\n".to_vec()),
        );
        assert!(j.ok);
    }

    #[test]
    fn a_file_that_is_not_jsonl_is_not_a_journal_file() {
        let j = judge_file(
            "library/journal/a.txt",
            Some(b"x"),
            None,
            None,
            Some("h"),
            || None,
        );
        assert_eq!(j.why, "not a journal file");
    }

    #[test]
    fn a_file_neither_head_nor_the_tool_knows_is_new() {
        let j = judge_file(
            "library/journal/a.JSONL",
            Some(b"x"),
            None,
            None,
            Some("h"),
            || None,
        );
        assert_eq!(j.why, "new");
    }

    #[test]
    fn json_written_by_json_stringify_comes_back_byte_for_byte() {
        let text = r#"{"version":1,"z":{"b":[1764528000123.4568,12],"a":null},"s":"\u0001é\"","t":true,"e":[]}"#;
        assert_eq!(
            Json::parse(text).map(|j| j.to_json()),
            Some(text.to_owned())
        );
    }

    #[test]
    fn json_numbers_and_spaces_are_written_as_javascript_writes_them() {
        let got = Json::parse(" { \"a\" : 1.50 , \"b\" : -0 , \"c\" : 1e400 , \"a\" : 2 } ")
            .map(|j| j.to_json());
        assert_eq!(got, Some(r#"{"a":2,"b":0,"c":null}"#.to_owned()));
    }

    #[test]
    fn json_that_json_parse_refuses_is_refused() {
        let bad = [
            "01",
            "1.",
            ".5",
            "{\"a\":1,}",
            "[1 2]",
            "\"a\nb\"",
            "\u{feff}{}",
            "{} x",
        ];
        assert!(bad.iter().all(|t| Json::parse(t).is_none()));
    }

    #[test]
    fn a_seal_that_is_not_json_reads_as_empty_with_its_defaults() {
        let dir = std::env::temp_dir().join(format!("jw-seal-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap_or_default();
        fs::write(dir.join(SEAL), "not json").unwrap_or_default();
        let seal = read_seal(&dir);
        fs::remove_dir_all(&dir).unwrap_or_default();
        assert_eq!(
            seal.to_json(),
            r#"{"version":1,"issued":{},"lines":{},"checkouts":{}}"#
        );
    }

    #[test]
    fn a_checkout_gets_known_files_and_flagged_and_keeps_its_place() {
        let mut seal =
            Json::parse(r#"{"checkouts":{"k":{"files":{"f":1}},"m":0}}"#).unwrap_or(Json::Null);
        let made = checkout_of(&mut seal, "m").map(|c| c.to_json());
        assert_eq!(
            (made, seal.to_json()),
            (
                Ok(r#"{"known":{},"files":{},"flagged":{}}"#.to_owned()),
                r#"{"checkouts":{"k":{"files":{"f":1}},"m":{"known":{},"files":{},"flagged":{}}}}"#
                    .to_owned()
            )
        );
    }

    #[test]
    fn a_checkout_that_is_a_number_is_an_error() {
        let mut seal = Json::parse(r#"{"checkouts":{"k":5}}"#).unwrap_or(Json::Null);
        assert!(checkout_of(&mut seal, "k").is_err());
    }

    #[test]
    fn known_compares_size_and_time_as_javascript_numbers() {
        let st = Stat {
            size: 12,
            mtime_ms: 1_764_528_000_123.456_8,
        };
        let seen = Json::parse("[12.0,1764528000123.4568]");
        assert!(same(Some(&st), seen.as_ref()));
    }

    #[test]
    fn known_with_another_time_differs() {
        let st = Stat {
            size: 12,
            mtime_ms: 1_764_528_000_123.456_8,
        };
        let seen = Json::parse("[12,1764528000123.457]");
        assert!(!same(Some(&st), seen.as_ref()));
    }

    #[test]
    fn file_times_are_milliseconds_with_the_fraction() {
        let t = UNIX_EPOCH
            .checked_add(Duration::new(1_764_528_000, 123_456_700))
            .unwrap_or(UNIX_EPOCH);
        assert_eq!(js::number_to_string(ms_of(t)), "1764528000123.4568");
    }

    #[test]
    fn sizes_become_the_same_javascript_number() {
        assert_eq!(js::number_to_string(size_f64(5_000_000_123)), "5000000123");
    }

    #[test]
    fn a_null_input_fails_as_node_does() {
        let ctx = Context::from_parts(Vec::new(), None, &std::env::temp_dir());
        assert_eq!(run(&ctx, Input::Json(Value::Null)).parts().0, 1);
    }

    #[test]
    fn another_event_passes() {
        let ctx = Context::from_parts(Vec::new(), None, &std::env::temp_dir());
        let input = Input::Json(serde_json::json!({"hook_event_name": "PreToolUse"}));
        assert_eq!(run(&ctx, input), Outcome::Pass);
    }
}
