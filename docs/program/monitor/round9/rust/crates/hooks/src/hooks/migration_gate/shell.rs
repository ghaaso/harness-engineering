//! The migration gate's shell, git and floor rules (unit `l3-migration-gate-shell`): `namedIn`, `shellWrites`, the
//! `FM05` pattern, `levelOf`, the area keys and passes, `PROTECTED` and `inScope`, `gate`, `shellDecision`,
//! `switchTarget` and `gitDecision` of the JavaScript (`.claude/hooks/migration-gate.mjs` lines 210 to 309 and 399
//! to 500). Git is run as the JavaScript runs it (`execFileSync('git', ...)` with a time limit); a failed git call
//! counts as the JavaScript counts it.
//!
//! The regular expressions are plain matchers over characters (`scan`, FM-26: std only); each keeps its pattern's
//! leftmost-first, greedy result. The `*_at` functions take the clone (the JavaScript's `ROOT`: owner records,
//! pass tokens, the commit hook's folder) and the caller's whole state; the functions with the skeleton's
//! signatures find the clone with [`root`] and the state in the caller's state file.
//!
//! Oracle: the tests of `shell/tests.rs` run the cases of `shell/oracle.rs`, whose expected values
//! `shell/oracle-gen.mjs` wrote from the JavaScript functions on the same inputs.

mod git;
mod scan;

#[cfg(test)]
mod oracle;
#[cfg(test)]
mod tests;

use super::Decision;
use super::rules::Caller;
use crate::shared::context::Context;
use crate::shared::{js, paths};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The branches a migration commit or merge is gated on (rule 3, r58-0037).
pub const PROTECTED: [&str; 3] = ["bilal/rust-move", "bilal/build", "main"];

const RUST: &str = "docs/program/monitor/round9/rust";
const MIG: &str = "docs/program/monitor/round9/migration";
const CK: &str = "docs/program/monitor/round9/migration/checks";

/// One protected name a piece of shell text names (the JavaScript's `{cls, name}`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Named {
    /// Its class.
    pub class: super::Class,
    /// The name as the text gives it.
    pub name: String,
}

/// What `shellDecision` reads of its caller and the caller's state.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShellCaller {
    /// Its first prompt names the migration (`caller.migration`).
    pub migration: bool,
    /// It is a helper, not a session (`caller.agent`).
    pub agent: bool,
    /// Its kind of job, lower case (`caller.kind`).
    pub kind: String,
    /// Its first prompt (`caller.prompt`), searched for an owner record line.
    pub prompt: String,
    /// The error counts of its last cargo runs, one series per kind (`st.cargoErr`, r58-0044): a run with errors
    /// appends its count, a clean run empties its kind's series, at most 5 kept.
    pub cargo_err: BTreeMap<String, Vec<f64>>,
}

/// What `shellDecision` returns: the refusal, if any, and whether the call concerned the migration.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Verdict {
    /// Why the call is refused.
    pub why: Option<String>,
    /// The call touched a migration rule (`related`).
    pub related: bool,
}

/// The JavaScript's `ROOT`: `MIGRATION_GATE_ROOT` resolved, else the clone the program belongs to.
#[must_use]
pub fn root() -> PathBuf {
    match std::env::var("MIGRATION_GATE_ROOT") {
        Ok(v) if !v.is_empty() => paths::resolve(&paths::cwd(), &[&v]),
        _ => Context::from_env().clone,
    }
}

// ---- which protected files a command may write ----------------------------------------------------------------------

