//! Stopping a session (picture 11; R-102): the dialog names what stops (the turn and its step), the helpers still
//! running, and what stays (the sessions it started that work); it shows only states that happened.

use super::{Says, not_sent};
use crate::layout::input::ScreensInput;
use truth::Statement;

/// What the dialog says.
#[derive(Debug, Clone, PartialEq)]
pub struct Stop {
    /// The session's id.
    pub session: String,
    /// What stops: its turn and the step in progress.
    pub stops: Statement,
    /// Its helpers still running, or "It has no helper running".
    pub helpers: Statement,
    /// What stays: the sessions it started that work.
    pub stays: Vec<Statement>,
    /// What has happened to the stop.
    pub state: Statement,
}

/// The stop dialog of `session`.
#[must_use]
pub fn stop(_input: &ScreensInput, session: &str) -> Stop {
    Stop {
        session: session.to_owned(),
        stops: not_sent("What stops"),
        helpers: not_sent("Helpers running"),
        stays: Vec::new(),
        state: not_sent("The stop"),
    }
}

impl Says for Stop {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.stops, &self.helpers];
        out.extend(&self.stays);
        out.push(&self.state);
        out
    }
}
