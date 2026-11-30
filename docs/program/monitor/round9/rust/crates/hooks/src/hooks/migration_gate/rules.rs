//! The migration gate's requirement files, callers, owner records, path classes and the start and file decisions
//! (unit `l3-migration-gate-rules`): `planSteps`, `contextBlock`, `isMigrationText`, `callerOf`, `ownerRecord`,
//! `classify`, `startDecision` and `fileDecision` of the JavaScript (`.claude/hooks/migration-gate.mjs` lines 77 to
//! 208 and 310 to 400), and the hook's entry and command line (lines 501 to 588) in `rules/entry.rs`.
//!
//! The JavaScript's regular expressions are matchers over characters in `rules/text.rs` (FM-26: std only). The strings
//! FM-02.allow and FM-03.grep look for are data in `rules/words.txt`.

mod context;
mod entry;
#[cfg(test)]
mod tests;
mod text;

pub use entry::run;

use super::Decision;
use crate::shared::context::Context;
use crate::shared::{input, js, paths};
use serde_json::Value;
use std::path::{Path, PathBuf};
use text::{chars, low};

const MIG: &str = "docs/program/monitor/round9/migration";
const RUST: &str = "docs/program/monitor/round9/rust";
const CK: &str = "docs/program/monitor/round9/migration/checks";
const WORDS: &str = include_str!("rules/words.txt");

/// The entries of `rules/words.txt` under `tag`.
fn data(tag: &str) -> Vec<&'static str> {
    WORDS
        .lines()
        .filter_map(|l| l.strip_prefix(tag)?.strip_prefix('\t'))
        .collect()
}

/// Where the gate works: the JavaScript's `ROOT`, `here` and `PREFLIGHT`, and the process's folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gate {
    /// `MIGRATION_GATE_ROOT` resolved, else the clone.
    pub root: PathBuf,
    /// The hooks folder of the clone (`tier-routes.json`).
    pub here: PathBuf,
    /// `MIGRATION_GATE_PREFLIGHT`, else `C:/rust-work/preflight.json`.
    pub preflight: PathBuf,
    /// The process's current folder (`process.cwd()`).
    pub cwd: PathBuf,
}

impl Gate {
    /// The gate of the running program.
    #[must_use]
    pub fn of(ctx: &Context) -> Self {
        let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        Self {
            root: env("MIGRATION_GATE_ROOT")
                .map_or_else(|| ctx.clone.clone(), |v| paths::resolve(&ctx.cwd, &[&v])),
            here: ctx.hooks_dir(),
            preflight: PathBuf::from(
                env("MIGRATION_GATE_PREFLIGHT")
                    .unwrap_or_else(|| "C:/rust-work/preflight.json".to_owned()),
            ),
            cwd: ctx.cwd.clone(),
        }
    }

    /// `.claude/logs` of the root.
    fn logs(&self) -> PathBuf {
        self.root.join(".claude").join("logs")
    }

    /// `.claude/logs/migration-gate`: state and pass tokens.
    fn state_dir(&self) -> PathBuf {
        self.logs().join("migration-gate")
    }

    /// `KINDS`: the kinds of `tier-routes.json` and the fixed ones.
    fn kinds(&self) -> Vec<String> {
        let routes = context::read(&self.here.join("tier-routes.json"));
        let mut k = input::parse_text(&routes)
            .filter(|v| v.get("kinds").is_some_and(Value::is_object))
            .and_then(|_| js::object_keys(&routes, &["kinds"]))
            .unwrap_or_default();
        k.extend(
            [
                "build",
                "build-invariant",
                "run",
                "read",
                "refute",
                "analyse",
                "orchestrate",
            ]
            .map(str::to_owned),
        );
        k
    }

