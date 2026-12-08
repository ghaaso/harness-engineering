//! ts-S21 (r58-1011: the tool reads anyone's Claude Code): the program run as a user runs it, with the store of sessions
//! moved by `CLAUDE_CONFIG_DIR` away from the home folder, on a project that is not this repository, whose hooks are no
//! `.mjs` files (`python3 tools/format_check.py`, named `format_check`) and whose hook logs lie in its own folder.
//!
//! - the moved store is read (the session is in `/data.json`) and watched (a session written after the start comes in);
//! - `/fail` for that hook answers from its log (refused) and from the transcript's hook errors (failed), found in the
//!   moved store;
//! - a hook with no log and no error answers with no items, not an error.
//!
//! Every folder is made under the build's temp folder; no name of a real machine is used.

use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

type Res<T> = Result<T, String>;

const SID: &str = "abcdef01-2345-4678-9abc-def012345678";
const LATER: &str = "0badc0de-1111-4222-8333-444455556666";

fn fresh(name: &str) -> Res<PathBuf> {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("store_and_hooks_{name}"));
    if d.exists() {
        std::fs::remove_dir_all(&d).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

fn put(path: &Path, text: &str) -> Res<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, text).map_err(|e| e.to_string())
}

fn dash(p: &Path) -> String {
    p.to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

fn session_text(sid: &str, project: &Path, extra: &[Value]) -> String {
    let cwd = project.to_string_lossy().to_string();
    let mut lines = vec![
        json!({"type": "user", "sessionId": sid, "cwd": cwd, "timestamp": "2026-12-01T10:00:00.000Z",
            "message": {"role": "user", "content": "please look"}}),
        json!({"type": "assistant", "sessionId": sid, "cwd": cwd, "timestamp": "2026-12-01T10:02:00.000Z",
            "message": {"id": format!("m-{sid}"), "role": "assistant", "stop_reason": "end_turn",
            "content": [{"type": "tool_use", "id": format!("c-{sid}"), "name": "Bash", "input": {"command": "ls"}}],
            "usage": {"input_tokens": 10, "output_tokens": 5}}}),
    ];
    lines.extend(extra.iter().cloned());
    lines.iter().map(|l| format!("{l}\n")).collect()
}

/// The program, stopped when the test ends.
struct Program(Child);

impl Drop for Program {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
    }
}

fn free_port() -> Res<u16> {
    let l = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    l.local_addr().map(|a| a.port()).map_err(|e| e.to_string())
}

fn get(port: u16, path: &str) -> String {
    let Ok(mut s) = TcpStream::connect(("127.0.0.1", port)) else {
        return String::new();
    };
    s.set_read_timeout(Some(Duration::from_secs(20))).ok();
    let raw = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n");
    if s.write_all(raw.as_bytes()).is_err() {
        return String::new();
    }
    let mut out = Vec::new();
    s.read_to_end(&mut out).ok();
    String::from_utf8_lossy(&out).into_owned()
}

fn body(answer: &str) -> &str {
    answer.split_once("\r\n\r\n").map_or("", |(_, b)| b)
}

