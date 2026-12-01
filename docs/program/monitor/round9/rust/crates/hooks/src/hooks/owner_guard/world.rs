//! The owner guard's [`World`]: the record guard's shell reading (`hooks::record_guard::shell::judge`) asks it what a
//! write may do, as the JavaScript's copied `judgeShell` and `command` call its own `hit`, `gitCmd`, `psCommand`,
//! `ghCmd` and `checkCode`. Here: `hit` with `dirHolds` and `theirsDirty`, `checkFileTool`, `psCommand`, and the
//! processes the guard starts (git, gh), each with its time limit.

use super::owners::Owners;
use crate::hooks::record_guard::calls::{self, Lang};
use crate::hooks::record_guard::protect::repo::Repo;
use crate::hooks::record_guard::protect::{self, Checkout, Located, Mode, Word};
use crate::hooks::record_guard::shell::host::Host;
use crate::hooks::record_guard::shell::judge::{Halt, Judge, Step, World};
use crate::hooks::record_guard::shell::text::{Environ, PATHS, PsParams, dirname, join};
use crate::hooks::record_guard::{Call, Refusal};
use crate::shared::js;
use serde_json::Value;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// The deleting cmdlets and their aliases.
const PS_DELETE: [&str; 7] = ["remove-item", "ri", "rm", "rmdir", "del", "erase", "rd"];

/// One call as the owner guard judges it.
#[derive(Debug)]
pub(super) struct Owner {
    /// The repository the hook belongs to (the JavaScript's `repo`, `main` and `locate`).
    pub repo: Repo,
    /// The folder the hook belongs to (the JavaScript's `repo`).
    pub dir: PathBuf,
    /// Who has what.
    pub owners: Owners,
    /// `OWNER_GUARD_PR_AUTHOR`, which stands in for gh.
    pub pr_env: Option<String>,
    /// An error the JavaScript throws that is no refusal was met (its hook then lets the call through).
    pub fault: bool,
}

/// `named(at)`: the path below the checkout, with the worktree named when it is not the main one.
pub(super) fn named(at: &Located) -> String {
    match at.kind {
        Checkout::Main => at.rel.clone(),
        Checkout::Worktree => format!("{} (in the worktree {})", at.rel, at.top.to_string_lossy()),
    }
}

/// A word with no expansion, glob or quotes (the JavaScript's `word(v)`).
pub(super) fn word(v: String) -> Word {
    Word {
        v,
        ..Word::default()
    }
}

/// `/^(\/dev\/(null|stdout|stderr|tty)|nul|\$null|con)$/i`.
fn is_null_target(v: &str) -> bool {
    let low = v.to_ascii_lowercase();
    [
        "/dev/null",
        "/dev/stdout",
        "/dev/stderr",
        "/dev/tty",
        "nul",
        "$null",
        "con",
    ]
    .contains(&low.as_str())
}

/// The JavaScript's `lastIndexOf(c, from)` on characters.
fn last_index_of(s: &[char], c: char, from: usize) -> Option<usize> {
    let end = from.saturating_add(1).min(s.len());
    s.get(..end).and_then(|t| t.iter().rposition(|&x| x == c))
}

/// A refusal as a step.
pub(super) fn refuse(what: &str, why: String) -> Halt {
    Halt::Refuse(Refusal {
        what: what.to_owned(),
        why,
    })
}

impl Owner {
    /// The owner guard's `canonical(p, cwd)`: the record guard's, with a path it cannot place taken as `null`.
    pub(super) fn canon(p: &str, cwd: &Path) -> Option<PathBuf> {
        if p.is_empty() || p.contains('\0') {
            return None;
        }
        protect::canonical(p, cwd)
            .ok()
            .filter(|x| !x.as_os_str().is_empty())
    }

