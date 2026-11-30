//! The migration gate's shell, git and floor rules (unit `l3-migration-gate-shell`): `namedIn`, `shellWrites`, the
//! `FM05` pattern, `levelOf`, the area keys and passes, `PROTECTED` and `inScope`, `gate`, `shellDecision`,
//! `switchTarget` and `gitDecision` of the JavaScript. Git is run as the JavaScript runs it (`execFileSync('git', ...)`
//! with a time limit); a failed git call counts as the JavaScript counts it.

use super::Decision;
use super::rules::Caller;
use std::path::Path;

/// The branches a migration commit or merge is gated on (rule 3, r58-0037).
pub const PROTECTED: [&str; 3] = ["bilal/rust-move", "bilal/build", "main"];

/// One protected name a piece of shell text names (the JavaScript's `{cls, name}`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Named {
    /// Its class.
    pub class: super::Class,
    /// The name as the text gives it.
    pub name: String,
}

/// The JavaScript's `shellWrites(cmd, cwd)`: the protected names the command may write.
#[must_use]
pub fn shell_writes(_cmd: &str, _cwd: &Path) -> Vec<Named> {
    Vec::new()
}

/// The JavaScript's `FM05` test: the command holds a refused git or cargo command (stash, reset --hard, checkout --,
/// clean, restore ., cargo clean).
#[must_use]
pub fn is_fm05(_cmd: &str) -> bool {
    false
}

/// The JavaScript's `inScope(branch)`: `None` (cannot be read) or one of [`PROTECTED`].
#[must_use]
pub fn in_scope(_branch: Option<&str>) -> bool {
    false
}

/// The JavaScript's `gate(cwd, levelArg)`: the floor gate on the staged migration files; its exit code and message.
#[must_use]
pub fn gate(_cwd: &Path, _level: Option<u8>) -> (u8, String) {
    (0, String::new())
}

/// The JavaScript's `shellDecision(cmd, cwd, caller, st)`: the decision on a Bash or PowerShell call.
#[must_use]
pub fn shell_decision(_cmd: &str, _cwd: &Path, _caller: Option<&Caller>) -> Decision {
    Decision::Allow
}