/// `namedIn(text, cwdLow, whole)`: the protected names a piece of shell text names.
fn named_in(root: &Path, text: &str, cw: &str, whole: &str) -> Vec<Named> {
    let t = scan::low(text);
    let c = scan::chars(&t);
    let ctx_mig = scan::low(whole).contains("round9/migration") || cw.contains("/round9/migration");
    let mut out = Vec::new();
    let mut push = |class, name: String| out.push(Named { class, name });
    for (pre, name) in scan::prefixed(&c, &scan::md_ends(&c)) {
        if pre.ends_with("round9/migration/")
            || (ctx_mig && (pre.is_empty() || pre == "./" || pre.ends_with("migration/")))
        {
            push(super::Class::Requirement, name);
        }
    }
    for (pre, _) in scan::prefixed(&c, &scan::baseline_ends(&c)) {
        if (pre.ends_with("migration/checks/")
            || (ctx_mig && (pre.ends_with("checks/") || cw.ends_with("/migration/checks"))))
            && root.join(CK).join("baseline.json").exists()
        {
            push(super::Class::Requirement, "checks/baseline.json".to_owned());
        }
    }
    for (pre, name) in scan::prefixed(&c, &scan::mjs_ends(&c)) {
        if pre.contains("checks/runs/") || pre.contains("checks/work/") {
            continue;
        }
        if pre.ends_with("migration/checks/")
            || (ctx_mig && pre.ends_with("checks/"))
            || (pre.is_empty() && cw.ends_with("/round9/migration/checks"))
        {
            push(super::Class::Check, format!("checks/{name}"));
        }
    }
    if let Some(h) = scan::harness_name(&c) {
        push(super::Class::Harness, h);
    }
    out
}

const CP_LIKE: [&str; 7] = ["cp", "copy", "copy-item", "cpi", "install", "ln", "rsync"];
const W_VERBS: [&str; 31] = [
    "tee",
    "truncate",
    "dd",
    "touch",
    "rm",
    "rmdir",
    "unlink",
    "shred",
    "mv",
    "patch",
    "set-content",
    "add-content",
    "out-file",
    "new-item",
    "move-item",
    "remove-item",
    "rename-item",
    "clear-content",
    "tee-object",
    "sc",
    "ac",
    "ni",
    "mi",
    "ri",
    "rni",
    "clc",
    "del",
    "erase",
    "ren",
    "move",
    "rd",
];
const GIT_W: [&str; 15] = [
    "checkout",
    "restore",
    "reset",
    "stash",
    "apply",
    "am",
    "mv",
    "rm",
    "clean",
    "switch",
    "merge",
    "pull",
    "cherry-pick",
    "revert",
    "rebase",
];
const LEAD: [&str; 11] = [
    "sudo", "command", "exec", "time", "nohup", "xargs", "env", "&", "(", "{", "!",
];

/// What `writes(seg)` returns: the whole segment, or one destination.
enum Target {
    All,
    Dest(String),
}

/// `writes(seg)`: whether a segment's verb writes, and where.
fn writes(seg: &str) -> Option<Target> {
    let w = scan::split_ws(seg);
    let lead = w
        .iter()
        .take_while(|x| scan::is_assignment(x) || LEAD.contains(&x.as_str()))
        .count();
    let words = w.get(lead..).unwrap_or(&[]);
    let first = words.first().map_or("", String::as_str);
    let base = first.rsplit('/').next().unwrap_or(first);
    let verb = base.strip_suffix(".exe").unwrap_or(base);
    if verb == "sed" {
        return (scan::has_i_flag(seg, false) || seg.contains("--in-place")).then_some(Target::All);
    }
    if verb == "perl" {
        return scan::has_i_flag(seg, true).then_some(Target::All);
    }
    if verb == "git" {
        let rest = words.get(1..).unwrap_or(&[]);
        let sub = rest.iter().enumerate().find(|&(k, x)| {
            let after_c = k
                .checked_sub(1)
                .and_then(|p| rest.get(p))
                .is_some_and(|p| p == "-c" || p == "-C");
            !x.starts_with('-') && !after_c
        });
        return sub
            .is_some_and(|(_, s)| GIT_W.contains(&s.as_str()))
            .then_some(Target::All);
    }
    if CP_LIKE.contains(&verb) {
        let d = words.iter().position(|x| x == "-destination");
        let dest = match d {
            Some(d) if d > 0 => words.get(scan::add(d, 1)).cloned().unwrap_or_default(),
            _ => words
                .iter()
                .rfind(|x| !x.starts_with('-'))
                .cloned()
                .unwrap_or_default(),
        };
        return Some(Target::Dest(dest));
    }
    W_VERBS.contains(&verb).then_some(Target::All)
}

