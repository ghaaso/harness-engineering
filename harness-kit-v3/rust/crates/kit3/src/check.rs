//! The site's checks, run by a program in a fresh check copy (the sorter's job in the design: "applies the proposal
//! in the site's copy, runs the cheap checks in order ... sends a failure back in a few lines").
//!
//! The check copy is always `<work>/check` with its build cache at `<work>/check-target`: both are made again for
//! every check as APFS clones (`cp -c -R -p`, times kept) of `<work>/check-base` and of one baseline build cache
//! `<work>/target-base`, so every arm's check starts from the same files and the same build state, at the same paths
//! (cargo's record of what is built holds absolute paths).

use crate::config::Config;
use crate::util::{Res, cmd, last_lines, now, read, write};
use serde_json::{Value, json};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// One check command's result.
#[derive(Debug, Clone)]
pub struct Step {
    /// Its name in the config.
    pub name: String,
    /// Elapsed milliseconds.
    pub ms: u64,
    /// It exited 0.
    pub ok: bool,
    /// The end of its output.
    pub tail: String,
    /// The few lines a worker is sent back when it failed (rule 9).
    pub brief: String,
}

/// A full check of one state of the files.
#[derive(Debug, Clone)]
pub struct Run {
    /// Milliseconds to make the check copy and its build cache.
    pub clone_ms: u64,
    /// The steps that ran, in order; the first failure ends the list.
    pub steps: Vec<Step>,
    /// Every step passed.
    pub passed: bool,
    /// When it started and ended.
    pub t0: u64,
    /// When it ended.
    pub t1: u64,
}

impl Run {
    /// The record kept per attempt.
    #[must_use]
    pub fn json(&self) -> Value {
        json!({
            "t0": self.t0, "t1": self.t1, "clone_ms": self.clone_ms, "passed": self.passed,
            "steps": self.steps.iter().map(|s| json!({"name": s.name, "ms": s.ms, "ok": s.ok, "tail": s.tail})).collect::<Vec<_>>(),
        })
    }

    /// The failing step's few lines, for the worker.
    #[must_use]
    pub fn feedback(&self) -> String {
        self.steps
            .iter()
            .find(|s| !s.ok)
            .map(|s| format!("The check `{}` failed:\n{}", s.name, s.brief))
            .unwrap_or_default()
    }
}

/// `cp -c -R -p from to`: an APFS clone with times kept.
pub fn clone_dir(from: &Path, to: &Path) -> Res<()> {
    cmd(
        "cp",
        &[
            "-c",
            "-R",
            "-p",
            &from.to_string_lossy(),
            &to.to_string_lossy(),
        ],
        None,
    )
    .map(drop)
}

/// Removes a folder if it is there (making it writable first, as the fixed folder is kept read-only).
pub fn remove(dir: &Path) -> Res<()> {
    if dir.exists() {
        cmd("chmod", &["-R", "u+w", &dir.to_string_lossy()], None)?;
        std::fs::remove_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    Ok(())
}

/// Makes `<work>/check` and `<work>/check-target` again from the base and the baseline cache (when there is one);
/// gives the milliseconds it took.
fn fresh(cfg: &Config) -> Res<u64> {
    let t = Instant::now();
    remove(&cfg.w("check"))?;
    remove(&cfg.w("check-target"))?;
    clone_dir(&cfg.w("check-base"), &cfg.w("check"))?;
    if cfg.w("target-base").exists() {
        clone_dir(&cfg.w("target-base"), &cfg.w("check-target"))?;
    }
    Ok(u64::try_from(t.elapsed().as_millis()).unwrap_or(u64::MAX))
}

/// Checks the site with `files` (paths from the repository root, full texts) written into the check copy. Every
/// step must end by `deadline` (milliseconds since 1970), or it is ended and fails.
pub fn check(cfg: &Config, files: &[(String, String)], deadline: u64) -> Res<Run> {
    let t0 = now();
    let clone_ms = fresh(cfg)?;
    for (rel, text) in files {
        write(&cfg.w("check").join(rel), text)?;
    }
    let steps = steps(cfg, deadline)?;
    let passed = steps.iter().all(|s| s.ok);
    Ok(Run {
        clone_ms,
        steps,
        passed,
        t0,
        t1: now(),
    })
}

/// The environment every check command gets: only what cargo, rustup and node need, so a check does not depend on
/// the shell it was started from.
fn base_env(cfg: &Config) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> = ["HOME", "USER", "LOGNAME", "PATH", "TMPDIR", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok().map(|v| ((*k).to_owned(), v)))
        .collect();
    env.push((
        "CARGO_TARGET_DIR".to_owned(),
        cfg.w("check-target").to_string_lossy().into_owned(),
    ));
    env
}

/// Runs the configured check commands in order, stopping at the first that fails.
fn steps(cfg: &Config, deadline: u64) -> Res<Vec<Step>> {
    let checks = cfg
        .v
        .get("checks")
        .and_then(Value::as_array)
        .ok_or("config: `checks` is missing")?;
    let target = cfg.w("check-target").to_string_lossy().into_owned();
    let mut out = Vec::new();
    for c in checks {
        let name = c.get("name").and_then(Value::as_str).unwrap_or("check").to_owned();
        let argv: Vec<String> = c
            .get("cmd")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
            .unwrap_or_default();
        let cwd = cfg
            .w("check")
            .join(c.get("cwd").and_then(Value::as_str).unwrap_or("."));
        let mut env = base_env(cfg);
        if let Some(m) = c.get("env").and_then(Value::as_object) {
            for (k, v) in m {
                env.push((k.clone(), v.as_str().unwrap_or_default().replace("{target}", &target)));
            }
        }
        let step = run_one(&name, &argv, &cwd, &env, deadline, &cfg.w("check-out.txt"))?;
        let ok = step.ok;
        out.push(step);
        if !ok {
            break;
        }
    }
    Ok(out)
}

