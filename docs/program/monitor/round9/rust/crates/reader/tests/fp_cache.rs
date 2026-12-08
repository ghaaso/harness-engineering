//! U1, the read cache (`reader::cache`): a read goes on from where the last one ended, and the result is the one a
//! fresh whole read gives, byte for byte.
//!
//! 1. After 3 lines appended to one session file, the cached read equals a fresh full read byte for byte, and the bytes
//!    parsed are the 3 lines' length (the standing "a steady read costs what was appended" test).
//! 2. A second start (the cache saved, then loaded from its file) parses only the files changed between the runs and
//!    gives the same result byte for byte.
//! 3. A file rewritten to a longer one with other first bytes, and a line half written when it is read, still give the
//!    fresh read's result.
//!
//! The store is made here, under the system's temp folder, in the layout Claude Code keeps for any user
//! (`<home>/.claude/projects/<project>/<session>.jsonl`, helpers under `<session>/subagents`); expected values come
//! from the uncached read of the same files, never from the cache.

use reader::cache::{Cache, ReadStats, cache_file_of};
use reader::error::Diag;
use reader::{Args, read_all, read_all_cached};
use serde_json::json;
use std::io::Write;
use std::path::{Path, PathBuf};

type Res<T> = Result<T, String>;

const NOW: f64 = 1_796_126_400_000.0;
const T0: u64 = 1_796_119_200_000;
const S1: &str = "aaaaaaaa-1111-4111-8111-111111111111";
const S2: &str = "bbbbbbbb-2222-4222-8222-222222222222";

fn ts(i: u64) -> String {
    format!(
        "2026-12-01T10:{:02}:{:02}.000Z",
        i.div_euclid(60).rem_euclid(60),
        i.rem_euclid(60)
    )
}

/// Line `i` of a made-up session `sid`: calls of every kind the reader places, results, a refused call, a hook
/// failure, a closing report, long texts the typed parse passes over, and now and then a line that is not JSON.
fn line(sid: &str, i: u64) -> String {
    let t = ts(i);
    let long = "x".repeat(
        usize::try_from(i.rem_euclid(7))
            .unwrap_or(0)
            .saturating_mul(300),
    );
    let prev = i.saturating_sub(1);
    let v = match i.rem_euclid(9) {
        0 => {
            json!({"type": "user", "turnOrigin": "human", "sessionId": sid, "cwd": "C:/w", "timestamp": t,
            "message": {"role": "user", "content": format!("<system-reminder>{long}</system-reminder>please do step {i}")}})
        }
        1 => {
            json!({"type": "assistant", "timestamp": t, "message": {"id": format!("msg_{i}"), "model": "claude-opus-5-5",
            "stop_reason": "tool_use", "usage": {"input_tokens": 10, "cache_creation_input_tokens": 5,
            "cache_read_input_tokens": 100, "output_tokens": i},
            "content": [{"type": "thinking", "thinking": long, "signature": "sig"}, {"type": "text", "text": "Running it"},
                {"type": "tool_use", "id": format!("tu_{i}"), "name": "Bash",
                 "input": {"command": "git commit -m x > research-tree/build/out.md"}}]}})
        }
        2 => json!({"type": "user", "timestamp": t, "sessionId": sid,
            "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": format!("tu_{prev}"),
            "content": format!("output {long}")}]}, "toolUseResult": {"stdout": long, "nested": [[[{"a": 1}]]]}}),
        3 => {
            json!({"type": "assistant", "timestamp": t, "message": {"id": format!("msg_{i}"), "model": "claude-opus-5-5",
            "stop_reason": "tool_use", "usage": {"input_tokens": 3, "output_tokens": 4},
            "content": [{"type": "tool_use", "id": format!("tu_{i}"), "name": "Read",
                "input": {"file_path": "C:/w/research-tree/build/TOOL-REPAIR-STATE.md"}},
                {"type": "tool_use", "id": format!("tw_{i}"), "name": "Write",
                "input": {"file_path": "C:/w/docs/program/x.md", "content": long}}]}})
        }
        4 => {
            json!({"type": "assistant", "timestamp": t, "message": {"id": format!("msg_{i}"), "model": "claude-opus-5-5",
            "stop_reason": "tool_use", "usage": {"input_tokens": 1, "output_tokens": 2},
            "content": [{"type": "tool_use", "id": format!("ag_{i}"), "name": "Agent",
                "input": {"description": "refute: the plan", "subagent_type": "lean-build", "prompt": long}},
                {"type": "tool_use", "id": format!("ss_{i}"), "name": "mcp__s__start_session",
                "input": {"title": format!("child {i}")}},
                {"type": "tool_use", "id": format!("up_{i}"), "name": "mcp__s__update_plan",
                "input": {"items": [{"content": "a", "status": "in_progress"}, {"content": "b", "status": "pending"}]}}]}})
        }
        5 => json!({"type": "user", "timestamp": t, "message": {"content": [
            {"type": "tool_result", "tool_use_id": format!("ss_{prev}"), "content": [{"type": "text", "text": "Started session x"}]}]}}),
        6 => json!({"type": "system", "subtype": "stop_hook_summary", "timestamp": t,
            "hookErrors": ["node .claude/hooks/tier-hook.mjs failed"]}),
        7 => {
            json!({"type": "user", "timestamp": t, "toolDenialKind": "hook", "permissionDecision": {"source": "hook"},
            "message": {"content": [{"type": "tool_result", "tool_use_id": "q", "content": "refused by .claude/hooks/fanout-gate.mjs"}]}})
        }
        _ => {
            json!({"type": "assistant", "timestamp": t, "message": {"id": format!("msg_{i}"), "model": "claude-opus-5-5",
            "stop_reason": "end_turn", "content": [{"type": "text", "text": long},
                {"type": "tool_use", "id": format!("wr_{i}"), "name": "mcp__s__wrap_up", "input": {"recap": "done", "ask": "ok?"}}]}})
        }
    };
    if i.rem_euclid(50) == 49 {
        return "{broken\n".to_string();
    }
    format!("{v}\n")
}

