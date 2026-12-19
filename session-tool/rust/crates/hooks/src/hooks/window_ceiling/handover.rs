//! What passes above the hard line: the calls that serve the hand-over (its files, git, the journal, the clock, a
//! successor, a hand-back), and which session a state file names as coordinating.

use super::jsx;
use super::shell::{boundary, ci_at, command_ok, has_stop_word, is_terminator, skip_space};
use crate::shared::context::Kit;
use crate::shared::js;
use crate::shared::paths;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// Where the hook stands: the root (the clone, or the project in kit mode), the process's folder, kit mode.
#[derive(Debug)]
pub struct Where<'a> {
    /// The clone, or the project in kit mode.
    pub root: &'a Path,
    /// The process's current folder.
    pub cwd: &'a Path,
    /// Kit mode's folders.
    pub kit: Option<&'a Kit>,
}

/// `resolve(cwd || root, x)` or `resolve(x)` on the path text `p`, with forward slashes; `/c/...` read as `c:/...`
/// when `drive` is set.
///
/// # Errors
/// A `cwd` that is not a string where it is needed (JavaScript's `resolve` throws there).
fn abs_of(p: &str, j: &Value, w: &Where<'_>, drive: bool) -> Result<String, String> {
    let mut x = js::trim(p).replace('\\', "/");
    let b = x.as_bytes();
    if drive
        && b.first() == Some(&b'/')
        && b.get(1).is_some_and(u8::is_ascii_alphabetic)
        && b.get(2) == Some(&b'/')
    {
        let letter = b.get(1).copied().map(char::from).unwrap_or_default();
        x = format!("{letter}:/{}", x.get(3..).unwrap_or_default());
    }
    let b = x.as_bytes();
    let absolute = (b.first().is_some_and(u8::is_ascii_alphabetic)
        && b.get(1) == Some(&b':')
        && b.get(2) == Some(&b'/'))
        || x.starts_with('/');
    let out = if absolute {
        paths::resolve(w.cwd, &[&x])
    } else {
        let base = match j.get("cwd").filter(|v| js::truthy(v)) {
            None => w.root.to_string_lossy().into_owned(),
            Some(Value::String(s)) => s.clone(),
            Some(_) => {
                return Err(
                    "The \"paths[0]\" argument must be of type string (cwd is not a string)"
                        .to_owned(),
                );
            }
        };
        paths::resolve(w.cwd, &[&base, &x])
    };
    Ok(paths::slashes(&out))
}

/// `norm`: [`abs_of`] in lower case (`/c/` always read as a drive outside kit mode, only on Windows in it).
fn norm(p: &str, j: &Value, w: &Where<'_>) -> Result<String, String> {
    let drive = w.kit.is_none() || cfg!(windows);
    abs_of(p, j, w, drive).map(|x| x.to_lowercase())
}

/// A non-empty rest after a prefix whose first character is not a line terminator (`.+`).
fn some_line(rest: &str) -> bool {
    rest.chars().next().is_some_and(|c| !is_terminator(c))
}

/// `[^/]+\.md$` for the rest of a path.
fn brief_name(rest: &str) -> bool {
    !rest.contains('/') && rest.len() > 3 && rest.ends_with(".md")
}

/// Kit mode: a hand-over file of the project, by its path relative to it (real paths compared).
fn kit_handover(p: &str, j: &Value, w: &Where<'_>, kit: &Kit) -> Result<bool, String> {
    let abs = abs_of(p, j, w, cfg!(windows))?;
    let Some(rel) = paths::under(Path::new(&abs), &kit.project) else {
        return Ok(false);
    };
    let r = rel.to_lowercase();
    Ok(r.strip_prefix(".harness/").is_some_and(|rest| {
        (!rest.contains('/') && rest.ends_with("state.md"))
            || rest.strip_prefix("briefs/").is_some_and(brief_name)
            || rest.strip_prefix("units/").is_some_and(some_line)
    }))
}

/// `/\/appdata\/local\/claude-data\/[^/]+\/side-session-notes\/./`.
fn side_notes(x: &str) -> bool {
    const PRE: &str = "/appdata/local/claude-data/";
    x.char_indices().any(|(i, _)| {
        x.get(i..)
            .and_then(|s| s.strip_prefix(PRE))
            .is_some_and(|rest| {
                rest.find('/').filter(|k| *k > 0).is_some_and(|k| {
                    rest.get(k..)
                        .and_then(|s| s.strip_prefix("/side-session-notes/"))
                        .is_some_and(some_line)
                })
            })
    })
}

