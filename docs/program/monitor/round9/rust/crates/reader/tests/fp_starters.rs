//! fp-M1's oracle (PLAN.md step 10.1; S2 of the verdict, his points 2 and 4; R-001, R-031, R-090): every start the
//! records hold is a starter of the first page, with the place it was read.
//!
//! The fixture carries the shapes of the records his live sessions keep (read on 2 Dec, ids and field names only, no
//! message text): the app's record of a session that another started holds `spawnedFrom.sessionId`, an app id
//! (`local_...`), never a transcript id, and `startChain` {`firstSessionId`, `depth`}; the starter's own app record maps
//! that app id to its transcript (`cliSessionId`). The started session's transcript opens with a `derived-from` line
//! whose `sessions[0]` is {`type`, `id`: the starter's transcript id, `via`: `launch`, `started`: its own id}. The cases:
//! both records (A, and P whose starter ran the day before), the app's record alone (B), the launch line alone (C), and
//! a session he started (Y, first message marked as typed by him). Every expected value below is the record written,
//! never the reader's output (FM-01).
//!
//! The reader program runs on the fixture with the arguments the server gives it, plus `--app-data`.

use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

type Res<T> = Result<T, String>;

/// "Now": 1 Dec 2026, 12:00 UTC (the same calendar day from UTC-11 to UTC+11, so every record of today is today).
const NOW_MS: u64 = 1_796_126_400_000;
/// The day before, 11:30 UTC: when the starter of P ran.
const YESTERDAY_MS: u64 = 1_796_038_200_000;

/// The transcript ids (the files' names) and the app's ids of the planted sessions.
const Y: &str = "c1c1c1c1-0000-4000-8000-0000000000c1";
const A: &str = "c2c2c2c2-0000-4000-8000-0000000000c2";
const B: &str = "c3c3c3c3-0000-4000-8000-0000000000c3";
const C: &str = "c4c4c4c4-0000-4000-8000-0000000000c4";
const H: &str = "c5c5c5c5-0000-4000-8000-0000000000c5";
const P: &str = "c6c6c6c6-0000-4000-8000-0000000000c6";

fn local(id: &str) -> String {
    format!("local_d{}", id.get(1..).unwrap_or(id))
}

fn short(id: &str) -> String {
    id.chars().take(8).collect()
}

/// Where a recorded starter is read, as the fixture writes it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum At {
    /// The `derived-from` launch line (line 1 of the started session's file).
    Launch,
    /// The app's record, field `spawnedFrom`.
    App,
    /// Both, the launch line first.
    Both,
    /// The first message, marked as typed by him (line 2: line 1 is the title).
    Typed,
}

/// One planted start: the session, who started it (`None`: he did), and where the records say so.
struct Start {
    session: &'static str,
    by: Option<&'static str>,
    at: At,
}

const STARTS: &[Start] = &[
    Start {
        session: Y,
        by: None,
        at: At::Typed,
    },
    Start {
        session: A,
        by: Some(Y),
        at: At::Both,
    },
    Start {
        session: B,
        by: Some(A),
        at: At::App,
    },
    Start {
        session: C,
        by: Some(A),
        at: At::Launch,
    },
    Start {
        session: P,
        by: Some(H),
        at: At::Both,
    },
    Start {
        session: H,
        by: None,
        at: At::Typed,
    },
];

fn iso(ms: u64) -> Res<String> {
    // only two days are written: the day of now and the day before, each from its midnight UTC
    let today0 = NOW_MS.saturating_sub(43_200_000);
    let (day, base) = if ms >= today0 {
        ("2026-12-01", today0)
    } else {
        ("2026-11-30", today0.saturating_sub(86_400_000))
    };
    let s = ms
        .checked_sub(base)
        .and_then(|d| d.checked_div(1000))
        .ok_or("a time before its day")?;
    let (h, rest) = (
        s.checked_div(3600).unwrap_or(0),
        s.checked_rem(3600).unwrap_or(0),
    );
    let (m, sec) = (
        rest.checked_div(60).unwrap_or(0),
        rest.checked_rem(60).unwrap_or(0),
    );
    Ok(format!("{day}T{h:02}:{m:02}:{sec:02}.000Z"))
}

