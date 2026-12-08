//! The read step's sessions against the first-page oracle (R-091, R-090; FIRST-PAGE-ORCH.md (a) point 2).
//!
//! 1. One session per app record, its files joined by the app's record and a fork or clear record: `join_files` on the
//!    fixture's session files and app records gives the sessions (files) of `first-page-poc/build.mjs` as the
//!    first-page oracle ran it on the fixture (`checks/first-page-oracle.mjs`, fp-F1a). The inputs are the files and
//!    records as `measure.mjs` read them there (`measured.json`), so the rule is judged on real data; expected values
//!    come from JavaScript, never from the new code (FM-01).
//! 2. No parent is guessed: the planted "parent guessed" case of C-090 (`checks/truth.mjs`), written as session files,
//!    read by `read_snapshot`, has no parent; a launch record still gives one.
//!
//! The oracle folder is `FP_ORACLE`, else the frozen `C:/rust-work/oracle/first-page-20261201T1802Z`, else fp-F1a's
//! run `C:/rust-work/target-fp-F1a/oracle-20261201T1802Z`; without one the test fails.

use reader::app_records::AppRecord;
use reader::embedded::parts_index;
use reader::error::Diag;
use reader::model::{Known, Launch, LaunchVia, Place};
use reader::snapshot::{FileLink, Sources, join_files, read_snapshot};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const ORACLES: [&str; 2] = [
    "C:/rust-work/oracle/first-page-20261201T1802Z",
    "C:/rust-work/target-fp-F1a/oracle-20261201T1802Z",
];

fn oracle_dir() -> Result<PathBuf, String> {
    if let Some(d) = std::env::var_os("FP_ORACLE") {
        return Ok(PathBuf::from(d));
    }
    ORACLES
        .iter()
        .map(PathBuf::from)
        .find(|d| d.join("facts.json").is_file() && d.join("measured.json").is_file())
        .ok_or_else(|| {
            format!("no first-page oracle: set FP_ORACLE or run the oracle into {ORACLES:?}")
        })
}

fn read_json(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn short(id: &str) -> String {
    id.trim_start_matches("local_").chars().take(8).collect()
}

fn via_of(via: &str) -> Option<LaunchVia> {
    match via {
        "launch" => Some(LaunchVia::Launch),
        "fork" => Some(LaunchVia::Fork),
        "clear" => Some(LaunchVia::Clear),
        "compact" => Some(LaunchVia::Compact),
        _ => None,
    }
}

/// The app records as `measure.mjs` listed them.
fn records(measured: &Value) -> Vec<AppRecord> {
    measured
        .get("app")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .map(|a| AppRecord {
                    file: text(a, "local").to_string(),
                    local: text(a, "local").to_string(),
                    cli: text(a, "cli").to_string(),
                    last_cli: text(a, "lastCli").to_string(),
                    created_ms: a.get("createdAt").and_then(Value::as_f64).unwrap_or(0.0),
                    ..AppRecord::default()
                })
                .collect()
        })
        .unwrap_or_default()
}

/// One session file of `measured.json`: its id, first record, `derived-from` entries (an entry with no `started` is
/// the line's own session, `self`, as `build.mjs` reads it) and its app record's index.
struct File {
    id: String,
    t0: f64,
    launches: Vec<Launch>,
    app: Option<usize>,
}

fn files(measured: &Value, recs: &[AppRecord]) -> Vec<File> {
    let list = measured
        .get("sessions")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    list.iter()
        .map(|f| {
            let id = text(f, "id").to_string();
            let launches = f
                .get("derived")
                .and_then(Value::as_array)
                .map_or(&[][..], Vec::as_slice)
                .iter()
                .filter_map(|d| {
                    let started = match text(d, "started") {
                        "" => text(d, "self"),
                        s => s,
                    };
                    Some(Launch {
                        via: via_of(text(d, "via"))?,
                        id: text(d, "id").to_string(),
                        started: started.to_string(),
                        place: Place::SessionLine {
                            file: format!("{id}.jsonl"),
                            line: 0,
                        },
                    })
                })
                .collect();
            let local = f.get("app").map_or("", |a| text(a, "local"));
            File {
                t0: f.get("t0").and_then(Value::as_f64).unwrap_or(0.0),
                launches,
                app: recs
                    .iter()
                    .position(|r| !local.is_empty() && r.local == local),
                id,
            }
        })
        .collect()
}

/// Sessions by short id: each one's files' short ids, in order.
type Sessions = BTreeMap<String, Vec<String>>;

