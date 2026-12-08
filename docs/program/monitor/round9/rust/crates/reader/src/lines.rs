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

// ---- The typed parse of a transcript line: only the fields the reader uses ----------------------------------------------

/// The keys of a transcript line read by the fold of `transcript.rs` and the first page's `Pulse`; `message` is read
/// with [`Slim::Message`]. Every other key (`toolUseResult`, `snapshot`, ...) is passed over unread.
const LINE_KEYS: [&str; 14] = [
    "timestamp",
    "type",
    "subtype",
    "hookErrors",
    "cwd",
    "customTitle",
    "agentName",
    "sessions",
    "sessionId",
    "turnOrigin",
    "origin",
    "isMeta",
    "toolDenialKind",
    "permissionDecision",
];
/// The keys of a message read; `content` is read with [`Slim::Content`].
const MESSAGE_KEYS: [&str; 4] = ["id", "model", "stop_reason", "usage"];
/// The keys of a content item read: a tool call's name, id and input, a result's call id. Texts, thinking and results'
/// content are passed over.
const ITEM_KEYS: [&str; 5] = ["type", "name", "id", "tool_use_id", "input"];

/// Where in a transcript line a value is: what of it is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slim {
    /// The line: [`LINE_KEYS`] and the message.
    Line,
    /// The message: [`MESSAGE_KEYS`] and the content.
    Message,
    /// The message's content: a text is passed over (read as an empty text), a list is read item by item.
    Content,
    /// One item of a content list: [`ITEM_KEYS`]; a text is passed over.
    Item,
    /// A value read whole.
    Whole,
}

/// A key of an object being read: kept (its name), read by a narrower [`Slim`], or passed over unread (no text made).
enum Key {
    Keep(String),
    Narrow(String, Slim),
    Pass,
}

impl<'de> serde::de::DeserializeSeed<'de> for Slim {
    type Value = Key;

    fn deserialize<D: serde::Deserializer<'de>>(self, d: D) -> Result<Key, D::Error> {
        d.deserialize_str(self)
    }
}

impl serde::de::Visitor<'_> for Slim {
    type Value = Key;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a key")
    }

    fn visit_str<E>(self, k: &str) -> Result<Key, E> {
        let narrow = match (self, k) {
            (Self::Line, "message") => Some(Self::Message),
            (Self::Message, "content") => Some(Self::Content),
            _ => None,
        };
        let keys: &[&str] = match self {
            Self::Line => &LINE_KEYS,
            Self::Message => &MESSAGE_KEYS,
            Self::Item => &ITEM_KEYS,
            Self::Content | Self::Whole => &[],
        };
        Ok(match narrow {
            Some(s) => Key::Narrow(k.to_string(), s),
            None if keys.contains(&k) => Key::Keep(k.to_string()),
            None => Key::Pass,
        })
    }
}

/// A value read at a place of a line ([`Slim`]).
struct SlimValue(Slim);

impl<'de> serde::de::DeserializeSeed<'de> for SlimValue {
    type Value = Value;

    fn deserialize<D: serde::Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        if self.0 == Slim::Whole {
            Value::deserialize(d)
        } else {
            d.deserialize_any(self)
        }
    }
}

impl<'de> serde::de::Visitor<'de> for SlimValue {
    type Value = Value;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_bool<E>(self, v: bool) -> Result<Value, E> {
        Ok(Value::Bool(v))
    }

    fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
        Ok(Value::from(v))
    }

    fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
        Ok(Value::from(v))
    }

    fn visit_f64<E>(self, v: f64) -> Result<Value, E> {
        Ok(Value::from(v))
    }

    fn visit_str<E>(self, v: &str) -> Result<Value, E> {
        Ok(Value::String(match self.0 {
            Slim::Content | Slim::Item => String::new(),
            Slim::Line | Slim::Message | Slim::Whole => v.to_string(),
        }))
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        if self.0 != Slim::Content {
            return Value::deserialize(serde::de::value::SeqAccessDeserializer::new(seq));
        }
        let mut out = Vec::new();
        while let Some(v) = seq.next_element_seed(Self(Slim::Item))? {
            out.push(v);
        }
        Ok(Value::Array(out))
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        if matches!(self.0, Slim::Content | Slim::Whole) {
            return Value::deserialize(serde::de::value::MapAccessDeserializer::new(map));
        }
        let mut out = serde_json::Map::new();
        while let Some(key) = map.next_key_seed(self.0)? {
            match key {
                Key::Keep(k) => {
                    out.insert(k, map.next_value_seed(Self(Slim::Whole))?);
                }
                Key::Narrow(k, s) => {
                    out.insert(k, map.next_value_seed(Self(s))?);
                }
                Key::Pass => {
                    map.next_value::<serde::de::IgnoredAny>()?;
                }
            }
        }
        Ok(Value::Object(out))
    }
}

