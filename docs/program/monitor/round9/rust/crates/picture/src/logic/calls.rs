//! The calls of the day (`app.js`, "the calls of the day": `expand`, `bySession`, `schedule`, `resched`, `ingest`,
//! `addCall`, `parseT`). A refusal or a failure carries its real time; a "let through" recorded as a count per 5 minutes
//! is spread evenly over those 5 minutes (at most 40). Calls close in time on one session, part and result fly as one
//! arrow; at most `cap` arrows are in the air at once, the rest fold into a count on the hook.
//!
//! Unit `l2-logic-calls`; oracle `oracle/calls.json` (`node oracle/oracles.cjs calls`).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;

use crate::layout::input::Session;

/// How long an arrow flies, in milliseconds on the wall clock (`TRAVEL`).
pub const TRAVEL_MS: f64 = 900.0;
/// At most this many calls are made from one "let through" count (`Math.min(e.n, 40)`).
pub const SPREAD_MAX: f64 = 40.0;

/// What became of a call. `Used` is a file call (`FILEC` sets every result to "used").
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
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
///
/// `stamp` tells one schedule from the next. Today's page makes new flight objects at every `resched` (a new speed, a live
/// call), so what it keeps on a flight (`f._p`, `f._v`, `f._ci`: its path and its label's place) is lost with them, and
/// an id such as `h12` then names another group of calls. The arrows key what they keep by the stamp for the same reason.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Schedule {
    pub flights: Vec<Flight>,
    pub folds: Vec<Flight>,
    /// Unique for each schedule made by [`schedule`]; 0 for an empty default one.
    #[serde(skip)]
    pub stamp: u64,
}

/// Two schedules are equal when their flights and folds are; the stamp only names the making.
impl PartialEq for Schedule {
    fn eq(&self, other: &Self) -> bool {
        self.flights == other.flights && self.folds == other.folds
    }
}

/// The last stamp given to a schedule.
static STAMPS: AtomicU64 = AtomicU64::new(0);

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

/// A result word of the data as a call result; a word the data holds besides the three is kept as "passed" (the callers
/// of `expand` select only the three).
fn result_of(word: &str) -> CallResult {
    match word {
        "refused" => CallResult::Refused,
        "failed" => CallResult::Failed,
        "used" => CallResult::Used,
        _ => CallResult::Passed,
    }
}

/// `expand(keep)`: the calls of the events `keep` takes, from 10 minutes before `t0`, sorted by time (stable).
/// Events of a session the data does not know are left out.
#[must_use]
pub fn expand(
    events: &[Event],
    sessions: &[Session],
    t0: f64,
    keep: &dyn Fn(&Event) -> bool,
) -> Vec<Call> {
    let by_id: BTreeMap<&str, &Session> = sessions.iter().map(|s| (s.id.as_str(), s)).collect();
    let mut out: Vec<Call> = Vec::new();
    for e in events {
        let Some(s) = by_id.get(e.session.as_str()) else {
            continue;
        };
        if e.t < t0 - 10.0 || !keep(e) {
            continue;
        }
        if e.result == "passed" && e.n != 0.0 && !e.n.is_nan() {
            let n = e.n.min(SPREAD_MAX);
            let mut i = 0.0_f64;
            while i < n {
                out.push(Call {
                    t: e.t + (i + 0.5) * 5.0 / n,
                    sid: e.session.clone(),
                    tag: s.tag.clone(),
                    part: e.part.clone(),
                    result: CallResult::Passed,
                });
                i += 1.0;
            }
        } else {
            out.push(Call {
                t: e.t,
                sid: e.session.clone(),
                tag: s.tag.clone(),
                part: e.part.clone(),
                result: result_of(&e.result),
            });
        }
    }
    out.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
    out
}

/// `bySession`: the calls of each session, in their order.
#[must_use]
pub fn by_session(calls: &[Call]) -> BTreeMap<String, Vec<Call>> {
    let mut by: BTreeMap<String, Vec<Call>> = BTreeMap::new();
    for c in calls {
        by.entry(c.sid.clone()).or_default().push(c.clone());
    }
    by
}

