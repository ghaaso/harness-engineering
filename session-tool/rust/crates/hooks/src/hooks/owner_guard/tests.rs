//! The 17 cases of `.claude/hooks/owner-guard.test.mjs`, run on this port. Each case makes the same temporary
//! repository (git init, branch bilal/build, one commit holding Eashah's files, this repository's `OWNERS.json`) and
//! feeds the hook the same PreToolUse inputs; the expected exit codes and messages are the ones that test file asserts
//! of the JavaScript hook, which passes it on these inputs (`node .claude/hooks/owner-guard.test.mjs`).
//! `OWNER_GUARD_PR_AUTHOR` stands in for gh as there.

use super::{Place, run};
use crate::shared::input::{self, Input};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

/// Eashah's folder, as the JavaScript test names it.
const HER: &str = "work";

/// The pull request authors the rule e cases give.
const PRS: &str = r#"{"3":"eashah-uwu","5":"ghaaso","":"ghaaso"}"#;

/// A temporary repository, removed when dropped.
struct Fx {
    dir: PathBuf,
    r: PathBuf,
}

impl Drop for Fx {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.dir).ok();
    }
}

fn git(cwd: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .current_dir(cwd)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(ok, "git {args:?}");
}

/// This repository's `OWNERS.json`.
fn repo_owners() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../../..");
    std::fs::read_to_string(root.join("OWNERS.json")).unwrap_or_default()
}

