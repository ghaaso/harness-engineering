//! Picture 02's last-record time and side-chat line in the page's data (ts-W4; R-090, R-091, R-001): each session of the
//! first page carries its last dated record with the line it was read on (`lastRecord`), and the side chats split from it
//! (`sideChats`): sessions of their own whose first file a fork record ties to one of its files, each with whether the
//! app's record says archived. Every source is removed in turn (r58-1011): without the app's records a fork is still a side
//! chat (the join ties files only under an app record) and its archive flag is not known for want of them; without the
//! fork record there is no side chat; nothing is filled in to make a line. Planted files are read from disk as the read
//! reads them.

use reader::app_records::AppRecord;
use reader::convert::to_tool_data;
use reader::embedded::{parts_index, replay};
use reader::error::Diag;
use reader::snapshot::{Sources, read_snapshot_with};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

/// 20:00 local on 1 Dec, as the other first-page tests read it.
const NOW_MS: i64 = 1_796_137_200_000;
const NOW: f64 = 1_796_137_200_000.0;

type Res<T> = Result<T, String>;

fn uuid(h: &str) -> String {
    format!("{h}{h}{h}{h}-0000-4000-8000-0000000000{h}")
}

fn short(id: &str) -> String {
    id.chars().take(8).collect()
}

/// `min` minutes before now, in epoch ms.
fn ms(min: i32) -> i64 {
    NOW_MS.saturating_sub(i64::from(min).saturating_mul(60_000))
}

/// The same time as a number of the data.
fn msf(min: i32) -> f64 {
    NOW - f64::from(min) * 60_000.0
}

fn at(min: i32) -> String {
    chrono::DateTime::from_timestamp_millis(ms(min))
        .map(|d| d.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
        .unwrap_or_default()
}

fn told(sid: &str, min: i32) -> Value {
    json!({"type": "user", "timestamp": at(min), "sessionId": sid, "message": {"role": "user", "content": "Go."}})
}

fn reply(sid: &str, min: i32) -> Value {
    json!({"type": "assistant", "timestamp": at(min), "sessionId": sid,
           "message": {"id": format!("msg_{sid}_{min}"), "role": "assistant", "model": "claude-opus-4-5",
                       "content": [{"type": "text", "text": "Done."}], "stop_reason": "end_turn",
                       "usage": {"input_tokens": 100, "output_tokens": 20}}})
}

/// A file that began `min` minutes before now and last wrote two minutes later, with a fork record from `from` first
/// when `from` is given.
fn file(sid: &str, min: i32, from: Option<&str>) -> (String, Vec<Value>) {
    let mut lines = Vec::new();
    if let Some(f) = from {
        lines.push(json!({"type": "derived-from", "sessionId": sid, "sessions": [{"via": "fork", "id": f}]}));
    }
    lines.push(told(sid, min));
    lines.push(reply(sid, min.saturating_sub(2)));
    (sid.to_string(), lines)
}

fn app(cli: &str, min: i32, archived: bool) -> AppRecord {
    AppRecord {
        file: format!("claude-code-sessions/local_{cli}.json"),
        local: format!("local_{cli}"),
        cli: cli.to_string(),
        created_ms: msf(min),
        archived,
        ..AppRecord::default()
    }
}

/// The page's sessions, by id, read from `files` with `records`.
fn sessions(
    name: &str,
    files: &[(String, Vec<Value>)],
    records: &[AppRecord],
) -> Res<BTreeMap<String, Value>> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("ts_w4_{name}"));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    let proj = dir.join("projects").join("sides");
    std::fs::create_dir_all(&proj).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(dir.join("repo")).map_err(|e| e.to_string())?;
    for (id, lines) in files {
        let body: String = lines.iter().map(|v| format!("{v}\n")).collect();
        std::fs::write(proj.join(format!("{id}.jsonl")), body).map_err(|e| e.to_string())?;
    }
    let px = parts_index().map_err(|e| e.to_string())?;
    let sources = Sources {
        store: dir.join("projects"),
        repo: dir.join("repo"),
        only: Vec::new(),
    };
    let snap = read_snapshot_with(&sources, records, NOW, &px, &mut Diag::default())
        .map_err(|e| e.to_string())?;
    let data = to_tool_data(
        &snap,
        &replay().map_err(|e| e.to_string())?,
        &[],
        &BTreeMap::new(),
        NOW,
        0,
    );
    let json = serde_json::to_value(&data).map_err(|e| e.to_string())?;
    let list = json
        .get("sessions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(list
        .into_iter()
        .filter_map(|s| {
            s.get("id")
                .and_then(Value::as_str)
                .map(|id| (id.to_string(), s.clone()))
        })
        .collect())
}

fn get<'a>(v: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter().try_fold(v, |v, k| match v {
        Value::Array(a) => k.parse::<usize>().ok().and_then(|i| a.get(i)),
        _ => v.get(*k),
    })
}

fn one<'a>(all: &'a BTreeMap<String, Value>, id: &str) -> Res<&'a Value> {
    all.get(&short(id))
        .ok_or_else(|| format!("no session {} in {:?}", short(id), all.keys()))
}