    /// The JavaScript's `absOf(p, cwd)`.
    fn abs_of(&self, p: &str, cwd: &str) -> PathBuf {
        let t = js::trim(p);
        let t = t
            .strip_prefix("\\\\?\\")
            .or_else(|| t.strip_prefix("//?/"))
            .unwrap_or(t);
        let c = chars(t);
        let s = if c.first() == Some(&'/')
            && c.get(1).is_some_and(char::is_ascii_alphabetic)
            && c.get(2) == Some(&'/')
            && !c.iter().any(|&x| text::is_terminator(x))
        {
            format!("{}:/{}", text::text(&c, 1, 2), text::text(&c, 3, c.len()))
        } else {
            t.to_owned()
        };
        let base = if cwd.is_empty() {
            self.root.to_string_lossy().into_owned()
        } else {
            cwd.to_owned()
        };
        paths::resolve(&self.cwd, &[&base, &s])
    }
}

/// A caller: the session or helper, its kind of job and whether its first prompt is migration work.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Caller {
    /// The key its state file is kept under (`caller-<key>.json`).
    pub key: String,
    /// The kind of job its description or first prompt starts with (`build`, `run`, ...), lower case; empty when none.
    pub kind: String,
    /// Its first prompt names the migration (and a session's starts with a kind).
    pub migration: bool,
    /// The helper's id (`agent_id` without `agent-`); `None` for a session.
    pub agent: Option<String>,
    /// Its transcript, if the call gives one.
    pub file: Option<PathBuf>,
    /// Its first prompt.
    pub prompt: String,
    /// The first 8 characters of the session id.
    pub sess: String,
}

/// One row of PLAN.md: the kinds of job and the skill letters of a step.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Step {
    /// The step id (`1.3`).
    pub id: String,
    /// The kinds its route column names, in order.
    pub kinds: Vec<String>,
    /// Its skill letters (`R`, `M`, ...), in order.
    pub skills: Vec<char>,
}

/// `s.replace(/\([^)]*\)/g, ' ')`.
fn strip_parens(s: &str) -> String {
    let c = chars(s);
    let mut out = String::new();
    let mut i = 0;
    while let Some(&x) = c.get(i) {
        let close = (x == '(')
            .then(|| (i..c.len()).find(|&k| c.get(k) == Some(&')')))
            .flatten();
        match close {
            Some(k) => {
                out.push(' ');
                i = text::add(k, 1);
            }
            None => {
                out.push(x);
                i = text::add(i, 1);
            }
        }
    }
    out
}

/// The JavaScript's `planSteps(text)`: the steps of PLAN.md's tables, in order (a later row of the same id replaces
/// an earlier one in its place). `kinds` is `KINDS`.
#[must_use]
pub fn plan_steps(text: &str, kinds: &[String]) -> Vec<Step> {
    let mut rows: Vec<Step> = Vec::new();
    for l in text.split('\n') {
        let c = chars(l);
        let j = text::skip(&c, 1, js::is_space);
        let id_ok = c.first() == Some(&'|')
            && c.get(j).is_some_and(char::is_ascii_digit)
            && c.get(text::add(j, 1)) == Some(&'.')
            && c.get(text::add(j, 2)).is_some_and(char::is_ascii_digit)
            && text::boundary_at(&c, text::add(j, 3));
        if !id_ok {
            continue;
        }
        let id = text::text(&c, j, text::add(j, 3));
        let parts: Vec<&str> = l.split('|').collect();
        let cells: Vec<&str> = parts
            .get(1..parts.len().saturating_sub(1))
            .unwrap_or_default()
            .iter()
            .map(|s| js::trim(s))
            .collect();
        if cells.len() < 5 {
            continue;
        }
        let mut ks: Vec<String> = Vec::new();
        for w in strip_parens(cells.get(3).copied().unwrap_or_default())
            .to_lowercase()
            .split(|x: char| js::is_space(x) || matches!(x, ',' | ';' | '*'))
        {
            if kinds.iter().any(|k| k == w) && !ks.iter().any(|k| k == w) {
                ks.push(w.to_owned());
            }
        }
        let sc = chars(&strip_parens(cells.get(4).copied().unwrap_or_default()));
        let mut skills: Vec<char> = Vec::new();
        for (i, &x) in sc.iter().enumerate() {
            if "RMPCSWN".contains(x)
                && text::boundary_before(&sc, i)
                && text::boundary_at(&sc, text::add(i, 1))
                && !skills.contains(&x)
            {
                skills.push(x);
            }
        }
        let step = Step {
            id: id.clone(),
            kinds: ks,
            skills,
        };
        match rows.iter_mut().find(|r| r.id == id) {
            Some(r) => *r = step,
            None => rows.push(step),
        }
    }
    rows
}

