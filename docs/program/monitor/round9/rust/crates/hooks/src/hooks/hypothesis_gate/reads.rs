//! Refusal 1, reading before writing: `readsSinceCompaction(path)` and `ownTranscript(j)` of the JavaScript hook.
//! The transcript is read whole and split on line feeds, as the JavaScript reads it; only lines that name a learning
//! file and a tool call, or a tool result, are parsed.

use super::form::{LEARNING_D, LEARNING_N, read};
use super::text::cat_reads;
use crate::shared::input;
use crate::shared::js;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// The full reads of the learning files since the transcript's last compaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reads {
    /// `MECHANISMS-NEURAL.md` was read in full.
    pub neural: bool,
    /// `MECHANISMS-DATA.md` was read in full.
    pub data: bool,
    /// The transcript holds a compaction.
    pub compacted: bool,
}

/// The gate's `norm`: `String(p || '')` with `\` turned into `/`.
#[must_use]
pub fn norm(p: Option<&Value>) -> String {
    p.filter(|v| js::truthy(v))
        .map(js::to_string)
        .unwrap_or_default()
        .replace('\\', "/")
}

/// `blocksOf(o)`: `o.message.content` when it is an array.
#[must_use]
pub fn blocks_of(o: &Value) -> &[Value] {
    o.get("message")
        .and_then(|m| m.get("content"))
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

/// `resultText(r)`: the content, or the `text` of each part of it joined.
fn result_text(r: &Value) -> String {
    match r.get("content") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(parts)) => parts
            .iter()
            .map(|x| x.get("text").and_then(Value::as_str).unwrap_or_default())
            .collect(),
        _ => String::new(),
    }
}

/// Which learning file a call reads in full, and how (`true` for `cat`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Which {
    Neural,
    Data,
}

/// The JavaScript's `uses` map: tool use id to (which, by cat); a later set of the same id replaces the value.
type Uses = Vec<(Value, Which, bool)>;

fn set_use(uses: &mut Uses, id: &Value, which: Which, cat: bool) {
    if let Some(slot) = uses.iter_mut().find(|u| &u.0 == id) {
        slot.1 = which;
        slot.2 = cat;
    } else {
        uses.push((id.clone(), which, cat));
    }
}

/// `readsSinceCompaction(path)`: `None` when the transcript cannot be read.
#[must_use]
pub fn since_compaction(path: &Path) -> Option<Reads> {
    let text = read(path)?;
    let ls: Vec<&str> = text.split('\n').collect();
    let mut start = 0usize;
    let mut compacted = false;
    for (i, l) in ls.iter().enumerate().rev() {
        if !l.contains("\"compact_boundary\"") {
            continue;
        }
        let Some(o) = input::parse_text(l) else {
            continue;
        };
        if o.get("type").and_then(Value::as_str) == Some("system")
            && o.get("subtype").and_then(Value::as_str) == Some("compact_boundary")
        {
            start = i.saturating_add(1);
            compacted = true;
            break;
        }
    }
    let tail = ls.get(start..).unwrap_or_default();
    let mut uses: Uses = Vec::new();
    for l in tail {
        if !l.contains("MECHANISMS-") || !l.contains("\"tool_use\"") {
            continue;
        }
        let Some(o) = input::parse_text(l) else {
            continue;
        };
        for b in blocks_of(&o) {
            let Some(inp) = b.get("input").filter(|v| js::truthy(v)) else {
                continue;
            };
            if b.get("type").and_then(Value::as_str) != Some("tool_use") {
                continue;
            }
            let id = b.get("id").cloned().unwrap_or(Value::Null);
            let name = b.get("name").and_then(Value::as_str);
            for (which, file) in [(Which::Neural, LEARNING_N), (Which::Data, LEARNING_D)] {
                let absent = |k: &str| inp.get(k).is_none_or(Value::is_null);
                if name == Some("Read")
                    && norm(inp.get("file_path"))
                        .to_lowercase()
                        .ends_with(&file.to_lowercase())
                    && absent("offset")
                    && absent("limit")
                    && absent("pages")
                {
                    set_use(&mut uses, &id, which, false);
                } else if matches!(name, Some("Bash" | "PowerShell")) {
                    let cmd = inp
                        .get("command")
                        .filter(|v| js::truthy(v))
                        .map(js::to_string)
                        .unwrap_or_default();
                    let base = file.rsplit('/').next().unwrap_or_default();
                    if cat_reads(&cmd, base) {
                        set_use(&mut uses, &id, which, true);
                    }
                }
            }
        }
    }
    let mut results: Vec<(Value, bool, String)> = Vec::new();
    if !uses.is_empty() {
        let keys: Vec<String> = uses.iter().map(|u| js::to_string(&u.0)).collect();
        for l in tail {
            if !l.contains("\"tool_result\"") || !keys.iter().any(|k| l.contains(k.as_str())) {
                continue;
            }
            let Some(o) = input::parse_text(l) else {
                continue;
            };
            for b in blocks_of(&o) {
                let id = b.get("tool_use_id").cloned().unwrap_or(Value::Null);
                if b.get("type").and_then(Value::as_str) != Some("tool_result")
                    || !uses.iter().any(|u| u.0 == id)
                {
                    continue;
                }
                let err = b.get("is_error") == Some(&Value::Bool(true));
                let entry = (id, err, result_text(b));
                if let Some(slot) = results.iter_mut().find(|r| r.0 == entry.0) {
                    *slot = entry;
                } else {
                    results.push(entry);
                }
            }
        }
    }
    let mut got = Reads {
        neural: false,
        data: false,
        compacted,
    };
    for (id, which, cat) in &uses {
        let Some((_, err, text)) = results.iter().find(|r| &r.0 == id) else {
            continue;
        };
        if *err {
            continue;
        }
        if *cat
            && text
                .trim_start_matches(js::is_space)
                .starts_with("<persisted-output>")
        {
            continue;
        }
        match which {
            Which::Neural => got.neural = true,
            Which::Data => got.data = true,
        }
    }
    Some(got)
}

/// `ownTranscript(j)`: the session's transcript, or inside a helper its own
/// `<session>/subagents/agent-<agent_id>.jsonl`; `None` without a transcript path.
#[must_use]
pub fn own_transcript(j: &Value) -> Option<PathBuf> {
    let tp = j
        .get("transcript_path")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())?;
    let agent = j
        .get("agent_id")
        .filter(|v| js::truthy(v))
        .map(|v| {
            let s = js::to_string(v);
            s.strip_prefix("agent-").map(str::to_owned).unwrap_or(s)
        })
        .filter(|a| !a.is_empty());
    let Some(agent) = agent else {
        return Some(PathBuf::from(tp));
    };
    let file = format!("agent-{agent}.jsonl");
    if tp.replace('\\', "/").ends_with(&file) {
        return Some(PathBuf::from(tp));
    }
    let p = Path::new(tp);
    let base = p
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem = base.strip_suffix(".jsonl").unwrap_or(&base);
    Some(
        p.parent()
            .unwrap_or_else(|| Path::new("."))
            .join(stem)
            .join("subagents")
            .join(file),
    )
}
