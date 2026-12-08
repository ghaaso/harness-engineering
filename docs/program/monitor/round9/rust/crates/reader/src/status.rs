//! Each session's status word (R-092, R-090), worked out by the reader, no longer by the page (`front/index.html`
//! `D.stateAt` with `ENDED_FOR = 360` goes). The rules are `first-page-poc/build.mjs` lines 79 to 99; the first that
//! applies wins: working (`Rule::InATurn`); waits for you (`Rule::AskedYou`); quiet (`Rule::WorkUnderIt`); finished
//! (archived, recorded at the app record; `Rule::HandedOver`; `Rule::SaidDone`; `Rule::ItsStarterIsDone`); quiet
//! (`Rule::JustStopped`); abandoned (`Rule::LeftUnfinished`); not known when there is no record after the start.
//! The two times are computed from the data of each read (`times`). The status at the time the read was made is the
//! latest state of everything read, records written while the read ran included. A status at a past time (before the
//! read was made) uses only records dated by then (R-028). A recorded state holds from its date until a later record
//! ends it (the inertia rule of the event calculus): the app's summary and archive flag are the latest state, so no
//! record has ended them by the read, and each holds from its own date (`archiveSetAtMs`; the last turn's edge) on. A
//! state with no date cannot be placed before the read and gives `Why::NoRecordByThen` there. Whether a time is past is
//! decided by the read's own time alone, never by the records of the sessions read: sessions write during the 4 to 8 s
//! of a read, and their records must not turn the read's own time into a past one.

use crate::js;
use crate::model::{StatusChange, StatusTimes, Threshold};
use truth::{Known, Place, Rule, Status, Why};

/// A question to him that a session's last turn ended with.
#[derive(Debug, Clone, PartialEq)]
pub struct Ask {
    pub at_ms: f64,
    pub words: String,
    /// The closing report's line, or the app record's `postTurnSummary`.
    pub place: Place,
}

/// One helper of a session, as the rules read it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct HelperSpan {
    pub last_ms: f64,
    pub finished: bool,
}

/// What the status rules read of one session. Indices point into the same list (FM-06: ids, not references).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatusFacts {
    pub id: String,
    pub start_ms: f64,
    /// Inside a turn at its last record.
    pub turn_open: bool,
    /// Its last record's time and place; `None` when it has no record after the start.
    pub last: Option<(f64, Place)>,
    /// The time of his last message to it.
    pub last_human_ms: f64,
    pub ask: Option<Ask>,
    pub helpers: Vec<HelperSpan>,
    /// The sessions it started (recorded starters only).
    pub children: Vec<usize>,
    /// Its starter, when recorded and another session.
    pub starter: Option<usize>,
    /// The session that took its job over.
    pub taken_by: Option<usize>,
    /// `isArchived`, with `archiveSetAtMs` and the record's place.
    pub archived: Option<(f64, Place)>,
    /// The app's summary says completed: its time and the record's place.
    pub said_done: Option<(f64, Place)>,
    /// Silences inside its turns, in ms (the in-turn threshold's sample).
    pub silences_ms: Vec<f64>,
    /// Pauses between its turns that were picked up again, in ms (the picked-up threshold's sample).
    pub pauses_ms: Vec<f64>,
}

/// Milliseconds in a minute.
const MIN_MS: f64 = js::MIN_MS;
/// The in-turn time when fewer than three silences over a minute were seen (`build.mjs`: `top[2] ? … : 16`).
const IN_TURN_WITHOUT_SAMPLE_MIN: f64 = 16.0;
/// The picked-up time when no pause was picked up again (`build.mjs`: `pausesAll[…] || 60`).
const PICKED_UP_WITHOUT_SAMPLE_MIN: f64 = 60.0;
/// The share of picked-up pauses that are shorter than the picked-up time.
const PICKED_UP_SHARE: f64 = 0.95;
/// How many silences may be longer than the in-turn time: it is the third longest.
const LONGER_SILENCES: usize = 2;