/// The JavaScript's `contextBlock()`: the context given to a migration caller (floors, refused commands, rules).
#[must_use]
pub fn context_block(root: &Path) -> String {
    context::block(root)
}

/// The JavaScript's `isMigrationText(t)`.
#[must_use]
pub fn is_migration_text(t: &str) -> bool {
    text::is_migration_text(t)
}

/// A field as `String(v || '')`.
fn str_or_empty(v: Option<&Value>) -> String {
    v.filter(|x| js::truthy(x))
        .map(js::to_string)
        .unwrap_or_default()
}

/// A field as `String(v ?? '')`.
fn str_nullish(v: Option<&Value>) -> String {
    v.filter(|x| !x.is_null())
        .map(js::to_string)
        .unwrap_or_default()
}

/// The first `n` bytes of a file as text, or empty (the JavaScript's `read(p, n)`).
fn read_head(p: &Path, n: u64) -> String {
    use std::io::Read;
    let mut buf = Vec::new();
    match std::fs::File::open(p).and_then(|f| f.take(n).read_to_end(&mut buf)) {
        Ok(_) => String::from_utf8_lossy(&buf).into_owned(),
        Err(_) => String::new(),
    }
}

/// A JSON file, or `None` (the JavaScript's `jread`).
fn jread(p: &Path) -> Option<Value> {
    std::fs::read(p)
        .ok()
        .and_then(|b| input::parse_text(&String::from_utf8_lossy(&b)))
}

/// The JavaScript's `firstPrompt(file)`: the first user text of a transcript that is not a tag.
fn first_prompt(file: &Path) -> String {
    let mut passed = 0u32;
    for l in read_head(file, 262_144).split('\n') {
        if !l.starts_with('{') {
            continue;
        }
        let Some(o) = input::parse_text(l) else {
            continue;
        };
        if o.get("type").and_then(Value::as_str) != Some("user") {
            continue;
        }
        let t = match o.get("message").and_then(|m| m.get("content")) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Array(blocks)) => blocks
                .iter()
                .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
                .map(|b| str_or_empty(b.get("text")))
                .collect::<Vec<_>>()
                .join("\n"),
            _ => String::new(),
        };
        if js::trim(&t).is_empty() || text::trim_start(&t).starts_with('<') {
            passed = passed.saturating_add(1);
            if passed > 5 {
                break;
            }
            continue;
        }
        return t;
    }
    String::new()
}

/// The JavaScript's `sessDirOf(tp)`.
fn sess_dir_of(tp: &str) -> String {
    let c = chars(tp);
    let sep = |x: Option<&char>| x.is_some_and(|&y| y == '\\' || y == '/');
    let cut = (0..c.len()).find(|&i| {
        sep(c.get(i))
            && text::starts(&c, text::add(i, 1), "subagents", false)
            && sep(c.get(text::add(i, 10)))
    });
    match cut {
        Some(i) => text::text(&c, 0, i),
        None => tp.strip_suffix(".jsonl").unwrap_or(tp).to_owned(),
    }
}

