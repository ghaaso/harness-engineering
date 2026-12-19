//! fp-R5b's oracle (PLAN.md step 5.6; SRS R-028, R-092, R-090; his point 9, the status at a past time): on the fixture
//! `C:/rust-work/fixtures/20261201T1802Z-fp`, the status at three past times rests only on records dated by then (the
//! app's summary and archive flag, which hold only the latest state, give "not known" before the read), and each
//! session's list of changes (`reader::status::changes`) agrees with `status_at` at every change and at every minute
//! from the first start to the fixed now. On the skeleton, whose `changes` gives nothing, the change tests fail.
//!
//! The rules' inputs are made from the oracle's `measured.json` and `facts.json` as fp-R5a's `tests/fp_status.rs` makes
//! them (its loader, carried here unchanged: an integration test file cannot use another's functions). The oracle
//! folder is `FP_ORACLE`, else the frozen `C:/rust-work/oracle/first-page-20261201T1802Z`; with neither present the
//! tests fail, they do not skip.

use reader::model::{StatusChange, StatusTimes, Threshold};
use reader::status::{Ask, HelperSpan, StatusFacts, changes, status_at, times};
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

fn facts_of(list: &[Joined]) -> Vec<StatusFacts> {
    list.iter().map(|j| j.facts.clone()).collect()
}

/// A session's last record, its helpers' included, as the rules read it.
fn last_t(f: &StatusFacts) -> f64 {
    f.helpers
        .iter()
        .map(|h| h.last_ms)
        .fold(f.last.as_ref().map_or(0.0, |(t, _)| *t), f64::max)
}

/// The same status: two "not known by then" are the same whatever time they name.
fn same(a: &Known<Status>, b: &Known<Status>) -> bool {
    match (a, b) {
        (
            Known::NotKnown {
                why: Why::NoRecordByThen { .. },
            },
            Known::NotKnown {
                why: Why::NoRecordByThen { .. },
            },
        ) => true,
        _ => a == b,
    }
}

/// The earliest start of the day's sessions and the read (the latest record).
fn day(facts: &[StatusFacts]) -> (f64, f64) {
    let first = facts
        .iter()
        .map(|f| f.start_ms)
        .filter(|t| t.is_finite() && *t > 0.0)
        .fold(f64::INFINITY, f64::min);
    let read = facts.iter().map(last_t).fold(0.0, f64::max);
    (first, read)
}

struct Day {
    facts: Vec<StatusFacts>,
    times: StatusTimes,
    now: f64,
}

fn fixture_day() -> Result<Day, String> {
    let o = load()?;
    let facts = facts_of(&sessions(&o)?);
    let times = times(&facts);
    Ok(Day {
        facts,
        times,
        now: o.now,
    })
}

/// The date of the app's fact a status rests on (the archive flag's `archiveSetAtMs`, the summary's turn edge; 0 when
/// it has none), `None` when the status rests on no fact of the app's summary or archive flag.
fn app_fact_date(f: &StatusFacts, k: &Known<Status>) -> Option<f64> {
    let summary_ask = f
        .ask
        .as_ref()
        .filter(|a| matches!(a.place, Place::AppRecord { .. }));
    match k {
        Known::Recorded {
            place: Place::AppRecord { .. },
            ..
        } => Some(f.archived.as_ref().map_or(0.0, |(t, _)| *t)),
        Known::WorkedOut {
            rule: Rule::SaidDone,
            ..
        } => Some(f.said_done.as_ref().map_or(0.0, |(t, _)| *t)),
        Known::WorkedOut {
            value: Status::WaitsForYou,
            ..
        } => summary_ask.map(|a| a.at_ms),
        _ => None,
    }
}

/// What is wrong with a status at a past time `at`: it rests on a record dated after `at`, or on the app's summary or
/// archive flag when that is dated after `at` or not dated.
fn wrong_at_past(f: &StatusFacts, k: &Known<Status>, at: f64) -> Option<String> {
    let after = f.start_ms > at || last_t(f) > at;
    let by_then = matches!(k, Known::NotKnown { why: Why::NoRecordByThen { at_ms } } if at_ms.total_cmp(&at).is_eq());
    if after && !by_then {
        return Some(format!("{}: records after the time, yet {k:?}", f.id));
    }
    // fp1-0023: the summary and archive flag are dated records (R-028): wrong only when dated after `at` or undated
    let not_by_then = app_fact_date(f, k).is_some_and(|t| !(t > 0.0 && t <= at));
    not_by_then.then(|| {
        format!(
            "{}: rests on the app's state not dated by then: {k:?}",
            f.id
        )
    })
}

