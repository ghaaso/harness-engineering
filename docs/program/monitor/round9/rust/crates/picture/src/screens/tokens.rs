//! Tokens (picture 07; R-098): per tree and per session against a cap where a record states one (quoted), else "No cap
//! in its records"; the 24-hour total; the plan's meter as the last reading a session made, with its time.

use super::{Says, not_sent};
use crate::layout::input::ScreensInput;
use truth::Statement;

/// One tree or session against its cap.
#[derive(Debug, Clone, PartialEq)]
pub struct TokenRow {
    /// The session's id.
    pub session: String,
    /// Under the tree's top session: 0 for the top, 1 for a session it started, and so on.
    pub depth: u32,
    /// Its tokens.
    pub used: Statement,
    /// Its cap, quoted, or "No cap in its records".
    pub cap: Statement,
}

/// What the screen says.
#[derive(Debug, Clone, PartialEq)]
pub struct Tokens {
    /// "89 % of their cap".
    pub headline: Statement,
    /// The tokens of the last 24 hours.
    pub total_24h: Statement,
    pub rows: Vec<TokenRow>,
    /// The plan's meter with the time it was read, or not known.
    pub meter: Statement,
}

/// The tokens screen.
#[must_use]
pub fn tokens(_input: &ScreensInput) -> Tokens {
    Tokens {
        headline: not_sent("Tokens against caps"),
        total_24h: not_sent("Tokens in the last 24 hours"),
        rows: Vec::new(),
        meter: not_sent("The plan's meter"),
    }
}

impl Says for Tokens {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.headline, &self.total_24h];
        for r in &self.rows {
            out.extend([&r.used, &r.cap]);
        }
        out.push(&self.meter);
        out
    }
}
