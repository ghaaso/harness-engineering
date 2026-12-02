//! The JavaScript's `gitCmd(args, cwd)`: what a git command would remove, move, restore, overwrite or put away.

use super::super::protect::{self, Mode, Word};
use super::super::shell::{self, short_has};
use super::super::{Call, Refusal};
use super::{Halt, Step, canonical, dyn_refusal, hit, hit_path, operands, options_of, word};
use crate::shared::js;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// How a journal record is corrected (the JavaScript's `JOURNAL_FIX`).
const JOURNAL_FIX: &str = "A correction is a new record whose \"supersedes\" names the old one.";

/// git's options before the subcommand that take the next word.
const GLOBAL_VALUED: [&str; 7] = [
    "-c",
    "--git-dir",
    "--work-tree",
    "--namespace",
    "--super-prefix",
    "--config-env",
    "--exec-path",
];

fn is_path(w: &Word, cwd: &Path) -> Step<bool> {
    shell::is_path(w, cwd).map_err(Halt::Refuse)
}

/// `whole(verb, untracked)`: the whole working tree of the checkout set back.
fn whole(call: &mut Call, gcwd: &Path, verb: &str, untracked: bool) -> Step<()> {
    if let Some(at) = protect::locate(gcwd) {
        let top = word(at.top.to_string_lossy().into_owned());
        super::check(protect::hit_with_untracked(
            call,
            &top,
            Mode::Restore,
            gcwd,
            verb,
            untracked,
        ))?;
    }
    Ok(())
}

