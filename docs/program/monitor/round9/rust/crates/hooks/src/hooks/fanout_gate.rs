//! fanout-gate: the port of `.claude/hooks/fanout-gate.mjs`, run as `harness-hooks fanout-gate` (unit
//! `l3-fanout-gate`). Take-over of `harness-kit/rust/crates/kit-fanout-gate`, a port that already passes the
//! hook's test file: its modules move here, `kit_core::` becoming `crate::shared::`, and its `main` becomes [`entry`].
//! Oracle: `node crates/hooks/oracle/run.mjs fanout-gate` (the hook's `fanout-gate.test.mjs` run against this
//! program) and the recorded payloads of FM-01.hooks.

use crate::shared::context::Context;
use crate::shared::outcome::Outcome;

/// The hook's work for one call: it reads its input, environment and clock itself, as the JavaScript hook does, and
/// gives the outcome `main` ends with. Skeleton: lets every call through, so the oracle's refusal cases fail on it.
#[must_use]
pub fn entry(_ctx: &Context) -> Outcome {
    Outcome::Pass
}