/// The two thresholds, from every session's silences and pauses (`build.mjs` section 4, its first two lines).
///
/// In turn: the third longest silence over a minute inside a turn, in minutes to one decimal (as `measure.mjs` writes
/// them), rounded up; the sample is the count of silences over a minute. Picked up: the pause at the 95th percentile of
/// the pauses between turns that were picked up again (each in minutes to one decimal), rounded up; the sample is the
/// count of those pauses.
#[must_use]
pub fn times(facts: &[StatusFacts]) -> StatusTimes {
    let mut silences: Vec<f64> = facts
        .iter()
        .flat_map(|f| f.silences_ms.iter().copied())
        .filter(|g| *g > MIN_MS)
        .collect();
    silences.sort_by(|a, b| js::cmp_num(*b, *a));
    let in_turn = silences
        .get(LONGER_SILENCES)
        .map_or(IN_TURN_WITHOUT_SAMPLE_MIN, |g| to_fixed_1(g / MIN_MS));
    let mut pauses: Vec<f64> = facts
        .iter()
        .flat_map(|f| f.pauses_ms.iter().map(|p| to_fixed_1(p / MIN_MS)))
        .collect();
    js::sort_num(&mut pauses, |p| *p);
    let p95 = js::to_usize((js::from_usize(pauses.len()) * PICKED_UP_SHARE).floor())
        .and_then(|i| pauses.get(i))
        .copied()
        .unwrap_or(f64::NAN);
    StatusTimes {
        in_turn: Threshold {
            minutes: in_turn.ceil(),
            samples: count(silences.len()),
        },
        picked_up: Threshold {
            minutes: js::num_or(p95, PICKED_UP_WITHOUT_SAMPLE_MIN).ceil(),
            samples: count(pauses.len()),
        },
    }
}

/// The status of each session at `at_ms` in the read made at `read_ms`, in the order of `facts`.
///
/// The rules of `build.mjs` section 4, in its order; the first that applies wins. At or after `read_ms` the status is
/// the latest state: every record read counts, those dated after `read_ms` (written while the read ran) included, and
/// nothing is not known but a session with no record at all (`Why::NoRecord`). Before `read_ms` (a past time) a
/// session with records after `at_ms` or not yet started is not known then, and every other fact counts once its date
/// is by then: a take-over from the taker's start, a question from the time it was asked, the archive flag from
/// `archiveSetAtMs`, the summary from the last turn's edge. Each holds from its date on, since a recorded state holds
/// until a later record ends it and the summary and flag are the latest state. A fact with no date is not known then;
/// a rule that is not known before the one that applies makes the status not known (`Why::NoRecordByThen`). Only
/// `read_ms` decides whether `at_ms` is past: the records of the sessions read never do.
#[must_use]
pub fn status_at(
    facts: &[StatusFacts],
    times: &StatusTimes,
    at_ms: f64,
    read_ms: f64,
) -> Vec<Known<Status>> {
    let rules = Rules {
        facts,
        at: at_ms,
        past: at_ms < read_ms,
        in_turn_ms: times.in_turn.minutes * MIN_MS,
        picked_up_min: times.picked_up.minutes,
        last_t: facts.iter().map(last_t).collect(),
    };
    rules.run()
}

/// `Number.prototype.toFixed(1)` read back as a number, as `measure.mjs` writes minutes: the tenth nearest the exact
/// value. On an exact tie JavaScript takes the larger tenth and Rust's formatter the even one; an exact tie is a
/// multiple of 0.25, whose two tenths have the same ceiling, so the thresholds (which round up) are the same.
fn to_fixed_1(x: f64) -> f64 {
    format!("{x:.1}").parse::<f64>().unwrap_or(x)
}

/// A sample size.
fn count(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// A session's last record, its helpers' included (`build.mjs`: `lastT = max(t1, …helpers t1 || 0)`).
fn last_t(f: &StatusFacts) -> f64 {
    let own = f.last.as_ref().map_or(0.0, |(t, _)| *t);
    js::max_of(std::iter::once(own).chain(f.helpers.iter().map(|h| js::num_or(h.last_ms, 0.0))))
}

/// Every time a session's facts are dated by.
fn dated(f: &StatusFacts) -> Vec<f64> {
    let mut out = vec![f.start_ms, f.last_human_ms];
    out.extend(f.last.as_ref().map(|(t, _)| *t));
    out.extend(f.helpers.iter().map(|h| h.last_ms));
    out.extend(f.ask.as_ref().map(|a| a.at_ms));
    out.extend(f.archived.as_ref().map(|(t, _)| *t));
    out.extend(f.said_done.as_ref().map(|(t, _)| *t));
    out
}

/// Whether a known status is the word `w`.
fn is_word(k: &Known<Status>, w: Status) -> bool {
    match k {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => *value == w,
        Known::NotKnown { .. } => false,
    }
}

/// Whether a rule applies: yes, no, or not known (a fact it rests on is not known at that time).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Applies {
    Yes,
    No,
    NotKnown,
}

impl Applies {
    const fn from_bool(b: bool) -> Self {
        if b { Self::Yes } else { Self::No }
    }

