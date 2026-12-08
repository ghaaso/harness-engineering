//! The read cache between starts of the built server program (tr-U16): a start after another build of the program ran on
//! the same home parses no transcript again. Two builds on one home are the owner's installed program and a check's copy;
//! when both kept one cache file, each start of one found the other's file, threw it away and read the whole store.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

/// A made-up home with five sessions, a repository with an empty hook log, and a page folder.
fn folder() -> PathBuf {
    let d = std::env::temp_dir().join(format!("server-restart-{}", std::process::id()));
    std::fs::remove_dir_all(&d).ok();
    for k in 0..5 {
        let sid = format!("a{k}a{k}a{k}a{k}-{k}");
        let project = d
            .join("home")
            .join(".claude")
            .join("projects")
            .join(format!("C--r{k}"));
        std::fs::create_dir_all(&project).ok();
        let a = serde_json::json!({"type": "user", "sessionId": sid, "cwd": "/srv/work", "timestamp":
            "2026-11-18T10:00:00.000Z", "message": {"role": "user", "content": "hello"}});
        let b = serde_json::json!({"type": "assistant", "sessionId": sid, "timestamp": "2026-11-18T10:01:00.000Z",
            "message": {"id": format!("m-{sid}"), "role": "assistant", "content": [{"type": "tool_use",
            "id": format!("c-{sid}"), "name": "Bash", "input": {"command": "ls"}}],
            "usage": {"input_tokens": 10, "output_tokens": 5}}});
        std::fs::write(project.join(format!("{sid}.jsonl")), format!("{a}\n{b}\n")).ok();
    }
    let logs = d.join("repo").join(".claude").join("logs");
    std::fs::create_dir_all(&logs).ok();
    std::fs::write(logs.join("tier-hook.jsonl"), "").ok();
    std::fs::create_dir_all(d.join("front").join("live")).ok();
    std::fs::write(d.join("front").join("index.html"), "<!doctype html>").ok();
    d
}

fn free_port() -> u16 {
    TcpListener::bind(("127.0.0.1", 0))
        .and_then(|l| l.local_addr())
        .map_or(0, |a| a.port())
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

/// Whether the program's cache folder of `home` holds a cache file written at or after `since`.
fn saved_since(home: &Path, since: SystemTime) -> bool {
    let dir = reader::cache::cache_dir_of(home);
    std::fs::read_dir(dir).is_ok_and(|es| {
        es.flatten().any(|e| {
            e.path().extension().is_some_and(|x| x == "bin")
                && e.metadata()
                    .and_then(|m| m.modified())
                    .is_ok_and(|t| t >= since)
        })
    })
}

/// Starts the program `exe` on the folder `d`, waits for its whole read and for its cache to be kept, stops it, and
/// returns the bytes of transcripts and hook logs it parsed (from its "read step" lines).
fn bytes_parsed_by_a_start(exe: &Path, d: &Path) -> Option<u64> {
    let port = free_port();
    let home = d.join("home");
    let since = SystemTime::now();
    let mut child = Command::new(exe)
        .args(["--port", &port.to_string(), "--now", "1795000000000"])
        .arg("--home")
        .arg(&home)
        .arg("--repo")
        .arg(d.join("repo"))
        .arg("--front")
        .arg(d.join("front"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    let err = child.stderr.take()?;
    let lines = std::thread::spawn(move || {
        BufReader::new(err)
            .lines()
            .map_while(Result::ok)
            .collect::<Vec<_>>()
    });
    let at = Instant::now();
    let mut whole = false;
    while at.elapsed() < Duration::from_secs(30) {
        whole = whole || get(port, "/data.json").contains("\"whole\":true");
        if whole && saved_since(&home, since) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    child.kill().ok();
    child.wait().ok();
    let lines = lines.join().ok()?;
    assert!(whole, "no whole read: {lines:?}");
    assert!(
        saved_since(&home, since),
        "the cache was not kept: {lines:?}"
    );
    Some(
        lines
            .iter()
            .filter_map(|l| {
                l.strip_suffix(" bytes parsed")?
                    .rsplit(' ')
                    .next()?
                    .parse::<u64>()
                    .ok()
            })
            .fold(0_u64, u64::saturating_add),
    )
}

/// Two starts of the built server on one store, another build of the program started on the same home between them
/// (the same program with one byte more: another build to the cache's key): the second start parses no transcript again.
#[test]
fn a_second_start_after_another_build_ran_on_the_home_parses_no_transcript_again() {
    let d = folder();
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_server"));
    let other = d.join("other").join("server.exe");
    std::fs::create_dir_all(d.join("other")).ok();
    let mut bytes = std::fs::read(&exe).unwrap_or_default();
    bytes.push(0);
    assert!(std::fs::write(&other, &bytes).is_ok());

    let first = bytes_parsed_by_a_start(&exe, &d);
    assert!(
        first.is_some_and(|n| n > 0),
        "the first start parses the store: {first:?}"
    );
    let between = bytes_parsed_by_a_start(&other, &d);
    assert!(
        between.is_some_and(|n| n > 0),
        "the other build parses the store: {between:?}"
    );
    let second = bytes_parsed_by_a_start(&exe, &d);
    assert_eq!(second, Some(0), "bytes parsed again at the second start");
    std::fs::remove_dir_all(&d).ok();
}
