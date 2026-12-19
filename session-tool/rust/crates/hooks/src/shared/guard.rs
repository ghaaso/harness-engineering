//! The one place that asks the file system for a real path (FAILURE-MODES.md FM-22: `canonicalize` lives here only).
//! Node gives real paths without the `\\?\` prefix; [`real_of`] and [`real_path`] strip it at this boundary.

use crate::shared::paths::{cwd, resolve};
use std::path::{Path, PathBuf};

/// Node's `realpathSync.native(p)`: the real path of an existing `path`, without the verbatim prefix; the error when it
/// does not exist or cannot be read.
///
/// # Errors
/// The file system's error for `path`.
pub fn real_path(path: &Path) -> std::io::Result<PathBuf> {
    std::fs::canonicalize(path).map(plain_form)
}

/// Windows gives real paths as `\\?\C:\...` or `\\?\UNC\server\...`; Node's `realpathSync.native` gives them
/// without that prefix.
fn plain_form(path: PathBuf) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    if let Some(rest) = text.strip_prefix(r"\\?\") {
        return PathBuf::from(rest);
    }
    path
}

/// kit-mode's `realOf`: the real path of `path` (links followed, the true case of each name on Windows), or, when it
/// does not exist yet, the real path of its deepest existing folder joined with the rest. A relative path is taken
/// from [`cwd`].
#[must_use]
pub fn real_of(path: &Path) -> PathBuf {
    let start = resolve(&cwd(), &[&path.to_string_lossy()]);
    let mut cur = start.clone();
    let mut rest: Vec<std::ffi::OsString> = Vec::new();
    for _ in 0..256 {
        if let Ok(real) = std::fs::canonicalize(&cur) {
            let mut out = plain_form(real);
            for name in rest.iter().rev() {
                out.push(name);
            }
            return out;
        }
        let (Some(up), Some(name)) = (cur.parent(), cur.file_name()) else {
            return start;
        };
        rest.push(name.to_os_string());
        cur = up.to_path_buf();
    }
    start
}