/// `minutes` before now, or before the day-before time for the starter of yesterday.
fn at(minutes: u64, yesterday: bool) -> Res<String> {
    let from = if yesterday { YESTERDAY_MS } else { NOW_MS };
    iso(from
        .checked_sub(minutes.saturating_mul(60_000))
        .ok_or("a time before 1970")?)
}

/// The lines of one session's file: its title, the launch line when its starter's record names it, its first message
/// (marked as typed by him for a session he started), and one reply. No message text: placeholders only.
fn transcript(s: &Start, minutes: u64, yesterday: bool, cwd: &str) -> Res<Vec<Value>> {
    let mut lines = vec![
        json!({ "type": "custom-title", "customTitle": short(s.session), "sessionId": s.session }),
    ];
    if let (Some(by), At::Launch | At::Both) = (s.by, s.at) {
        // the shape of line 1 in his files: the launch line comes first; the title follows it
        lines.insert(
            0,
            json!({ "type": "derived-from", "sessionId": s.session,
                    "sessions": [{ "type": "session", "id": by, "via": "launch", "started": s.session }] }),
        );
    }
    let mut first = json!({ "type": "user", "timestamp": at(minutes, yesterday)?, "sessionId": s.session, "cwd": cwd,
                            "uuid": format!("u-{}", short(s.session)), "message": { "role": "user", "content": "x" } });
    if s.by.is_none()
        && let Some(o) = first.as_object_mut()
    {
        o.insert("turnOrigin".into(), json!("human"));
    }
    lines.push(first);
    lines.push(json!({ "type": "assistant", "timestamp": at(minutes.saturating_sub(1), yesterday)?,
                       "sessionId": s.session, "cwd": cwd, "uuid": format!("a-{}", short(s.session)),
                       "message": { "id": format!("msg-{}", short(s.session)), "role": "assistant", "model": "m",
                                    "content": [{ "type": "text", "text": "y" }], "stop_reason": "end_turn",
                                    "usage": { "input_tokens": 1, "output_tokens": 1 } } }));
    Ok(lines)
}

/// The app's record of a session: its app id, its transcript id, and where another started it, the starter's app id
/// with the chain the app writes.
fn app_record(s: &Start, minutes: u64, yesterday: bool) -> Value {
    let from = if yesterday { YESTERDAY_MS } else { NOW_MS };
    let created = from.saturating_sub(minutes.saturating_mul(60_000));
    let mut r = json!({ "sessionId": local(s.session), "cliSessionId": s.session, "title": short(s.session),
                        "createdAt": created, "lastActivityAt": created.saturating_add(60_000), "isArchived": false });
    if let (Some(by), At::App | At::Both) = (s.by, s.at)
        && let Some(o) = r.as_object_mut()
    {
        o.insert("spawnedFrom".into(), json!({ "sessionId": local(by) }));
        o.insert(
            "startChain".into(),
            json!({ "firstSessionId": local(Y), "depth": 1 }),
        );
    }
    r
}

fn write(path: &Path, text: &str) -> Res<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The fixture in a fresh folder: the session files under `home`, the app's records under `app`.
fn plant(name: &str) -> Res<PathBuf> {
    let fx = std::env::temp_dir().join(format!("fp-m1-{name}-{}", std::process::id()));
    if fx.exists() {
        std::fs::remove_dir_all(&fx).map_err(|e| format!("{}: {e}", fx.display()))?;
    }
    let repo = fx.join("repo");
    let cwd = repo.to_string_lossy().replace('\\', "/");
    write(&repo.join(".claude").join("settings.json"), "{}\n")?;
    write(&repo.join("library").join("INDEX.md"), "# index\n")?;
    std::fs::create_dir_all(repo.join(".claude").join("logs")).map_err(|e| e.to_string())?;
    let proj = fx
        .join("home")
        .join(".claude")
        .join("projects")
        .join("C--fx-repo");
    let records = fx
        .join("app")
        .join("Claude-Data")
        .join("claude_fx")
        .join("claude-code-sessions")
        .join("a1")
        .join("b1");
    for (k, s) in STARTS.iter().enumerate() {
        let yesterday = s.session == H;
        let minutes = 40_u64.saturating_sub(u64::try_from(k).unwrap_or(0).saturating_mul(5));
        let lines = transcript(s, minutes, yesterday, &cwd)?;
        let text: Vec<String> = lines.iter().map(Value::to_string).collect();
        let file = proj.join(format!("{}.jsonl", s.session));
        write(&file, &format!("{}\n", text.join("\n")))?;
        let last = if yesterday { YESTERDAY_MS } else { NOW_MS }
            .saturating_sub(minutes.saturating_sub(1).saturating_mul(60_000));
        std::fs::File::options()
            .write(true)
            .open(&file)
            .and_then(|f| {
                let when = SystemTime::UNIX_EPOCH
                    .checked_add(Duration::from_millis(last))
                    .ok_or_else(|| std::io::Error::other("a time out of range"))?;
                f.set_modified(when)
            })
            .map_err(|e| format!("{}: {e}", file.display()))?;
        if s.session != C {
            let r = app_record(s, minutes, yesterday);
            write(
                &records.join(format!("{}.json", local(s.session))),
                &r.to_string(),
            )?;
        }
    }
    Ok(fx)
}

