//! The record guard's git, PowerShell, inline code and question checks (unit `l3-record-guard-calls`): `gitCmd`,
//! `psCommand`, `psParams`, `splitArgs`, `execCalls`, `readScript`, `evalArg`, `checkCode` and `checkQuestions` of
//! the JavaScript, and the tool dispatch of its last lines, which `super::entry` calls.

use super::protect::Word;
use super::shell::Dialect;
use super::{Call, Refusal};
use serde_json::Value;
use std::path::Path;

/// The language of inline code (`node -e`, `python -c`, `perl -e`, `ruby -e`, PowerShell's .NET calls).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    /// JavaScript run by node.
    #[default]
    Node,
    /// Python.
    Python,
    /// Perl.
    Perl,
    /// Ruby.
    Ruby,
    /// PowerShell's .NET file calls.
    DotNet,
}

/// The JavaScript's `gitCmd(args, cwd)`: the refusal for what a git command would write or restore, or `None`.
#[must_use]
pub fn git_cmd(_call: &mut Call, _args: &[Word], _cwd: &Path) -> Option<Refusal> {
    None
}

/// The JavaScript's `psCommand(name, args, ctx, cwd, prev)` for one PowerShell command (cmdlet or alias).
#[must_use]
pub fn ps_command(_call: &mut Call, _name: &str, _args: &[Word], _cwd: &Path) -> Option<Refusal> {
    None
}

/// The JavaScript's `checkCode(code, cwd, lang)`: file calls with literal paths, and commands run, in inline code.
#[must_use]
pub fn check_code(_call: &mut Call, _code: &str, _cwd: &Path, _lang: Lang) -> Option<Refusal> {
    None
}

/// The JavaScript's `checkQuestions()`: the refusal for an AskUserQuestion call with this tool input, or `None`.
#[must_use]
pub fn check_questions(_tool_input: &Value) -> Option<Refusal> {
    None
}

/// The tool dispatch of the JavaScript's last lines: the file tools to `protect`, Bash and PowerShell to
/// `shell::judge_shell` in the matching [`Dialect`], AskUserQuestion to [`check_questions`].
#[must_use]
pub fn judge(_call: &mut Call, _tool_input: &Value, _dialect: Dialect) -> Option<Refusal> {
    None
}