/// The JavaScript's `callerOf(j)`: who makes the call with this input.
#[must_use]
pub fn caller_of(gate: &Gate, input: &Value) -> Caller {
    let tp = str_or_empty(input.get("transcript_path"));
    let sess_dir = sess_dir_of(&tp);
    let agent = input
        .get("agent_id")
        .filter(|v| js::truthy(v))
        .map(|v| {
            let s = js::to_string(v);
            s.strip_prefix("agent-").unwrap_or(&s).to_owned()
        })
        .filter(|a| !a.is_empty());
    let file = (!tp.is_empty()).then(|| match &agent {
        Some(a) => paths::normalize(
            &PathBuf::from(&sess_dir)
                .join("subagents")
                .join(format!("agent-{a}.jsonl")),
        ),
        None => PathBuf::from(format!("{sess_dir}.jsonl")),
    });
    let prompt = file.as_deref().map(first_prompt).unwrap_or_default();
    let meta = agent.as_ref().and_then(|a| {
        jread(
            &PathBuf::from(&sess_dir)
                .join("subagents")
                .join(format!("agent-{a}.meta.json")),
        )
    });
    let kind = Some(text::kind_of(&str_or_empty(
        meta.as_ref().and_then(|m| m.get("description")),
    )))
    .filter(|k| !k.is_empty())
    .unwrap_or_else(|| text::kind_of(&prompt));
    let migration = is_migration_text(&prompt)
        && (agent.is_some() || gate.kinds().contains(&text::kind_of(&prompt)));
    let sid = str_or_empty(input.get("session_id"));
    let key = format!(
        "{}-{}",
        text::cut16(if sid.is_empty() { "nosession" } else { &sid }, 8),
        agent.as_deref().unwrap_or("main")
    );
    Caller {
        key,
        kind,
        migration,
        agent,
        file,
        prompt,
        sess: text::cut16(&sid, 8),
    }
}

/// The JavaScript's `ownerRecord(texts)` with `OWNER_LINE`: the owner record id the texts name, if any.
#[must_use]
pub fn owner_record(root: &Path, texts: &[&str]) -> Option<String> {
    super::shell::owner_record_at(root, texts, false)
}

/// What a path is (the JavaScript's `classify` result).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Classified {
    /// The path, slashes forward, lower case.
    pub abs: String,
    /// The checkout the path is in (lower case), empty when unknown.
    pub top: String,
    /// The requirement file (`srs.md`, ..., `checks/baseline.json`).
    pub floor: Option<String>,
    /// The check file under `checks/`.
    pub check_code: Option<String>,
    /// The `.rs` file under `rust/`.
    pub rs: Option<String>,
    /// The hooks, the settings, the commit hook or the gate's logs.
    pub harness: bool,
}

impl Classified {
    /// Any class at all.
    #[must_use]
    pub const fn protected(&self) -> bool {
        self.floor.is_some() || self.check_code.is_some() || self.rs.is_some() || self.harness
    }
}

/// The JavaScript's `classify(abs)`.
#[must_use]
pub fn classify(abs: &Path) -> Classified {
    let a = low(&abs.to_string_lossy());
    let mut out = Classified {
        abs: a.clone(),
        ..Classified::default()
    };
    let mig = format!("/{MIG}/");
    if let Some(mi) = a.find(&mig) {
        let tail = a.get(text::add(mi, mig.len())..).unwrap_or_default();
        a.get(..mi).unwrap_or_default().clone_into(&mut out.top);
        let check_mjs = tail
            .strip_prefix("checks/")
            .and_then(|r| r.strip_suffix(".mjs"))
            .is_some_and(|m| !m.is_empty() && !m.chars().any(text::is_terminator));
        if ["srs.md", "checks.md", "failure-modes.md", "skills.md"].contains(&tail)
            || (tail == "checks/baseline.json" && abs.exists())
        {
            out.floor = Some(tail.to_owned());
        } else if check_mjs
            && !tail.starts_with("checks/runs/")
            && !tail.starts_with("checks/work/")
        {
            out.check_code = Some(tail.to_owned());
        }
    }
    let rust = format!("/{RUST}/");
    if let Some(ri) = a.find(&rust)
        && a.ends_with(".rs")
    {
        out.rs = Some(
            a.get(text::add(ri, rust.len())..)
                .unwrap_or_default()
                .to_owned(),
        );
        a.get(..ri).unwrap_or_default().clone_into(&mut out.top);
    }
    out.harness = a.contains("/.claude/hooks/")
        || a.ends_with("/.claude/settings.json")
        || a.ends_with("/.claude/settings.local.json")
        || a.contains("/tools/git-hooks/")
        || a.ends_with("/tools/check-commit.mjs")
        || a.contains("/.claude/logs/migration-gate");
    out
}

