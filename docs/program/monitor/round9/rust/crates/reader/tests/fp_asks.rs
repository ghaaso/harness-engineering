//! The asks read made steady (R-044 b, C-053's steady read): the end of every session active in the last 48 hours is
//! read for an open question, and with the read cache a transcript unchanged since the last read is not read again and
//! one that grew is read from where the last read ended. After one line appended to one of several active sessions,
//! the bytes the asks read takes are bounded by what changed, and the data equals a fresh read's.
//!
//! The store is made here, under the system's temp folder, in the layout Claude Code keeps for any user
//! (`<home>/.claude/projects/<project>/<session>.jsonl`); expected values come from the uncached read of the same files.

use reader::cache::Cache;
use reader::error::Diag;
use reader::{Args, read_all, read_all_cached};
use serde_json::json;
use std::io::Write;
use std::path::{Path, PathBuf};

type Res<T> = Result<T, String>;

const NOW: f64 = 1_796_126_400_000.0;
const SESSIONS: [&str; 4] = [
    "aaaaaaaa-1111-4111-8111-111111111111",
    "bbbbbbbb-2222-4222-8222-222222222222",
    "cccccccc-3333-4333-8333-333333333333",
    "dddddddd-4444-4444-8444-444444444444",
];
/// Lines in each session: with about 1 KB a line, every session's end is far larger than one appended line.
const LINES: u64 = 300;
/// What a read of a grown file takes besides the added bytes: the check of its first bytes and of the bytes before
/// the end of its last whole line (`cache.rs`, 4096 and 64).
const CHECKS: u64 = 4_160;

fn ts(i: u64) -> String {
    format!(
        "2026-12-01T10:{:02}:{:02}.000Z",
        i.div_euclid(60).rem_euclid(60),
        i.rem_euclid(60)
    )
}

fn line(sid: &str, i: u64) -> String {
    let t = ts(i);
    let long = "x".repeat(900);
    let v = match i.rem_euclid(4) {
        0 => {
            json!({"type": "user", "turnOrigin": "human", "sessionId": sid, "cwd": "C:/w", "timestamp": t,
            "message": {"role": "user", "content": format!("step {i} {long}")}})
        }
        1 => {
            json!({"type": "assistant", "timestamp": t, "message": {"id": format!("m{i}"), "model": "claude-opus-5-5",
            "stop_reason": "tool_use", "content": [{"type": "text", "text": long},
            {"type": "tool_use", "id": format!("q{i}"), "name": "AskUserQuestion", "input": {"question": format!("Which {i}?")}}]}})
        }
        2 => json!({"type": "user", "timestamp": t, "message": {"content": [
            {"type": "tool_result", "tool_use_id": format!("q{}", i.saturating_sub(1)), "content": long}]}}),
        _ => {
            json!({"type": "assistant", "timestamp": t, "message": {"id": format!("m{i}"), "model": "claude-opus-5-5",
            "stop_reason": "end_turn", "content": [{"type": "text", "text": long},
            {"type": "tool_use", "id": format!("w{i}"), "name": "mcp__s__wrap_up", "input": {"recap": "done", "ask": "Shall I?"}}]}})
        }
    };
    format!("{v}\n")
}

fn io(e: &std::io::Error) -> String {
    e.to_string()
}

struct Store {
    root: PathBuf,
    args: Args,
    files: Vec<PathBuf>,
}

impl Store {
    fn new(name: &str) -> Res<Self> {
        let root =
            std::env::temp_dir().join(format!("tr-u5-fp-asks-{name}-{}", std::process::id()));
        if root.exists() {
            std::fs::remove_dir_all(&root).map_err(|e| io(&e))?;
        }
        let home = root.join("home");
        let project = home.join(".claude").join("projects").join("C--w");
        let repo = root.join("repo");
        let logs = repo.join(".claude").join("logs");
        for d in [&project, &logs] {
            std::fs::create_dir_all(d).map_err(|e| io(&e))?;
        }
        let mut files = Vec::new();
        for sid in SESSIONS {
            let p = project.join(format!("{sid}.jsonl"));
            let text: String = (0..LINES).map(|i| line(sid, i)).collect();
            std::fs::write(&p, text).map_err(|e| io(&e))?;
            files.push(p);
        }
        let args = Args {
            now: NOW,
            home,
            repo,
            logs,
            folders: Vec::new(),
        };
        Ok(Self { root, args, files })
    }

    fn remove(self) -> Res<()> {
        std::fs::remove_dir_all(&self.root).map_err(|e| io(&e))
    }
}

fn append(p: &Path, text: &str) -> Res<u64> {
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .open(p)
        .map_err(|e| io(&e))?;
    f.write_all(text.as_bytes()).map_err(|e| io(&e))?;
    u64::try_from(text.len()).map_err(|e| e.to_string())
}

fn fresh(s: &Store) -> Res<String> {
    let data = read_all(&s.args, &mut Diag::default()).map_err(|e| e.to_string())?;
    serde_json::to_string(&data).map_err(|e| e.to_string())
}

fn cached(s: &Store, cache: &mut Cache) -> Res<String> {
    let data = read_all_cached(&s.args, cache, &mut Diag::default()).map_err(|e| e.to_string())?;
    serde_json::to_string(&data).map_err(|e| e.to_string())
}

#[test]
fn after_one_appended_line_the_asks_read_takes_only_what_changed_and_gives_a_fresh_reads_data()
-> Res<()> {
    let s = Store::new("one-line")?;
    let mut cache = Cache::default();
    let first = cached(&s, &mut cache)?;
    assert_eq!(first, fresh(&s)?);
    let whole: u64 = s
        .files
        .iter()
        .map(|f| std::fs::metadata(f).map_or(0, |m| m.len()))
        .sum();
    assert_eq!(cache.ask_bytes(), whole, "first read: every session's end");
    let changed = s.files.get(1).ok_or("no second session")?;
    let added = append(changed, &line(SESSIONS[1], LINES.saturating_add(1)))?;
    let second = cached(&s, &mut cache)?;
    assert_eq!(
        second,
        fresh(&s)?,
        "the cached asks give the fresh read's data"
    );
    assert_ne!(first, second, "the appended question shows");
    let took = cache.ask_bytes();
    assert!(
        took >= added && took <= added.saturating_add(CHECKS),
        "the asks read took {took} bytes for {added} appended"
    );
    let third = cached(&s, &mut cache)?;
    assert_eq!(third, second);
    assert_eq!(cache.ask_bytes(), 0, "nothing changed, nothing read");
    s.remove()
}

#[test]
fn a_session_rewritten_is_read_again_from_its_end_and_gives_the_fresh_read() -> Res<()> {
    let s = Store::new("rewritten")?;
    let mut cache = Cache::default();
    cached(&s, &mut cache)?;
    let file = s.files.first().ok_or("no first session")?;
    let text: String = (5..LINES.saturating_add(3))
        .map(|i| line(SESSIONS[0], i))
        .collect();
    std::fs::write(file, &text).map_err(|e| io(&e))?;
    assert_eq!(cached(&s, &mut cache)?, fresh(&s)?);
    let len = u64::try_from(text.len()).map_err(|e| e.to_string())?;
    assert!(cache.ask_bytes() >= len, "the rewritten file is read whole");
    s.remove()
}
