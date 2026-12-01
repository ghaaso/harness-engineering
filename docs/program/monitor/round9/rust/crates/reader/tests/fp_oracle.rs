//! fp-R6b's oracle (PLAN.md step 5.8; SRS R-031 as changed, R-033, R-052, R-090; the reader half of C-090, C-035):
//! the reader program, run on the fixture `C:/rust-work/fixtures/20261201T1802Z-fp` with the arguments the data checks
//! give it (`--now --home --repo --logs`, no `--app-data`), reads the session files and the app's records under the
//! fixture's home and prints the page's data. Its first page (every session's files, starter, take-over and status,
//! with how each is known and, for a recorded fact, the kind of place it rests on) equals the approved picture's
//! `build.mjs` as `checks/first-page-oracle.mjs` ran it on the same fixture with the same fixed now (`facts.json`),
//! judged as `checks/first-page-data.mjs` judges (`compare(.., { places: true })`). The read changes no file of the
//! fixture.
//!
//! The oracle folder is `FP_ORACLE`, else the frozen `C:/rust-work/oracle/first-page-20261201T1802Z`; with neither
//! present the tests fail, they do not skip. The program runs once for the tests that judge its output.

use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::SystemTime;

type Res<T> = Result<T, String>;

const FROZEN: &str = "C:/rust-work/oracle/first-page-20261201T1802Z";

struct Oracle {
    facts: Value,
    fixture: PathBuf,
    /// "Now" as `run.json` writes it (epoch ms), passed to the program as it is.
    now_text: String,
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
    let now = run.get("now").ok_or("run.json has no now")?;
    Ok(Oracle {
        facts: read("facts.json")?,
        fixture: PathBuf::from(text(&run, "fixture")),
        now_text: now.to_string(),
        now: now.as_f64().ok_or("run.json's now is not a number")?,
    })
}

fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or_default()
}

fn list<'a>(v: &'a Value, k: &str) -> Res<&'a Vec<Value>> {
    v.get(k)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("no list {k}"))
}

/// Every file under `dir` with its length and time of last change: what a write would change.
type Tree = BTreeMap<PathBuf, (u64, Option<SystemTime>)>;

fn tree(dir: &Path, out: &mut Tree) -> Res<()> {
    let listing = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in listing {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let meta = entry
            .metadata()
            .map_err(|e| format!("{}: {e}", entry.path().display()))?;
        if meta.is_dir() {
            tree(&entry.path(), out)?;
        } else {
            out.insert(entry.path(), (meta.len(), meta.modified().ok()));
        }
    }
    Ok(())
}

/// One run of the program on the fixture: its output, and the fixture's files before and after.
struct Run {
    out: Value,
    before: Tree,
    after: Tree,
}

/// The program as the data checks run it (`targets.json` `build.readerCmd`), with `extra` arguments after.
fn run_program(o: &Oracle, extra: &[&str]) -> Res<Value> {
    let fx = &o.fixture;
    let output = Command::new(env!("CARGO_BIN_EXE_reader"))
        .arg("--now")
        .arg(&o.now_text)
        .arg("--home")
        .arg(fx.join("home"))
        .arg("--repo")
        .arg(fx.join("repo"))
        .arg("--logs")
        .arg(fx.join("repo").join(".claude").join("logs"))
        .args(extra)
        .output()
        .map_err(|e| format!("the reader did not start: {e}"))?;
    let err = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() || err.contains("panicked at") {
        return Err(format!("the reader failed ({}): {err}", output.status));
    }
    serde_json::from_slice(&output.stdout).map_err(|e| format!("the reader printed no JSON: {e}"))
}

fn the_run() -> Res<&'static (Oracle, Run)> {
    static RUN: OnceLock<Res<(Oracle, Run)>> = OnceLock::new();
    RUN.get_or_init(|| {
        let o = load()?;
        let mut before = Tree::new();
        tree(&o.fixture, &mut before)?;
        let out = run_program(&o, &[])?;
        let mut after = Tree::new();
        tree(&o.fixture, &mut after)?;
        Ok((o, Run { out, before, after }))
    })
    .as_ref()
    .map_err(Clone::clone)
}