/// `checksDone()`: the checks builder's tokens line in checks/README.md, or the workspace exists.
fn checks_done(root: &Path) -> bool {
    text::has_tokens_line(&context::read(&root.join(CK).join("README.md")))
        || root.join(RUST).join("Cargo.toml").exists()
}

/// The JavaScript's `briefsOf(prompt, cwd)`: the brief files the prompt names, read (first 200,000 bytes each).
fn briefs_of(gate: &Gate, prompt: &str, cwd: &str) -> String {
    let mut out = String::new();
    for p in text::md_paths(prompt).into_iter().take(8) {
        if !p.contains(['\\', '/']) || !text::is_brief_path(&p) {
            continue;
        }
        out.push('\n');
        out.push_str(&read_head(&gate.abs_of(&p, cwd), 200_000));
    }
    out
}

/// Whether `all` names the skill of letter `k` (`SKILL`), and the skill's name (`SKILL_NAME`).
fn skill(k: char, all: &str) -> (bool, &'static str) {
    let has = |lit: &str| text::has_ci(all, lit);
    match k {
        'R' => (has("rust-best-practices"), "rust-best-practices"),
        'M' => (
            has("rust-guidelines") || has("pragmatic rust"),
            "the Microsoft rust-guidelines excerpt",
        ),
        'P' => (has("tauri-knowledge-patch"), "tauri-knowledge-patch"),
        'C' => {
            let c = chars(all);
            let found = (0..c.len()).any(|i| {
                text::after(&c, i, "tauri-commands", true).is_some_and(|e| c.get(e) != Some(&'-'))
            });
            (found, "tauri-commands")
        }
        'S' => (
            has("tauri-security-capabilities-authoring"),
            "tauri-security-capabilities-authoring",
        ),
        'W' => (
            has("tauri-bundling-windows-signing"),
            "tauri-bundling-windows-signing",
        ),
        _ => (has("wasm-note"), "wasm-note.md"),
    }
}

const WORK_KINDS: [&str; 9] = [
    "build",
    "build-invariant",
    "run",
    "read",
    "locate",
    "extract",
    "collect",
    "test",
    "design",
];

/// The JavaScript's `startDecision(ti, isSession, cwd)`: the decision on a helper start or a child session (`null`
/// and `''` of the JavaScript are both [`Decision::Allow`]).
#[must_use]
pub fn start_decision(gate: &Gate, ti: &Value, is_session: bool, cwd: &str) -> Decision {
    match start_why(gate, ti, is_session, cwd) {
        Some(why) if !why.is_empty() => Decision::Deny {
            rule: "start, r57-0082".to_owned(),
            why,
        },
        _ => Decision::Allow,
    }
}