/// Each of today's sessions of `facts.json`.
fn oracle_sessions(facts: &Value) -> Sessions {
    facts
        .get("sessions")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .filter(|s| s.get("today").and_then(Value::as_bool) == Some(true))
        .map(|s| {
            let files = s
                .get("files")
                .and_then(Value::as_array)
                .map_or(&[][..], Vec::as_slice)
                .iter()
                .filter_map(Value::as_str)
                .map(ToString::to_string)
                .collect();
            (text(s, "id").to_string(), files)
        })
        .collect()
}

fn joined_on_fixture() -> Result<(Sessions, Sessions), String> {
    let dir = oracle_dir()?;
    let measured = read_json(&dir.join("measured.json"))?;
    let facts = read_json(&dir.join("facts.json"))?;
    let recs = records(&measured);
    let fs = files(&measured, &recs);
    let links: Vec<FileLink<'_>> = fs
        .iter()
        .map(|f| FileLink {
            id: &f.id,
            t0: f.t0,
            launches: &f.launches,
            app: f.app,
        })
        .collect();
    let got = join_files(&links, &recs)
        .into_iter()
        .map(|j| (short(&j.id), j.files.iter().map(|x| short(x)).collect()))
        .collect();
    Ok((oracle_sessions(&facts), got))
}

#[test]
fn the_fixtures_files_join_into_the_sessions_of_the_oracle() {
    let r = joined_on_fixture();
    assert!(
        matches!(&r, Ok((want, got)) if want == got),
        "sessions (files) differ from build.mjs's: {r:?}"
    );
}

#[test]
fn the_fixture_holds_second_files_so_the_join_is_tried() {
    let joined = joined_on_fixture().map(|(want, _)| want.values().filter(|f| f.len() > 1).count());
    assert!(
        matches!(joined, Ok(n) if n > 0),
        "joined sessions in the oracle: {joined:?}"
    );
}

// ---- the planted "parent guessed" case, through the read step on real files -------------------------------------------

/// 20:00 local on 1 Dec, as `truth.mjs` plants it.
const NOW_MS: i64 = 1_796_137_200_000;
const NOW: f64 = 1_796_137_200_000.0;

fn uuid(h: &str) -> String {
    format!("{h}{h}{h}{h}-0000-4000-8000-0000000000{h}")
}

/// The time `min` minutes before now (tenths of a minute kept).
fn at(min: f64) -> String {
    let tenths = format!("{:.0}", min * 10.0).parse::<i64>().unwrap_or(0);
    chrono::DateTime::from_timestamp_millis(NOW_MS)
        .and_then(|d| {
            d.checked_sub_signed(chrono::TimeDelta::try_milliseconds(
                tenths.checked_mul(6000)?,
            )?)
        })
        .map(|d| d.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
        .unwrap_or_default()
}

fn title(sid: &str, t: &str) -> Value {
    json!({"type": "custom-title", "customTitle": t, "sessionId": sid})
}

fn human(sid: &str, min: f64, words: &str) -> Value {
    json!({"type": "user", "timestamp": at(min), "sessionId": sid, "turnOrigin": "human",
           "message": {"role": "user", "content": words}})
}

fn told(sid: &str, min: f64, words: &str) -> Value {
    json!({"type": "user", "timestamp": at(min), "sessionId": sid, "message": {"role": "user", "content": words}})
}

fn reply(sid: &str, min: f64, k: &str) -> Value {
    json!({"type": "assistant", "timestamp": at(min), "sessionId": sid,
           "message": {"id": format!("msg_{k}"), "role": "assistant", "model": "claude-sonnet-4-5",
                       "content": [{"type": "text", "text": "Done."}], "stop_reason": "end_turn",
                       "usage": {"input_tokens": 100, "output_tokens": 20}}})
}

fn start(sid: &str, min: f64, t: &str, k: &str) -> [Value; 2] {
    let tool = format!("toolu_{k}");
    [
        json!({"type": "assistant", "timestamp": at(min), "sessionId": sid,
               "message": {"id": format!("msg_s{k}"), "role": "assistant", "model": "claude-sonnet-4-5",
                           "content": [{"type": "tool_use", "id": tool, "name": "mcp__ccd_session__start_session",
                                        "input": {"title": t}}],
                           "stop_reason": "tool_use", "usage": {"input_tokens": 100, "output_tokens": 20}}}),
        json!({"type": "user", "timestamp": at(min - 0.1), "sessionId": sid,
               "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": tool,
                                                        "content": format!("Started session local_{}", uuid("f0"))}]}}),
    ]
}

fn launched(sid: &str, by: &str) -> Value {
    json!({"type": "derived-from", "sessionId": sid, "sessions": [{"via": "launch", "id": by, "started": sid}]})
}