/// What a `Known` says over JSON, without where: how, the value's name and, when worked out, the rule (as
/// `first-page-data.mjs` `keyOf`).
fn key_of(k: Option<&Value>) -> String {
    let Some(k) = k.filter(|k| !k.is_null()) else {
        return "absent".to_string();
    };
    let how = text(k, "how");
    if how == "not known" {
        return how.to_string();
    }
    let value = k.get("value").unwrap_or(&Value::Null);
    let name = match value {
        Value::Object(_) if text(value, "kind") == "session" => {
            format!("session {}", text(value, "id"))
        }
        Value::Object(_) => text(value, "kind").to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    if how == "worked out" {
        format!("{how} | {name} | {}", text(k, "rule"))
    } else {
        format!("{how} | {name}")
    }
}

/// The kind of place a recorded `Known` rests on.
fn place_of(k: Option<&Value>) -> Option<&str> {
    k.filter(|k| text(k, "how") == "recorded")
        .and_then(|k| k.get("place"))
        .and_then(|p| p.get("kind"))
        .and_then(Value::as_str)
}

/// The oracle's starter in the words of `key_of`, and the kind of place its record's words name
/// (`first-page-data.mjs` `starterKnown` and `placeNamed`).
fn oracle_starter(f: &Value) -> Res<(String, Option<&'static str>)> {
    let (how, record) = (text(f, "how"), text(f, "record"));
    if how == "not known" {
        return Ok((how.to_string(), None));
    }
    let name = match text(f, "kind") {
        "you" => "you".to_string(),
        "session" if !text(f, "by").is_empty() => format!("session {}", text(f, "by")),
        other => return Err(format!("starter kind {other:?}")),
    };
    match how {
        "recorded" => {
            let place = if text(f, "kind") == "you"
                && record.contains("first message is marked as typed by you")
            {
                "session_line"
            } else if record.contains("launch record in its own file") {
                if record.contains("app's record of the session agrees") {
                    "both"
                } else {
                    "session_line"
                }
            } else {
                return Err(format!(
                    "a recorded starter whose record names no known place: {record:?}"
                ));
            };
            Ok((format!("recorded | {name}"), Some(place)))
        }
        "worked out" => Ok((format!("worked out | {name} | {}", text(f, "rule")), None)),
        other => Err(format!("starter how {other:?}")),
    }
}

/// The oracle's status in the words of `key_of`, and the kind of place a recorded one rests on.
fn oracle_status(f: &Value) -> Res<(String, Option<&'static str>)> {
    match text(f, "how") {
        "not known" => Ok(("not known".to_string(), None)),
        "recorded"
            if text(f, "rule") == "archived"
                && text(f, "record").contains("archived in the app") =>
        {
            Ok((
                format!("recorded | {}", text(f, "word")),
                Some("app_record"),
            ))
        }
        "worked out" => Ok((
            format!("worked out | {} | {}", text(f, "word"), text(f, "rule")),
            None,
        )),
        other => Err(format!("status how {other:?} rule {:?}", text(f, "rule"))),
    }
}

/// Every difference between the program's first-page session and the oracle's row.
fn differences(got: &Value, row: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if got.get("files") != row.get("files") {
        out.push(format!(
            "files: reader {:?}, oracle {:?}",
            got.get("files"),
            row.get("files")
        ));
    }
    for (field, want) in [
        ("starter", row.get("starter").map(oracle_starter)),
        ("status", row.get("status").map(oracle_status)),
    ] {
        match want {
            Some(Ok((key, place))) => {
                let have = got.get(field);
                if key_of(have) != key {
                    out.push(format!("{field}: reader {}, oracle {key}", key_of(have)));
                } else if place.is_some() && place_of(have) != place {
                    out.push(format!(
                        "{field} place: reader {:?}, oracle {place:?}",
                        place_of(have)
                    ));
                }
            }
            Some(Err(e)) => out.push(format!("{field}: the oracle's {e}")),
            None => out.push(format!("{field}: the oracle has none")),
        }
    }
    let want = row
        .get("tookOverFrom")
        .filter(|t| !t.is_null())
        .map(|t| format!("{} | {}", text(t, "from"), text(t, "rule")));
    let have = got
        .get("takes")
        .filter(|t| !t.is_null())
        .map(|t| format!("{} | {}", text(t, "from"), text(t, "rule")));
    if have != want {
        out.push(format!("take-over: reader {have:?}, oracle {want:?}"));
    }
    out
}

fn verdict(wrong: &[String], of: usize) -> Res<()> {
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} differences over {of} sessions:\n{}",
            wrong.len(),
            wrong.join("\n")
        ))
    }
}

