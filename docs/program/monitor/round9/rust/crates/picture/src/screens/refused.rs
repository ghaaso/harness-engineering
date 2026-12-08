//! Refused calls (picture 06; R-097): grouped by reason with the hook's own words, the sessions, and what each did next
//! (the next allowed call of the same session); read from the transcript for anyone's hooks and from the hook logs
//! where present.

use super::{Says, not_sent};
use crate::layout::input::ScreensInput;
use truth::Statement;

/// One group of refusals with the same reason.
#[derive(Debug, Clone, PartialEq)]
pub struct RefusalGroup {
    /// The hook and how many it refused.
    pub reason: Statement,
    /// The hook's own words.
    pub words: Statement,
    /// Each session it refused and what it did next.
    pub rows: Vec<Statement>,
}

/// What the screen says.
#[derive(Debug, Clone, PartialEq)]
pub struct Refused {
    /// "25 in the last 24 hours".
    pub headline: Statement,
    pub groups: Vec<RefusalGroup>,
    /// "None is still stuck", or those that are.
    pub stuck: Statement,
}

/// The refused calls.
#[must_use]
pub fn refused(_input: &ScreensInput) -> Refused {
    Refused {
        headline: not_sent("Refused calls"),
        groups: Vec::new(),
        stuck: not_sent("Still stuck"),
    }
}

impl Says for Refused {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.headline];
        for g in &self.groups {
            out.extend([&g.reason, &g.words]);
            out.extend(&g.rows);
        }
        out.push(&self.stuck);
        out
    }
}
