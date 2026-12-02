//! fp-R5a's oracle (PLAN.md step 5.5; SRS R-092, R-090, R-027): the two times and every session's status now, worked
//! out by the reader's rules (`reader::status`), equal the approved picture's `build.mjs` section 4 as
//! `checks/first-page-oracle.mjs` ran it on the fixture `C:/rust-work/fixtures/20261201T1802Z-fp` with its fixed now.
//!
//! The rules' inputs (`StatusFacts`) are made here from the oracle's own `measured.json` (what `measure.mjs` read of each
//! session file and app record) and from the starters and take-overs of its `facts.json`, joined per session as
//! `build.mjs` section 1 joins a session's files. Only the outputs are compared: each status (word, how it is known,
//! the rule or the record's key) and the two times with their sample sizes. Reading those inputs from the files
//! themselves is the wiring unit's work (fp-R6a), not this one's.
//!
//! The oracle folder is `FP_ORACLE`, else the frozen `C:/rust-work/oracle/first-page-20261201T1802Z`; with neither
//! present the tests fail, they do not skip.
//!
//! fp-K3's oracle (PLAN.md step 9.0; the audit's B3, his point 10): a record another session writes while the read runs
//! (dated after the time the read was made) changes no status at the read, and two reads of the same files give the
//! same words.

use reader::status::{Ask, HelperSpan, StatusFacts, status_at, times};
use serde_json::Value;
use std::path::{Path, PathBuf};
use truth::{AppField, Known, Place, Rule, Status, Why};

/// The frozen first-page oracle (fp-B1's record).
const FROZEN: &str = "C:/rust-work/oracle/first-page-20261201T1802Z";
const MIN_MS: f64 = 60_000.0;

struct Oracle {
    measured: Value,
    facts: Value,
    /// The fixture's session folder, where `build.mjs` reads a starter that is not among the day's sessions.
    sessions_dir: PathBuf,
    now: f64,
}

fn load() -> Result<Oracle, String> {
    let dir = std::env::var_os("FP_ORACLE").map_or_else(|| PathBuf::from(FROZEN), PathBuf::from);
    let read = |name: &str| -> Result<Value, String> {
        let p = dir.join(name);
        let text = std::fs::read_to_string(&p).map_err(|e| {
            format!(
                "{}: {e} (run checks/first-page-oracle.mjs on the fixture and set FP_ORACLE)",
                p.display()
            )
        })?;
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))
    };
    let measured = read("measured.json")?;
    let facts = read("facts.json")?;
    let run = read("run.json")?;
    let fixture = run
        .get("fixture")
        .and_then(Value::as_str)
        .ok_or("run.json names no fixture")?;
    let folder = run
        .get("folder")
        .and_then(Value::as_str)
        .ok_or("run.json names no folder")?;
    let now = measured
        .get("now")
        .and_then(Value::as_f64)
        .ok_or("measured.json has no now")?;
    let sessions_dir = Path::new(fixture)
        .join("home")
        .join(".claude")
        .join("projects")
        .join(folder);
    Ok(Oracle {
        measured,
        facts,
        sessions_dir,
        now,
    })
}

/// `v[k] || 0` for a number.
fn num(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}

fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or_default()
}

fn list<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

fn max(xs: impl IntoIterator<Item = f64>) -> f64 {
    xs.into_iter().fold(0.0, f64::max)
}

fn app_place(app: &Value, field: AppField) -> Place {
    Place::AppRecord {
        file: format!("{}.json", text(app, "local")),
        field,
    }
}

/// One session as `build.mjs` sections 1 and 4 read it: its files joined, the rule inputs gathered.
struct Joined {
    id: String,
    facts: StatusFacts,
}

