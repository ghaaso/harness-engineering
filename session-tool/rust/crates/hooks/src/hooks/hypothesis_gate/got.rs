//! Point 4, graph of thoughts in the open: `resultingText(tool, inp, cwd)`, `tidy` and `checkGotLines(text, root)`
//! of the JavaScript hook. The ledger itself is [`super::ledger`], the port of `tools/check-got.mjs`.

use super::form::{js_absolute, read};
use super::ledger;
use crate::shared::js;
use crate::shared::paths;
use serde_json::Value;
use std::path::{Path, PathBuf};

const GOT_LINES: usize = 40;
const GOT_HEADING: &str = "What was actually done";
const GOT_RULE: &str = "docs/program/RESEARCH-METHOD-RULES-2026-11-25.md, last section";

/// Where the ledger comes from: the clone's `tools/check-got.mjs`, which the JavaScript hook imports when it starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Got {
    /// `Err(message)` when the file cannot be loaded (the JavaScript's `GOT_ERR`).
    pub loaded: Result<(), String>,
    /// The projects folder of the transcripts the ledger confirms writers in (`projectsDir(root)`).
    pub projects: PathBuf,
}

/// `resultingText(tool, inp, cwd)`: the text a Write, Edit or `MultiEdit` would leave, `Ok(None)` when it cannot be
/// known, `Err` where the JavaScript throws (an edit that is `null`).
///
/// # Errors
/// The message of the JavaScript's exception.
pub fn resulting_text(
    tool: &str,
    inp: &Value,
    cwd: Option<&str>,
    root: &Path,
    process_cwd: &Path,
) -> Result<Option<String>, String> {
    if tool == "Write" {
        return Ok(inp
            .get("content")
            .and_then(Value::as_str)
            .map(str::to_owned));
    }
    let p = inp
        .get("file_path")
        .filter(|v| js::truthy(v))
        .map(js::to_string)
        .unwrap_or_default();
    if p.is_empty() {
        return Ok(None);
    }
    let path = if js_absolute(&p) {
        PathBuf::from(&p)
    } else {
        match cwd {
            Some(c) => paths::resolve(process_cwd, &[c, &p]),
            None => paths::resolve(root, &[&p]),
        }
    };
    let Some(mut text) = read(&path) else {
        return Ok(None);
    };
    let one = [inp.clone()];
    let edits: &[Value] = match (tool, inp.get("edits")) {
        ("Edit", _) => &one,
        ("MultiEdit", Some(Value::Array(es))) => es,
        _ => return Ok(None),
    };
    for e in edits {
        if e.is_null() {
            return Err("Cannot read properties of null (reading 'old_string')".to_owned());
        }
        let field = |k: &str| {
            e.get(k)
                .filter(|v| !v.is_null())
                .map(js::to_string)
                .unwrap_or_default()
        };
        let (o, nw) = (field("old_string"), field("new_string"));
        if o.is_empty() || !text.contains(&o) {
            return Ok(None);
        }
        text = if e.get("replace_all").is_some_and(js::truthy) {
            text.replace(&o, &nw)
        } else {
            text.replacen(&o, &nw, 1)
        };
    }
    Ok(Some(text))
}

/// `tidy(s)`: line ends made `\n`, trailing spaces and tabs removed from each line, leading and trailing line feeds
/// removed.
#[must_use]
pub fn tidy(s: &str) -> String {
    let lf = s.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = lf
        .split('\n')
        .map(|l| l.trim_end_matches([' ', '\t']))
        .collect();
    lines.join("\n").trim_matches('\n').to_owned()
}

/// The capture of `^\s*(?:\*\*)?Search:(?:\*\*)?\s*`?([^`]*?)`?\s*$` on one line, as JavaScript's backtracking
/// finds it: the `**` after the colon is taken when the rest then matches, else left to the capture.
fn search_capture(l: &str) -> Option<String> {
    let t = l.trim_start_matches(js::is_space);
    let t = t.strip_prefix("**").unwrap_or(t);
    let rest = t.strip_prefix("Search:")?;
    let tail = |y: &str| -> Option<String> {
        let y = y.trim_start_matches(js::is_space);
        let body = y.trim_end_matches(js::is_space);
        let inner = body.strip_prefix('`').unwrap_or(body);
        let inner = inner.strip_suffix('`').unwrap_or(inner);
        (!inner.contains('`')).then(|| inner.to_owned())
    };
    rest.strip_prefix("**").and_then(tail).or_else(|| {
        // Without the `**`: no white space can be taken (the next character is `*`), and the capture starts there.
        if rest.starts_with("**") {
            let body = rest.trim_end_matches(js::is_space);
            let inner = body.strip_suffix('`').unwrap_or(body);
            (!inner.contains('`')).then(|| inner.to_owned())
        } else {
            tail(rest)
        }
    })
}

