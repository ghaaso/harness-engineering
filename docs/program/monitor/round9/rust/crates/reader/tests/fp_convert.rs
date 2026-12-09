//! fp-R6a's oracle (PLAN.md step 5.7; SRS R-090, R-031 as changed, R-001): the reader reads the fixture
//! `C:/rust-work/fixtures/20261201T1802Z-fp` itself (session files and the app's records, `read_snapshot_with`) and
//! works out the first page (`convert::first_page`); every session's files, starter, take-over and status, with how
//! each is known, equal the approved picture's `build.mjs` as `checks/first-page-oracle.mjs` ran it with the fixed now
//! (`facts.json`). The page's sessions carry starter and status as `truth::Known` and no parent, and every other fact of
//! today is unchanged by the first page's reading.
//!
//! The oracle folder is `FP_ORACLE`, else the frozen `C:/rust-work/oracle/first-page-20261201T1802Z`; with neither
//! present the tests fail, they do not skip.

use reader::app_records::{read_records, record_folders};
use reader::convert::{first_page, to_tool_data};
use reader::embedded::{parts_index, replay};
use reader::error::Diag;
use reader::model::{FirstPageFacts, Snapshot};
use reader::snapshot::{Sources, read_snapshot, read_snapshot_with};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use truth::{AppField, Known, Place, Starter, Status, Why};

type Res<T> = Result<T, String>;

const FROZEN: &str = "C:/rust-work/oracle/first-page-20261201T1802Z";

struct Oracle {
    facts: Value,
    fixture: PathBuf,
    now: f64,
}

fn load() -> Res<Oracle> {
    let dir = std::env::var_os("FP_ORACLE").map_or_else(|| PathBuf::from(FROZEN), PathBuf::from);
    let read = |name: &str| -> Res<Value> {
        let p = dir.join(name);
        let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))
    };
    let run = read("run.json")?;
    let fixture = PathBuf::from(text(&run, "fixture"));
    let now = run
        .get("now")
        .and_then(Value::as_f64)
        .ok_or("run.json has no now")?;
    Ok(Oracle {
        facts: read("facts.json")?,
        fixture,
        now,
    })
}

fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or_default()
}

fn rows(o: &Oracle) -> Res<&Vec<Value>> {
    o.facts
        .get("sessions")
        .and_then(Value::as_array)
        .ok_or_else(|| "facts.json has no sessions".to_string())
}

fn sources(o: &Oracle) -> Sources {
    Sources {
        store: o.fixture.join("home").join(".claude").join("projects"),
        repo: o.fixture.join("repo"),
        only: Vec::new(),
    }
}

/// The fixture read as the first page reads it: the session files and the app's records.
fn read_with_records(o: &Oracle) -> Res<Snapshot> {
    let mut diag = Diag::default();
    let folders = record_folders(&o.fixture.join("home").join("AppData").join("Local"));
    let records = read_records(&folders, &mut diag);
    if records.is_empty() {
        return Err("the fixture holds no app record".to_string());
    }
    let px = parts_index().map_err(|e| e.to_string())?;
    read_snapshot_with(&sources(o), &records, o.now, &px, &mut diag).map_err(|e| e.to_string())
}

/// (how, kind, by, both records named) of a starter, in the words of `facts.json`.
fn starter_words(k: &Known<Starter>) -> (String, String, String, bool) {
    match k {
        Known::Recorded {
            value: Starter::You,
            place,
        } => (
            "recorded".into(),
            "you".into(),
            String::new(),
            matches!(place, Place::Both { .. }),
        ),
        Known::Recorded {
            value: Starter::Session { id },
            place,
        } => (
            "recorded".into(),
            "session".into(),
            id.clone(),
            matches!(place, Place::Both { .. }),
        ),
        Known::WorkedOut { .. } => ("worked out".into(), String::new(), String::new(), false),
        Known::NotKnown { .. } => ("not known".into(), "unknown".into(), String::new(), false),
    }
}