/// A hand-over file: a state file, a brief or a unit's result, the session's scratchpad, its side notes.
fn handover_path(p: Option<&Value>, j: &Value, w: &Where<'_>) -> Result<bool, String> {
    let Some(p) = p.filter(|v| js::truthy(v)) else {
        return Ok(false);
    };
    let p = js::to_string(p);
    if let Some(kit) = w.kit
        && kit_handover(&p, j, w, kit)?
    {
        return Ok(true);
    }
    let x = norm(&p, j, w)?;
    let r = format!("{}/", paths::slashes(w.root).to_lowercase());
    if let Some(sd) = j.get("scratchpad_dir").filter(|v| js::truthy(v)) {
        let sd = format!("{}/", norm(&js::to_string(sd), j, w)?.trim_end_matches('/'));
        if x.starts_with(&sd) {
            return Ok(true); // the session's own scratchpad (a commit message file)
        }
    }
    if side_notes(&x) {
        return Ok(true);
    }
    let Some(rel) = x.strip_prefix(&r) else {
        return Ok(false);
    };
    Ok(rel
        .strip_prefix("research-tree/build/")
        .is_some_and(|rest| {
            rest.strip_suffix("state.md").is_some_and(|pre| {
                pre.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            }) || rest.strip_prefix("briefs/").is_some_and(brief_name)
                || rest.strip_prefix("units/").is_some_and(some_line)
        }))
}