/// `schedule(calls, rt, pre)`: groups and the arrows in the air; `rate` is minutes of the day per millisecond.
#[must_use]
pub fn schedule(calls: &[Call], rate: f64, cap: usize, prefix: char) -> Schedule {
    let lag = TRAVEL_MS * rate;
    let mut last: BTreeMap<(&str, &str, CallResult), usize> = BTreeMap::new();
    let mut groups: Vec<Flight> = Vec::new();
    for c in calls {
        let key = (c.sid.as_str(), c.part.as_str(), c.result);
        if let Some(&gi) = last.get(&key)
            && let Some(g) = groups.get_mut(gi)
            && c.t - g.t <= lag
        {
            g.n = g.n.saturating_add(1);
            continue;
        }
        last.insert(key, groups.len());
        groups.push(Flight {
            id: String::new(),
            t: c.t,
            sid: c.sid.clone(),
            tag: c.tag.clone(),
            part: c.part.clone(),
            result: c.result,
            n: 1,
        });
    }
    let mut out = Schedule {
        stamp: STAMPS.fetch_add(1, Ordering::Relaxed).saturating_add(1),
        ..Schedule::default()
    };
    let mut air: Vec<f64> = Vec::new();
    for (i, mut g) in groups.into_iter().enumerate() {
        g.id = format!("{prefix}{i}");
        let launch = g.t - lag;
        air.retain(|&t| t > launch);
        if air.len() >= cap {
            out.folds.push(g);
        } else {
            air.push(g.t);
            out.flights.push(g);
        }
    }
    out
}

