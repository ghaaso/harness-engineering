//! The migration gate's requirement files, callers, owner records, path classes and the start and file decisions
//! (unit `l3-migration-gate-rules`): `planSteps`, `contextBlock`, `isMigrationText`, `callerOf`, `ownerRecord`,
//! `classify`, `startDecision` and `fileDecision` of the JavaScript.

use super::{Class, Decision};
use serde_json::Value;
use std::path::Path;

/// A migration caller: the session or helper, its kind of job and whether its first prompt is migration work.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Caller {
    /// The key its state file is kept under (`caller-<key>.json`).
    pub key: String,
    /// The kind of job its first prompt starts with (`build`, `run`, ...), lower case; empty when none.
    pub kind: String,
    /// Its first prompt names the migration.
    pub migration: bool,
}

/// The JavaScript's `planSteps(text)`: the step ids of PLAN.md's tables, in order.
#[must_use]
pub fn plan_steps(_text: &str) -> Vec<String> {
    Vec::new()
}

/// The JavaScript's `contextBlock()`: the context given to a migration caller (floors, refused commands).
#[must_use]
pub fn context_block(_root: &Path) -> String {
    String::new()
}

/// The JavaScript's `callerOf(j)`: the caller of the call with this input, if it is a migration caller.
#[must_use]
pub fn caller_of(_input: &Value) -> Option<Caller> {
    None
}

/// The JavaScript's `ownerRecord(texts, re)`: the owner record id the texts name, if any.
#[must_use]
pub fn owner_record(_texts: &[String]) -> Option<String> {
    None
}

/// The JavaScript's `classify(abs)`: the class of an absolute path.
#[must_use]
pub fn classify(_abs: &str) -> Class {
    Class::Free
}

/// The JavaScript's `startDecision(ti, isSession, cwd)`: the decision on a helper start or a child session.
#[must_use]
pub fn start_decision(_tool_input: &Value, _is_session: bool, _cwd: &Path) -> Decision {
    Decision::Allow
}

/// The JavaScript's `fileDecision(tool, ti, cwd, caller)`: the decision on Write, Edit, MultiEdit or NotebookEdit.
#[must_use]
pub fn file_decision(
    _tool: &str,
    _tool_input: &Value,
    _cwd: &Path,
    _caller: Option<&Caller>,
) -> Decision {
    Decision::Allow
}