const LANGS: [&str; 10] = [
    "node",
    "python",
    "python3",
    "py",
    "perl",
    "ruby",
    "deno",
    "bun",
    "pwsh",
    "powershell",
];
const WRITE_APIS: [&str; 20] = [
    "writefilesync",
    "appendfilesync",
    "createwritestream",
    "renamesync",
    "unlinksync",
    "rmsync",
    "copyfilesync",
    "cpsync",
    "truncatesync",
    "write_text",
    "write_bytes",
    "shutil.",
    "os.remove",
    "os.rename",
    "::writeall",
    "::appendall",
    "::delete",
    "::move",
    "::copy",
    "::replace",
];

/// The script-write test of `shellWrites`: a script language and a file-writing call in the text.
fn script_writes(text: &str) -> bool {
    let c = scan::chars(text);
    let lang = scan::word_runs(&c)
        .iter()
        .any(|&(a, b)| LANGS.contains(&scan::text(&c, a, b).as_str()));
    if !lang {
        return false;
    }
    let word_end = |w: &str| (0..c.len()).any(|i| scan::word_here(&c, i, w));
    let open_write = || {
        (0..c.len())
            .filter(|&i| scan::starts(&c, i, "open("))
            .any(|i| {
                let from = scan::add(i, 5);
                let stop = scan::run(&c, from, |ch| ch != ')');
                (from..stop).any(|k| {
                    scan::at(&c, k) == Some(',') && {
                        let q = scan::run(&c, scan::add(k, 1), scan::is_space);
                        matches!(scan::at(&c, q), Some('\'' | '"'))
                            && matches!(scan::at(&c, scan::add(q, 1)), Some('w' | 'a' | 'x' | '+'))
                    }
                })
            })
    };
    WRITE_APIS.iter().any(|a| text.contains(a))
        || word_end("writefile")
        || word_end("appendfile")
        || open_write()
}

/// `>>?\|?\s*(?:"([^"]*)"|'([^']*)'|([^\s;&|<>()]+))` at `i`: the target and the match's end.
fn redirect_target(c: &[char], i: usize) -> Option<(String, usize)> {
    let mut j = scan::add(i, 1);
    if scan::at(c, j) == Some('>') {
        j = scan::add(j, 1);
    }
    if scan::at(c, j) == Some('|') {
        j = scan::add(j, 1);
    }
    let j = scan::run(c, j, scan::is_space);
    if let Some(q @ ('"' | '\'')) = scan::at(c, j) {
        let e = scan::run(c, scan::add(j, 1), |ch| ch != q);
        if e < c.len() {
            return Some((scan::text(c, scan::add(j, 1), e), scan::add(e, 1)));
        }
    }
    let e = scan::run(c, j, |ch| {
        !(scan::is_space(ch) || matches!(ch, ';' | '&' | '|' | '<' | '>' | '(' | ')'))
    });
    (e > j).then(|| (scan::text(c, j, e), e))
}

/// `/^&\d?$|^\/dev\/null$|^nul$|^\$null$/`: a redirect target that is no file.
fn no_file(tg: &str) -> bool {
    let mut it = tg.chars();
    let amp = it.next() == Some('&')
        && it.next().is_none_or(|d| d.is_ascii_digit())
        && it.next().is_none();
    amp || ["/dev/null", "nul", "$null"].contains(&tg)
}