/// Whether a line may nest past serde_json's own limit: it has that many opening brackets, and outside strings.
fn may_nest_past(line: &str) -> bool {
    line.bytes().filter(|b| matches!(b, b'[' | b'{')).count() >= SERDE_DEPTH
        && depth_of(line) >= SERDE_DEPTH
}

/// One transcript line as [`parse_line_nesting`] reads it, with only the fields the reader uses (the typed parse:
/// message texts, thinking, tool results' content and other keys, most of a transcript's bytes, are passed over
/// unread, never made into values). What it keeps has the value [`parse_line_nesting`] gives it: same numbers, same
/// texts, the last of two equal keys. A line it cannot read, or that may nest past serde_json's limit, is read by
/// [`parse_line_nesting`], so it fails, or is read past the limit, as there. The one difference: a line whose
/// passed-over part holds what serde_json refuses only when it makes a value (a lone surrogate escape, a number out of
/// range) is read here where [`parse_line_nesting`] skips it, as `JSON.parse` reads it.
///
/// # Errors
/// The parse error of [`parse_line_nesting`] when the line is not one JSON value.
pub fn parse_line_slim(line: &str) -> Result<(Value, Nesting), serde_json::Error> {
    if may_nest_past(line) {
        return parse_line_nesting(line);
    }
    let mut de = serde_json::Deserializer::from_str(line);
    let read = serde::de::DeserializeSeed::deserialize(SlimValue(Slim::Line), &mut de)
        .and_then(|v| de.end().map(|()| v));
    match read {
        Ok(v) => Ok((v, Nesting::Within)),
        Err(_) => parse_line_nesting(line),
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
    parse_lines_at(text.strip_prefix('\u{feff}').unwrap_or(text), 1, path, diag)
}

/// The objects of a part of a JSON-lines text whose first line is line `first` (from 1), read as [`parse_lines`] reads
/// them; a byte-order mark is not stripped here.
pub fn parse_lines_at(text: &str, first: usize, path: &Path, diag: &mut Diag) -> Vec<Value> {
    let mut out = Vec::new();
    for (n, line) in text.split('\n').enumerate() {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        match parse_line(line) {
            Ok(v) if v.is_object() => out.push(v),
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
    fn the_typed_parse_keeps_the_fields_read_as_the_whole_parse_reads_them_and_passes_over_the_rest()
     {
        let line = r#"{"type":"assistant","timestamp":"t","toolUseResult":{"big":[1,2]},"message":{"id":"m","model":"x","usage":{"output_tokens":2.5,"n":18446744073709551615},"content":[{"type":"text","text":"long"},{"type":"tool_use","id":"u","name":"Bash","input":{"command":"ls","n":[1,{"a":null}]}},"s"],"role":"assistant"},"type":"assistant2"}"#;
        let full = parse_line(line).unwrap_or_default();
        let slim = parse_line_slim(line).map(|(v, _)| v).unwrap_or_default();
        let at = |v: &Value, p: &str| v.pointer(p).cloned();
        assert_eq!(at(&slim, "/type"), Some(Value::from("assistant2")));
        assert_eq!(at(&slim, "/toolUseResult"), None);
        assert_eq!(at(&slim, "/message/role"), None);
        for p in [
            "/timestamp",
            "/message/id",
            "/message/usage",
            "/message/content/1",
        ] {
            assert_eq!(at(&slim, p), at(&full, p), "{p}");
            assert!(at(&slim, p).is_some(), "{p}");
        }
        assert_eq!(
            at(&slim, "/message/content/0"),
            Some(serde_json::json!({"type": "text"}))
        );
        assert_eq!(at(&slim, "/message/content/2"), Some(Value::from("")));
    }

    #[test]
    fn a_line_the_typed_parse_cannot_read_is_read_as_the_whole_parse_reads_it() {
        assert!(parse_line_slim("{broken").is_err());
        assert!(parse_line_slim("[1]").is_ok_and(|(v, _)| v.is_array()));
        let dup = r#"{"message":{"id":"a"},"message":{"id":"b"}}"#;
        assert_eq!(
            parse_line_slim(dup).ok().map(|(v, _)| v),
            parse_line(dup).ok()
        );
        let ok = std::thread::Builder::new()
            .stack_size(STACK_BYTES)
            .spawn(|| {
                let deep = format!("{}0{}", "[".repeat(300), "]".repeat(300));
                let line = format!("{{\"toolUseResult\":{deep},\"type\":\"x\"}}");
                let slim = parse_line_slim(&line);
                slim.as_ref().is_ok_and(|(_, n)| *n == Nesting::Past)
                    && slim.ok().map(|(v, _)| v) == parse_line(&line).ok()
            })
            .ok()
            .and_then(|h| h.join().ok());
        assert_eq!(ok, Some(true));
    }

    #[test]
    fn an_empty_text_yields_nothing() {
        let mut d = Diag::default();
        assert!(parse_lines("", Path::new("f.jsonl"), &mut d).is_empty());
    }
}
