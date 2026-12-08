//! The hooks' own logs: one line to a hook call (port of `hookLine` and `readHookLogs` of the conversion).

use crate::cache::{self, Cache};
use crate::error::Diag;
use crate::js::{self, display_or_empty, get, truthy};
use crate::lines::read_jsonl;
use crate::model::HookLine;
use serde_json::Value;
use std::path::Path;

/// One log line to a hook call; `None` for a line that is not one (no session, or a test marker).
#[must_use]
pub fn hook_line(name: &str, line: &Value) -> Option<HookLine> {
    let source = [get(line, "session"), get(line, "sess")]
        .into_iter()
        .find(|v| truthy(*v))
        .flatten();
    let sid = js::slice16(&display_or_empty(source), 8);
    let decision = get(line, "decision");
    let d = if decision.is_some() {
        decision
    } else {
        get(line, "ev")
    };
    if sid.is_empty() {
        return None;
    }
    if name == "window-ceiling" && truthy(get(line, "ev")) && decision.is_none() {
        return None;
    }
    let word = js::text(d).unwrap_or("");
    let result = if matches!(word, "deny" | "refuse" | "refused" | "block" | "blocked") {
        "refused"
    } else if matches!(word, "error" | "fail" | "failed" | "crash") || truthy(get(line, "error")) {
        "failed"
    } else {
        "passed"
    };
    Some(HookLine {
        ms: 0.0,
        part: format!("hook:{name}"),
        session: sid,
        result: result.to_string(),
    })
}

/// Every hook call of the `*.jsonl` logs of a folder, file by file; a line with no time is left out.
pub fn read_hook_logs(dir: &Path, diag: &mut Diag) -> Vec<HookLine> {
    read_hook_logs_with(dir, None, diag)
}

/// [`read_hook_logs`]; with the cache, each log's lines added since the cache's last read of it are the only ones
/// parsed (`cache.rs`), and the result is the same.
pub fn read_hook_logs_with(
    dir: &Path,
    mut cache: Option<&mut Cache>,
    diag: &mut Diag,
) -> Vec<HookLine> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(Result::ok)
                .filter_map(|e| e.file_name().into_string().ok())
                .filter(|n| n.ends_with(".jsonl"))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    let mut out = Vec::new();
    for f in &names {
        let name = f.strip_suffix(".jsonl").unwrap_or(f);
        let path = dir.join(f);
        let objects = match cache.as_deref_mut() {
            Some(c) => cache::log_objects(c, &path, diag),
            None => read_jsonl(&path, diag),
        };
        for o in objects {
            let ms = js::num(get(&o, "t"));
            if let Some(h) = hook_line(name, &o)
                && js::num_truthy(ms)
            {
                out.push(HookLine { ms, ..h });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_deny_is_refused() {
        let h = hook_line(
            "tier-hook",
            &json!({"session": "abcdefghij", "decision": "deny"}),
        );
        assert!(h.is_some_and(|h| h.result == "refused"
            && h.session == "abcdefgh"
            && h.part == "hook:tier-hook"));
    }

    #[test]
    fn a_line_without_a_session_is_not_a_call() {
        assert!(hook_line("tier-hook", &json!({"decision": "deny"})).is_none());
    }

    #[test]
    fn the_window_markers_are_left_out() {
        assert!(hook_line("window-ceiling", &json!({"session": "s", "ev": "test-on"})).is_none());
        assert!(
            hook_line(
                "window-ceiling",
                &json!({"session": "s", "ev": "test-on", "decision": "ok"})
            )
            .is_some()
        );
    }

    #[test]
    fn an_error_field_fails_the_call() {
        let h = hook_line("x", &json!({"session": "s", "error": "boom"}));
        assert!(h.is_some_and(|h| h.result == "failed"));
    }

    #[test]
    fn a_missing_log_folder_yields_none() {
        let mut d = Diag::default();
        assert!(read_hook_logs(Path::new("no-such-folder"), &mut d).is_empty());
    }
}