fn start_why(gate: &Gate, ti: &Value, is_session: bool, cwd: &str) -> Option<String> {
    let label = str_nullish(ti.get(if is_session { "title" } else { "description" }));
    let prompt = str_nullish(
        ti.get("prompt")
            .filter(|v| !v.is_null())
            .or_else(|| ti.get("message")),
    );
    let txt = format!("{label}\n{prompt}");
    if !is_migration_text(&txt) {
        return None;
    }
    if str_or_empty(ti.get("model"))
        .to_lowercase()
        .contains("fable")
    {
        return Some("a migration helper or session on Fable is refused (r57-0082: no Fable in the move to Rust); use the model the tier routes give its kind.".to_owned());
    }
    let all = format!("{txt}{}", briefs_of(gate, &prompt, cwd));
    let mut miss: Vec<String> = Vec::new();
    if !text::has_word(&all, "SRS.md") {
        miss.push("SRS.md".to_owned());
    }
    if !text::has_word(&all, "FAILURE-MODES.md") {
        miss.push("FAILURE-MODES.md".to_owned());
    }
    let steps: Vec<String> = text::step_of(&label)
        .or_else(|| text::step_of(&prompt))
        .or_else(|| text::step_of(&all))
        .into_iter()
        .collect();
    let kind = text::kind_of(&label);
    let plan = plan_steps(
        &context::read(&gate.root.join(MIG).join("PLAN.md")),
        &gate.kinds(),
    );
    if steps.is_empty()
        && text::names_workspace(&txt)
        && (kind == "build" || kind == "build-invariant")
    {
        return Some(format!(
            "a build start pointed at the Rust workspace must name its step of {MIG}/PLAN.md (\"step 1.2\"), so its skills and checks are known."
        ));
    }
    for s in &steps {
        let Some(row) = plan.iter().find(|r| &r.id == s) else {
            return Some(format!("step {s} is not a step of {MIG}/PLAN.md."));
        };
        let mut ok: Vec<&str> = row.kinds.iter().map(String::as_str).collect();
        if ok.contains(&"build") && !ok.contains(&"build-invariant") {
            ok.push("build-invariant");
        }
        if !kind.is_empty() && !ok.is_empty() && !ok.contains(&kind.as_str()) {
            if WORK_KINDS.contains(&kind.as_str()) {
                return Some(format!(
                    "step {s} runs as {} (PLAN.md), not as {kind}.",
                    row.kinds.join(" or ")
                ));
            }
            // A coordinator or a reviewer naming a step it does not do.
            continue;
        }
        for &k in &row.skills {
            let (has, name) = skill(k, &all);
            if !has {
                miss.push(format!("{name} (skill {k} of step {s})"));
            }
        }
    }
    if !miss.is_empty() {
        return Some(format!(
            "a migration {} starts with the requirements in front of it: its prompt (or a brief it names) must name {}.",
            if is_session { "session" } else { "helper" },
            miss.join(", ")
        ));
    }
    Some(String::new())
}

/// The JavaScript's `addedLines(oldText, newText)`: the lines of the new text the old one does not hold (as a
/// multiset).
fn added_lines<'a>(old: &str, new: &'a str) -> Vec<&'a str> {
    let mut have: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for l in old.split('\n') {
        let n = have.entry(l).or_insert(0);
        *n = n.saturating_add(1);
    }
    let mut out = Vec::new();
    for l in new.split('\n') {
        match have.get_mut(l) {
            Some(n) if *n > 0 => *n = n.saturating_sub(1),
            _ => out.push(l),
        }
    }
    out
}

/// One edit of the JavaScript's `apply(t, e)`.
fn apply(t: &str, e: &Value) -> String {
    let o = str_nullish(e.get("old_string"));
    let n = str_nullish(e.get("new_string"));
    if o.is_empty() {
        return t.to_owned();
    }
    if e.get("replace_all").is_some_and(js::truthy) {
        t.replace(&o, &n)
    } else {
        t.replacen(&o, &n, 1)
    }
}

/// The edits of a MultiEdit: `(ti.edits || [])`, which must be an array without `null` or the JavaScript throws.
fn edits_of(ti: &Value) -> Result<Vec<Value>, String> {
    match ti.get("edits") {
        Some(Value::Array(a)) => {
            if a.iter().any(Value::is_null) {
                Err("Cannot read properties of null (reading 'old_string')".to_owned())
            } else {
                Ok(a.clone())
            }
        }
        Some(v) if js::truthy(v) => Err("(ti.edits || []).reduce is not a function".to_owned()),
        _ => Ok(Vec::new()),
    }
}

/// The JavaScript's `newTextOf(tool, ti, oldText)`.
fn new_text_of(tool: &str, ti: &Value, old: &str) -> Result<String, String> {
    Ok(match tool {
        "Write" => str_nullish(ti.get("content")),
        "Edit" => apply(old, ti),
        "MultiEdit" => edits_of(ti)?
            .iter()
            .fold(old.to_owned(), |t, e| apply(&t, e)),
        _ => str_nullish(ti.get("new_source")),
    })
}

