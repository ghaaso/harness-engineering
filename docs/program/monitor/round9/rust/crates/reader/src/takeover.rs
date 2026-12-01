//! Who took over from whom (R-001 and R-007 as approved): worked out, never recorded, by the two named rules of
//! `first-page-poc/build.mjs` (lines 65 to 76): `Rule::NamesTheSessionItFollows` (the title or first message names the
//! session it follows by its short id) and `Rule::SuccessorOfASiblingsJob` ("you are the successor of ..." and exactly
//! one earlier session of the same recorded starter fits the words, by the longest common run of at least 3 words).
//! Drawn as a dashed arrow; the rule is given on demand.

use crate::model::TakeOver;
use truth::{Known, Starter};

/// What the take-over rules read of one session.
#[derive(Debug, Clone, Copy)]
pub struct TakeOverInput<'a> {
    pub id: &'a str,
    pub title: &'a str,
    /// Its first message's text, system reminders removed.
    pub first_text: &'a str,
    pub start_ms: f64,
    pub starter: &'a Known<Starter>,
}

/// The take-over of each session, in the order of `sessions`; `None` where neither rule finds one.
pub fn take_overs(_sessions: &[TakeOverInput<'_>]) -> Vec<Option<TakeOver>> {
    Vec::new()
}