    /// Any of them: yes when one is yes; else not known when one is not known; else no.
    fn any(items: impl IntoIterator<Item = Self>) -> Self {
        let mut out = Self::No;
        for a in items {
            match a {
                Self::Yes => return Self::Yes,
                Self::NotKnown => out = Self::NotKnown,
                Self::No => {}
            }
        }
        out
    }
}

/// The rules at one time over one list of sessions.
struct Rules<'a> {
    facts: &'a [StatusFacts],
    at: f64,
    /// `at` is earlier than the time the read was made: records dated after it say nothing about it, and a state
    /// recorded by then holds (`holds`). Otherwise the status is the latest state of everything read.
    past: bool,
    in_turn_ms: f64,
    picked_up_min: f64,
    /// `last_t` of each session, in the order of `facts`.
    last_t: Vec<f64>,
}

impl Rules<'_> {
    fn not_by_then(&self) -> Known<Status> {
        Known::not_known(Why::NoRecordByThen { at_ms: self.at })
    }

    /// Whether something dated `t` had happened by `at`: at the read everything read had; at a past time what is
    /// dated by then.
    fn by_then(&self, t: f64) -> bool {
        !self.past || t <= self.at
    }

    /// Whether a state recorded at `t` holds at `at`. A recorded state holds from its date until a later record ends
    /// it (the inertia rule of the event calculus); the facts the rules read are each the latest of their kind, so
    /// none has been ended by the read. At the read every one holds; at a past time one holds once its date is by
    /// then, and one with no date (an absent key reads as 0) cannot be placed before the read: not known.
    fn holds(&self, t: f64) -> Applies {
        if !self.past {
            Applies::Yes
        } else if !js::num_truthy(t) {
            Applies::NotKnown
        } else {
            Applies::from_bool(t <= self.at)
        }
    }

    fn run(&self) -> Vec<Known<Status>> {
        // 1. Working: in a turn, its last record younger than the in-turn time.
        let mut st: Vec<Option<Known<Status>>> = self
            .facts
            .iter()
            .zip(&self.last_t)
            .map(|(f, &lt)| {
                if self.past && (f.start_ms > self.at || lt > self.at) {
                    Some(self.not_by_then())
                } else if f.turn_open && self.at - lt < self.in_turn_ms {
                    Some(Known::worked_out(Status::Working, Rule::InATurn))
                } else {
                    None
                }
            })
            .collect();
        // "Work under it" reads only the words of step 1 (`build.mjs` `subWorking`), so step 2 has no order.
        let first = st.clone();
        // 2. Waits for you, quiet with work under it, archived, handed over, said done.
        for (i, slot) in st.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = self.facts.get(i).and_then(|f| self.second(i, f, &first));
            }
        }
        // 3. Its starter is done: the session that started it finished after it stopped (until nothing changes).
        let mut again = true;
        while again {
            again = false;
            for i in 0..st.len() {
                if st.get(i).is_some_and(Option::is_some) {
                    continue;
                }
                if let Some(word) = self.starter_done(i, &st)
                    && let Some(slot) = st.get_mut(i)
                {
                    *slot = Some(word);
                    again = true;
                }
            }
        }
        // 4. Quiet when it stopped a short while ago, else abandoned; not known when it has no record.
        st.into_iter()
            .zip(&self.last_t)
            .map(|(k, &lt)| k.unwrap_or_else(|| self.last_rule(lt)))
            .collect()
    }

    fn second(
        &self,
        i: usize,
        f: &StatusFacts,
        first: &[Option<Known<Status>>],
    ) -> Option<Known<Status>> {
        let taken = f
            .taken_by
            .and_then(|t| self.facts.get(t))
            .is_some_and(|t| self.by_then(t.start_ms));
        let asked = match &f.ask {
            Some(a) if f.last_human_ms < a.at_ms => self.holds(a.at_ms),
            _ => Applies::No,
        };
        let waits = if taken { Applies::No } else { asked };
        match waits {
            Applies::Yes => return Some(Known::worked_out(Status::WaitsForYou, Rule::AskedYou)),
            Applies::NotKnown => return Some(self.not_by_then()),
            Applies::No => {}
        }
        match self.under_it(i, f, first) {
            Applies::Yes => return Some(Known::worked_out(Status::Quiet, Rule::WorkUnderIt)),
            Applies::NotKnown => return Some(self.not_by_then()),
            Applies::No => {}
        }
        if let Some((t, place)) = &f.archived {
            match self.holds(*t) {
                Applies::Yes => return Some(Known::recorded(Status::Finished, place.clone())),
                Applies::NotKnown => return Some(self.not_by_then()),
                Applies::No => {}
            }
        }
        if taken {
            return Some(Known::worked_out(Status::Finished, Rule::HandedOver));
        }
        if let Some((t, _)) = &f.said_done {
            match self.holds(*t) {
                Applies::Yes => return Some(Known::worked_out(Status::Finished, Rule::SaidDone)),
                Applies::NotKnown => return Some(self.not_by_then()),
                Applies::No => {}
            }
        }
        None
    }

    /// A helper of it works: not finished, its last record younger than the in-turn time.
    fn helper_working(&self, f: &StatusFacts) -> Applies {
        Applies::from_bool(
            f.helpers
                .iter()
                .any(|h| !h.finished && self.at - js::num_or(h.last_ms, 0.0) < self.in_turn_ms),
        )
    }

    /// Work under it: a helper of it works, or a session it started (but the one that took its job over) works or has
    /// work under it.
    fn under_it(&self, i: usize, f: &StatusFacts, first: &[Option<Known<Status>>]) -> Applies {
        let mut seen = vec![false; self.facts.len()];
        if let Some(s) = seen.get_mut(i) {
            *s = true;
        }
        let mut out = vec![self.helper_working(f)];
        for &c in f.children.iter().filter(|c| f.taken_by != Some(**c)) {
            out.push(self.sub_working(c, first, &mut seen));
        }
        Applies::any(out)
    }

    /// The session `c` works, a helper of it works, or a session under it does. Each session is visited once.
    fn sub_working(&self, c: usize, first: &[Option<Known<Status>>], seen: &mut [bool]) -> Applies {
        match seen.get_mut(c) {
            Some(s) if !*s => *s = true,
            _ => return Applies::No,
        }
        let Some(f) = self.facts.get(c) else {
            return Applies::No;
        };
        match first.get(c) {
            Some(Some(Known::NotKnown { .. })) => return Applies::NotKnown,
            Some(Some(k)) if is_word(k, Status::Working) => return Applies::Yes,
            _ => {}
        }
        let mut out = vec![self.helper_working(f)];
        for &k in &f.children {
            out.push(self.sub_working(k, first, seen));
        }
        Applies::any(out)
    }

    fn starter_done(&self, i: usize, st: &[Option<Known<Status>>]) -> Option<Known<Status>> {
        let p = self.facts.get(i)?.starter.filter(|p| *p != i)?;
        let (lp, ls) = (self.last_t.get(p)?, self.last_t.get(i)?);
        if lp >= ls {
            match st.get(p)? {
                Some(k) if is_word(k, Status::Finished) => {
                    Some(Known::worked_out(Status::Finished, Rule::ItsStarterIsDone))
                }
                Some(Known::NotKnown { why }) => Some(Known::not_known(why.clone())),
                _ => None,
            }
        } else {
            None
        }
    }

    fn last_rule(&self, lt: f64) -> Known<Status> {
        if !js::num_truthy(lt) {
            Known::not_known(Why::NoRecord)
        } else if (self.at - lt) / MIN_MS < self.picked_up_min {
            Known::worked_out(Status::Quiet, Rule::JustStopped)
        } else {
            Known::worked_out(Status::Abandoned, Rule::LeftUnfinished)
        }
    }
}

