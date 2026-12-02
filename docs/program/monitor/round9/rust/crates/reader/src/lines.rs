//! JSON lines, read one line at a time: a bad line is skipped and counted, never the file (FM-11, FM-21).

use crate::error::Diag;
use serde::Deserialize;
use serde_json::Value;
use std::path::Path;

/// The deepest nesting a line is read with. JavaScript's `JSON.parse` has no small limit; serde_json stops at 128
/// levels unless told otherwise. A deeper line is skipped and counted.
pub const DEPTH_MAX: usize = 2_000;

/// The stack of a thread that parses lines: deep nesting is parsed and dropped recursively (64 MiB reserved,
/// used only as deep as a line goes).
pub const STACK_BYTES: usize = 67_108_864;

/// serde_json's own nesting limit.
const SERDE_DEPTH: usize = 128;

/// The deepest nesting of brackets outside strings in a JSON text.
fn depth_of(text: &str) -> usize {
    let (mut depth, mut most, mut in_str, mut esc) = (0usize, 0usize, false, false);
    for b in text.bytes() {
        if in_str {
            if esc {
                esc = false;
            } else if b == b'\\' {
                esc = true;
            } else if b == b'"' {
                in_str = false;
            }
        } else {
            match b {
                b'"' => in_str = true,
                b'[' | b'{' => {
                    depth = depth.saturating_add(1);
                    most = most.max(depth);
                }
                b']' | b'}' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
    }
    most
}

/// How a line read by [`parse_line_nesting`] was read: by serde_json with its own nesting limit, or, nested past
/// that limit, with the limit lifted (up to `DEPTH_MAX`). A port that read lines with serde_json's limit passes over
/// the second kind, and a reader sharing the parse with it keeps that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nesting {
    /// Read within serde_json's own limit.
    Within,
    /// Nested past serde_json's own limit, read with the limit lifted.
    Past,
}

/// One line as `JSON.parse` reads it: one JSON value with whitespace around it; nesting past serde_json's limit
/// is read up to `DEPTH_MAX` levels (call it on a thread with `STACK_BYTES` of stack).
///
/// # Errors
/// The parse error when the line is not one JSON value, or is nested deeper than `DEPTH_MAX`.
pub fn parse_line(line: &str) -> Result<Value, serde_json::Error> {
    parse_line_nesting(line).map(|(v, _)| v)
}

/// [`parse_line`], telling whether the line was read within serde_json's own nesting limit.
///
/// # Errors
/// The parse error when the line is not one JSON value, or is nested deeper than `DEPTH_MAX`.
pub fn parse_line_nesting(line: &str) -> Result<(Value, Nesting), serde_json::Error> {
    match serde_json::from_str::<Value>(line) {
        Err(e) => {
            let depth = depth_of(line);
            if !(SERDE_DEPTH..=DEPTH_MAX).contains(&depth) {
                return Err(e);
            }
            let mut de = serde_json::Deserializer::from_str(line);
            de.disable_recursion_limit();
            let v = Value::deserialize(&mut de)?;
            de.end()?;
            Ok((v, Nesting::Past))
        }
        Ok(v) => Ok((v, Nesting::Within)),
    }
}

/// The objects of a JSON-lines file. A missing file yields none; a file that cannot be read is noted; a bad
/// line is counted with its file and line number. A byte-order mark and `\r` are stripped; bytes that are not
/// UTF-8 are replaced. Used for the hooks' logs, where a line read past a mark only adds an event.
pub fn read_jsonl(path: &Path, diag: &mut Diag) -> Vec<Value> {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(e) => {
            diag.note(format!("{}: not read: {e}", path.display()));
            return Vec::new();
        }
    };
    parse_lines(&String::from_utf8_lossy(&bytes), path, diag)
}

/// The objects of a transcript, one line at a time: the file's text is held, its objects are made one by one (a
/// transcript of tens of megabytes is never held as objects all at once). As today's reader reads a transcript:
/// a first line led by a byte-order mark does not parse (`JSON.parse` fails on it too, and the session's facts are
/// compared with today's), so it is skipped and counted with its file and line; `\r` is stripped; bytes that are not
/// UTF-8 are replaced; a missing file yields none; a file that cannot be read is noted.
pub struct JsonLines<'a> {
    text: String,
    pos: usize,
    line: usize,
    path: &'a Path,
    diag: &'a mut Diag,
}

impl<'a> JsonLines<'a> {
    /// Opens a transcript.
    pub fn open(path: &'a Path, diag: &'a mut Diag) -> Self {
        let text = match std::fs::read(path) {
            Ok(b) => String::from_utf8(b)
                .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()),
            Err(e) => {
                if e.kind() != std::io::ErrorKind::NotFound {
                    diag.note(format!("{}: not read: {e}", path.display()));
                }
                String::new()
            }
        };
        Self {
            text,
            pos: 0,
            line: 0,
            path,
            diag,
        }
    }
}