/// The JavaScript's `shellWrites(cmd, cwd)` with the clone given: the protected names the command may write.
#[must_use]
pub fn shell_writes_at(root: &Path, cmd: &str, cwd: &Path) -> Vec<Named> {
    let text = scan::low(cmd);
    let cw_full = scan::low(&cwd.to_string_lossy());
    let cw = cw_full.trim_end_matches('/');
    let mut hits: Vec<Named> = Vec::new();
    let mut add = |s: &str| hits.extend(named_in(root, s, cw, &text));
    let c = scan::chars(&text);
    let mut i = 0;
    while i < c.len() {
        let free = i
            .checked_sub(1)
            .and_then(|p| scan::at(&c, p))
            .is_none_or(|ch| !(ch.is_ascii_digit() || matches!(ch, '&' | '<' | '>' | '=' | '-')));
        let found = (scan::at(&c, i) == Some('>') && free)
            .then(|| redirect_target(&c, i))
            .flatten();
        let Some((tg, end)) = found else {
            i = scan::add(i, 1);
            continue;
        };
        i = end;
        if no_file(&tg) {
            continue;
        }
        if tg.contains(['$', '`', '%']) {
            add(&text);
        } else {
            add(&tg);
        }
    }
    for seg in scan::segments(&text) {
        match writes(&seg) {
            Some(Target::All) => add(&seg),
            Some(Target::Dest(d)) => add(&d),
            None => {}
        }
    }
    if script_writes(&text) {
        add(&text);
    }
    let mut seen: Vec<(super::Class, String)> = Vec::new();
    hits.retain(|h| {
        let k = (h.class, h.name.clone());
        let fresh = !seen.contains(&k);
        if fresh {
            seen.push(k);
        }
        fresh
    });
    hits
}

/// The JavaScript's `shellWrites(cmd, cwd)`: the protected names the command may write.
#[must_use]
pub fn shell_writes(cmd: &str, cwd: &Path) -> Vec<Named> {
    shell_writes_at(&root(), cmd, cwd)
}

/// The JavaScript's `FM05` test: the command holds a refused git or cargo command (stash, reset --hard, checkout --,
/// clean, restore ., cargo clean).
#[must_use]
pub fn is_fm05(cmd: &str) -> bool {
    scan::fm05(cmd)
}

/// The cargo command kinds FM-06 counts, one series each (`CARGO`'s group).
pub const CARGO_KINDS: [&str; 4] = ["check", "build", "clippy", "test"];

/// The JavaScript's `CARGO` test: a cargo check, build, clippy or test.
#[must_use]
pub fn is_cargo_run(cmd: &str) -> bool {
    cargo_kind(cmd).is_some()
}

/// `cmd.match(CARGO)[1]`, lower case: the kind (check, build, clippy or test) of the first cargo run the command
/// names.
#[must_use]
pub fn cargo_kind(cmd: &str) -> Option<&'static str> {
    let c: Vec<char> = cmd.chars().map(|ch| ch.to_ascii_lowercase()).collect();
    scan::cargo_word(&c, &CARGO_KINDS)
}

/// The JavaScript's `fm06Stuck(st, kind)` on the kind's series (r58-0044): its last three error counts a, b, c when
/// a > 0, b >= a and c >= b (two runs in a row without fewer errors, after errors).
#[must_use]
pub fn fm06_stuck(series: &[f64]) -> Option<[f64; 3]> {
    let c = series.get(series.len().saturating_sub(3)..).unwrap_or(&[]);
    match *c {
        [a, b, d] if a > 0.0 && b >= a && d >= b => Some([a, b, d]),
        _ => None,
    }
}

/// FM-06 at the call (`shellDecision`'s cargo branch): the refusal of a cargo run whose kind is stuck, if any.
#[must_use]
pub fn fm06_refusal(cmd: &str, cargo_err: &BTreeMap<String, Vec<f64>>) -> Option<String> {
    let kind = cargo_kind(cmd)?;
    let c = fm06_stuck(cargo_err.get(kind).map_or(&[][..], Vec::as_slice))?;
    let shown: Vec<String> = c.iter().map(|x| js::number_to_string(*x)).collect();
    Some(format!(
        "FM-06: the last cargo {kind} runs left {} errors, two runs in a row without fewer; stop and report, a restart from the brief with the error added beats more repair.",
        shown.join(", ")
    ))
}

/// `st.cargoErr` as `fm06Stuck` reads it: only an object counts, and in it only the arrays; a number is kept as it
/// is, `null` and `false` as 0 and `true` as 1 (what `>=` makes of them), anything else as NaN (no comparison
/// holds; only the hook writes this state, and always numbers). The old mixed series `st.cargo` is not read.
#[must_use]
pub fn cargo_err_of(state: &serde_json::Value) -> BTreeMap<String, Vec<f64>> {
    let Some(serde_json::Value::Object(all)) = state.get("cargoErr") else {
        return BTreeMap::new();
    };
    all.iter()
        .filter_map(|(k, v)| {
            let items = v.as_array()?;
            let series = items
                .iter()
                .map(|x| match x {
                    serde_json::Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
                    serde_json::Value::Null => 0.0,
                    serde_json::Value::Bool(b) => f64::from(u8::from(*b)),
                    _ => f64::NAN,
                })
                .collect();
            Some((k.clone(), series))
        })
        .collect()
}

