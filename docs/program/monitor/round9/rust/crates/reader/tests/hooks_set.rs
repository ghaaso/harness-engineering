//! ts-F3 (his finding tt2-0001, the hooks row): which hooks a session has is read from where Claude Code itself reads
//! them, for any user: the user's settings (`<config>/settings.json`, the config folder being `~/.claude` or
//! `CLAUDE_CONFIG_DIR`), the project's `.claude/settings.json` and `.claude/settings.local.json`; and which fired, from
//! the transcript's own hook records. Each entry says which file it was read from. No table of one repository's hook
//! names decides what exists.
//!
//! Every store and project is made here under the system's temp folder; no name of a real machine is used.

use reader::error::Diag;
use reader::{Args, read_all};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

type Res<T> = Result<T, String>;

/// "Now" of every read: 1 December 2026, 12:00 UTC.
const NOW: f64 = 1_796_126_400_000.0;

fn io(e: &dyn std::fmt::Display) -> String {
    e.to_string()
}

fn fresh(name: &str) -> Res<PathBuf> {
    let d = std::env::temp_dir().join(format!("ts-f3-hooks-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&d).ok();
    std::fs::create_dir_all(&d).map_err(|e| io(&e))?;
    Ok(d)
}

fn put(path: &Path, text: &str) -> Res<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| io(&e))?;
    }
    std::fs::write(path, text).map_err(|e| io(&e))
}

/// The store's folder name of a project, as Claude Code makes it.
fn dash(p: &Path) -> String {
    p.to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

/// A session of `project`: a message from him, an Agent call and a Bash call; `extra` lines after them.
fn session_text(sid: &str, project: &Path, extra: &[Value]) -> String {
    let cwd = project.to_string_lossy().to_string();
    let mut lines = vec![
        json!({"type": "user", "sessionId": sid, "cwd": cwd, "timestamp": "2026-12-01T10:00:00.000Z",
            "message": {"role": "user", "content": "please look"}}),
        json!({"type": "assistant", "sessionId": sid, "cwd": cwd, "timestamp": "2026-12-01T10:01:00.000Z",
            "message": {"id": format!("m1-{sid}"), "role": "assistant", "stop_reason": "tool_use",
            "content": [{"type": "tool_use", "id": format!("a-{sid}"), "name": "Agent",
                         "input": {"description": "look round", "prompt": "look", "subagent_type": "Explore"}}],
            "usage": {"input_tokens": 10, "output_tokens": 5}}}),
        json!({"type": "assistant", "sessionId": sid, "cwd": cwd, "timestamp": "2026-12-01T10:02:00.000Z",
            "message": {"id": format!("m2-{sid}"), "role": "assistant", "stop_reason": "end_turn",
            "content": [{"type": "tool_use", "id": format!("c-{sid}"), "name": "Bash", "input": {"command": "ls"}}],
            "usage": {"input_tokens": 10, "output_tokens": 5}}}),
    ];
    lines.extend(extra.iter().cloned());
    lines.iter().map(|l| format!("{l}\n")).collect()
}

/// A settings file holding `hooks`.
fn settings(hooks: &Value) -> String {
    json!({"permissions": {"allow": []}, "hooks": hooks}).to_string()
}

fn command_hook(command: &str) -> Value {
    json!({"type": "command", "command": command})
}

struct Machine {
    root: PathBuf,
    home: PathBuf,
    repo: PathBuf,
}

impl Machine {
    fn new(name: &str) -> Res<Self> {
        let root = fresh(name)?;
        Ok(Self {
            home: root.join("home").join("sam"),
            repo: root.join("tool-repo"),
            root,
        })
    }

    fn project(&self, name: &str) -> PathBuf {
        self.root.join("work").join(name)
    }

    fn add_session(&self, sid: &str, project: &Path, extra: &[Value]) -> Res<()> {
        std::fs::create_dir_all(project).map_err(|e| io(&e))?;
        put(
            &self
                .home
                .join(".claude")
                .join("projects")
                .join(dash(project))
                .join(format!("{sid}.jsonl")),
            &session_text(sid, project, extra),
        )
    }

    fn read(&self) -> Res<Value> {
        let args = Args {
            now: NOW,
            home: self.home.clone(),
            repo: self.repo.clone(),
            logs: self.repo.join(".claude").join("logs"),
            folders: Vec::new(),
        };
        serde_json::to_value(read_all(&args, &mut Diag::default()).map_err(|e| io(&e))?)
            .map_err(|e| io(&e))
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.root).ok();
    }
}