/// The JavaScript's `gitCmd(args, cwd)`.
pub(super) fn git_cmd(call: &mut Call, args: &[Word], cwd: &Path) -> Step<()> {
    let mut k = 0usize;
    let mut gcwd: PathBuf = cwd.to_path_buf();
    while let Some(a) = args.get(k).filter(|a| a.v.starts_with('-')) {
        let next = args.get(k.saturating_add(1));
        if a.v == "-C"
            && let Some(n) = next
        {
            if !n.dynamic
                && let Some(p) = canonical(&n.v, &gcwd)?
            {
                gcwd = p;
            }
            k = k.saturating_add(2);
            continue;
        }
        if GLOBAL_VALUED.contains(&a.v.as_str()) {
            k = k.saturating_add(2);
            continue;
        }
        k = k.saturating_add(1);
    }
    let sub = args.get(k).map(|a| a.v.as_str()).unwrap_or_default();
    let rest = args.get(k.saturating_add(1)..).unwrap_or_default();
    let opts = options_of(rest);
    let gcwd = gcwd.as_path();
    match sub {
        "rm" => {
            for t in operands(rest, &["--pathspec-from-file"]) {
                hit(call, &t, Mode::Delete, gcwd, "remove (git rm)")?;
            }
            Ok(())
        }
        "mv" => {
            let o = operands(rest, &[]);
            if let Some((last, srcs)) = o.split_last() {
                for s in srcs {
                    hit(call, s, Mode::Delete, gcwd, "move (git mv)")?;
                }
                if !srcs.is_empty() {
                    super::ps::dest(call, srcs, last, gcwd, "move onto (git mv)")?;
                }
            }
            Ok(())
        }
        "checkout" => checkout(call, rest, &opts, gcwd),
        "restore" => restore(call, rest, &opts, gcwd),
        "revert" | "reset" => {
            revisions(call, sub, rest, gcwd)?;
            if sub == "reset"
                && opts
                    .iter()
                    .any(|o| o == "--hard" || o == "--merge" || o == "--keep")
                && let Some(at) = protect::locate(gcwd)
            {
                hit_path(
                    call,
                    &at.top.to_string_lossy(),
                    Mode::Restore,
                    gcwd,
                    "reset (git reset --hard)",
                )?;
            }
            Ok(())
        }
        "switch" => {
            if opts
                .iter()
                .any(|o| o == "--force" || o == "--discard-changes" || short_has(o, 'f', "cC"))
            {
                whole(
                    call,
                    gcwd,
                    "set back, throwing away local changes (git switch --discard-changes),",
                    true,
                )?;
            }
            Ok(())
        }
        "stash" => stash(call, rest, gcwd),
        "clean" => {
            if opts
                .iter()
                .any(|o| o == "--dry-run" || super::letters_hold(o, 'n'))
            {
                return Ok(());
            }
            let mut o = operands(rest, &["-e", "--exclude"]);
            if o.is_empty() {
                o.push(word(gcwd.to_string_lossy().into_owned()));
            }
            for t in &o {
                hit(call, t, Mode::Delete, gcwd, "clean (git clean)")?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn checkout(call: &mut Call, rest: &[Word], opts: &[String], gcwd: &Path) -> Step<()> {
    let dd = rest.iter().position(|a| a.v == "--");
    // -f with a branch or commit, or with nothing: the working tree is set to it and local changes are thrown away
    // (untracked files the target holds are overwritten too)
    if opts
        .iter()
        .any(|o| o == "--force" || short_has(o, 'f', "bB"))
    {
        let o = operands(
            rest,
            &["--conflict", "--pathspec-from-file", "-b", "-B", "--orphan"],
        );
        if dd.is_none() && o.len() <= 1 {
            let first_is_path = match o.first() {
                Some(w) => is_path(w, gcwd)?,
                None => false,
            };
            if !first_is_path {
                return whole(
                    call,
                    gcwd,
                    "set back, throwing away local changes (git checkout -f),",
                    true,
                );
            }
        }
    }
    if opts
        .iter()
        .any(|o| ["-b", "-B", "--orphan"].contains(&o.as_str()))
    {
        return Ok(());
    }
    let valued = ["--conflict", "--pathspec-from-file"];
    let (tree, paths): (Option<Word>, Vec<Word>) = match dd {
        Some(dd) => (
            operands(rest.get(..dd).unwrap_or_default(), &valued)
                .into_iter()
                .next(),
            rest.get(dd.saturating_add(1)..)
                .unwrap_or_default()
                .to_vec(),
        ),
        None => {
            let mut o = operands(rest, &valued);
            if o.len() >= 2 {
                let first = o.remove(0);
                (Some(first), o)
            } else {
                (None, o)
            }
        }
    };
    let (mode, verb) = match &tree {
        Some(t) if t.v != "HEAD" => (
            Mode::Overwrite,
            format!("overwrite with the copy from {} (git checkout)", t.v),
        ),
        _ => (Mode::Restore, "restore (git checkout)".to_owned()),
    };
    for t in &paths {
        hit(call, t, mode, gcwd, &verb)?;
    }
    Ok(())
}

fn restore(call: &mut Call, rest: &[Word], opts: &[String], gcwd: &Path) -> Step<()> {
    let mut source: Option<String> = None;
    for (e, a) in rest.iter().enumerate() {
        if a.v == "-s" || a.v == "--source" {
            source = rest.get(e.saturating_add(1)).map(|n| n.v.clone());
        } else if let Some(s) = a.v.strip_prefix("--source=") {
            source = Some(s.to_owned());
        }
    }
    let staged = opts
        .iter()
        .any(|o| o == "--staged" || super::letters_hold(o, 'S'));
    let worktree = opts
        .iter()
        .any(|o| o == "--worktree" || super::letters_hold(o, 'W'));
    if staged && !worktree {
        return Ok(());
    }
    // `!source || source === 'HEAD'`: an empty source restores too
    let (mode, verb) = match source.as_deref() {
        Some(s) if !s.is_empty() && s != "HEAD" => (
            Mode::Overwrite,
            format!("overwrite with the copy from {s} (git restore)"),
        ),
        _ => (Mode::Restore, "restore (git restore)".to_owned()),
    };
    for t in operands(
        rest,
        &["-s", "--source", "--pathspec-from-file", "--conflict"],
    ) {
        hit(call, &t, mode, gcwd, &verb)?;
    }
    Ok(())
}

/// The revisions of `git revert` and `git reset`: each one whose commits take journal lines out of the branch is
/// refused.
fn revisions(call: &mut Call, sub: &str, rest: &[Word], gcwd: &Path) -> Step<()> {
    let candidates: Vec<Word> = if sub == "revert" {
        operands(
            rest,
            &[
                "-m",
                "--mainline",
                "-S",
                "--gpg-sign",
                "--strategy",
                "-X",
                "--strategy-option",
                "--cleanup",
            ],
        )
    } else if rest.iter().any(|a| a.v == "--") {
        Vec::new()
    } else {
        operands(rest, &["--pathspec-from-file"])
    };
    // every operand is tested before any is judged, as the JavaScript's `filter` does
    let mut revs = Vec::new();
    for a in candidates {
        if !is_path(&a, gcwd)? {
            revs.push(a);
        }
    }
    if sub == "reset" {
        revs.truncate(1);
    }
    for r in &revs {
        if r.dynamic {
            if call.names_journal {
                return Err(Halt::Refuse(dyn_refusal(&r.v)));
            }
            continue;
        }
        if sub == "reset" && (r.v.eq_ignore_ascii_case("head") || r.v == "@") {
            continue;
        }
        let Some(at) = protect::locate(gcwd) else {
            continue;
        };
        let range: [String; 2] = if sub == "revert" {
            [format!("{}^", r.v), r.v.clone()]
        } else {
            [r.v.clone(), "HEAD".to_owned()]
        };
        let out = run_git(
            &at.top,
            &[
                "diff",
                "--name-only",
                &range[0],
                &range[1],
                "--",
                "library/journal",
            ],
        );
        let said = match &out {
            Some(o) if js::trim(o).is_empty() => continue,
            Some(o) => js::trim(o)
                .split('\n')
                .next()
                .unwrap_or_default()
                .to_owned(),
            None => "git cannot tell which files it changes".to_owned(),
        };
        return Err(Halt::Refuse(Refusal {
            what: r.v.clone(),
            why: format!(
                "record guard (library/README.md rule 1, r57-0056): git {sub} {} would take journal lines out of \
                 the branch ({said}); the journal is only added to, and git runs no commit check for a {sub}. \
                 {JOURNAL_FIX}",
                r.v
            ),
        }));
    }
    Ok(())
}

fn stash(call: &mut Call, rest: &[Word], gcwd: &Path) -> Step<()> {
    // git stash, stash push, stash save (and their options): the changes are put away and the working tree set back
    let (s2, a2) = match rest.split_first() {
        Some((first, more)) if !first.v.starts_with('-') => (first.v.as_str(), more),
        _ => ("push", rest),
    };
    if s2 != "push" && s2 != "save" {
        return Ok(()); // list, show, pop, apply, drop, clear, branch, create, store
    }
    let o2 = options_of(a2);
    let untracked = o2.iter().any(|o| {
        o == "--include-untracked"
            || o == "--all"
            || short_has(o, 'u', "m")
            || short_has(o, 'a', "m")
    });
    let paths = if s2 == "push" && !o2.iter().any(|o| o.starts_with("--pathspec-from-file")) {
        operands(a2, &["-m", "--message"])
    } else {
        Vec::new()
    };
    if paths.is_empty() {
        return whole(call, gcwd, "put away the changes of (git stash)", untracked);
    }
    for t in &paths {
        super::check(protect::hit_with_untracked(
            call,
            t,
            Mode::Restore,
            gcwd,
            "put away (git stash)",
            untracked,
        ))?;
    }
    Ok(())
}

/// `execFileSync('git', ['-C', top, ...args], { stdio: ['ignore', 'pipe', 'ignore'], timeout: 15000,
/// windowsHide: true })`: its standard output, or `None` where it throws (git missing, a failure, the time limit).
fn run_git(top: &Path, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(top)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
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
    match rx.recv_timeout(Duration::from_secs(15)) {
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
