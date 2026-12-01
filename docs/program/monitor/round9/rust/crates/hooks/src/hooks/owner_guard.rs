//! owner-guard: the port of `.claude/hooks/owner-guard.mjs` (the owner's ruling r58-0005; who has what: `OWNERS.json`,
//! record r58-0101), run as `harness-hooks owner-guard`. A PreToolUse hook for Write, Edit, MultiEdit, NotebookEdit,
//! Bash and PowerShell: nothing another person has done and pushed is changed from this PC.
//!
//! - rule a: a file tool writing a path one of another person's path patterns matches ([`world`]);
//! - rule b: a shell command writing, moving, deleting or restoring such a path, or a folder that holds one. The
//!   JavaScript copies the record guard's lexer and command reading; here that reading is the record guard's own
//!   (`hooks::record_guard::shell::judge`), with this hook's `World` deciding each write ([`world`]);
//! - rules c and d: git commands changing another person's branch or tag, or pushing to a shared branch ([`git`]);
//! - rule e: `gh pr merge|close|edit|reopen|ready` on a pull request opened by someone else ([`git`]); its author
//!   from `gh pr view` (5 s), or from `OWNER_GUARD_PR_AUTHOR` where that is set (the tests).
//!
//! It fails open: an `OWNERS.json` it cannot read in the checkout and in the main checkout, an unreadable input and an
//! error of the guard itself let the call through and are logged. Refusals are logged to `owner-guard.jsonl`.

mod git;
mod owners;
#[cfg(test)]
mod tests;
mod world;

use crate::hooks::record_guard::Call;
use crate::hooks::record_guard::calls::{self, Lang};
use crate::hooks::record_guard::protect::repo::{Repo, read_message, same};
use crate::hooks::record_guard::shell::judge::{Halt, Judge};
use crate::hooks::record_guard::shell::lexer::Shell;
use crate::shared::context::Context;
use crate::shared::input::{self, Input};
use crate::shared::js;
use crate::shared::log::{self, Record};
use crate::shared::outcome::Outcome;
use owners::{Owners, owners_of};
use serde_json::Value;
use std::path::{Path, PathBuf};
use world::Owner;

/// The hook's log in the logs folder.
const LOG: &str = "owner-guard.jsonl";

/// The environment variable that stands in for `gh pr view` (the tests).
const PR_AUTHOR_VAR: &str = "OWNER_GUARD_PR_AUTHOR";

/// The tools the guard judges.
const TOOLS: [&str; 6] = [
    "Write",
    "Edit",
    "MultiEdit",
    "NotebookEdit",
    "Bash",
    "PowerShell",
];

/// The note of a guard error met inside the reading of a command (where the JavaScript throws a `TypeError`).
const FAULT: &str = "TypeError: the guard's reading of the call threw";

/// The hook's work for one call: reads its input, judges it and gives the outcome `main` ends with.
#[must_use]
pub fn entry(ctx: &Context) -> Outcome {
    let pr_env = std::env::var_os(PR_AUTHOR_VAR).map(|v| v.to_string_lossy().into_owned());
    let place = Place {
        dir: ctx.clone.clone(),
        logs: ctx.logs(),
    };
    run(&place, &input::read_stdin(), js::now_ms(), pr_env)
}

/// Where the hook belongs: its repository's folder (the JavaScript's `repo`) and the logs folder.
#[derive(Debug, Clone)]
struct Place {
    dir: PathBuf,
    logs: PathBuf,
}

/// The per-call fields of every log record: the JavaScript's `rec`.
struct Rec {
    now: u64,
    session: Option<String>,
    tool: String,
}

impl Rec {
    fn record(&self) -> Record {
        let r = Record::new().int("t", self.now);
        let r = match &self.session {
            Some(s) => r.cut("session", s, 8),
            None => r.null("session"),
        };
        r.str("tool", &self.tool)
    }
}

/// What `loadOwners` gave.
enum Loaded {
    /// Who has what.
    Owners(Owners),
    /// `OWNERS.json` unreadable: the call passes (logged).
    Open,
    /// A `TypeError` on a malformed field: a guard error.
    Fault(String),
}

/// `String(s).slice(0, n)`.
fn cut_utf16(s: &str, n: usize) -> String {
    let u = js::utf16(s);
    String::from_utf16_lossy(u.get(..n).unwrap_or(&u))
}

