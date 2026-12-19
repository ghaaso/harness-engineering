//! git run as the JavaScript runs it with `execFileSync('git', ['-C', top, ...])`: standard error ignored, a time
//! limit of 15 seconds, no window, and its error messages (`Command failed: git ...`, `spawnSync git ENOENT`,
//! `spawnSync git ETIMEDOUT`).

use crate::shared::js;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// `timeout: 15000`.
const TIMEOUT: Duration = Duration::from_secs(15);

/// `CREATE_NO_WINDOW`, Node's `windowsHide: true`.
#[cfg(windows)]
fn hide_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
fn hide_window(_cmd: &mut Command) {}

/// Node's message for a program that could not be started.
fn spawn_message(e: &std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::NotFound => "spawnSync git ENOENT".to_owned(),
        std::io::ErrorKind::PermissionDenied => "spawnSync git EACCES".to_owned(),
        _ => format!("spawnSync git {e}"),
    }
}

/// `git -C top args...`: its standard output, or the first line Node's error message would give.
pub(super) fn run(top: &Path, args: &[&str]) -> Result<String, String> {
    let failed = || {
        format!(
            "Command failed: git -C {} {}",
            top.to_string_lossy(),
            args.join(" ")
        )
    };
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(top)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    hide_window(&mut cmd);
    let mut child = cmd.spawn().map_err(|e| spawn_message(&e))?;
    let Some(mut out) = child.stdout.take() else {
        child.kill().ok();
        child.wait().ok();
        return Err(failed());
    };
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let read = out.read_to_end(&mut buf).map(|_| buf);
        tx.send(read).ok();
    });
    match rx.recv_timeout(TIMEOUT) {
        Ok(Ok(buf)) => match child.wait() {
            Ok(status) if status.success() => Ok(String::from_utf8_lossy(&buf).into_owned()),
            _ => Err(failed()),
        },
        Ok(Err(_)) => {
            child.kill().ok();
            child.wait().ok();
            Err(failed())
        }
        Err(_) => {
            child.kill().ok();
            child.wait().ok();
            Err("spawnSync git ETIMEDOUT".to_owned())
        }
    }
}

/// The JavaScript's `journalDirty(top, rel, untracked)`: whether journal files under `rel` have changes git has not
/// committed (with `untracked`, new files too); true when git cannot tell.
pub(super) fn journal_dirty(top: &Path, rel: &str, untracked: bool) -> bool {
    let flag = if untracked {
        "--untracked-files=all"
    } else {
        "--untracked-files=no"
    };
    run(top, &["status", "--porcelain", flag, "--", rel])
        .map_or(true, |out| !js::trim(&out).is_empty())
}
