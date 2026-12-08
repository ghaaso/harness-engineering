//! Does a session's last turn end by asking him something? Read from the end of its transcript (port of the
//! live feed's `lastAsk` and `readAsks`).
//!
//! With the read cache (`cache.rs`) the read is steady (R-044 b): a transcript whose length and time of last change
//! are as at the last read is not read again and its last answer is kept; one that only grew is read from the end of
//! its last whole line, the fold going on from where it stopped. Only a new file, a rewritten one, or one grown by more
//! than [`TAIL`] is read from the end again.

use crate::cache::{Cache, Dec, Enc};
use crate::js::{self, display, get, truthy};
use crate::model::{LastAsk, Question, SnapSession};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

/// Bytes read from the end of a transcript.
pub const TAIL: u64 = 2_000_000;

/// Whether a tool name is the question tool: `(^|_)AskUserQuestion$` or `ask_user_question$`, any case.
pub(crate) fn is_question_tool(name: &str) -> bool {
    let l = name.to_lowercase();
    if l.ends_with("ask_user_question") {
        return true;
    }
    l.strip_suffix("askuserquestion")
        .is_some_and(|head| head.is_empty() || head.ends_with('_'))
}

/// One transcript to its last ask, read from its last [`TAIL`] bytes; `None` when the file cannot be read.
#[must_use]
pub fn last_ask(file: &Path) -> Option<LastAsk> {
    crate::cache::ask_since(file, None, TAIL).ask
}

/// The end of a transcript's text; `partial` drops the first line, which may be cut.
#[must_use]
pub fn ask_of_text(text: &str, partial: bool) -> LastAsk {
    let mut fold = AskFold::default();
    let mut lines = text.split('\n');
    if partial {
        lines.next();
    }
    for l in lines {
        fold.line(l);
    }
    fold.result()
}

/// The fold of a transcript's lines to its last ask: what the lines read so far give, so a read of the lines added
/// later goes on from it and gives what a read of all of them gives.
#[derive(Debug, Clone, Default)]
pub struct AskFold {
    res: LastAsk,
    /// Question calls with no result yet, oldest first, by call id.
    open: Vec<(String, Question)>,
}

impl AskFold {
    /// The lines of `bytes` (split at each newline; bytes that are not UTF-8 replaced), one after another.
    pub fn bytes(&mut self, bytes: &[u8]) {
        for l in bytes.split(|b| *b == b'\n') {
            self.line(&String::from_utf8_lossy(l));
        }
    }

    /// Writes it into the cache file (`cache.rs`).
    pub(crate) fn put(&self, e: &mut Enc) {
        put_ask(e, &self.res);
        e.len(self.open.len());
        for (key, q) in &self.open {
            e.str(key);
            put_question(e, q);
        }
    }

    /// Reads it back from the cache file; `None` when the bytes are not what [`Self::put`] wrote.
    pub(crate) fn take(d: &mut Dec<'_>) -> Option<Self> {
        Some(Self {
            res: take_ask(d)?,
            open: d.list(|d| Some((d.str()?, take_question(d)?)))?,
        })
    }

    /// The last ask the lines read so far give.
    #[must_use]
    pub fn result(&self) -> LastAsk {
        let mut res = self.res.clone();
        res.question = self.open.last().map(|(_, q)| q.clone());
        res
    }

