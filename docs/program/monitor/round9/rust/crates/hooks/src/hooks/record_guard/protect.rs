//! The record guard's paths and what is protected (unit `l3-record-guard-paths`): `real`, `winForm`, `canonical`,
//! `locate`, `manifests`, `headEvidence`, `archivedBy`, the journal and seal tests, `holds`, `hit` and
//! `checkFileTool` of the JavaScript. A real path is asked of the file system through `crate::shared::guard` only
//! (FM-22).
//!
//! The repository the guard protects is the program's clone (`Context::from_env`), as the JavaScript's is the folder
//! two above its own file; its main checkout is found from there once per process.

mod git;
mod place;
pub(crate) mod repo;
#[cfg(test)]
mod tests;

use super::{Call, Refusal};
use crate::shared::js;
use repo::Repo;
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
    /// Makes the file or changes its times (`touch`, `New-Item` without `-Force`): judged only under
    /// `library/journal/`.
    Touch,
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

/// The folder whose committed files are archived evidence (CLAUDE.md rule 1).
const EVIDENCE: &str = "docs/program/evidence";
/// How a journal record is corrected.
const JOURNAL_FIX: &str = "A correction is a new record whose \"supersedes\" names the old one.";

/// The JavaScript's `JOURNAL_TOOL`: how journal records are added.
fn journal_tool() -> String {
    format!(
        "journal files are only added to, and only through node tools/journal.mjs (records as JSON without ids: a dry \
         run first, then --append; library/README.md, \"How to add records\"). {JOURNAL_FIX}"
    )
}

/// `String(s).slice(0, n)`: the first `n` UTF-16 units of `s` (a pair cut in half leaves U+FFFD, as Node writes a
/// lone surrogate).
fn cut(s: &str, n: usize) -> String {
    let units = js::utf16(s);
    String::from_utf16_lossy(units.get(..n).unwrap_or(&units))
}

/// The JavaScript's `canonical(p, cwd)`: one real path for every form of `p` (verbatim and device prefixes, Git
/// Bash's `/c/`, 8.3 names, links, case, trailing dots and spaces, streams), or a refusal when where it lands cannot
/// be told (a share of this PC that is not a drive's, a device path). An empty path stands for the JavaScript's
/// `null`: `p` empty or holding NUL.
///
/// # Errors
/// The refusal the JavaScript gives for a path it cannot tell.
pub fn canonical(p: &str, cwd: &Path) -> Result<PathBuf, Refusal> {
    place::canonical(p, cwd)
}

/// The JavaScript's `locate(abs)`: the checkout of this repository that holds `abs`, or `None`.
#[must_use]
pub fn locate(abs: &Path) -> Option<Located> {
    Repo::program().locate(abs)
}

/// The JavaScript's `hit(w, mode, cwd, verb)`: the refusal for writing `target` in `mode`, or `None` when the
/// write is allowed. `verb` is the word the refusal names (`write`, `remove`, `append to`).
#[must_use]
pub fn hit(call: &mut Call, target: &Word, mode: Mode, cwd: &Path, verb: &str) -> Option<Refusal> {
    hit_with_untracked(call, target, mode, cwd, verb, false)
}

/// [`hit`] with the JavaScript's `opt.untracked`: for [`Mode::Restore`], whether new journal files git does not
/// track count as changes the restore would drop (`git stash -u` or `--all`).
#[must_use]
pub fn hit_with_untracked(
    call: &mut Call,
    target: &Word,
    mode: Mode,
    cwd: &Path,
    verb: &str,
    untracked: bool,
) -> Option<Refusal> {
    let write = Write {
        word: target,
        mode,
        cwd,
        verb,
        untracked,
    };
    judge_hit(Repo::program(), call, &write).err()
}

/// The JavaScript's `checkFileTool()`: the refusal for a Write, Edit, MultiEdit or NotebookEdit call with this tool
/// input, or `None`.
#[must_use]
pub fn check_file_tool(call: &mut Call, tool_input: &Value) -> Option<Refusal> {
    judge_file_tool(Repo::program(), call, tool_input).err()
}