fn run_reader(fx: &Path) -> Res<Value> {
    let repo = fx.join("repo");
    let output = Command::new(env!("CARGO_BIN_EXE_reader"))
        .arg("--now")
        .arg(NOW_MS.to_string())
        .arg("--home")
        .arg(fx.join("home"))
        .arg("--repo")
        .arg(&repo)
        .arg("--logs")
        .arg(repo.join(".claude").join("logs"))
        .arg("--app-data")
        .arg(fx.join("app"))
        .output()
        .map_err(|e| format!("the reader did not start: {e}"))?;
    let err = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() || err.contains("panicked at") {
        return Err(format!("the reader failed ({}): {err}", output.status));
    }
    serde_json::from_slice(&output.stdout).map_err(|e| format!("the reader printed no JSON: {e}"))
}

fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

/// What a place says, as the fixture would write it: `(kind, file name, line or field)`.
fn place_is(p: &Value, kind: &str, file: &str, line_or_field: &str) -> bool {
    let name = text(p, "file").rsplit('/').next().unwrap_or("");
    let third = match p.get("line").and_then(Value::as_u64) {
        Some(l) => l.to_string(),
        None => text(p, "field").to_string(),
    };
    text(p, "kind") == kind && name == file && third == line_or_field
}

/// Why the starter the reader gave for `s` is not the planted one, if it is not.
fn wrong(s: &Start, starter: Option<&Value>) -> Option<String> {
    let Some(k) = starter else {
        return Some("no starter given".into());
    };
    let want_value = match s.by {
        None => json!({ "kind": "you" }),
        Some(by) => json!({ "kind": "session", "id": short(by) }),
    };
    if text(k, "how") != "recorded" || k.get("value") != Some(&want_value) {
        return Some(format!(
            "gave {} {}, the records say {want_value}",
            text(k, "how"),
            k.get("value").map_or_else(String::new, Value::to_string),
        ));
    }
    let p = k.get("place").cloned().unwrap_or(Value::Null);
    let launch = |q: &Value| place_is(q, "session_line", &format!("{}.jsonl", s.session), "1");
    let app = |q: &Value| {
        place_is(
            q,
            "app_record",
            &format!("{}.json", local(s.session)),
            "spawnedFrom",
        )
    };
    let typed = |q: &Value| place_is(q, "session_line", &format!("{}.jsonl", s.session), "2");
    let ok = match s.at {
        At::Launch => launch(&p),
        At::App => app(&p),
        At::Typed => typed(&p),
        At::Both => {
            text(&p, "kind") == "both"
                && p.get("first").is_some_and(launch)
                && p.get("second").is_some_and(app)
        }
    };
    (!ok).then(|| format!("read at {p}, the records are at {:?}", s.at))
}

#[test]
fn every_recorded_start_is_a_starter_with_its_place() -> Res<()> {
    let fx = plant("starters")?;
    let data = run_reader(&fx);
    std::fs::remove_dir_all(&fx).map_err(|e| format!("{}: {e}", fx.display()))?;
    let data = data?;
    let page = data
        .get("firstPage")
        .and_then(Value::as_array)
        .ok_or("the data has no firstPage")?;
    let mut faults = Vec::new();
    for s in STARTS {
        let row = page.iter().find(|f| text(f, "id") == short(s.session));
        match row {
            None => faults.push(format!("{}: not on the first page", short(s.session))),
            Some(f) => {
                if let Some(why) = wrong(s, f.get("starter")) {
                    faults.push(format!("{}: {why}", short(s.session)));
                }
            }
        }
    }
    if faults.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} of {} starts not given as recorded: {}",
            faults.len(),
            STARTS.len(),
            faults.join("; ")
        ))
    }
}

