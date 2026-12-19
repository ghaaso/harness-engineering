//! The plan view (owner: r58-0039): a session's plan against what happened, entered like a tree. The group of
//! sessions, one session's plan part by part, one part step by step, one step up close, and everything at once, each
//! laid out as plain data (boxes, lines, stubs, labels, the breadcrumb) from the plan structure of `data.json`.
//!
//! The spec is the approved second drawing, `C:/planview-poc/v2/` (`poc.html`, `HANDBACK.md`); its oracle is that
//! page's own script run on its data (`oracle/gen.mjs`, FM-01). Two rules hold on every screen: a folded box never
//! hides a link that leaves it (it is drawn to the box edge as a stub), and a folded box never says done while one of
//! its steps is not done.
//!
//! Pure Rust, no browser: the draw list is made from a [`Screen`] by the draw unit (FM-15); every entry returns a
//! `Result` (FM-30).

pub mod data;
pub mod draw;
pub mod levels;
pub mod screen;
pub mod shape;

#[cfg(test)]
mod tests;

pub use data::Plan;
pub use levels::screen;
pub use screen::{Screen, Target, View};

use std::fmt;

/// What can go wrong while laying out the plan view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    /// A place or a link names something the data does not have (`what`, `which`).
    Missing(&'static str, String),
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(what, which) => write!(f, "{what} {which} is not in the plan data"),
        }
    }
}

impl std::error::Error for PlanError {}
