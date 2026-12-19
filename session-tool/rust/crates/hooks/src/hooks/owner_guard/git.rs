//! Rules b, c, d and e in git and gh commands: the JavaScript's `gitCmd`, `pushCmd`, `currentBranch`, `upstreamOf`,
//! `ghCmd` and `prAuthor`.

use super::owners::{leave, member};
use super::world::{Owner, refuse, run, word};
use crate::hooks::record_guard::Call;
use crate::hooks::record_guard::protect::repo::gitdir_of;
use crate::hooks::record_guard::protect::{Mode, Word};
use crate::hooks::record_guard::shell::judge::{Judge, Step};
use crate::hooks::record_guard::shell::short_has;
use crate::hooks::record_guard::shell::text::{letters_hold, operands, options_of};
use crate::shared::js;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// `/^-[a-zA-Z]*[<set>]/`.
fn letters_hold_any(o: &str, set: &str) -> bool {
    set.chars().any(|c| letters_hold(o, c))
}

/// Shows each variable of a word as `$NAME` (`.replace(/\u0001([^\u0001]*)\u0001/g, '$$$1')`).
fn shown(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    let mut rest = v;
    while let Some(start) = rest.find('\u{1}') {
        let after = rest.get(start.saturating_add(1)..).unwrap_or_default();
        let Some(end) = after.find('\u{1}') else {
            break;
        };
        out.push_str(rest.get(..start).unwrap_or_default());
        out.push('$');
        out.push_str(after.get(..end).unwrap_or_default());
        rest = after.get(end.saturating_add(1)..).unwrap_or_default();
    }
    out.push_str(rest);
    out
}

/// The current branch of the checkout holding `cwd`: its top and the branch's name.
struct Current {
    top: PathBuf,
    name: String,
}

/// `/^ref:\s*refs\/heads\/(.+?)\s*$/m` on the text of `HEAD`.
fn head_branch(text: &str) -> Option<String> {
    text.split(['\n', '\r', '\u{2028}', '\u{2029}'])
        .find_map(|line| {
            let rest = line.strip_prefix("ref:")?;
            let rest = rest
                .trim_start_matches(js::is_space)
                .strip_prefix("refs/heads/")?;
            let name = rest.trim_end_matches(js::is_space);
            (!name.is_empty()).then(|| name.to_owned())
        })
}

impl Owner {
    /// `currentBranch(cwd)`.
    fn current_branch(&self, cwd: &Path) -> Option<Current> {
        let at = self.repo.locate(cwd)?;
        let dot = at.top.join(".git");
        let meta = std::fs::metadata(&dot).ok()?;
        let gd = if meta.is_dir() {
            dot
        } else {
            gitdir_of(&at.top)?
        };
        let text = std::fs::read(gd.join("HEAD")).ok()?;
        let name = head_branch(&String::from_utf8_lossy(&text))?;
        Some(Current { top: at.top, name })
    }

    /// `checkRef` as a step.
    fn check_ref(&self, reference: &str, what: &str, push: bool) -> Step<()> {
        self.owners
            .check_ref(reference, what, push)
            .map_err(crate::hooks::record_guard::shell::judge::Halt::Refuse)
    }

