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

fn start(d: &Path) -> u16 {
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
        now: None,
    };
    std::thread::spawn(move || app::serve(&listener, &opts).is_ok());
    port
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
    let d = folder("answer");
    let port = start(&d);

    let queued = post(
        port,
        "/outbox",
        r#"{"kind":"answer","session":"9c62e3ac","text":"Go on"}"#,
        &format!("Origin: http://127.0.0.1:{port}\r\n"),
    );
    assert!(
        queued.starts_with("HTTP/1.1 200") && queued.ends_with(r#"{"ok":true,"queued":true}"#),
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

    let log = std::fs::read_to_string(d.join("front").join("live").join("relay.jsonl"))
        .unwrap_or_default();
    let types: Vec<&str> = log
        .lines()
        .filter_map(|l| l.split("\"type\":\"").nth(1))
        .filter_map(|r| r.split('"').next())
        .collect();
    assert_eq!(types, ["queued", "delivered", "report"], "{log}");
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