/// A session of the day: its files (short ids, first then last) from `facts.json`, read in `measured.json`.
fn joined_today(o: &Oracle, row: &Value) -> Result<StatusFacts, String> {
    let all = list(&o.measured, "sessions");
    let mut files = Vec::new();
    for s in list(row, "files") {
        let short = s.as_str().unwrap_or_default();
        files.push(
            all.iter()
                .find(|f| text(f, "s") == short)
                .ok_or_else(|| format!("file {short} not in measured.json"))?,
        );
    }
    let (Some(first), Some(last)) = (files.first().copied(), files.last().copied()) else {
        return Err(format!("{} has no file", text(row, "id")));
    };
    let app = last.get("app").filter(|a| !a.is_null());
    let t0 = app.map_or(0.0, |a| num(a, "createdAt"));
    let t1 = max(files.iter().map(|f| num(f, "t1")));
    let last_rec = if num(last, "lastT") == 0.0 {
        num(last, "t1")
    } else {
        num(last, "lastT")
    };
    let wrap = [last, first]
        .into_iter()
        .find_map(|f| f.get("wrap").filter(|w| truthy(Some(w))));
    let mut facts = StatusFacts {
        id: text(last, "id").to_string(),
        start_ms: if t0 == 0.0 { num(first, "t0") } else { t0 },
        turn_open: truthy(last.get("turnOpen")),
        last: (t1 != 0.0).then(|| {
            (
                t1,
                Place::SessionLine {
                    file: text(last, "id").to_string(),
                    line: 0,
                },
            )
        }),
        last_human_ms: max(files
            .iter()
            .flat_map(|f| list(f, "humans"))
            .filter_map(Value::as_f64)),
        helpers: files
            .iter()
            .flat_map(|f| list(f, "helpers"))
            .map(|h| HelperSpan {
                last_ms: num(h, "t1"),
                finished: truthy(h.get("finished")),
            })
            .collect(),
        pauses_ms: files
            .iter()
            .flat_map(|f| list(f, "pauses"))
            .filter_map(Value::as_f64)
            .map(|m| m * MIN_MS)
            .collect(),
        ..StatusFacts::default()
    };
    app_facts(&mut facts, app, wrap, last_rec, text(last, "id"));
    Ok(facts)
}

/// A starter that is not among the day's sessions, read from its own file as `build.mjs` `readHidden` reads it.
fn joined_hidden(o: &Oracle, row: &Value) -> Result<StatusFacts, String> {
    let short = text(row, "id");
    let dir = std::fs::read_dir(&o.sessions_dir)
        .map_err(|e| format!("{}: {e}", o.sessions_dir.display()))?;
    let name = dir
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|n| n.starts_with(short) && n.ends_with(".jsonl"))
        .ok_or_else(|| format!("no file for the hidden session {short}"))?;
    let id = name.trim_end_matches(".jsonl").to_string();
    let raw =
        std::fs::read_to_string(o.sessions_dir.join(&name)).map_err(|e| format!("{name}: {e}"))?;
    let (mut t0, mut t1) = (0.0, 0.0_f64);
    for line in raw.lines() {
        let t = serde_json::from_str::<Value>(line)
            .ok()
            .and_then(|v| {
                v.get("timestamp")
                    .and_then(Value::as_str)
                    .map(reader::js::parse_time)
            })
            .filter(|t| *t != 0.0 && !t.is_nan());
        if let Some(t) = t {
            if t0 == 0.0 {
                t0 = t;
            }
            t1 = t1.max(t);
        }
    }
    let app = list(&o.measured, "app")
        .iter()
        .find(|a| text(a, "cli") == id);
    let mut facts = StatusFacts {
        id: id.clone(),
        start_ms: t0,
        last: (t1 != 0.0).then(|| {
            (
                t1,
                Place::SessionLine {
                    file: id.clone(),
                    line: 0,
                },
            )
        }),
        ..StatusFacts::default()
    };
    app_facts(&mut facts, app, None, t1, &id);
    Ok(facts)
}

/// The facts from the app's record and the closing report: the question asked, archived, said done.
fn app_facts(
    facts: &mut StatusFacts,
    app: Option<&Value>,
    wrap: Option<&Value>,
    last_rec: f64,
    file: &str,
) {
    let edge = app.map_or(0.0, |a| num(a, "lastTurnEdgeAt"));
    let edge = if edge == 0.0 { last_rec } else { edge };
    let post = app.and_then(|a| a.get("post")).filter(|p| !p.is_null());
    let category = post.map_or("", |p| text(p, "status_category"));
    // build.mjs takes the closing report's question when he has not answered it, else the app summary's.
    let by_report = wrap.filter(|w| !text(w, "ask").is_empty()).map(|w| Ask {
        at_ms: num(w, "t"),
        words: text(w, "ask").to_string(),
        place: Place::SessionLine {
            file: file.to_string(),
            line: 0,
        },
    });
    let by_summary = app
        .zip(post)
        .filter(|(_, p)| category == "blocked" && truthy(p.get("needs_action")))
        .map(|(a, p)| Ask {
            at_ms: edge,
            words: text(p, "needs_action").to_string(),
            place: app_place(a, AppField::PostTurnSummary),
        });
    let human = facts.last_human_ms;
    facts.ask = match (by_report, by_summary) {
        (Some(r), _) if human < r.at_ms => Some(r),
        (_, Some(s)) if human < s.at_ms => Some(s),
        (r, s) => r.or(s),
    };
    if let Some(a) = app {
        if truthy(a.get("archived")) {
            facts.archived = Some((num(a, "archAt"), app_place(a, AppField::IsArchived)));
        }
        if category == "completed" {
            facts.said_done = Some((edge, app_place(a, AppField::PostTurnSummary)));
        }
    }
}