    /// `pushCmd(rest, gcwd)`.
    fn push_cmd(&self, rest: &[Word], gcwd: &Path) -> Step<()> {
        let valued = ["--repo", "-o", "--push-option", "--receive-pack", "--exec"];
        let mut ops: Vec<&Word> = Vec::new();
        let mut leases: Vec<String> = Vec::new();
        let (mut del, mut end) = (false, false);
        let mut k = 0usize;
        while let Some(a) = rest.get(k) {
            k = k.saturating_add(1);
            let v = a.v.as_str();
            if end || !v.starts_with('-') || v == "-" {
                ops.push(a);
                continue;
            }
            if v == "--" {
                end = true;
                continue;
            }
            if valued.contains(&v) {
                k = k.saturating_add(1);
                continue;
            }
            if v == "--dry-run" || short_has(v, 'n', "o") {
                return Ok(()); // changes nothing
            }
            if ["--mirror", "--all", "--branches", "--prune"].contains(&v) {
                let names: Vec<&str> = self.owners.others.iter().map(|x| x.name.as_str()).collect();
                let tail = self
                    .owners
                    .others
                    .first()
                    .map(|p| format!(" {}", leave(p)))
                    .unwrap_or_default();
                return Err(refuse(
                    v,
                    format!(
                        "owner guard (r58-0005, rule c): git push {v} can change branches that are not {}'s ({}'s, or \
                         the shared main). Push each own branch by name (git push origin {}).{tail}",
                        self.owners.me_name,
                        names.join(", "),
                        self.owners.own.replacen("...", "<name>", 1)
                    ),
                ));
            }
            if v == "--delete" || short_has(v, 'd', "o") {
                del = true;
            }
            if let Some(r) = v.strip_prefix("--force-with-lease=") {
                let r = r.split(':').next().unwrap_or_default();
                if !r.is_empty() {
                    leases.push(r.to_owned());
                }
            }
        }
        let what = if del { "git push --delete" } else { "git push" };
        for r in &leases {
            self.check_ref(r, "git push --force-with-lease", true)?;
        }
        let specs = ops.get(1..).unwrap_or_default();
        if specs.is_empty() {
            // the current branch to its upstream
            let Some(cb) = self.current_branch(gcwd) else {
                return Ok(());
            };
            self.check_ref(
                &cb.name,
                &format!("{what} (of the current branch {})", cb.name),
                true,
            )?;
            if let Some(up) = upstream_of(&cb.top, &cb.name) {
                self.check_ref(
                    &up,
                    &format!("{what} (to the upstream of {})", cb.name),
                    true,
                )?;
            }
            return Ok(());
        }
        let mut k = 0usize;
        while let Some(s) = specs.get(k) {
            k = k.saturating_add(1);
            if s.dynamic {
                return Err(refuse(
                    &s.v,
                    format!(
                        "owner guard (r58-0005, rule c): git push to {}, a ref the guard cannot read, so whether it is \
                         another person's branch or the shared main cannot be told. Write the branch name itself.",
                        shown(&s.v)
                    ),
                ));
            }
            let mut v = s.v.strip_prefix('+').unwrap_or(&s.v).to_owned();
            if v == "tag"
                && let Some(t) = specs.get(k)
            {
                v = format!("refs/tags/{}", t.v);
                k = k.saturating_add(1);
            }
            if v == ":" || v.contains('*') {
                return Err(refuse(
                    &v,
                    format!(
                        "owner guard (r58-0005, rule c): git push {v} pushes every matching branch, which can change \
                         branches that are not {}'s or the shared main. Push each own branch by name.",
                        self.owners.me_name
                    ),
                ));
            }
            let colon = v.find(':');
            let dst: String = if del {
                v.strip_prefix(':').unwrap_or(&v).to_owned()
            } else if let Some(c) = colon {
                let after = v.get(c.saturating_add(1)..).unwrap_or_default();
                if after.is_empty() {
                    v.get(..c).unwrap_or_default().to_owned()
                } else {
                    after.to_owned()
                }
            } else {
                v
            };
            if dst.eq_ignore_ascii_case("HEAD") || dst == "@" {
                let Some(cb) = self.current_branch(gcwd) else {
                    continue;
                };
                self.check_ref(
                    &cb.name,
                    &format!("{what} {} (the current branch {})", s.v, cb.name),
                    true,
                )?;
                if colon.is_none()
                    && let Some(up) = upstream_of(&cb.top, &cb.name)
                {
                    self.check_ref(
                        &up,
                        &format!("{what} {} (to the upstream of {})", s.v, cb.name),
                        true,
                    )?;
                }
                continue;
            }
            self.check_ref(&dst, &format!("{what} {}", s.v), true)?;
        }
        Ok(())
    }