#[test]
fn at_three_past_times_the_status_rests_only_on_records_dated_by_then() -> Result<(), String> {
    let d = fixture_day()?;
    let (first, read) = day(&d.facts);
    if first >= read {
        return Err(format!(
            "the fixture's day has no length: first start {first}, read {read}"
        ));
    }
    let mut wrong = Vec::new();
    let (mut known, mut not_known, mut latest_held_back) = (0, 0, 0);
    let now = status_at(&d.facts, &d.times, d.now, d.now);
    for share in [0.25, 0.5, 0.75] {
        let at = (first + (read - first) * share).floor();
        let got = status_at(&d.facts, &d.times, at, d.now);
        for ((f, k), k_now) in d.facts.iter().zip(&got).zip(&now) {
            wrong.extend(wrong_at_past(f, k, at));
            if k.is_known() {
                known += 1;
            } else {
                not_known += 1;
            }
            // fp1-0023: a summary or archive flag dated by `at` holds then (R-028), so none of them is held back
            let now_latest = app_fact_date(f, k_now).is_some_and(|t| t > 0.0 && t <= at);
            if now_latest && f.start_ms <= at && last_t(f) <= at && !k.is_known() {
                latest_held_back += 1;
            }
        }
    }
    if wrong.is_empty() && known > 0 && not_known > 0 && latest_held_back == 0 {
        Ok(())
    } else {
        Err(format!(
            "{known} known, {not_known} not known, {latest_held_back} held back from the latest state; wrong: {wrong:#?}"
        ))
    }
}

#[test]
fn every_change_agrees_with_status_at_and_is_a_change() -> Result<(), String> {
    let d = fixture_day()?;
    let all = changes(&d.facts, &d.times, d.now);
    if all.len() != d.facts.len() {
        return Err(format!(
            "{} lists of changes for {} sessions",
            all.len(),
            d.facts.len()
        ));
    }
    let now = status_at(&d.facts, &d.times, d.now, d.now);
    let mut wrong = Vec::new();
    for (i, (f, list)) in d.facts.iter().zip(&all).enumerate() {
        let (Some(head), Some(tail)) = (list.first(), list.last()) else {
            wrong.push(format!("{}: no change from its start", f.id));
            continue;
        };
        if head.from_ms.total_cmp(&f.start_ms).is_ne() {
            wrong.push(format!(
                "{}: first change at {}, start {}",
                f.id, head.from_ms, f.start_ms
            ));
        }
        if !now.get(i).is_some_and(|k| same(k, &tail.status)) {
            wrong.push(format!(
                "{}: last change {:?}, now {:?}",
                f.id,
                tail.status,
                now.get(i)
            ));
        }
        for (n, c) in list.iter().enumerate() {
            let then = status_at(&d.facts, &d.times, c.from_ms, d.now);
            if then.get(i) != Some(&c.status) {
                wrong.push(format!(
                    "{}: change at {} says {:?}, status_at {:?}",
                    f.id,
                    c.from_ms,
                    c.status,
                    then.get(i)
                ));
            }
            if let Some(b) = n.checked_sub(1).and_then(|p| list.get(p)) {
                let just_before = status_at(&d.facts, &d.times, c.from_ms - 1.0, d.now);
                if b.from_ms >= c.from_ms || just_before.get(i).is_none_or(|k| same(k, &c.status)) {
                    wrong.push(format!(
                        "{}: the change at {} is no change",
                        f.id, c.from_ms
                    ));
                }
            }
        }
    }
    let moving = all.iter().filter(|l| l.len() > 1).count();
    if wrong.is_empty() && moving > 0 {
        Ok(())
    } else {
        Err(format!("{moving} sessions change; wrong: {wrong:#?}"))
    }
}

#[test]
fn at_every_minute_the_change_in_force_is_the_status_then() -> Result<(), String> {
    let d = fixture_day()?;
    let all = changes(&d.facts, &d.times, d.now);
    let (first, _) = day(&d.facts);
    let mut wrong = Vec::new();
    let mut at = first;
    let mut minutes = 0_u32;
    while at <= d.now {
        let got = status_at(&d.facts, &d.times, at, d.now);
        for ((f, k), list) in d.facts.iter().zip(&got).zip(&all) {
            let in_force = list.iter().rev().find(|c| c.from_ms <= at);
            let ok =
                in_force.map_or_else(|| f.start_ms > at && !k.is_known(), |c| same(&c.status, k));
            if !ok {
                wrong.push(format!(
                    "{} at {at}: change in force {in_force:?}, status_at {k:?}",
                    f.id
                ));
            }
        }
        at += MIN_MS;
        minutes += 1;
    }
    if wrong.is_empty() && minutes > 60 {
        Ok(())
    } else {
        Err(format!("{minutes} minutes; wrong: {wrong:#?}"))
    }
}