    /// The JavaScript's `hit(w, mode, cwd, verb, opt)` for a shell command (rule b).
    ///
    /// # Errors
    /// The refusal for a write to another person's path, or to a folder that holds one.
    pub(super) fn put(
        &self,
        w: &Word,
        mode: Mode,
        cwd: &Path,
        verb: &str,
        untracked: bool,
    ) -> Step<()> {
        if w.v.is_empty() || w.dynamic || is_null_target(&w.v) {
            return Ok(());
        }
        let mut v = w.v.clone();
        if w.glob {
            let chars: Vec<char> = v.chars().collect();
            let k = chars
                .iter()
                .position(|c| matches!(c, '*' | '?' | '[' | '{'))
                .unwrap_or(0);
            let cut = last_index_of(&chars, '/', k).max(last_index_of(&chars, '\\', k));
            v = match cut {
                Some(c) => chars
                    .get(..=c)
                    .map(|x| x.iter().collect())
                    .unwrap_or_default(),
                None => ".".to_owned(),
            };
        }
        let Some(abs) = Self::canon(&v, cwd) else {
            return Ok(());
        };
        let Some(at) = self.repo.locate(&abs) else {
            return Ok(());
        };
        let st = std::fs::metadata(&abs).ok();
        if let Some((p, pat)) = self.owners.path_owner(&at.rel)
            && (mode != Mode::Restore || st.is_some())
        {
            return Err(refuse(
                &at.rel,
                format!(
                    "owner guard (r58-0005, rule b): this command would {verb} {}, which is {}'s (OWNERS.json: paths \
                     \"{pat}\"). {}",
                    named(&at),
                    p.name,
                    super::owners::leave(p)
                ),
            ));
        }
        let Some(st) = st else { return Ok(()) };
        if at.rel.is_empty() && at.kind == Checkout::Worktree && mode == Mode::Delete {
            return Ok(()); // removing a whole worktree
        }
        if !(st.is_dir() || w.glob) || mode == Mode::Touch || (mode == Mode::Append && !w.glob) {
            return Ok(());
        }
        let held = self.dir_holds(&at);
        let Some(&(p, prefix)) = held.first() else {
            return Ok(());
        };
        if mode == Mode::Restore && !their_dirty(&at.top, &held, untracked) {
            return Ok(());
        }
        let mut place = named(&at);
        if place.is_empty() {
            place = at.top.to_string_lossy().into_owned();
        }
        Err(refuse(
            &at.rel,
            format!(
                "owner guard (r58-0005, rule b): this command would {verb} {}{place}, which holds {prefix}, {}'s \
                 (OWNERS.json){}. {} Name the files you mean, outside theirs.",
                if w.glob { "files in " } else { "" },
                p.name,
                if mode == Mode::Restore {
                    " with local changes"
                } else {
                    ""
                },
                super::owners::leave(p)
            ),
        ))
    }

    /// `hitPath(p, mode, cwd, verb, opt)`.
    pub(super) fn hit_path(
        &self,
        p: &str,
        mode: Mode,
        cwd: &Path,
        verb: &str,
        untracked: bool,
    ) -> Step<()> {
        self.put(&word(p.to_owned()), mode, cwd, verb, untracked)
    }

    /// `dirHolds(at)`: the fixed parts of other people's path patterns that lie inside the folder and exist.
    fn dir_holds(&self, at: &Located) -> Vec<(&super::owners::Person, &str)> {
        let r = at.rel.to_lowercase();
        let mut out = Vec::new();
        for p in &self.owners.others {
            for x in &p.paths {
                let lp = x.prefix.as_str();
                if lp.is_empty() {
                    continue;
                }
                let inside = r.is_empty() || lp.to_lowercase().starts_with(&format!("{r}/"));
                if inside && at.top.join(lp).exists() {
                    out.push((p, lp));
                }
            }
        }
        out
    }

    /// `checkFileTool()`: rule a for Write, Edit, MultiEdit and NotebookEdit.
    ///
    /// # Errors
    /// The refusal for a write to another person's path.
    pub(super) fn check_file_tool(
        &self,
        tool: &str,
        ti: &Value,
        cwd0: &Path,
    ) -> Result<(), Refusal> {
        let p = ti
            .get("file_path")
            .filter(|v| js::truthy(v))
            .or_else(|| ti.get("notebook_path"))
            .filter(|v| js::truthy(v));
        let Some(p) = p else { return Ok(()) };
        let Some(abs) = Self::canon(&js::to_string(p), cwd0) else {
            return Ok(());
        };
        let Some(at) = self.repo.locate(&abs).filter(|at| !at.rel.is_empty()) else {
            return Ok(());
        };
        match self.owners.path_owner(&at.rel) {
            Some((own, pat)) => Err(Refusal {
                what: at.rel.clone(),
                why: format!(
                    "owner guard (r58-0005, rule a): this {tool} would write {}, which is {}'s (OWNERS.json: paths \
                     \"{pat}\"). {}",
                    named(&at),
                    own.name,
                    super::owners::leave(own)
                ),
            }),
            None => Ok(()),
        }
    }

