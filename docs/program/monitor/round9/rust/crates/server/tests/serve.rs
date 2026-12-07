//! The server program end to end on a made-up home, repository and page folder: the page, `/data.json` (503, then the
//! reader's data), `/live` (a tick at once, then a `hook` event for a line a hook appends), a fence refusing another
//! site, and 404 for anything else. Listens on 127.0.0.1 on a port the system gives.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use server::app::{self, Options};

const PAGE: &str = "<!doctype html><title>Sessions: now</title>";

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("server-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&d).ok();
    for sub in [["home", ".claude"], ["repo", ".claude"], ["front", "live"]] {
        std::fs::create_dir_all(sub.iter().fold(d.clone(), |p, s| p.join(s))).ok();
    }
    std::fs::create_dir_all(d.join("repo").join(".claude").join("logs")).ok();
    std::fs::write(d.join("front").join("index.html"), PAGE).ok();
    std::fs::write(
        d.join("repo")
            .join(".claude")
            .join("logs")
            .join("tier-hook.jsonl"),
        "",
    )
    .ok();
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
        now: Some(1_795_000_000_000.0),
    };
    std::thread::spawn(move || app::serve(&listener, &opts).is_ok());
    port
}

/// Sends a raw request; the whole answer (the server closes after it).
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

fn get(port: u16, path: &str) -> String {
    ask(
        port,
        &format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"),
    )
}

#[test]
fn the_server_answers_as_today() {
    let d = folder("serve");
    let port = start(&d);

    let page = get(port, "/");
    assert!(page.starts_with("HTTP/1.1 200 OK\r\ncontent-type: text/html; charset=utf-8\r\ncache-control: no-store\r\n"), "{page}");
    assert!(page.ends_with(PAGE));
    assert!(get(port, "/index.html").ends_with(PAGE));

    let none = get(port, "/nothing");
    assert!(
        none.starts_with("HTTP/1.1 404") && none.ends_with("{\"ok\":false}"),
        "{none}"
    );
    assert!(ask(port, "GET / HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 400"));

    let other = ask(
        port,
        &format!(
            "GET /file?path=README.md HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nSec-Fetch-Site: cross-site\r\n\r\n"
        ),
    );
    assert!(
        other.starts_with("HTTP/1.1 403")
            && other.ends_with("{\"ok\":false,\"reason\":\"not from the page\"}"),
        "{other}"
    );

    // /data.json: 503 until the first read, then the reader's data with this "now"
    let end = Instant::now()
        .checked_add(Duration::from_secs(60))
        .unwrap_or_else(Instant::now);
    let mut data = get(port, "/data.json");
    while !data.starts_with("HTTP/1.1 200") && Instant::now() < end {
        assert!(data.starts_with("HTTP/1.1 503"), "{data}");
        std::thread::sleep(Duration::from_millis(100));
        data = get(port, "/data.json");
    }
    assert!(
        data.contains("content-type: application/json\r\ncache-control: no-store\r\n"),
        "{data}"
    );
    assert!(
        data.contains("\"madeMs\":1795000"),
        "{}",
        data.get(..400).unwrap_or_default()
    );

    // /live: a tick at once, then a hook event for a line appended now
    let Ok(mut live) = TcpStream::connect(("127.0.0.1", port)) else {
        unreachable!("no connection for /live")
    };
    live.set_read_timeout(Some(Duration::from_secs(10))).ok();
    assert!(
        live.write_all(format!("GET /live HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n").as_bytes())
            .is_ok()
    );
    let mut seen = String::new();
    let mut buf = [0u8; 4096];
    let mut wrote = false;
    let end = Instant::now()
        .checked_add(Duration::from_secs(10))
        .unwrap_or_else(Instant::now);
    while !seen.contains("event: hook") && Instant::now() < end {
        if let Ok(n) = live.read(&mut buf) {
            seen.push_str(&String::from_utf8_lossy(buf.get(..n).unwrap_or_default()));
        }
        if !wrote && seen.contains("event: tick") {
            std::thread::sleep(Duration::from_millis(300));
            let log = d
                .join("repo")
                .join(".claude")
                .join("logs")
                .join("tier-hook.jsonl");
            let line = "{\"t\":1795000000000,\"session\":\"abcdef12-x\",\"decision\":\"deny\"}\n";
            assert!(
                std::fs::OpenOptions::new()
                    .append(true)
                    .open(log)
                    .and_then(|mut f| f.write_all(line.as_bytes()))
                    .is_ok()
            );
            wrote = true;
        }
    }
    assert!(
        seen.starts_with("HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\n"),
        "{seen}"
    );
    assert!(seen.contains("event: tick\ndata: {\"now\":"), "{seen}");
    assert!(seen.contains("event: hook\ndata: {\"t\":"), "{seen}");
    assert!(
        seen.contains(
            "\"session\":\"abcdef12\",\"part\":\"hook:tier-hook\",\"result\":\"refused\"}"
        ),
        "{seen}"
    );
    std::fs::remove_dir_all(&d).ok();
}

/// O10 (R-026): the page the program serves holds the replay only for `?replay`. A live start empties the replay's
/// sessions, events, waits and owner messages before the first draw, so the first state is "Reading your sessions".
#[test]
fn a_live_start_never_draws_the_bundled_replay() {
    let real = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("app")
        .join("src-tauri")
        .join("front")
        .join("index.html");
    let page = std::fs::read_to_string(&real).unwrap_or_default();
    assert!(page.len() > 100_000, "the real page is not at {real:?}");

    let d = folder("replay");
    assert!(std::fs::write(d.join("front").join("index.html"), &page).is_ok());
    let port = start(&d);
    let served = get(port, "/");
    assert!(
        served.ends_with(page.as_str()),
        "the page is not served as it is"
    );

    let at = |needle: &str| served.find(needle);
    let guard = at("if (LIVE) {\n    var emptied = JSON.parse(window.TOOL_RAW);");
    assert!(guard.is_some(), "no live start empties the replay");
    let guard = guard.unwrap_or(usize::MAX);
    assert!(
        served.contains("emptyReplay(emptied); window.TOOL_RAW = JSON.stringify(emptied);"),
        "the first data text is not the emptied one"
    );
    assert!(served.contains("emptyReplay(D); window.TOOL_INDEX(D);"));
    assert!(
        served.contains("d.sessions = []; d.events = []; d.waiting = [];"),
        "the replay's sessions, events and waits are not dropped"
    );
    // the guard runs before anything reads the replay's start, state or first draw
    for first_use in [
        "var T0 = D.replayStart",
        "var rawState = D.stateAt",
        "G.update(dataText(window.TOOL_RAW))",
    ] {
        let u = at(first_use);
        assert!(u.is_some(), "{first_use} is gone");
        assert!(guard < u.unwrap_or(0), "the guard comes after {first_use}");
    }
    assert!(served.contains("toast('Reading your sessions&hellip;'"));

    // the replay itself is unchanged and still chosen by `?replay`
    assert!(served.contains("LIVE = SERVED && !Q.has('replay')"));
    assert_eq!(
        served
            .matches("window.TOOL_DATA = {\"generated\":\"2026-11-24\"")
            .count(),
        1
    );
    assert!(served.contains(
        "window.TOOL_RAW = JSON.stringify(window.TOOL_DATA);\nwindow.TOOL_INDEX(window.TOOL_DATA);"
    ));
    std::fs::remove_dir_all(&d).ok();
}
