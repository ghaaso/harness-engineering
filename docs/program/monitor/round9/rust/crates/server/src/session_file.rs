//! `GET /session-file?session=<id>&path=<p>` (tt2-0002, r58-1011): the text of a file a session read or wrote by a tool
//! call, wherever it lies, so the page can show it beside the picture. The page cannot name a free path: the path must
//! be one of that session's `read` or `wrote` entries in the data this server already serves, made by a tool call (a
//! path only shell text named is not served), and its real path must still be the listed one once links are resolved.
//! Read only: the file is opened for reading, never run or opened in another program. Refused as well: secret-like
//! names, a cloud placeholder (reading it would download it), a folder, a file that is not text. At most
//! [`MAX_BYTES`] bytes are sent; the answer says how many, and the file's time of change (it is the file as it is now).

use crate::js;
use serde_json::{Value, json};
use std::io::Read;
use std::path::Path;

/// Bytes of a file sent at most.
pub const MAX_BYTES: u64 = 300_000;
/// How many first bytes are looked at for a NUL (a file that has one is not text).
const PROBE: usize = 8000;
/// The tool name of an entry that shell text named (a redirection): not a tool call that read or wrote the path.
const SHELL: &str = "shell";
/// Folders whose files hold keys or sign-ins.
const SECRET_DIRS: [&str; 7] = [
    ".git", ".ssh", ".gnupg", ".aws", ".azure", ".kube", ".docker",
];
/// File names that hold keys or sign-ins, whole.
const SECRET_NAMES: [&str; 4] = [".npmrc", ".netrc", ".pgpass", ".git-credentials"];
/// Endings of file names that hold keys.
const SECRET_ENDS: [&str; 6] = [".pem", ".key", ".p12", ".pfx", ".kdbx", ".keystore"];
/// Words in a file name that say it holds a secret.
const SECRET_WORDS: [&str; 4] = ["secret", "token", "password", "credential"];
/// Windows file attributes of a file whose content is not on this disk (offline, recall on open, recall on access).
#[cfg(windows)]
const NOT_LOCAL: u32 = 0x1000 | 0x0004_0000 | 0x0040_0000;

fn refuse(status: u16, reason: &str) -> (u16, String) {
    (status, json!({ "ok": false, "reason": reason }).to_string())
}

/// The answer to one request: the HTTP status and the JSON body. `data` is the data the server serves (`None` before
/// the first read).
#[must_use]
pub fn serve(data: Option<&str>, query: &str) -> (u16, String) {
    let Some(data) = data else {
        return refuse(503, "the data is not read yet");
    };
    let session = js::query_get(query, "session").unwrap_or_default();
    let raw = js::query_get(query, "path").unwrap_or_default();
    if session.is_empty() || raw.is_empty() || raw.contains(['\0', '\r', '\n']) {
        return refuse(400, "no usable session or path");
    }
    let Ok(d) = serde_json::from_str::<Value>(data) else {
        return refuse(503, "the data could not be read");
    };
    let Some(s) = d.get("sessions").and_then(Value::as_array).and_then(|a| {
        a.iter()
            .find(|s| s.get("id").and_then(Value::as_str) == Some(&session))
    }) else {
        return refuse(404, "there is no such session in the data");
    };
    if !listed(s, &raw) {
        return refuse(
            403,
            "the session did not read or write this path by a tool call",
        );
    }
    if secret_like(&raw) {
        return refuse(403, "its name says it may hold a key or a sign-in");
    }
    read_listed(&raw)
}

/// The path is one of the session's `read` or `wrote` entries, made by a tool call.
fn listed(s: &Value, raw: &str) -> bool {
    ["wrote", "read"].iter().any(|k| {
        s.get(*k).and_then(Value::as_array).is_some_and(|a| {
            a.iter().any(|e| {
                e.get("path").and_then(Value::as_str) == Some(raw)
                    && e.get("tool").and_then(Value::as_str) != Some(SHELL)
            })
        })
    })
}