    /// `isPath(w, cwd)`: the word names something that exists.
    fn is_path(w: &Word, cwd: &Path) -> bool {
        !w.dynamic && Self::canon(&w.v, cwd).is_some_and(|p| std::fs::metadata(p).is_ok())
    }

    /// `whole(verb, untracked)`: a whole-tree reset, refused only while other people's paths have local changes.
    fn whole(&self, gcwd: &Path, verb: &str, untracked: bool) -> Step<()> {
        match self.repo.locate(gcwd) {
            Some(at) => self.hit_path(
                &at.top.to_string_lossy(),
                Mode::Restore,
                gcwd,
                verb,
                untracked,
            ),
            None => Ok(()),
        }
    }

    /// The JavaScript's `gitCmd(args, cwd)`.
    pub(super) fn git_cmd(&mut self, call: &mut Call, args: &[Word], cwd: &Path) -> Step<()> {
        let mut k = 0usize;
        let mut gcwd = cwd.to_path_buf();
        while let Some(a) = args.get(k).filter(|a| a.v.starts_with('-')) {
            if a.v == "-C"
                && let Some(next) = args.get(k.saturating_add(1))
            {
                if !next.dynamic
                    && let Some(c) = Self::canon(&next.v, &gcwd)
                {
                    gcwd = c;
                }
                k = k.saturating_add(2);
                continue;
            }
            let valued = [
                "-c",
                "--git-dir",
                "--work-tree",
                "--namespace",
                "--super-prefix",
                "--config-env",
                "--exec-path",
            ];
            k = k.saturating_add(if valued.contains(&a.v.as_str()) { 2 } else { 1 });
        }
        let sub = args.get(k).map_or("", |a| a.v.as_str());
        let rest = args.get(k.saturating_add(1)..).unwrap_or_default();
        let opts = options_of(rest);
        let gcwd = gcwd.as_path();
        match sub {
            "push" => self.push_cmd(rest, gcwd),
            "branch" => self.branch(rest, &opts, gcwd),
            "update-ref" => {
                let o = operands(rest, &["-m", "--create-reflog"], false);
                match o.first().filter(|x| !x.dynamic) {
                    Some(r) => self.check_ref(&r.v, &format!("git update-ref {}", r.v), false),
                    None => Ok(()),
                }
            }
            "rm" => {
                for t in operands(rest, &["--pathspec-from-file"], false) {
                    self.put(&t, Mode::Delete, gcwd, "remove (git rm)", false)?;
                }
                Ok(())
            }
            "mv" => {
                let o = operands(rest, &[], false);
                if let Some((last, srcs)) = o.split_last() {
                    for s in srcs {
                        self.put(s, Mode::Delete, gcwd, "move (git mv)", false)?;
                    }
                    if !srcs.is_empty() {
                        Judge { world: self, call }.dest(srcs, last, gcwd, "move onto (git mv)")?;
                    }
                }
                Ok(())
            }
            "checkout" => self.checkout(rest, &opts, gcwd),
            "restore" => self.restore(rest, &opts, gcwd),
            "reset"
                if opts
                    .iter()
                    .any(|o| ["--hard", "--merge", "--keep"].contains(&o.as_str())) =>
            {
                self.whole(gcwd, "reset (git reset --hard)", false)
            }
            "switch" => {
                let mut e = 0usize;
                while let Some(a) = rest.get(e) {
                    e = e.saturating_add(1);
                    if (a.v == "-C" || a.v == "--force-create")
                        && let Some(b) = rest.get(e).filter(|b| !b.dynamic)
                    {
                        self.check_ref(&b.v, &format!("git switch -C {}", b.v), false)?;
                    }
                }
                let force = opts
                    .iter()
                    .any(|o| o == "--force" || o == "--discard-changes" || short_has(o, 'f', "cC"));
                if force {
                    return self.whole(
                        gcwd,
                        "set back, throwing away local changes (git switch --discard-changes),",
                        true,
                    );
                }
                Ok(())
            }
            "stash" => self.stash(rest, gcwd),
            "clean"
                if !opts
                    .iter()
                    .any(|o| o == "--dry-run" || letters_hold(o, 'n')) =>
            {
                let mut o = operands(rest, &["-e", "--exclude"], false);
                if o.is_empty() {
                    o.push(word(gcwd.to_string_lossy().into_owned()));
                }
                for t in &o {
                    self.put(t, Mode::Delete, gcwd, "clean (git clean)", false)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn branch(&self, rest: &[Word], opts: &[String], gcwd: &Path) -> Step<()> {
        let changes = opts.iter().any(|o| {
            ["--delete", "--move", "--force"].contains(&o.as_str()) || letters_hold_any(o, "dDmMfC")
        });
        if !changes {
            return Ok(());
        }
        let remote = opts
            .iter()
            .any(|o| o == "--remotes" || letters_hold(o, 'r'));
        let valued = [
            "-u",
            "--set-upstream-to",
            "--contains",
            "--no-contains",
            "--merged",
            "--no-merged",
            "--points-at",
            "--sort",
            "--format",
        ];
        let o = operands(rest, &valued, false);
        let joined = opts.join(" ");
        for b in o.iter().filter(|b| !b.dynamic) {
            let name = if remote {
                match b.v.find('/').filter(|&k| k > 0) {
                    Some(k) => {
                        b.v.get(k.saturating_add(1)..)
                            .unwrap_or_default()
                            .to_owned()
                    }
                    None => b.v.clone(),
                }
            } else {
                b.v.clone()
            };
            self.check_ref(&name, &format!("git branch {joined} {}", b.v), false)?;
        }
        let renames = opts
            .iter()
            .any(|x| x == "--move" || letters_hold_any(x, "mM"));
        if o.len() == 1
            && renames
            && let Some(cb) = self.current_branch(gcwd)
        {
            self.check_ref(
                &cb.name,
                &format!(
                    "git branch {joined} (renaming the current branch {})",
                    cb.name
                ),
                false,
            )?;
        }
        Ok(())
    }

    fn checkout(&self, rest: &[Word], opts: &[String], gcwd: &Path) -> Step<()> {
        let mut e = 0usize;
        while let Some(a) = rest.get(e) {
            e = e.saturating_add(1);
            if a.v == "-B"
                && let Some(b) = rest.get(e).filter(|b| !b.dynamic)
            {
                self.check_ref(&b.v, &format!("git checkout -B {}", b.v), false)?;
            }
        }
        let dd = rest.iter().position(|a| a.v == "--");
        if opts
            .iter()
            .any(|o| o == "--force" || short_has(o, 'f', "bB"))
        {
            let o = operands(
                rest,
                &["--conflict", "--pathspec-from-file", "-b", "-B", "--orphan"],
                false,
            );
            let names_path = o.first().is_some_and(|x| Self::is_path(x, gcwd));
            if dd.is_none() && o.len() <= 1 && !names_path {
                return self.whole(
                    gcwd,
                    "set back, throwing away local changes (git checkout -f),",
                    true,
                );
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
            Some(d) => (
                operands(rest.get(..d).unwrap_or_default(), &valued, false)
                    .into_iter()
                    .next(),
                rest.get(d.saturating_add(1)..).unwrap_or_default().to_vec(),
            ),
            None => {
                let o = operands(rest, &valued, false);
                match o.split_first() {
                    Some((t, ps)) if o.len() >= 2 => (Some(t.clone()), ps.to_vec()),
                    _ => (None, o),
                }
            }
        };
        let source = tree.as_ref().map(|t| t.v.as_str());
        let (mode, verb) = match source {
            None | Some("HEAD") => (Mode::Restore, "restore (git checkout)".to_owned()),
            Some(t) => (
                Mode::Overwrite,
                format!("overwrite with the copy from {t} (git checkout)"),
            ),
        };
        for t in &paths {
            self.put(t, mode, gcwd, &verb, false)?;
        }
        Ok(())
    }

    fn restore(&self, rest: &[Word], opts: &[String], gcwd: &Path) -> Step<()> {
        let mut source: Option<String> = None;
        for (e, a) in rest.iter().enumerate() {
            if a.v == "-s" || a.v == "--source" {
                source = rest.get(e.saturating_add(1)).map(|x| x.v.clone());
            } else if let Some(s) = a.v.strip_prefix("--source=") {
                source = Some(s.to_owned());
            }
        }
        let staged = opts.iter().any(|o| o == "--staged" || letters_hold(o, 'S'));
        let worktree = opts
            .iter()
            .any(|o| o == "--worktree" || letters_hold(o, 'W'));
        if staged && !worktree {
            return Ok(());
        }
        let (mode, verb) = match source.as_deref() {
            None | Some("" | "HEAD") => (Mode::Restore, "restore (git restore)".to_owned()),
            Some(s) => (
                Mode::Overwrite,
                format!("overwrite with the copy from {s} (git restore)"),
            ),
        };
        let valued = ["-s", "--source", "--pathspec-from-file", "--conflict"];
        for t in operands(rest, &valued, false) {
            self.put(&t, mode, gcwd, &verb, false)?;
        }
        Ok(())
    }

    fn stash(&self, rest: &[Word], gcwd: &Path) -> Step<()> {
        let (s2, a2) = match rest.split_first() {
            Some((first, tail)) if !first.v.starts_with('-') => (first.v.as_str(), tail),
            _ => ("push", rest),
        };
        if s2 != "push" && s2 != "save" {
            return Ok(());
        }
        let o2 = options_of(a2);
        let untracked = o2.iter().any(|o| {
            o == "--include-untracked"
                || o == "--all"
                || short_has(o, 'u', "m")
                || short_has(o, 'a', "m")
        });
        let paths = if s2 == "push" && !o2.iter().any(|o| o.starts_with("--pathspec-from-file")) {
            operands(a2, &["-m", "--message"], false)
        } else {
            Vec::new()
        };
        if paths.is_empty() {
            return self.whole(gcwd, "put away the changes of (git stash)", untracked);
        }
        for t in &paths {
            self.put(t, Mode::Restore, gcwd, "put away (git stash)", untracked)?;
        }
        Ok(())
    }

    /// `prAuthor(sel, repoOpt, cwd)`: the login of the pull request's author, `''` when it cannot be told.
    fn pr_author(&self, sel: &str, repo_opt: Option<&str>, cwd: &Path) -> String {
        if let Some(e) = &self.pr_env {
            return match serde_json::from_str::<Value>(e) {
                Ok(m) if m.is_object() || m.is_array() => {
                    let pick = |k: &str| member(&m, k).filter(|v| !v.is_null()).map(js::to_string);
                    js::trim(&pick(sel).or_else(|| pick("*")).unwrap_or_default()).to_owned()
                }
                _ => js::trim(e).to_owned(),
            };
        }
        let dir = if std::fs::metadata(cwd).is_ok_and(|m| m.is_dir()) {
            cwd
        } else {
            self.dir.as_path()
        };
        let mut args: Vec<String> = vec!["pr".to_owned(), "view".to_owned()];
        if !sel.is_empty() {
            args.push(sel.to_owned());
        }
        if let Some(r) = repo_opt.filter(|r| !r.is_empty()) {
            args.push("--repo".to_owned());
            args.push(r.to_owned());
        }
        for a in ["--json", "author", "-q", ".author.login"] {
            args.push(a.to_owned());
        }
        run("gh", &args, Some(dir), 5).map_or_else(String::new, |out| js::trim(&out).to_owned())
    }

    /// The JavaScript's `ghCmd(args, cwd)`: rule e.
    pub(super) fn gh_cmd(&self, args: &[Word], cwd: &Path) -> Step<()> {
        let (Some(a0), Some(a1)) = (args.first(), args.get(1)) else {
            return Ok(());
        };
        if a0.v != "pr" {
            return Ok(());
        }
        let sub = a1.v.as_str();
        let valued: &[&str] = match sub {
            "merge" => &[
                "-b",
                "--body",
                "-F",
                "--body-file",
                "-t",
                "--subject",
                "-A",
                "--author-email",
                "--match-head-commit",
            ],
            "close" | "reopen" => &["-c", "--comment"],
            "ready" => &[],
            "edit" => &[
                "-b",
                "--body",
                "-F",
                "--body-file",
                "-t",
                "--title",
                "-B",
                "--base",
                "-m",
                "--milestone",
                "--add-label",
                "--remove-label",
                "--add-reviewer",
                "--remove-reviewer",
                "--add-assignee",
                "--remove-assignee",
                "--add-project",
                "--remove-project",
            ],
            _ => return Ok(()),
        };
        let rest = args.get(2..).unwrap_or_default();
        let mut ops: Vec<&Word> = Vec::new();
        let mut repo_opt: Option<String> = None;
        let mut k = 0usize;
        while let Some(a) = rest.get(k) {
            k = k.saturating_add(1);
            let v = a.v.as_str();
            if !v.starts_with('-') || v == "-" {
                ops.push(a);
                continue;
            }
            if v == "-R" || v == "--repo" {
                repo_opt = rest.get(k).map(|x| x.v.clone());
                k = k.saturating_add(1);
                continue;
            }
            if let Some(r) = v.strip_prefix("--repo=") {
                repo_opt = Some(r.to_owned());
                continue;
            }
            if valued.contains(&v) {
                k = k.saturating_add(1);
            }
        }
        let sel = ops.first().map_or("", |w| w.v.as_str());
        let author = if ops.first().is_some_and(|w| w.dynamic) {
            String::new()
        } else {
            self.pr_author(sel, repo_opt.as_deref(), cwd)
        };
        let what = if sel.is_empty() {
            format!("gh pr {sub}")
        } else {
            format!("gh pr {sub} {sel}")
        };
        let o = &self.owners;
        if author.is_empty() {
            let shown_sel = if sel.is_empty() {
                String::new()
            } else {
                format!(" {sel}")
            };
            return Err(refuse(
                &what,
                format!(
                    "owner guard (r58-0005, rule e): {what}: who opened this pull request cannot be told (gh pr view \
                     gave no author within 5 s), and {} changes only his own. Check the author with gh pr \
                     view{shown_sel} --json author; if it is not {}'s, leave it and tell the owner.",
                    o.me_name, o.github
                ),
            ));
        }
        let low = author.to_lowercase();
        if low != o.github.to_lowercase() {
            let p = o.others.iter().find(|x| x.github.to_lowercase() == low);
            let by = p.map_or_else(
                || format!("the GitHub user {author}"),
                |p| format!("{} ({author})", p.name),
            );
            let tail = p.map_or_else(|| "Leave it and tell the owner.".to_owned(), leave);
            return Err(refuse(
                &what,
                format!(
                    "owner guard (r58-0005, rule e): {what} would change a pull request opened by {by}, not {} ({}); \
                     each person merges, closes and edits only their own (OWNERS.json \"shared\"). {tail}",
                    o.me_name, o.github
                ),
            ));
        }
        Ok(())
    }
}

/// `upstreamOf(top, branch)`: `branch.<name>.merge` of the checkout, or `None`.
fn upstream_of(top: &Path, branch: &str) -> Option<String> {
    let args: Vec<String> = vec![
        "-C".to_owned(),
        top.to_string_lossy().into_owned(),
        "config".to_owned(),
        "--get".to_owned(),
        format!("branch.{branch}.merge"),
    ];
    let out = run("git", &args, None, 5)?;
    let t = js::trim(&out);
    (!t.is_empty()).then(|| t.to_owned())
}
