//! Older sessions (picture 14; R-101): by the key O and a button, every older top session, newest record first, the
//! sessions under each, and the count whose starter is not known.

use super::{Says, not_sent};
use crate::layout::input::ScreensInput;
use truth::Statement;

/// One older top session.
#[derive(Debug, Clone, PartialEq)]
pub struct OlderRow {
    /// The session's id.
    pub session: String,
    pub title: Statement,
    /// "last record Sat 5 Dec".
    pub last_record: Statement,
    /// "8 sessions under it, 3 layers".
    pub under: Statement,
}

/// What the list says.
#[derive(Debug, Clone, PartialEq)]
pub struct Older {
    /// "26, newest record first".
    pub headline: Statement,
    pub rows: Vec<OlderRow>,
    /// "78 more sessions: who started them is not known".
    pub not_known: Statement,
}

/// The older sessions.
#[must_use]
pub fn older(_input: &ScreensInput) -> Older {
    Older {
        headline: not_sent("Older sessions"),
        rows: Vec::new(),
        not_known: not_sent("Sessions whose starter is not known"),
    }
}

impl Says for Older {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.headline];
        for r in &self.rows {
            out.extend([&r.title, &r.last_record, &r.under]);
        }
        out.push(&self.not_known);
        out
    }
}
