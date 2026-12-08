//! What a session spent and what stopped it, in the page's data (ts-S5, R-097, R-098): tokens counted once per message
//! (a fork's copied messages add none), the cap a record states, refused calls with the hook's own words and their next
//! try, commits, checks and the plan's meter. Each source is removed once: without hook logs the refusals still come
//! from the transcript; without the desktop app's tools the meter is not known; without a brief the cap is not known;
//! with no store nothing is known. The data is made by the read from planted files, as the program makes it.

use reader::convert::to_tool_data;
use reader::embedded::{parts_index, replay};
use reader::error::Diag;
use reader::hooks::read_hook_logs;
use reader::snapshot::{Sources, read_snapshot_with};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

type Res<T> = Result<T, String>;

/// 20:00 local on 1 Dec, as the other first-page tests read it.
const NOW_MS: i64 = 1_796_137_200_000;
const NOW: f64 = 1_796_137_200_000.0;
const A: &str = "a5a5a5a5-0000-4000-8000-0000000000a5";
const B: &str = "b5b5b5b5-0000-4000-8000-0000000000b5";

/// The time `sec` seconds before now, as a transcript writes it.
fn at(sec: i64) -> String {
    let ms = NOW_MS.saturating_sub(sec.saturating_mul(1000));
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|d| d.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
        .unwrap_or_default()
}

fn ms_at(sec: i64) -> f64 {
    let ms = NOW_MS.saturating_sub(sec.saturating_mul(1000));
    // the test's times are whole seconds within a day of a fixed epoch: exact in f64
    ms.to_string().parse().unwrap_or(f64::NAN)
}

/// An assistant line: one message (`mid`, `tokens` of output) with one tool call.
fn call(sid: &str, sec: i64, mid: &str, tokens: u64, id: &str, name: &str, input: &Value) -> Value {
    json!({"type": "assistant", "timestamp": at(sec), "sessionId": sid, "cwd": "C:\\proj",
           "message": {"id": mid, "role": "assistant", "model": "claude-opus-4-5",
                       "content": [{"type": "tool_use", "id": id, "name": name, "input": input}],
                       "stop_reason": "tool_use", "usage": {"input_tokens": 0, "output_tokens": tokens}}})
}

/// A tool result line.
fn result(sid: &str, sec: i64, id: &str, content: &Value, is_error: bool) -> Value {
    json!({"type": "user", "timestamp": at(sec), "sessionId": sid, "cwd": "C:\\proj",
           "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": id,
                                                     "content": content, "is_error": is_error}]}})
}

/// The block of a hook on call `id`, as Claude Code writes it for any hook: the command and the hook's own words.
fn denial(sid: &str, sec: i64, id: &str) -> Value {
    json!({"type": "user", "timestamp": at(sec), "sessionId": sid, "cwd": "C:\\proj",
           "toolDenialKind": "permission-rule",
           "permissionDecision": {"decision": "reject", "source": "hook", "reasonCode": "hook:PreToolUse"},
           "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": id, "is_error": true,
               "content": "PreToolUse:Agent hook error: [python3 \"C:/hooks/kind_gate.py\"]: say the kind of job first\n"}]}})
}

/// Which sources the planted store has.
#[derive(Clone, Copy)]
struct Has {
    brief: bool,
    app_tools: bool,
    logs: bool,
    store: bool,
}

const ALL: Has = Has {
    brief: true,
    app_tools: true,
    logs: true,
    store: true,
};

/// Session A: a brief, two messages, a refused helper start and its retry 12 s later, a commit, a failed test run and a
/// reading of the meter. Session B: a fork of A that copies A's first two messages and adds one.
fn files(has: Has) -> (Vec<Value>, Vec<Value>) {
    let first = if has.brief {
        "Build the reader. token limit 5.5 M (expected about 4 M)"
    } else {
        "Build the reader."
    };
    let mut a = vec![
        json!({"type": "user", "timestamp": at(3600), "sessionId": A, "cwd": "C:\\proj",
               "message": {"role": "user", "content": first}}),
        call(
            A,
            3500,
            "m1",
            100,
            "r1",
            "Read",
            &json!({"file_path": "C:\\proj\\a.md"}),
        ),
        call(
            A,
            3400,
            "m2",
            200,
            "g1",
            "Agent",
            &json!({"description": "say OK"}),
        ),
        denial(A, 3399, "g1"),
        call(
            A,
            3387,
            "m3",
            300,
            "g2",
            "Agent",
            &json!({"description": "collect: say OK"}),
        ),
        call(
            A,
            3000,
            "m4",
            400,
            "c1",
            "Bash",
            &json!({"command": "git add . && git commit -m \"Fix the reader\""}),
        ),
        result(
            A,
            2999,
            "c1",
            &json!("[main abc1234] Fix the reader\n 1 file changed"),
            false,
        ),
        call(
            A,
            2900,
            "m5",
            500,
            "t1",
            "Bash",
            &json!({"command": "cargo test -p reader"}),
        ),
        result(
            A,
            2800,
            "t1",
            &json!("test result: FAILED. 1 passed; 1 failed"),
            true,
        ),
    ];
    if has.app_tools {
        a.push(call(
            A,
            2700,
            "m6",
            600,
            "u1",
            "mcp__ccd_session_mgmt__get_usage",
            &json!({}),
        ));
        let text = json!({"plan": {"windows": [
            {"label": "5-hour limit", "percentUsed": 71, "resetsAt": "2026-12-01T21:09:59.708Z"},
            {"label": "Weekly", "percentUsed": 70, "resetsAt": "2026-12-03T06:00:00.708Z"}]}});
        a.push(result(
            A,
            2699,
            "u1",
            &json!([{"type": "text", "text": text.to_string()}]),
            false,
        ));
        a.push(call(
            A,
            2600,
            "m7",
            700,
            "w1",
            "mcp__ccd_turn__wrap_up",
            &json!({"recap": "Done."}),
        ));
    }
    let b = vec![
        json!({"type": "derived-from", "sessionId": B, "timestamp": at(1800),
               "sessions": [{"via": "fork", "id": A, "started": B}]}),
        call(
            B,
            3500,
            "m1",
            100,
            "r1",
            "Read",
            &json!({"file_path": "C:\\proj\\a.md"}),
        ),
        call(
            B,
            3400,
            "m2",
            200,
            "g1",
            "Agent",
            &json!({"description": "say OK"}),
        ),
        json!({"type": "user", "timestamp": at(1700), "sessionId": B, "cwd": "C:\\proj",
               "message": {"role": "user", "content": "Go on in the side chat"}}),
        call(
            B,
            1600,
            "m9",
            50,
            "r9",
            "Read",
            &json!({"file_path": "C:\\proj\\b.md"}),
        ),
    ];
    (a, b)
}

