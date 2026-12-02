//! The shell unit's oracle: the cases of `oracle.rs`, each with the JavaScript hook's own result, run against the
//! Rust functions. The repository cases build a made-up repository in the temporary folder by the same steps.

use super::super::Class;
use super::oracle::{FM05, LEVELS, OPS, OWNER_LINE, SCOPE, SHA256, WRITES};
use super::{
    ShellCaller, gate_at, owner_record_at, shell_decision_at, shell_writes_at, switch_target,
};
use crate::shared::paths;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// One step of the made-up repository, or one decision on it with the JavaScript's result.
pub(super) enum Op {
    /// A file (relative to the repository) and its text.
    Write(&'static str, &'static str),
    /// A git command run in the repository.
    Git(&'static [&'static str]),
    /// `gate(cwd, level)`: the folder (relative), the level (0: none), the code and the message.
    Gate(&'static str, u8, u8, &'static str),
    /// The last pass token: its key and level.
    PassKey(&'static str, u8),
    /// `shellDecision`.
    Shell {
        cmd: &'static str,
        cwd: &'static str,
        caller: &'static str,
        /// `st.cargoErr`: each kind's series of error counts.
        cargo_err: &'static [(&'static str, &'static [f64])],
        why: Option<&'static str>,
        related: bool,
    },
    /// `switchTarget(sub, args, repo)`.
    Switch(&'static str, &'static str, Option<Option<&'static str>>),
}

fn caller(name: &str, cargo_err: &[(&str, &[f64])]) -> ShellCaller {
    let (migration, agent, kind, prompt) = match name {
        "M" => (true, true, "build", ""),
        "I" => (
            true,
            true,
            "build-invariant",
            "build-invariant: step 3.1 of the Rust move\nowner: r57-9001\n",
        ),
        "O" => (true, false, "build", ""),
        _ => (false, false, "", ""),
    };
    ShellCaller {
        migration,
        agent,
        kind: kind.to_owned(),
        prompt: prompt.to_owned(),
        cargo_err: cargo_err
            .iter()
            .map(|(k, s)| ((*k).to_owned(), s.to_vec()))
            .collect(),
    }
}

fn fresh_dir() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    paths::normalize(&std::env::temp_dir().join(format!("mg-shell-{}-{nanos}", std::process::id())))
}

fn last_pass(root: &Path) -> (String, u64) {
    let body = std::fs::read_to_string(root.join(".claude/logs/migration-gate/passes.jsonl"))
        .unwrap_or_default();
    let last = body.trim().rsplit('\n').next().unwrap_or("").to_owned();
    let v: serde_json::Value = serde_json::from_str(&last).unwrap_or_default();
    (
        v.get("key")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_owned(),
        v.get("level")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0),
    )
}

#[test]
fn oracle_repository_steps_match_the_javascript() {
    let base = fresh_dir();
    let repo = base.join("repo");
    assert!(std::fs::create_dir_all(&repo).is_ok());
    let root_text = repo.display().to_string();
    let norm = |s: &str| s.replace(&root_text, "<ROOT>");
    let at = |rel: &str| paths::resolve(&repo, &[rel]);
    for (n, op) in OPS.iter().enumerate() {
        match op {
            Op::Write(rel, body) => {
                let p = repo.join(rel);
                assert!(
                    p.parent()
                        .is_some_and(|d| std::fs::create_dir_all(d).is_ok())
                );
                assert!(std::fs::write(&p, body).is_ok(), "step {n}");
            }
            Op::Git(args) => {
                let ok = Command::new("git")
                    .args(*args)
                    .current_dir(&repo)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .is_ok_and(|s| s.success());
                assert!(ok, "step {n}: git {args:?}");
            }
            Op::Gate(rel, level, code, msg) => {
                let (c, m) = gate_at(&repo, &at(rel), (*level > 0).then_some(*level));
                assert_eq!((c, norm(&m).as_str()), (*code, *msg), "step {n}: gate");
            }
            Op::PassKey(key, level) => {
                assert_eq!(
                    last_pass(&repo),
                    ((*key).to_owned(), u64::from(*level)),
                    "step {n}"
                );
            }
            Op::Shell {
                cmd,
                cwd,
                caller: who,
                cargo_err,
                why,
                related,
            } => {
                let got = shell_decision_at(&repo, cmd, &at(cwd), &caller(who, cargo_err))
                    .map_or_else(
                        |_| (Some("<error>".to_owned()), false),
                        |v| (v.why.map(|w| norm(&w)), v.related),
                    );
                assert_eq!(
                    got,
                    (why.map(str::to_owned), *related),
                    "step {n}: {cmd:?} as {who}"
                );
            }
            Op::Switch(sub, args, want) => {
                let got = switch_target(sub, args, &repo);
                assert_eq!(
                    got,
                    want.map(|w| w.map(str::to_owned)),
                    "step {n}: {sub} {args:?}"
                );
            }
        }
    }
    for (cmd, cwd, want) in WRITES {
        let got: Vec<(Class, String)> = shell_writes_at(&repo, cmd, &at(cwd))
            .into_iter()
            .map(|h| (h.class, h.name))
            .collect();
        let want: Vec<(Class, String)> = want.iter().map(|(c, n)| (*c, (*n).to_owned())).collect();
        assert_eq!(got, want, "shellWrites {cmd:?} in {cwd}");
    }
    for (text, want) in OWNER_LINE {
        assert_eq!(
            owner_record_at(&repo, &[text], false).as_deref(),
            *want,
            "ownerRecord {text:?}"
        );
    }
    if std::fs::remove_dir_all(&base).is_err() {
        assert!(!base.exists() || base.is_dir());
    }
}

#[test]
fn oracle_fm05_matches_the_javascript() {
    for (cmd, want) in FM05 {
        assert_eq!(super::is_fm05(cmd), *want, "FM05 {cmd:?}");
    }
}

#[test]
fn oracle_levels_and_scope_match_the_javascript() {
    for (files, want) in LEVELS {
        let f: Vec<String> = files.iter().map(|s| (*s).to_owned()).collect();
        assert_eq!(super::level_of(&f), *want, "levelOf {files:?}");
    }
    for (branch, want) in SCOPE {
        assert_eq!(super::in_scope(*branch), *want, "inScope {branch:?}");
    }
}

#[test]
fn oracle_area_key_hash_matches_node() {
    for (text, want) in SHA256 {
        assert_eq!(
            super::git::sha256_hex(text.as_bytes()),
            *want,
            "sha256 {text:?}"
        );
    }
}