/// `^\s*(?:\*\*)?Not reached by a graph of thoughts:(?:\*\*)?\s*\S`.
fn not_reached(l: &str) -> bool {
    let t = l.trim_start_matches(js::is_space);
    let t = t.strip_prefix("**").unwrap_or(t);
    t.strip_prefix("Not reached by a graph of thoughts:")
        .is_some_and(|r| r.chars().any(|c| !js::is_space(c)))
}

/// `JSON.stringify` of a line of the comparison, cut to 160 UTF-16 units and `...`; `(nothing)` past the end.
fn show(s: Option<&str>) -> String {
    let Some(s) = s else {
        return "(nothing)".to_owned();
    };
    let mut u = js::utf16(s);
    if u.len() > 160 {
        u.truncate(160);
        u.extend("...".encode_utf16());
    }
    js::quote_utf16(&u)
}

/// `checkGotLines(text, root)`: `Ok(None)` when the lines hold, `Ok(Some(refusal))`, or `Err` where the JavaScript
/// throws (the ledger cannot be loaded or computed).
///
/// # Errors
/// The message of the JavaScript's exception.
pub fn check_lines(text: &str, root: &Path, got: &Got) -> Result<Option<String>, String> {
    let lf = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = lf.split('\n').collect();
    let mut search: Option<String> = None;
    let mut reached = false;
    for l in lines.iter().take(GOT_LINES) {
        if let Some(c) = search_capture(l) {
            let c = js::trim(&c);
            if !c.is_empty() && search.is_none() {
                search = Some(c.to_owned());
            }
        }
        if not_reached(l) {
            reached = true;
        }
    }
    let Some(search) = search else {
        if reached {
            return Ok(None);
        }
        return Ok(Some(format!(
            "a hypothesis must carry, in its first {GOT_LINES} lines, either \"Search: <folder>\" (the folder of its GRAPH-PLAN.md and thoughts.jsonl) or \"Not reached by a graph of thoughts: <what was done instead>\" ({GOT_RULE}). Add one of the two lines and write again."
        )));
    };
    let dir = if js_absolute(&search) {
        paths::normalize(Path::new(&search))
    } else {
        paths::resolve(root, &[&search])
    };
    let cmd = format!("node tools/check-got.mjs {search} --ledger");
    if !std::fs::metadata(&dir).is_ok_and(|m| m.is_dir()) {
        return Ok(Some(format!(
            "the folder named by \"Search: {search}\" does not exist. Name the folder of the search's GRAPH-PLAN.md and thoughts.jsonl, or write \"Not reached by a graph of thoughts: <what was done instead>\"."
        )));
    }
    let heading = GOT_HEADING.to_lowercase();
    let Some(h) = lines
        .iter()
        .position(|l| l.starts_with("## ") && l.to_lowercase().contains(&heading))
    else {
        return Ok(Some(format!(
            "the hypothesis names \"Search: {search}\" but has no \"## \" heading containing \"{GOT_HEADING}\". Add that section with the ledger, word for word, as printed by: {cmd}"
        )));
    };
    let end = lines
        .iter()
        .enumerate()
        .position(|(i, l)| i > h && (l.starts_with("# ") || l.starts_with("## ")))
        .unwrap_or(lines.len());
    if let Err(e) = &got.loaded {
        return Err(format!("tools/check-got.mjs cannot be loaded: {e}"));
    }
    let want = tidy(&ledger::ledger(&dir, root, &got.projects)?);
    let have = tidy(
        &lines
            .get(h.saturating_add(1)..end)
            .unwrap_or_default()
            .join("\n"),
    );
    if want == have {
        return Ok(None);
    }
    let wl: Vec<&str> = want.split('\n').collect();
    let hl: Vec<&str> = have.split('\n').collect();
    let k = wl.iter().zip(&hl).take_while(|(a, b)| a == b).count();
    Ok(Some(format!(
        "the \"{GOT_HEADING}\" section differs from the ledger of {search} at its line {}: the ledger has {}, the section has {}. Put the ledger in word for word, as printed by: {cmd}",
        k.saturating_add(1),
        show(wl.get(k).copied()),
        show(hl.get(k).copied())
    )))
}