/// The page's data of the planted store with the sources `has` names.
fn data_of(name: &str, has: Has) -> Res<Value> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("screens_spent_{name}"));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    let proj = dir.join("projects").join("C--proj");
    std::fs::create_dir_all(&proj).map_err(|e| e.to_string())?;
    let logs = dir.join("repo").join(".claude").join("logs");
    std::fs::create_dir_all(&logs).map_err(|e| e.to_string())?;
    if has.store {
        let (a, b) = files(has);
        for (sid, lines) in [(A, a), (B, b)] {
            let body: String = lines.iter().map(|v| format!("{v}\n")).collect();
            std::fs::write(proj.join(format!("{sid}.jsonl")), body).map_err(|e| e.to_string())?;
        }
    }
    if has.logs {
        let lines = [
            // the transcript's own refusal, logged by the hook too: one refusal, not two
            json!({"t": ms_at(3399), "session": A, "tu": "g1", "decision": "deny", "why": "say the kind of job first"}),
            // a refusal only the log records, then the call the hook let through 20 s later
            json!({"t": ms_at(3100), "session": A, "tu": "x1", "decision": "deny", "why": "one review at a time"}),
            json!({"t": ms_at(3080), "session": A, "tu": "x2", "decision": "allow", "desc": "refute: the reader"}),
        ];
        let body: String = lines.iter().map(|v| format!("{v}\n")).collect();
        std::fs::write(logs.join("kind_gate.jsonl"), body).map_err(|e| e.to_string())?;
    }
    let px = parts_index().map_err(|e| e.to_string())?;
    let sources = Sources {
        store: dir.join("projects"),
        repo: dir.join("repo"),
        only: Vec::new(),
    };
    let mut diag = Diag::default();
    let snap = read_snapshot_with(&sources, &[], NOW, &px, &mut diag).map_err(|e| e.to_string())?;
    let hooks = read_hook_logs(&logs, &mut diag);
    let data = to_tool_data(
        &snap,
        &replay().map_err(|e| e.to_string())?,
        &hooks,
        &BTreeMap::new(),
        NOW,
        0,
    );
    serde_json::to_value(&data).map_err(|e| e.to_string())
}

fn at_path<'a>(v: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter().try_fold(v, |v, k| match v {
        Value::Array(a) => k.parse::<usize>().ok().and_then(|i| a.get(i)),
        _ => v.get(*k),
    })
}

fn session<'a>(data: &'a Value, id: &str) -> Res<&'a Value> {
    data.get("sessions")
        .and_then(Value::as_array)
        .and_then(|s| {
            s.iter()
                .find(|x| x.get("id").and_then(Value::as_str) == id.get(..8))
        })
        .ok_or_else(|| format!("no session {id}"))
}

