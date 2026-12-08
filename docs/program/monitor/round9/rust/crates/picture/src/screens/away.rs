//! While you were away (picture 04; R-096): the stretch between his last two messages in the project, or from his last
//! to now; per tree, newest first, what stopped, what reported (each report quoted) and what went on; the refusals in
//! the stretch; Mark all as seen.

use super::{Says, not_sent};
use crate::layout::input::ScreensInput;
use truth::Statement;

/// One tree in the stretch.
#[derive(Debug, Clone, PartialEq)]
pub struct AwayTree {
    /// The top session's id.
    pub session: String,
    pub title: Statement,
    /// What each session of it did in the stretch: stopped, reported (quoted), went on, working.
    pub entries: Vec<Statement>,
}

/// What the screen says.
#[derive(Debug, Clone, PartialEq)]
pub struct Away {
    /// "Mon 19:28 to 02:52".
    pub stretch: Statement,
    /// The trees with something in the stretch, newest first.
    pub trees: Vec<AwayTree>,
    /// The refusals in the stretch and what followed.
    pub refusals: Statement,
}

/// The stretch while he was away.
#[must_use]
pub fn away(_input: &ScreensInput) -> Away {
    Away {
        stretch: not_sent("While you were away"),
        trees: Vec::new(),
        refusals: not_sent("Refused calls while you were away"),
    }
}

impl Says for Away {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.stretch];
        for t in &self.trees {
            out.push(&t.title);
            out.extend(&t.entries);
        }
        out.push(&self.refusals);
        out
    }
}
