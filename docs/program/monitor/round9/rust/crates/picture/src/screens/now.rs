//! Now (pictures 01, 10, 12, 13; R-092, R-095): what needs him, then his trees one layer at a time, each session with
//! its title, status word, plan bar and current step; folds hold only sessions that reported and were seen, or were
//! continued.

use super::{Layer, Says, not_sent};
use crate::layout::input::ScreensInput;
use truth::Statement;

/// One session on Now.
#[derive(Debug, Clone, PartialEq)]
pub struct NowRow {
    /// The session's id (the page's key; never drawn).
    pub session: String,
    /// Its layer: 1 for his own top sessions.
    pub layer: Layer,
    pub title: Statement,
    /// Its status word (R-092).
    pub word: Statement,
    /// "3 of 6", or that it has no plan.
    pub plan: Statement,
    /// The step in progress.
    pub step: Statement,
}

/// What Now says.
#[derive(Debug, Clone, PartialEq)]
pub struct Now {
    /// What needs him: the sessions that ask him, then those stopped with no report; or "No session is asking you a
    /// question".
    pub needs_you: Statement,
    /// "While you were away" with its count.
    pub away: Statement,
    /// "Layer 1 of N".
    pub layer: Statement,
    /// What part of the store this reading covers.
    pub scope: Statement,
    /// The sessions of the layers on show, in the tree's order.
    pub rows: Vec<NowRow>,
    /// The folds: "3 reports, 1 new", "3 earlier, continued by these", "2 finished sessions".
    pub folds: Vec<Statement>,
}

/// Now at `layer`.
#[must_use]
pub fn now(_input: &ScreensInput, _layer: Layer) -> Now {
    Now {
        needs_you: not_sent("What needs you"),
        away: not_sent("While you were away"),
        layer: not_sent("Layer"),
        scope: not_sent("What this reading covers"),
        rows: Vec::new(),
        folds: Vec::new(),
    }
}

impl Says for Now {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.needs_you, &self.away, &self.layer, &self.scope];
        for r in &self.rows {
            out.extend([&r.title, &r.word, &r.plan, &r.step]);
        }
        out.extend(&self.folds);
        out
    }
}
