//! One coordinator and the sessions under it (picture 02): each with its word, report time and plan, "continued by"
//! between sessions, and the side panel: how its word is known, its plan, its last report, his last word to it, and the
//! tokens of its tree against its cap (R-098).

use super::{Says, not_sent};
use crate::layout::input::ScreensInput;
use truth::Statement;

/// One session of the tree.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeRow {
    /// The session's id (the page's key; never drawn).
    pub session: String,
    pub title: Statement,
    pub word: Statement,
    /// Its last report's time, or that it has none.
    pub reported: Statement,
    pub plan: Statement,
    /// His words that set it going ("start when limit resets").
    pub reason: Statement,
    /// The sessions that continued it, by title.
    pub continued_by: Statement,
    /// Its tokens against its cap.
    pub tokens: Statement,
}

/// The side panel of the coordinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TreePanel {
    /// How its word is known.
    pub how_word: Statement,
    pub plan: Statement,
    /// Its last report, quoted in full.
    pub last_report: Statement,
    /// His last message to it.
    pub last_word: Statement,
    /// The tokens of its tree against its cap, or "No cap in its records".
    pub tokens: Statement,
}

/// What the screen of one coordinator says.
#[derive(Debug, Clone, PartialEq)]
pub struct Tree {
    /// The coordinator's id.
    pub session: String,
    pub title: Statement,
    pub rows: Vec<TreeRow>,
    pub panel: TreePanel,
}

/// The tree of the coordinator `session`.
#[must_use]
pub fn tree(_input: &ScreensInput, session: &str) -> Tree {
    Tree {
        session: session.to_owned(),
        title: not_sent("Title"),
        rows: Vec::new(),
        panel: TreePanel {
            how_word: not_sent("How its word is known"),
            plan: not_sent("Plan"),
            last_report: not_sent("Last report"),
            last_word: not_sent("Your last word"),
            tokens: not_sent("Tokens of its tree"),
        },
    }
}

impl Says for Tree {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.title];
        for r in &self.rows {
            out.extend([
                &r.title,
                &r.word,
                &r.reported,
                &r.plan,
                &r.reason,
                &r.continued_by,
                &r.tokens,
            ]);
        }
        let p = &self.panel;
        out.extend([
            &p.how_word,
            &p.plan,
            &p.last_report,
            &p.last_word,
            &p.tokens,
        ]);
        out
    }
}
