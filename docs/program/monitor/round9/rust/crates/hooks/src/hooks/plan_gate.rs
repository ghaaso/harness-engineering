//! plan-gate: the port of `.claude/hooks/plan-gate.mjs`, run as `harness-hooks plan-gate` (unit
//! `l3-plan-gate`). Not ported before: written from the JavaScript and its test file.
//! Oracle: `node crates/hooks/oracle/run.mjs plan-gate` (the hook's `plan-gate.test.mjs` run against this
//! program) and the recorded payloads of FM-01.hooks.

use crate::shared::context::Context;
use crate::shared::outcome::Outcome;

/// The hook's work for one call: it reads its input, environment and clock itself, as the JavaScript hook does, and
/// gives the outcome `main` ends with. Skeleton: lets every call through, so the oracle's refusal cases fail on it.
#[must_use]
pub fn entry(_ctx: &Context) -> Outcome {
    Outcome::Pass
}