/// One write a command would make: the arguments of the JavaScript's `hit`.
struct Write<'a> {
    /// The target as the lexer gives it.
    word: &'a Word,
    /// What the write does to it.
    mode: Mode,
    /// The folder a relative target is taken from.
    cwd: &'a Path,
    /// The verb the refusal names.
    verb: &'a str,
    /// `opt.untracked` (restore only).
    untracked: bool,
}

/// The JavaScript's `named(at)`: the path below the checkout, with the worktree named when it is not the main one.
fn named(at: &Located) -> String {
    match at.kind {
        Checkout::Main => at.rel.clone(),
        Checkout::Worktree => format!("{} (in the worktree {})", at.rel, at.top.to_string_lossy()),
    }
}

/// `named(at) || at.top`.
fn named_or_top(at: &Located) -> String {
    let n = named(at);
    if n.is_empty() {
        at.top.to_string_lossy().into_owned()
    } else {
        n
    }
}

/// The JavaScript's `isJournal(rel)`: `/^library\/journal\/.+\.jsonl$/i`.
fn is_journal(rel: &str) -> bool {
    let low = rel.to_ascii_lowercase();
    low.strip_prefix("library/journal/")
        .and_then(|rest| rest.strip_suffix(".jsonl"))
        .is_some_and(|mid| {
            !mid.is_empty()
                && !mid
                    .chars()
                    .any(|c| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'))
        })
}

/// The JavaScript's `inJournal(at)`: `library/journal` or a place under it.
fn in_journal(rel: &str) -> bool {
    let r = rel.to_lowercase();
    r == "library/journal" || r.starts_with("library/journal/")
}

/// The JavaScript's `sealRefusal(p)`.
fn seal_refusal(p: &str) -> Refusal {
    let shown = cut(p, 200);
    Refusal {
        what: shown.clone(),
        why: format!(
            "record guard (library/README.md rule 1, r57-0056): {shown} is the seal of tools/journal.mjs, by which the \
             journal watch and the commit check tell its writes from others; only the tool writes it."
        ),
    }
}

/// The JavaScript's `dynRefusal(what)`: `\u{1}NAME\u{1}` is shown as `$NAME`.
fn dyn_refusal(what: &str) -> Refusal {
    Refusal {
        what: cut(what, 120),
        why: format!(
            "record guard (library/README.md rule 1, r57-0056): this command names the journal and writes to {}, a path \
             the guard cannot read, so whether it writes under library/journal/ cannot be told. Records are added only \
             through node tools/journal.mjs; write anything else to a literal path.",
            cut(&dollar_names(what), 120)
        ),
    }
}

/// `s.replace(/\u0001([^\u0001]*)\u0001/g, '$$$1')`.
fn dollar_names(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some((before, after)) = rest.split_once('\u{1}') {
        out.push_str(before);
        if let Some((name, tail)) = after.split_once('\u{1}') {
            out.push('$');
            out.push_str(name);
            rest = tail;
        } else {
            out.push('\u{1}');
            rest = after;
            break;
        }
    }
    out.push_str(rest);
    out
}

/// `/^(\/dev\/(null|stdout|stderr|tty)|nul|\$null|con)$/i`.
fn is_null_device(v: &str) -> bool {
    [
        "/dev/null",
        "/dev/stdout",
        "/dev/stderr",
        "/dev/tty",
        "nul",
        "$null",
        "con",
    ]
    .iter()
    .any(|d| v.eq_ignore_ascii_case(d))
}

/// The folder a glob's files lie in: the text up to the last slash at or before the first of `*?[{`, or `.`.
fn glob_folder(v: &str) -> String {
    let from = v.find(['*', '?', '[', '{']).unwrap_or(0);
    let hay = v.get(..from.saturating_add(1)).unwrap_or("");
    let end = hay.rfind(['/', '\\']).map_or(0, |i| i.saturating_add(1));
    match v.get(..end) {
        Some(head) if !head.is_empty() => head.to_owned(),
        _ => ".".to_owned(),
    }
}

/// The JavaScript's `archivedBy(at)`: why the file at `at` is archived evidence, or `None`.
fn archived_by(repo: &Repo, at: &Located) -> Result<Option<String>, Refusal> {
    let low = at.rel.to_lowercase();
    if low == "recovered" || low.starts_with("recovered/") {
        return Ok(Some("under recovered/".to_owned()));
    }
    let m = repo.manifests(&at.rel)?;
    if m.src.contains(&low) {
        return Ok(Some("listed by migration/source-manifest.json".to_owned()));
    }
    if m.clinic.contains(&low) {
        return Ok(Some("listed by migration/clinic-manifest.json".to_owned()));
    }
    let evidence_dir = format!("{EVIDENCE}/");
    if low.starts_with(&evidence_dir) && repo.head_evidence(&at.top, &at.rel)?.contains(&low) {
        return Ok(Some(format!(
            "committed under {evidence_dir}, which CLAUDE.md rule 1 names"
        )));
    }
    Ok(None)
}

/// The JavaScript's `holds(at, mode)`: what the folder at `at` (or the files a pattern names in it) holds that
/// `mode` would harm, or `None`.
fn holds(repo: &Repo, at: &Located, mode: Mode) -> Result<Option<String>, Refusal> {
    let r = at.rel.to_lowercase();
    if r.is_empty() && at.kind == Checkout::Worktree && mode == Mode::Delete {
        return Ok(None);
    }
    let has = |p: &str| {
        r.is_empty()
            || p == r
            || p.strip_prefix(r.as_str())
                .is_some_and(|t| t.starts_with('/'))
    };
    let journal = r.is_empty()
        || "library/journal/".starts_with(&format!("{r}/"))
        || r == "library/journal"
        || r.starts_with("library/journal/");
    if r == "recovered" || r.starts_with("recovered/") || has("recovered/x") {
        return Ok(Some("archived evidence (recovered/)".to_owned()));
    }
    if repo.manifests(&at.rel)?.all.iter().any(|p| has(p)) {
        return Ok(Some("archived evidence listed by the manifests".to_owned()));
    }
    let evidence_dir = format!("{EVIDENCE}/");
    if (r == "docs" || r == "docs/program" || r == EVIDENCE || r.starts_with(&evidence_dir))
        && repo.head_evidence(&at.top, &at.rel)?.iter().any(|p| has(p))
    {
        return Ok(Some(format!(
            "archived evidence committed under {evidence_dir}"
        )));
    }
    if journal {
        return Ok(Some("journal files".to_owned()));
    }
    Ok(None)
}

/// The JavaScript's `hit`, against the given repository.
fn judge_hit(repo: &Repo, call: &Call, w: &Write<'_>) -> Result<(), Refusal> {
    let word = w.word;
    if word.v.is_empty() && !word.dynamic {
        return Ok(());
    }
    if word.dynamic {
        if call.names_journal && w.mode != Mode::Restore {
            let what = if word.v.is_empty() {
                "a computed path"
            } else {
                word.v.as_str()
            };
            return Err(dyn_refusal(what));
        }
        return Ok(());
    }
    if is_null_device(&word.v) {
        return Ok(());
    }
    let v = if word.glob {
        glob_folder(&word.v)
    } else {
        word.v.clone()
    };
    let abs = place::canonical(&v, w.cwd)?;
    if abs.as_os_str().is_empty() {
        return Ok(());
    }
    let text = abs.to_string_lossy();
    if w.mode != Mode::Restore && place::is_seal_path(&text) {
        return Err(seal_refusal(&text));
    }
    let Some(at) = repo.locate(&abs) else {
        return Ok(());
    };
    if w.mode != Mode::Restore && in_journal(&at.rel) {
        return Err(Refusal {
            what: at.rel.clone(),
            why: format!(
                "record guard (library/README.md rule 1, r57-0056): this command would {} {}, under library/journal/; {}",
                w.verb,
                named(&at),
                journal_tool()
            ),
        });
    }
    if w.mode == Mode::Touch {
        return Ok(());
    }
    let Ok(meta) = std::fs::metadata(&abs) else {
        // nothing there: a new file, or nothing to remove
        return Ok(());
    };
    let is_dir = meta.is_dir() || word.glob;
    if w.mode == Mode::Restore {
        return judge_restore(&at, is_dir, w);
    }
    if is_dir {
        if !word.glob && w.mode == Mode::Append {
            return Ok(());
        }
        if let Some(what) = holds(repo, &at, w.mode)? {
            return Err(Refusal {
                what: at.rel.clone(),
                why: format!(
                    "record guard (CLAUDE.md rule 1; library/README.md rule 1): this command would {} {}{}, which holds \
                     {what}. Archived evidence is never changed, renamed or deleted, and the journal is only added to. \
                     Name the files you mean, outside those.",
                    w.verb,
                    if word.glob { "files in " } else { "" },
                    named_or_top(&at)
                ),
            });
        }
        return Ok(());
    }
    if let Some(src) = archived_by(repo, &at)? {
        return Err(Refusal {
            what: at.rel.clone(),
            why: format!(
                "record guard (CLAUDE.md rule 1): this command would {} {}, archived evidence ({src}); it is never \
                 edited, renamed, deleted or normalised. Put new work in a new file.",
                w.verb,
                named(&at)
            ),
        });
    }
    Ok(())
}

/// A restore from git's index or HEAD: the repair for archived evidence, refused only when it would drop journal
/// lines added since the last commit.
fn judge_restore(at: &Located, is_dir: bool, w: &Write<'_>) -> Result<(), Refusal> {
    let r = at.rel.to_lowercase();
    let jp = if !is_dir {
        is_journal(&at.rel).then(|| at.rel.clone())
    } else if r.is_empty() || r == "library" || r == "library/journal" {
        Some("library/journal".to_owned())
    } else if r.starts_with("library/journal/") {
        Some(at.rel.clone())
    } else {
        None
    };
    match jp {
        Some(jp) if git::journal_dirty(&at.top, &jp, w.untracked) => Err(Refusal {
            what: at.rel.clone(),
            why: format!(
                "record guard (library/README.md rule 1): this command would {} {}, dropping journal lines added since \
                 the last commit (git status shows changes under {jp}); the journal is only added to. Commit the new \
                 lines first, or name other files. {JOURNAL_FIX}",
                w.verb,
                named_or_top(at)
            ),
        }),
        _ => Ok(()),
    }
}

/// The JavaScript's `checkFileTool()`, against the given repository.
fn judge_file_tool(repo: &Repo, call: &Call, ti: &Value) -> Result<(), Refusal> {
    let pick = |key: &str| ti.get(key).filter(|v| js::truthy(v));
    let Some(p) = pick("file_path").or_else(|| pick("notebook_path")) else {
        return Ok(());
    };
    let cwd0 = if call.cwd.as_os_str().is_empty() {
        repo.dir()
    } else {
        call.cwd.as_path()
    };
    let abs = place::canonical(&js::to_string(p), cwd0)?;
    if abs.as_os_str().is_empty() {
        return Ok(());
    }
    let text = abs.to_string_lossy();
    if place::is_seal_path(&text) {
        return Err(seal_refusal(&text));
    }
    let Some(at) = repo.locate(&abs) else {
        return Ok(());
    };
    if at.rel.is_empty() {
        return Ok(());
    }
    if in_journal(&at.rel) {
        return Err(Refusal {
            what: at.rel.clone(),
            why: format!(
                "record guard (library/README.md rule 1, r57-0056): {} is under library/journal/; no {} writes there: {}",
                named(&at),
                call.tool,
                journal_tool()
            ),
        });
    }
    if !abs.exists() {
        // a new file is always allowed
        return Ok(());
    }
    if let Some(src) = archived_by(repo, &at)? {
        return Err(Refusal {
            what: at.rel.clone(),
            why: format!(
                "record guard (CLAUDE.md rule 1): {} is archived evidence ({src}); it is never edited, renamed or \
                 normalised. Put new work in a new file.",
                named(&at)
            ),
        });
    }
    Ok(())
}
