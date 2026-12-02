//! The [`World`] of a real tool call: the files of this PC, the process's environment, `protect` for the paths
//! and what is protected, `calls` for git, PowerShell and inline code.

use super::super::calls::{self, Lang};
use super::super::protect::{self, Mode, Word};
use super::super::{Call, Refusal};
use super::judge::World;
use super::text::Environ;
use std::path::{Path, PathBuf};

/// The machine the hook runs on.
#[derive(Debug, Clone, Copy, Default)]
pub struct Host;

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