// ---- a starter whose session the app rolled onto a second file (his finding tt2-0003, 8 Dec) ----------------------
//
// The shapes of the seven sessions of 8 Dec that were drawn "starter not known": the starter's app record names its
// current file in `cliSessionId` and its earlier file in `priorCliSessionIds`; five children carry a launch line naming
// the earlier file and `spawnedFrom` the starter's app id; one child's launch line lists both files of the starter (the
// current first). A guard child's launch line names a genuinely different session (its own app record, its own file)
// while its app record names the starter: the records disagree.

/// The starter's earlier file (`priorCliSessionIds`) and its current file (`cliSessionId`).
const S1: &str = "d1d1d1d1-0000-4000-8000-0000000000d1";
const S2: &str = "d2d2d2d2-0000-4000-8000-0000000000d2";
/// The children that name the earlier file only.
const KIDS: [&str; 5] = [
    "e1e1e1e1-0000-4000-8000-0000000000e1",
    "e2e2e2e2-0000-4000-8000-0000000000e2",
    "e3e3e3e3-0000-4000-8000-0000000000e3",
    "e4e4e4e4-0000-4000-8000-0000000000e4",
    "e5e5e5e5-0000-4000-8000-0000000000e5",
];
/// The child whose launch line lists both files of the starter.
const K6: &str = "e6e6e6e6-0000-4000-8000-0000000000e6";
/// A session of its own, started by him; and the child whose two records name it and the starter.
const O: &str = "f1f1f1f1-0000-4000-8000-0000000000f1";
const G: &str = "f2f2f2f2-0000-4000-8000-0000000000f2";

/// One session file: its launch line when given (entries named in order), its title, its first message (typed by him
/// when `typed`), one reply; dated `minutes` before now, its last write set to its last line.
fn session_file(
    dir: &Path,
    id: &str,
    launched_by: &[&str],
    typed: bool,
    minutes: u64,
    cwd: &str,
) -> Res<()> {
    let mut lines = Vec::new();
    if !launched_by.is_empty() {
        let entries: Vec<Value> = launched_by
            .iter()
            .map(|by| json!({ "type": "session", "id": by, "via": "launch", "started": id }))
            .collect();
        lines.push(json!({ "type": "derived-from", "sessionId": id, "sessions": entries }));
    }
    lines.push(json!({ "type": "custom-title", "customTitle": short(id), "sessionId": id }));
    let mut first = json!({ "type": "user", "timestamp": at(minutes, false)?, "sessionId": id, "cwd": cwd,
                            "uuid": format!("u-{}", short(id)), "message": { "role": "user", "content": "x" } });
    if typed && let Some(o) = first.as_object_mut() {
        o.insert("turnOrigin".into(), json!("human"));
    }
    lines.push(first);
    lines.push(json!({ "type": "assistant", "timestamp": at(minutes.saturating_sub(1), false)?,
                       "sessionId": id, "cwd": cwd, "uuid": format!("a-{}", short(id)),
                       "message": { "id": format!("msg-{}", short(id)), "role": "assistant", "model": "m",
                                    "content": [{ "type": "text", "text": "y" }], "stop_reason": "end_turn",
                                    "usage": { "input_tokens": 1, "output_tokens": 1 } } }));
    let text: Vec<String> = lines.iter().map(Value::to_string).collect();
    let file = dir.join(format!("{id}.jsonl"));
    write(&file, &format!("{}\n", text.join("\n")))?;
    let last = NOW_MS.saturating_sub(minutes.saturating_sub(1).saturating_mul(60_000));
    std::fs::File::options()
        .write(true)
        .open(&file)
        .and_then(|f| {
            let when = SystemTime::UNIX_EPOCH
                .checked_add(Duration::from_millis(last))
                .ok_or_else(|| std::io::Error::other("a time out of range"))?;
            f.set_modified(when)
        })
        .map_err(|e| format!("{}: {e}", file.display()))
}