/// The refusals of the day, as (hook, words, how the words are known, next try's seconds after, from).
fn refusals(data: &Value) -> Vec<(String, String, String, Option<f64>, String)> {
    let s = |v: &Value, p: &[&str]| {
        at_path(v, p)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    at_path(data, &["refusals", "value"])
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .map(|r| {
                    let ms = at_path(r, &["ms"])
                        .and_then(Value::as_f64)
                        .unwrap_or(f64::NAN);
                    let next = at_path(r, &["next", "value", "ms"]).and_then(Value::as_f64);
                    (
                        s(r, &["hook"]),
                        s(r, &["words", "value"]),
                        s(r, &["words", "how"]),
                        next.map(|n| (n - ms) / 1000.0),
                        s(r, &["from"]),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn expect(got: Option<&Value>, want: &Value, what: &str) -> Res<()> {
    if got == Some(want) {
        Ok(())
    } else {
        Err(format!("{what}: {got:?}, wanted {want}"))
    }
}

#[test]
fn a_forked_files_copied_messages_add_no_tokens() -> Res<()> {
    let data = data_of("fork", ALL)?;
    // the fork holds copies of m1 and m2 (300) and its own m9 (50): its tree counts 50
    expect(
        at_path(session(&data, B)?, &["treeTokens", "value"]),
        &json!(50.0),
        "the fork's tree",
    )?;
    // every message of the day once: 100 + 200 + 300 + 400 + 500 + 600 + 700 + 50
    expect(
        at_path(&data, &["tokens24h", "value"]),
        &json!(2850.0),
        "the day",
    )
}

#[test]
fn a_planted_refusal_and_its_retry_give_the_next_try_12_s_later() -> Res<()> {
    let data = data_of("retry", ALL)?;
    let got = refusals(&data);
    let first = got.first().cloned();
    let want = (
        "kind_gate".to_string(),
        "say the kind of job first".to_string(),
        "recorded".to_string(),
        Some(12.0),
        "transcript".to_string(),
    );
    if first == Some(want) {
        Ok(())
    } else {
        Err(format!("{got:?}"))
    }
}

#[test]
fn a_hook_block_with_no_hook_log_still_lists_its_words() -> Res<()> {
    let data = data_of("nologs", Has { logs: false, ..ALL })?;
    let got = refusals(&data);
    let words: Vec<&str> = got.iter().map(|r| r.1.as_str()).collect();
    if words == ["say the kind of job first"] {
        Ok(())
    } else {
        Err(format!("{got:?}"))
    }
}

#[test]
fn a_log_adds_only_the_refusals_the_transcript_does_not_hold() -> Res<()> {
    let data = data_of("logs", ALL)?;
    let got = refusals(&data);
    let froms: Vec<(&str, &str, Option<f64>)> = got
        .iter()
        .map(|r| (r.4.as_str(), r.1.as_str(), r.3))
        .collect();
    let want = [
        ("transcript", "say the kind of job first", Some(12.0)),
        ("hook_log", "one review at a time", Some(20.0)),
    ];
    if froms == want {
        Ok(())
    } else {
        Err(format!("{got:?}"))
    }
}

#[test]
fn a_brief_gives_the_cap_quoted_and_no_cap_in_the_records_gives_not_known() -> Res<()> {
    let with = data_of("cap", ALL)?;
    let a = session(&with, A)?;
    expect(
        at_path(a, &["cap", "value", "tokens"]),
        &json!(5.5e6),
        "the cap",
    )?;
    expect(
        at_path(a, &["cap", "value", "quote"]),
        &json!("token limit 5.5 M"),
        "its words",
    )?;
    let without = data_of(
        "nocap",
        Has {
            brief: false,
            ..ALL
        },
    )?;
    let a = session(&without, A)?;
    expect(at_path(a, &["cap", "how"]), &json!("not known"), "no cap")?;
    expect(
        at_path(a, &["cap", "why", "source"]),
        &json!("briefs"),
        "why not known",
    )
}

#[test]
fn a_commit_and_a_failed_test_run_are_read_from_the_shell_calls() -> Res<()> {
    let data = data_of("commits", ALL)?;
    let a = session(&data, A)?;
    expect(
        at_path(a, &["commits", "value", "0", "hash"]),
        &json!("abc1234"),
        "the commit",
    )?;
    expect(
        at_path(a, &["commits", "value", "0", "message"]),
        &json!("Fix the reader"),
        "its message",
    )?;
    expect(
        at_path(a, &["checks", "value", "0", "command"]),
        &json!("cargo test -p reader"),
        "the check",
    )?;
    expect(
        at_path(a, &["checks", "value", "0", "passed", "value"]),
        &json!(false),
        "its result",
    )
}

#[test]
fn the_meter_is_the_last_reading_and_without_the_apps_tools_it_is_not_known() -> Res<()> {
    let with = data_of("meter", ALL)?;
    expect(
        at_path(&with, &["meter", "value", "windows", "1", "percentUsed"]),
        &json!(70.0),
        "the week",
    )?;
    expect(at_path(&with, &["meter", "how"]), &json!("recorded"), "how")?;
    let without = data_of(
        "nometer",
        Has {
            app_tools: false,
            ..ALL
        },
    )?;
    expect(
        at_path(&without, &["meter", "how"]),
        &json!("not known"),
        "no meter",
    )?;
    expect(
        at_path(&without, &["meter", "why", "source"]),
        &json!("app_tools"),
        "why not known",
    )
}

#[test]
fn with_no_store_nothing_spent_or_refused_is_known() -> Res<()> {
    let data = data_of(
        "nostore",
        Has {
            store: false,
            ..ALL
        },
    )?;
    for key in ["refusals", "meter", "tokens24h"] {
        expect(at_path(&data, &[key, "how"]), &json!("not known"), key)?;
    }
    Ok(())
}
