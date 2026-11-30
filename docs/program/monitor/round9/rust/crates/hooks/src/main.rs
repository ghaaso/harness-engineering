//! `harness-hooks <name> [--clone=<clone>] [the hook's arguments]`: runs the hook `<name>` (the file name of its
//! JavaScript hook without `.mjs`, as `harness_hooks::hooks::HOOKS` lists them) on the call on standard input, and
//! ends as that hook ends: exit 0 to let the call through (its text, if any, on standard output), 2 to refuse (one
//! line on standard error), 1 where the JavaScript hook throws. An unknown name ends with 1, as `node` does on a
//! missing script.

use harness_hooks::hooks;
use harness_hooks::shared::context::Context;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args_os().map(|a| a.to_string_lossy().into_owned());
    // The program's own name comes first, then the hook's.
    args.next();
    let name = args.next().unwrap_or_default();
    // The clone comes from `--clone=`, else from `CLAUDE_PROJECT_DIR` (Claude Code sets it for every hook), else from
    // the folders above the program.
    let ctx = Context::from_process(args.collect());
    hooks::run(&name, &ctx).finish()
}
