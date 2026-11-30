//! One module a hook, and the table `harness-hooks <name>` dispatches on (PLAN.md step 3.1: the ten hooks of
//! `.claude/hooks` it names and the migration hook). Each hook's [`Hook::entry`] reads its own input, environment and
//! clock, writes its own log line, and gives the [`Outcome`] `main` ends with, exactly as its JavaScript hook ends
//! (R-034). Hooks wired in `.claude/settings.json` that are not in this table stay JavaScript.

pub mod count_gate;
pub mod creep_gate;
pub mod fanout_gate;
pub mod journal_watch;
pub mod library_start;
pub mod migration_gate;
pub mod owner_report;
pub mod plan_gate;
pub mod record_guard;
pub mod tier_hook;
pub mod window_ceiling;

use crate::shared::context::Context;
use crate::shared::outcome::Outcome;

/// One hook of the program.
#[derive(Debug, Clone, Copy)]
pub struct Hook {
    /// The name on the command line: the JavaScript hook's file name without `.mjs`.
    pub name: &'static str,
    /// The hook's work for one call.
    pub entry: fn(&Context) -> Outcome,
}

/// The hooks, in PLAN.md's order: every call (window-ceiling, tier-hook, record-guard); helper starts and gates
/// (plan-gate, count-gate, fanout-gate, creep-gate, migration-gate); the rest (owner-report, journal-watch,
/// library-start).
pub const HOOKS: [Hook; 11] = [
    Hook {
        name: "window-ceiling",
        entry: window_ceiling::entry,
    },
    Hook {
        name: "tier-hook",
        entry: tier_hook::entry,
    },
    Hook {
        name: "record-guard",
        entry: record_guard::entry,
    },
    Hook {
        name: "plan-gate",
        entry: plan_gate::entry,
    },
    Hook {
        name: "count-gate",
        entry: count_gate::entry,
    },
    Hook {
        name: "fanout-gate",
        entry: fanout_gate::entry,
    },
    Hook {
        name: "creep-gate",
        entry: creep_gate::entry,
    },
    Hook {
        name: "migration-gate",
        entry: migration_gate::entry,
    },
    Hook {
        name: "owner-report",
        entry: owner_report::entry,
    },
    Hook {
        name: "journal-watch",
        entry: journal_watch::entry,
    },
    Hook {
        name: "library-start",
        entry: library_start::entry,
    },
];

/// The hook called `name`, if the program has it.
#[must_use]
pub fn find(name: &str) -> Option<&'static Hook> {
    HOOKS.iter().find(|h| h.name == name)
}

/// Runs the hook called `name`; an unknown name fails (exit 1) with the list of names, as `node` fails on a script
/// that does not exist.
#[must_use]
pub fn run(name: &str, ctx: &Context) -> Outcome {
    match find(name) {
        Some(hook) => (hook.entry)(ctx),
        None => {
            let names: Vec<&str> = HOOKS.iter().map(|h| h.name).collect();
            Outcome::Fail(format!(
                "harness-hooks: no hook named {name:?}; the hooks are {}",
                names.join(", ")
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{HOOKS, find, run};
    use crate::shared::context::Context;
    use std::path::Path;

    #[test]
    fn every_name_is_found_once() {
        for hook in &HOOKS {
            assert_eq!(HOOKS.iter().filter(|h| h.name == hook.name).count(), 1);
            assert!(find(hook.name).is_some());
        }
    }

    #[test]
    fn an_unknown_name_fails_with_exit_1() {
        let ctx = Context::from_parts(Vec::new(), None, Path::new("."));
        let (code, out, err) = run("no-such-hook", &ctx).parts();
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.contains("no-such-hook"));
    }
}
