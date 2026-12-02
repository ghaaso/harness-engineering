//! The record guard's shell reading (unit `l3-record-guard-shell`): the lexer (simple commands with their words,
//! redirections, heredoc bodies and command substitutions), `expand`, `operands`, `optionsOf`, `judgeShell` and
//! `command` with `inPlace`, `dest`, `findCmd`, `shortHas` and `isPath` of the JavaScript. Git and PowerShell
//! commands are handed to `super::calls`; every target to `super::protect::hit`.
//!
//! The JavaScript reads cmd.exe lines too (`cmd /c ...`); that third shell is internal to this module.
//! Its oracle: `shell/oracle.mjs` runs the JavaScript's lines 356 to 800 on the cases of `shell/oracle.json`, whose
//! expected values the tests compare this module with.

mod glob;
pub(crate) mod host;
pub(crate) mod judge;
pub(crate) mod lexer;
#[cfg(test)]
mod tests;
pub(crate) mod text;

use super::protect::Word;
use super::{Call, Refusal};
use host::Host;
use judge::{Halt, Judge};
use lexer::Shell;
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

impl From<Dialect> for Shell {
    fn from(d: Dialect) -> Self {
        match d {
            Dialect::Sh => Self::Sh,
            Dialect::Ps => Self::Ps,
        }
    }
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

/// The JavaScript's `lex(src, mode)`: the simple commands of a command line, in order. A variable stays in its
/// word as `\u{1}NAME\u{1}`, as the JavaScript keeps it until the word is judged.
#[must_use]
pub fn lex(src: &str, dialect: Dialect) -> Vec<Simple> {
    lexer::lex(src, dialect.into())
        .into_iter()
        .map(|c| Simple {
            words: c.words,
            redirects: c
                .redirs
                .into_iter()
                .map(|r| Redirect {
                    target: r.target,
                    append: r.append,
                })
                .collect(),
            inner: c.subs,
        })
        .collect()
}

/// The JavaScript's `judgeShell(src, mode, cwd, depth)`: the first refusal among the writes of the command line
/// `src`, or `None`. `depth` counts nested command lines (substitutions, `bash -c`, scripts). Where the JavaScript
/// throws an error that is no refusal (its hook then lets the call through), this gives `None` too.
#[must_use]
pub fn judge_shell(
    call: &mut Call,
    src: &str,
    dialect: Dialect,
    cwd: &Path,
    depth: u32,
) -> Option<Refusal> {
    let mut host = Host;
    let mut judge = Judge {
        world: &mut host,
        call,
    };
    match judge.judge_shell(src, dialect.into(), cwd, depth) {
        Err(Halt::Refuse(r)) => Some(r),
        Ok(()) | Err(Halt::Fault) => None,
    }
}

/// The JavaScript's `command(words, c, prev, ctx, cwd)` for one simple command: the working folder after it (a `cd`
/// changes it), or the refusal for what it writes. The command is read as Bash with no variables set and nothing
/// piped into it; its redirections and substitutions are `judge_shell`'s to judge.
///
/// # Errors
/// The refusal for a write the command makes.
pub fn command(call: &mut Call, simple: &Simple, cwd: &Path) -> Result<PathBuf, Refusal> {
    let mut host = Host;
    let mut judge = Judge {
        world: &mut host,
        call,
    };
    match judge.simple(&simple.words, cwd) {
        Ok(p) => Ok(p),
        Err(Halt::Refuse(r)) => Err(r),
        Err(Halt::Fault) => Ok(cwd.to_path_buf()),
    }
}

/// The JavaScript's `shortHas(o, ch, valued)`: whether the short option or cluster `o` (`-f`, `-qf`) holds the
/// letter `ch` before any letter of `valued` (whose value follows).
#[must_use]
pub fn short_has(o: &str, ch: char, valued: &str) -> bool {
    let Some(rest) = o.strip_prefix('-') else {
        return false;
    };
    if rest.is_empty() || !rest.chars().all(|c| c.is_ascii_alphanumeric()) {
        return false;
    }
    for c in rest.chars() {
        if c == ch {
            return true;
        }
        if valued.contains(c) {
            return false;
        }
    }
    false
}

/// The JavaScript's `isPath(w, cwd)`: whether the word names something that exists (a path, not a branch).
///
/// # Errors
/// The refusal `canonical` gives for a path whose place cannot be told.
pub fn is_path(w: &Word, cwd: &Path) -> Result<bool, Refusal> {
    if w.dynamic || w.v.is_empty() || w.v.contains('\0') {
        return Ok(false);
    }
    let p = super::protect::canonical(&w.v, cwd)?;
    Ok(!p.as_os_str().is_empty() && std::fs::metadata(&p).is_ok())
}