impl Iterator for JsonLines<'_> {
    type Item = Value;

    fn next(&mut self) -> Option<Value> {
        loop {
            let rest = self.text.get(self.pos..)?;
            if rest.is_empty() {
                return None;
            }
            let (line, used) = match rest.find('\n') {
                Some(k) => (rest.get(..k).unwrap_or(""), k.saturating_add(1)),
                None => (rest, rest.len()),
            };
            self.pos = self.pos.saturating_add(used);
            self.line = self.line.saturating_add(1);
            let line = line.trim_end_matches('\r');
            if line.trim().is_empty() {
                continue;
            }
            match parse_line(line) {
                Ok(v) if v.is_object() => return Some(v),
                Ok(_) => {}
                Err(e) => Diag::skip(
                    self.diag,
                    self.path,
                    self.line,
                    &format!("bad JSON line: {e}"),
                ),
            }
        }
    }
}

/// The objects of a text of JSON lines (`path` only names the file in the notes).
pub fn parse_lines(text: &str, path: &Path, diag: &mut Diag) -> Vec<Value> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut out = Vec::new();
    for (n, line) in text.split('\n').enumerate() {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        match parse_line(line) {
            Ok(v) if v.is_object() => out.push(v),
            Ok(_) => {}
            Err(e) => diag.skip(path, n.saturating_add(1), &format!("bad JSON line: {e}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bad_line_is_skipped_and_named() {
        let mut d = Diag::default();
        let v = parse_lines(
            "{\"a\":1}\n{broken\n{\"b\":2}\r\n",
            Path::new("f.jsonl"),
            &mut d,
        );
        assert_eq!(v.len(), 2);
        assert_eq!(d.skipped, 1);
        assert!(d.notes.first().is_some_and(|n| n.starts_with("f.jsonl:2:")));
    }

    #[test]
    fn a_byte_order_mark_does_not_hide_the_first_line() {
        let mut d = Diag::default();
        let v = parse_lines("\u{feff}{\"a\":1}\n", Path::new("f.jsonl"), &mut d);
        assert_eq!(v.len(), 1);
        assert_eq!(d.skipped, 0);
    }

    fn read_file(name: &str, text: &str) -> (Vec<Value>, Diag) {
        let file = std::env::temp_dir().join(format!("reader-{name}-{}.jsonl", std::process::id()));
        assert!(std::fs::write(&file, text).is_ok());
        let mut d = Diag::default();
        let v: Vec<Value> = JsonLines::open(&file, &mut d).collect();
        assert!(std::fs::remove_file(file.as_path()).is_ok());
        (v, d)
    }

    #[test]
    fn a_transcript_read_line_by_line_equals_the_text_read_at_once() {
        let text = "{\"a\":1}\r\n{broken\n\n[1]\n{\"b\":\"\u{e9}\"}";
        let (streamed, d1) = read_file("same", text);
        let mut d2 = Diag::default();
        let whole = parse_lines(text, Path::new("x"), &mut d2);
        assert_eq!(streamed, whole);
        assert_eq!(streamed.len(), 2);
        assert_eq!((d1.skipped, d2.skipped), (1, 1));
        assert!(d1.notes.first().is_some_and(|n| n.contains(".jsonl:2: ")));
    }

    #[test]
    fn a_transcript_line_led_by_a_byte_order_mark_is_skipped_as_json_parse_does() {
        let (v, d) = read_file("bom", "\u{feff}{\"a\":1}\r\n{\"b\":2}\r\n");
        assert_eq!(v.len(), 1);
        assert_eq!(d.skipped, 1);
        assert!(d.notes.first().is_some_and(|n| n.contains(".jsonl:1: ")));
    }

    #[test]
    fn a_missing_transcript_yields_nothing_and_no_note() {
        let mut d = Diag::default();
        let n = JsonLines::open(Path::new("no-such-dir/none.jsonl"), &mut d).count();
        assert_eq!((n, d.skipped, d.notes.len()), (0, 0, 0));
    }

    #[test]
    fn nesting_past_the_serde_limit_is_read_as_json_parse_reads_it() {
        let ok = std::thread::Builder::new()
            .stack_size(STACK_BYTES)
            .spawn(|| {
                let deep = format!("{}0{}", "[".repeat(300), "]".repeat(300));
                let line = format!("{{\"deep\":{deep},\"t\":\"x\"}}");
                let read = parse_line(&line)
                    .is_ok_and(|v| v.get("t").and_then(Value::as_str) == Some("x"));
                let n = DEPTH_MAX.saturating_add(1);
                let too_deep = format!("{}0{}", "[".repeat(n), "]".repeat(n));
                let cut = format!("{}0", "[".repeat(300));
                read && parse_line(&too_deep).is_err() && parse_line(&cut).is_err()
            })
            .ok()
            .and_then(|h| h.join().ok());
        assert_eq!(ok, Some(true));
    }

    #[test]
    fn brackets_inside_strings_do_not_count_as_nesting() {
        assert_eq!(depth_of("{\"a\":\"[[[\\\"]]\",\"b\":[{}]}"), 3);
    }

    #[test]
    fn an_empty_text_yields_nothing() {
        let mut d = Diag::default();
        assert!(parse_lines("", Path::new("f.jsonl"), &mut d).is_empty());
    }
}