/// Why a call serves the hand-over, or `None` when it does not.
///
/// # Errors
/// Where the JavaScript throws (a `cwd` that is not a string, where a relative path needs it).
pub fn handover_call(j: &Value, w: &Where<'_>) -> Result<Option<&'static str>, String> {
    let tool = j
        .get("tool_name")
        .filter(|v| js::truthy(v))
        .map(js::to_string)
        .unwrap_or_default();
    let empty = Value::Object(Map::new());
    let ti = j
        .get("tool_input")
        .filter(|v| v.is_object() || v.is_array())
        .unwrap_or(&empty);
    let named = |names: &[&str]| {
        names
            .iter()
            .any(|n| tool == *n || tool.strip_suffix(n).is_some_and(|h| h.ends_with("__")))
    };
    let file = |key: &str, why: &'static str| -> Result<Option<&'static str>, String> {
        Ok(handover_path(ti.get(key), j, w)?.then_some(why))
    };
    match tool.as_str() {
        "Write" | "Edit" | "MultiEdit" => return file("file_path", "hand-over file"),
        "NotebookEdit" => return file("notebook_path", "hand-over file"),
        "Read" => return file("file_path", "read of a hand-over file"),
        "Bash" | "PowerShell" => {
            return Ok(command_ok(ti.get("command")).then_some("git, journal, clock"));
        }
        _ => {}
    }
    if named(&["start_session", "hand_off_to_session"]) {
        return Ok(Some("successor"));
    }
    if named(&["wrap_up", "update_plan"]) {
        return Ok(Some("closing box"));
    }
    Ok(match tool.as_str() {
        "SubagentHandback" => Some("helper hand-back"),
        "TaskStop" => Some("ending a helper"),
        "ToolSearch" => Some("loading a hand-over tool"),
        "AskUserQuestion" => Some("question to the owner"),
        "SendMessage" => {
            let text = match ti.get("message") {
                Some(Value::String(s)) => s.clone(),
                m => jsx::stringify(
                    m.filter(|v| js::truthy(v))
                        .or_else(|| ti.get("content").filter(|v| js::truthy(v)))
                        .unwrap_or(&Value::String(String::new())),
                ),
            };
            has_stop_word(&text).then_some("telling a helper to stop")
        }
        _ => None,
    })
}

/// A line that names the session (its first 8 characters `s8`) as `session <id>` and, before any other `kind`,
/// `kind orchestrate`: `\bsession\s+<s8>[0-9a-f-]*\b(?:(?!\bkind\b).)*\bkind\s+orchestrate`, case-insensitive.
fn names_coordinator(line: &str, s8: &str) -> bool {
    let c: Vec<char> = line.chars().collect();
    let kind_word =
        |k: usize| boundary(&c, k) && ci_at(&c, k, "kind") && boundary(&c, k.saturating_add(4));
    // From r: up to the first `\bkind\b` (no line terminator on the way), and there `kind\s+orchestrate`.
    let rest = |r: usize| {
        let mut k = r;
        loop {
            if kind_word(k) {
                break;
            }
            match c.get(k) {
                Some(ch) if !is_terminator(*ch) => k = k.saturating_add(1),
                _ => return false,
            }
        }
        let a = k.saturating_add(4);
        let q = skip_space(&c, a);
        q > a && ci_at(&c, q, "orchestrate")
    };
    (0..c.len()).any(|p| {
        if !boundary(&c, p) || !ci_at(&c, p, "session") {
            return false;
        }
        let a = p.saturating_add(7);
        let q = skip_space(&c, a);
        if q == a || !ci_at(&c, q, s8) {
            return false;
        }
        let r0 = q.saturating_add(8);
        let mut rmax = r0;
        while c
            .get(rmax)
            .is_some_and(|ch| ch.is_ascii_hexdigit() || *ch == '-')
        {
            rmax = rmax.saturating_add(1);
        }
        (r0..=rmax).any(|r| boundary(&c, r) && rest(r))
    })
}

/// The name of the file in `build` that names the session as coordinating, or `None`. Outside kit mode every
/// `.md` file directly in it is read; in kit mode only the `*state.md` files (any case).
#[must_use]
pub fn is_coordinator(session_id: Option<&Value>, build: &Path, kit: bool) -> Option<String> {
    let sid = session_id
        .filter(|v| js::truthy(v))
        .map(js::to_string)
        .unwrap_or_default();
    let head: Vec<char> = sid.chars().take(8).collect();
    if head.len() != 8 || !head.iter().all(char::is_ascii_hexdigit) {
        return None;
    }
    let s8: String = head.iter().map(char::to_ascii_lowercase).collect();
    let mut names: Vec<String> = std::fs::read_dir(build)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        .filter(|n| {
            if kit {
                n.len() >= 8
                    && n.get(n.len().saturating_sub(8)..)
                        .is_some_and(|t| t.eq_ignore_ascii_case("state.md"))
            } else {
                n.ends_with(".md")
            }
        })
        .collect();
    if !cfg!(windows) {
        names.sort(); // Node lists a folder sorted by bytes off Windows
    }
    for n in names {
        let Ok(bytes) = std::fs::read(build.join(&n)) else {
            continue;
        };
        let t = String::from_utf8_lossy(&bytes);
        if !t.to_lowercase().contains(&s8) {
            continue;
        }
        let pieces: Vec<&str> = t.split('\n').collect();
        let last = pieces.len().saturating_sub(1);
        for (i, l) in pieces.iter().enumerate() {
            let l = if i < last {
                l.strip_suffix('\r').unwrap_or(l)
            } else {
                l
            };
            if names_coordinator(l, &s8) {
                return Some(n);
            }
        }
    }
    None
}

/// The root as a path buffer (for callers that hold text).
#[must_use]
pub fn root_of(kit: Option<&Kit>, clone: &Path) -> PathBuf {
    kit.map_or_else(|| clone.to_path_buf(), |k| k.project.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_coordinator_line_is_found_and_a_later_kind_is_not() {
        assert!(names_coordinator(
            "Session 11111111 (test), Opus, kind orchestrate. Brief: x.",
            "11111111"
        ));
        assert!(names_coordinator(
            "Root session 44444444-2222-3333-4444-555555555555 (Opus, kind orchestrate)",
            "44444444"
        ));
        assert!(!names_coordinator(
            "Session 22222222 (test), Opus, kind build-invariant; started by session 11111111, kind orchestrate.",
            "22222222"
        ));
        assert!(!names_coordinator(
            "Session 11111111  kind orchestrate",
            "11111111"
        ));
    }

    #[test]
    fn a_stop_word_in_a_message_ends_a_helper() {
        let j = serde_json::json!({"tool_name": "SendMessage", "tool_input": {"message": "Please wrap up now"}});
        let w = Where {
            root: Path::new("/r"),
            cwd: Path::new("/r"),
            kit: None,
        };
        assert_eq!(handover_call(&j, &w), Ok(Some("telling a helper to stop")));
    }
}
