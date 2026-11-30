//! The calls of the day (`app.js`, "the calls of the day": `expand`, `bySession`, `schedule`, `resched`, `ingest`,
//! `addCall`, `parseT`). A refusal or a failure carries its real time; a "let through" recorded as a count per 5 minutes
//! is spread evenly over those 5 minutes (at most 40). Calls close in time on one session, part and result fly as one
//! arrow; at most `cap` arrows are in the air at once, the rest fold into a count on the hook.
//!
//! Unit `l2-logic-calls`; oracle `oracle/calls.json` (`node oracle/oracles.cjs calls`).

use std::collections::BTreeMap;

use serde::Serialize;

use crate::layout::input::Session;

/// How long an arrow flies, in milliseconds on the wall clock (`TRAVEL`).
pub const TRAVEL_MS: f64 = 900.0;
/// At most this many calls are made from one "let through" count (`Math.min(e.n, 40)`).
pub const SPREAD_MAX: f64 = 40.0;

/// What became of a call. `Used` is a file call (`FILEC` sets every result to "used").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CallResult {
    Passed,
    Refused,
    Failed,
    Used,
}

/// One event of the day as the data carries it (`D.events`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Event {
    pub t: f64,
    pub session: String,
    pub part: String,
    /// "passed", "refused", "failed" or another word the data holds.
    pub result: String,
    /// The count of a "let through" recorded per 5 minutes; 0 when absent.
    pub n: f64,
}

/// One call on the timeline (an element of `HOOKC` or `FILEC`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Call {
    pub t: f64,
    pub sid: String,
    pub tag: String,
    pub part: String,
    pub result: CallResult,
}

/// One arrow (or one fold): calls of one session, part and result within one flight time (`g` in `schedule`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Flight {
    /// `h0`, `h1`, ... for hooks, `f0`, ... for files: the prefix and the group's index.
    pub id: String,
    pub t: f64,
    pub sid: String,
    pub tag: String,
    pub part: String,
    pub result: CallResult,
    pub n: u32,
}

/// The arrows that fly and the calls folded into counts (`{ flights, folds }`).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Schedule {
    pub flights: Vec<Flight>,
    pub folds: Vec<Flight>,
}

/// A thing with a time, for the binary search `ub` (`crate::logic::query::ub`).
pub trait Timed {
    fn t(&self) -> f64;
}

impl Timed for Call {
    fn t(&self) -> f64 {
        self.t
    }
}

impl Timed for Flight {
    fn t(&self) -> f64 {
        self.t
    }
}

/// Everything `ingest` keeps: the page's `HOOKC`, `FILEC`, `hookBy`, `fileBy`, `failBy`, `firstFired`, `CAP`, `SCH_H`, `SCH_F`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Calls {
    pub hook: Vec<Call>,
    pub file: Vec<Call>,
    pub hook_by: BTreeMap<String, Vec<Call>>,
    pub file_by: BTreeMap<String, Vec<Call>>,
    pub fail_by: BTreeMap<String, Vec<Call>>,
    /// The first time at or after the replay's start each hook was called.
    pub first_fired: BTreeMap<String, f64>,
    /// How many arrows may move at once: the most sessions that called a hook within one minute of the day.
    pub cap: usize,
    pub sch_hook: Schedule,
    pub sch_file: Schedule,
}

/// `expand(keep)`: the calls of the events `keep` takes, from 10 minutes before `t0`, sorted by time (stable).
/// Events of a session the data does not know are left out.
#[must_use]
pub fn expand(_events: &[Event], _sessions: &[Session], _t0: f64, _keep: &dyn Fn(&Event) -> bool) -> Vec<Call> {
    Vec::new()
}

/// `bySession`: the calls of each session, in their order.
#[must_use]
pub fn by_session(_calls: &[Call]) -> BTreeMap<String, Vec<Call>> {
    BTreeMap::new()
}

/// `schedule(calls, rt, pre)`: groups and the arrows in the air; `rate` is minutes of the day per millisecond.
#[must_use]
pub fn schedule(_calls: &[Call], _rate: f64, _cap: usize, _prefix: char) -> Schedule {
    Schedule::default()
}

/// The busiest minute's count of sessions that called a hook (`CAP`, at least 1).
#[must_use]
pub fn busiest_minute(_hook: &[Call]) -> usize {
    0
}

/// `parseT`: "hh:mm", "hh:mm.f" or "hh:mm:f" on the replay's day; `None` for anything else.
#[must_use]
pub fn parse_t(_s: &str, _t0: f64) -> Option<f64> {
    None
}

impl Calls {
    /// `ingest`: the hook calls (passed, refused, failed on a `hook:` part), the file calls (passed on a part that is a
    /// file, result "used"), their indexes, `firstFired`, `CAP` and both schedules at `rate`.
    #[must_use]
    pub fn ingest(_events: &[Event], _sessions: &[Session], _t0: f64, _is_file: &dyn Fn(&str) -> bool, _rate: f64) -> Self {
        Self::default()
    }

    /// `resched`: both schedules again at a new rate (a new speed).
    pub fn reschedule(&mut self, _rate: f64) {}