fn session_of<'a>(data: &'a Value, sid: &str) -> Res<&'a Value> {
    data.get("sessions")
        .and_then(Value::as_array)
        .and_then(|a| {
            a.iter()
                .find(|s| s.get("id").and_then(Value::as_str) == sid.get(..8))
        })
        .ok_or_else(|| format!("no session {sid}"))
}

fn hooks_of<'a>(data: &'a Value, sid: &str) -> Res<&'a Value> {
    session_of(data, sid)?
        .get("hooks")
        .ok_or_else(|| format!("session {sid} carries no hooks"))
}

fn list<'a>(v: &'a Value, key: &str) -> Res<&'a Vec<Value>> {
    v.get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("no list {key} in {v}"))
}

fn parts_of(entries: &[Value]) -> Vec<String> {
    let mut p: Vec<String> = entries
        .iter()
        .filter_map(|e| e.get("part").and_then(Value::as_str).map(str::to_owned))
        .collect();
    p.sort();
    p
}

const SHOP: &str = "a1b2c3d4-0000-4000-8000-000000000001";
const FARM: &str = "e5f6a7b8-0000-4000-8000-000000000002";

#[test]
fn a_project_with_no_hooks_has_none_and_says_which_files_were_read() -> Res<()> {
    let m = Machine::new("none")?;
    m.add_session(SHOP, &m.project("shop"), &[])?;
    let data = m.read()?;
    let h = hooks_of(&data, SHOP)?;
    assert!(list(h, "set")?.is_empty(), "none set up: {h}");
    assert!(list(h, "fired")?.is_empty(), "none fired: {h}");
    let read = list(h, "read")?;
    let sources: Vec<&str> = read
        .iter()
        .filter_map(|r| r.get("source").and_then(Value::as_str))
        .collect();
    for s in ["user", "project", "local"] {
        assert!(sources.contains(&s), "{s} settings looked at: {read:?}");
    }
    assert!(
        read.iter().all(|r| r.get("found") == Some(&json!(false))),
        "none of them exists: {read:?}"
    );
    Ok(())
}

#[test]
fn hooks_with_other_names_are_read_by_those_names_with_their_event_and_file() -> Res<()> {
    let m = Machine::new("names")?;
    let shop = m.project("shop");
    put(
        &shop.join(".claude").join("settings.json"),
        &settings(&json!({
            "PostToolUse": [{"matcher": "Edit|Write", "hooks": [command_hook("lint.sh")]}],
        })),
    )?;
    put(
        &shop.join(".claude").join("settings.local.json"),
        &settings(&json!({
            "PreToolUse": [{"matcher": "Bash", "hooks": [command_hook("node guard.js --strict")]}],
        })),
    )?;
    m.add_session(SHOP, &shop, &[])?;
    let data = m.read()?;
    let set = list(hooks_of(&data, SHOP)?, "set")?;
    assert_eq!(parts_of(set), ["hook:guard", "hook:lint"]);
    let lint = set
        .iter()
        .find(|e| e.get("part") == Some(&json!("hook:lint")))
        .ok_or("no lint")?;
    assert_eq!(lint.get("event"), Some(&json!("PostToolUse")));
    assert_eq!(lint.get("source"), Some(&json!("project")));
    assert_eq!(lint.get("command"), Some(&json!("lint.sh")));
    let guard = set
        .iter()
        .find(|e| e.get("part") == Some(&json!("hook:guard")))
        .ok_or("no guard")?;
    assert_eq!(guard.get("source"), Some(&json!("local")));
    assert!(
        guard
            .get("file")
            .and_then(Value::as_str)
            .is_some_and(|f| f.ends_with("settings.local.json")),
        "known by its file: {guard}"
    );
    // the page can name them: each is a part of the data
    let ids: Vec<&str> = list(&data, "parts")?
        .iter()
        .filter_map(|p| p.get("id").and_then(Value::as_str))
        .collect();
    assert!(ids.contains(&"hook:lint") && ids.contains(&"hook:guard"));
    Ok(())
}

