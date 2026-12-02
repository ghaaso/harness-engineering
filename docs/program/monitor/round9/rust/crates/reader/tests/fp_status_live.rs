//! fp-M2's oracle (PLAN.md step 10.2; SRS R-092, R-028, R-090; the verdict's S1, his point 3 on live data): a state the
//! app records (the archive flag from `archiveSetAtMs`, the summary of the last turn from its edge) holds from its date
//! until a later record ends it, so it gives its word at Now and at every time between its date and the read, and a
//! record dated after a time is never used for it (R-028 in History).
//!
//! On his live sessions at 14:59 on 2 Dec the read itself gave a word to all 44 sessions, but at the minute before the
//! read 35 of them were "not known": 12 said done, 4 archived and 9 waits for you rested on the app's record, which the
//! rules took as undated, and a session under them inherited it. These planted cases carry the shapes of those records,
//! not their text. On the code before the repair the cases between the record and the read fail (break-it).

use reader::model::{StatusChange, StatusTimes, Threshold};
use reader::status::{Ask, StatusFacts, changes, status_at};
use truth::{AppField, Known, Place, Rule, Status, Why};

const MIN_MS: f64 = 60_000.0;
/// Minute 0 of the planted day.
const DAY0: f64 = 1_796_140_000_000.0;
/// The last record of the planted session, its last turn's edge, at minute 30.
const RECORD_MIN: f64 = 30.0;
/// The read, at minute 300.
const READ_MIN: f64 = 300.0;

fn at(min: f64) -> f64 {
    DAY0 + min * MIN_MS
}

/// The two times of the approved picture: 16 and 50 minutes.
fn planted_times() -> StatusTimes {
    StatusTimes {
        in_turn: Threshold {
            minutes: 16.0,
            samples: 0,
        },
        picked_up: Threshold {
            minutes: 50.0,
            samples: 0,
        },
    }
}

fn line(id: &str) -> Place {
    Place::SessionLine {
        file: format!("{id}.jsonl"),
        line: 12,
    }
}

fn app(id: &str, field: AppField) -> Place {
    Place::AppRecord {
        file: format!("local_{id}.json"),
        field,
    }
}

/// A session started at minute 0 whose last record (the end of its last turn) is at minute 30, with no record after.
fn stopped(id: &str) -> StatusFacts {
    StatusFacts {
        id: id.to_string(),
        start_ms: at(0.0),
        last: Some((at(RECORD_MIN), line(id))),
        last_human_ms: at(1.0),
        ..StatusFacts::default()
    }
}

/// Archived at `archived_min` (`None`: the record has no `archiveSetAtMs`) with a completed summary at its last turn's
/// edge (minute 30).
fn archived_done(id: &str, archived_min: Option<f64>) -> StatusFacts {
    StatusFacts {
        archived: Some((archived_min.map_or(0.0, at), app(id, AppField::IsArchived))),
        said_done: Some((at(RECORD_MIN), app(id, AppField::PostTurnSummary))),
        ..stopped(id)
    }
}

fn one(facts: &StatusFacts, at_ms: f64) -> Known<Status> {
    status_at(
        std::slice::from_ref(facts),
        &planted_times(),
        at_ms,
        at(READ_MIN),
    )
    .into_iter()
    .next()
    .unwrap_or_else(|| Known::not_known(Why::NoRecord))
}

fn archived_word(id: &str) -> Known<Status> {
    Known::recorded(Status::Finished, app(id, AppField::IsArchived))
}

#[test]
fn archived_with_a_completed_summary_and_no_later_record_is_finished_at_now() {
    let s = archived_done("a", Some(RECORD_MIN));
    assert_eq!(one(&s, at(READ_MIN)), archived_word("a"));
}

#[test]
fn archived_with_a_completed_summary_is_not_known_a_minute_before_its_record() {
    let s = archived_done("a", Some(RECORD_MIN));
    let t = at(RECORD_MIN - 1.0);
    assert_eq!(
        one(&s, t),
        Known::not_known(Why::NoRecordByThen { at_ms: t })
    );
}

#[test]
fn archived_with_a_completed_summary_is_finished_a_minute_after_its_record() {
    let s = archived_done("a", Some(RECORD_MIN));
    assert_eq!(one(&s, at(RECORD_MIN + 1.0)), archived_word("a"));
}

#[test]
fn archived_holds_from_its_date_to_the_minute_before_the_read() {
    let s = archived_done("a", Some(RECORD_MIN));
    assert_eq!(one(&s, at(READ_MIN - 1.0)), archived_word("a"));
}

#[test]
fn a_completed_summary_holds_between_its_turn_s_edge_and_a_later_archive() {
    let s = archived_done("a", Some(120.0));
    assert_eq!(
        one(&s, at(60.0)),
        Known::worked_out(Status::Finished, Rule::SaidDone)
    );
}

#[test]
fn an_archive_dated_after_the_time_is_not_used_then() {
    let s = StatusFacts {
        archived: Some((at(120.0), app("a", AppField::IsArchived))),
        ..stopped("a")
    };
    assert_eq!(
        one(&s, at(60.0)),
        Known::worked_out(Status::Quiet, Rule::JustStopped)
    );
}

#[test]
fn an_archive_without_its_date_is_not_known_before_the_read() {
    let s = StatusFacts {
        archived: Some((0.0, app("a", AppField::IsArchived))),
        ..stopped("a")
    };
    let t = at(READ_MIN - 1.0);
    assert_eq!(
        one(&s, t),
        Known::not_known(Why::NoRecordByThen { at_ms: t })
    );
}

#[test]
fn an_archive_without_its_date_is_finished_at_the_read() {
    let s = StatusFacts {
        archived: Some((0.0, app("a", AppField::IsArchived))),
        ..stopped("a")
    };
    assert_eq!(one(&s, at(READ_MIN)), archived_word("a"));
}

#[test]
fn a_question_in_the_app_s_summary_waits_for_you_from_its_edge() {
    let s = StatusFacts {
        ask: Some(Ask {
            at_ms: at(RECORD_MIN),
            words: String::new(),
            place: app("a", AppField::PostTurnSummary),
        }),
        ..stopped("a")
    };
    assert_eq!(
        one(&s, at(READ_MIN - 1.0)),
        Known::worked_out(Status::WaitsForYou, Rule::AskedYou)
    );
}

#[test]
fn a_session_started_by_an_archived_one_is_finished_after_it() {
    let parent = StatusFacts {
        children: vec![1],
        last: Some((at(40.0), line("p"))),
        ..archived_done("p", Some(40.0))
    };
    let child = StatusFacts {
        starter: Some(0),
        last: Some((at(20.0), line("c"))),
        ..stopped("c")
    };
    let got = status_at(&[parent, child], &planted_times(), at(60.0), at(READ_MIN));
    assert_eq!(
        got.get(1),
        Some(&Known::worked_out(Status::Finished, Rule::ItsStarterIsDone))
    );
}

#[test]
fn the_day_s_changes_reach_finished_at_the_record_and_keep_it_to_the_read() {
    let s = archived_done("a", Some(RECORD_MIN));
    let got = changes(std::slice::from_ref(&s), &planted_times(), at(READ_MIN));
    let want = vec![vec![
        StatusChange {
            from_ms: at(0.0),
            status: Known::not_known(Why::NoRecordByThen { at_ms: at(0.0) }),
        },
        StatusChange {
            from_ms: at(RECORD_MIN),
            status: archived_word("a"),
        },
    ]];
    assert_eq!(got, want);
}
