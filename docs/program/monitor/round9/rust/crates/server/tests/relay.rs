//! The live relay end to end through the server program (step 1.3, R-025): the page's `POST /outbox` as today, then the
//! session's mod takes the item on `GET /relay` and reports on `POST /relay/report`; another site is refused on both;
//! every step is a line of `<front>/live/relay.jsonl`. Listens on 127.0.0.1 on a port the system gives.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use server::app::{self, Options};

const FULL: &str = "9c62e3ac-b773-4608-8e32-efcfe82f67b0";

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("server-relay-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&d).ok();
    for sub in [["home", ".claude"], ["repo", ".claude"], ["front", "live"]] {
        std::fs::create_dir_all(sub.iter().fold(d.clone(), |p, s| p.join(s))).ok();
    }
    std::fs::create_dir_all(d.join("repo").join(".claude").join("logs")).ok();
    std::fs::write(d.join("front").join("index.html"), "<!doctype html>").ok();
    d
}

/// "Now" of the program in these tests: 18 November 2026, about 11:06 UTC, an hour after the sessions below.
const NOW: f64 = 1_795_000_000_000.0;

/// A session of the made-up home, `<home>/.claude/projects/C--work/<sid>.jsonl`: a message from him at 10:00, then at
/// 10:01 a closing report that asks him (`ask`: it waits for him) or a plain call (`!ask`: it does not).
fn write_session(d: &Path, sid: &str, ask: bool) {
    let project = d
        .join("home")
        .join(".claude")
        .join("projects")
        .join("C--work");
    std::fs::create_dir_all(&project).ok();
    let him = serde_json::json!({"type": "user", "sessionId": sid, "cwd": "C:\\work", "timestamp":
        "2026-11-18T10:00:00.000Z", "message": {"role": "user", "content": "Build the page"}});
    let call = if ask {
        serde_json::json!({"type": "tool_use", "id": format!("c-{sid}"), "name": "mcp__work__wrap_up",
            "input": {"recap": "The page is built. Shall I go on with the tests?", "ask": true}})
    } else {
        serde_json::json!({"type": "tool_use", "id": format!("c-{sid}"), "name": "Bash",
            "input": {"command": "ls"}})
    };
    let report = serde_json::json!({"type": "assistant", "sessionId": sid, "timestamp": "2026-11-18T10:01:00.000Z",
        "message": {"id": format!("m-{sid}"), "role": "assistant", "content": [call],
        "usage": {"input_tokens": 10, "output_tokens": 5}}});
    std::fs::write(
        project.join(format!("{sid}.jsonl")),
        format!("{him}\n{report}\n"),
    )
    .ok();
}

fn start(d: &Path) -> u16 {
    start_at(d, None)
}

/// The program on a port the system gives, with "now" fixed at `now` (it runs on from there).
fn start_at(d: &Path, now: Option<f64>) -> u16 {
    let listener = app::bind(0);
    assert!(listener.is_ok(), "cannot bind 127.0.0.1:0");
    let Ok(listener) = listener else { return 0 };
    let port = listener.local_addr().map_or(0, |a| a.port());
    let opts = Options {
        port,
        repo: d.join("repo").to_string_lossy().into_owned(),
        home: d.join("home").to_string_lossy().into_owned(),
        logs: d.join("repo").join(".claude").join("logs"),
        front: d.join("front"),
        now,
    };
    std::thread::spawn(move || app::serve(&listener, &opts).is_ok());
    port
}