/// Asks `path` until `ok` holds of the answer, for at most `secs` seconds; the last answer.
fn until(port: u16, path: &str, secs: u64, ok: &dyn Fn(&str) -> bool) -> String {
    let end = Instant::now().checked_add(Duration::from_secs(secs));
    loop {
        let a = get(port, path);
        if ok(&a) || end.is_none_or(|e| Instant::now() > e) {
            return a;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

fn items(answer: &str) -> Res<Vec<Value>> {
    let v: Value = serde_json::from_str(body(answer)).map_err(|e| format!("{e}: {answer}"))?;
    Ok(v.get("items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default())
}

/// A hook whose command is `python3 tools/format_check.py`: no `.mjs`, a name with `_`.
#[test]
fn a_store_moved_by_claude_config_dir_is_read_and_watched_and_another_projects_hooks_are_found()
-> Res<()> {
    case("moved", "format_check", "python3 tools/format_check.py")
}

/// The same with a hook named as this repository's are (`hooks/<name>.mjs`): only the store's place is new here.
#[test]
fn a_store_moved_by_claude_config_dir_is_searched_for_a_sessions_hook_errors() -> Res<()> {
    case("moved-mjs", "lint-gate", "node x/hooks/lint-gate.mjs")
}

/// The program on a home whose store `CLAUDE_CONFIG_DIR` moved, for a project with one hook `name` run by `command`.
fn case(tag: &str, name: &str, command: &str) -> Res<()> {
    let root = fresh(tag)?;
    let home = root.join("home").join("sam");
    let config = root.join("elsewhere").join("claude-config");
    let project = root.join("work").join("shop");
    let logs = project.join(".claude").join("logs");
    let front = root.join("front");
    std::fs::create_dir_all(&home).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(front.join("live")).map_err(|e| e.to_string())?;
    put(&front.join("index.html"), "<!doctype html><title>t</title>")?;
    put(
        &project.join(".claude").join("settings.json"),
        &json!({"hooks": {"PreToolUse": [{"matcher": "Bash",
            "hooks": [{"type": "command", "command": command}]}]}})
        .to_string(),
    )?;
    let t = 1_796_119_300_000.0_f64;
    put(
        &logs.join(format!("{name}.jsonl")),
        &format!(
            "{}\n",
            json!({"t": t, "session": SID, "decision": "deny", "reason": "not formatted"})
        ),
    )?;
    let error = json!({"type": "system", "subtype": "stop_hook_summary", "sessionId": SID,
        "timestamp": "2026-12-01T10:03:00.000Z", "hookErrors": [format!("[{command}]: boom, line 3")]});
    let store = config.join("projects").join(dash(&project));
    put(
        &store.join(format!("{SID}.jsonl")),
        &session_text(SID, &project, &[error]),
    )?;

    let port = free_port()?;
    let child = Command::new(env!("CARGO_BIN_EXE_server"))
        .args(["--port", &port.to_string(), "--now", "1796126400000"])
        .arg("--home")
        .arg(&home)
        .arg("--repo")
        .arg(&project)
        .arg("--logs")
        .arg(&logs)
        .arg("--front")
        .arg(&front)
        .env("CLAUDE_CONFIG_DIR", &config)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let _program = Program(child);

    let data = until(port, "/data.json", 60, &|a| {
        a.starts_with("HTTP/1.1 200") && a.contains("abcdef01")
    });
    assert!(
        data.contains("abcdef01"),
        "the moved store was not read: {data:.400}"
    );

    let refused = until(
        port,
        &format!("/fail?session=abcdef01&part=hook%3A{name}&result=refused"),
        10,
        &|a| a.starts_with("HTTP/1.1 200"),
    );
    let got = items(&refused)?;
    assert_eq!(got.len(), 1, "the log of a hook not named .mjs: {refused}");

    let failed = get(
        port,
        &format!("/fail?session=abcdef01&part=hook%3A{name}&result=failed"),
    );
    let got = items(&failed)?;
    assert!(
        got.iter().any(|i| i
            .get("text")
            .and_then(Value::as_str)
            .is_some_and(|x| x.contains("boom"))),
        "the transcript's hook error in the moved store: {failed}"
    );

    let none = get(
        port,
        "/fail?session=abcdef01&part=hook%3Anothing-here&result=failed",
    );
    assert!(none.starts_with("HTTP/1.1 200"), "{none}");
    assert!(items(&none)?.is_empty(), "{none}");

    put(
        &store.join(format!("{LATER}.jsonl")),
        &session_text(LATER, &project, &[]),
    )?;
    let later = until(port, "/data.json", 40, &|a| a.contains("0badc0de"));
    assert!(
        later.contains("0badc0de"),
        "a session written in the moved store after the start was not seen"
    );
    Ok(())
}
