//! The record guard's shell reading (unit `l3-record-guard-shell`): the lexer (simple commands with their words,
//! redirections, heredoc bodies and command substitutions), `expand`, `operands`, `optionsOf`, `judgeShell` and
//! `command` with `inPlace`, `dest`, `findCmd`, `shortHas` and `isPath` of the JavaScript. Git and PowerShell
//! commands are handed to `super::calls`; every target to `super::protect::hit`.

use super::protect::Word;
use super::{Call, Refusal};
use std::path::{Path, PathBuf};

/// Which shell a command line is read as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Dialect {
    /// Bash (Git Bash on this PC).
    #[default]
    Sh,
    /// PowerShell.
    Ps,
}

/// A redirection of a simple command: its target word and whether it appends.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Redirect {
    /// The target.
    pub target: Word,
    /// `>>` rather than `>`.
    pub append: bool,
}

/// One simple command as the lexer gives it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Simple {
    /// The command's words, its name first.
    pub words: Vec<Word>,
    /// Its redirections.
    pub redirects: Vec<Redirect>,
    /// The command lines inside its command substitutions and here-strings, judged in turn.
    pub inner: Vec<String>,
}

/// The JavaScript's `lex(src, mode)`: the simple commands of a command line, in order.
#[must_use]
pub fn lex(_src: &str, _dialect: Dialect) -> Vec<Simple> {
    Vec::new()
}

/// The JavaScript's `judgeShell(src, mode, cwd, depth)`: the first refusal among the writes of the command line
/// `src`, or `None`. `depth` counts nested command lines (substitutions, `bash -c`, scripts).
#[must_use]
pub fn judge_shell(
    _call: &mut Call,
    _src: &str,
    _dialect: Dialect,
    _cwd: &Path,
    _depth: u32,
) -> Option<Refusal> {
    None
}

/// The JavaScript's `command(words, c, prev, ctx, cwd)` for one simple command: the working folder after it (a `cd`
/// changes it), or the refusal for what it writes.
///
/// # Errors
/// The refusal for a write the command makes.
pub fn command(_call: &mut Call, _simple: &Simple, _cwd: &Path) -> Result<PathBuf, Refusal> {
    Ok(PathBuf::new())
}