    /// `addCall`: one live hook call; the caller reschedules.
    pub fn add_call(&mut self, _call: Call) {}
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::logic::testing::{oracle, same};
    use serde_json::{Value, json};

    const ORACLE: &str = include_str!("oracle/calls.json");

    fn input() -> Result<(Value, Vec<Event>, Vec<Session>), String> {
        let o = oracle(ORACLE)?;
        let rows = o.pointer("/input/events").and_then(Value::as_array).ok_or("no events")?;
        let events = rows
            .iter()
            .map(|r| Event {
                t: r.get(0).and_then(Value::as_f64).unwrap_or_default(),
                session: r.get(1).and_then(Value::as_str).unwrap_or_default().to_owned(),
                part: r.get(2).and_then(Value::as_str).unwrap_or_default().to_owned(),
                result: r.get(3).and_then(Value::as_str).unwrap_or_default().to_owned(),
                n: r.get(4).and_then(Value::as_f64).unwrap_or_default(),
            })
            .collect();
        let sessions = o
            .pointer("/input/sessions")
            .and_then(Value::as_array)
            .ok_or("no sessions")?
            .iter()
            .map(|s| Session {
                id: s.get("id").and_then(Value::as_str).unwrap_or_default().to_owned(),
                tag: s.get("tag").and_then(Value::as_str).unwrap_or_default().to_owned(),
                start: s.get("start").and_then(Value::as_f64).unwrap_or_default(),
                ..Session::default()
            })
            .collect();
        Ok((o, events, sessions))
    }

    fn ingested(o: &Value, events: &[Event], sessions: &[Session], speed: f64) -> Calls {
        let files: Vec<String> = o
            .pointer("/input/parts")
            .and_then(Value::as_array)
            .map(|ps| {
                ps.iter()
                    .filter(|p| p.get("is_file").and_then(Value::as_bool) == Some(true))
                    .filter_map(|p| p.get("id").and_then(Value::as_str).map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        let t0 = o.pointer("/input/t0").and_then(Value::as_f64).unwrap_or_default();
        Calls::ingest(events, sessions, t0, &|id| files.iter().any(|f| f == id), speed / 60000.0)
    }

    /// The fixture calls ingested by the Rust side at a speed, with the oracle file (for the units that need calls).
    pub(crate) fn fixture(speed: f64) -> Result<(Value, Calls, Vec<Session>), String> {
        let (o, events, sessions) = input()?;
        let c = ingested(&o, &events, &sessions, speed);
        Ok((o, c, sessions))
    }

    fn rows(s: &[Flight]) -> Value {
        Value::Array(s.iter().map(|g| json!([g.id, g.t, g.sid, g.part, g.result, g.n])).collect())
    }

    #[test]
    fn ingest_matches_the_pages_calls_counts_and_cap() -> Result<(), String> {
        let (o, events, sessions) = input()?;
        let c = ingested(&o, &events, &sessions, 10.0);
        let sample = |v: &[Call]| -> Value {
            Value::Array(v.iter().step_by(97).map(|c| json!([c.t, c.sid, c.tag, c.part, c.result])).collect())
        };
        let per = |by: &BTreeMap<String, Vec<Call>>| -> Value { by.iter().map(|(k, v)| (k.clone(), json!(v.len()))).collect() };
        let got = json!({
            "hook_calls": c.hook.len(), "file_calls": c.file.len(), "hook_sample": sample(&c.hook), "file_sample": sample(&c.file),
            "hook_per_session": per(&c.hook_by), "file_per_session": per(&c.file_by), "fail_per_session": per(&c.fail_by),
            "cap": c.cap, "first_fired": c.first_fired,
        });
        for k in ["hook_calls", "file_calls", "hook_sample", "file_sample", "hook_per_session", "file_per_session", "fail_per_session", "cap", "first_fired"] {
            same(k, got.get(k).unwrap_or(&Value::Null), o.pointer(&format!("/expected/{k}")))?;
        }
        Ok(())
    }

    #[test]
    fn schedules_match_at_three_speeds() -> Result<(), String> {
        let (o, events, sessions) = input()?;
        for speed in [1.0_f64, 10.0, 60.0] {
            let c = ingested(&o, &events, &sessions, speed);
            let got = json!({ "hook": { "flights": rows(&c.sch_hook.flights), "folds": rows(&c.sch_hook.folds) },
                "file": { "flights": rows(&c.sch_file.flights), "folds": rows(&c.sch_file.folds) } });
            same(&format!("speed {speed}"), &got, o.pointer(&format!("/expected/schedules/{speed}")))?;
        }
        Ok(())
    }

    #[test]
    fn parse_t_matches() -> Result<(), String> {
        let (o, _, _) = input()?;
        let t0 = o.pointer("/input/t0").and_then(Value::as_f64).unwrap_or_default();
        for case in o.pointer("/expected/parse_t").and_then(Value::as_array).ok_or("no parse_t")? {
            let s = case.get(0).and_then(Value::as_str).unwrap_or_default();
            same(s, &json!(parse_t(s, t0)), case.get(1))?;
        }
        Ok(())
    }
}