/// One command, its output to a file, ended with its process group at `deadline`.
pub fn run_one(
    name: &str,
    argv: &[String],
    cwd: &Path,
    env: &[(String, String)],
    deadline: u64,
    out_file: &Path,
) -> Res<Step> {
    let (prog, rest) = argv.split_first().ok_or_else(|| format!("check `{name}` has no command"))?;
    let file = std::fs::File::create(out_file).map_err(|e| e.to_string())?;
    let err = file.try_clone().map_err(|e| e.to_string())?;
    let mut c = Command::new(prog);
    c.args(rest)
        .current_dir(cwd)
        .env_clear()
        .envs(env.iter().map(|(k, v)| (k.as_str(), v.as_str())))
        .stdin(Stdio::null())
        .stdout(Stdio::from(file))
        .stderr(Stdio::from(err));
    kit_queue::sys::prepare(&mut c);
    let t = Instant::now();
    let mut child = c.spawn().map_err(|e| format!("check `{name}`: {e}"))?;
    let mut timed_out = false;
    let status = loop {
        if let Some(s) = child.try_wait().map_err(|e| e.to_string())? {
            break Some(s);
        }
        if now() > deadline {
            kit_queue::sys::kill_tree(&mut child);
            child.wait().map(drop).unwrap_or_default();
            timed_out = true;
            break None;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let ms = u64::try_from(t.elapsed().as_millis()).unwrap_or(u64::MAX);
    let text = read(out_file).unwrap_or_default();
    let ok = status.is_some_and(|s| s.success());
    let brief = if timed_out {
        "the run's time limit was reached during this check".to_owned()
    } else {
        brief(&text)
    };
    Ok(Step {
        name: name.to_owned(),
        ms,
        ok,
        tail: last_lines(&text, 60),
        brief,
    })
}

/// The few lines of a failed check a worker is sent: compiler errors with their locations, failed tests and their
/// assertions; otherwise the last lines.
#[must_use]
pub fn brief(out: &str) -> String {
    let keep = |l: &str| {
        let t = l.trim_start();
        t.starts_with("error")
            || t.starts_with("-->")
            || t.contains("panicked at")
            || t.starts_with("left:")
            || t.starts_with("right:")
            || t.starts_with("assertion")
            || t.starts_with("not ok")
            || t.starts_with("expected")
            || t.starts_with("actual")
            || t.starts_with("+ actual")
            || t.starts_with("- expected")
            || t.contains("AssertionError")
            || (t.starts_with("test ") && t.ends_with("FAILED"))
    };
    let indent = |l: &str| l.len().saturating_sub(l.trim_start().len());
    let mut picked: Vec<&str> = Vec::new();
    // A kept YAML block line (node's test runner writes `error: |-`) is followed by its message, indented deeper.
    let mut block: Option<usize> = None;
    for l in out.lines() {
        if picked.len() >= 16 {
            break;
        }
        if let Some(b) = block {
            if indent(l) > b && !l.trim().is_empty() {
                picked.push(l);
                continue;
            }
            block = None;
        }
        if keep(l) && !l.trim_start().starts_with("error: could not compile") {
            picked.push(l);
            let t = l.trim_end();
            if t.ends_with('|') || t.ends_with("|-") {
                block = Some(indent(l));
            }
        }
    }
    if picked.is_empty() {
        last_lines(out, 10)
    } else {
        picked.join("\n")
    }
}

/// Builds `<work>/check-base` from the exported commit tree and the baseline build cache from a check of the commit
/// as it is (which must pass).
pub fn prepare(cfg: &Config) -> Res<Run> {
    let base = cfg.w("check-base");
    if !base.exists() {
        std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
        for d in cfg.list("check_dirs") {
            clone_dir(&cfg.w("commit-tree").join(&d), &base.join(&d))?;
        }
    }
    remove(&cfg.w("target-base"))?;
    let run = check(cfg, &[], now().saturating_add(3_600_000))?;
    if run.passed {
        clone_dir(&cfg.w("check-target"), &cfg.w("target-base"))?;
    }
    Ok(run)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_brief_keeps_errors_and_failed_assertions() {
        let out = "   Compiling x\nerror[E0061]: this function takes 6 arguments but 5 arguments were supplied\n  --> src/main.rs:502:19\nnoise\nerror: could not compile `x`\n";
        assert_eq!(
            brief(out),
            "error[E0061]: this function takes 6 arguments but 5 arguments were supplied\n  --> src/main.rs:502:19"
        );
        assert_eq!(brief("a\nb"), "a\nb");
    }

    #[test]
    fn a_brief_keeps_the_message_under_a_node_error_block() {
        let out = "not ok 29 - t\n  ---\n  error: |-\n    The input did not match /x\"$/. Input:\n    \n    'long'\n  \
                   code: 'ERR_ASSERTION'\n  name: 'AssertionError'\n";
        assert_eq!(
            brief(out),
            "not ok 29 - t\n  error: |-\n    The input did not match /x\"$/. Input:\n  name: 'AssertionError'"
        );
    }
}