/// The planted files of `checks/truth.mjs` for the parent cases: GA and GB each start a session titled as G within
/// 60 s of G's start (G has no launch record); L is launched by GA; K names a starter found in no file.
fn planted(dir: &Path) -> Result<(), String> {
    let (ga, gb, g, l, k) = (uuid("e5"), uuid("e6"), uuid("e7"), uuid("eb"), uuid("e2"));
    let twin = "Planted: twin job";
    let mut a = vec![
        title(&ga, "Planted: twin starter one"),
        human(&ga, 95.0, "Start the twin job."),
    ];
    a.extend(start(&ga, 61.0, twin, "a"));
    a.push(reply(&ga, 60.5, "a"));
    let mut b = vec![
        title(&gb, "Planted: twin starter two"),
        human(&gb, 94.0, "Start it too."),
    ];
    b.extend(start(&gb, 60.8, twin, "b"));
    b.push(reply(&gb, 60.4, "b"));
    let sessions = [
        (ga.clone(), a),
        (gb, b),
        (
            g.clone(),
            vec![
                title(&g, twin),
                told(&g, 60.5, "Do the twin job."),
                reply(&g, 59.0, "g"),
            ],
        ),
        (
            l.clone(),
            vec![
                title(&l, "Planted: launched"),
                launched(&l, &ga),
                told(&l, 50.0, "Go."),
                reply(&l, 49.0, "l"),
            ],
        ),
        (
            k.clone(),
            vec![
                title(&k, "Planted: parent not known"),
                launched(&k, &uuid("e9")),
                told(&k, 40.0, "Go."),
                reply(&k, 39.0, "k"),
            ],
        ),
    ];
    let proj = dir.join("projects").join("planted");
    std::fs::create_dir_all(&proj).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(dir.join("repo")).map_err(|e| e.to_string())?;
    for (id, lines) in sessions {
        let body: String = lines.iter().map(|v| format!("{v}\n")).collect();
        std::fs::write(proj.join(format!("{id}.jsonl")), body).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Each planted session's parent as the read step gives it, by short id.
fn planted_parents(name: &str) -> Result<BTreeMap<String, String>, String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("fp_snapshot_{name}"));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    planted(&dir)?;
    let px = parts_index().map_err(|e| e.to_string())?;
    let sources = Sources {
        store: dir.join("projects"),
        repo: dir.join("repo"),
        only: Vec::new(),
    };
    let snap =
        read_snapshot(&sources, NOW, &px, &mut Diag::default()).map_err(|e| e.to_string())?;
    Ok(snap
        .sessions
        .into_iter()
        .map(|s| (s.id, s.parent))
        .collect())
}

#[test]
fn the_planted_parent_guessed_case_has_no_parent() {
    let p = planted_parents("t1");
    let g = short(&uuid("e7"));
    assert!(
        matches!(&p, Ok(m) if m.get(&g).is_some_and(String::is_empty)),
        "G is drawn with a parent: {p:?}"
    );
}

#[test]
fn a_launch_record_naming_a_session_read_gives_its_parent() {
    let p = planted_parents("t2");
    let (l, ga) = (short(&uuid("eb")), short(&uuid("e5")));
    assert!(
        matches!(&p, Ok(m) if m.get(&l) == Some(&ga)),
        "L's parent is not GA: {p:?}"
    );
}

#[test]
fn a_launch_record_naming_a_session_with_no_file_gives_no_parent() {
    let p = planted_parents("t3");
    let k = short(&uuid("e2"));
    assert!(
        matches!(&p, Ok(m) if m.get(&k).is_some_and(String::is_empty)),
        "K is drawn with a parent: {p:?}"
    );
}

#[test]
fn every_planted_session_is_read() {
    let ids: Result<BTreeSet<String>, String> =
        planted_parents("t4").map(|m| m.into_keys().collect());
    let want: BTreeSet<String> = ["e5", "e6", "e7", "eb", "e2"]
        .iter()
        .map(|h| short(&uuid(h)))
        .collect();
    assert!(
        matches!(&ids, Ok(got) if *got == want),
        "sessions read: {ids:?}"
    );
}

// ---- a helper's label, joined from the call that started it (T9) ----------------------------------------------------------

/// What a planted helper's files hold: the description the Agent call gave, the helper's meta file, and the hook log's
/// line for the call, when the store has hook logs.
struct Helped {
    call_desc: &'static str,
    meta: Value,
    log_line: Option<Value>,
}