/// Each session's changes of status from its start to `read_ms`, the time the read was made, in the order of `facts`.
///
/// Every condition of the rules compares the time asked with a dated time of the facts, with a dated time plus the
/// in-turn or the picked-up time, or with `read_ms` (before it the time is past), and holds from that time on or until
/// it (`at < x`, `x <= at`). So the statuses are constant from one such time to the next, and each change happens at
/// one of them. `status_at` is asked, in the read made at `read_ms`, at each such time from the earliest start to
/// `read_ms`, `read_ms` included; a session's list starts with its status at its start (at the first such time when
/// its start is not a finite time) and has an entry wherever its status differs from the one before, so its last entry
/// is its status at the read. Each entry is `status_at` at its `from_ms`; two "not known by then" are the same status
/// whatever time they name.
#[must_use]
pub fn changes(facts: &[StatusFacts], times: &StatusTimes, read_ms: f64) -> Vec<Vec<StatusChange>> {
    let points = change_points(facts, times, read_ms);
    let at_points: Vec<Vec<Known<Status>>> = points
        .iter()
        .map(|&t| status_at(facts, times, t, read_ms))
        .collect();
    facts
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let from = if f.start_ms.is_finite() {
                f.start_ms
            } else {
                f64::NEG_INFINITY
            };
            let mut out: Vec<StatusChange> = Vec::new();
            for (&t, statuses) in points.iter().zip(&at_points).filter(|(t, _)| **t >= from) {
                let Some(k) = statuses.get(i) else { continue };
                if out.last().is_none_or(|prev| !same_status(&prev.status, k)) {
                    out.push(StatusChange {
                        from_ms: t,
                        status: k.clone(),
                    });
                }
            }
            out
        })
        .collect()
}

