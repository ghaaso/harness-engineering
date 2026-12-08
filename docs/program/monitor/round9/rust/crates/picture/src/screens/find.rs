//! Find (picture 08; R-099): over title, first message and last report: exact, starts with, one or two letters wrong;
//! why each hit matched; the scope written. A query that matches nothing says so.

use super::{Says, not_sent};
use crate::layout::input::ScreensInput;
use truth::Statement;

/// One hit.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    /// The session's id.
    pub session: String,
    pub title: Statement,
    pub word: Statement,
    /// Which words matched, in which field ("genetics in its brief").
    pub why: Statement,
}

/// What the screen says.
#[derive(Debug, Clone, PartialEq)]
pub struct Find {
    /// The words typed.
    pub query: String,
    /// "5 closest of 229 sessions", and what was not searched.
    pub scope: Statement,
    /// The hits, closest first.
    pub hits: Vec<Hit>,
    /// That nothing matched, when nothing did.
    pub none: Option<Statement>,
}

/// The hits for `query`.
#[must_use]
pub fn find(_input: &ScreensInput, query: &str) -> Find {
    Find {
        query: query.to_owned(),
        scope: not_sent("Sessions searched"),
        hits: Vec::new(),
        none: None,
    }
}

impl Says for Find {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.scope];
        for h in &self.hits {
            out.extend([&h.title, &h.word, &h.why]);
        }
        out.extend(&self.none);
        out
    }
}