/// Waits up to 20 s for the program's first read to hold the session `short`; its status word as the data says it.
fn status_once_read(port: u16, short: &str) -> Option<String> {
    let end = std::time::Instant::now().checked_add(Duration::from_secs(20))?;
    while std::time::Instant::now() < end {
        let reply = get(port, "/data.json", "");
        let data: serde_json::Value = reply
            .split_once("\r\n\r\n")
            .and_then(|(_, body)| serde_json::from_str(body).ok())
            .unwrap_or_default();
        let found = data
            .get("sessions")
            .and_then(|s| s.as_array())
            .and_then(|a| {
                a.iter()
                    .find(|s| s.get("id").and_then(|i| i.as_str()) == Some(short))
            })
            .map(|s| {
                s.get("status")
                    .and_then(|st| st.get("value"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("not known")
                    .to_owned()
            });
        if found.is_some() {
            return found;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    None
}

/// The program on a made-up home where session 9c62e3ac waits for him, once its first read holds it.
fn start_waiting(name: &str) -> (PathBuf, u16) {
    let d = folder(name);
    write_session(&d, FULL, true);
    let port = start_at(&d, Some(NOW));
    let status = status_once_read(port, "9c62e3ac");
    assert_eq!(status.as_deref(), Some("waits for you"), "the fixture");
    (d, port)
}

fn page_origin(port: u16) -> String {
    format!("Origin: http://127.0.0.1:{port}\r\n")
}

/// The types of the relay log's lines, in order.
fn log_types(d: &Path) -> Vec<String> {
    let log = std::fs::read_to_string(d.join("front").join("live").join("relay.jsonl"))
        .unwrap_or_default();
    log.lines()
        .filter_map(|l| l.split("\"type\":\"").nth(1))
        .filter_map(|r| r.split('"').next())
        .map(str::to_owned)
        .collect()
}

fn ask(port: u16, raw: &str) -> String {
    let Ok(mut s) = TcpStream::connect(("127.0.0.1", port)) else {
        return String::new();
    };
    s.set_read_timeout(Some(Duration::from_secs(20))).ok();
    if s.write_all(raw.as_bytes()).is_err() {
        return String::new();
    }
    let mut out = Vec::new();
    s.read_to_end(&mut out).ok();
    String::from_utf8_lossy(&out).into_owned()
}

fn get(port: u16, path: &str, extra: &str) -> String {
    ask(
        port,
        &format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n{extra}\r\n"),
    )
}

fn post(port: u16, path: &str, body: &str, extra: &str) -> String {
    ask(
        port,
        &format!(
            "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n{extra}\r\n{body}",
            body.len()
        ),
    )
}

#[test]
fn an_answer_from_the_page_reaches_its_session_once() {
    let (d, port) = start_waiting("answer");

    let queued = post(
        port,
        "/outbox",
        r#"{"kind":"answer","session":"9c62e3ac","text":"Go on"}"#,
        &page_origin(port),
    );
    assert!(
        queued.starts_with("HTTP/1.1 200")
            && queued.ends_with(r#"{"ok":true,"queued":true,"id":"r1","state":"accepted"}"#),
        "{queued}"
    );
    let outbox = std::fs::read_to_string(d.join("front").join("live").join("outbox.jsonl"))
        .unwrap_or_default();
    assert!(outbox.contains(r#""kind":"answer","session":"9c62e3ac","text":"Go on"}"#));

    let cross = get(
        port,
        &format!("/relay?session={FULL}"),
        "Sec-Fetch-Site: cross-site\r\n",
    );
    assert!(cross.starts_with("HTTP/1.1 403"), "{cross}");

    let taken = get(port, &format!("/relay?session={FULL}"), "");
    assert!(
        taken.ends_with(r#"{"ok":true,"items":[{"id":"r1","kind":"answer","text":"Go on"}]}"#),
        "{taken}"
    );
    let again = get(port, &format!("/relay?session={FULL}"), "");
    assert!(again.ends_with(r#"{"ok":true,"items":[]}"#), "{again}");

    let report = post(
        port,
        "/relay/report",
        &format!(r#"{{"session":"{FULL}","item":"r1","step":"submit-resolved","ms":26}}"#),
        "",
    );
    assert!(report.starts_with("HTTP/1.1 200"), "{report}");
    let foreign = post(
        port,
        "/relay/report",
        r#"{"session":"x","step":"y"}"#,
        "Origin: https://example.com\r\n",
    );
    assert!(foreign.starts_with("HTTP/1.1 403"), "{foreign}");

    assert_eq!(log_types(&d), ["queued", "delivered", "report"]);
}

/// O1: an answer is for a wait that is open now. Session 9c62e3ac's latest reading shows it not waiting (its last
/// record is a plain call), so the answer is refused with 409 and nothing is queued: no line in the outbox, no item for
/// the session's mod, and the relay log says refused, never queued.
#[test]
fn an_answer_to_a_session_not_waiting_gets_409_and_nothing_is_queued() {
    let d = folder("notwaiting");
    write_session(&d, FULL, false);
    let port = start_at(&d, Some(NOW));
    let status = status_once_read(port, "9c62e3ac");
    assert!(
        status.as_deref().is_some_and(|s| s != "waits for you"),
        "the fixture: {status:?}"
    );

    let refused = post(
        port,
        "/outbox",
        r#"{"kind":"answer","session":"9c62e3ac","text":"x","wait":123}"#,
        &page_origin(port),
    );
    assert!(refused.starts_with("HTTP/1.1 409"), "{refused}");
    assert!(
        refused.contains(r#""ok":false"#) && refused.contains(r#""state":"refused""#),
        "{refused}"
    );
    assert!(!refused.contains(r#""id""#), "{refused}");
    let outbox = std::fs::read_to_string(d.join("front").join("live").join("outbox.jsonl"))
        .unwrap_or_default();
    assert!(outbox.is_empty(), "{outbox}");
    let taken = get(port, &format!("/relay?session={FULL}"), "");
    assert!(taken.ends_with(r#"{"ok":true,"items":[]}"#), "{taken}");
    let types = log_types(&d);
    assert!(!types.iter().any(|t| t == "queued"), "{types:?}");
}

/// O1: an answer that names a wait other than the open one (the wait it was written for is over) is refused.
#[test]
fn an_answer_to_a_wait_that_is_over_gets_409() {
    let (d, port) = start_waiting("oldwait");
    let refused = post(
        port,
        "/outbox",
        r#"{"kind":"answer","session":"9c62e3ac","text":"Go on","wait":-5}"#,
        &page_origin(port),
    );
    assert!(refused.starts_with("HTTP/1.1 409"), "{refused}");
    let taken = get(port, &format!("/relay?session={FULL}"), "");
    assert!(taken.ends_with(r#"{"ok":true,"items":[]}"#), "{taken}");
    std::fs::remove_dir_all(&d).ok();
}

/// O4: an item the relay refuses (a session id too short to name one session) is told to the page as refused, with no
/// id, never as queued.
#[test]
fn a_refused_item_is_not_reported_as_queued() {
    let (d, port) = start_waiting("refused");
    let reply = post(
        port,
        "/outbox",
        r#"{"kind":"answer","session":"abc","text":"x"}"#,
        &page_origin(port),
    );
    assert!(!reply.contains(r#""queued":true"#), "{reply}");
    assert!(reply.contains(r#""state":"refused""#), "{reply}");
    assert!(!reply.contains(r#""id""#), "{reply}");
    assert!(!reply.starts_with("HTTP/1.1 200"), "{reply}");
    std::fs::remove_dir_all(&d).ok();
}

/// O4: an undo that comes after the stop went to the session says too late, with the stop's id; it is not told as
/// undone or queued.
#[test]
fn an_undo_after_delivery_says_too_late() {
    let (d, port) = start_waiting("toolate");
    let stop = post(
        port,
        "/outbox",
        r#"{"kind":"stop","session":"9c62e3ac","text":""}"#,
        &page_origin(port),
    );
    assert!(
        stop.ends_with(r#"{"ok":true,"queued":true,"id":"r1","state":"accepted"}"#),
        "{stop}"
    );
    std::thread::sleep(Duration::from_millis(8_700));
    let taken = get(port, &format!("/relay?session={FULL}"), "");
    assert!(
        taken.ends_with(r#"{"ok":true,"items":[{"id":"r1","kind":"stop"}]}"#),
        "{taken}"
    );
    let undo = post(
        port,
        "/outbox",
        r#"{"kind":"undo-stop","session":"9c62e3ac","text":""}"#,
        &page_origin(port),
    );
    assert!(undo.starts_with("HTTP/1.1 409"), "{undo}");
    assert!(
        undo.contains(r#""id":"r1""#) && undo.contains(r#""state":"too-late""#),
        "{undo}"
    );
    assert!(!undo.contains(r#""queued":true"#), "{undo}");
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn a_cross_site_outbox_post_queues_nothing() {
    let d = folder("cross");
    let port = start(&d);
    let refused = post(
        port,
        "/outbox",
        r#"{"kind":"answer","session":"9c62e3ac","text":"rm -rf"}"#,
        "Origin: https://example.com\r\n",
    );
    assert!(refused.starts_with("HTTP/1.1 403"), "{refused}");
    let taken = get(port, &format!("/relay?session={FULL}"), "");
    assert!(taken.ends_with(r#"{"ok":true,"items":[]}"#), "{taken}");
}