/// The JavaScript test's `fixture({ owners, head })`: `owners` `None` for this repository's file, `Some(None)` for
/// none.
fn fixture(owners: Option<Option<&str>>, head: Option<&str>) -> Fx {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("owner-guard-rs-{}-{n}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    let r = dir.join("repo");
    std::fs::create_dir_all(r.join(".claude").join("hooks")).ok();
    git(&dir, &["init", "-q", "-b", "bilal/build", "repo"]);
    let files = [
        ("work/README.md", "w\n"),
        ("work/board/check.mjs", "x\n"),
        ("tools/run_checks.sh", "echo\n"),
        ("tools/journal.mjs", "// j\n"),
        (".github/workflows/claude-files-check.yml", "on: push\n"),
        ("research-tree/build/NOTES.md", "n\n"),
        ("library/journal/2026-11-25/r58.jsonl", "{}\n"),
    ];
    for (f, t) in files {
        let p = r.join(f);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        std::fs::write(&p, t).ok();
    }
    git(&r, &["add", "-A"]);
    git(&r, &["commit", "-q", "-m", "start"]);
    match owners {
        None => {
            std::fs::write(r.join("OWNERS.json"), repo_owners()).ok();
        }
        Some(Some(text)) => {
            std::fs::write(r.join("OWNERS.json"), text).ok();
        }
        Some(None) => {}
    }
    if let Some(h) = head {
        std::fs::write(
            r.join(".git").join("HEAD"),
            format!("ref: refs/heads/{h}\n"),
        )
        .ok();
    }
    Fx { dir, r }
}

impl Fx {
    fn place(&self) -> Place {
        Place {
            dir: self.r.clone(),
            logs: self.r.join(".claude").join("logs"),
        }
    }

    fn raw(&self, input: &Input, pr: Option<&str>) -> (u8, String) {
        let (code, _, err) = run(&self.place(), input, 0, pr.map(str::to_owned)).parts();
        (code, err)
    }

    fn call_in(&self, tool: &str, ti: Value, cwd: &Path, pr: Option<&str>) -> (u8, String) {
        let mut input = json!({
            "session_id": "ccccdddd-1111",
            "cwd": cwd.to_string_lossy(),
            "hook_event_name": "PreToolUse",
            "tool_name": tool,
        });
        if let Some(m) = input.as_object_mut() {
            m.insert("tool_input".to_owned(), ti);
        }
        self.raw(&Input::Json(input), pr)
    }

    fn call(&self, tool: &str, ti: Value) -> (u8, String) {
        self.call_in(tool, ti, &self.r, None)
    }

    fn sh(&self, c: &str) -> (u8, String) {
        self.call("Bash", json!({ "command": c }))
    }

    fn sh_pr(&self, c: &str, pr: &str) -> (u8, String) {
        self.call_in("Bash", json!({ "command": c }), &self.r, Some(pr))
    }

    fn ps(&self, c: &str) -> (u8, String) {
        self.call("PowerShell", json!({ "command": c }))
    }

    fn at(&self, rel: &str) -> String {
        self.r.join(rel).to_string_lossy().into_owned()
    }

    fn log_lines(&self) -> Vec<Value> {
        std::fs::read_to_string(
            self.r
                .join(".claude")
                .join("logs")
                .join("owner-guard.jsonl"),
        )
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
    }

    fn last_note(&self) -> String {
        self.log_lines()
            .last()
            .and_then(|l| l.get("note"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    }
}

fn refused(r: &(u8, String), rule: char, what: &str) {
    assert_eq!(r.0, 2, "expected a refusal of {what}; stderr: {}", r.1);
    let head = format!("owner guard (r58-0005, rule {rule})");
    assert!(r.1.starts_with(&head), "{what}: {}", r.1);
    assert_eq!(r.1.trim().split('\n').count(), 1, "{what}");
}

fn passes(r: &(u8, String), what: &str) {
    assert_eq!(r.0, 0, "expected {what} to pass; stderr: {}", r.1);
}

#[test]
fn rule_a_file_tools_on_her_paths_are_refused() {
    let fx = fixture(None, None);
    let w = fx.call(
        "Write",
        json!({ "file_path": fx.at("work/new.md"), "content": "x" }),
    );
    refused(&w, 'a', "Write work/new.md");
    assert!(w.1.contains("work/new.md, which is Eashah's (OWNERS.json: paths \"work/**\")"));
    assert!(w.1.contains("leave it") && w.1.contains("tell the owner"));
    let edit =
        json!({ "file_path": fx.at("tools/run_checks.sh"), "old_string": "a", "new_string": "b" });
    refused(&fx.call("Edit", edit), 'a', "Edit tools/run_checks.sh");
    let multi =
        json!({ "file_path": fx.at(".github/workflows/claude-files-check.yml"), "edits": [] });
    refused(&fx.call("MultiEdit", multi), 'a', "MultiEdit the workflow");
    let nb = json!({ "notebook_path": fx.at("work/n.ipynb"), "new_source": "x" });
    refused(
        &fx.call("NotebookEdit", nb),
        'a',
        "NotebookEdit work/n.ipynb",
    );
    let rel = json!({ "file_path": "work/board/check.mjs", "content": "x" });
    refused(&fx.call("Write", rel), 'a', "a relative path");
    let case = json!({ "file_path": fx.at("WORK/x.md"), "content": "x" });
    refused(&fx.call("Write", case), 'a', "another letter case");
    let denies = fx
        .log_lines()
        .iter()
        .filter(|l| l.get("decision").and_then(Value::as_str) == Some("deny"))
        .count();
    assert_eq!(denies, 6);
}

#[test]
fn rule_a_in_a_worktree_is_judged_from_its_root() {
    let fx = fixture(None, None);
    let wt = fx.r.join(".claude").join("worktrees").join("wt1");
    std::fs::create_dir_all(wt.join("work")).ok();
    let a = wt.join("work").join("a.md").to_string_lossy().into_owned();
    refused(
        &fx.call_in(
            "Write",
            json!({ "file_path": a, "content": "x" }),
            &wt,
            None,
        ),
        'a',
        "Write in a worktree",
    );
    let own = wt
        .join("research-tree")
        .join("a.md")
        .to_string_lossy()
        .into_owned();
    passes(
        &fx.call_in(
            "Write",
            json!({ "file_path": own, "content": "x" }),
            &wt,
            None,
        ),
        "own path in a worktree",
    );
}

#[test]
fn file_tools_on_own_paths_pass() {
    let fx = fixture(None, None);
    for f in [
        "research-tree/build/NOTES.md",
        "research-tree/build/new.md",
        "OWNERS.json",
        "tools/other.mjs",
        "worker/x.md",
        "docs/work/x.md",
        ".github/other.yml",
    ] {
        passes(
            &fx.call("Write", json!({ "file_path": fx.at(f), "content": "x" })),
            f,
        );
        let edit = json!({ "file_path": fx.at(f), "old_string": "a", "new_string": "b" });
        passes(&fx.call("Edit", edit), f);
    }
    let outside = fx
        .dir
        .join("outside")
        .join("work")
        .join("x.md")
        .to_string_lossy()
        .into_owned();
    passes(
        &fx.call("Write", json!({ "file_path": outside, "content": "x" })),
        "outside every checkout",
    );
}

#[test]
fn rule_b_bash_writes_are_refused() {
    let fx = fixture(None, None);
    let abs = fx.at("work/README.md").replace('\\', "/");
    let node = format!("node -e \"require('fs').writeFileSync('{HER}/x.md', 'x')\"");
    let cases = [
        "echo x > work/a.md",
        "echo x >> work/README.md",
        "rm work/README.md",
        "rm -rf work",
        "mv work/README.md old.md",
        "mv notes.md work/",
        "cp a.md work/README.md",
        "cp a.md tools/run_checks.sh",
        "sed -i 's/a/b/' tools/run_checks.sh",
        "echo x | tee work/a.md",
        "echo x | tee -a work/README.md",
        "touch work/new",
        "git rm work/README.md",
        "git mv work/README.md work2.md",
        "git checkout -- work/README.md",
        "git restore work/README.md",
        "git checkout HEAD~1 -- tools/run_checks.sh",
        "cd work && rm README.md",
        "rm -rf tools",
        "rm work/*.md",
        "find work -delete",
        &node,
        "bash -c \"rm -rf work\"",
        "git -C work rm README.md",
        &format!("rm \"{abs}\""),
    ];
    for c in cases {
        refused(&fx.sh(c), 'b', c);
    }
    assert!(
        fx.sh("rm -rf tools")
            .1
            .contains("holds tools/run_checks.sh, Eashah's")
    );
}

#[test]
fn rule_b_powershell_writes_are_refused() {
    let fx = fixture(None, None);
    let net = format!("[IO.File]::WriteAllText(\"{HER}/a.md\", \"x\")");
    let cases = [
        "Set-Content -Path work/a.md -Value x",
        "Add-Content tools/run_checks.sh x",
        "\"x\" | Out-File work/a.md",
        "Remove-Item work -Recurse -Force",
        "Move-Item work/README.md old.md",
        "Copy-Item a.md -Destination work/README.md",
        "New-Item work/n.md",
        &net,
        "git restore work/README.md",
        "Rename-Item work/README.md R.md",
    ];
    for c in cases {
        refused(&fx.ps(c), 'b', c);
    }
}

#[test]
fn rule_b_whole_tree_reset_only_while_her_paths_changed() {
    let fx = fixture(None, None);
    for c in [
        "git stash",
        "git reset --hard",
        "git checkout -f",
        "git stash -u",
        "git restore .",
    ] {
        passes(&fx.sh(c), c);
    }
    std::fs::write(fx.r.join("work").join("README.md"), "changed\n").ok();
    for c in [
        "git stash",
        "git reset --hard",
        "git checkout -f",
        "git restore .",
    ] {
        let r = fx.sh(c);
        refused(&r, 'b', c);
        assert!(r.1.contains("with local changes"), "{c}");
    }
    passes(&fx.sh("git stash -- research-tree"), "a stash of own paths");
}

#[test]
fn commands_that_only_read_or_name_her_paths_pass() {
    let fx = fixture(None, None);
    for c in [
        "cat work/README.md",
        "grep -r x work > out.txt",
        "cp work/README.md notes.md",
        "ls work tools",
        "git diff -- work",
        "git log -- work/README.md",
        "git show HEAD:work/README.md > /tmp/x.md",
        "node -e \"console.log(require('fs').readFileSync('work/README.md','utf8'))\"",
        "wc -l tools/run_checks.sh",
    ] {
        passes(&fx.sh(c), c);
    }
    for c in [
        "Get-Content work/README.md",
        "Get-ChildItem work",
        "Copy-Item work/README.md notes.md",
    ] {
        passes(&fx.ps(c), c);
    }
}

#[test]
fn rule_c_pushes_to_her_branches_are_refused() {
    let fx = fixture(None, None);
    for c in [
        "git push origin work/x",
        "git push origin :work/x",
        "git push origin --delete work/x",
        "git push -d origin eashah/y",
        "git push origin +bilal/build:work/x",
        "git push --force origin work/2026-11-20-board-checker-simple-split",
        "git push -f origin HEAD:work/x",
        "git push --force-with-lease origin HEAD:eashah/y",
        "git push --force-with-lease=work/x origin bilal/build",
        "git push origin refs/heads/work/x",
        "git push origin bilal/build:refs/heads/eashah/z",
        "git -C . push origin work/x",
        "git push origin \"$BRANCH\"",
    ] {
        refused(&fx.sh(c), 'c', c);
    }
    let r = fx.sh("git push origin :work/x");
    assert!(
        r.1.contains("the branch work/x, which is Eashah's (OWNERS.json: branches \"work/*\")")
    );
    for c in [
        "git push --mirror origin",
        "git push --all origin",
        "git push --prune origin bilal/build",
        "git push origin :",
        "git push origin 'refs/heads/*:refs/heads/*'",
    ] {
        refused(&fx.sh(c), 'c', c);
    }
    refused(
        &fx.ps("git push origin --delete work/x"),
        'c',
        "PowerShell push --delete",
    );
}

#[test]
fn rule_c_local_changes_of_her_branches_are_refused() {
    let fx = fixture(None, None);
    for c in [
        "git branch -d work/x",
        "git branch -D work/x",
        "git branch --delete eashah/y",
        "git branch -m work/x mine",
        "git branch -M mine work/x",
        "git branch -f work/x HEAD",
        "git branch --force eashah/y",
        "git branch -C bilal/build work/x",
        "git branch -r -d origin/work/x",
        "git checkout -B work/x",
        "git switch -C eashah/y",
        "git update-ref refs/heads/work/x HEAD",
        "git update-ref -d refs/heads/eashah/y",
        "git update-ref refs/remotes/origin/work/x HEAD",
    ] {
        refused(&fx.sh(c), 'c', c);
    }
    let fx2 = fixture(None, Some("work/x"));
    refused(
        &fx2.sh("git branch -m mine"),
        'c',
        "renaming the current branch when it is hers",
    );
}

#[test]
fn rule_d_a_direct_push_to_main_is_refused() {
    let fx = fixture(None, None);
    for c in [
        "git push origin main",
        "git push origin refs/heads/main",
        "git push origin bilal/build:main",
        "git push origin HEAD:refs/heads/main",
        "git push -u origin main",
    ] {
        let r = fx.sh(c);
        refused(&r, 'd', c);
        assert!(
            r.1.contains("main is shared and changes only by pull request"),
            "{c}"
        );
        assert!(r.1.contains("Push to a bilal/... branch"), "{c}");
    }
    refused(
        &fx.ps("git push origin main"),
        'd',
        "PowerShell push to main",
    );
    let fx2 = fixture(None, Some("main"));
    refused(&fx2.sh("git push origin HEAD"), 'd', "HEAD while on main");
    refused(&fx2.sh("git push"), 'd', "a bare push while on main");
    refused(
        &fx2.sh("git push origin"),
        'd',
        "a push without a refspec while on main",
    );
    for c in [
        "git fetch origin main:main",
        "git fetch origin",
        "git pull origin main",
        "git merge origin/main",
        "git checkout main",
    ] {
        passes(&fx.sh(c), c);
    }
}

#[test]
fn rule_d_and_c_the_upstream_is_judged_for_a_bare_push() {
    let fx = fixture(None, None);
    git(
        &fx.r,
        &["config", "branch.bilal/build.merge", "refs/heads/main"],
    );
    refused(&fx.sh("git push"), 'd', "bilal/build tracking main");
    git(
        &fx.r,
        &["config", "branch.bilal/build.merge", "refs/heads/work/x"],
    );
    refused(&fx.sh("git push"), 'c', "bilal/build tracking work/x");
    git(
        &fx.r,
        &[
            "config",
            "branch.bilal/build.merge",
            "refs/heads/bilal/build",
        ],
    );
    passes(&fx.sh("git push"), "bilal/build tracking itself");
}

#[test]
fn own_branches_and_tags_reading_and_fetching_pass() {
    let fx = fixture(None, None);
    for c in [
        "git push origin bilal/build",
        "git push -u origin bilal/feature-x",
        "git push origin --tags",
        "git push origin history/2026-11-25",
        "git push origin HEAD",
        "git push",
        "git push --force-with-lease origin bilal/build",
        "git push origin --delete bilal/old",
        "git push --dry-run origin main",
        "git branch -d bilal/old",
        "git branch -D u/unit1",
        "git branch -D build",
        "git branch -m bilal/a bilal/b",
        "git branch bilal/new",
        "git branch work/copy-to-read",
        "git checkout -B bilal/x",
        "git switch -C bilal/y",
        "git update-ref refs/heads/bilal/x HEAD",
        "git log origin/work/x",
        "git diff main...origin/work/x",
        "git fetch origin work/x",
        "git checkout work/x",
        "git switch work/x",
        "git show origin/work/x:work/README.md",
        "git branch -a",
        "git branch -u origin/work/x",
        "git status",
        "git add -A",
        "git commit -m \"x\"",
        "git tag history/x",
    ] {
        passes(&fx.sh(c), c);
    }
}

#[test]
fn rule_e_gh_on_her_pull_request_is_refused_on_his_own_passes() {
    let fx = fixture(None, None);
    for s in [
        "merge 3 --squash",
        "close 3",
        "edit 3 --title x",
        "reopen 3",
        "ready 3",
        "merge 3 -m",
        "edit -m v1 3",
        "merge --repo o/r 3",
    ] {
        let c = format!("gh pr {s}");
        let r = fx.sh_pr(&c, PRS);
        refused(&r, 'e', &c);
        assert!(
            r.1.contains("opened by Eashah (eashah-uwu), not Bilal (ghaaso)"),
            "{c}"
        );
    }
    let ps = fx.call_in(
        "PowerShell",
        json!({ "command": "gh pr merge 3" }),
        &fx.r,
        Some(PRS),
    );
    refused(&ps, 'e', "PowerShell gh pr merge");
    for s in [
        "merge 5 --squash",
        "close 5",
        "edit 5 --title x",
        "ready 5",
        "merge",
    ] {
        let c = format!("gh pr {s}");
        passes(&fx.sh_pr(&c, PRS), &c);
    }
    let other = fx.sh_pr("gh pr merge 7", "someone-else");
    refused(&other, 'e', "a pull request of a third user");
    assert!(other.1.contains("the GitHub user someone-else"));
}

#[test]
fn rule_e_an_author_that_cannot_be_told_is_refused() {
    let fx = fixture(None, None);
    let r = fx.sh_pr("gh pr merge 9", PRS);
    refused(&r, 'e', "no author for 9");
    assert!(r.1.contains("cannot be told"));
    refused(&fx.sh_pr("gh pr close 9", ""), 'e', "an empty answer");
    refused(
        &fx.sh_pr("gh pr merge \"$N\"", PRS),
        'e',
        "a number the guard cannot read",
    );
    for c in [
        "gh pr create --title x --body y",
        "gh pr view 3",
        "gh pr list",
        "gh pr view 3 --json author",
        "gh pr checks 3",
        "gh pr diff 3",
        "gh issue close 3",
    ] {
        passes(&fx.sh_pr(c, ""), c);
    }
}

#[test]
fn fails_open_without_a_readable_owners_file() {
    for owners in [None, Some("not json"), Some("{\"people\": {}}")] {
        let fx = fixture(Some(owners), None);
        passes(
            &fx.sh("rm -rf work && git push origin main"),
            &format!("OWNERS.json {owners:?}"),
        );
        let w = json!({ "file_path": fx.at("work/a.md"), "content": "x" });
        passes(
            &fx.call("Write", w),
            &format!("Write with OWNERS.json {owners:?}"),
        );
        assert!(
            fx.last_note()
                .starts_with("OWNERS.json unreadable (fails open)"),
            "{owners:?}"
        );
    }
}

#[test]
fn an_error_inside_the_guard_is_logged_and_odd_input_passes() {
    let broken = r#"{"this_pc":"bilal","people":{"bilal":{"github":"ghaaso"},"eashah":{"name":"Eashah","paths":5}}}"#;
    let fx = fixture(Some(Some(broken)), None);
    passes(&fx.sh("rm -rf work"), "a broken paths field");
    assert!(
        fx.last_note().starts_with("guard error: TypeError"),
        "{}",
        fx.last_note()
    );
    let fx2 = fixture(None, None);
    for s in ["", "not json", "[]", "null"] {
        passes(&fx2.raw(&input::parse(s.as_bytes()), None), s);
    }
    let post = json!({
        "hook_event_name": "PostToolUse",
        "tool_name": "Bash",
        "cwd": fx2.r.to_string_lossy(),
        "tool_input": { "command": "rm -rf work" },
    });
    passes(&fx2.raw(&Input::Json(post), None), "PostToolUse");
    passes(
        &fx2.call("Read", json!({ "file_path": fx2.at("work/README.md") })),
        "Read",
    );
    let ask = json!({ "questions": [{ "question": "which?" }] });
    passes(&fx2.call("AskUserQuestion", ask), "another tool");
}

#[test]
fn this_repository_s_ordinary_calls_pass() {
    let fx = fixture(None, None);
    for c in [
        "node tools/journal.mjs --append '{\"kind\":\"fact\"}'",
        "echo x >> research-tree/build/NOTES.md",
        "git add research-tree OWNERS.json",
        "git commit -F msg.txt",
        "git push origin bilal/build",
        "git fetch origin && git status",
    ] {
        passes(&fx.sh(c), c);
    }
}