/// The JavaScript's `inScope(branch)`: `None` (cannot be read) or one of [`PROTECTED`].
#[must_use]
pub fn in_scope(branch: Option<&str>) -> bool {
    git::in_scope(branch)
}

/// The JavaScript's `levelOf(files)`: the check level of the touched files.
#[must_use]
pub fn level_of(files: &[String]) -> u8 {
    git::level_of(files)
}

/// The JavaScript's `switchTarget(sub, args, top)`: `None` when the call switches nothing, `Some(None)` when its
/// target cannot be read, `Some(Some(""))` for a detached HEAD, else the branch.
#[must_use]
pub fn switch_target(sub: &str, args: &str, top: &Path) -> Option<Option<String>> {
    git::switch_target(sub, args, top)
}

/// The JavaScript's `gate(cwd, levelArg)` with the clone given; an error lets through with its message, as the
/// command line's catch does.
#[must_use]
pub fn gate_at(root: &Path, cwd: &Path, level: Option<u8>) -> (u8, String) {
    git::gate(root, cwd, level)
}

/// The JavaScript's `gate(cwd, levelArg)`: the floor gate on the staged migration files; its exit code and message.
#[must_use]
pub fn gate(cwd: &Path, level: Option<u8>) -> (u8, String) {
    gate_at(&root(), cwd, level)
}

// ---- owner records and the decision ---------------------------------------------------------------------------------

