//! hypothesis-gate: the port of `.claude/hooks/hypothesis-gate.mjs`, run as `harness-hooks hypothesis-gate` (unit
//! `l3-fix-hypothesis-gate`; owner rulings r58-0017, r58-0021, r58-0027). Written from the JavaScript and its test
//! file; the unit tests' expected values are the JavaScript hook's own outputs on the same inputs
//! (`hypothesis_gate/oracle-gen.mjs` prints them). Oracle: C-051 and FM-01.hooks.
//!
//! `PreToolUse` on Write, Edit, `MultiEdit`, `NotebookEdit`, Bash, `PowerShell`, Agent, Task and
//! `mcp__ccd_session__start_session`. Four refusals (exit 2, `hypothesis gate: <why>` on standard error):
//!
//! 1. Reading before writing ([`reads`]): a write of `docs/program/hypotheses/*-HYPOTHESIS-*.md` (a file tool on the
//!    path, or a shell command naming it with a write) needs full reads of both learning files in the session's own
//!    transcript since its last compaction.
//! 2. The form ([`form`]): a Write of a hypothesis must pass `checkHypothesis`.
//! 3. The pass ([`pass`]): a step of the new work (a write under `data2` or `model2`, a command naming them that is
//!    not a pure read, a helper whose input names them, or a command reaching a rented machine) needs a valid pass
//!    of `DATA-HYPOTHESIS-*.md`, and of `MODEL-HYPOTHESIS-*.md` for `model2` and rented machines.
//! 4. Graph of thoughts in the open ([`got`], [`ledger`]): the text a Write, Edit or `MultiEdit` of a hypothesis
//!    would leave carries `Search: <folder>` or `Not reached by a graph of thoughts: <text>` in its first 40 lines,
//!    and with `Search:` its "What was actually done" section equals the ledger of `tools/check-got.mjs`, ported here
//!    (no node is started, FM-09). When the clone has no `tools/check-got.mjs`, the check ends as the JavaScript's
//!    does when its import failed: `tools/check-got.mjs cannot be loaded: Cannot find module ...`.
//!
//! The root is `HYPOTHESIS_GATE_ROOT` (resolved) or the clone. Writes nothing. Input that is not JSON, or an internal
//! error, lets the call through unless the raw input names a root or a rented-machine command; then it is refused
//! with the error named. Known difference: for input that is not JSON that error is `serde_json`'s description, not
//! V8's. The patterns are matched with std alone ([`text`]); the shell lexer of record-guard is not used, as the
//! JavaScript matches the raw command text and a lexer would see different words.

mod form;
mod got;
mod ledger;
mod pass;
mod reads;
#[cfg(test)]
mod tests;
mod text;

use crate::shared::context::Context;
use crate::shared::input::{self, Input};
use crate::shared::js;
use crate::shared::outcome::Outcome;
use crate::shared::paths;
use serde_json::Value;
use std::io::Read;
use std::path::{Path, PathBuf};

/// The file tools.
const WRITE_TOOLS: [&str; 4] = ["Write", "Edit", "MultiEdit", "NotebookEdit"];
/// The shell tools.
const SHELL_TOOLS: [&str; 2] = ["Bash", "PowerShell"];
/// The tools that start a helper or a session.
const START_TOOLS: [&str; 3] = ["Agent", "Task", "mcp__ccd_session__start_session"];

/// The hook's work for one call: reads the call on standard input.
#[must_use]
pub fn entry(ctx: &Context) -> Outcome {
    let mut bytes = Vec::new();
    if std::io::stdin().lock().read_to_end(&mut bytes).is_err() {
        return Outcome::Pass;
    }
    Gate::from_ctx(ctx).outcome(&bytes)
}

/// What the gate reads besides its input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gate {
    /// `ROOT`: the repository the hypotheses, learning files and journal are read from.
    root: PathBuf,
    /// The process's current folder (for a call's relative `cwd`).
    cwd: PathBuf,
    /// The ledger's source and transcripts.
    got: got::Got,
}

/// A variable's value when it is set and not empty.
fn var(name: &str) -> Option<String> {
    std::env::var_os(name)
        .map(|v| v.to_string_lossy().into_owned())
        .filter(|v| !v.is_empty())
}

