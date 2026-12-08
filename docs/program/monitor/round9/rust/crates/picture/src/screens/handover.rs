//! Hand over (picture 09; R-100): a checked list made from the records, with no model: what needs a person, reports not
//! picked up, what runs, his last word, tokens, the meter. Copy as text and Save as a file take the ticked rows only.

use super::{Says, not_sent};
use crate::layout::input::ScreensInput;
use truth::Statement;

/// One row of the list; he may untick it.
#[derive(Debug, Clone, PartialEq)]
pub struct HandoverRow {
    pub ticked: bool,
    pub says: Statement,
}

/// What the screen says.
#[derive(Debug, Clone, PartialEq)]
pub struct Handover {
    /// "Put together from the records as read at 02:58".
    pub made: Statement,
    pub rows: Vec<HandoverRow>,
}

/// The hand-over list.
#[must_use]
pub fn handover(_input: &ScreensInput) -> Handover {
    Handover {
        made: not_sent("Put together from the records"),
        rows: Vec::new(),
    }
}

impl Says for Handover {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.made];
        out.extend(self.rows.iter().map(|r| &r.says));
        out
    }
}
