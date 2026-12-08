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
use crate::model::{PlanEntry, SnapSession, StatusChange, StatusTimes, Threshold};
use serde_json::Value;
pub use truth::said::{Report, Stretch, StretchEnd, Word};
use truth::{Known, Place, Rule, Source, Status, Why, not_sent};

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

// ---- the words of the screens (R-092, ts-S3) -----------------------------------------------------------------------

/// What the words of the screens read of one session beyond its status at the read (R-092). Times are epoch ms; 0 is
/// "none" as in [`StatusFacts`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WordFacts {
    /// Its first dated record.
    pub start_ms: f64,
    /// Its last dated record.
    pub last_record_ms: f64,
    /// His last message to it: its last turn starts there (at its start when he wrote none).
    pub last_human_ms: f64,
    /// Its last closing report: when, and whether it asks him a question.
    pub last_report: Option<(f64, bool)>,
    /// Its last question card.
    pub last_card_ms: Option<f64>,
    /// A step of its plan (the app's, else its task list) is in progress.
    pub step_in_progress: bool,
    /// A later session took its job over ("continued by", a relation, not a word).
    pub continued: bool,
    /// His last message in its project, to any session of it.
    pub project_human_ms: f64,
}

/// What the words read of a session of the read step; `project_human_ms` and `continued` come from the other sessions.
#[must_use]
pub fn word_facts(s: &SnapSession, project_human_ms: f64, continued: bool) -> WordFacts {
    let in_progress = |p: &PlanEntry| js::text(p.s.as_ref()) == Some("in_progress");
    let plan = if s.plan.is_empty() {
        &s.said.todos
    } else {
        &s.plan
    };
    WordFacts {
        start_ms: s.t0,
        last_record_ms: s.t1,
        last_human_ms: js::max_of(std::iter::once(0.0).chain(s.humans.iter().copied())),
        last_report: s
            .wraps
            .iter()
            .max_by(|a, b| a.t.total_cmp(&b.t))
            .map(|w| (w.t, !w.ask_text.is_empty())),
        last_card_ms: s.said.cards.iter().map(|c| c.t).max_by(f64::total_cmp),
        step_in_progress: plan.iter().any(in_progress),
        continued,
        project_human_ms,
    }
}

/// A session's word on the screens at the read (R-092), from its status at the read (`status_at`, whose rules are the
/// same records read: in a turn, asked you, work under it, archived, said done) and the facts the words add. The first
/// that applies wins:
/// 1. not known when its status is not known (never a guess);
/// 2. asks you: its last question card came after his last message to it and nothing is recorded after it, and no
///    session took its job over;
/// 3. working: in a turn;
/// 4. asks you: its last report asks a question after his last message to it, and no session took its job over;
/// 5. finished: the app's record says archived, or its summary says completed;
/// 6. its last turn ended with a report (its last report is at or after his last message to it): a new report when no
///    message came from him in its project since, else reported (his mark of seen is applied by [`after_seen`]);
/// 7. working: a session or helper under it works;
/// 8. stopped with no report: a plan step is in progress;
/// 9. not known: no rule holds (on a Claude Code without the app's tools, because a report cannot be read there).
#[must_use]
pub fn word(status: &Known<Status>, f: &WordFacts, app_tools: bool) -> Known<Word> {
    let (st, rule) = match status {
        Known::NotKnown { why } => return Known::not_known(why.clone()),
        Known::Recorded { value, place } => {
            if *value == Status::Finished {
                return Known::recorded(Word::Finished, place.clone());
            }
            (*value, None)
        }
        Known::WorkedOut { value, rule } => (*value, Some(*rule)),
    };
    let asked = |t: f64| t > f.last_human_ms && !f.continued;
    if f.last_card_ms
        .is_some_and(|t| asked(t) && t >= f.last_record_ms)
    {
        return Known::worked_out(Word::AsksYou, Rule::AskedYou);
    }
    if st == Status::Working {
        return Known::worked_out(Word::Working, Rule::InATurn);
    }
    if f.last_report.is_some_and(|(t, asks)| asks && asked(t)) {
        return Known::worked_out(Word::AsksYou, Rule::AskedYou);
    }
    if st == Status::Finished && rule == Some(Rule::SaidDone) {
        return Known::worked_out(Word::Finished, Rule::SaidDone);
    }
    let turn_from = js::max_of([f.last_human_ms, js::num_or(f.start_ms, 0.0)]);
    if let Some((t, _)) = f.last_report.filter(|(t, _)| *t >= turn_from) {
        return if t > f.project_human_ms {
            Known::worked_out(Word::NewReport, Rule::NoMessageFromYouSince)
        } else {
            Known::worked_out(Word::Reported, Rule::EndedWithAReport)
        };
    }
    if rule == Some(Rule::WorkUnderIt) {
        return Known::worked_out(Word::Working, Rule::WorkUnderIt);
    }
    if f.step_in_progress {
        return Known::worked_out(Word::StoppedNoReport, Rule::EndedWithNoReport);
    }
    Known::not_known(if app_tools {
        Why::NoRecord
    } else {
        Why::SourceAbsent {
            source: Source::AppTools,
        }
    })
}

