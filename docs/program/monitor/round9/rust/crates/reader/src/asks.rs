//! Does a session's last turn end by asking him something? Read from the end of its transcript (port of the
//! live feed's `lastAsk` and `readAsks`).

use crate::js::{self, display, get, truthy};
use crate::model::{LastAsk, Question, SnapSession};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// Bytes read from the end of a transcript.
const TAIL: u64 = 2_000_000;

/// Whether a tool name is the question tool: `(^|_)AskUserQuestion$` or `ask_user_question$`, any case.
fn is_question_tool(name: &str) -> bool {
    let l = name.to_lowercase();
    if l.ends_with("ask_user_question") {
        return true;
    }
    l.strip_suffix("askuserquestion")
        .is_some_and(|head| head.is_empty() || head.ends_with('_'))
}

fn tail_text(file: &Path) -> Option<(String, bool)> {
    let size = std::fs::metadata(file).ok()?.len();
    let from = size.saturating_sub(TAIL);
    let mut f = std::fs::File::open(file).ok()?;
    f.seek(SeekFrom::Start(from)).ok()?;
    let mut buf = Vec::new();
    f.take(TAIL).read_to_end(&mut buf).ok()?;
    Some((String::from_utf8_lossy(&buf).into_owned(), from > 0))
}

/// One transcript to its last ask; `None` when the file cannot be read.
#[must_use]
pub fn last_ask(file: &Path) -> Option<LastAsk> {
    let (text, partial) = tail_text(file)?;
    Some(ask_of_text(&text, partial))
}

/// The end of a transcript's text; `partial` drops the first line, which may be cut.
#[must_use]
pub fn ask_of_text(text: &str, partial: bool) -> LastAsk {
    let mut res = LastAsk::default();
    let mut open: Vec<(String, Question)> = Vec::new();
    let mut lines = text.split('\n');
    if partial {
        lines.next();
    }
    for l in lines {
        if l.is_empty() {
            continue;
        }
        let Ok(o) = crate::lines::parse_line(l) else {
            continue;
        };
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
                res = LastAsk::default();
            }
        }
    }
    res.question = open.pop().map(|(_, q)| q);
    res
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
    let asks = crate::snapshot::par_map(&files, |(_, file)| last_ask(file));
    let mut out = BTreeMap::new();
    for ((id, _), ask) in files.iter().zip(asks) {
        if let Some(r) = ask {
            out.insert((*id).to_string(), r);
        }
    }
    out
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
