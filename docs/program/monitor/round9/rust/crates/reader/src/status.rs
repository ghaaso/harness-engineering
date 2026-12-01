//! Each session's status word (R-092, R-090), worked out by the reader, no longer by the page (`front/index.html`
//! `D.stateAt` with `ENDED_FOR = 360` goes). The rules are `first-page-poc/build.mjs` lines 79 to 99; the first that
//! applies wins: working (`Rule::InATurn`); waits for you (`Rule::AskedYou`); quiet (`Rule::WorkUnderIt`); finished
//! (archived, recorded at the app record; `Rule::HandedOver`; `Rule::SaidDone`; `Rule::ItsStarterIsDone`); quiet
//! (`Rule::JustStopped`); abandoned (`Rule::LeftUnfinished`); not known when there is no record after the start.
//! The two times are computed from the data of each read (`times`). A status at a past time uses only records dated by
//! then; the app's summary and archive flag hold only the latest state, so a rule resting on them gives
//! `Why::NoRecordByThen` for earlier times (R-028 as approved).

use crate::model::{StatusChange, StatusTimes};
use truth::{Known, Place, Status};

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

/// The two thresholds, from every session's silences and pauses.
pub fn times(_facts: &[StatusFacts]) -> StatusTimes {
    StatusTimes::default()
}

/// The status of each session at `at_ms`, from records dated by then, in the order of `facts`.
pub fn status_at(_facts: &[StatusFacts], _times: &StatusTimes, _at_ms: f64) -> Vec<Known<Status>> {
    Vec::new()
}

/// Each session's changes of status from its start to `now_ms`, in the order of `facts`.
pub fn changes(
    _facts: &[StatusFacts],
    _times: &StatusTimes,
    _now_ms: f64,
) -> Vec<Vec<StatusChange>> {
    Vec::new()
}