    /// The JavaScript's `psCommand(name, args, ctx, cwd, prev)`: the items a deleting cmdlet takes from the pipeline
    /// come as positional words (the shell reading gives them).
    pub(super) fn ps_command(
        &mut self,
        call: &mut Call,
        name: &str,
        args: &[Word],
        cwd: &Path,
    ) -> Step<()> {
        let verb = name;
        if PS_DELETE.contains(&name) {
            let p = PsParams::read(
                args,
                &PATHS,
                &["filter", "include", "exclude", "credential", "stream"],
            );
            if p.has("whatif") {
                return Ok(());
            }
            let mut ts = p.pick(&PATHS);
            ts.extend(p.pos.iter().cloned());
            for t in &ts {
                self.put(t, Mode::Delete, cwd, verb, false)?;
            }
            return Ok(());
        }
        match name {
            "set-content" | "sc" | "add-content" | "ac" | "clear-content" | "clc" => {
                let values = [
                    "value",
                    "encoding",
                    "stream",
                    "filter",
                    "include",
                    "exclude",
                    "credential",
                    "delimiter",
                ];
                let p = PsParams::read(args, &PATHS, &values);
                if p.has("whatif") {
                    return Ok(());
                }
                self.write_to(&p, &PATHS, name == "add-content" || name == "ac", cwd)
            }
            "out-file" | "tee-object" | "tee" => {
                let names = ["filepath", "literalpath", "lp", "path"];
                let p = PsParams::read(
                    args,
                    &names,
                    &["encoding", "width", "inputobject", "variable"],
                );
                let app = p.has("append");
                self.write_to(&p, &names, app, cwd)
            }
            "copy-item" | "cpi" | "cp" | "copy" | "move-item" | "mi" | "mv" | "move" => {
                self.copy_or_move(call, name, args, cwd)
            }
            "rename-item" | "rni" | "ren" => self.rename(args, cwd),
            "new-item" | "ni" => self.new_item(args, cwd),
            "git" => self.git_cmd(call, args, cwd),
            "gh" => self.gh_cmd(args, cwd),
            _ => Ok(()),
        }
    }

    fn write_to(&self, p: &PsParams, names: &[&str], app: bool, cwd: &Path) -> Step<()> {
        let mut ts = p.pick(names);
        if ts.is_empty() {
            ts.extend(p.pos.first().cloned());
        }
        let (mode, verb) = if app {
            (Mode::Append, "append to")
        } else {
            (Mode::Overwrite, "overwrite")
        };
        for t in &ts {
            self.put(t, mode, cwd, verb, false)?;
        }
        Ok(())
    }

    fn copy_or_move(&mut self, call: &mut Call, name: &str, args: &[Word], cwd: &Path) -> Step<()> {
        let names = ["path", "literalpath", "lp", "pspath", "destination"];
        let values = [
            "filter",
            "include",
            "exclude",
            "credential",
            "fromsession",
            "tosession",
        ];
        let p = PsParams::read(args, &names, &values);
        if p.has("whatif") {
            return Ok(());
        }
        let mut q = p.pos.iter().cloned();
        let picked = p.pick(&PATHS);
        let srcs: Vec<Word> = if picked.is_empty() {
            q.next().into_iter().collect()
        } else {
            picked
        };
        let d = p
            .pick(&["destination"])
            .into_iter()
            .next()
            .or_else(|| q.next());
        let moving = ["move-item", "mi", "mv", "move"].contains(&name);
        if moving {
            for s in &srcs {
                self.put(s, Mode::Delete, cwd, "move", false)?;
            }
        }
        if let Some(d) = d.filter(|_| !srcs.is_empty()) {
            let verb = if moving { "move onto" } else { "overwrite" };
            Judge { world: self, call }.dest(&srcs, &d, cwd, verb)?;
        }
        Ok(())
    }

    fn rename(&self, args: &[Word], cwd: &Path) -> Step<()> {
        let p = PsParams::read(
            args,
            &["path", "literalpath", "lp", "pspath", "newname"],
            &["credential"],
        );
        if p.has("whatif") {
            return Ok(());
        }
        let mut q = p.pos.iter().cloned();
        let s = p.pick(&PATHS).into_iter().next().or_else(|| q.next());
        let nn = p.pick(&["newname"]).into_iter().next().or_else(|| q.next());
        let Some(s) = s else { return Ok(()) };
        self.put(&s, Mode::Delete, cwd, "rename", false)?;
        if let Some(nn) = nn.filter(|_| !s.dynamic)
            && let Some(s_abs) = Self::canon(&s.v, cwd)
        {
            let target = join(&dirname(&s_abs.to_string_lossy()), &nn.v);
            self.hit_path(&target, Mode::Overwrite, cwd, "rename onto", false)?;
        }
        Ok(())
    }

    fn new_item(&self, args: &[Word], cwd: &Path) -> Step<()> {
        let p = PsParams::read(
            args,
            &["path", "name"],
            &["itemtype", "type", "value", "target", "credential"],
        );
        if p.has("whatif") {
            return Ok(());
        }
        let (md, vb) = if p.has("force") {
            (Mode::Overwrite, "overwrite (New-Item -Force)")
        } else {
            (Mode::Touch, "make (New-Item)")
        };
        let mut q = p.pos.iter().cloned();
        let at = p.pick(&["path"]).into_iter().next().or_else(|| q.next());
        let nm = p.pick(&["name"]).into_iter().next();
        match (at, nm) {
            (Some(at), Some(nm)) if !at.dynamic => {
                // `join(canonical(...), name)`: a null path makes the JavaScript throw a TypeError
                let base = Self::canon(&at.v, cwd).ok_or(Halt::Fault)?;
                self.hit_path(&join(&base.to_string_lossy(), &nm.v), md, cwd, vb, false)
            }
            (Some(at), _) => self.put(&at, md, cwd, vb, false),
            (None, Some(nm)) => self.put(&nm, md, cwd, vb, false),
            (None, None) => Ok(()),
        }
    }