    /// One line of the transcript; an empty line or one that is not JSON changes nothing.
    pub fn line(&mut self, l: &str) {
        if l.is_empty() {
            return;
        }
        let Ok(o) = crate::lines::parse_line(l) else {
            return;
        };
        let res = &mut self.res;
        let open = &mut self.open;
        let t = js::ms_of(get(&o, "timestamp"));
        let content: Vec<Value> = get(&o, "message")
            .and_then(|m| get(m, "content"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let typ = js::text(get(&o, "type")).unwrap_or("");
        if typ == "assistant" {
            for x in &content {
                if js::text(get(x, "type")) != Some("tool_use") {
                    continue;
                }
                let name = js::text(get(x, "name")).unwrap_or("");
                let empty = Value::Null;
                let i = get(x, "input")
                    .filter(|v| truthy(Some(v)))
                    .unwrap_or(&empty);
                if name.ends_with("wrap_up") && truthy(get(i, "recap")) {
                    res.wrap_t = t;
                    res.ask = truthy(get(i, "ask"));
                    res.blocked = get(i, "blocked") == Some(&Value::Bool(true));
                    res.ask_text = js::text(get(i, "ask")).unwrap_or("").to_string();
                }
                if is_question_tool(name) {
                    let first = get(i, "questions")
                        .and_then(Value::as_array)
                        .and_then(|a| a.first())
                        .and_then(|q| get(q, "question"));
                    let q = [first, get(i, "question")]
                        .into_iter()
                        .find(|v| truthy(*v))
                        .map_or_else(String::new, |v| display(v));
                    let key = display(get(x, "id"));
                    let q = Question {
                        t,
                        text: js::slice16(&q, 300),
                    };
                    match open.iter_mut().find(|(k, _)| *k == key) {
                        Some(slot) => slot.1 = q,
                        None => open.push((key, q)),
                    }
                }
            }
        }
        if typ == "user" {
            for x in &content {
                if js::text(get(x, "type")) == Some("tool_result") {
                    let key = display(get(x, "tool_use_id"));
                    open.retain(|(k, _)| *k != key);
                }
            }
            if js::text(get(&o, "turnOrigin")) == Some("human") {
                open.clear();
                *res = LastAsk::default();
            }
        }
    }
}

/// The `.jsonl` files of a folder, by name in order; none when it cannot be listed.
fn jsonl_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(Result::ok)
                .filter_map(|e| e.file_name().into_string().ok())
                .filter(|n| n.ends_with(".jsonl"))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// The sessions' last asks: `store` is `~/.claude/projects`; a session's file is `<folder>/<id...>.jsonl`.
#[must_use]
pub fn read_asks(
    sessions: &[SnapSession],
    store: &Path,
    since_ms: f64,
) -> BTreeMap<String, LastAsk> {
    read_asks_with(sessions, store, since_ms, None, false)
}

/// [`read_asks`]; with the cache, a transcript unchanged since the cache's last read of it is not read again and one
/// that grew is read from where that read ended (the module's head), and the result is the same. The cache keeps the
/// transcripts of this read, and, when the read is of part of the store (`partial`: the first read after a start goes
/// newest files first), what it held of the others too; `cache.ask_bytes()` then tells the bytes this read took.
#[must_use]
pub fn read_asks_with(
    sessions: &[SnapSession],
    store: &Path,
    since_ms: f64,
    mut cache: Option<&mut Cache>,
    partial: bool,
) -> BTreeMap<String, LastAsk> {
    // each folder is listed once, then the files' ends are read in parallel; the asks are kept in the sessions' order
    let recent: Vec<&SnapSession> = sessions
        .iter()
        .filter(|s| js::num_or(s.t1, 0.0) >= since_ms && !s.folder.is_empty())
        .collect();
    let mut listings: HashMap<&str, Vec<String>> = HashMap::new();
    for s in &recent {
        listings
            .entry(s.folder.as_str())
            .or_insert_with(|| jsonl_names(&store.join(&s.folder)));
    }
    let files: Vec<(&str, PathBuf)> = recent
        .iter()
        .filter_map(|s| {
            let names = listings.get(s.folder.as_str())?;
            let f = names.iter().find(|n| n.starts_with(&s.id))?;
            Some((s.id.as_str(), store.join(&s.folder).join(f)))
        })
        .collect();
    let mut lasts = cache
        .as_deref_mut()
        .map(Cache::take_asks)
        .unwrap_or_default();
    let jobs: Vec<(&str, PathBuf, Option<crate::cache::AskEntry>)> = files
        .into_iter()
        .map(|(id, file)| {
            let last = lasts.remove(&file);
            (id, file, last)
        })
        .collect();
    let reads = crate::snapshot::par_map(&jobs, |(_, file, last)| {
        crate::cache::ask_since(file, last.as_ref(), TAIL)
    });
    let mut out = BTreeMap::new();
    for ((id, file, _), read) in jobs.into_iter().zip(reads) {
        if let Some(c) = cache.as_deref_mut() {
            c.keep_ask(file, read.entry, read.bytes);
        }
        if let Some(r) = read.ask {
            out.insert(id.to_string(), r);
        }
    }
    if partial && let Some(c) = cache {
        c.put_back_asks(lasts);
    }
    out
}

fn put_ask(e: &mut Enc, a: &LastAsk) {
    e.f64(a.wrap_t);
    e.bool(a.ask);
    e.bool(a.blocked);
    e.str(&a.ask_text);
    e.bool(a.question.is_some());
    if let Some(q) = &a.question {
        put_question(e, q);
    }
}

fn take_ask(d: &mut Dec<'_>) -> Option<LastAsk> {
    Some(LastAsk {
        wrap_t: d.f64()?,
        ask: d.bool()?,
        blocked: d.bool()?,
        ask_text: d.str()?,
        question: if d.bool()? {
            Some(take_question(d)?)
        } else {
            None
        },
    })
}

fn put_question(e: &mut Enc, q: &Question) {
    e.f64(q.t);
    e.str(&q.text);
}

fn take_question(d: &mut Dec<'_>) -> Option<Question> {
    Some(Question {
        t: d.f64()?,
        text: d.str()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_question_tool_is_named() {
        assert!(is_question_tool("AskUserQuestion"));
        assert!(is_question_tool("mcp_AskUserQuestion"));
        assert!(!is_question_tool("MyAskUserQuestion"));
        assert!(is_question_tool("x__ask_user_question"));
    }

    #[test]
    fn a_wrap_up_with_an_ask_is_kept() {
        let text = r#"{"type":"assistant","timestamp":"1970-01-01T00:00:02.000Z","message":{"content":[{"type":"tool_use","name":"wrap_up","input":{"recap":"r","ask":"Shall I?"}}]}}"#;
        let a = ask_of_text(text, false);
        assert!(a.ask);
        assert_eq!(a.ask_text, "Shall I?");
    }

    #[test]
    fn his_message_clears_the_ask() {
        let text = "{\"type\":\"assistant\",\"message\":{\"content\":[{\"type\":\"tool_use\",\"name\":\"wrap_up\",\"input\":{\"recap\":\"r\",\"ask\":true}}]}}\n{\"type\":\"user\",\"turnOrigin\":\"human\"}";
        assert!(!ask_of_text(text, false).ask);
    }

    #[test]
    fn an_open_question_is_the_last_one() {
        let text = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","id":"a","name":"AskUserQuestion","input":{"question":"Which?"}}]}}"#;
        assert!(
            ask_of_text(text, false)
                .question
                .is_some_and(|q| q.text == "Which?")
        );
    }
}