/// The rolled starter's fixture: session files under `home`, the app's records under `app`.
fn plant_rolled(name: &str) -> Res<PathBuf> {
    let fx = std::env::temp_dir().join(format!("fp-f1-{name}-{}", std::process::id()));
    if fx.exists() {
        std::fs::remove_dir_all(&fx).map_err(|e| format!("{}: {e}", fx.display()))?;
    }
    let repo = fx.join("repo");
    let cwd = repo.to_string_lossy().replace('\\', "/");
    write(&repo.join(".claude").join("settings.json"), "{}\n")?;
    write(&repo.join("library").join("INDEX.md"), "# index\n")?;
    std::fs::create_dir_all(repo.join(".claude").join("logs")).map_err(|e| e.to_string())?;
    let proj = fx
        .join("home")
        .join(".claude")
        .join("projects")
        .join("C--fx-repo");
    let records = fx
        .join("app")
        .join("Claude-Data")
        .join("claude_fx")
        .join("claude-code-sessions")
        .join("a1")
        .join("b1");
    session_file(&proj, S1, &[], true, 60, &cwd)?;
    session_file(&proj, S2, &[], false, 50, &cwd)?;
    session_file(&proj, O, &[], true, 48, &cwd)?;
    let record = |id: &str, by: Option<&str>, minutes: u64| {
        let created = NOW_MS.saturating_sub(minutes.saturating_mul(60_000));
        let mut r = json!({ "sessionId": local(id), "cliSessionId": id, "title": short(id), "createdAt": created,
                            "lastActivityAt": created.saturating_add(60_000), "isArchived": false });
        if let (Some(by), Some(o)) = (by, r.as_object_mut()) {
            o.insert("spawnedFrom".into(), json!({ "sessionId": local(by) }));
            o.insert(
                "startChain".into(),
                json!({ "firstSessionId": local(by), "depth": 1 }),
            );
        }
        r
    };
    let mut starter = record(S2, None, 60);
    if let Some(o) = starter.as_object_mut() {
        o.insert("priorCliSessionIds".into(), json!([S1]));
        o.insert(
            "priorCliSessionLeftAt".into(),
            json!({ S1: NOW_MS.saturating_sub(3_000_000) }),
        );
    }
    let mut apps = vec![(S2, starter), (O, record(O, None, 48))];
    for (k, kid) in KIDS.iter().enumerate() {
        let minutes = 45_u64.saturating_sub(u64::try_from(k).unwrap_or(0).saturating_mul(3));
        session_file(&proj, kid, &[S1], false, minutes, &cwd)?;
        apps.push((*kid, record(kid, Some(S2), minutes)));
    }
    session_file(&proj, K6, &[S2, S1], false, 28, &cwd)?;
    apps.push((K6, record(K6, Some(S2), 28)));
    session_file(&proj, G, &[O], false, 25, &cwd)?;
    apps.push((G, record(G, Some(S2), 25)));
    for (id, r) in apps {
        write(&records.join(format!("{}.json", local(id))), &r.to_string())?;
    }
    Ok(fx)
}

fn first_page_of(fx: &Path) -> Res<Vec<Value>> {
    let data = run_reader(fx);
    std::fs::remove_dir_all(fx).map_err(|e| format!("{}: {e}", fx.display()))?;
    data?
        .get("firstPage")
        .and_then(Value::as_array)
        .cloned()
        .ok_or_else(|| "the data has no firstPage".to_string())
}

#[test]
fn a_starter_rolled_onto_a_second_file_is_one_session_and_names_its_children() -> Res<()> {
    let page = first_page_of(&plant_rolled("rolled")?)?;
    let row = |id: &str| page.iter().find(|f| text(f, "id") == short(id));
    let mut faults = Vec::new();
    // the starter is one session of both files, the earlier first, standing at its current file
    match row(S2) {
        None => faults.push(format!("{}: not on the first page", short(S2))),
        Some(f) => {
            let files: Vec<&str> = f
                .get("files")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            let names = |id: &str| files.iter().position(|x| x.starts_with(&short(id)));
            if files.len() != 2 || names(S1) != Some(0) || names(S2) != Some(1) {
                faults.push(format!(
                    "the starter's files are {files:?}, the app record names {S1} then {S2}"
                ));
            }
        }
    }
    if row(S1).is_some() {
        faults.push(format!(
            "{}: the earlier file stands as a session of its own",
            short(S1)
        ));
    }
    let want = json!({ "kind": "session", "id": short(S2) });
    for kid in KIDS.iter().chain([&K6]) {
        let starter = row(kid)
            .and_then(|f| f.get("starter"))
            .cloned()
            .unwrap_or(Value::Null);
        if text(&starter, "how") != "recorded" || starter.get("value") != Some(&want) {
            faults.push(format!("{}: starter {starter}", short(kid)));
        }
    }
    if faults.is_empty() {
        Ok(())
    } else {
        Err(faults.join("; "))
    }
}