    /// A step's refusal for the shell reading; a fault is remembered, as the JavaScript's hook would have stopped
    /// there and let the call through.
    fn settle(&mut self, s: Step<()>) -> Option<Refusal> {
        match s {
            Ok(()) => None,
            Err(Halt::Refuse(r)) => Some(r),
            Err(Halt::Fault) => {
                self.fault = true;
                None
            }
        }
    }
}

impl Environ for Owner {
    fn var(&self, name: &str) -> Option<String> {
        Host.var(name)
    }

    fn homedir(&self) -> String {
        Host.homedir()
    }
}

impl World for Owner {
    fn hit(
        &mut self,
        _call: &mut Call,
        target: &Word,
        mode: Mode,
        cwd: &Path,
        verb: &str,
    ) -> Option<Refusal> {
        let s = self.put(target, mode, cwd, verb, false);
        self.settle(s)
    }

    fn canonical(&mut self, p: &str, cwd: &Path) -> Result<PathBuf, Refusal> {
        Ok(Self::canon(p, cwd).unwrap_or_default())
    }

    fn is_journal_tool(&mut self, abs: &Path) -> bool {
        self.repo
            .locate(abs)
            .is_some_and(|at| at.rel.to_lowercase() == "tools/journal.mjs")
    }

    fn read_script(&mut self, abs: &Path) -> Option<String> {
        Host.read_script(abs)
    }

    fn stat_dir(&mut self, p: &Path) -> Option<bool> {
        Host.stat_dir(p)
    }

    fn list(&mut self, dir: &Path) -> Option<Vec<String>> {
        Host.list(dir)
    }

    fn git(&mut self, call: &mut Call, args: &[Word], cwd: &Path) -> Option<Refusal> {
        let s = self.git_cmd(call, args, cwd);
        self.settle(s)
    }

    fn ps(&mut self, call: &mut Call, name: &str, args: &[Word], cwd: &Path) -> Option<Refusal> {
        let s = self.ps_command(call, name, args, cwd);
        self.settle(s)
    }

    fn code(&mut self, call: &mut Call, code: &str, cwd: &Path, lang: Lang) -> Option<Refusal> {
        calls::check_code_with(self, call, code, cwd, lang)
    }

    fn gh(&mut self, _call: &mut Call, args: &[Word], cwd: &Path) -> Option<Refusal> {
        let s = self.gh_cmd(args, cwd);
        self.settle(s)
    }
}

/// `theirsDirty(top, held, untracked)`: whether git reports local changes under the held paths; when it cannot
/// tell, they count as changed.
fn their_dirty(top: &Path, held: &[(&super::owners::Person, &str)], untracked: bool) -> bool {
    let mut args: Vec<String> = vec![
        "-C".to_owned(),
        top.to_string_lossy().into_owned(),
        "status".to_owned(),
        "--porcelain".to_owned(),
        format!("--untracked-files={}", if untracked { "all" } else { "no" }),
        "--".to_owned(),
    ];
    args.extend(held.iter().map(|(_, prefix)| (*prefix).to_owned()));
    run("git", &args, None, 15).is_none_or(|out| !js::trim(&out).is_empty())
}

/// `execFileSync(program, args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], timeout, windowsHide:
/// true })`: its standard output, or `None` where it throws (the program missing, a failure, the time limit).
pub(super) fn run(program: &str, args: &[String], cwd: Option<&Path>, secs: u64) -> Option<String> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    if let Some(d) = cwd {
        cmd.current_dir(d);
    }
    hide_window(&mut cmd);
    let mut child = cmd.spawn().ok()?;
    let Some(mut out) = child.stdout.take() else {
        child.kill().ok();
        child.wait().ok();
        return None;
    };
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let read = out.read_to_end(&mut buf).map(|_| buf);
        tx.send(read).ok();
    });
    match rx.recv_timeout(Duration::from_secs(secs)) {
        Ok(Ok(buf)) => match child.wait() {
            Ok(status) if status.success() => Some(String::from_utf8_lossy(&buf).into_owned()),
            _ => None,
        },
        Ok(Err(_)) | Err(_) => {
            child.kill().ok();
            child.wait().ok();
            None
        }
    }
}

/// `CREATE_NO_WINDOW`, Node's `windowsHide: true`.
#[cfg(windows)]
fn hide_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
fn hide_window(_cmd: &mut Command) {}
