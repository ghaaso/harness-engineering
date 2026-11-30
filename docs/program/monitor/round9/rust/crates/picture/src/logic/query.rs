//! What a session did by a given minute (`app.js`: `ub`, `hookPass`, `filesOf`, `fired`, `failedEarlier`) and the overlay
//! of `wrapState` that shows an answer he gave and a stop he asked for before the data says so.
//!
//! Unit `l2-logic-query` (needs `l2-logic-calls`); oracle `oracle/query.json`.

use std::collections::BTreeMap;

use crate::layout::input::{FileUse, State};
use crate::logic::calls::{Calls, Timed};

/// An answer he gave from the page, to the wait that began at `from` (`answered[id]`).
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub from: f64,
    pub text: String,
}

/// `ub(a, t)`: the count of leading items with a time at or before `t` (upper bound, binary search).
#[must_use]
pub fn ub<T: Timed>(_items: &[T], _t: f64) -> usize {
    0
}

/// `hookPass(sid)`: the hooks the session passed in the 5 minutes up to `m`, newest first, each once.
#[must_use]
pub fn hook_pass(_calls: &Calls, _sid: &str, _m: f64) -> Vec<String> {
    Vec::new()
}

/// `filesOf(sid)`: the files the session used from `t0` up to `m`, in first-use order, each with its last use.
#[must_use]
pub fn files_of(_calls: &Calls, _sid: &str, _m: f64, _t0: f64) -> Vec<FileUse> {
    Vec::new()
}

/// `fired(h)`: the hook has been called at or before `m` since the replay's start.
#[must_use]
pub fn fired(_calls: &Calls, _hook: &str, _m: f64) -> bool {
    false
}

/// `failedEarlier(sid)`: the hooks that failed on the session at or before `m`, each once, in time order.
#[must_use]
pub fn failed_earlier(_calls: &Calls, _sid: &str, _m: f64) -> Vec<String> {
    Vec::new()
}

/// The overlay of `wrapState` on the state at `t`: a waiting session he answered becomes quiet with "You answered: ...";
/// a session he stopped at or before `t` becomes ended, stopped, since the stop, with no wait and no helpers running.
/// The counts move with it (`crate::layout::input::Counts` keeps working and helpers).
pub fn overlay(_st: &mut State, _answered: &BTreeMap<String, Answer>, _stopped: &BTreeMap<String, f64>, _t: f64) {}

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
        let t0 = co.pointer("/input/t0").and_then(Value::as_f64).unwrap_or_default();
        let hooks: Vec<String> = co
            .pointer("/input/parts")
            .and_then(Value::as_array)
            .map(|ps| ps.iter().filter_map(|p| p.get("id").and_then(Value::as_str)).filter(|id| id.starts_with("hook:")).map(str::to_owned).collect())
            .unwrap_or_default();
        for case in o.get("cases").and_then(Value::as_array).ok_or("no cases")? {
            let m = case.get("m").and_then(Value::as_f64).unwrap_or_default();
            if let Some(sid) = case.get("sid").and_then(Value::as_str) {
                let files: Vec<Value> = files_of(&calls, sid, m, t0).iter().map(|f| json!({ "part": f.part, "last": f.last })).collect();
                same(&format!("hookPass {sid} {m}"), &json!(hook_pass(&calls, sid, m)), case.get("hook_pass"))?;
                same(&format!("filesOf {sid} {m}"), &json!(files), case.get("files_of"))?;
                same(&format!("failedEarlier {sid} {m}"), &json!(failed_earlier(&calls, sid, m)), case.get("failed_earlier"))?;
            } else {
                let got: Vec<&String> = hooks.iter().filter(|h| fired(&calls, h, m)).collect();
                same(&format!("fired {m}"), &json!(got), case.get("fired"))?;
            }
        }
        Ok(())
    }
}