/// The JavaScript's `idsIn(texts, listed)`: the listed ids the texts name, in order of first sight.
fn ids_in(texts: &[&str], listed: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in texts {
        for id in text::check_ids(t, true, true) {
            if listed.contains(&id) && !out.contains(&id) {
                out.push(id);
            }
        }
    }
    out
}

/// The JavaScript's `codeFiles(dir)`: the `.mjs` files under `dir` that are not tests, outside runs/, work/ and
/// node_modules/, depth first in the order of each folder.
fn code_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.filter_map(Result::ok) {
        let name = e.file_name().to_string_lossy().into_owned();
        let p = dir.join(&name);
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            if !["runs", "work", "node_modules"].contains(&name.as_str()) {
                code_files(&p, out);
            }
        } else if name.ends_with(".mjs") && !name.ends_with(".test.mjs") {
            out.push(p);
        }
    }
}

/// The JavaScript's `preflightAfter(t)`: the preflight file is newer than `t` and passed.
fn preflight_after(gate: &Gate, t: f64) -> bool {
    let Ok(meta) = std::fs::metadata(&gate.preflight) else {
        return false;
    };
    let mtime = meta
        .modified()
        .ok()
        .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0);
    if mtime <= t {
        return false;
    }
    let Some(o) = jread(&gate.preflight) else {
        return false;
    };
    let is_true = |k: &str| o.get(k) == Some(&Value::Bool(true));
    let is_pass = |k: &str| o.get(k).and_then(Value::as_str) == Some("pass");
    is_true("pass") || is_true("ok") || is_true("passed") || is_pass("status") || is_pass("result")
}

/// The JavaScript's `fileDecision(tool, ti, cwd, caller)`: the decision on Write, Edit, MultiEdit or NotebookEdit.
///
/// # Errors
///
/// Where the JavaScript throws (a MultiEdit whose `edits` is not an array of objects); the hook then refuses.
pub fn file_decision(
    gate: &Gate,
    tool: &str,
    ti: &Value,
    cwd: &str,
    caller: &Caller,
) -> Result<Decision, String> {
    Ok(match file_why(gate, tool, ti, cwd, caller)? {
        Some(why) => Decision::Deny {
            rule: "floors and failure modes".to_owned(),
            why,
        },
        None => Decision::Allow,
    })
}

/// The check ids a floor-check change drops (`gone`), as the JavaScript lists them.
fn dropped_ids(root: &Path, top: &str, abs: &Path, old: &str, new: &str) -> Vec<String> {
    let listed: Vec<String> = text::check_ids(
        &context::read(&root.join(MIG).join("CHECKS.md")),
        true,
        false,
    )
    .into_iter()
    .chain(text::check_ids(
        &context::read(&root.join(MIG).join("FAILURE-MODES.md")),
        false,
        true,
    ))
    .collect();
    let me = low(&abs.to_string_lossy());
    let mut files = Vec::new();
    code_files(&PathBuf::from(top).join(CK), &mut files);
    let others: Vec<String> = files
        .iter()
        .filter(|f| low(&f.to_string_lossy()) != me)
        .map(|f| context::read(f))
        .collect();
    let mut before: Vec<&str> = others.iter().map(String::as_str).collect();
    let mut after = before.clone();
    before.push(old);
    after.push(new);
    let after_ids = ids_in(&after, &listed);
    ids_in(&before, &listed)
        .into_iter()
        .filter(|x| !after_ids.contains(x))
        .collect()
}