#[test]
fn a_launch_line_and_an_app_record_naming_different_sessions_still_disagree() -> Res<()> {
    let page = first_page_of(&plant_rolled("disagree")?)?;
    let starter = page
        .iter()
        .find(|f| text(f, "id") == short(G))
        .and_then(|f| f.get("starter"))
        .cloned()
        .ok_or("the guard child is not on the first page")?;
    let why = starter.get("why").cloned().unwrap_or(Value::Null);
    if text(&starter, "how") == "not known" && text(&why, "kind") == "records_disagree" {
        Ok(())
    } else {
        Err(format!("the guard child's starter is {starter}"))
    }
}

#[test]
fn a_starter_that_ran_the_day_before_is_given_with_its_own_starter() -> Res<()> {
    // P's starter H ran the day before: the page keeps H (read from its own file) with its own start, so the chain
    // from P to him is there for the picture, which decides what is on show
    let fx = plant("hidden")?;
    let data = run_reader(&fx);
    std::fs::remove_dir_all(&fx).map_err(|e| format!("{}: {e}", fx.display()))?;
    let data = data?;
    let page = data
        .get("firstPage")
        .and_then(Value::as_array)
        .ok_or("the data has no firstPage")?;
    let h = page
        .iter()
        .find(|f| text(f, "id") == short(H))
        .ok_or("the starter of the day before is not on the first page")?;
    let starter = h.get("starter").cloned().unwrap_or(Value::Null);
    if text(&starter, "how") == "recorded"
        && starter.get("value") == Some(&json!({ "kind": "you" }))
    {
        Ok(())
    } else {
        Err(format!("its own start is given as {starter}"))
    }
}

// ---- a starter the app moved onto a second file before the started session wrote again (ts-R3, tt2-0003, 9 Dec) ----
//
// The shapes of "orchestrate: session tool repair under the screen" on 9 Dec (ids and field names only): its line 1
// launch line names the starter's first file; a launch line written later names both files of the starter; its app
// record's `spawnedFrom` is the starter's app id. The starter's first file was last written the day before and opens
// with his typed message; its current file opens with compact, fork and launch entries naming the first file. The app
// holds two records with the starter's app id: the one written last (`cliSessionId` the current file,
// `priorCliSessionIds` the first) and an older copy in another folder (`cliSessionId` the first file). The started
// session in turn started one of its own (launch line and `spawnedFrom`). One more session has no record of a start.

/// The starter's first file (the day before) and current file.
const M1: &str = "a1a1a1a1-0000-4000-8000-0000000000a1";
const M2: &str = "a2a2a2a2-0000-4000-8000-0000000000a2";
/// The session the starter started, the one it started, and one with no record of a start.
const U: &str = "b1b1b1b1-0000-4000-8000-0000000000b1";
const V: &str = "b2b2b2b2-0000-4000-8000-0000000000b2";
const N: &str = "b3b3b3b3-0000-4000-8000-0000000000b3";

/// A launch line of `id` with entries `(starter, via)`; a launch entry names `id` as started.
fn derived(id: &str, entries: &[(&str, &str)]) -> Value {
    let list: Vec<Value> = entries
        .iter()
        .map(|(by, via)| {
            if *via == "launch" {
                json!({ "type": "claude_code_session", "id": by, "via": via, "started": id })
            } else {
                json!({ "type": "claude_code_session", "id": by, "via": via })
            }
        })
        .collect();
    json!({ "type": "derived-from", "v": 1, "sessionId": id, "sessions": list })
}