/// The word after his marks (R-092): a new report stops being new once he has marked it seen at or after the time it
/// was written. `seen` is the time of his mark for the session (its own or "all"): not known when the record of what
/// he marked cannot be read, and then a new report is not known (he may have marked it), never shown as new.
#[must_use]
pub fn after_seen(
    word: Known<Word>,
    last_report_ms: Option<f64>,
    seen: &Known<f64>,
) -> Known<Word> {
    let is_new = matches!(
        &word,
        Known::WorkedOut {
            value: Word::NewReport,
            ..
        }
    );
    if !is_new {
        return word;
    }
    match seen {
        Known::NotKnown { why } if !matches!(why, Why::NotSent) => Known::not_known(why.clone()),
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. }
            if last_report_ms.is_some_and(|r| r <= *value) =>
        {
            Known::worked_out(Word::Reported, Rule::EndedWithAReport)
        }
        _ => word,
    }
}

/// Puts his mark into one session of the page's data (`/data.json`'s session object): its `seen` field, and its
/// `word` after [`after_seen`]. `seen` not sent leaves the object as it was.
pub fn mark_session(session: &mut serde_json::Map<String, Value>, seen: &Known<f64>) {
    if seen.is_not_sent() {
        return;
    }
    let read = |key: &str| session.get(key).cloned().unwrap_or(Value::Null);
    let word: Known<Word> = serde_json::from_value(read("word")).unwrap_or_else(|_| not_sent());
    let reports: Known<Vec<Report>> =
        serde_json::from_value(read("reports")).unwrap_or_else(|_| not_sent());
    let last_report = match &reports {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
            value.iter().map(|r| r.ms).max_by(f64::total_cmp)
        }
        Known::NotKnown { .. } => None,
    };
    let word = after_seen(word, last_report, seen);
    if let Ok(v) = serde_json::to_value(seen) {
        session.insert("seen".to_string(), v);
    }
    if !word.is_not_sent()
        && let Ok(v) = serde_json::to_value(&word)
    {
        session.insert("word".to_string(), v);
    }
}

/// Whether a fold may hold a session with this word (R-095): only a session that reported and was seen, finished, or
/// was continued by another; never one that works, asks, stopped, has a new report not continued, or is not known.
#[must_use]
pub fn may_fold(word: &Known<Word>, continued: bool) -> bool {
    match word {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => match value {
            Word::Reported | Word::Finished => true,
            Word::NewReport => continued,
            Word::Working | Word::AsksYou | Word::StoppedNoReport => false,
        },
        Known::NotKnown { .. } => false,
    }
}

