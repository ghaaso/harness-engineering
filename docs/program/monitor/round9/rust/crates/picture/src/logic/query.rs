//! What a session did by a given minute (`app.js`: `ub`, `hookPass`, `filesOf`, `fired`, `failedEarlier`), its status at
//! a past time (R-028 as approved: "the status at a past time comes only from records dated by then; otherwise it is not
//! known"), and the overlay of `wrapState` that shows an answer he gave and a stop he asked for before the data says so.
//!
//! The status is the reader's [`Known<Status>`] (R-090, R-092). Nothing here makes a status word of its own: the overlay
//! records only what he did (his answer, his stop) and leaves the status as the records give it.
//!
//! Units `l2-logic-query` (needs `l2-logic-calls`) and `fp-H2a`; oracle `oracle/query.json`.

use std::collections::BTreeMap;

use serde::Deserialize;
use truth::{Known, Status, Why};

use crate::layout::input::{FileUse, SessionState, State};
use crate::layout::js;
use crate::logic::calls::{CallResult, Calls, Timed};

/// An answer he gave from the page, to the wait that began at `from` (`answered[id]`).
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub from: f64,
    pub text: String,
}

/// A status in force from `from_ms` on, as the reader sends it (`reader::model::StatusChange`, camelCase JSON).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusChange {
    pub from_ms: f64,
    pub status: Known<Status>,
}

/// `ub(a, t)`: the count of leading items with a time at or before `t` (upper bound, binary search).
#[must_use]
pub fn ub<T: Timed>(items: &[T], t: f64) -> usize {
    items.partition_point(|x| x.t() <= t)
}

/// `hookPass(sid)`: the hooks the session passed in the 5 minutes up to `m`, newest first, each once.
#[must_use]
pub fn hook_pass(calls: &Calls, sid: &str, m: f64) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let Some(a) = calls.hook_by.get(sid) else {
        return out;
    };
    let n = ub(a, m);
    for c in a.iter().take(n).rev().take_while(|c| c.t > m - 5.0) {
        if c.result == CallResult::Passed && !out.contains(&c.part) {
            out.push(c.part.clone());
        }
    }
    out
}

/// `filesOf(sid)`: the files the session used from `t0` up to `m`, in first-use order, each with its last use.
#[must_use]
pub fn files_of(calls: &Calls, sid: &str, m: f64, t0: f64) -> Vec<FileUse> {
    let mut out: Vec<FileUse> = Vec::new();
    let Some(a) = calls.file_by.get(sid) else {
        return out;
    };
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for c in a.iter().take(ub(a, m)) {
        if c.t < t0 {
            continue;
        }
        let at = *seen.entry(c.part.as_str()).or_insert_with(|| {
            out.push(FileUse {
                part: c.part.clone(),
                last: c.t,
            });
            out.len().saturating_sub(1)
        });
        if let Some(u) = out.get_mut(at) {
            u.last = c.t;
        }
    }
    out
}

/// `fired(h)`: the hook has been called at or before `m` since the replay's start.
#[must_use]
pub fn fired(calls: &Calls, hook: &str, m: f64) -> bool {
    calls.first_fired.get(hook).is_some_and(|&t| t <= m)
}

/// `failedEarlier(sid)`: the hooks that failed on the session at or before `m`, each once, in time order.
#[must_use]
pub fn failed_earlier(calls: &Calls, sid: &str, m: f64) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in calls
        .fail_by
        .get(sid)
        .into_iter()
        .flatten()
        .take_while(|c| c.t <= m)
    {
        if !out.contains(&c.part) {
            out.push(c.part.clone());
        }
    }
    out
}

/// The status in force at `at_ms`: the latest change dated at or before it, known as that change is known (a change
/// that is itself not known stays not known). With no change dated by then the status is not known
/// (`Why::NoRecordByThen`): a later record never speaks for an earlier time, since the app's summary and its archive
/// flag hold only the latest state. The changes need not be sorted; of two changes at one time the later in the list
/// holds.
#[must_use]
pub fn status_at(changes: &[StatusChange], at_ms: f64) -> Known<Status> {
    let mut by_then: Option<&StatusChange> = None;
    for c in changes.iter().filter(|c| c.from_ms <= at_ms) {
        if by_then.is_none_or(|b| c.from_ms >= b.from_ms) {
            by_then = Some(c);
        }
    }
    match by_then {
        Some(c) => c.status.clone(),
        None => Known::not_known(Why::NoRecordByThen { at_ms }),
    }
}

