//! record-guard: the port of `.claude/hooks/record-guard.mjs` (CLAUDE.md rule 1: records are kept as they are), run as
//! `harness-hooks record-guard`. Not ported before; written from the JavaScript in three units by its rule families:
//!
//! - [`protect`] (`l3-record-guard-paths`): one real path for every form of a path, which checkout holds it, what is
//!   protected there (the manifests, the evidence HEAD holds, the journal and its seal), and the file tools (Write,
//!   Edit, MultiEdit, NotebookEdit). JavaScript lines 58 to 282 and 286 to 357.
//! - [`shell`] (`l3-record-guard-shell`): the lexer, variable expansion, operands and the judging of one shell command
//!   line by line (`judgeShell`, `command`, `inPlace`, `dest`, `findCmd`). JavaScript lines 359 to 800.
//! - [`calls`] (`l3-record-guard-calls`): git, PowerShell, inline code (node, python, perl, ruby, .NET) and
//!   AskUserQuestion, and [`entry`] itself. JavaScript lines 801 to 1095.
//!
//! Oracle: `node crates/hooks/oracle/run.mjs record-guard` (the hooks' `selftest.mjs`, whose cases are the record
//! guard's, run against this program) and the recorded payloads of FM-01.hooks.

pub mod calls;
pub mod protect;
pub mod shell;

use crate::shared::context::Context;
use crate::shared::input::{self, Input};
use crate::shared::js;
use crate::shared::log::{self, Record};
use crate::shared::outcome::Outcome;
use serde_json::Value;
use shell::Dialect;
use std::path::PathBuf;

/// A refusal: the path or text it is about (cut to 200 UTF-16 units) and the one line printed on standard error with
/// exit 2 (the JavaScript's `Refusal` and `deny`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Refusal {
    /// The path or command text the refusal is about.
    pub what: String,
    /// The line on standard error.
    pub why: String,
}

/// What one tool call carries across the families: the JavaScript's per-call globals.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Call {
    /// The tool's name (`Bash`, `PowerShell`, `Write`, ...).
    pub tool: String,
    /// The call's working folder.
    pub cwd: PathBuf,
    /// The JavaScript's `namesJournal`: the command names the journal, so a write it cannot place is refused.
    pub names_journal: bool,
}

/// The hook's work for one call: reads its input, decides by the families above, logs a refusal to
/// `record-guard.jsonl` and gives the outcome `main` ends with.
#[must_use]
pub fn entry(ctx: &Context) -> Outcome {
    run(ctx, &input::read_stdin(), js::now_ms())
}

/// [`entry`] on a given input at a given time.
fn run(ctx: &Context, input: &Input, now: u64) -> Outcome {
    let logs = ctx.logs();
    let j = match input {
        Input::Json(v) => v,
        Input::Unreadable => {
            log::append(
                &logs,
                LOG,
                &Record::new()
                    .int("t", now)
                    .str("decision", "allow")
                    .str("note", "hook input unreadable"),
            );
            return Outcome::Pass;
        }
    };
    if j.is_null() {
        return Outcome::Fail(
            "record guard: TypeError: Cannot read properties of null (reading 'hook_event_name')"
                .to_owned(),
        );
    }
    if j.get("hook_event_name").and_then(Value::as_str) != Some("PreToolUse") {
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
    let cwd = match j.get("cwd").and_then(Value::as_str) {
        Some(c) if !c.is_empty() => PathBuf::from(c),
        _ => ctx.clone.clone(),
    };
    let dialect = if tool == "PowerShell" {
        Dialect::Ps
    } else {
        Dialect::Sh
    };
    let mut call = Call {
        tool,
        cwd,
        names_journal: false,
    };
    let Some(refusal) = calls::judge(&mut call, ti, dialect) else {
        return Outcome::Pass;
    };
    let mut rec = Record::new().int("t", now);
    rec = match j.get("session_id").and_then(Value::as_str) {
        Some(s) => rec.cut("session", s, 8),
        None => rec.null("session"),
    };
    rec = rec.str("tool", &call.tool);
    rec = if call.tool == "AskUserQuestion" {
        rec.cut("question", &calls::bad_question(ti).unwrap_or_default(), 80)
    } else {
        rec.str("path", &refusal.what)
    };
    log::append(
        &logs,
        LOG,
        &rec.str("decision", "deny").str("why", &refusal.why),
    );
    Outcome::Refuse(refusal.why)
}

/// The hook's log in the logs folder.
const LOG: &str = "record-guard.jsonl";
