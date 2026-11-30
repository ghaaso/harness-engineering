//! library-start: the port of `.claude/hooks/library-start.mjs`, run as `harness-hooks library-start` (unit
//! `l3-library-start`). Not ported before: written from the JavaScript and its test file.
//! Oracle: `node crates/hooks/oracle/run.mjs library-start` (the SessionStart cases of the hooks' `selftest.mjs` run against this
//! program) and the recorded payloads of FM-01.hooks.

use crate::shared::context::Context;
use crate::shared::outcome::Outcome;

/// The hook's work for one call: it reads its input, environment and clock itself, as the JavaScript hook does, and
/// gives the outcome `main` ends with. Skeleton: lets every call through, so the oracle's refusal cases fail on it.
#[must_use]
pub fn entry(_ctx: &Context) -> Outcome {
    Outcome::Pass
}
