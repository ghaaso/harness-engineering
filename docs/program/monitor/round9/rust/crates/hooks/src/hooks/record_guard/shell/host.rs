//! The [`World`] of a real tool call: the files of this PC, the process's environment, `protect` for the paths
//! and what is protected, `calls` for git, PowerShell and inline code. Also `hit` with the JavaScript's mode
//! `'touch'`, which `protect::Mode` does not name.

use super::super::calls::{self, Lang};
use super::super::protect::{self, Checkout, Mode, Word};
use super::super::{Call, Refusal};
use super::judge::{World, dyn_refusal};
use super::text::{Environ, cut_utf16};
use std::path::{Path, PathBuf};

/// The machine the hook runs on.
#[derive(Debug, Clone, Copy, Default)]
pub struct Host;

/// The JavaScript's `JOURNAL_TOOL` and `JOURNAL_FIX`.
const JOURNAL_TOOL: &str = "journal files are only added to, and only through node tools/journal.mjs (records as JSON \
     without ids: a dry run first, then --append; library/README.md, \"How to add records\"). A correction is a new \
     record whose \"supersedes\" names the old one.";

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

/// Whether `chars` holds `lit` (ASCII, lower case) at `k`, letter case aside.
fn lit_at(chars: &[char], k: usize, lit: &str) -> bool {
    let mut j = k;
    for l in lit.chars() {
        if chars.get(j).map(char::to_ascii_lowercase) != Some(l) {
            return false;
        }
        j = j.saturating_add(1);
    }
    true
}

/// The JavaScript's `isSealPath(abs)`: `/[\\/]\.git[\\/](?:worktrees[\\/][^\\/]+[\\/])?journal-(?:seal|tool)/i`.
fn is_seal_path(abs: &str) -> bool {
    let c: Vec<char> = abs.chars().collect();
    let sep = |k: usize| matches!(c.get(k), Some('/' | '\\'));
    let seal = |k: usize| lit_at(&c, k, "journal-seal") || lit_at(&c, k, "journal-tool");
    (0..c.len()).any(|i| {
        if !(sep(i) && lit_at(&c, i.saturating_add(1), ".git") && sep(i.saturating_add(5))) {
            return false;
        }
        let k = i.saturating_add(6);
        if seal(k) {
            return true;
        }
        if !(lit_at(&c, k, "worktrees") && sep(k.saturating_add(9))) {
            return false;
        }
        let start = k.saturating_add(10);
        let mut j = start;
        while j < c.len() && !sep(j) {
            j = j.saturating_add(1);
        }
        j > start && sep(j) && seal(j.saturating_add(1))
    })
}

impl Environ for Host {
    fn var(&self, name: &str) -> Option<String> {
        if name.is_empty() || name.contains(['=', '\0']) {
            return None;
        }
        std::env::var_os(name).map(|v| v.to_string_lossy().into_owned())
    }

    fn homedir(&self) -> String {
        self.var("USERPROFILE")
            .or_else(|| {
                let drive = self.var("HOMEDRIVE")?;
                let path = self.var("HOMEPATH")?;
                Some([drive, path].concat())
            })
            .unwrap_or_default()
    }
}

impl World for Host {
    fn hit(
        &mut self,
        call: &mut Call,
        target: &Word,
        mode: Mode,
        cwd: &Path,
        verb: &str,
    ) -> Option<Refusal> {
        protect::hit(call, target, mode, cwd, verb)
    }