/// (word, how, rule or the record's key) of a status, in the words of `facts.json`.
fn status_words(k: &Known<Status>) -> (String, String, String) {
    match k {
        Known::Recorded { value, place } => {
            let key = match place {
                Place::AppRecord {
                    field: AppField::IsArchived | AppField::ArchiveSetAtMs,
                    ..
                } => "archived".to_string(),
                other => format!("{other:?}"),
            };
            (value.word().to_string(), "recorded".to_string(), key)
        }
        Known::WorkedOut { value, rule } => (
            value.word().to_string(),
            "worked out".to_string(),
            rule.name().to_string(),
        ),
        Known::NotKnown { why } => {
            let why = if *why == Why::NoRecord {
                "no record".to_string()
            } else {
                format!("{why:?}")
            };
            ("not known".to_string(), "not known".to_string(), why)
        }
    }
}

/// Every difference between the reader's session and the oracle's row.
fn differences(got: &FirstPageFacts, row: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let files: Vec<&str> = row
        .get("files")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    if got.files.iter().map(String::as_str).collect::<Vec<_>>() != files {
        out.push(format!("files: reader {:?}, oracle {files:?}", got.files));
    }
    let o = row.get("starter").unwrap_or(&Value::Null);
    let want = (
        text(o, "how").to_string(),
        text(o, "kind").to_string(),
        text(o, "by").to_string(),
        text(o, "record").contains("the app's record of the session agrees"),
    );
    let have = starter_words(&got.starter);
    if have != want {
        out.push(format!("starter: reader {have:?}, oracle {want:?}"));
    }
    let t = row.get("tookOverFrom").filter(|t| !t.is_null());
    let want = t.map(|t| (text(t, "from").to_string(), text(t, "rule").to_string()));
    let have = got
        .takes
        .as_ref()
        .map(|t| (t.from.clone(), t.rule.name().to_string()));
    if have != want {
        out.push(format!("take-over: reader {have:?}, oracle {want:?}"));
    }
    let st = row.get("status").unwrap_or(&Value::Null);
    let want = (
        text(st, "word").to_string(),
        text(st, "how").to_string(),
        text(st, "rule").to_string(),
    );
    let have = status_words(&got.status);
    if have != want {
        out.push(format!("status: reader {have:?}, oracle {want:?}"));
    }
    out
}

#[test]
fn every_session_of_the_first_page_equals_the_oracle_on_the_fixture() -> Res<()> {
    let o = load()?;
    let snap = read_with_records(&o)?;
    let page = first_page(&snap.first_page, o.now);
    let rows = rows(&o)?;
    let got: HashMap<&str, &FirstPageFacts> =
        page.facts.iter().map(|f| (f.id.as_str(), f)).collect();
    let mut wrong = Vec::new();
    for row in rows {
        let id = text(row, "id");
        match got.get(id) {
            Some(f) => wrong.extend(
                differences(f, row)
                    .into_iter()
                    .map(|d| format!("{id}: {d}")),
            ),
            None => wrong.push(format!("{id}: not on the reader's first page")),
        }
    }
    let want: HashSet<&str> = rows.iter().map(|r| text(r, "id")).collect();
    wrong.extend(
        page.facts
            .iter()
            .filter(|f| !want.contains(f.id.as_str()))
            .map(|f| format!("{}: not in the oracle", f.id)),
    );
    if page.facts.len() != rows.len() {
        wrong.push(format!(
            "{} sessions, the oracle {}",
            page.facts.len(),
            rows.len()
        ));
    }
    // the two times and their samples (facts.json counts.params)
    let p = o
        .facts
        .get("counts")
        .and_then(|c| c.get("params"))
        .ok_or("facts.json has no params")?;
    let want = (
        p.get("G_minutes").and_then(Value::as_f64),
        p.get("X_minutes").and_then(Value::as_f64),
    );
    if (
        Some(page.times.in_turn.minutes),
        Some(page.times.picked_up.minutes),
    ) != want
    {
        wrong.push(format!("times: reader {:?}, oracle {want:?}", page.times));
    }
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} differences over {} sessions:\n{}",
            wrong.len(),
            rows.len(),
            wrong.join("\n")
        ))
    }
}

