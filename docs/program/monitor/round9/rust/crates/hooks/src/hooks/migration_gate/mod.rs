//! migration-gate: the port of `.claude/hooks/migration-gate.mjs` (the migration's floors, checks and failure modes
//! enforced), run as `harness-hooks migration-gate`, with its command line `--gate [--level n]`. Not ported before;
//! written from the JavaScript in two units by its rule families:
//!
//! - [`rules`] (`l3-migration-gate-rules`): the requirement files and the context block, migration callers and their
//!   state, owner records, what a path is, and the decisions on a start and on a file tool. JavaScript lines 77 to
//!   208, 310 to 400 and 501 to 557 ([`entry`] and the command line).
//! - [`shell`] (`l3-migration-gate-shell`): which protected files a shell command writes, FM-05's refused commands,
//!   git (levels, area keys, passes, the branch scope of rule 3, switches) and the floor gate. JavaScript lines 210
//!   to 309 and 399 to 500.
//!
//! Oracle: `node crates/hooks/oracle/run.mjs migration-gate` (the hook's `migration-gate.test.mjs` run against this
//! program) and the recorded payloads of FM-01.hooks.

pub mod rules;
pub mod shell;

use crate::shared::context::Context;
use crate::shared::outcome::Outcome;

/// A decision of the gate: let through, refuse with the rule's name and one line, or add context.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Decision {
    /// Let the call through.
    #[default]
    Allow,
    /// Refuse (exit 2): the rule (`floors and done`, `FM-05`, ...) and the line after it.
    Deny {
        /// The rule's name as the refusal prints it.
        rule: String,
        /// Why.
        why: String,
    },
    /// Let it through with this context for the hook's event.
    Say {
        /// The event (`SessionStart`, `PreToolUse`).
        event: String,
        /// The context text.
        text: String,
    },
}

/// The class of a protected path in the migration area (the JavaScript's `classify`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Class {
    /// Not protected.
    #[default]
    Free,
    /// SRS.md, CHECKS.md, FAILURE-MODES.md, SKILLS.md, `checks/baseline.json`: an owner record is needed.
    Requirement,
    /// A check file under `checks/`.
    Check,
    /// `.claude/hooks`, the settings, the commit hook.
    Harness,
    /// Rust source under `rust/`.
    Code,
}

/// The hook's work for one call (or the `--gate` command line): reads its input, decides by the families above, logs
/// to `migration-gate.jsonl` and gives the outcome `main` ends with. Skeleton: lets every call through, so the
/// oracle's refusal cases fail on it.
#[must_use]
pub fn entry(_ctx: &Context) -> Outcome {
    Outcome::Pass
}
