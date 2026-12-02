//! One session, one box (R-091, R-090): the files of one session, tied by the app's record and by fork or clear
//! records, are one session of the first page; a file the records do not tie stays a session of its own.
//!
//! The fixture has the shape of a session read on the owner's store on 2 Dec (fp-M5): three files, the second forked
//! from the first, the third forked from the first and then the second (one `derived-from` record listing both), and
//! one app record naming the third, made when the first file began. The second file began 11 minutes after the app
//! record was made, so the old join (the last fork record's file, within five minutes of the app record) left the
//! three files as three sessions. The files carry the shapes of the records, not their text, and are read by
//! `read_snapshot_with` from disk.

use reader::app_records::AppRecord;
use reader::embedded::parts_index;
use reader::error::Diag;
use reader::snapshot::{Sources, read_snapshot_with};
use serde_json::{Value, json};
use std::path::Path;

/// 20:00 local on 1 Dec, as the other first-page tests read it.
const NOW_MS: i64 = 1_796_137_200_000;
const NOW: f64 = 1_796_137_200_000.0;

/// Session files: each id with its lines.
type Files = Vec<(String, Vec<Value>)>;

fn uuid(h: &str) -> String {
    format!("{h}{h}{h}{h}-0000-4000-8000-0000000000{h}")
}

/// `min` minutes before now, in epoch ms.
fn ms(min: i32) -> i64 {
    NOW_MS.saturating_sub(i64::from(min).saturating_mul(60_000))
}

/// `min` minutes before now, as a record's `timestamp`.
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

/// A `derived-from` record of `sid`: a fork from each of `from`, in order.
fn forked(sid: &str, from: &[&str]) -> Value {
    let list: Vec<Value> = from
        .iter()
        .map(|f| json!({"via": "fork", "id": f}))
        .collect();
    json!({"type": "derived-from", "sessionId": sid, "sessions": list})
}

/// A file that began `min` minutes before now, its `derived-from` record (if any) at its first line.
fn file(sid: &str, min: i32, from: &[&str]) -> (String, Vec<Value>) {
    let mut lines = Vec::new();
    if !from.is_empty() {
        lines.push(forked(sid, from));
    }
    lines.push(told(sid, min));
    lines.push(reply(sid, min.saturating_sub(1)));
    (sid.to_string(), lines)
}

/// The app's record of the session whose file is now `cli`, made `min` minutes before now.
fn app(cli: &str, min: i32) -> AppRecord {
    AppRecord {
        file: format!("claude-code-sessions/local_{cli}.json"),
        local: format!("local_{cli}"),
        cli: cli.to_string(),
        created_ms: NOW - f64::from(min) * 60_000.0,
        ..AppRecord::default()
    }
}

/// The first page's sessions read from `files` with `records`, each as its file ids, the first file first.
fn sessions_of(
    name: &str,
    files: &[(String, Vec<Value>)],
    records: &[AppRecord],
) -> Result<Vec<Vec<String>>, String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("fp_join_{name}"));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    let proj = dir.join("projects").join("joined");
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
    let fp = snap.first_page;
    Ok(fp
        .sessions
        .iter()
        .map(|s| {
            s.files
                .iter()
                .filter_map(|k| fp.files.get(*k).map(|f| f.id.clone()))
                .collect()
        })
        .collect())
}

/// The live shape: root `r` (began when the app record was made), `m` forked from `r` 11 minutes later, `l` forked
/// from `r` and then `m`; the app record names `l`.
fn chain() -> (Files, Vec<AppRecord>, [String; 3]) {
    let (r, m, l) = (uuid("c1"), uuid("c2"), uuid("c3"));
    (
        vec![
            file(&r, 120, &[]),
            file(&m, 109, &[&r]),
            file(&l, 60, &[&r, &m]),
        ],
        vec![app(&l, 120)],
        [r, m, l],
    )
}

#[test]
fn a_session_of_three_files_tied_by_fork_records_and_one_app_record_is_one_session()
-> Result<(), String> {
    let (files, records, [r, m, l]) = chain();
    let got = sessions_of("chain", &files, &records)?;
    assert_eq!(got, vec![vec![r, m, l]]);
    Ok(())
}

#[test]
fn a_pair_whose_app_record_was_made_long_before_the_second_file_began_is_one_session()
-> Result<(), String> {
    let (a, b) = (uuid("d1"), uuid("d2"));
    let files = vec![file(&a, 200, &[]), file(&b, 30, &[&a])];
    let got = sessions_of("late", &files, &[app(&b, 200)])?;
    assert_eq!(got, vec![vec![a, b]]);
    Ok(())
}

#[test]
fn a_fork_from_a_file_with_its_own_app_record_stays_two_sessions() -> Result<(), String> {
    let (a, b) = (uuid("e1"), uuid("e2"));
    let files = vec![file(&a, 100, &[]), file(&b, 50, &[&a])];
    let got = sessions_of("own", &files, &[app(&a, 100), app(&b, 50)])?;
    assert_eq!(got, vec![vec![a], vec![b]]);
    Ok(())
}

#[test]
fn a_file_two_sessions_were_forked_from_is_joined_to_neither() -> Result<(), String> {
    let (a, b, c) = (uuid("f1"), uuid("f2"), uuid("f3"));
    let files = vec![file(&a, 100, &[]), file(&b, 80, &[&a]), file(&c, 70, &[&a])];
    let got = sessions_of("contested", &files, &[app(&b, 100), app(&c, 100)])?;
    assert_eq!(got, vec![vec![a], vec![b], vec![c]]);
    Ok(())
}
