//! U3, every project and what a read covers (`ToolData::scope`):
//!
//! 1. The first read after a start goes newest session files first: a read of the newest few holds the newest sessions
//!    and a scope short of the whole; a read of all of them, after those, equals a fresh full read byte for byte.
//! 2. A store laid out as another person's machine (another user folder, projects named in another system's form, no
//!    hook logs, no desktop app records) is read whole, and the scope says what could not be read.
//! 3. A hook call in the page's data carries its log and the byte offset of its line.
//!
//! Every store is made here under the system's temp folder, in the layout Claude Code keeps for any user
//! (`<home>/.claude/projects/<project>/<session>.jsonl`); no name of a real machine is used.

use reader::cache::Cache;
use reader::error::Diag;
use reader::{Args, read_all, read_newest_cached};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

type Res<T> = Result<T, String>;

/// "Now" of every read: 1 December 2026, 12:00 UTC.
const NOW: f64 = 1_796_126_400_000.0;

fn io(e: &dyn std::fmt::Display) -> String {
    e.to_string()
}

fn fresh(name: &str) -> Res<PathBuf> {
    let d = std::env::temp_dir().join(format!("u3-scope-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&d).ok();
    std::fs::create_dir_all(&d).map_err(|e| io(&e))?;
    Ok(d)
}

/// A session of two lines, dated `minutes` (1 to 59) before now: a message from him and a call.
fn session(sid: &str, minutes: u64) -> String {
    let at = |m: u64| format!("2026-12-01T11:{:02}:00.000Z", 60_u64.saturating_sub(m));
    let a = json!({"type": "user", "sessionId": sid, "cwd": "/home/sam/shop", "timestamp": at(minutes),
        "message": {"role": "user", "content": "please look"}});
    let b = json!({"type": "assistant", "sessionId": sid, "timestamp": at(minutes.saturating_sub(1)),
        "message": {"id": format!("m-{sid}"), "role": "assistant", "stop_reason": "end_turn",
        "content": [{"type": "tool_use", "id": format!("c-{sid}"), "name": "Bash", "input": {"command": "ls"}}],
        "usage": {"input_tokens": 10, "output_tokens": 5}}});
    format!("{a}\n{b}\n")
}

/// Writes `text` to `path` (its folder made) and sets its time of last change `age_s` seconds before the real now.
fn put(path: &Path, text: &str, age_s: u64) -> Res<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| io(&e))?;
    }
    std::fs::write(path, text).map_err(|e| io(&e))?;
    let when = SystemTime::now()
        .checked_sub(Duration::from_secs(age_s))
        .ok_or("no time")?;
    std::fs::File::options()
        .write(true)
        .open(path)
        .and_then(|f| f.set_modified(when))
        .map_err(|e| io(&e))
}

fn args_of(home: &Path, repo: &Path) -> Args {
    Args {
        now: NOW,
        home: home.to_path_buf(),
        repo: repo.to_path_buf(),
        logs: repo.join(".claude").join("logs"),
        folders: Vec::new(),
    }
}

fn to_value<T: serde::Serialize>(v: &T) -> Res<Value> {
    serde_json::to_value(v).map_err(|e| io(&e))
}

fn session_ids(data: &Value) -> Vec<String> {
    let mut ids: Vec<String> = data
        .get("sessions")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|s| s.get("id").and_then(Value::as_str).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    ids.sort();
    ids
}

fn scope_num(data: &Value, key: &str) -> Option<u64> {
    data.get("scope")
        .and_then(|s| s.get(key))
        .and_then(Value::as_u64)
}

/// Twelve sessions in three projects, each written at another time: the newest five are read first, then all.
#[test]
fn the_first_read_holds_the_newest_sessions_and_a_scope_short_of_the_whole() -> Res<()> {
    let root = fresh("newest")?;
    let home = root.join("home");
    let store = home.join(".claude").join("projects");
    let mut by_age: Vec<(u64, String)> = Vec::new();
    for (p, project) in ["C--alpha", "C--beta-tool", "D--gamma"].iter().enumerate() {
        for k in 0..4_u64 {
            let sid = format!("s{p}{k}abcde-0000-4000-8000-000000000000");
            let age = u64::try_from(p)
                .unwrap_or(0)
                .saturating_mul(7)
                .saturating_add(k.saturating_mul(3))
                .saturating_add(1)
                .saturating_mul(60);
            put(
                &store.join(project).join(format!("{sid}.jsonl")),
                &session(&sid, 30_u64.saturating_add(k)),
                age,
            )?;
            by_age.push((age, sid.chars().take(8).collect()));
        }
    }
    by_age.sort();
    let mut newest: Vec<String> = by_age.iter().take(5).map(|(_, id)| id.clone()).collect();
    newest.sort();
    let args = args_of(&home, &root.join("repo"));
    let mut cache = Cache::default();
    let first = to_value(
        &read_newest_cached(&args, &mut cache, Some(5), &mut Diag::default())
            .map_err(|e| io(&e))?,
    )?;
    assert_eq!(
        session_ids(&first),
        newest,
        "the first batch holds the newest"
    );
    assert_eq!(scope_num(&first, "filesRead"), Some(5));
    assert_eq!(scope_num(&first, "files"), Some(12));
    assert_eq!(scope_num(&first, "projects"), Some(3));
    assert!(scope_num(&first, "projectsRead") < Some(3));
    assert_eq!(
        first.get("scope").and_then(|s| s.get("whole")),
        Some(&Value::Bool(false))
    );
    let second = read_newest_cached(&args, &mut cache, Some(10), &mut Diag::default())
        .map_err(|e| io(&e))?;
    assert_eq!(second.scope.files_read, 10);
    let last = read_newest_cached(&args, &mut cache, Some(20), &mut Diag::default())
        .map_err(|e| io(&e))?;
    let full = read_all(&args, &mut Diag::default()).map_err(|e| io(&e))?;
    let (last, full) = (
        serde_json::to_string(&last).map_err(|e| io(&e))?,
        serde_json::to_string(&full).map_err(|e| io(&e))?,
    );
    assert_eq!(last, full, "the last batch equals a full read");
    let full: Value = serde_json::from_str(&full).map_err(|e| io(&e))?;
    assert_eq!(session_ids(&full).len(), 12);
    assert_eq!(
        full.get("scope").and_then(|s| s.get("whole")),
        Some(&Value::Bool(true))
    );
    std::fs::remove_dir_all(&root).ok();
    Ok(())
}