/// The busiest minute's count of sessions that called a hook (`CAP`, at least 1).
#[must_use]
pub fn busiest_minute(hook: &[Call]) -> usize {
    let mut per: BTreeMap<u64, BTreeSet<&str>> = BTreeMap::new();
    for c in hook {
        // The minute is `Math.floor` of the time; `+ 0.0` folds -0 into 0, and the bits are an exact key.
        per.entry((c.t.floor() + 0.0).to_bits())
            .or_default()
            .insert(c.sid.as_str());
    }
    per.values().map(BTreeSet::len).fold(1, usize::max)
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// `parseT`: "hh:mm", "hh:mm.f" or "hh:mm:f" on the replay's day; `None` for anything else.
#[must_use]
pub fn parse_t(s: &str, t0: f64) -> Option<f64> {
    let (h, rest) = s.split_once(':')?;
    if !(1..=2).contains(&h.len()) || !digits(h) || rest.len() < 2 || !rest.is_char_boundary(2) {
        return None;
    }
    let (m, tail) = rest.split_at(2);
    if !digits(m) {
        return None;
    }
    let frac = if tail.is_empty() {
        0.0
    } else {
        let f = tail.strip_prefix('.').or_else(|| tail.strip_prefix(':'))?;
        if !digits(f) {
            return None;
        }
        format!("0.{f}").parse::<f64>().ok()?
    };
    let (h, m) = (h.parse::<f64>().ok()?, m.parse::<f64>().ok()?);
    Some((t0 / 1440.0).floor() * 1440.0 + h * 60.0 + m + frac)
}

impl Calls {
    /// `ingest`: the hook calls (passed, refused, failed on a `hook:` part), the file calls (passed on a part that is a
    /// file, result "used"), their indexes, `firstFired`, `CAP` and both schedules at `rate`.
    #[must_use]
    pub fn ingest(
        events: &[Event],
        sessions: &[Session],
        t0: f64,
        is_file: &dyn Fn(&str) -> bool,
        rate: f64,
    ) -> Self {
        let hook = expand(events, sessions, t0, &|e| {
            e.part.starts_with("hook:")
                && matches!(e.result.as_str(), "passed" | "refused" | "failed")
        });
        let mut file = expand(events, sessions, t0, &|e| {
            e.result == "passed" && is_file(&e.part)
        });
        for c in &mut file {
            c.result = CallResult::Used;
        }
        let mut fail_by: BTreeMap<String, Vec<Call>> = BTreeMap::new();
        let mut first_fired: BTreeMap<String, f64> = BTreeMap::new();
        for c in &hook {
            if c.result == CallResult::Failed {
                fail_by.entry(c.sid.clone()).or_default().push(c.clone());
            }
            if c.t >= t0 {
                first_fired.entry(c.part.clone()).or_insert(c.t);
            }
        }
        let mut calls = Self {
            hook_by: by_session(&hook),
            file_by: by_session(&file),
            fail_by,
            first_fired,
            cap: busiest_minute(&hook),
            hook,
            file,
            ..Self::default()
        };
        calls.reschedule(rate);
        calls
    }

    /// `resched`: both schedules again at a new rate (a new speed).
    pub fn reschedule(&mut self, rate: f64) {
        self.sch_hook = schedule(&self.hook, rate, self.cap, 'h');
        self.sch_file = schedule(&self.file, rate, self.cap, 'f');
    }

    /// `addCall`: one live hook call; the caller reschedules.
    pub fn add_call(&mut self, call: Call) {
        self.hook_by
            .entry(call.sid.clone())
            .or_default()
            .push(call.clone());
        if call.result == CallResult::Failed {
            self.fail_by
                .entry(call.sid.clone())
                .or_default()
                .push(call.clone());
        }
        self.first_fired.entry(call.part.clone()).or_insert(call.t);
        self.hook.push(call);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::logic::testing::{oracle, same};
    use serde_json::{Value, json};

    const ORACLE: &str = include_str!("oracle/calls.json");

    fn input() -> Result<(Value, Vec<Event>, Vec<Session>), String> {
        let o = oracle(ORACLE)?;
        let rows = o
            .pointer("/input/events")
            .and_then(Value::as_array)
            .ok_or("no events")?;
        let events = rows
            .iter()
            .map(|r| Event {
                t: r.get(0).and_then(Value::as_f64).unwrap_or_default(),
                session: r
                    .get(1)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                part: r
                    .get(2)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                result: r
                    .get(3)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                n: r.get(4).and_then(Value::as_f64).unwrap_or_default(),
            })
            .collect();
        let sessions = o
            .pointer("/input/sessions")
            .and_then(Value::as_array)
            .ok_or("no sessions")?
            .iter()
            .map(|s| Session {
                id: s
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                tag: s
                    .get("tag")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                times: crate::layout::input::Times::read::<()>(
                    s.get("start").and_then(Value::as_f64),
                    None,
                    None,
                ),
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
        let t0 = o
            .pointer("/input/t0")
            .and_then(Value::as_f64)
            .unwrap_or_default();
        Calls::ingest(
            events,
            sessions,
            t0,
            &|id| files.iter().any(|f| f == id),
            speed / 60000.0,
        )
    }

    /// The fixture calls ingested by the Rust side at a speed, with the oracle file (for the units that need calls).
    pub(crate) fn fixture(speed: f64) -> Result<(Value, Calls, Vec<Session>), String> {
        let (o, events, sessions) = input()?;
        let c = ingested(&o, &events, &sessions, speed);
        Ok((o, c, sessions))
    }

    fn rows(s: &[Flight]) -> Value {
        Value::Array(
            s.iter()
                .map(|g| json!([g.id, g.t, g.sid, g.part, g.result, g.n]))
                .collect(),
        )
    }

    #[test]
    fn ingest_matches_the_pages_calls_counts_and_cap() -> Result<(), String> {
        let (o, events, sessions) = input()?;
        let c = ingested(&o, &events, &sessions, 10.0);
        let sample = |v: &[Call]| -> Value {
            Value::Array(
                v.iter()
                    .step_by(97)
                    .map(|c| json!([c.t, c.sid, c.tag, c.part, c.result]))
                    .collect(),
            )
        };
        let per = |by: &BTreeMap<String, Vec<Call>>| -> Value {
            by.iter()
                .map(|(k, v)| (k.clone(), json!(v.len())))
                .collect()
        };
        let got = json!({
            "hook_calls": c.hook.len(), "file_calls": c.file.len(), "hook_sample": sample(&c.hook), "file_sample": sample(&c.file),
            "hook_per_session": per(&c.hook_by), "file_per_session": per(&c.file_by), "fail_per_session": per(&c.fail_by),
            "cap": c.cap, "first_fired": c.first_fired,
        });
        for k in [
            "hook_calls",
            "file_calls",
            "hook_sample",
            "file_sample",
            "hook_per_session",
            "file_per_session",
            "fail_per_session",
            "cap",
            "first_fired",
        ] {
            same(
                k,
                got.get(k).unwrap_or(&Value::Null),
                o.pointer(&format!("/expected/{k}")),
            )?;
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
            same(
                &format!("speed {speed}"),
                &got,
                o.pointer(&format!("/expected/schedules/{speed}")),
            )?;
        }
        Ok(())
    }

    #[test]
    fn parse_t_matches() -> Result<(), String> {
        let (o, _, _) = input()?;
        let t0 = o
            .pointer("/input/t0")
            .and_then(Value::as_f64)
            .unwrap_or_default();
        for case in o
            .pointer("/expected/parse_t")
            .and_then(Value::as_array)
            .ok_or("no parse_t")?
        {
            let s = case.get(0).and_then(Value::as_str).unwrap_or_default();
            same(s, &json!(parse_t(s, t0)), case.get(1))?;
        }
        Ok(())
    }
}