/// `projectsDir(root)` of check-got: `GOT_PROJECTS_DIR`, else `~/.claude/projects/<root with each UTF-16 unit
/// outside [A-Za-z0-9] made '-'>`.
fn projects_dir(root: &Path, cwd: &Path) -> PathBuf {
    if let Some(p) = var("GOT_PROJECTS_DIR") {
        return paths::resolve(cwd, &[&p]);
    }
    let home = var("USERPROFILE")
        .or_else(|| var("HOME"))
        .unwrap_or_default();
    let mut name = String::new();
    for c in root.to_string_lossy().chars() {
        if c.is_ascii_alphanumeric() {
            name.push(c);
        } else {
            name.extend(std::iter::repeat_n('-', c.len_utf16()));
        }
    }
    paths::resolve(cwd, &[&home, ".claude", "projects", &name])
}

/// `String(e.message).slice(0, 200)`.
fn first_200(s: &str) -> String {
    let mut u = js::utf16(s);
    u.truncate(200);
    String::from_utf16_lossy(&u)
}

/// `String(v || '')`.
fn text_of(v: Option<&Value>) -> String {
    v.filter(|x| js::truthy(x))
        .map(js::to_string)
        .unwrap_or_default()
}

/// The `catch` of the JavaScript's main: a refusal naming the error when the raw input names a root or a
/// rented-machine command, else the call passes.
fn internal(raw: &str, err: &str) -> Outcome {
    if text::roots(raw).is_empty() && !text::rented(raw) {
        return Outcome::Pass;
    }
    Outcome::Refuse(format!(
        "hypothesis gate: internal error ({}); a step of the new work is refused while the gate cannot check it.",
        first_200(err)
    ))
}

impl Gate {
    /// The gate of a running program: the root from `HYPOTHESIS_GATE_ROOT` or the clone; `tools/check-got.mjs` in
    /// the clone (where the JavaScript hook imports it from).
    #[must_use]
    pub fn from_ctx(ctx: &Context) -> Self {
        let root = var("HYPOTHESIS_GATE_ROOT")
            .map_or_else(|| ctx.clone.clone(), |r| paths::resolve(&ctx.cwd, &[&r]));
        let file = ctx.clone.join("tools").join("check-got.mjs");
        let loaded = if file.is_file() {
            Ok(())
        } else {
            Err(format!(
                "Cannot find module '{}' imported from {}",
                file.display(),
                ctx.hooks_dir().join("hypothesis-gate.mjs").display()
            ))
        };
        let projects = projects_dir(&root, &ctx.cwd);
        Self {
            root,
            cwd: ctx.cwd.clone(),
            got: got::Got { loaded, projects },
        }
    }

    /// How the hook ends on the raw input.
    #[must_use]
    pub fn outcome(&self, bytes: &[u8]) -> Outcome {
        let raw = String::from_utf8_lossy(bytes);
        let j = match input::parse(bytes) {
            Input::Json(j) => j,
            Input::Unreadable => {
                let why = serde_json::from_str::<Value>(&raw).err().map_or_else(
                    || "Unexpected end of JSON input".to_owned(),
                    |e| e.to_string(),
                );
                return internal(&raw, &why);
            }
        };
        if !js::truthy(&j)
            || j.get("hook_event_name")
                .filter(|e| js::truthy(e))
                .is_some_and(|e| e.as_str() != Some("PreToolUse"))
        {
            return Outcome::Pass;
        }
        match self.decide(&j) {
            Ok(None) => Outcome::Pass,
            Ok(Some(why)) => Outcome::Refuse(format!("hypothesis gate: {why}")),
            Err(e) => internal(&raw, &e),
        }
    }

    /// `decide(j)`: `Ok(None)` lets the call through, `Ok(Some(why))` refuses it, `Err` is the JavaScript's throw.
    ///
    /// # Errors
    /// The message of the JavaScript's exception.
    pub fn decide(&self, j: &Value) -> Result<Option<String>, String> {
        let tool = text_of(j.get("tool_name"));
        let empty = Value::Object(serde_json::Map::new());
        let inp = j
            .get("tool_input")
            .filter(|v| js::truthy(v))
            .unwrap_or(&empty);
        let is_write = WRITE_TOOLS.contains(&tool.as_str());
        let is_shell = SHELL_TOOLS.contains(&tool.as_str());
        let path = inp
            .get("file_path")
            .filter(|v| js::truthy(v))
            .or_else(|| inp.get("notebook_path"));
        let cmd = text_of(inp.get("command"));
        let hyp_write = (is_write && text::is_hypothesis_path(&reads::norm(path)))
            || (is_shell && text::shell_writes_hypothesis(&cmd));
        if hyp_write && let Some(why) = self.hypothesis_write(j, &tool, inp)? {
            return Ok(Some(why));
        }
        let Some((model, why)) = step_needs(&tool, inp, path, &cmd) else {
            return Ok(None);
        };
        let journal = pass::journal(&self.root);
        let mut miss = Vec::new();
        let kinds: &[&str] = if model { &["DATA", "MODEL"] } else { &["DATA"] };
        for k in kinds {
            if let Err(fault) = pass::state(&self.root, k, &journal)? {
                miss.push(fault);
            }
        }
        if miss.is_empty() {
            return Ok(None);
        }
        Ok(Some(format!(
            "this is a step of the new work ({why}) and needs the owner's pass first: {}. Ask him to pass the hypothesis; nothing of the new work runs before.",
            miss.join("; ")
        )))
    }