/// The owner's case: another person's machine. Another user folder, projects he does not have (one named as a Linux
/// or macOS path is named), no hook logs and no desktop app records: every project is read, and the scope names the
/// hook logs and the app records as not read, with why.
#[test]
fn a_store_laid_out_as_another_persons_machine_is_read_and_says_what_it_cannot_read() -> Res<()> {
    let root = fresh("someone")?;
    let home = root.join("Users").join("sam");
    let store = home.join(".claude").join("projects");
    let sessions = [
        ("-home-sam-shop", "a1b2c3d4-0000-4000-8000-000000000001"),
        ("-home-sam-shop", "a1b2c3d5-0000-4000-8000-000000000002"),
        ("D--clients-api", "e5f6a7b8-0000-4000-8000-000000000003"),
        (
            "-Users-sam-notes-wiki",
            "c9d0e1f2-0000-4000-8000-000000000004",
        ),
    ];
    for (k, (project, sid)) in sessions.iter().enumerate() {
        let k = u64::try_from(k).unwrap_or(0);
        put(
            &store.join(project).join(format!("{sid}.jsonl")),
            &session(sid, 20_u64.saturating_add(k)),
            k.saturating_add(1).saturating_mul(60),
        )?;
    }
    let repo = home.join("shop");
    let data =
        to_value(&read_all(&args_of(&home, &repo), &mut Diag::default()).map_err(|e| io(&e))?)?;
    assert_eq!(
        session_ids(&data),
        ["a1b2c3d4", "a1b2c3d5", "c9d0e1f2", "e5f6a7b8"],
        "every project is read"
    );
    let scope = data.get("scope").ok_or("no scope")?;
    assert_eq!(scope.get("whole"), Some(&Value::Bool(true)));
    assert_eq!(scope_num(&data, "projects"), Some(3));
    assert_eq!(scope_num(&data, "projectsRead"), Some(3));
    let not_read: Vec<&str> = scope
        .get("notRead")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|n| n.get("what").and_then(Value::as_str))
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(not_read, ["hook logs", "desktop app records"]);
    let whys = scope
        .get("notRead")
        .map(Value::to_string)
        .unwrap_or_default();
    assert!(whys.contains("no folder"), "{whys}");
    std::fs::remove_dir_all(&root).ok();
    Ok(())
}

/// A hook call of a shown session is in the page's data with its log's name and its line's byte offset (the pair the
/// stream's event carries for the same line).
#[test]
fn a_hook_call_in_the_data_carries_its_log_and_offset() -> Res<()> {
    let root = fresh("hook")?;
    let home = root.join("home");
    let repo = root.join("repo");
    let sid = "f00dcafe-0000-4000-8000-000000000001";
    put(
        &home
            .join(".claude")
            .join("projects")
            .join("C--some-project")
            .join(format!("{sid}.jsonl")),
        &session(sid, 10),
        60,
    )?;
    let first = "{\"t\":1796125800000,\"session\":\"other\",\"decision\":\"allow\"}\n";
    let second = format!("{{\"t\":1796125860000,\"session\":\"{sid}\",\"decision\":\"deny\"}}\n");
    put(
        &repo.join(".claude").join("logs").join("tier-hook.jsonl"),
        &format!("{first}{second}"),
        60,
    )?;
    let data =
        to_value(&read_all(&args_of(&home, &repo), &mut Diag::default()).map_err(|e| io(&e))?)?;
    let hook = data
        .get("events")
        .and_then(Value::as_array)
        .and_then(|a| {
            a.iter()
                .find(|e| e.get("part").and_then(Value::as_str) == Some("hook:tier-hook"))
        })
        .ok_or("no hook event")?;
    assert_eq!(hook.get("log").and_then(Value::as_str), Some("tier-hook"));
    assert_eq!(
        hook.get("off").and_then(Value::as_u64),
        u64::try_from(first.len()).ok()
    );
    std::fs::remove_dir_all(&root).ok();
    Ok(())
}