/// The stretch while he was away (R-096) in one project: from his last message to now when a report came after it,
/// else between his last two messages; from his only message to now when he wrote one. Not known with no message.
#[must_use]
pub fn stretch(his_messages: &[f64], reports: &[f64]) -> Known<Stretch> {
    let mut msgs: Vec<f64> = his_messages
        .iter()
        .copied()
        .filter(|t| js::num_truthy(*t))
        .collect();
    js::sort_num(&mut msgs, |t| *t);
    let Some(&last) = msgs.last() else {
        return Known::not_known(Why::NoRecord);
    };
    let before = msgs.len().checked_sub(2).and_then(|k| msgs.get(k)).copied();
    let open = reports.iter().any(|r| *r > last);
    let s = match before {
        Some(from) if !open => Stretch {
            from_ms: from,
            to: StretchEnd::Message { ms: last },
        },
        _ => Stretch {
            from_ms: last,
            to: StretchEnd::Now,
        },
    };
    Known::worked_out(s, Rule::BetweenYourMessages)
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

    // ---- the words (ts-S3) ----

    fn line(n: u64) -> Place {
        Place::SessionLine {
            file: "a.jsonl".to_string(),
            line: n,
        }
    }

    fn by(rule: Rule, st: Status) -> Known<Status> {
        Known::worked_out(st, rule)
    }

    /// A session he wrote to at 10, that ran on to 40.
    fn base() -> WordFacts {
        WordFacts {
            start_ms: 1.0,
            last_record_ms: 40.0,
            last_human_ms: 10.0,
            project_human_ms: 10.0,
            ..WordFacts::default()
        }
    }

    fn word_is(k: &Known<Word>, w: Word, r: Rule) -> bool {
        matches!(k, Known::WorkedOut { value, rule } if *value == w && *rule == r)
    }

    #[test]
    fn each_word_comes_from_its_planted_records() {
        let quiet = by(Rule::LeftUnfinished, Status::Abandoned);
        // working: in a turn
        let w = word(&by(Rule::InATurn, Status::Working), &base(), true);
        assert!(word_is(&w, Word::Working, Rule::InATurn), "{w:?}");
        // working: a session under it works
        let w = word(&by(Rule::WorkUnderIt, Status::Quiet), &base(), true);
        assert!(word_is(&w, Word::Working, Rule::WorkUnderIt), "{w:?}");
        // asks you: a report with a question after his last message
        let f = WordFacts {
            last_report: Some((30.0, true)),
            ..base()
        };
        assert!(word_is(
            &word(&quiet, &f, true),
            Word::AsksYou,
            Rule::AskedYou
        ));
        // asks you: an open question card, nothing after it; it wins over working
        let f = WordFacts {
            last_card_ms: Some(40.0),
            ..base()
        };
        let w = word(&by(Rule::InATurn, Status::Working), &f, false);
        assert!(word_is(&w, Word::AsksYou, Rule::AskedYou), "{w:?}");
        // a card answered (a record after it) asks nothing
        let f = WordFacts {
            last_card_ms: Some(20.0),
            ..base()
        };
        assert!(word(&quiet, &f, false).basis() == truth::Basis::NotKnown);
        // stopped with no report: a plan step in progress, its last turn ended with no report
        let f = WordFacts {
            step_in_progress: true,
            last_report: Some((5.0, false)),
            ..base()
        };
        let w = word(&quiet, &f, true);
        assert!(
            word_is(&w, Word::StoppedNoReport, Rule::EndedWithNoReport),
            "{w:?}"
        );
        // reported: its last turn ended with a report, and he wrote in the project since
        let f = WordFacts {
            last_report: Some((30.0, false)),
            project_human_ms: 35.0,
            ..base()
        };
        let w = word(&quiet, &f, true);
        assert!(word_is(&w, Word::Reported, Rule::EndedWithAReport), "{w:?}");
        // new report: no message from him in the project since
        let f = WordFacts {
            last_report: Some((30.0, false)),
            ..base()
        };
        let w = word(&quiet, &f, true);
        assert!(
            word_is(&w, Word::NewReport, Rule::NoMessageFromYouSince),
            "{w:?}"
        );
        // finished: the app's record says archived (recorded there), or its summary says completed
        let w = word(&Known::recorded(Status::Finished, line(3)), &f, true);
        assert_eq!(w, Known::recorded(Word::Finished, line(3)));
        let w = word(&by(Rule::SaidDone, Status::Finished), &base(), true);
        assert!(word_is(&w, Word::Finished, Rule::SaidDone), "{w:?}");
        // handed over is a relation, not finished: its own records give its word
        let w = word(&by(Rule::HandedOver, Status::Finished), &f, true);
        assert!(
            word_is(&w, Word::NewReport, Rule::NoMessageFromYouSince),
            "{w:?}"
        );
        // a session whose job was taken over does not ask
        let f = WordFacts {
            last_report: Some((30.0, true)),
            continued: true,
            ..base()
        };
        assert!(!word_is(
            &word(&quiet, &f, true),
            Word::AsksYou,
            Rule::AskedYou
        ));
    }

    #[test]
    fn status_not_known_stays_not_known() {
        let why = Why::NoRecordByThen { at_ms: 7.0 };
        let f = WordFacts {
            last_report: Some((30.0, true)),
            last_card_ms: Some(40.0),
            step_in_progress: true,
            ..base()
        };
        assert_eq!(
            word(&Known::not_known(why.clone()), &f, true),
            Known::not_known(why)
        );
        assert_eq!(
            word(&Known::not_known(Why::NotSent), &f, true),
            Known::not_known(Why::NotSent)
        );
    }

    #[test]
    fn every_source_removed_gives_not_known_never_a_guess() {
        let quiet = by(Rule::JustStopped, Status::Quiet);
        // no app tools: no report, no plan; nothing else holds
        assert_eq!(
            word(&quiet, &base(), false),
            Known::not_known(Why::SourceAbsent {
                source: Source::AppTools
            })
        );
        // app tools on this machine, but no record tells
        assert_eq!(word(&quiet, &base(), true), Known::not_known(Why::NoRecord));
        // no app records: no archive and no summary, so never finished
        assert!(!word_is(
            &word(&quiet, &base(), true),
            Word::Finished,
            Rule::SaidDone
        ));
        // the seen record cannot be read: a new report is not known, never shown as new or as seen
        let new = Known::worked_out(Word::NewReport, Rule::NoMessageFromYouSince);
        let why = Why::SourceAbsent {
            source: Source::SeenRecord,
        };
        assert_eq!(
            after_seen(new.clone(), Some(30.0), &Known::not_known(why.clone())),
            Known::not_known(why)
        );
        // no record of marks at all: the new report stays new
        assert_eq!(after_seen(new.clone(), Some(30.0), &not_sent()), new);
        // no session file: no record
        let w = word(
            &Known::not_known(Why::NoRecord),
            &WordFacts::default(),
            true,
        );
        assert_eq!(w, Known::not_known(Why::NoRecord));
        // no message from him anywhere: the stretch is not known
        assert_eq!(stretch(&[], &[30.0]), Known::not_known(Why::NoRecord));
    }

    #[test]
    fn a_report_after_his_last_message_is_new_until_he_marks_it_seen() {
        let new = Known::worked_out(Word::NewReport, Rule::NoMessageFromYouSince);
        let mark = |t: f64| {
            Known::recorded(
                t,
                Place::Read {
                    source: "seen".to_string(),
                    at_ms: t,
                },
            )
        };
        // a mark before the report leaves it new
        assert_eq!(after_seen(new.clone(), Some(30.0), &mark(20.0)), new);
        // a mark at or after it: reported
        let w = after_seen(new.clone(), Some(30.0), &mark(30.0));
        assert!(word_is(&w, Word::Reported, Rule::EndedWithAReport), "{w:?}");
        // other words are not changed by a mark
        let working = Known::worked_out(Word::Working, Rule::InATurn);
        assert_eq!(after_seen(working.clone(), Some(1.0), &mark(99.0)), working);
        // in the page's data
        let mut s = serde_json::Map::new();
        s.insert(
            "word".to_string(),
            serde_json::to_value(&new).unwrap_or(Value::Null),
        );
        s.insert(
            "reports".to_string(),
            serde_json::json!({"how": "recorded", "value": [{"ms": 30.0, "text": "done"}],
                "place": {"kind": "session_line", "file": "a.jsonl", "line": 4}}),
        );
        mark_session(&mut s, &mark(31.0));
        assert_eq!(
            s.get("word").and_then(|w| w.get("value")),
            Some(&serde_json::json!("reported"))
        );
        assert_eq!(
            s.get("seen").and_then(|w| w.get("value")),
            Some(&serde_json::json!(31.0))
        );
        // no marks recorded: the object stays as it was
        let before = s.clone();
        mark_session(&mut s, &not_sent());
        assert_eq!(s, before);
    }

    #[test]
    fn a_fold_never_holds_a_session_that_works_asks_or_stopped() {
        for w in Word::ALL {
            let k = Known::worked_out(w, Rule::CountedFromFacts);
            for continued in [false, true] {
                let folds = may_fold(&k, continued);
                match w {
                    Word::Working | Word::AsksYou | Word::StoppedNoReport => {
                        assert!(!folds, "{w:?}");
                    }
                    Word::NewReport => assert_eq!(folds, continued),
                    Word::Reported | Word::Finished => assert!(folds),
                }
            }
        }
        assert!(!may_fold(&Known::not_known(Why::NoRecord), true));
    }

    #[test]
    fn the_stretch_is_between_his_last_two_messages_or_open_from_the_last() {
        let between = stretch(&[50.0, 10.0, 30.0], &[20.0, 40.0]);
        assert!(
            matches!(between, Known::WorkedOut { value: Stretch { from_ms, to: StretchEnd::Message { ms } }, rule: Rule::BetweenYourMessages }
            if from_ms.to_bits() == 30.0f64.to_bits() && ms.to_bits() == 50.0f64.to_bits())
        );
        let open = stretch(&[10.0, 30.0], &[40.0]);
        assert!(
            matches!(open, Known::WorkedOut { value: Stretch { from_ms, to: StretchEnd::Now }, .. }
            if from_ms.to_bits() == 30.0f64.to_bits())
        );
        let only = stretch(&[10.0], &[]);
        assert!(matches!(
            only,
            Known::WorkedOut {
                value: Stretch {
                    to: StretchEnd::Now,
                    ..
                },
                ..
            }
        ));
    }

    #[test]
    fn the_word_facts_are_read_from_the_session() {
        use crate::model::{Card, PlanEntry, Wrap};
        let s = SnapSession {
            t0: 1.0,
            t1: 40.0,
            humans: vec![5.0, 10.0],
            wraps: vec![
                Wrap {
                    t: 30.0,
                    ask_text: "Go on?".to_string(),
                    ..Wrap::default()
                },
                Wrap {
                    t: 20.0,
                    ..Wrap::default()
                },
            ],
            said: crate::model::SaidFacts {
                cards: vec![Card {
                    t: 25.0,
                    ..Card::default()
                }],
                todos: vec![PlanEntry {
                    c: Some(serde_json::json!("a")),
                    s: Some(serde_json::json!("in_progress")),
                }],
                ..crate::model::SaidFacts::default()
            },
            ..SnapSession::default()
        };
        let f = word_facts(&s, 12.0, true);
        assert_eq!(
            f,
            WordFacts {
                start_ms: 1.0,
                last_record_ms: 40.0,
                last_human_ms: 10.0,
                last_report: Some((30.0, true)),
                last_card_ms: Some(25.0),
                step_in_progress: true,
                continued: true,
                project_human_ms: 12.0,
            }
        );
        // the app's plan outranks the task list
        let s = SnapSession {
            plan: vec![PlanEntry {
                c: None,
                s: Some(serde_json::json!("completed")),
            }],
            ..s
        };
        assert!(!word_facts(&s, 0.0, false).step_in_progress);
    }
}
