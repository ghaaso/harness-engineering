//! One module a hook, and the table `harness-hooks <name>` dispatches on: every hook wired in `.claude/settings.json`
//! (R-034, C-051), that is the ten hooks PLAN.md step 3.1 names, the migration hook, and the three wired after the plan
//! was written (got-reminder, hypothesis-gate, owner-guard). Each hook's [`Hook::entry`] reads its own input,
//! environment and clock, writes its own log line, and gives the [`Outcome`] `main` ends with, exactly as its
//! JavaScript hook ends. Until their ports land, the entries of hypothesis-gate and owner-guard end as [`unknown`].

pub mod count_gate;
pub mod creep_gate;
pub mod fanout_gate;
pub mod got_reminder;
pub mod hypothesis_gate;
pub mod journal_watch;
pub mod library_start;
pub mod migration_gate;
pub mod owner_guard;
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
/// library-start); then those wired after the plan (got-reminder, hypothesis-gate, owner-guard).
pub const HOOKS: [Hook; 14] = [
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
    Hook {
        name: "got-reminder",
        entry: got_reminder::entry,
    },
    Hook {
        name: "hypothesis-gate",
        entry: hypothesis_gate::entry,
    },
    Hook {
        name: "owner-guard",
        entry: owner_guard::entry,
    },
];

/// The hook called `name`, if the program has it.
#[must_use]
pub fn find(name: &str) -> Option<&'static Hook> {
    HOOKS.iter().find(|h| h.name == name)
}

/// Runs the hook called `name`; an unknown name ends as [`unknown`].
#[must_use]
pub fn run(name: &str, ctx: &Context) -> Outcome {
    find(name).map_or_else(|| unknown(name), |hook| (hook.entry)(ctx))
}

/// How the program ends on a name it does not run: exit 1 with the list of names, as `node` fails on a script that
/// does not exist.
#[must_use]
pub fn unknown(name: &str) -> Outcome {
    let names: Vec<&str> = HOOKS.iter().map(|h| h.name).collect();
    Outcome::Fail(format!(
        "harness-hooks: no hook named {name:?}; the hooks are {}",
        names.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::{HOOKS, find, run, unknown};
    use crate::shared::context::Context;
    use std::path::Path;

    const AWAITING_PORT: &[&str] = &["hypothesis-gate"];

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

    #[test]
    fn the_entries_awaiting_their_ports_end_as_an_unknown_name() {
        let ctx = Context::from_parts(Vec::new(), None, Path::new("."));
        for name in AWAITING_PORT {
            assert!(find(name).is_some(), "{name}");
            assert_eq!(run(name, &ctx), unknown(name), "{name}");
            let (code, out, err) = run(name, &ctx).parts();
            assert_eq!((code, out.as_str()), (1, ""), "{name}");
            let head = format!("harness-hooks: no hook named {name:?}; the hooks are ");
            assert!(err.starts_with(&head), "{name}");
        }
    }
}
