//! One failure count (T6, data side): one rule for "failed" (`hooks::call_of`), one deduplicated list of failures in
//! the page's data (`ToolData.failures`), a failure kept whatever happens after it.
//!
//! 1. A hook-log line the rule calls failed and the transcript's `hookErrors` entry for the same hook within a minute
//!    are one failure, known from both.
//! 2. The count at Now equals the count at a History minute after the failure, though he wrote after it and more than
//!    three hours passed (the glue's mark window).
//! 3. A store with no hook logs still gives the transcript's failure.
//!
//! The store is made here, under the system's temp folder, in the layout Claude Code keeps for any user
//! (`<home>/.claude/projects/<project>/<session>.jsonl`); the hook logs folder is a test's own.

use reader::convert::failures_by;
use reader::error::Diag;
use reader::model::ToolData;
use reader::{Args, read_all};
use serde_json::json;
use std::path::PathBuf;

type Res<T> = Result<T, String>;

const S1: &str = "abcdef01-1111-4111-8111-111111111111";
const DAY: &str = "2026-12-01T";

fn ms(clock: &str) -> f64 {
    reader::js::ms_of(Some(&json!(format!("{DAY}{clock}.000Z"))))
}

fn iso(clock: &str) -> String {
    format!("{DAY}{clock}.000Z")
}

/// A session: his message, a reply, the app's record of the tier hook's error at 10:05:10, his next message at 10:30.
fn transcript() -> String {
    [
        json!({"type": "user", "turnOrigin": "human", "sessionId": S1, "cwd": "C:/w", "timestamp": iso("10:00:00"),
            "message": {"role": "user", "content": "please build it"}}),
        json!({"type": "assistant", "timestamp": iso("10:05:00"), "message": {"id": "m1", "model": "claude-opus-5-5",
            "stop_reason": "end_turn", "content": [{"type": "text", "text": "Done"}]}}),
        json!({"type": "system", "subtype": "stop_hook_summary", "timestamp": iso("10:05:10"),
            "hookErrors": ["node .claude/hooks/tier-hook.mjs failed: exit 1"]}),
        json!({"type": "user", "turnOrigin": "human", "sessionId": S1, "timestamp": iso("10:30:00"),
            "message": {"role": "user", "content": "and now?"}}),
        json!({"type": "assistant", "timestamp": iso("10:31:00"), "message": {"id": "m2", "model": "claude-opus-5-5",
            "stop_reason": "end_turn", "content": [{"type": "text", "text": "Now this"}]}}),
    ]
    .iter()
    .map(|v| format!("{v}\n"))
    .collect()
}

fn io(e: &std::io::Error) -> String {
    e.to_string()
}

struct Store {
    root: PathBuf,
    args: Args,
}

impl Store {
    /// The store; with `log`, a tier-hook log holding the hook's own failed line 20 s after the transcript's record.
    fn new(name: &str, log: bool) -> Res<Self> {
        let root =
            std::env::temp_dir().join(format!("tr-u5-fp-failures-{name}-{}", std::process::id()));
        if root.exists() {
            std::fs::remove_dir_all(&root).map_err(|e| io(&e))?;
        }
        let home = root.join("home");
        let project = home.join(".claude").join("projects").join("C--w");
        std::fs::create_dir_all(&project).map_err(|e| io(&e))?;
        std::fs::write(project.join(format!("{S1}.jsonl")), transcript()).map_err(|e| io(&e))?;
        let repo = root.join("repo");
        let logs = repo.join(".claude").join("logs");
        if log {
            std::fs::create_dir_all(&logs).map_err(|e| io(&e))?;
            let line =
                json!({"t": ms("10:05:30"), "session": S1, "decision": "error", "error": "exit 1"});
            std::fs::write(logs.join("tier-hook.jsonl"), format!("{line}\n"))
                .map_err(|e| io(&e))?;
        }
        let args = Args {
            // more than three hours after the failure, and after his next message
            now: ms("14:30:00"),
            home,
            repo,
            logs,
            folders: Vec::new(),
        };
        Ok(Self { root, args })
    }

    fn read(&self) -> Res<ToolData> {
        read_all(&self.args, &mut Diag::default()).map_err(|e| e.to_string())
    }

    fn remove(self) -> Res<()> {
        std::fs::remove_dir_all(&self.root).map_err(|e| io(&e))
    }
}

#[test]
fn a_hook_log_failure_and_the_transcripts_hook_error_within_a_minute_are_one_failure() -> Res<()> {
    let s = Store::new("one", true)?;
    let data = s.read()?;
    let failed_events = data.events.iter().filter(|e| e.result == "failed").count();
    assert_eq!(failed_events, 2, "the events hold both records");
    assert_eq!(data.failures.len(), 1, "{:?}", data.failures);
    let f = data.failures.first().ok_or("no failure")?;
    assert_eq!(f.session, "abcdef01");
    assert_eq!(f.part, "hook:tier-hook");
    assert_eq!(f.kind, "hook");
    assert_eq!(f.from, ["transcript", "hook log"]);
    assert_eq!(f.log.as_deref(), Some("tier-hook"));
    assert_eq!(f.off, Some(0));
    assert!(reader::js::feq(f.ms, ms("10:05:10")), "its first record");
    let json = serde_json::to_value(&data).map_err(|e| e.to_string())?;
    assert_eq!(
        json.get("failures")
            .and_then(|v| v.as_array())
            .map(Vec::len),
        Some(1),
        "the list is in the page's data"
    );
    s.remove()
}

#[test]
fn the_count_at_now_equals_the_count_at_a_history_minute_after_the_failure() -> Res<()> {
    let s = Store::new("now", true)?;
    let data = s.read()?;
    let f = data.failures.first().ok_or("no failure")?;
    let after = f.t + 1.0;
    assert!(
        data.owner.messages.iter().any(|m| *m > after),
        "he wrote after the failure"
    );
    assert!(
        data.replay_end - f.t > 180.0,
        "more than three hours passed"
    );
    assert_eq!(failures_by(&data.failures, data.replay_end), 1);
    assert_eq!(
        failures_by(&data.failures, data.replay_end),
        failures_by(&data.failures, after)
    );
    assert_eq!(failures_by(&data.failures, f.t - 1.0), 0, "not before it");
    s.remove()
}

#[test]
fn a_store_with_no_hook_logs_still_gives_the_transcripts_failures() -> Res<()> {
    let s = Store::new("no-logs", false)?;
    let data = s.read()?;
    assert!(
        data.scope.not_read.iter().any(|n| n.what == "hook logs"),
        "the logs are said to be absent"
    );
    assert_eq!(data.failures.len(), 1, "{:?}", data.failures);
    let f = data.failures.first().ok_or("no failure")?;
    assert_eq!(f.from, ["transcript"]);
    assert_eq!(f.part, "hook:tier-hook");
    assert_eq!(f.log, None);
    s.remove()
}