fn lines(sid: &str, from: u64, n: u64) -> String {
    (from..from.saturating_add(n))
        .map(|i| line(sid, i))
        .collect()
}

fn head(sid: &str, title: &str) -> String {
    let a = json!({"type": "custom-title", "customTitle": title, "sessionId": sid});
    let b = json!({"type": "derived-from", "sessionId": sid, "sessions": [{"via": "launch", "id": S2, "started": sid}]});
    format!("{a}\n{b}\n")
}

fn log_line(i: u64) -> String {
    let v = json!({"t": T0.saturating_add(i.saturating_mul(1000)), "session": S1, "decision": "allow",
        "what": "helper", "tool": "Agent", "input": "x".repeat(200)});
    format!("{v}\n")
}

/// A made-up home folder with two sessions, a helper and a hook log, removed by [`Store::remove`].
struct Store {
    root: PathBuf,
    home: PathBuf,
    args: Args,
    s1: PathBuf,
    s2: PathBuf,
    log: PathBuf,
}

fn io(e: &std::io::Error) -> String {
    e.to_string()
}

impl Store {
    fn new(name: &str) -> Res<Self> {
        let root = std::env::temp_dir().join(format!("u1-fp-cache-{name}-{}", std::process::id()));
        if root.exists() {
            std::fs::remove_dir_all(&root).map_err(|e| io(&e))?;
        }
        let home = root.join("home");
        let project = home.join(".claude").join("projects").join("C--w");
        let sub = project.join(S1).join("subagents");
        let repo = root.join("repo");
        let logs = repo.join(".claude").join("logs");
        for d in [&sub, &logs] {
            std::fs::create_dir_all(d).map_err(|e| io(&e))?;
        }
        let s1 = project.join(format!("{S1}.jsonl"));
        let s2 = project.join(format!("{S2}.jsonl"));
        let log = logs.join("tier-hook.jsonl");
        let write = |p: &Path, text: &str| std::fs::write(p, text).map_err(|e| io(&e));
        write(&s1, &(head(S1, "first") + &lines(S1, 0, 198)))?;
        write(&s2, &lines(S2, 0, 200))?;
        write(
            &sub.join("agent-h1.meta.json"),
            &json!({"description": "build: part", "model": "claude-sonnet-5"}).to_string(),
        )?;
        write(&sub.join("agent-h1.jsonl"), &lines("h1", 0, 40))?;
        write(&log, &(0..30).map(log_line).collect::<String>())?;
        let args = Args {
            now: NOW,
            home: home.clone(),
            repo,
            logs,
            folders: Vec::new(),
        };
        Ok(Self {
            root,
            home,
            args,
            s1,
            s2,
            log,
        })
    }

    fn remove(self) -> Res<()> {
        std::fs::remove_dir_all(&self.root).map_err(|e| io(&e))
    }
}

