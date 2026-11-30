//! The oracle tests of the record guard's paths. `oracle.mjs` builds the fixture of `fixture.json`, runs the
//! JavaScript record guard's own functions on each case against it and writes `tests/cases.rs`; every expected value
//! there is the JavaScript's, never this code's. Here the same fixture is built again and each case is run through
//! the Rust functions.

mod cases;

use super::repo::Repo;
use super::{Checkout, Mode, Word, Write, judge_file_tool, judge_hit, place};
use crate::hooks::record_guard::{Call, Refusal};
use crate::shared::guard::real_path;
use serde_json::{Value, json};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

/// The settings every git step of the fixture runs with (as `oracle.mjs` runs them).
const GIT_SETTINGS: [&str; 10] = [
    "-c",
    "user.name=fixture",
    "-c",
    "user.email=fixture@example.invalid",
    "-c",
    "commit.gpgsign=false",
    "-c",
    "core.autocrlf=false",
    "-c",
    "init.defaultBranch=main",
];

/// The fixture's folder, built once for the whole test run.
fn base() -> Result<&'static Path, String> {
    static BASE: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    BASE.get_or_init(build)
        .as_deref()
        .map_err(ToOwned::to_owned)
}

/// One step of `fixture.json`.
fn step(base: &Path, parts: &[&str]) -> Result<(), String> {
    let at = |rel: &str| base.join(rel);
    let fail = |e: std::io::Error| format!("{parts:?}: {e}");
    match parts {
        ["file", rel, text] => {
            let p = at(rel);
            if let Some(dir) = p.parent() {
                std::fs::create_dir_all(dir).map_err(fail)?;
            }
            std::fs::write(&p, text).map_err(fail)
        }
        ["append", rel, text] => std::fs::OpenOptions::new()
            .append(true)
            .open(at(rel))
            .and_then(|mut f| f.write_all(text.as_bytes()))
            .map_err(fail),
        ["git", dir, args @ ..] => {
            let ok = Command::new("git")
                .args(GIT_SETTINGS)
                .arg("-C")
                .arg(at(dir))
                .args(args)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_err(fail)?
                .success();
            if ok {
                Ok(())
            } else {
                Err(format!("{parts:?} failed"))
            }
        }
        _ => Err(format!("unknown fixture step {parts:?}")),
    }
}

/// Builds the fixture in the temporary folder, in a folder named as long as the oracle's.
fn build() -> Result<PathBuf, String> {
    let tmp = real_path(&std::env::temp_dir()).map_err(|e| e.to_string())?;
    let base = tmp.join(format!("rgp-{:010}", std::process::id()));
    if base.exists() {
        std::fs::remove_dir_all(&base).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let steps: Value =
        serde_json::from_str(include_str!("fixture.json")).map_err(|e| e.to_string())?;
    for s in steps.as_array().into_iter().flatten() {
        let parts: Vec<&str> = s
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        step(&base, &parts)?;
    }
    Ok(base)
}

/// The placeholders of `oracle.mjs` and the texts they stand for.
fn forms(base: &Path) -> Vec<(&'static str, String)> {
    let b = base.to_string_lossy().into_owned();
    let bf = b.replace('\\', "/");
    let low = |s: &str| {
        let mut it = s.chars();
        it.next().map_or_else(String::new, |c| {
            format!("{}{}", c.to_ascii_lowercase(), it.as_str())
        })
    };
    let after_drive = |s: &str| s.get(3..).unwrap_or("").to_owned();
    vec![
        ("{B}", b.clone()),
        ("{BF}", bf.clone()),
        ("{b}", low(&b)),
        ("{bf}", low(&bf)),
        ("{BB}", format!("/{}", low(&bf).replacen(':', "", 1))),
        ("{BND}", after_drive(&b)),
        ("{BNDF}", after_drive(&bf)),
    ]
}

/// Every placeholder in the strings of `v` replaced by its text.
fn fill(v: &mut Value, forms: &[(&'static str, String)]) {
    match v {
        Value::String(s) => {
            for (k, x) in forms {
                *s = s.replace(k, x);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|i| fill(i, forms)),
        Value::Object(o) => o.values_mut().for_each(|i| fill(i, forms)),
        _ => {}
    }
}

/// A refusal as the oracle writes it.
fn refusal(r: &Refusal) -> Value {
    json!({ "what": r.what, "why": r.why })
}

/// An allowed call, or the refusal.
fn outcome(r: Result<(), Refusal>) -> Value {
    r.map_or_else(|e| refusal(&e), |()| json!({ "ok": null }))
}

fn text<'a>(case: &'a Value, key: &str) -> &'a str {
    case.get(key).and_then(Value::as_str).unwrap_or("")
}

fn flag(case: &Value, key: &str) -> bool {
    case.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn mode(name: &str) -> Mode {
    match name {
        "append" => Mode::Append,
        "delete" => Mode::Delete,
        "restore" => Mode::Restore,
        "touch" => Mode::Touch,
        _ => Mode::Overwrite,
    }
}

/// Runs one case through the Rust functions, against a repository read afresh (as one hook process reads it).
fn run(base: &Path, case: &Value) -> Value {
    let repo = Repo::at(&base.join(text(case, "repo")));
    let cwd = PathBuf::from(text(case, "cwd"));
    let call = Call {
        tool: text(case, "tool").to_owned(),
        cwd: cwd.clone(),
        names_journal: flag(case, "namesJournal"),
    };
    match text(case, "op") {
        "file" => outcome(judge_file_tool(
            &repo,
            &call,
            case.get("ti").unwrap_or(&Value::Null),
        )),
        "hit" => {
            let word = Word {
                v: text(case, "v").to_owned(),
                dynamic: flag(case, "dyn"),
                glob: flag(case, "glob"),
                quoted: false,
            };
            let write = Write {
                word: &word,
                mode: mode(text(case, "mode")),
                cwd: &cwd,
                verb: text(case, "verb"),
                untracked: flag(case, "untracked"),
            };
            outcome(judge_hit(&repo, &call, &write))
        }
        "canonical" => match place::canonical(text(case, "p"), &cwd) {
            Ok(p) if p.as_os_str().is_empty() => json!({ "ok": null }),
            Ok(p) => json!({ "ok": p.to_string_lossy() }),
            Err(e) => refusal(&e),
        },
        "locate" => {
            let at = repo.locate(Path::new(text(case, "p"))).map(|at| {
                json!({
                    "top": at.top.to_string_lossy(),
                    "rel": at.rel,
                    "kind": if at.kind == Checkout::Main { "main" } else { "worktree" },
                })
            });
            json!({ "ok": at })
        }
        other => json!({ "error": format!("unknown op {other}") }),
    }
}

/// Runs the case and compares what the Rust gives with what the JavaScript gave.
fn check(case: &str, expected: &str) {
    let base = base();
    assert!(base.is_ok(), "the fixture was not built: {base:?}");
    let Ok(base) = base else { return };
    let forms = forms(base);
    let mut case: Value = serde_json::from_str(case).unwrap_or(Value::Null);
    let mut want: Value = serde_json::from_str(expected).unwrap_or(Value::Null);
    fill(&mut case, &forms);
    fill(&mut want, &forms);
    assert_eq!(run(base, &case), want, "case {case}");
}
