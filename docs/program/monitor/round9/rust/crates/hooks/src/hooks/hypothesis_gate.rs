//! hypothesis-gate: the table entry for the JavaScript hook `hypothesis-gate.mjs`, run as
//! `harness-hooks hypothesis-gate`. Its port is unit `l3-fix-hypothesis-gate`, which takes this file over and writes
//! the hook's body here; until it lands, the entry ends exactly as the program ended on this name before the name was
//! in the table (unit `l3-fix-hook-table`): exit 1 with the unknown-name line of [`super::unknown`], so C-051 and
//! FM-01.hooks see the same runs they saw before the entry.

use crate::shared::context::Context;
use crate::shared::outcome::Outcome;

/// The hook's name on the command line.
const NAME: &str = "hypothesis-gate";

/// The hook's work for one call: the unknown-name ending (see the module's text).
#[must_use]
pub fn entry(_ctx: &Context) -> Outcome {
    super::unknown(NAME)
}