/// A name that says the file may hold a key or a sign-in, or a folder of such files.
fn secret_like(raw: &str) -> bool {
    let l = raw.replace('\\', "/").to_lowercase();
    if l.contains("appdata/roaming") {
        return true;
    }
    let segs: Vec<&str> = l.split('/').filter(|x| !x.is_empty()).collect();
    if segs.iter().any(|x| SECRET_DIRS.contains(x)) {
        return true;
    }
    let name = segs.last().copied().unwrap_or_default();
    name.starts_with(".env")
        || name.starts_with("id_")
        || SECRET_NAMES.contains(&name)
        || SECRET_ENDS.iter().any(|e| name.ends_with(e))
        || SECRET_WORDS.iter().any(|w| name.contains(w))
}

/// A path as text for comparing: slashes one way, no verbatim prefix, no trailing slash; without case on Windows.
fn same_form(s: &str) -> String {
    let s = s
        .strip_prefix(r"\\?\UNC\")
        .map(|r| format!(r"\\{r}"))
        .unwrap_or_else(|| s.strip_prefix(r"\\?\").unwrap_or(s).to_owned());
    let s = s.replace('\\', "/");
    let s = s.trim_end_matches('/');
    if cfg!(windows) {
        s.to_lowercase()
    } else {
        s.to_owned()
    }
}

/// True when the file's content is not on this disk, so reading it would start a download.
#[cfg(windows)]
fn not_local(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes() & NOT_LOCAL != 0
}

#[cfg(not(windows))]
const fn not_local(_meta: &std::fs::Metadata) -> bool {
    false
}

/// The listed file's text, after its checks on disk.
fn read_listed(raw: &str) -> (u16, String) {
    let p = Path::new(raw);
    if !p.is_absolute() {
        return refuse(
            403,
            "the path is not absolute, so where it lies is not known",
        );
    }
    let Ok(lmeta) = std::fs::symlink_metadata(p) else {
        return refuse(404, "there is no such file now");
    };
    if not_local(&lmeta) {
        return refuse(
            403,
            "its content is not on this disk; reading it would download it",
        );
    }
    let Ok(real) = std::fs::canonicalize(p) else {
        return refuse(404, "there is no such file now");
    };
    if same_form(&real.to_string_lossy()) != same_form(raw) {
        return refuse(
            403,
            "its real path is not the listed one (a link or another spelling)",
        );
    }
    let Ok(meta) = std::fs::metadata(&real) else {
        return refuse(404, "there is no such file now");
    };
    if !meta.is_file() {
        return refuse(403, "it is not a file");
    }
    if not_local(&meta) {
        return refuse(
            403,
            "its content is not on this disk; reading it would download it",
        );
    }
    let size = meta.len();
    let shown = size.min(MAX_BYTES);
    let mut buf: Vec<u8> = Vec::new();
    if std::fs::File::open(&real)
        .and_then(|f| f.take(shown).read_to_end(&mut buf))
        .is_err()
    {
        return refuse(500, "it could not be read");
    }
    if buf.iter().take(PROBE).any(|&b| b == 0) {
        return refuse(200, "it is not a text file");
    }
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .and_then(|d| u64::try_from(d.as_millis()).ok())
        .map_or(Value::Null, |ms| json!(js::count_to_number(ms)));
    let body = json!({
        "ok": true,
        "path": raw,
        "size": js::count_to_number(size),
        "shown": js::count_to_number(u64::try_from(buf.len()).unwrap_or(shown)),
        "mtime": mtime,
        "known": "recorded: the session's tool call named this path; the text is the file as it is now",
        "text": String::from_utf8_lossy(&buf),
    });
    (200, body.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_like_names_are_known_by_name() {
        for p in [
            r"C:\u\.ssh\config",
            r"C:\p\.env.local",
            "/h/id_ed25519",
            r"C:\p\server.pem",
            r"C:\Users\x\AppData\Roaming\app\a.json",
            "/p/my-token.txt",
            "/p/.git/config",
        ] {
            assert!(secret_like(p), "{p}");
        }
        for p in [r"C:\proj\out\plan.md", "/p/notes/keys-of-the-map.md"] {
            assert!(!secret_like(p), "{p}");
        }
    }

    #[test]
    fn the_verbatim_prefix_and_slashes_do_not_change_a_path() {
        assert_eq!(same_form(r"\\?\C:\a\b.md"), same_form("C:/a/b.md"));
        assert_ne!(same_form(r"C:\a\b.md"), same_form(r"C:\a\c.md"));
    }
}