/// The times a status can change at, up to `read_ms`, ascending and each once: every dated time of the facts, each of
/// them plus the in-turn time and plus the picked-up time, and `read_ms` itself (where the past ends).
fn change_points(facts: &[StatusFacts], times: &StatusTimes, read_ms: f64) -> Vec<f64> {
    let in_turn_ms = times.in_turn.minutes * MIN_MS;
    let picked_up_ms = times.picked_up.minutes * MIN_MS;
    let mut points: Vec<f64> = facts
        .iter()
        .flat_map(dated)
        .filter(|t| t.is_finite())
        .flat_map(|t| [t, t + in_turn_ms, t + picked_up_ms])
        .chain(std::iter::once(read_ms))
        .filter(|t| t.is_finite() && *t <= read_ms)
        .collect();
    js::sort_num(&mut points, |t| *t);
    points.dedup_by(|a, b| a.total_cmp(b).is_eq());
    points
}

/// The first time after `now_ms` at which a status can change with no record written: a dated time of the facts plus
/// the in-turn time (a turn or a helper goes quiet) or plus the picked-up time (a quiet session is abandoned). These
/// are the change points of [`changes`] that lie ahead; a read at that time gives the word in force from then on, where
/// a read only after a file change would keep the old word while nothing is written. `None` when no such time lies
/// ahead.
#[must_use]
pub fn next_deadline(facts: &[StatusFacts], times: &StatusTimes, now_ms: f64) -> Option<f64> {
    let in_turn_ms = times.in_turn.minutes * MIN_MS;
    let picked_up_ms = times.picked_up.minutes * MIN_MS;
    facts
        .iter()
        .flat_map(dated)
        .filter(|t| js::num_truthy(*t))
        .flat_map(|t| [t + in_turn_ms, t + picked_up_ms])
        .filter(|t| t.is_finite() && *t > now_ms)
        .min_by(f64::total_cmp)
}

/// Whether two statuses are the same status: the same word known the same way, or both not known for the same reason
/// (a "not known by then" names the time it was asked at, which is not part of the status).
fn same_status(a: &Known<Status>, b: &Known<Status>) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn times_of(in_turn: f64, picked_up: f64) -> StatusTimes {
        StatusTimes {
            in_turn: Threshold {
                minutes: in_turn,
                samples: 0,
            },
            picked_up: Threshold {
                minutes: picked_up,
                samples: 0,
            },
        }
    }

    fn near(a: Option<f64>, b: f64) -> bool {
        a.is_some_and(|a| (a - b).abs() < 1e-6)
    }

    /// A session in a turn whose last record is 10 minutes old goes quiet at 16 minutes and is abandoned at 60: the
    /// next deadline is the first of those after now, and a helper's later record moves it on.
    #[test]
    fn next_deadline_is_the_first_threshold_after_now() {
        let t0 = 1_795_000_000_000.0;
        let now = t0 + 10.0 * MIN_MS;
        let f = StatusFacts {
            id: "a".to_string(),
            start_ms: t0 - 120.0 * MIN_MS,
            turn_open: true,
            last: Some((
                t0,
                Place::SessionLine {
                    file: "a.jsonl".to_string(),
                    line: 2,
                },
            )),
            ..StatusFacts::default()
        };
        let times = times_of(16.0, 60.0);
        assert!(near(
            next_deadline(std::slice::from_ref(&f), &times, now),
            t0 + 16.0 * MIN_MS
        ));
        assert!(near(
            next_deadline(std::slice::from_ref(&f), &times, t0 + 20.0 * MIN_MS),
            t0 + 60.0 * MIN_MS
        ));
        let with_helper = StatusFacts {
            helpers: vec![HelperSpan {
                last_ms: t0 + 5.0 * MIN_MS,
                finished: false,
            }],
            ..f.clone()
        };
        assert!(near(
            next_deadline(&[with_helper], &times, t0 + 17.0 * MIN_MS),
            t0 + 21.0 * MIN_MS
        ));
        assert_eq!(next_deadline(&[f], &times, t0 + 61.0 * MIN_MS), None);
        assert_eq!(next_deadline(&[], &times, now), None);
    }
}