#[test]
fn the_programs_first_page_equals_the_oracle_for_every_session() -> Res<()> {
    let (o, run) = the_run()?;
    let rows = list(&o.facts, "sessions")?;
    let page = list(&run.out, "firstPage")?;
    let got: HashMap<&str, &Value> = page.iter().map(|f| (text(f, "id"), f)).collect();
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
        page.iter()
            .map(|f| text(f, "id"))
            .filter(|id| !want.contains(id))
            .map(|id| format!("{id}: not in the oracle")),
    );
    if page.len() != rows.len() {
        wrong.push(format!(
            "{} sessions, the oracle {}",
            page.len(),
            rows.len()
        ));
    }
    verdict(&wrong, rows.len())
}

#[test]
fn every_page_session_on_the_first_page_carries_its_starter_and_status() -> Res<()> {
    let (_, run) = the_run()?;
    let page: HashMap<&str, &Value> = list(&run.out, "firstPage")?
        .iter()
        .map(|f| (text(f, "id"), f))
        .collect();
    let sessions = list(&run.out, "sessions")?;
    let mut wrong = Vec::new();
    let mut matched = 0usize;
    for s in sessions {
        let id = text(s, "id");
        if s.get("parent").is_some() {
            wrong.push(format!("{id}: still carries a parent"));
        }
        if let Some(f) = page.get(id) {
            matched = matched.saturating_add(1);
            for field in ["starter", "status"] {
                if s.get(field) != f.get(field) {
                    wrong.push(format!(
                        "{id}: {field} {:?} on the page, {:?} on the first page",
                        s.get(field),
                        f.get(field)
                    ));
                }
            }
        }
    }
    if matched == 0 {
        wrong.push("no page session is on the first page".to_string());
    }
    verdict(&wrong, sessions.len())
}

#[test]
fn the_two_status_times_equal_the_oracles() -> Res<()> {
    let (o, run) = the_run()?;
    let p = o
        .facts
        .pointer("/counts/params")
        .ok_or("facts.json has no params")?;
    let want = (
        p.get("G_minutes").and_then(Value::as_f64),
        p.get("X_minutes").and_then(Value::as_f64),
    );
    let have = (
        run.out
            .pointer("/statusTimes/inTurn/minutes")
            .and_then(Value::as_f64),
        run.out
            .pointer("/statusTimes/pickedUp/minutes")
            .and_then(Value::as_f64),
    );
    if have == want && want.0.is_some() && want.1.is_some() {
        Ok(())
    } else {
        Err(format!("times: reader {have:?}, oracle {want:?}"))
    }
}

#[test]
fn every_first_page_session_has_its_status_changes_in_time_order_up_to_now() -> Res<()> {
    let (o, run) = the_run()?;
    let page = list(&run.out, "firstPage")?;
    let mut wrong = Vec::new();
    for f in page {
        let id = text(f, "id");
        let changes = list(f, "changes")?;
        let times: Vec<Option<f64>> = changes
            .iter()
            .map(|c| c.get("fromMs").and_then(Value::as_f64))
            .collect();
        let in_order = times
            .windows(2)
            .all(|w| matches!(w, [Some(a), Some(b)] if a < b));
        let up_to_now = times.iter().all(|t| t.is_some_and(|t| t <= o.now));
        let with_how = changes
            .iter()
            .all(|c| c.pointer("/status/how").and_then(Value::as_str).is_some());
        if changes.is_empty() || !in_order || !up_to_now || !with_how {
            wrong.push(format!(
                "{id}: {} changes, in order {in_order}, up to now {up_to_now}, each with how {with_how}",
                changes.len()
            ));
        }
    }
    verdict(&wrong, page.len())
}