/// One session file: `head` lines, its title, its first message (typed by him when `typed`), one reply, `tail` lines;
/// dated `minutes` before now (or before the day-before time), its last write set to its reply.
fn moved_file(
    dir: &Path,
    id: &str,
    head: Vec<Value>,
    typed: bool,
    tail: Vec<Value>,
    (minutes, yesterday): (u64, bool),
    cwd: &str,
) -> Res<()> {
    let mut lines = head;
    lines.push(json!({ "type": "custom-title", "customTitle": short(id), "sessionId": id }));
    let mut first = json!({ "type": "user", "timestamp": at(minutes, yesterday)?, "sessionId": id, "cwd": cwd,
                            "uuid": format!("u-{}", short(id)), "message": { "role": "user", "content": "x" } });
    if typed && let Some(o) = first.as_object_mut() {
        o.insert("turnOrigin".into(), json!("human"));
    }
    lines.push(first);
    lines.push(json!({ "type": "assistant", "timestamp": at(minutes.saturating_sub(1), yesterday)?,
                       "sessionId": id, "cwd": cwd, "uuid": format!("a-{}", short(id)),
                       "message": { "id": format!("msg-{}", short(id)), "role": "assistant", "model": "m",
                                    "content": [{ "type": "text", "text": "y" }], "stop_reason": "end_turn",
                                    "usage": { "input_tokens": 1, "output_tokens": 1 } } }));
    lines.extend(tail);
    let text: Vec<String> = lines.iter().map(Value::to_string).collect();
    let file = dir.join(format!("{id}.jsonl"));
    write(&file, &format!("{}\n", text.join("\n")))?;
    let last = if yesterday { YESTERDAY_MS } else { NOW_MS }
        .saturating_sub(minutes.saturating_sub(1).saturating_mul(60_000));
    std::fs::File::options()
        .write(true)
        .open(&file)
        .and_then(|f| {
            let when = SystemTime::UNIX_EPOCH
                .checked_add(Duration::from_millis(last))
                .ok_or_else(|| std::io::Error::other("a time out of range"))?;
            f.set_modified(when)
        })
        .map_err(|e| format!("{}: {e}", file.display()))
}

/// The moved starter's fixture; the app's records only when `with_app`.
fn plant_moved(name: &str, with_app: bool) -> Res<PathBuf> {
    let fx = std::env::temp_dir().join(format!("fp-r3-{name}-{}", std::process::id()));
    if fx.exists() {
        std::fs::remove_dir_all(&fx).map_err(|e| format!("{}: {e}", fx.display()))?;
    }
    let repo = fx.join("repo");
    let cwd = repo.to_string_lossy().replace('\\', "/");
    write(&repo.join(".claude").join("settings.json"), "{}\n")?;
    write(&repo.join("library").join("INDEX.md"), "# index\n")?;
    std::fs::create_dir_all(repo.join(".claude").join("logs")).map_err(|e| e.to_string())?;
    let proj = fx
        .join("home")
        .join(".claude")
        .join("projects")
        .join("C--fx-repo");
    moved_file(&proj, M1, vec![], true, vec![], (90, true), &cwd)?;
    let rolled = derived(M2, &[(M1, "compact"), (M1, "fork"), (M1, "launch")]);
    moved_file(&proj, M2, vec![rolled], false, vec![], (50, false), &cwd)?;
    let later = derived(U, &[(M1, "launch"), (M2, "launch")]);
    moved_file(
        &proj,
        U,
        vec![derived(U, &[(M1, "launch")])],
        false,
        vec![later],
        (40, false),
        &cwd,
    )?;
    moved_file(
        &proj,
        V,
        vec![derived(V, &[(U, "launch")])],
        false,
        vec![],
        (30, false),
        &cwd,
    )?;
    moved_file(&proj, N, vec![], false, vec![], (20, false), &cwd)?;
    if with_app {
        let sessions = fx
            .join("app")
            .join("Claude-Data")
            .join("claude_fx")
            .join("claude-code-sessions");
        let record = |id: &str, by: Option<&str>, created: u64| {
            let mut r = json!({ "sessionId": local(id), "cliSessionId": id, "title": short(id), "createdAt": created,
                                "lastActivityAt": created.saturating_add(60_000), "isArchived": false });
            if let (Some(by), Some(o)) = (by, r.as_object_mut()) {
                o.insert("spawnedFrom".into(), json!({ "sessionId": local(by) }));
                o.insert(
                    "startChain".into(),
                    json!({ "firstSessionId": local(M2), "depth": 1 }),
                );
            }
            r
        };
        let mins = |m: u64| NOW_MS.saturating_sub(m.saturating_mul(60_000));
        // the older copy: the starter's app id with its first file, in a folder the app no longer writes
        let mut old = record(M2, None, YESTERDAY_MS.saturating_sub(5_400_000));
        if let Some(o) = old.as_object_mut() {
            o.insert("cliSessionId".into(), json!(M1));
            o.insert("lastAssistantCliSessionId".into(), json!(M1));
        }
        write(
            &sessions
                .join("a0")
                .join("b0")
                .join(format!("{}.json", local(M2))),
            &old.to_string(),
        )?;
        let mut now = record(M2, None, mins(55));
        if let Some(o) = now.as_object_mut() {
            o.insert("lastAssistantCliSessionId".into(), json!(M2));
            o.insert("priorCliSessionIds".into(), json!([M1]));
            o.insert("priorCliSessionLeftAt".into(), json!({ M1: mins(52) }));
        }
        let folder = sessions.join("a1").join("b1");
        write(
            &folder.join(format!("{}.json", local(M2))),
            &now.to_string(),
        )?;
        write(
            &folder.join(format!("{}.json", local(U))),
            &record(U, Some(M2), mins(40)).to_string(),
        )?;
        write(
            &folder.join(format!("{}.json", local(V))),
            &record(V, Some(U), mins(30)).to_string(),
        )?;
        write(
            &folder.join(format!("{}.json", local(N))),
            &record(N, None, mins(20)).to_string(),
        )?;
    }
    Ok(fx)
}