/// The JavaScript's `ownerRecord(texts, re)`: the first id the texts name (`cmd`: `OWNER_CMD`, else `OWNER_LINE`)
/// whose journal record, dated 2026-11-24 or later, has status owner.
#[must_use]
pub fn owner_record_at(root: &Path, texts: &[&str], cmd: bool) -> Option<String> {
    let mut ids: Vec<String> = Vec::new();
    for t in texts {
        for id in scan::owner_ids(t, !cmd) {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    if ids.is_empty() {
        return None;
    }
    let jd = root.join("library").join("journal");
    let mut days: Vec<String> = std::fs::read_dir(&jd)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|d| js::cmp_utf16(d, "2026-11-24") != std::cmp::Ordering::Less)
        .collect();
    days.sort_by(|a, b| js::cmp_utf16(a, b));
    for d in days {
        let Ok(rd) = std::fs::read_dir(jd.join(&d)) else {
            continue;
        };
        for f in rd.filter_map(Result::ok) {
            if !f.file_name().to_string_lossy().ends_with(".jsonl") {
                continue;
            }
            let body = std::fs::read(f.path()).unwrap_or_default();
            for l in String::from_utf8_lossy(&body).split('\n') {
                for id in &ids {
                    if scan::names_id(l, id)
                        && serde_json::from_str::<serde_json::Value>(l).is_ok_and(|v| {
                            v.get("status").and_then(serde_json::Value::as_str) == Some("owner")
                        })
                    {
                        return Some(id.clone());
                    }
                }
            }
        }
    }
    None
}

/// `checksDone()`: the checks builder's tokens line, or the workspace exists.
fn checks_done(root: &Path) -> bool {
    let readme = std::fs::read(root.join(CK).join("README.md")).unwrap_or_default();
    scan::has_tokens_line(&String::from_utf8_lossy(&readme))
        || root.join(RUST).join("Cargo.toml").exists()
}

/// The JavaScript's `shellDecision(cmd, cwd, caller, st)` with the clone and the whole caller given.
///
/// # Errors
///
/// An error the JavaScript throws (git failing while a merge's key is read); the hook then lets the call through.
pub fn shell_decision_at(
    root: &Path,
    cmd: &str,
    cwd: &Path,
    caller: &ShellCaller,
) -> Result<Verdict, String> {
    let mut related = false;
    let why = decide(root, cmd, cwd, caller, &mut related)?;
    Ok(Verdict { why, related })
}

fn decide(
    root: &Path,
    text: &str,
    cwd: &Path,
    caller: &ShellCaller,
    related: &mut bool,
) -> Result<Option<String>, String> {
    if caller.migration && scan::fm05(text) {
        *related = true;
        return Ok(Some("FM-05: git stash, reset --hard, checkout --, clean, restore . and cargo clean destroy other helpers' work in the shared tree; refused for migration builders.".to_owned()));
    }
    if is_cargo_run(text) {
        *related = true;
        if let Some(why) = fm06_refusal(text, &caller.cargo_err) {
            return Ok(Some(why));
        }
    }
    let hits = shell_writes_at(root, text, cwd);
    if !hits.is_empty() {
        *related = true;
    }
    let by_cmd = || owner_record_at(root, &[text], true).is_some();
    let by_prompt = || owner_record_at(root, &[&caller.prompt], false).is_some();
    for h in &hits {
        let name = &h.name;
        match h.class {
            super::Class::Requirement if !by_cmd() && !by_prompt() => {
                return Ok(Some(format!(
                    "this command may write {name}, which holds the migration's floors: a change needs a journal record with status owner (\"owner: r57-NNNN\" in the command or the brief)."
                )));
            }
            super::Class::Check if checks_done(root) => {
                if caller.agent && caller.kind != "build-invariant" {
                    return Ok(Some(format!(
                        "this command may write {name}: only a build-invariant helper changes the floor check (FM-02)."
                    )));
                }
                if !by_cmd() {
                    return Ok(Some(format!(
                        "this command may write {name}; change the floor check with Write or Edit, so the hook can see that no check id is dropped."
                    )));
                }
            }
            super::Class::Harness if caller.migration && !by_cmd() && !by_prompt() => {
                return Ok(Some(format!(
                    "this command may write {name}: a migration builder does not change the hooks, the settings or the commit hook."
                )));
            }
            _ => {}
        }
    }
    let escape = |seg: &str| owner_record_at(root, &[seg], true).is_some();
    git::git_decision(root, &escape, text, cwd, related)
}

/// The rule a refusal is logged and printed under: `FM-05` or `FM-06` from the line, else `floors and done`.
#[must_use]
pub fn rule_of(why: &str) -> String {
    if why.starts_with("FM-05") || why.starts_with("FM-06") {
        why.chars().take(5).collect()
    } else {
        "floors and done".to_owned()
    }
}

/// The caller as `shellDecision` reads it: the skeleton's [`Caller`] (a helper when its key does not end in
/// `-main`) with the cargo error series of its state file (`caller-<key>.json` under the gate's state folder). The first
/// prompt is not in [`Caller`]; give it in [`ShellCaller::prompt`] through [`shell_decision_at`] when it is known.
#[must_use]
pub fn shell_caller(root: &Path, caller: Option<&Caller>) -> ShellCaller {
    let Some(c) = caller else {
        return ShellCaller::default();
    };
    let state = root
        .join(".claude")
        .join("logs")
        .join("migration-gate")
        .join(format!("caller-{}.json", c.key));
    let body = std::fs::read(state).unwrap_or_default();
    let cargo_err = serde_json::from_slice::<serde_json::Value>(&body)
        .map(|v| cargo_err_of(&v))
        .unwrap_or_default();
    ShellCaller {
        migration: c.migration,
        agent: !c.key.ends_with("-main"),
        kind: c.kind.clone(),
        prompt: String::new(),
        cargo_err,
    }
}

/// The JavaScript's `shellDecision(cmd, cwd, caller, st)`: the decision on a Bash or PowerShell call.
#[must_use]
pub fn shell_decision(cmd: &str, cwd: &Path, caller: Option<&Caller>) -> Decision {
    let root = root();
    match shell_decision_at(&root, cmd, cwd, &shell_caller(&root, caller)) {
        Ok(Verdict { why: Some(why), .. }) => Decision::Deny {
            rule: rule_of(&why),
            why,
        },
        Ok(_) | Err(_) => Decision::Allow,
    }
}