#[test]
fn no_file_of_the_fixture_is_changed_by_the_read() -> Res<()> {
    let (_, run) = the_run()?;
    let changed: Vec<String> = run
        .before
        .iter()
        .filter(|(p, m)| run.after.get(*p) != Some(*m))
        .chain(
            run.after
                .iter()
                .filter(|(p, _)| !run.before.contains_key(*p)),
        )
        .map(|(p, _)| p.display().to_string())
        .collect();
    if changed.is_empty() && !run.before.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} of {} fixture files changed, added or removed: {:?}",
            changed.len(),
            run.before.len(),
            changed.iter().take(5).collect::<Vec<_>>()
        ))
    }
}

/// Whether any fact under `v` rests on the app's records.
fn rests_on_an_app_record(v: &Value) -> bool {
    match v {
        Value::Object(m) => {
            matches!(
                m.get("kind").and_then(Value::as_str),
                Some("app_record" | "both")
            ) || m.values().any(rests_on_an_app_record)
        }
        Value::Array(a) => a.iter().any(rests_on_an_app_record),
        _ => false,
    }
}

#[test]
fn the_app_data_folder_given_is_the_only_one_whose_records_are_read() -> Res<()> {
    let (o, run) = the_run()?;
    // the fixture's repository holds no app records: given as the folder, no fact may rest on one
    let none = o.fixture.join("repo");
    if none.join("Claude-Data").exists() {
        return Err(format!(
            "{} holds app records: the test needs a folder without",
            none.display()
        ));
    }
    let arg = none.to_string_lossy().into_owned();
    let without = run_program(o, &["--app-data", &arg])?;
    let page = list(&without, "firstPage")?;
    let by_default = rests_on_an_app_record(run.out.get("firstPage").unwrap_or(&Value::Null));
    if !page.is_empty() && !rests_on_an_app_record(&without) && by_default {
        Ok(())
    } else {
        Err(format!(
            "{} first-page sessions; with no records a fact rests on one: {}; by default one does: {by_default}",
            page.len(),
            rests_on_an_app_record(&without)
        ))
    }
}

// ---- C-090's planted H4 (fp-R7, PLAN.md step 8.1): a session with no dated record is kept, its status not known --------

/// H4 of `checks/truth.mjs` (`PLANTED.H4`, short id): the starter of S4, whose file holds no dated record at all.
const H4: &str = "e8e8e8e8";