/// The first page's starter of `id`, as `(how, value or why)`.
fn starter_in(page: &[Value], id: &str) -> (String, Value) {
    let s = page
        .iter()
        .find(|f| text(f, "id") == short(id))
        .and_then(|f| f.get("starter"))
        .cloned()
        .unwrap_or(Value::Null);
    let shown = s
        .get("value")
        .or_else(|| s.get("why"))
        .cloned()
        .unwrap_or(Value::Null);
    (text(&s, "how").to_string(), shown)
}

#[test]
fn a_session_started_by_a_starter_the_app_moved_onto_a_second_file_names_it() -> Res<()> {
    let page = first_page_of(&plant_moved("app", true)?)?;
    let mut faults = Vec::new();
    let recorded = |id: &str| {
        (
            "recorded".to_string(),
            json!({ "kind": "session", "id": short(id) }),
        )
    };
    for (id, want) in [
        (U, recorded(M2)),
        (V, recorded(U)),
        (M2, ("recorded".to_string(), json!({ "kind": "you" }))),
    ] {
        let got = starter_in(&page, id);
        if got != want {
            faults.push(format!(
                "{}: starter {got:?}, the records say {want:?}",
                short(id)
            ));
        }
    }
    let files: Vec<String> = page
        .iter()
        .find(|f| text(f, "id") == short(M2))
        .and_then(|f| f.get("files"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|f| f.chars().take(8).collect())
        .collect();
    if files != [short(M1), short(M2)] {
        faults.push(format!(
            "the starter's files are {files:?}, its app record names {} then {}",
            short(M1),
            short(M2)
        ));
    }
    if page.iter().any(|f| text(f, "id") == short(M1)) {
        faults.push(format!(
            "{}: the first file stands as a session of its own",
            short(M1)
        ));
    }
    let (how, why) = starter_in(&page, N);
    if how != "not known" || text(&why, "kind") != "no_starter_record" {
        faults.push(format!(
            "{}: starter {how} {why}, no record names one",
            short(N)
        ));
    }
    if faults.is_empty() {
        Ok(())
    } else {
        Err(faults.join("; "))
    }
}

#[test]
fn without_the_apps_records_the_launch_lines_still_name_the_starters() -> Res<()> {
    let page = first_page_of(&plant_moved("no-app", false)?)?;
    let mut faults = Vec::new();
    for (id, by) in [(U, M1), (V, U)] {
        let got = starter_in(&page, id);
        let want = (
            "recorded".to_string(),
            json!({ "kind": "session", "id": short(by) }),
        );
        if got != want {
            faults.push(format!(
                "{}: starter {got:?}, its launch line says {want:?}",
                short(id)
            ));
        }
    }
    let (how, why) = starter_in(&page, N);
    if how != "not known" || text(&why, "kind") != "no_starter_record" {
        faults.push(format!(
            "{}: starter {how} {why}, no record names one",
            short(N)
        ));
    }
    if faults.is_empty() {
        Ok(())
    } else {
        Err(faults.join("; "))
    }
}
