//! The record guard's paths and what is protected (unit `l3-record-guard-paths`): `real`, `winForm`, `canonical`,
//! `locate`, `manifests`, `headEvidence`, `archivedBy`, the journal and seal tests, `holds`, `hit` and
//! `checkFileTool` of the JavaScript. A real path is asked of the file system through `crate::shared::guard` only
//! (FM-22).

use super::{Call, Refusal};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Which kind of checkout of this repository holds a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Checkout {
    /// The main checkout.
    #[default]
    Main,
    /// A worktree whose `.git` file points into the main checkout's.
    Worktree,
}

/// Where a path lies: the checkout's top folder, the path below it (forward slashes) and the checkout's kind.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Located {
    /// The checkout's top folder.
    pub top: PathBuf,
    /// The path below `top`, with `/`.
    pub rel: String,
    /// Main checkout or worktree.
    pub kind: Checkout,
}

/// What a write would do to its target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Changes or replaces the file.
    #[default]
    Overwrite,
    /// Adds after the end.
    Append,
    /// Removes it or renames it away.
    Delete,
    /// Restores it from git's index or HEAD.
    Restore,
}

/// One word of a command as the lexer gives it: its text, and whether it holds an expansion the guard cannot
/// evaluate, a glob, or quotes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Word {
    /// The word's text after quote removal.
    pub v: String,
    /// It holds `$x`, `$(...)` or the like that cannot be evaluated.
    pub dynamic: bool,
    /// It holds `*`, `?` or `[...]` outside quotes.
    pub glob: bool,
    /// It was quoted.
    pub quoted: bool,
}

/// The JavaScript's `canonical(p, cwd)`: one real path for every form of `p` (verbatim and device prefixes, Git
/// Bash's `/c/`, 8.3 names, links, case, trailing dots and spaces, streams), or a refusal when where it lands cannot
/// be told (a UNC path to another machine, a device path).
///
/// # Errors
/// The refusal the JavaScript gives for a path it cannot tell.
pub fn canonical(_p: &str, _cwd: &Path) -> Result<PathBuf, Refusal> {
    Ok(PathBuf::new())
}

/// The JavaScript's `locate(abs)`: the checkout of this repository that holds `abs`, or `None`.
#[must_use]
pub fn locate(_abs: &Path) -> Option<Located> {
    None
}

/// The JavaScript's `hit(w, mode, cwd, verb, opt)`: the refusal for writing `target` in `mode`, or `None` when the
/// write is allowed. `verb` is the word the refusal names (`write`, `remove`, `append to`).
#[must_use]
pub fn hit(
    _call: &mut Call,
    _target: &Word,
    _mode: Mode,
    _cwd: &Path,
    _verb: &str,
) -> Option<Refusal> {
    None
}

/// The JavaScript's `checkFileTool()`: the refusal for a Write, Edit, MultiEdit or NotebookEdit call with this tool
/// input, or `None`.
#[must_use]
pub fn check_file_tool(_call: &mut Call, _tool_input: &Value) -> Option<Refusal> {
    None
}
