//! The hooks' own logs: one line to a hook call (port of `hookLine` and `readHookLogs` of the conversion).

use crate::cache::{self, Cache};
use crate::error::Diag;
use crate::js::{self, display_or_empty, get, truthy};
use crate::model::HookLine;
use serde_json::Value;
use std::path::Path;

/// What one line of the log of hook `name` says of a call: the session's first 8 characters and `passed`, `refused`
/// or `failed`; `None` for a line that is not a call (no session, or a window-ceiling test marker). This is the one
/// rule for "failed": the page's data ([`hook_line`]), the server's `/fail` answer and its live stream all call it.
#[must_use]
pub fn call_of(name: &str, line: &Value) -> Option<(String, &'static str)> {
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
    // the word as JavaScript's `String(d)` gives it, as today's `hookLine` tests it: `["deny"]` is `deny`
    let word = js::display(d);
    let word = word.as_str();
    let result = if matches!(word, "deny" | "refuse" | "refused" | "block" | "blocked") {
        "refused"
    } else if matches!(word, "error" | "fail" | "failed" | "crash") || truthy(get(line, "error")) {
        "failed"
    } else {
        "passed"
    };
    Some((sid, result))
}

/// One log line to a hook call ([`call_of`]); `None` for a line that is not one (no session, or a test marker). Its part
/// is the hook's id as the settings name it (`settings_hooks::part_of` the log's file name), so a log and a hook set up
/// in settings are one part whatever the script's type.
#[must_use]
pub fn hook_line(name: &str, line: &Value) -> Option<HookLine> {
    let (sid, result) = call_of(name, line)?;
    Some(HookLine {
        ms: 0.0,
        part: crate::settings_hooks::part_of(name),
        session: sid,
        result: result.to_string(),
        log: name.to_string(),
        off: 0,
        words: crate::refusals::log_words(line),
        tu: js::text(get(line, "tu")).unwrap_or("").to_string(),
        what: js::text(get(line, "desc")).unwrap_or("").to_string(),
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
            None => read_log(&path, diag),
        };
        for (off, o) in objects {
            let ms = js::num(get(&o, "t"));
            if let Some(h) = hook_line(name, &o)
                && js::num_truthy(ms)
            {
                out.push(HookLine { ms, off, ..h });
            }
        }
    }
    out
}

/// One line of a hook log: the byte offset of its start in the file, and its object.
pub type LogLine = (u64, Value);

/// The objects of a hook log, each with the byte offset of its line, read as `lines::read_jsonl` reads them. A missing
/// file yields none; a file that cannot be read is noted.
fn read_log(path: &Path, diag: &mut Diag) -> Vec<LogLine> {
    match std::fs::read(path) {
        Ok(bytes) => log_lines(&bytes, 0, 1, path, diag),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => {
            diag.note(format!("{}: not read: {e}", path.display()));
            Vec::new()
        }
    }
}

/// The objects of a part of a hook log that starts at byte `at` of the file with line `first` (from 1), each with the
/// byte offset of its line's start in the file: the same objects `lines::parse_lines` gives for the same text (a
/// byte-order mark at the file's start stripped, a carriage return at a line's end stripped, bytes that are not UTF-8
/// replaced, a bad line skipped and counted with its file and line). The offset is the one the server's tail gives the
/// same line, so a line is known by (log, offset) in the page's data and in the stream alike.
pub fn log_lines(
    bytes: &[u8],
    at: u64,
    first: usize,
    path: &Path,
    diag: &mut Diag,
) -> Vec<LogLine> {
    log_lines_numbered(bytes, at, first, path, diag)
        .into_iter()
        .map(|(off, _, v)| (off, v))
        .collect()
}

/// The key under which a hook log's object carries its line's number in the file (from 1), where the snapshot's read of
/// the logs sets it ([`with_line`]): the place a fact read from the line rests on.
pub(crate) const LINE_KEY: &str = "_n";

/// `o` with its line's number set under [`LINE_KEY`].
pub(crate) fn with_line(mut o: Value, line: u64) -> Value {
    if let Some(m) = o.as_object_mut() {
        m.insert(LINE_KEY.to_string(), Value::from(line));
    }
    o
}

