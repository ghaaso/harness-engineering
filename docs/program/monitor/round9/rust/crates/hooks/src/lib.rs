//! The hooks of `.claude/hooks` in one program (PLAN.md step 3.1; requirements R-034 to R-036 of SRS.md).
//!
//! [`shared`] is what every hook needs: its context (arguments, the clone, kit mode), its input, its log line, the way
//! it ends, transcripts, token counts, paths and JavaScript's own behaviours. It is the harness kit's `kit-core`
//! (`harness-kit/rust/crates/kit-core`), taken over whole so that the six hooks the kit has ported move here with their
//! imports changed only; `canonicalize` sits in [`shared::guard`] alone (FM-22). [`hooks`] holds one module a hook and
//! the table `harness-hooks <name>` dispatches on.

/// The `regex` crate (version 1): `harness_hooks::regex::Regex`. Its classes are Unicode-wide where JavaScript's are
/// ASCII; see `harness-kit/rust/DESIGN.md` ("JavaScript behaviours that are easy to get wrong") before porting a
/// pattern.
pub use regex;

pub mod hooks;
pub mod shared;