/// Every session of `facts.json`, in its order, with starters, children and take-overs as indices.
fn sessions(o: &Oracle) -> Result<Vec<Joined>, String> {
    let rows = list(&o.facts, "sessions");
    let mut out = Vec::new();
    for row in rows {
        let facts = if truthy(row.get("today")) {
            joined_today(o, row)?
        } else {
            joined_hidden(o, row)?
        };
        out.push(Joined {
            id: text(row, "id").to_string(),
            facts,
        });
    }
    let index = |id: &str| out.iter().position(|j| j.id == id);
    let mut links = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let starter = row
            .get("starter")
            .filter(|s| text(s, "kind") == "session")
            .map(|s| text(s, "by"));
        let from = row.get("tookOverFrom").map(|t| text(t, "from"));
        links.push((i, starter.and_then(index), from.and_then(index)));
    }
    for (i, starter, from) in links {
        if let Some(p) = starter {
            if let Some(j) = out.get_mut(i) {
                j.facts.starter = Some(p);
            }
            if let Some(parent) = out.get_mut(p) {
                parent.facts.children.push(i);
            }
        }
        if let Some(f) = from {
            // build.mjs: the earliest session (by start) that took the job over.
            let start_of = |n: usize| out.get(n).map_or(f64::NAN, |j| j.facts.start_ms);
            let current = out.get(f).and_then(|src| src.facts.taken_by);
            let earlier = current.is_none_or(|t| start_of(i) < start_of(t));
            if let (true, Some(src)) = (earlier, out.get_mut(f)) {
                src.facts.taken_by = Some(i);
            }
        }
    }
    // The in-turn silences: measure.mjs keeps the twelve longest and the count of those over a minute; the rest stand
    // as silences of 61 s (over a minute, shorter than the twelfth), which leaves the third longest and the count.
    let stats = o
        .measured
        .get("gapStats")
        .ok_or("measured.json has no gapStats")?;
    let top: Vec<f64> = list(stats, "top")
        .iter()
        .filter_map(|g| g.get(0).and_then(Value::as_f64))
        .map(|m| m * MIN_MS)
        .collect();
    let over = stats.get("over1min").and_then(Value::as_u64).unwrap_or(0);
    let rest = over.saturating_sub(u64::try_from(top.len()).unwrap_or(u64::MAX));
    if let Some(j) = out.first_mut() {
        j.facts.silences_ms = top;
        j.facts.silences_ms.extend((0..rest).map(|_| 61_000.0));
    }
    Ok(out)
}

/// (word, how, rule or the record's key) of a status, in the words of `facts.json`.
fn describe(k: &Known<Status>) -> (String, String, String) {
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

fn facts_of(list: &[Joined]) -> Vec<StatusFacts> {
    list.iter().map(|j| j.facts.clone()).collect()
}

/// The sample size in a basis line of facts.json: the number after "of the ".
fn sample_in(basis: &str) -> Option<u64> {
    let rest = basis.split("of the ").nth(1)?;
    rest.split(' ').next()?.parse().ok()
}

#[test]
fn the_two_times_and_their_samples_equal_build_mjs_on_the_fixture() -> Result<(), String> {
    let o = load()?;
    let got = times(&facts_of(&sessions(&o)?));
    let p = o
        .facts
        .get("counts")
        .and_then(|c| c.get("params"))
        .ok_or("facts.json has no params")?;
    let want = (
        num(p, "G_minutes"),
        sample_in(text(p, "G_basis")),
        num(p, "X_minutes"),
        sample_in(text(p, "X_basis")),
    );
    let have = (
        got.in_turn.minutes,
        Some(got.in_turn.samples),
        got.picked_up.minutes,
        Some(got.picked_up.samples),
    );
    if have == want {
        Ok(())
    } else {
        Err(format!("times: reader {have:?}, build.mjs {want:?}"))
    }
}

#[test]
fn every_status_now_equals_build_mjs_on_the_fixture() -> Result<(), String> {
    let o = load()?;
    let list = sessions(&o)?;
    let facts = facts_of(&list);
    let got = status_at(&facts, &times(&facts), o.now, o.now);
    let rows = self::list(&o.facts, "sessions");
    if got.len() != rows.len() || rows.is_empty() {
        return Err(format!(
            "{} statuses for {} sessions",
            got.len(),
            rows.len()
        ));
    }
    let mut diffs = Vec::new();
    for ((row, k), j) in rows.iter().zip(&got).zip(&list) {
        let st = row
            .get("status")
            .ok_or("a session without status in facts.json")?;
        let want = (
            text(st, "word").to_string(),
            text(st, "how").to_string(),
            text(st, "rule").to_string(),
        );
        let have = describe(k);
        if have != want {
            diffs.push(format!("{}: reader {have:?}, build.mjs {want:?}", j.id));
        }
    }
    if diffs.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} of {} differ:\n{}",
            diffs.len(),
            rows.len(),
            diffs.join("\n")
        ))
    }
}