#[test]
fn a_hook_of_the_users_settings_is_on_every_project_marked_as_the_users() -> Res<()> {
    let m = Machine::new("user")?;
    put(
        &m.home.join(".claude").join("settings.json"),
        &settings(&json!({"Stop": [{"hooks": [command_hook("notify-send done")]}]})),
    )?;
    m.add_session(SHOP, &m.project("shop"), &[])?;
    m.add_session(FARM, &m.project("farm"), &[])?;
    let data = m.read()?;
    for sid in [SHOP, FARM] {
        let set = list(hooks_of(&data, sid)?, "set")?;
        assert_eq!(parts_of(set), ["hook:notify-send"], "{sid}");
        assert_eq!(
            set.first().and_then(|e| e.get("source")),
            Some(&json!("user"))
        );
        assert_eq!(
            set.first().and_then(|e| e.get("event")),
            Some(&json!("Stop"))
        );
    }
    Ok(())
}

#[test]
fn a_hook_that_fired_only_in_the_transcript_is_read_as_fired() -> Res<()> {
    let m = Machine::new("fired")?;
    let record = json!({"type": "attachment", "sessionId": SHOP, "timestamp": "2026-12-01T10:01:30.000Z",
        "attachment": {"type": "hook_success", "hookName": "PreToolUse:Bash", "hookEvent": "PreToolUse",
                       "command": "bash ./scripts/check.sh", "exitCode": 0, "stdout": "", "stderr": ""}});
    m.add_session(SHOP, &m.project("shop"), &[record])?;
    let data = m.read()?;
    let h = hooks_of(&data, SHOP)?;
    assert!(list(h, "set")?.is_empty());
    let fired = list(h, "fired")?;
    assert_eq!(parts_of(fired), ["hook:check"]);
    let f = fired.first().ok_or("none fired")?;
    assert_eq!(f.get("event"), Some(&json!("PreToolUse")));
    assert_eq!(f.get("n"), Some(&json!(1)));
    Ok(())
}

#[test]
fn the_tool_repositorys_hooks_never_appear_under_another_projects_session() -> Res<()> {
    let m = Machine::new("other")?;
    // the repository whose logs are read sets up its own hooks and logs them
    put(
        &m.repo.join(".claude").join("settings.json"),
        &settings(&json!({
            "PreToolUse": [{"matcher": "Agent|Task", "hooks": [command_hook("node \"/x/.claude/hooks/tier-hook.mjs\"")]}],
            "SessionStart": [{"hooks": [command_hook("node \"/x/.claude/hooks/library-start.mjs\"")]}],
        })),
    )?;
    let log = json!({"t": 1_796_110_000_000.0_f64, "session": "ffffffff", "what": "session", "decision": "allow"});
    put(
        &m.repo.join(".claude").join("logs").join("tier-hook.jsonl"),
        &format!("{log}\n"),
    )?;
    put(
        &m.repo
            .join(".claude")
            .join("logs")
            .join("library-start.jsonl"),
        &format!("{log}\n"),
    )?;
    m.add_session(SHOP, &m.project("shop"), &[])?;
    let data = m.read()?;
    let h = hooks_of(&data, SHOP)?;
    assert!(list(h, "set")?.is_empty(), "{h}");
    let sid = SHOP.get(..8).ok_or("short id")?;
    for key in ["events", "failures"] {
        let theirs: Vec<&Value> = list(&data, key)?
            .iter()
            .filter(|e| e.get("session").and_then(Value::as_str) == Some(sid))
            .filter(|e| {
                e.get("part")
                    .and_then(Value::as_str)
                    .is_some_and(|p| p.starts_with("hook:"))
            })
            .collect();
        assert!(
            theirs.is_empty(),
            "no {key} of another repository's hooks: {theirs:?}"
        );
    }
    Ok(())
}