#[test]
fn one_turn_and_one_archived_session_change_where_the_rules_say() {
    let s = 1_764_500_000_000.0;
    let at = |m: f64| s + m * MIN_MS;
    let times = StatusTimes {
        in_turn: Threshold {
            minutes: 16.0,
            samples: 0,
        },
        picked_up: Threshold {
            minutes: 50.0,
            samples: 0,
        },
    };
    let a = StatusFacts {
        id: "a".to_string(),
        start_ms: s,
        turn_open: true,
        last: Some((
            at(10.0),
            Place::SessionLine {
                file: "a".to_string(),
                line: 0,
            },
        )),
        ..StatusFacts::default()
    };
    let archived = Place::AppRecord {
        file: "b.json".to_string(),
        field: AppField::IsArchived,
    };
    let b = StatusFacts {
        id: "b".to_string(),
        start_ms: s,
        last: Some((
            at(5.0),
            Place::SessionLine {
                file: "b".to_string(),
                line: 0,
            },
        )),
        archived: Some((at(5.0), archived.clone())),
        ..StatusFacts::default()
    };
    // fp1-0023: the archive flag is dated (archiveSetAtMs, minute 5) and holds from then on (R-028), not from the read
    let got = changes(&[a, b], &times, at(120.0));
    let by_then = Known::not_known(Why::NoRecordByThen { at_ms: s });
    let want = vec![
        vec![
            StatusChange {
                from_ms: s,
                status: by_then.clone(),
            },
            StatusChange {
                from_ms: at(10.0),
                status: Known::worked_out(Status::Working, Rule::InATurn),
            },
            StatusChange {
                from_ms: at(26.0),
                status: Known::worked_out(Status::Quiet, Rule::JustStopped),
            },
            StatusChange {
                from_ms: at(60.0),
                status: Known::worked_out(Status::Abandoned, Rule::LeftUnfinished),
            },
        ],
        vec![
            StatusChange {
                from_ms: s,
                status: by_then,
            },
            StatusChange {
                from_ms: at(5.0),
                status: Known::recorded(Status::Finished, archived),
            },
        ],
    ];
    assert_eq!(got, want);
}

#[test]
fn a_record_written_during_the_read_changes_no_other_session_s_history() -> Result<(), String> {
    let d = fixture_day()?;
    let before = changes(&d.facts, &d.times, d.now);
    let at = d.now + 5_000.0;
    let id = "planted-written-during-the-read".to_string();
    let mut with = d.facts.clone();
    with.push(StatusFacts {
        id: id.clone(),
        start_ms: at,
        turn_open: true,
        last: Some((at, Place::SessionLine { file: id, line: 0 })),
        ..StatusFacts::default()
    });
    let after = changes(&with, &times(&with), d.now);
    let diffs: Vec<String> = d
        .facts
        .iter()
        .zip(before.iter().zip(&after))
        .filter(|(_, (b, a))| b != a)
        .map(|(f, (b, a))| format!("{}: {:?}, with the record {:?}", f.id, b.last(), a.last()))
        .collect();
    if diffs.is_empty() && after.len() == before.len() + 1 {
        Ok(())
    } else {
        Err(format!(
            "{} of {} histories changed:\n{}",
            diffs.len(),
            before.len(),
            diffs.join("\n")
        ))
    }
}

#[test]
fn a_take_over_that_started_while_the_read_ran_counts_at_the_read() {
    let read = 1_764_500_000_000.0;
    let times = StatusTimes {
        in_turn: Threshold {
            minutes: 16.0,
            samples: 0,
        },
        picked_up: Threshold {
            minutes: 50.0,
            samples: 0,
        },
    };
    let line = |file: &str, t: f64| {
        Some((
            t,
            Place::SessionLine {
                file: file.to_string(),
                line: 0,
            },
        ))
    };
    let from = StatusFacts {
        id: "from".to_string(),
        start_ms: read - 90.0 * MIN_MS,
        last: line("from", read - 80.0 * MIN_MS),
        taken_by: Some(1),
        ..StatusFacts::default()
    };
    let taker = StatusFacts {
        id: "taker".to_string(),
        start_ms: read + 3_000.0,
        turn_open: true,
        last: line("taker", read + 3_000.0),
        ..StatusFacts::default()
    };
    let got = status_at(&[from, taker], &times, read, read);
    assert_eq!(
        got.first(),
        Some(&Known::worked_out(Status::Finished, Rule::HandedOver))
    );
}