/// The objects of a hook log with the number of each one's line, read as [`log_lines`] reads them, whole (no cache).
pub(crate) fn read_numbered(path: &Path, diag: &mut Diag) -> Vec<Value> {
    match std::fs::read(path) {
        Ok(bytes) => log_lines_numbered(&bytes, 0, 1, path, diag)
            .into_iter()
            .map(|(_, line, v)| with_line(v, line))
            .collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => {
            diag.note(format!("{}: not read: {e}", path.display()));
            Vec::new()
        }
    }
}

/// [`log_lines`], each object with the number of its line (from `first`) as well as its offset.
pub(crate) fn log_lines_numbered(
    bytes: &[u8],
    at: u64,
    first: usize,
    path: &Path,
    diag: &mut Diag,
) -> Vec<(u64, u64, Value)> {
    let mut out = Vec::new();
    let mut next = at;
    for (n, raw) in bytes.split(|b| *b == b'\n').enumerate() {
        let off = next;
        let len = u64::try_from(raw.len()).unwrap_or(u64::MAX);
        next = next.saturating_add(len).saturating_add(1);
        let raw = if off == 0 {
            raw.strip_prefix(BYTE_ORDER_MARK).unwrap_or(raw)
        } else {
            raw
        };
        let text = String::from_utf8_lossy(raw);
        let line = text.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        match crate::lines::parse_line(line) {
            Ok(v) if v.is_object() => out.push((
                off,
                u64::try_from(n.saturating_add(first)).unwrap_or(u64::MAX),
                v,
            )),
            Ok(_) => {}
            Err(e) => Diag::skip(
                diag,
                path,
                n.saturating_add(first),
                &format!("bad JSON line: {e}"),
            ),
        }
    }
    out
}

/// A UTF-8 byte-order mark.
const BYTE_ORDER_MARK: &[u8] = &[0xEF, 0xBB, 0xBF];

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

    /// The word is read as JavaScript's `String(d)` reads it, as today's `hookLine` and the server's `/fail` read it.
    #[test]
    fn a_decision_that_is_not_a_string_is_read_as_javascript_prints_it() {
        let call = |o: &Value| call_of("x", o).map(|(_, r)| r);
        assert_eq!(
            call(&json!({"session": "s", "decision": ["deny"], "error": {"x": 1}})),
            Some("refused")
        );
        assert_eq!(
            call(&json!({"session": "s", "decision": null, "error": "e"})),
            Some("failed")
        );
        assert_eq!(
            call(&json!({"session": "s", "decision": 5})),
            Some("passed")
        );
    }

    #[test]
    fn an_error_field_fails_the_call() {
        let h = hook_line("x", &json!({"session": "s", "error": "boom"}));
        assert!(h.is_some_and(|h| h.result == "failed"));
    }

    /// Each object comes with the byte offset of its line's start in the file, past a byte-order mark, a line ended by
    /// `\r\n`, a line that is not UTF-8 and a line that is not JSON; read from a later byte, the offsets go on from it.
    #[test]
    fn each_log_line_carries_its_byte_offset() {
        let mut bytes = b"\xEF\xBB\xBF{\"a\":1}\r\n".to_vec();
        bytes.extend_from_slice(b"{\"b\":\"\xFF\"}\nnot json\n\n{\"c\":3}");
        let mut d = Diag::default();
        let got: Vec<u64> = log_lines(&bytes, 0, 1, Path::new("x.jsonl"), &mut d)
            .into_iter()
            .map(|(off, _)| off)
            .collect();
        assert_eq!(got, [0, 12, 32]);
        assert_eq!(d.skipped, 1);
        let later: Vec<u64> = log_lines(b"{\"c\":3}", 32, 5, Path::new("x.jsonl"), &mut d)
            .into_iter()
            .map(|(off, _)| off)
            .collect();
        assert_eq!(later, [32]);
    }

    #[test]
    fn a_missing_log_folder_yields_none() {
        let mut d = Diag::default();
        assert!(read_hook_logs(Path::new("no-such-folder"), &mut d).is_empty());
    }
}
