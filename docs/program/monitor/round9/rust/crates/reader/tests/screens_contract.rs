//! The screens' data contract on the reader's side (ts-S0, R-090): the page's data carries the screens' fields only where
//! the read fills them; a field it does not fill is not sent, so today's data is written as before and every such field
//! reads back as not known.

use reader::convert::to_tool_data;
use reader::embedded::replay;
use reader::model::{SnapSession, Snapshot};
use serde_json::Value;
use std::collections::BTreeMap;
use truth::said::{DaySaid, SessionSaid};
use truth::{Basis, Known, Rule};

type Res<T> = Result<T, String>;

/// The wire names of every field of the screens' data (`truth::said`).
fn new_keys() -> Vec<&'static str> {
    SessionSaid::default()
        .bases()
        .iter()
        .chain(DaySaid::default().bases().iter())
        .map(|(name, _)| *name)
        .collect()
}

/// The fields the read fills, as a reason when the source is not there (ts-S2): written with that reason, never left
/// to read as not sent. The word and the stretch while he was away (ts-S3) likewise, and the tokens, cap, commits,
/// checks, refusals and meter (ts-S5), and the list of every session and the find text (ts-S4).
const FILLED: [&str; 17] = [
    "reports",
    "asks",
    "firstMessage",
    "lastWord",
    "planBar",
    "word",
    "stretch",
    "cap",
    "treeTokens",
    "commits",
    "checks",
    "refusals",
    "meter",
    "tokens24h",
    "older",
    "olderNotKnown",
    "find",
];

fn planted() -> Snapshot {
    let made = 1_765_000_000_000.0;
    Snapshot {
        made,
        base: made - 3_600_000.0,
        sessions: vec![SnapSession {
            id: "abcd1234".to_string(),
            folder: "p".to_string(),
            title: "a planted session".to_string(),
            model: "claude-opus".to_string(),
            t0: made - 3_000_000.0,
            t1: made - 60_000.0,
            ..SnapSession::default()
        }],
        ..Snapshot::default()
    }
}

fn data_json() -> Res<Value> {
    let snap = planted();
    let data = to_tool_data(
        &snap,
        &replay().map_err(|e| e.to_string())?,
        &[],
        &BTreeMap::new(),
        snap.made,
        0,
    );
    serde_json::to_value(&data).map_err(|e| e.to_string())
}

#[test]
fn the_page_data_writes_none_of_the_screens_fields_it_does_not_fill() -> Res<()> {
    let json = data_json()?;
    let sessions = json
        .get("sessions")
        .and_then(Value::as_array)
        .ok_or("no sessions")?;
    if sessions.is_empty() {
        return Err("the planted session is not on the page".to_string());
    }
    let mut found = Vec::new();
    for key in new_keys().into_iter().filter(|k| !FILLED.contains(k)) {
        if json.get(key).is_some() {
            found.push(format!("day: {key}"));
        }
        for s in sessions {
            if s.get(key).is_some() {
                found.push(format!("session: {key}"));
            }
        }
    }
    if found.is_empty() {
        Ok(())
    } else {
        Err(format!("written although not filled: {found:?}"))
    }
}

#[test]
fn every_screens_field_of_the_page_data_reads_back_as_not_known() -> Res<()> {
    let json = data_json()?;
    let day: DaySaid = serde_json::from_value(json.clone()).map_err(|e| e.to_string())?;
    let first = json
        .get("sessions")
        .and_then(Value::as_array)
        .and_then(|s| s.first())
        .cloned()
        .ok_or("no session")?;
    let session: SessionSaid = serde_json::from_value(first).map_err(|e| e.to_string())?;
    let known: Vec<&str> = day
        .bases()
        .iter()
        .chain(session.bases().iter())
        .filter(|(_, b)| *b != Basis::NotKnown)
        .map(|(n, _)| *n)
        .collect();
    if known.is_empty() {
        Ok(())
    } else {
        Err(format!("read as known: {known:?}"))
    }
}

#[test]
fn a_filled_field_is_written_with_how_it_is_known() -> Res<()> {
    let said = SessionSaid {
        tree_tokens: Known::worked_out(12.0, Rule::CountedFromFacts),
        ..SessionSaid::default()
    };
    let json = serde_json::to_value(&said).map_err(|e| e.to_string())?;
    let how = json
        .get("treeTokens")
        .and_then(|t| t.get("how"))
        .and_then(Value::as_str);
    if how == Some("worked out") {
        Ok(())
    } else {
        Err(format!("{json}"))
    }
}