/// History: each session's status at `at_ms` from its changes in `history` (by session id), as [`status_at`] gives
/// it. A session `history` does not carry gets "not sent" (`truth::not_sent`), never a word.
pub fn statuses_at(st: &mut State, history: &BTreeMap<String, Vec<StatusChange>>, at_ms: f64) {
    for x in &mut st.sessions {
        x.status = match history.get(&x.id) {
            Some(changes) => status_at(changes, at_ms),
            None => truth::not_sent(),
        };
    }
}

/// Whether the session's status is known to be one of `want` (recorded or worked out); "not known" never is.
fn status_is(x: &SessionState, want: &[Status]) -> bool {
    match &x.status {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => want.contains(value),
        Known::NotKnown { .. } => false,
    }
}

/// The overlay of `wrapState` on the state at `t`, writing only what he did and no status word of its own:
/// - a session known to wait for him, whose wait he answered, shows "You answered: ..." and no longer the wait;
/// - a session he stopped at or before `t`, not known to be finished or abandoned, is marked stopped since the stop,
///   with no wait and no helpers running (the helpers count moves with it).
///
/// Its status stays the reader's `Known<Status>` and today's `state` word is left as it is: the replay's answer and stop
/// are not records, so they do not make a session "quiet" or "ended".
pub fn overlay(
    st: &mut State,
    answered: &BTreeMap<String, Answer>,
    stopped: &BTreeMap<String, f64>,
    t: f64,
) {
    for x in &mut st.sessions {
        if status_is(x, &[Status::WaitsForYou])
            && let (Some(a), Some(w)) = (answered.get(&x.id), x.wait.as_ref())
            && js::feq(a.from, w.from)
        {
            x.step = format!("You answered: {}", a.text);
            x.wait = None;
        }
        if let Some(&at) = stopped.get(&x.id)
            && t >= at
            && !x.stopped
            && !status_is(x, &[Status::Finished, Status::Abandoned])
        {
            st.counts.helpers -= js::num(x.helpers_running.len());
            x.stopped = true;
            x.since = Some(at);
            x.wait = None;
            x.helpers_running = Vec::new();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::input::WaitNow;
    use crate::logic::calls::tests::fixture;
    use crate::logic::testing::{oracle, same};
    use serde_json::{Value, json};
    use truth::{Place, Rule};

    const ORACLE: &str = include_str!("oracle/query.json");

    #[test]
    fn queries_match_at_four_minutes() -> Result<(), String> {
        let o = oracle(ORACLE)?;
        let (co, calls, _) = fixture(10.0)?;
        let t0 = co
            .pointer("/input/t0")
            .and_then(Value::as_f64)
            .unwrap_or_default();
        let hooks: Vec<String> = co
            .pointer("/input/parts")
            .and_then(Value::as_array)
            .map(|ps| {
                ps.iter()
                    .filter_map(|p| p.get("id").and_then(Value::as_str))
                    .filter(|id| id.starts_with("hook:"))
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        for case in o.get("cases").and_then(Value::as_array).ok_or("no cases")? {
            let m = case.get("m").and_then(Value::as_f64).unwrap_or_default();
            if let Some(sid) = case.get("sid").and_then(Value::as_str) {
                let files: Vec<Value> = files_of(&calls, sid, m, t0)
                    .iter()
                    .map(|f| json!({ "part": f.part, "last": f.last }))
                    .collect();
                same(
                    &format!("hookPass {sid} {m}"),
                    &json!(hook_pass(&calls, sid, m)),
                    case.get("hook_pass"),
                )?;
                same(
                    &format!("filesOf {sid} {m}"),
                    &json!(files),
                    case.get("files_of"),
                )?;
                same(
                    &format!("failedEarlier {sid} {m}"),
                    &json!(failed_earlier(&calls, sid, m)),
                    case.get("failed_earlier"),
                )?;
            } else {
                let got: Vec<&String> = hooks.iter().filter(|h| fired(&calls, h, m)).collect();
                same(&format!("fired {m}"), &json!(got), case.get("fired"))?;
            }
        }
        Ok(())
    }

    fn place(line: u64) -> Place {
        Place::SessionLine {
            file: "a.jsonl".to_owned(),
            line,
        }
    }

    fn change(from_ms: f64, status: Known<Status>) -> StatusChange {
        StatusChange { from_ms, status }
    }

    fn waiting_session(id: &str, status: Known<Status>) -> SessionState {
        SessionState {
            id: id.into(),
            state: "waiting".into(),
            wait: Some(WaitNow {
                from: 5.0,
                report: String::new(),
            }),
            status,
            ..SessionState::default()
        }
    }

    fn answered(id: &str) -> BTreeMap<String, Answer> {
        BTreeMap::from([(
            id.to_owned(),
            Answer {
                from: 5.0,
                text: "go".to_owned(),
            },
        )])
    }

    fn sessions(ids: &[&str]) -> State {
        State {
            sessions: ids
                .iter()
                .map(|id| SessionState {
                    id: (*id).to_owned(),
                    ..SessionState::default()
                })
                .collect(),
            ..State::default()
        }
    }

    /// The oracle's own replay case: the overlay changes no session's status and writes no `quiet` or `ended`.
    #[test]
    fn overlay_on_the_oracle_case_keeps_every_status_and_word() -> Result<(), String> {
        let o = oracle(ORACLE)?;
        let ov = o.get("overlay").ok_or("the oracle has no overlay case")?;
        // The case holds the page's sessions only (no clock or day), so they are read on their own.
        let sessions: Vec<SessionState> = serde_json::from_value(
            ov.pointer("/before/sessions")
                .cloned()
                .ok_or("no before sessions")?,
        )
        .map_err(|e| e.to_string())?;
        let before = State {
            sessions,
            ..State::default()
        };
        let ans: BTreeMap<String, Answer> = ov
            .get("answered")
            .and_then(Value::as_object)
            .ok_or("no answered")?
            .iter()
            .map(|(id, a)| {
                let from = a.get("from").and_then(Value::as_f64).unwrap_or(f64::NAN);
                let text = a.get("text").and_then(Value::as_str).unwrap_or_default();
                (
                    id.clone(),
                    Answer {
                        from,
                        text: text.to_owned(),
                    },
                )
            })
            .collect();
        let stop: BTreeMap<String, f64> = ov
            .get("stopped")
            .and_then(Value::as_object)
            .ok_or("no stopped")?
            .iter()
            .filter_map(|(id, at)| at.as_f64().map(|at| (id.clone(), at)))
            .collect();
        let t = ov.get("t").and_then(Value::as_f64).ok_or("no t")?;
        let mut after = before.clone();
        overlay(&mut after, &ans, &stop, t);
        if after.sessions.is_empty() {
            return Err("the oracle case has no sessions".to_owned());
        }
        for (b, a) in before.sessions.iter().zip(&after.sessions) {
            if a.status != b.status || a.state != b.state {
                return Err(format!("{}: the overlay changed its status or word", a.id));
            }
        }
        Ok(())
    }

    #[test]
    fn overlay_answers_a_known_wait_and_keeps_its_status() {
        let s = Known::worked_out(Status::WaitsForYou, Rule::AskedYou);
        let mut st = State {
            sessions: vec![waiting_session("a", s.clone())],
            ..State::default()
        };
        overlay(&mut st, &answered("a"), &BTreeMap::new(), 10.0);
        assert!(
            st.sessions
                .first()
                .is_some_and(|x| x.step == "You answered: go"
                    && x.wait.is_none()
                    && x.status == s
                    && x.state == "waiting")
        );
    }

    #[test]
    fn overlay_does_not_answer_a_wait_whose_status_is_not_known() {
        let mut st = State {
            sessions: vec![waiting_session("a", truth::not_sent())],
            ..State::default()
        };
        overlay(&mut st, &answered("a"), &BTreeMap::new(), 10.0);
        assert!(st.sessions.first().is_some_and(|x| x.wait.is_some()
            && x.step.is_empty()
            && x.status == truth::not_sent()));
    }

    #[test]
    fn overlay_stop_writes_no_ended_and_keeps_the_status() {
        let s = Known::worked_out(Status::Working, Rule::InATurn);
        let mut st = sessions(&["b"]);
        if let Some(x) = st.sessions.first_mut() {
            x.state = "working".into();
            x.status = s.clone();
        }
        st.counts.working = 1.0;
        let stop = BTreeMap::from([("b".to_owned(), 9.0)]);
        overlay(&mut st, &BTreeMap::new(), &stop, 10.0);
        assert!(st.sessions.first().is_some_and(|x| x.stopped
            && x.since == Some(9.0)
            && x.status == s
            && x.state == "working"));
        assert!(js::feq(st.counts.working, 1.0));
    }

    #[test]
    fn overlay_stop_before_its_time_does_nothing() {
        let mut st = sessions(&["b"]);
        let stop = BTreeMap::from([("b".to_owned(), 11.0)]);
        overlay(&mut st, &BTreeMap::new(), &stop, 10.0);
        assert!(
            st.sessions
                .first()
                .is_some_and(|x| !x.stopped && x.since.is_none())
        );
    }

    #[test]
    fn overlay_does_not_stop_a_session_known_finished() {
        let mut st = sessions(&["b"]);
        if let Some(x) = st.sessions.first_mut() {
            x.status = Known::recorded(Status::Finished, place(4));
        }
        let stop = BTreeMap::from([("b".to_owned(), 9.0)]);
        overlay(&mut st, &BTreeMap::new(), &stop, 10.0);
        assert!(st.sessions.first().is_some_and(|x| !x.stopped));
    }

    #[test]
    fn status_at_takes_the_latest_change_dated_by_then() {
        let changes = [
            change(100.0, Known::worked_out(Status::Working, Rule::InATurn)),
            change(
                200.0,
                Known::worked_out(Status::WaitsForYou, Rule::AskedYou),
            ),
            change(300.0, Known::recorded(Status::Finished, place(9))),
        ];
        assert_eq!(
            status_at(&changes, 250.0),
            Known::worked_out(Status::WaitsForYou, Rule::AskedYou)
        );
    }

    #[test]
    fn status_at_a_change_s_own_time_is_that_change() {
        let changes = [
            change(100.0, Known::worked_out(Status::Working, Rule::InATurn)),
            change(200.0, Known::worked_out(Status::Quiet, Rule::JustStopped)),
        ];
        assert_eq!(
            status_at(&changes, 200.0),
            Known::worked_out(Status::Quiet, Rule::JustStopped)
        );
    }

    #[test]
    fn status_at_before_any_record_is_not_known() {
        let changes = [change(300.0, Known::recorded(Status::Finished, place(9)))];
        assert_eq!(
            status_at(&changes, 250.0),
            Known::not_known(Why::NoRecordByThen { at_ms: 250.0 })
        );
    }

    #[test]
    fn status_at_does_not_need_sorted_changes() {
        let changes = [
            change(300.0, Known::recorded(Status::Finished, place(9))),
            change(100.0, Known::worked_out(Status::Working, Rule::InATurn)),
            change(
                200.0,
                Known::worked_out(Status::Abandoned, Rule::LeftUnfinished),
            ),
        ];
        assert_eq!(
            status_at(&changes, 250.0),
            Known::worked_out(Status::Abandoned, Rule::LeftUnfinished)
        );
    }

    #[test]
    fn status_at_keeps_a_change_that_is_not_known() {
        let changes = [
            change(100.0, Known::worked_out(Status::Working, Rule::InATurn)),
            change(200.0, Known::not_known(Why::NoRecord)),
        ];
        assert_eq!(status_at(&changes, 250.0), Known::not_known(Why::NoRecord));
    }

    #[test]
    fn status_at_a_time_that_is_not_a_number_is_not_known() {
        let changes = [change(
            100.0,
            Known::worked_out(Status::Working, Rule::InATurn),
        )];
        assert!(!status_at(&changes, f64::NAN).is_known());
    }

    #[test]
    fn statuses_at_sets_each_session_from_its_own_records() {
        let mut st = sessions(&["a", "b", "c"]);
        let history = BTreeMap::from([
            (
                "a".to_owned(),
                vec![change(
                    100.0,
                    Known::worked_out(Status::Working, Rule::InATurn),
                )],
            ),
            (
                "b".to_owned(),
                vec![change(500.0, Known::recorded(Status::Finished, place(2)))],
            ),
        ]);
        statuses_at(&mut st, &history, 250.0);
        let got: Vec<Known<Status>> = st.sessions.iter().map(|x| x.status.clone()).collect();
        assert_eq!(
            got,
            [
                Known::worked_out(Status::Working, Rule::InATurn),
                Known::not_known(Why::NoRecordByThen { at_ms: 250.0 }),
                truth::not_sent(),
            ]
        );
    }

    #[test]
    fn status_change_reads_the_reader_s_json() -> Result<(), String> {
        let c: StatusChange = serde_json::from_value(json!({
            "fromMs": 120.5,
            "status": { "how": "worked out", "value": "waits for you", "rule": "asked you" }
        }))
        .map_err(|e| e.to_string())?;
        assert_eq!(
            c,
            change(
                120.5,
                Known::worked_out(Status::WaitsForYou, Rule::AskedYou)
            )
        );
        Ok(())
    }
}
