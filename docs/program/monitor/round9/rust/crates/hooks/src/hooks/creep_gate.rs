//! creep-gate: the port of `.claude/hooks/creep-gate.mjs`, run as `harness-hooks creep-gate` (unit
//! `l3-creep-gate`). Take-over of `harness-kit/rust/crates/kit-creep-gate`, a port that already passes the
//! hook's test file: its modules move here, `kit_core::` becoming `crate::shared::`, and its `main` becomes [`entry`].
//! Oracle: `node crates/hooks/oracle/run.mjs creep-gate` (the hook's `creep-gate.test.mjs` run against this
//! program) and the recorded payloads of FM-01.hooks.

use crate::shared::context::Context;
use crate::shared::outcome::Outcome;

/// The hook's work for one call: it reads its input, environment and clock itself, as the JavaScript hook does, and
/// gives the outcome `main` ends with. Skeleton: lets every call through, so the oracle's refusal cases fail on it.
#[must_use]
pub fn entry(_ctx: &Context) -> Outcome {
    Outcome::Pass
}