/// The planted fixture of C-090, written by the check itself (`truth.mjs --planted`) into a new folder; the expected
/// value is the check's rule, never the new code's (FM-01). `tag` names the folder, one per test (they run at once).
fn plant(tag: &str) -> Res<Oracle> {
    let truth = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../migration/checks/truth.mjs");
    let dir = std::env::temp_dir().join(format!("{tag}-planted-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let made = Command::new("node")
        .arg(&truth)
        .arg("--planted")
        .arg(&dir)
        .output()
        .map_err(|e| format!("node did not start for {}: {e}", truth.display()))?;
    if !made.status.success() {
        return Err(format!(
            "truth.mjs --planted failed: {}",
            String::from_utf8_lossy(&made.stdout)
        ));
    }
    let p = dir.join("fixture.json");
    let fixture: Value = std::fs::read_to_string(&p)
        .map_err(|e| format!("{}: {e}", p.display()))
        .and_then(|t| serde_json::from_str(&t).map_err(|e| format!("{}: {e}", p.display())))?;
    let now = fixture.get("now").ok_or("fixture.json has no now")?;
    let o = Oracle {
        facts: Value::Null,
        fixture: dir,
        now_text: now.to_string(),
        now: now.as_f64().ok_or("fixture.json's now is not a number")?,
    };
    Ok(o)
}

#[test]
fn the_planted_session_h4_with_no_dated_record_is_kept_with_its_status_not_known() -> Res<()> {
    let o = plant("fp-r7")?;
    let out = run_program(&o, &[]);
    std::fs::remove_dir_all(&o.fixture).map_err(|e| format!("{}: {e}", o.fixture.display()))?;
    let out = out?;
    let page = list(&out, "firstPage")?;
    let Some(h4) = page.iter().find(|f| text(f, "id") == H4) else {
        return Err(format!(
            "{H4} (no dated record) is dropped: the first page holds {:?}",
            page.iter().map(|f| text(f, "id")).collect::<Vec<_>>()
        ));
    };
    let mut wrong = Vec::new();
    let status = h4.get("status");
    if key_of(status) != "not known" || status.and_then(|s| s.get("value")).is_some() {
        wrong.push(format!("status now {status:?}"));
    }
    let changes = list(h4, "changes")?;
    for c in changes {
        let s = c.get("status");
        if key_of(s) != "not known" || s.and_then(|s| s.get("value")).is_some() {
            wrong.push(format!("status from {:?}: {s:?}", c.get("fromMs")));
        }
    }
    if changes.is_empty() {
        wrong.push("no status over the day".to_string());
    }
    verdict(
        &wrong
            .iter()
            .map(|w| format!("{H4}: {w}"))
            .collect::<Vec<_>>(),
        1,
    )
}

// ---- C-090's planted H4 in the converted sessions (fp-R8, PLAN.md step 8.4) --------------------------------------------

/// The converter keeps H4 (no dated record): its last activity is not known, and the shown filter may not read that as
/// 0, a time before today (the filter that did dropped it from `sessions`). Its status is not known and its start and
/// end are no time and not open: neither key is written, and `times` says not known (fp-R9). As C-090's reader half
/// judges `sessions`.
#[test]
fn h4_is_in_the_converted_sessions_with_its_times_and_status_not_known() -> Res<()> {
    let o = plant("fp-r8")?;
    let out = run_program(&o, &[]);
    std::fs::remove_dir_all(&o.fixture).map_err(|e| format!("{}: {e}", o.fixture.display()))?;
    let out = out?;
    let sessions = list(&out, "sessions")?;
    let Some(h4) = sessions.iter().find(|s| text(s, "id").starts_with(H4)) else {
        return Err(format!(
            "{H4} (no dated record) is not in the converted sessions: they hold {:?}",
            sessions.iter().map(|s| text(s, "id")).collect::<Vec<_>>()
        ));
    };
    let mut wrong = Vec::new();
    let status = h4.get("status");
    if key_of(status) != "not known" || status.and_then(|s| s.get("value")).is_some() {
        wrong.push(format!("status {status:?}"));
    }
    // fp-R9: no start and no end at all (`end: null` is read as open), and `times` says not known
    for k in ["start", "end"] {
        if let Some(v) = h4.get(k) {
            wrong.push(format!(
                "{k} given as {v}: not known is neither a time nor open"
            ));
        }
    }
    let times = h4.get("times");
    if key_of(times) != "not known" || times.and_then(|t| t.get("value")).is_some() {
        wrong.push(format!("times {times:?}, not \"not known\""));
    }
    verdict(
        &wrong
            .iter()
            .map(|w| format!("{H4}: {w}"))
            .collect::<Vec<_>>(),
        1,
    )
}

/// fp-R9: on the real fixture every converted session has a dated record, so each keeps today's `start` and `end` and
/// carries no `times`: the not-known form is written only where the times are not known.
#[test]
fn every_session_of_the_fixture_keeps_its_start_and_end() -> Res<()> {
    let (_, run) = the_run()?;
    let sessions = list(&run.out, "sessions")?;
    let wrong: Vec<String> = sessions
        .iter()
        .filter(|s| {
            !s.get("start").is_some_and(Value::is_number)
                || s.get("end").is_none()
                || s.get("times").is_some()
        })
        .map(|s| text(s, "id").to_string())
        .collect();
    verdict(&wrong, sessions.len())
}