    fn touch(&mut self, call: &mut Call, w: &Word, cwd: &Path, verb: &str) -> Option<Refusal> {
        if w.v.is_empty() && !w.dynamic {
            return None;
        }
        if w.dynamic {
            let what = if w.v.is_empty() {
                "a computed path"
            } else {
                w.v.as_str()
            };
            return call.names_journal.then(|| dyn_refusal(what));
        }
        if is_null_device(&w.v) {
            return None;
        }
        let mut v = w.v.clone();
        if w.glob {
            let chars: Vec<char> = v.chars().collect();
            let k = chars
                .iter()
                .position(|c| matches!(c, '*' | '?' | '[' | '{'))
                .unwrap_or(0);
            let upto = chars.get(..=k).unwrap_or(&chars);
            let cut = upto.iter().rposition(|&c| c == '/' || c == '\\');
            v = cut
                .and_then(|c| chars.get(..=c))
                .map(|x| x.iter().collect())
                .unwrap_or_else(|| ".".to_owned());
        }
        let abs = match protect::canonical(&v, cwd) {
            Ok(a) => a,
            Err(r) => return Some(r),
        };
        if abs.as_os_str().is_empty() {
            return None;
        }
        let shown = abs.to_string_lossy();
        if is_seal_path(&shown) {
            let p = cut_utf16(&shown, 200);
            return Some(Refusal {
                why: format!(
                    "record guard (library/README.md rule 1, r57-0056): {p} is the seal of tools/journal.mjs, by \
                     which the journal watch and the commit check tell its writes from others; only the tool \
                     writes it."
                ),
                what: p,
            });
        }
        let at = protect::locate(&abs)?;
        let r = at.rel.to_lowercase();
        if r != "library/journal" && !r.starts_with("library/journal/") {
            return None;
        }
        let named = match at.kind {
            Checkout::Main => at.rel.clone(),
            Checkout::Worktree => {
                format!("{} (in the worktree {})", at.rel, at.top.to_string_lossy())
            }
        };
        Some(Refusal {
            why: format!(
                "record guard (library/README.md rule 1, r57-0056): this command would {verb} {named}, under \
                 library/journal/; {JOURNAL_TOOL}"
            ),
            what: at.rel,
        })
    }

    fn canonical(&mut self, p: &str, cwd: &Path) -> Result<PathBuf, Refusal> {
        protect::canonical(p, cwd)
    }

    fn is_journal_tool(&mut self, abs: &Path) -> bool {
        protect::locate(abs).is_some_and(|at| at.rel.to_lowercase() == "tools/journal.mjs")
    }

    fn read_script(&mut self, abs: &Path) -> Option<String> {
        let meta = std::fs::metadata(abs).ok()?;
        if !meta.is_file() || meta.len() >= 2_000_000 {
            return None;
        }
        std::fs::read(abs)
            .ok()
            .map(|b| String::from_utf8_lossy(&b).into_owned())
    }

    fn stat_dir(&mut self, p: &Path) -> Option<bool> {
        std::fs::metadata(p).ok().map(|m| m.is_dir())
    }

    fn list(&mut self, dir: &Path) -> Option<Vec<String>> {
        let entries = std::fs::read_dir(dir).ok()?;
        Some(
            entries
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect(),
        )
    }

    fn git(&mut self, call: &mut Call, args: &[Word], cwd: &Path) -> Option<Refusal> {
        calls::git_cmd(call, args, cwd)
    }

    fn ps(&mut self, call: &mut Call, name: &str, args: &[Word], cwd: &Path) -> Option<Refusal> {
        calls::ps_command(call, name, args, cwd)
    }

    fn code(&mut self, call: &mut Call, code: &str, cwd: &Path, lang: Lang) -> Option<Refusal> {
        calls::check_code(call, code, cwd, lang)
    }
}

#[cfg(test)]
mod tests {
    use super::is_seal_path;

    #[test]
    fn seal_path_is_found_in_the_main_git_folder_and_a_worktree_s() {
        let found = [
            r"C:\repo\.git\journal-seal.json",
            r"C:\repo\.GIT\Journal-Tool.log",
            r"C:/repo/.git/worktrees/u1/journal-seal",
        ]
        .iter()
        .all(|p| is_seal_path(p));
        assert!(found);
    }

    #[test]
    fn seal_path_is_not_found_elsewhere() {
        let none = [
            r"C:\repo\.git\worktrees\journal-seal",
            r"C:\repo\git\journal-seal",
            r"C:\repo\.git\x\journal-seal",
            r"C:\repo\.gitx\journal-seal",
        ]
        .iter()
        .any(|p| is_seal_path(p));
        assert!(!none);
    }
}