/// The JavaScript's `loadOwners()`: `OWNERS.json` of the checkout holding the call's folder, else of the main
/// checkout.
fn load_owners(repo: &Repo, cwd0: &Path, place: &Place, rec: &Rec) -> Loaded {
    let mut tops: Vec<PathBuf> = Vec::new();
    if let Some(at) =
        Owner::canon(&cwd0.to_string_lossy(), &place.dir).and_then(|c| repo.locate(&c))
    {
        tops.push(at.top);
    }
    if !tops.iter().any(|t| same(t, repo.main())) {
        tops.push(repo.main().to_path_buf());
    }
    let mut tried: Vec<String> = Vec::new();
    let mut found: Option<(Value, PathBuf)> = None;
    for t in &tops {
        let file = t.join("OWNERS.json");
        let message = match std::fs::read(&file) {
            Err(e) => read_message(&e, &file),
            Ok(bytes) => match serde_json::from_str::<Value>(&String::from_utf8_lossy(&bytes)) {
                Ok(v) => {
                    found = Some((v, file));
                    break;
                }
                Err(e) => e.to_string(),
            },
        };
        let first = message.split('\n').next().unwrap_or_default();
        tried.push(format!(
            "{}: {}",
            file.to_string_lossy(),
            cut_utf16(first, 100)
        ));
    }
    let parsed = found.as_ref().map_or(Ok(None), |(o, _)| owners_of(o));
    match parsed {
        Ok(Some(o)) => Loaded::Owners(o),
        Err(e) => Loaded::Fault(e),
        Ok(None) => {
            let why = if tried.is_empty() {
                let from = found.as_ref().map_or_else(
                    || "null".to_owned(),
                    |(_, f)| f.to_string_lossy().into_owned(),
                );
                format!("{from} names no this_pc among people")
            } else {
                tried.join("; ")
            };
            log::append(
                &place.logs,
                LOG,
                &rec.record().str("decision", "allow").str(
                    "note",
                    &format!("OWNERS.json unreadable (fails open): {why}"),
                ),
            );
            Loaded::Open
        }
    }
}

/// [`entry`] on a given input at a given time, with `OWNER_GUARD_PR_AUTHOR` as given.
fn run(place: &Place, input: &Input, now: u64, pr_env: Option<String>) -> Outcome {
    let j = match input {
        Input::Json(v) => v,
        Input::Unreadable => {
            log::append(
                &place.logs,
                LOG,
                &Record::new()
                    .int("t", now)
                    .str("decision", "allow")
                    .str("note", "hook input unreadable"),
            );
            return Outcome::Pass;
        }
    };
    if !(j.is_object() || j.is_array())
        || j.get("hook_event_name").and_then(Value::as_str) != Some("PreToolUse")
    {
        return Outcome::Pass;
    }
    let tool = j
        .get("tool_name")
        .filter(|v| js::truthy(v))
        .map(js::to_string)
        .unwrap_or_default();
    let empty = Value::Object(serde_json::Map::new());
    let ti = j
        .get("tool_input")
        .filter(|v| v.is_object() || v.is_array())
        .unwrap_or(&empty);
    let rec = Rec {
        now,
        session: j
            .get("session_id")
            .and_then(Value::as_str)
            .map(str::to_owned),
        tool,
    };
    let cwd0 = match j.get("cwd").and_then(Value::as_str) {
        Some(c) if !c.is_empty() => PathBuf::from(c),
        _ => place.dir.clone(),
    };
    if !TOOLS.contains(&rec.tool.as_str()) {
        return Outcome::Pass;
    }
    let repo = Repo::at(&place.dir);
    let owners = match load_owners(&repo, &cwd0, place, &rec) {
        Loaded::Owners(o) => o,
        Loaded::Open => return Outcome::Pass,
        Loaded::Fault(e) => return guard_error(place, &rec, &e),
    };
    let mut owner = Owner {
        repo,
        dir: place.dir.clone(),
        owners,
        pr_env,
        fault: false,
    };
    let verdict = judge(&mut owner, &rec.tool, ti, &cwd0);
    match verdict {
        Err(Halt::Fault) => guard_error(place, &rec, FAULT),
        _ if owner.fault => guard_error(place, &rec, FAULT),
        Ok(()) => Outcome::Pass,
        Err(Halt::Refuse(r)) => {
            log::append(
                &place.logs,
                LOG,
                &rec.record()
                    .str("path", &r.what)
                    .str("decision", "deny")
                    .str("why", &r.why),
            );
            Outcome::Refuse(r.why)
        }
    }
}

/// Rule b for the shell tools (and PowerShell's inline .NET calls), rule a for the file tools.
fn judge(owner: &mut Owner, tool: &str, ti: &Value, cwd0: &Path) -> Result<(), Halt> {
    if tool != "Bash" && tool != "PowerShell" {
        return owner.check_file_tool(tool, ti, cwd0).map_err(Halt::Refuse);
    }
    let cmd = ti
        .get("command")
        .filter(|v| js::truthy(v))
        .map(js::to_string)
        .unwrap_or_default();
    let mut call = Call {
        tool: tool.to_owned(),
        cwd: cwd0.to_path_buf(),
        names_journal: false,
    };
    let shell = if tool == "PowerShell" {
        Shell::Ps
    } else {
        Shell::Sh
    };
    Judge {
        world: &mut *owner,
        call: &mut call,
    }
    .judge_shell(&cmd, shell, cwd0, 0)?;
    if tool == "PowerShell"
        && let Some(r) = calls::check_code_with(owner, &mut call, &cmd, cwd0, Lang::DotNet)
    {
        return Err(Halt::Refuse(r));
    }
    Ok(())
}

/// An error of the guard itself: logged, the call passes.
fn guard_error(place: &Place, rec: &Rec, e: &str) -> Outcome {
    log::append(
        &place.logs,
        LOG,
        &rec.record()
            .str("decision", "allow")
            .str("note", &cut_utf16(&format!("guard error: {e}"), 300)),
    );
    Outcome::Pass
}
