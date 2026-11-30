//! What a session did by a given minute (`app.js`: `ub`, `hookPass`, `filesOf`, `fired`, `failedEarlier`) and the overlay
//! of `wrapState` that shows an answer he gave and a stop he asked for before the data says so.
//!
//! Unit `l2-logic-query` (needs `l2-logic-calls`); oracle `oracle/query.json`.

use std::collections::BTreeMap;

use crate::layout::input::{FileUse, State};
use crate::layout::js;
use crate::logic::calls::{CallResult, Calls, Timed};

/// An answer he gave from the page, to the wait that began at `from` (`answered[id]`).
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub from: f64,
    pub text: String,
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

/// The overlay of `wrapState` on the state at `t`: a waiting session he answered becomes quiet with "You answered: ...";
/// a session he stopped at or before `t` becomes ended, stopped, since the stop, with no wait and no helpers running.
/// The counts move with it (`crate::layout::input::Counts` keeps working and helpers).
pub fn overlay(
    st: &mut State,
    answered: &BTreeMap<String, Answer>,
    stopped: &BTreeMap<String, f64>,
    t: f64,
) {
    for x in &mut st.sessions {
        if x.state == "waiting"
            && let (Some(a), Some(w)) = (answered.get(&x.id), x.wait.as_ref())
            && js::feq(a.from, w.from)
        {
            x.state = "quiet".to_owned();
            x.step = format!("You answered: {}", a.text);
            x.wait = None;
        }
        if let Some(&at) = stopped.get(&x.id)
            && t >= at
            && x.state != "ended"
        {
            if x.state == "working" {
                st.counts.working -= 1.0;
            }
            st.counts.helpers -= js::num(x.helpers_running.len());
            x.state = "ended".to_owned();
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
    use crate::logic::calls::tests::fixture;
    use crate::logic::testing::{oracle, same};
    use serde_json::{Value, json};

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

    #[test]
    fn overlay_answers_and_stops() {
        use crate::layout::input::{SessionState, WaitNow};
        let waiting = SessionState {
            id: "a".into(),
            state: "waiting".into(),
            wait: Some(WaitNow {
                from: 5.0,
                report: String::new(),
            }),
            ..SessionState::default()
        };
        let working = SessionState {
            id: "b".into(),
            state: "working".into(),
            ..SessionState::default()
        };
        let mut st = State {
            sessions: vec![waiting, working],
            ..State::default()
        };
        st.counts.working = 1.0;
        let answered = BTreeMap::from([(
            "a".to_owned(),
            Answer {
                from: 5.0,
                text: "go".to_owned(),
            },
        )]);
        let stopped = BTreeMap::from([("b".to_owned(), 9.0)]);
        overlay(&mut st, &answered, &stopped, 10.0);
        let states: Vec<&str> = st.sessions.iter().map(|x| x.state.as_str()).collect();
        assert_eq!(states, ["quiet", "ended"]);
        assert_eq!(
            st.sessions.first().map(|x| x.step.as_str()),
            Some("You answered: go")
        );
        assert!(
            st.sessions
                .get(1)
                .is_some_and(|x| x.stopped && x.since == Some(9.0))
        );
        assert!(js::feq(st.counts.working, 0.0));
    }
}