#[test]
fn the_pages_sessions_carry_starter_and_status_as_known_and_no_parent() -> Res<()> {
    let o = load()?;
    let snap = read_with_records(&o)?;
    let data = to_tool_data(
        &snap,
        &replay().map_err(|e| e.to_string())?,
        &[],
        &BTreeMap::new(),
        o.now,
        0,
    );
    let json = serde_json::to_value(&data).map_err(|e| e.to_string())?;
    let sessions = json
        .get("sessions")
        .and_then(Value::as_array)
        .ok_or("no sessions")?;
    if sessions.is_empty() || data.first_page.is_empty() {
        return Err(format!(
            "{} sessions on the page, {} on the first page",
            sessions.len(),
            data.first_page.len()
        ));
    }
    let mut wrong = Vec::new();
    for s in sessions {
        let id = text(s, "id");
        if s.get("parent").is_some() {
            wrong.push(format!("{id}: still carries a parent"));
        }
        for k in ["starter", "status"] {
            if s.get(k)
                .and_then(|v| v.get("how"))
                .and_then(Value::as_str)
                .is_none()
            {
                wrong.push(format!("{id}: {k} carries no how"));
            }
        }
    }
    // each page session of the first page carries the first page's starter and status
    let by_id: HashMap<&str, &FirstPageFacts> =
        data.first_page.iter().map(|f| (f.id.as_str(), f)).collect();
    let mut matched = 0usize;
    for s in &data.sessions {
        if let Some(f) = by_id.get(s.id.as_str()) {
            matched = matched.saturating_add(1);
            if s.starter != f.starter || s.status != f.status {
                wrong.push(format!(
                    "{}: page {:?} / {:?}, first page {:?} / {:?}",
                    s.id, s.starter, s.status, f.starter, f.status
                ));
            }
        }
    }
    // a recorded starter the first page holds is itself among the page's sessions, however long ago it ended (the owner,
    // 2026-12-03: a session is shown under its starter, never as a top box "started by X, not on show")
    let shown: HashSet<&str> = data.sessions.iter().map(|s| s.id.as_str()).collect();
    let mut brought = 0usize;
    for s in &data.sessions {
        if let Known::Recorded {
            value: Starter::Session { id },
            ..
        } = &s.starter
            && by_id.contains_key(id.as_str())
        {
            brought = brought.saturating_add(1);
            if !shown.contains(id.as_str()) {
                wrong.push(format!(
                    "{}: its starter {id} is not among the page's sessions",
                    s.id
                ));
            }
        }
    }
    let hidden = o
        .facts
        .pointer("/counts/starter/byASessionNotOfToday")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if hidden > 0 && brought == 0 {
        wrong.push("no page session has a recorded starter the first page holds".to_string());
    }
    if matched == 0 {
        wrong.push("no page session is on the first page".to_string());
    }
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(wrong.join("\n"))
    }
}

#[test]
fn every_fact_of_today_but_the_parent_is_unchanged_by_the_first_page() -> Res<()> {
    let o = load()?;
    let px = parts_index().map_err(|e| e.to_string())?;
    let rp = replay().map_err(|e| e.to_string())?;
    let mut diag = Diag::default();
    let plain = read_snapshot(&sources(&o), o.now, &px, &mut diag).map_err(|e| e.to_string())?;
    let with = read_with_records(&o)?;
    let strip = |snap: &Snapshot| -> Res<Value> {
        let mut v = serde_json::to_value(to_tool_data(snap, &rp, &[], &BTreeMap::new(), o.now, 0))
            .map_err(|e| e.to_string())?;
        if let Some(m) = v.as_object_mut() {
            m.remove("firstPage");
            m.remove("statusTimes");
            // the list of every session and the find text are not today's facts: their starters rest on the app's
            // records, as a session's starter does, and the title's line is kept by the first page's read (ts-S4)
            m.remove("older");
            m.remove("olderNotKnown");
            m.remove("find");
        }
        for s in v
            .get_mut("sessions")
            .and_then(Value::as_array_mut)
            .into_iter()
            .flatten()
        {
            if let Some(m) = s.as_object_mut() {
                m.remove("starter");
                m.remove("status");
                // the screens' word rests on the status, a fact of the first page (ts-S3)
                m.remove("word");
                // the last record's time and the side chats are first-page facts too: picture 02 (r58-1012) draws them,
                // and the first page's reading puts them on the session (ts-W4, the top session's ruling)
                m.remove("lastRecord");
                m.remove("sideChats");
            }
        }
        Ok(v)
    };
    let (a, b) = (strip(&plain)?, strip(&with)?);
    if plain.first_page.files.is_empty() && !with.first_page.files.is_empty() && a == b {
        Ok(())
    } else {
        Err(format!(
            "today's facts differ ({}), or the plain read made a first page ({} files) or the read with records none ({})",
            a != b,
            plain.first_page.files.len(),
            with.first_page.files.len()
        ))
    }
}