/// Appends `text` to the file at `p`; its length in bytes.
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
fn after_three_appended_lines_the_cached_read_equals_a_fresh_one_and_parses_only_them() -> Res<()> {
    let s = Store::new("append")?;
    let mut cache = Cache::default();
    let first = cached(&s, &mut cache)?;
    assert_eq!(first, fresh(&s)?);
    assert_eq!(cache.stats().files_whole, 4, "first read: every file whole");
    let added = append(&s.s2, &lines(S2, 200, 3))?;
    let second = cached(&s, &mut cache)?;
    assert_eq!(second, fresh(&s)?);
    assert_ne!(first, second, "the appended lines show");
    assert_eq!(
        cache.stats(),
        ReadStats {
            bytes_parsed: added,
            files_parsed: 1,
            files_whole: 0
        }
    );
    let third = cached(&s, &mut cache)?;
    assert_eq!(third, second);
    assert_eq!(
        cache.stats(),
        ReadStats::default(),
        "nothing changed, nothing parsed"
    );
    s.remove()
}

#[test]
fn a_second_start_parses_only_the_files_changed_between_the_runs_and_gives_the_same() -> Res<()> {
    let s = Store::new("start")?;
    let file = cache_file_of(&s.home);
    assert!(
        file.starts_with(&s.home),
        "the cache file lies under the home given"
    );
    let mut cache = Cache::default();
    cached(&s, &mut cache)?;
    cache.save(&file).map_err(|e| e.to_string())?;
    drop(cache);
    let added = append(&s.s1, &lines(S1, 198, 2))?.saturating_add(append(&s.log, &log_line(30))?);
    let mut d = Diag::default();
    let mut cache = Cache::load(&file, &mut d);
    assert!(d.notes.is_empty(), "{:?}", d.notes);
    assert_eq!(cache.len(), 4);
    let got = cached(&s, &mut cache)?;
    assert_eq!(got, fresh(&s)?);
    assert_eq!(
        cache.stats(),
        ReadStats {
            bytes_parsed: added,
            files_parsed: 2,
            files_whole: 0
        }
    );
    s.remove()
}

#[test]
fn a_damaged_cache_file_is_not_used_and_the_read_is_whole() -> Res<()> {
    let s = Store::new("damaged")?;
    let file = cache_file_of(&s.home);
    let mut cache = Cache::default();
    cached(&s, &mut cache)?;
    cache.save(&file).map_err(|e| e.to_string())?;
    let mut bytes = std::fs::read(&file).map_err(|e| io(&e))?;
    bytes.truncate(bytes.len().saturating_sub(3));
    std::fs::write(&file, bytes).map_err(|e| io(&e))?;
    let mut d = Diag::default();
    let mut cache = Cache::load(&file, &mut d);
    assert!(cache.is_empty());
    assert_eq!(d.notes.len(), 1);
    assert_eq!(cached(&s, &mut cache)?, fresh(&s)?);
    assert_eq!(cache.stats().files_whole, 4);
    s.remove()
}

#[test]
fn a_file_rewritten_longer_with_other_first_bytes_is_read_whole_and_the_same() -> Res<()> {
    let s = Store::new("rewritten")?;
    let mut cache = Cache::default();
    cached(&s, &mut cache)?;
    std::fs::write(&s.s1, head(S1, "another") + &lines(S1, 5, 260)).map_err(|e| io(&e))?;
    assert_eq!(cached(&s, &mut cache)?, fresh(&s)?);
    assert_eq!(cache.stats().files_whole, 1);
    s.remove()
}

#[test]
fn a_line_half_written_when_read_is_read_again_whole() -> Res<()> {
    let s = Store::new("half")?;
    let mut cache = Cache::default();
    cached(&s, &mut cache)?;
    let whole = line(S2, 201);
    let (a, b) = whole.split_at(whole.len().div_euclid(2));
    append(&s.s2, a)?;
    append(&s.log, "{\"t\":1796119300000,\"sess")?;
    assert_eq!(cached(&s, &mut cache)?, fresh(&s)?);
    append(&s.s2, b)?;
    append(&s.log, "ion\":\"x\",\"decision\":\"deny\"}\n")?;
    assert_eq!(cached(&s, &mut cache)?, fresh(&s)?);
    let lengths = u64::try_from(whole.len()).map_err(|e| e.to_string())?;
    assert!(
        cache.stats().bytes_parsed > lengths,
        "the half line and the log's are parsed again whole"
    );
    s.remove()
}