#[test]
fn a_side_chat_with_its_own_app_record_is_listed_under_the_session_it_was_split_from_with_its_archive_flag()
-> Res<()> {
    let (a, b) = (uuid("a1"), uuid("b1"));
    let files = vec![file(&a, 100, None), file(&b, 50, Some(&a))];
    let all = sessions("side", &files, &[app(&a, 100, false), app(&b, 50, true)])?;
    let s = one(&all, &a)?;
    assert_eq!(
        get(s, &["sideChats", "how"]),
        Some(&json!("worked out")),
        "{s}"
    );
    assert_eq!(
        get(s, &["sideChats", "value", "0", "id"]),
        Some(&json!(short(&b)))
    );
    assert_eq!(
        get(s, &["sideChats", "value", "0", "archived", "how"]),
        Some(&json!("recorded"))
    );
    assert_eq!(
        get(s, &["sideChats", "value", "0", "archived", "value"]),
        Some(&json!(true))
    );
    assert_eq!(
        get(
            s,
            &["sideChats", "value", "0", "archived", "place", "field"]
        ),
        Some(&json!("isArchived"))
    );
    assert!(
        get(s, &["sideChats", "value", "0", "place", "file"])
            .and_then(Value::as_str)
            .is_some_and(|f| f.ends_with(&format!("{b}.jsonl"))),
        "{s}"
    );
    assert_eq!(get(s, &["sideChats", "value", "1"]), None);
    // the side chat itself has none, and lists nothing of the session it came from
    let side = one(&all, &b)?;
    assert_eq!(get(side, &["sideChats", "value", "0"]), None, "{side}");
    Ok(())
}

#[test]
fn the_last_record_is_the_time_of_the_last_dated_line_with_that_line() -> Res<()> {
    let (a, b) = (uuid("a2"), uuid("b2"));
    let files = vec![file(&a, 100, None), file(&b, 50, Some(&a))];
    let all = sessions("last", &files, &[app(&a, 100, false), app(&b, 50, false)])?;
    let s = one(&all, &a)?;
    assert_eq!(
        get(s, &["lastRecord", "how"]),
        Some(&json!("recorded")),
        "{s}"
    );
    assert_eq!(
        get(s, &["lastRecord", "value"]).and_then(Value::as_f64),
        Some(msf(98))
    );
    assert!(
        get(s, &["lastRecord", "place", "file"])
            .and_then(Value::as_str)
            .is_some_and(|f| f.ends_with(&format!("{a}.jsonl"))),
        "{s}"
    );
    let side = one(&all, &b)?;
    assert_eq!(
        get(side, &["lastRecord", "value"]).and_then(Value::as_f64),
        Some(msf(48))
    );
    Ok(())
}

#[test]
fn without_the_app_records_the_archive_flag_of_an_unjoined_fork_is_not_known_for_want_of_them()
-> Res<()> {
    // a fork with no app record is a session of its own (the join ties files only under an app record): a side chat
    // whose archive flag cannot be read
    let (a, b, c) = (uuid("a4"), uuid("b4"), uuid("c4"));
    let files = vec![
        file(&a, 100, None),
        file(&b, 60, Some(&a)),
        file(&c, 50, Some(&a)),
    ];
    let all = sessions("noapp2", &files, &[])?;
    let s = one(&all, &a)?;
    for k in ["0", "1"] {
        assert_eq!(
            get(s, &["sideChats", "value", k, "archived", "how"]),
            Some(&json!("not known")),
            "{s}"
        );
        assert_eq!(
            get(s, &["sideChats", "value", k, "archived", "why", "source"]),
            Some(&json!("app_records")),
            "{s}"
        );
    }
    Ok(())
}

#[test]
fn without_the_fork_record_there_is_no_side_chat() -> Res<()> {
    let (a, b) = (uuid("a5"), uuid("b5"));
    let files = vec![file(&a, 100, None), file(&b, 50, None)];
    let all = sessions("nofork", &files, &[app(&a, 100, false), app(&b, 50, true)])?;
    for id in [&a, &b] {
        let s = one(&all, id)?;
        assert_eq!(
            get(s, &["sideChats", "how"]),
            Some(&json!("worked out")),
            "{s}"
        );
        assert_eq!(get(s, &["sideChats", "value", "0"]), None, "{s}");
    }
    Ok(())
}

#[test]
fn a_session_with_no_dated_record_has_no_last_record_time() -> Res<()> {
    let a = uuid("a6");
    let lines = vec![
        json!({"type": "user", "sessionId": a, "message": {"role": "user", "content": "Go."}}),
        json!({"type": "assistant", "sessionId": a,
               "message": {"role": "assistant", "content": [{"type": "text", "text": "Done."}]}}),
    ];
    let all = sessions("undated", &[(a.clone(), lines)], &[app(&a, 100, false)])?;
    if let Some(s) = all.get(&short(&a)) {
        let how = get(s, &["lastRecord", "how"]);
        assert!(how.is_none() || how == Some(&json!("not known")), "{s}");
        assert_eq!(get(s, &["lastRecord", "value"]), None, "{s}");
    }
    Ok(())
}