/// A session with one helper, planted, read, and the helper's label as the read step gives it.
fn helper_label(name: &str, h: &Helped) -> Result<Known<String>, String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("fp_snapshot_label_{name}"));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    let sid = uuid("c4");
    let proj = dir.join("projects").join("labelled");
    let sub = proj.join(&sid).join("subagents");
    let logs = dir.join("repo").join(".claude").join("logs");
    for d in [&sub, &logs] {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let call = json!({"type": "assistant", "timestamp": at(30.0), "sessionId": sid,
        "message": {"id": "msg_call", "role": "assistant", "model": "claude-sonnet-4-5",
                    "content": [{"type": "tool_use", "id": "toolu_h1", "name": "Agent",
                                 "input": {"description": h.call_desc, "prompt": "go"}}],
                    "stop_reason": "tool_use", "usage": {"input_tokens": 100, "output_tokens": 20}}});
    let lines = [human(&sid, 31.0, "Start."), call, reply(&sid, 29.0, "c")];
    let body: String = lines.iter().map(|v| format!("{v}\n")).collect();
    std::fs::write(proj.join(format!("{sid}.jsonl")), body).map_err(|e| e.to_string())?;
    std::fs::write(
        sub.join("agent-ab12cd.meta.json"),
        h.meta.to_string().as_bytes(),
    )
    .map_err(|e| e.to_string())?;
    std::fs::write(
        sub.join("agent-ab12cd.jsonl"),
        format!("{}\n", reply(&sid, 28.0, "h")),
    )
    .map_err(|e| e.to_string())?;
    if let Some(l) = &h.log_line {
        let other = json!({"t": 1, "session": short(&sid), "what": "session"});
        std::fs::write(logs.join("tier-hook.jsonl"), format!("{other}\n{l}\n"))
            .map_err(|e| e.to_string())?;
    }
    let px = parts_index().map_err(|e| e.to_string())?;
    let sources = Sources {
        store: dir.join("projects"),
        repo: dir.join("repo"),
        only: Vec::new(),
    };
    let snap =
        read_snapshot(&sources, NOW, &px, &mut Diag::default()).map_err(|e| e.to_string())?;
    snap.sessions
        .into_iter()
        .find(|s| s.id == short(&sid))
        .and_then(|s| s.helpers.into_iter().next())
        .and_then(|h| h.label)
        .ok_or_else(|| "no helper with a label".to_string())
}

fn meta_with(desc: Option<&str>, tool_use: Option<&str>) -> Value {
    let mut m = json!({"agentType": "general-purpose", "finished": true});
    if let (Some(o), Some(d)) = (m.as_object_mut(), desc) {
        o.insert("description".to_string(), json!(d));
    }
    if let (Some(o), Some(t)) = (m.as_object_mut(), tool_use) {
        o.insert("toolUseId".to_string(), json!(t));
    }
    m
}

#[test]
fn a_helpers_label_equals_the_hook_logs_desc() {
    let h = Helped {
        call_desc: "Collect cell biology texts (as the call gave it)",
        meta: meta_with(
            Some("Collect cell biology texts: first pass"),
            Some("toolu_h1"),
        ),
        log_line: Some(
            json!({"t": 5, "session": short(&uuid("c4")), "tu": "toolu_h1",
                              "desc": "Collect cell biology texts", "agent_id": null}),
        ),
    };
    let got = helper_label("log", &h);
    assert!(
        matches!(&got, Ok(Known::Recorded { value, place: Place::HookLog { file, line } })
            if value == "Collect cell biology texts" && file.ends_with("tier-hook.jsonl") && *line == 2),
        "label: {got:?}"
    );
}

#[test]
fn a_helper_with_no_hook_log_takes_its_label_from_the_agent_call() {
    let h = Helped {
        call_desc: "Collect cell biology texts",
        meta: meta_with(
            Some("Collect cell biology texts: first pass"),
            Some("toolu_h1"),
        ),
        log_line: None,
    };
    let got = helper_label("call", &h);
    assert!(
        matches!(&got, Ok(Known::Recorded { value, place: Place::SessionLine { file, line } })
            if value == "Collect cell biology texts" && file.ends_with(".jsonl") && *line == 2),
        "label: {got:?}"
    );
}

#[test]
fn a_helper_whose_call_is_not_named_takes_the_meta_files_description() {
    let h = Helped {
        call_desc: "another call",
        meta: meta_with(Some("Collect cell biology texts: first pass"), None),
        log_line: None,
    };
    let got = helper_label("meta", &h);
    assert!(
        matches!(&got, Ok(Known::Recorded { value, place: Place::Read { source, .. } })
            if value == "Collect cell biology texts: first pass" && source == "agent-ab12cd.meta.json"),
        "label: {got:?}"
    );
}

#[test]
fn a_helper_nothing_names_is_not_known_and_never_guessed() {
    let h = Helped {
        call_desc: "the only call, but nothing ties the helper to it",
        meta: meta_with(None, None),
        log_line: None,
    };
    let got = helper_label("none", &h);
    assert!(matches!(&got, Ok(Known::NotKnown { .. })), "label: {got:?}");
}
