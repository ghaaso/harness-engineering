//! FM-23.held for the fences: while a second process (PowerShell) holds a repository file and the outbox open for
//! append, `GET /file` reads the file and `POST /outbox` appends to the outbox, every time.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use server::js::{self, Json};
use server::{Config, Fences, Launcher, Reply, Request};

const ROUNDS: usize = 3;

struct NoEditor;

impl Launcher for NoEditor {
    fn open_in_editor(&self, _target: &str) -> std::io::Result<()> {
        Err(std::io::Error::other("no editor in this test"))
    }
}

/// The holding process; ended when the test ends, whatever its result.
struct Holder(Child);

impl Drop for Holder {
    fn drop(&mut self) {
        if self.0.kill().is_ok() {
            self.0.wait().ok();
        }
    }
}

/// Starts PowerShell holding each file open for append (share mode read and write, as a log writer has it) and waits
/// until it says the files are open.
fn hold(files: &[&Path]) -> Result<Holder, String> {
    let opens: String = files
        .iter()
        .enumerate()
        .map(|(i, f)| {
            format!(
                "$h{i} = [IO.File]::Open('{}', 'Append', 'Write', 'ReadWrite'); ",
                f.display()
            )
        })
        .collect();
    let script = format!(
        "{opens}[Console]::Out.WriteLine('ready'); [Console]::Out.Flush(); Start-Sleep -Seconds 120"
    );
    let mut child = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("PowerShell could not be started: {e}"))?;
    let out = child.stdout.take().ok_or("no stdout from PowerShell")?;
    let holder = Holder(child);
    let mut line = String::new();
    BufReader::new(out)
        .read_line(&mut line)
        .map_err(|e| format!("PowerShell's answer: {e}"))?;
    if line.trim() != "ready" {
        return Err(format!("PowerShell did not open the files: {line:?}"));
    }
    Ok(holder)
}

fn json_body(r: Option<Reply>) -> Option<(u16, Json)> {
    match r? {
        Reply::Answer { status, body, .. } => js::parse(&body).map(|j| (status, j)),
        Reply::CloseWithoutAnswer => None,
    }
}

fn work_dir() -> Result<PathBuf, String> {
    let dir = std::env::temp_dir().join(format!("server-held-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir)
}

#[test]
fn reads_and_appends_succeed_while_another_process_holds_the_files() -> Result<(), String> {
    let repo = work_dir()?;
    let file = repo.join("held.txt");
    let outbox = repo.join("outbox.jsonl");
    std::fs::write(&file, "held open\n").map_err(|e| e.to_string())?;
    std::fs::write(&outbox, "").map_err(|e| e.to_string())?;
    let fences = Fences::new(
        Config {
            repo: repo.clone(),
            home: repo.clone(),
            logs: repo.clone(),
            folders: Vec::new(),
            outbox: outbox.clone(),
        },
        NoEditor,
    );
    let holder = hold(&[&file, &outbox])?;
    let host = Some("127.0.0.1:7419");
    let mut results = Vec::new();
    for _ in 0..ROUNDS {
        let read = fences.handle(&Request {
            method: "GET",
            path: "/file",
            query: "path=held.txt",
            host,
            ..Request::default()
        });
        results.push(match json_body(read) {
            Some((200, j)) if j.get("text") == Some(&Json::Str("held open\n".to_string())) => {
                "read ok".to_string()
            }
            other => format!("read failed: {other:?}"),
        });
        let body = br#"{"kind":"stop","session":"abcdef01"}"#;
        let queued = fences.handle(&Request {
            method: "POST",
            path: "/outbox",
            host,
            body,
            ..Request::default()
        });
        results.push(match json_body(queued) {
            Some((200, j)) if j.get("queued") == Some(&Json::Bool(true)) => "append ok".to_string(),
            other => format!("append failed: {other:?}"),
        });
    }
    let lines = std::fs::read_to_string(&outbox)
        .map_err(|e| e.to_string())?
        .lines()
        .count();
    drop(holder);
    std::fs::remove_dir_all(&repo).ok();
    assert!(results.iter().all(|r| r.ends_with(" ok")), "{results:?}");
    assert_eq!(lines, ROUNDS);
    Ok(())
}