    /// Refusals 1, 2 and 4 for a call that writes a hypothesis.
    fn hypothesis_write(
        &self,
        j: &Value,
        tool: &str,
        inp: &Value,
    ) -> Result<Option<String>, String> {
        let got = reads::own_transcript(j).and_then(|tp| reads::since_compaction(&tp));
        let mut miss = Vec::new();
        if !got.is_some_and(|g| g.neural) {
            miss.push(form::LEARNING_N);
        }
        if !got.is_some_and(|g| g.data) {
            miss.push(form::LEARNING_D);
        }
        if !miss.is_empty() {
            let since = if got.is_some_and(|g| g.compacted) {
                "since this session's last compaction"
            } else {
                "in this session"
            };
            return Ok(Some(format!(
                "writing a hypothesis needs both learning files read in full {since}. Read {} with the Read tool (no offset, no limit), then write again.",
                miss.join(" and ")
            )));
        }
        if tool == "Write" {
            let f = form::check(&text_of(inp.get("content")), &self.root);
            if !f.is_empty() {
                let n = f.len();
                let shown: Vec<&str> = f.iter().take(8).map(String::as_str).collect();
                let more = if n > 8 {
                    format!(
                        " ... and {} more (node tools/check-hypothesis.mjs <file> lists all).",
                        n.saturating_sub(8)
                    )
                } else {
                    String::new()
                };
                return Ok(Some(format!(
                    "the hypothesis does not meet the form ({n} fault{}). Fix and write again: {}{more}",
                    if n > 1 { "s" } else { "" },
                    shown.join(" ")
                )));
            }
        }
        if matches!(tool, "Write" | "Edit" | "MultiEdit") {
            let cwd = j.get("cwd").filter(|v| js::truthy(v)).map(js::to_string);
            let text = got::resulting_text(tool, inp, cwd.as_deref(), &self.root, &self.cwd)?;
            if let Some(text) = text {
                let g = got::check_lines(&text, &self.root, &self.got).unwrap_or_else(|e| {
                    Some(format!(
                        "the graph-of-thoughts check could not run ({}); a hypothesis is not written while it cannot be checked.",
                        first_200(&e)
                    ))
                });
                if g.is_some() {
                    return Ok(g);
                }
            }
        }
        Ok(None)
    }
}

/// `stepNeeds(tool, input)`: `Some((model, why))` for a step of the new work (`model` when the model pass is needed
/// too), `None` otherwise.
fn step_needs(tool: &str, inp: &Value, path: Option<&Value>, cmd: &str) -> Option<(bool, String)> {
    let (roots, rented, why) = if WRITE_TOOLS.contains(&tool) {
        let roots = text::roots(&text_of(path));
        let why = format!("a write under {}", roots.join(" and "));
        (roots, false, why)
    } else if SHELL_TOOLS.contains(&tool) {
        let roots = text::roots(cmd);
        let rented = text::rented(cmd);
        if (!roots.is_empty() || rented) && text::is_pure_read(cmd) {
            return None;
        }
        let why = if rented {
            "a command that reaches a rented machine".to_owned()
        } else {
            format!("a command naming {}", roots.join(" and "))
        };
        (roots, rented, why)
    } else if START_TOOLS.contains(&tool) {
        let roots = text::roots(&inp.to_string());
        let why = format!(
            "a helper or session whose prompt names {}",
            roots.join(" and ")
        );
        (roots, false, why)
    } else {
        return None;
    };
    if roots.is_empty() && !rented {
        return None;
    }
    Some((rented || roots.contains(&"model2"), why))
}
