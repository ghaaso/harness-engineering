//! A waiting question (picture 03): the question in its own words, the report before it, the answers it offers, and the
//! state of his answer (saved, delivered, applied: only states that happened, step 1's U9).

use super::{Says, not_sent};
use crate::layout::input::ScreensInput;
use truth::Statement;

/// What the screen says.
#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    /// The session's id.
    pub session: String,
    /// "<title> is asking you a question", with its time.
    pub asking: Statement,
    /// The question in its own words.
    pub question: Statement,
    /// The report before it, quoted in full.
    pub report: Statement,
    /// The answers it offers, in order.
    pub answers: Vec<Statement>,
    /// What has happened to his answer.
    pub state: Statement,
}

/// The question `session` asks.
#[must_use]
pub fn question(_input: &ScreensInput, session: &str) -> Question {
    Question {
        session: session.to_owned(),
        asking: not_sent("Asking you"),
        question: not_sent("The question"),
        report: not_sent("The report before it"),
        answers: Vec::new(),
        state: not_sent("Your answer"),
    }
}

impl Says for Question {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.asking, &self.question, &self.report];
        out.extend(&self.answers);
        out.push(&self.state);
        out
    }
}
