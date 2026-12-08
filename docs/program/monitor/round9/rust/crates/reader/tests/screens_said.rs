//! What a session said, in the page's data (ts-S2, R-095, R-096): a planted report with offered answers, a question card,
//! his words and a task list reach `ToolData`; with no app tools the same fields are written as not known, each with its
//! reason. The data is made from a planted snapshot and from planted files, as the read makes it.

use reader::convert::to_tool_data;
use reader::embedded::{parts_index, replay};
use reader::error::Diag;
use reader::model::{SnapSession, Snapshot};
use reader::transcript::{TranscriptCtx, read_transcript};
use serde_json::{Value, json};
use std::collections::BTreeMap;

type Res<T> = Result<T, String>;

fn line(v: &Value) -> String {
    v.to_string()
}

/// A planted session file: his message, a card, a report with answers, a task list, his last word.
fn planted_file(app_tools: bool) -> Vec<String> {
    let call = |id: &str, minute: u32, name: &str, input: Value| {
        line(
            &json!({"type": "assistant", "timestamp": format!("2026-12-01T10:{minute:02}:00.000Z"),
            "message": {"id": format!("m{id}"), "role": "assistant", "model": "claude-x",
                        "content": [{"type": "tool_use", "id": id, "name": name, "input": input}],
                        "stop_reason": "tool_use"}}),
        )
    };
    let mut lines = vec![line(
        &json!({"type": "user", "timestamp": "2026-12-01T09:00:00.000Z",
        "turnOrigin": "human", "message": {"content": "Plan the work"}}),
    )];
    lines.push(call(
        "c1",
        1,
        "AskUserQuestion",
        json!({"questions": [{"question": "Which store?", "options": [{"label": "Local"}, {"label": "Shared"}]}]}),
    ));
    lines.push(call(
        "t1",
        2,
        "TodoWrite",
        json!({"todos": [{"content": "read", "status": "completed"}, {"content": "write", "status": "in_progress"}]}),
    ));
    if app_tools {
        lines.push(call(
            "w1",
            3,
            "mcp__ccd_turn__wrap_up",
            json!({"recap": "Read it all.", "ask": "Start P0?",
                   "actions": [{"label": "Yes, start P0"}, {"label": "Not yet"}]}),
        ));
    }
    lines.push(line(
        &json!({"type": "user", "timestamp": "2026-12-01T11:00:00.000Z",
        "turnOrigin": "human", "message": {"content": "Yes, go ahead"}}),
    ));
    lines
}

fn data_of(lines: &[String], tag: &str) -> Res<Value> {
    let dir = std::env::temp_dir().join(format!("ts-s2-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("a.jsonl");
    std::fs::write(&path, lines.join("\n")).map_err(|e| e.to_string())?;
    let px = parts_index().map_err(|e| e.to_string())?;
    let t = read_transcript(&path, &TranscriptCtx::default(), &px, &mut Diag::default());
    std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    let made = 1_765_000_000_000.0;
    let snap = Snapshot {
        made,
        base: made - 3_600_000.0,
        sessions: vec![SnapSession {
            id: "abcd1234".to_string(),
            folder: "p".to_string(),
            title: "a planted session".to_string(),
            t0: made - 3_000_000.0,
            t1: made - 60_000.0,
            wraps: t.wraps.clone(),
            said: t.said,
            ..SnapSession::default()
        }],
        ..Snapshot::default()
    };
    let data = to_tool_data(
        &snap,
        &replay().map_err(|e| e.to_string())?,
        &[],
        &BTreeMap::new(),
        snap.made,
        0,
    );
    let json = serde_json::to_value(&data).map_err(|e| e.to_string())?;
    json.get("sessions")
        .and_then(Value::as_array)
        .and_then(|s| s.first())
        .cloned()
        .ok_or_else(|| "no session".to_string())
}

fn at<'a>(v: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter().try_fold(v, |v, k| match v {
        Value::Array(a) => k.parse::<usize>().ok().and_then(|i| a.get(i)),
        _ => v.get(*k),
    })
}

#[test]
fn a_planted_report_with_answers_reaches_the_page_data() -> Res<()> {
    let s = data_of(&planted_file(true), "report")?;
    let want = [
        (vec!["reports", "value", "0", "text"], json!("Read it all.")),
        (vec!["reports", "how"], json!("recorded")),
        (vec!["asks", "value", "1", "question"], json!("Start P0?")),
        (
            vec!["asks", "value", "1", "answers", "0"],
            json!("Yes, start P0"),
        ),
        (vec!["asks", "value", "1", "answers", "1"], json!("Not yet")),
        (vec!["asks", "value", "0", "answers", "1"], json!("Shared")),
        (vec!["asks", "value", "0", "from"], json!("card")),
        (vec!["firstMessage", "value"], json!("Plan the work")),
        (vec!["lastWord", "value", "text"], json!("Yes, go ahead")),
        (vec!["planBar", "value", "done"], json!(1)),
        (vec!["planBar", "value", "total"], json!(2)),
        (vec!["planBar", "value", "current"], json!("write")),
    ];
    for (path, value) in want {
        let got = at(&s, &path);
        if got != Some(&value) {
            return Err(format!("{path:?}: {got:?}, wanted {value}"));
        }
    }
    Ok(())
}

#[test]
fn with_no_app_tools_the_fields_read_not_known_and_a_task_list_still_gives_the_plan() -> Res<()> {
    let s = data_of(&planted_file(false), "noapp")?;
    let how = at(&s, &["reports", "how"]);
    let why = at(&s, &["reports", "why", "kind"]);
    if how != Some(&json!("not known")) || why != Some(&json!("source_absent")) {
        return Err(format!("reports: {how:?} {why:?}"));
    }
    let source = at(&s, &["reports", "why", "source"]);
    if source != Some(&json!("app_tools")) {
        return Err(format!("{source:?}"));
    }
    // the card is his tool's own question: it is still read
    if at(&s, &["asks", "value", "0", "question"]) != Some(&json!("Which store?")) {
        return Err("the card".to_string());
    }
    if at(&s, &["planBar", "value", "current"]) != Some(&json!("write")) {
        return Err("the task list".to_string());
    }
    Ok(())
}

#[test]
fn a_session_with_no_words_and_no_tools_reads_every_field_not_known() -> Res<()> {
    let s = data_of(&[], "empty")?;
    for key in ["reports", "asks", "firstMessage", "lastWord", "planBar"] {
        if at(&s, &[key, "how"]) != Some(&json!("not known")) {
            return Err(format!("{key} is written as known: {:?}", s.get(key)));
        }
    }
    Ok(())
}