/// FM-07, FM-02.allow and FM-03.grep on a `.rs` change.
fn rs_why(gate: &Gate, top: &str, old: &str, new: &str) -> Option<String> {
    if let Some(env) = jread(&gate.state_dir().join("env.json"))
        && env.get("t").is_some_and(js::truthy)
        && !preflight_after(
            gate,
            env.get("t").and_then(Value::as_f64).unwrap_or(f64::NAN),
        )
    {
        return Some(format!(
            "cargo showed an environment error ({}); edit no .rs file until the preflight passes again (FM-07: report it, the machine is not fixed in code).",
            text::one_line(&str_or_empty(env.get("line")), 80)
        ));
    }
    let base = if top.is_empty() {
        gate.root.clone()
    } else {
        PathBuf::from(top)
    };
    let allow_text = context::read(&base.join(CK).join("allow-list.txt"));
    let allow: Vec<&str> = allow_text
        .split('\n')
        .map(js::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let fm02 = data("FM-02");
    let fm03 = data("FM-03");
    let switched_off = |l: &str| fm02.iter().any(|w| l.contains(w));
    let bad = added_lines(old, new).into_iter().find(|l| {
        (switched_off(l) || fm03.iter().any(|w| l.contains(w))) && !allow.contains(&js::trim(l))
    })?;
    let what = if switched_off(bad) {
        "a lint or test switched off (FM-02.allow)"
    } else {
        "a stub or a note in place of the work (FM-03.grep)"
    };
    Some(format!(
        "the change adds {}: {what}; write the real code, or the coordinator lists the line in checks/allow-list.txt.",
        text::one_line(bad, 80)
    ))
}

fn file_why(
    gate: &Gate,
    tool: &str,
    ti: &Value,
    cwd: &str,
    caller: &Caller,
) -> Result<Option<String>, String> {
    let p = ["file_path", "notebook_path", "path"]
        .iter()
        .find_map(|k| ti.get(*k).filter(|v| js::truthy(v)))
        .map(js::to_string)
        .unwrap_or_default();
    if p.is_empty() {
        return Ok(None);
    }
    let abs = gate.abs_of(&p, cwd);
    let c = classify(&abs);
    if !c.protected() {
        return Ok(None);
    }
    let old = context::read(&abs);
    let new = new_text_of(tool, ti, &old)?;
    let change = match tool {
        "Write" => added_lines(&old, &new).join("\n"),
        "MultiEdit" => edits_of(ti)?
            .iter()
            .map(|e| {
                e.get("new_string")
                    .filter(|v| !v.is_null())
                    .map(js::to_string)
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => str_nullish(
            ti.get("new_string")
                .filter(|v| !v.is_null())
                .or_else(|| ti.get("new_source")),
        ),
    };
    let root = &gate.root;
    let owner = || owner_record(root, &[&change, &caller.prompt]).is_some();
    if let Some(f) = &c.floor
        && !owner()
    {
        return Ok(Some(format!(
            "{f} holds the floors of the migration: a change needs a journal record with status owner approving it (a line \"owner: r57-NNNN\" in the new text or in the brief), SRS.md section 10, FAILURE-MODES.md FM-02."
        )));
    }
    if c.check_code.is_some() && checks_done(root) {
        if caller.agent.is_some() && caller.kind != "build-invariant" {
            let k = if caller.kind.is_empty() {
                "helper of unknown kind"
            } else {
                &caller.kind
            };
            return Ok(Some(format!(
                "checks/ is the floor check: only a build-invariant helper changes it (FM-02), not a {k}."
            )));
        }
        if !c
            .check_code
            .as_deref()
            .unwrap_or_default()
            .ends_with(".test.mjs")
        {
            let gone = dropped_ids(root, &c.top, &abs, &old, &new);
            if !gone.is_empty() {
                return Ok(Some(format!(
                    "this change drops check {} that CHECKS.md or FAILURE-MODES.md lists; a floor check is not removed by a builder (FM-02).",
                    gone.iter().take(6).cloned().collect::<Vec<_>>().join(", ")
                )));
            }
        }
    }
    if c.rs.is_some()
        && let Some(why) = rs_why(gate, &c.top, &old, &new)
    {
        return Ok(Some(why));
    }
    if c.harness && caller.migration && !owner() {
        return Ok(Some("a migration builder does not change the hooks, the settings or the commit hook that hold it to the floors (an owner record is needed).".to_owned()));
    }
    Ok(None)
}