#[test]
fn the_planted_session_with_no_record_is_not_known() -> Result<(), String> {
    let o = load()?;
    let mut facts = facts_of(&sessions(&o)?);
    facts.push(StatusFacts {
        id: "planted-status-not-known".to_string(),
        start_ms: o.now,
        ..StatusFacts::default()
    });
    let got = status_at(&facts, &times(&facts), o.now, o.now);
    match got.last() {
        Some(Known::NotKnown { why: Why::NoRecord }) => Ok(()),
        other => Err(format!("the planted session gave {other:?}")),
    }
}

#[test]
fn six_hours_before_the_read_no_status_rests_on_the_summary_or_the_archive_flag()
-> Result<(), String> {
    let o = load()?;
    let list = sessions(&o)?;
    let facts = facts_of(&list);
    let at = o.now - 360.0 * MIN_MS;
    let got = status_at(&facts, &times(&facts), at, o.now);
    let mut wrong = Vec::new();
    for (k, f) in got.iter().zip(&facts) {
        // fp1-0023: the summary and archive flag are dated records (R-028): wrong only when dated after `at` or undated
        let rests_on = match k {
            Known::Recorded {
                place: Place::AppRecord { .. },
                ..
            } => Some(f.archived.as_ref().map_or(0.0, |(t, _)| *t)),
            Known::WorkedOut {
                rule: Rule::SaidDone,
                ..
            } => Some(f.said_done.as_ref().map_or(0.0, |(t, _)| *t)),
            _ => None,
        };
        let latest_only = rests_on.is_some_and(|t| !(t > 0.0 && t <= at));
        let after = f.start_ms > at && k.is_known();
        if latest_only || after {
            wrong.push(format!("{}: {k:?}", f.id));
        }
    }
    let not_known = got.iter().filter(|k| !k.is_known()).count();
    if wrong.is_empty() && not_known > 0 {
        Ok(())
    } else {
        Err(format!("{not_known} not known; wrong: {wrong:?}"))
    }
}

/// A session that the read saw start and write 5 s after the time the read was made: on live data sessions write
/// during the 4 to 8 s read, so their records are dated after the read's time (the audit's B3).
fn written_during_the_read(read_ms: f64) -> StatusFacts {
    let at = read_ms + 5_000.0;
    let id = "planted-written-during-the-read".to_string();
    StatusFacts {
        id: id.clone(),
        start_ms: at,
        turn_open: true,
        last: Some((at, Place::SessionLine { file: id, line: 0 })),
        ..StatusFacts::default()
    }
}

#[test]
fn a_record_written_during_the_read_leaves_every_other_status_as_it_was() -> Result<(), String> {
    let o = load()?;
    let list = sessions(&o)?;
    let facts = facts_of(&list);
    let before = status_at(&facts, &times(&facts), o.now, o.now);
    let mut with = facts;
    with.push(written_during_the_read(o.now));
    let after = status_at(&with, &times(&with), o.now, o.now);
    let diffs: Vec<String> = list
        .iter()
        .zip(&before)
        .zip(&after)
        .filter(|((_, b), a)| b != a)
        .map(|((j, b), a)| format!("{}: {b:?}, with the record {a:?}", j.id))
        .collect();
    if diffs.is_empty() && after.len() == before.len() + 1 {
        Ok(())
    } else {
        Err(format!(
            "{} of {} statuses changed:\n{}",
            diffs.len(),
            before.len(),
            diffs.join("\n")
        ))
    }
}

#[test]
fn two_reads_of_the_same_files_give_the_same_words() -> Result<(), String> {
    let o = load()?;
    let mut facts = facts_of(&sessions(&o)?);
    facts.push(written_during_the_read(o.now));
    let t = times(&facts);
    // the first read was made before the planted record was written, the second after it
    let first = status_at(&facts, &t, o.now, o.now);
    let second = status_at(&facts, &t, o.now + 6_000.0, o.now + 6_000.0);
    let diffs: Vec<String> = facts
        .iter()
        .zip(first.iter().zip(&second))
        .filter(|(_, (a, b))| describe(a) != describe(b))
        .map(|(f, (a, b))| format!("{}: {a:?}, then {b:?}", f.id))
        .collect();
    if diffs.is_empty() && first.len() == facts.len() {
        Ok(())
    } else {
        Err(format!(
            "{} of {} words differ:\n{}",
            diffs.len(),
            facts.len(),
            diffs.join("\n")
        ))
    }
}
