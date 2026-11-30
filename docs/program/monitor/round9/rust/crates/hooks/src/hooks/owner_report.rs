//! owner-report: the port of `.claude/hooks/owner-report.mjs`, run as `harness-hooks owner-report`. What reaches the
//! owner is written for him: the closing box (`mcp__ccd_turn__wrap_up`, before the call), every local text file an
//! `Artifact` publish call names, and the session's last message (`Stop` without an agent) are refused (exit 2, one
//! line) when they show record ids, unit names, repository file paths, money or "in no paper"; after the box is
//! shown, the count of its figures is a note. Unreadable input or an error of its own lets the call through. Every
//! decision is logged to `<clone>/.claude/logs/owner-report.jsonl`.
//!
//! Oracle: `node crates/hooks/oracle/run.mjs owner-report` (the hook's `owner-report.test.mjs` run against this
//! program) and the recorded payloads of FM-01.hooks.

mod figures;
mod labels;
mod page;
mod scan;

use crate::shared::context::Context;
use crate::shared::log::{self, Record};
use crate::shared::outcome::Outcome;
use crate::shared::{input, js};
use labels::{Found, Mode, Rules, find_labels, strings_json};
use serde_json::{Map, Value};
use std::io::Read;

/// The log file, in `<clone>/.claude/logs`.
const LOG: &str = "owner-report.jsonl";

/// The closing box's tool.
const WRAP_UP: &str = "mcp__ccd_turn__wrap_up";

/// The hook's work for one call: it reads its input and clock itself, as the JavaScript hook does, and gives the
/// outcome `main` ends with.
#[must_use]
pub fn entry(ctx: &Context) -> Outcome {
    let mut bytes = Vec::new();
    let raw = std::io::stdin()
        .lock()
        .read_to_end(&mut bytes)
        .ok()
        .map(|_| String::from_utf8_lossy(&bytes).into_owned());
    run(ctx, raw.as_deref())
}

/// A log line's start: the time.
fn stamp() -> Record {
    Record::new().int("t", js::now_ms())
}

/// Appends one log line.
fn write(ctx: &Context, line: &Record) {
    log::append(&ctx.clone.join(".claude").join("logs"), LOG, line);
}

/// A JSON value as `JSON.stringify` writes it, for the values a hook input can carry.
fn json_of(v: &Value) -> String {
    match v {
        Value::String(s) => js::quote(s),
        Value::Number(n) => n
            .as_f64()
            .filter(|x| x.is_finite())
            .map_or_else(|| n.to_string(), js::number_to_string),
        other => serde_json::to_string(other).unwrap_or_else(|_| "null".to_owned()),
    }
}

/// The time and `rec` (who made the call): the first fields of every log line about a call.
fn rec(j: &Value, event: &str, tool: &str) -> Record {
    let r = match j.get("session_id").and_then(Value::as_str) {
        Some(s) => stamp().cut("session", s, 8),
        None => stamp().null("session"),
    };
    let r = r.str("event", event);
    let r = if tool.is_empty() {
        r.null("tool")
    } else {
        r.str("tool", tool)
    };
    match j.get("agent_id").filter(|v| js::truthy(v)) {
        Some(a) => r.raw("agent", json_of(a)),
        None => r.null("agent"),
    }
}

/// The string fields of `ti` named by `keys`, in order (`[...].filter((x) => typeof x === 'string')`).
fn strings_of(ti: &Map<String, Value>, keys: &[&str]) -> Vec<String> {
    keys.iter()
        .filter_map(|k| ti.get(*k).and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
}

/// The hook on the call whose input text is `raw` (`None` when standard input could not be read).
#[must_use]
pub fn run(ctx: &Context, raw: Option<&str>) -> Outcome {
    let Some(j) = raw.and_then(input::parse_text) else {
        write(
            ctx,
            &stamp()
                .str("decision", "allow")
                .str("note", "hook input unreadable"),
        );
        return Outcome::Pass;
    };
    if j.is_null() {
        write(
            ctx,
            &stamp()
                .str("decision", "allow")
                .str("note", "hook error")
                .str(
                    "error",
                    "TypeError: Cannot read properties of null (reading 'hook_event_name')",
                ),
        );
        return Outcome::Pass;
    }
    let ev = j.get("hook_event_name").and_then(Value::as_str);
    let tool = j
        .get("tool_name")
        .filter(|v| js::truthy(v))
        .map(js::to_string)
        .unwrap_or_default();
    let empty = Map::new();
    let ti = j
        .get("tool_input")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    let repo = ctx.clone.to_string_lossy().into_owned();
    let cwd = j
        .get("cwd")
        .and_then(Value::as_str)
        .filter(|c| !c.is_empty())
        .unwrap_or(&repo);
    match (ev, tool.as_str()) {
        (Some("PreToolUse"), WRAP_UP) => closing_box(ctx, &j, ti),
        (Some("PostToolUse"), WRAP_UP) => figures_note(ctx, &j, ti),
        (Some("PreToolUse"), "Artifact") => publish(ctx, &j, ti, raw.unwrap_or_default(), cwd),
        (Some("Stop"), _) => last_message(ctx, &j, &tool),
        _ => Outcome::Pass,
    }
}

/// Before the closing box: its recap, ask and button labels.
fn closing_box(ctx: &Context, j: &Value, ti: &Map<String, Value>) -> Outcome {
    let r = Rules::read(&ctx.clone);
    let labels = match ti.get("actions") {
        Some(Value::Array(actions)) => actions
            .iter()
            .map(|a| a.get("label").and_then(Value::as_str).unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    };
    let mut parts = strings_of(ti, &["recap", "ask"]);
    parts.push(labels);
    let f = find_labels(&r, &parts.join("\n"), Mode::Text);
    if f.any() {
        let why = format!(
            "Closing box refused: the owner reads it and it shows {}. Say what each means in plain words or leave it out; ids and paths belong in the markdown record (CLAUDE.md rule 6).",
            f.describe()
        );
        write(
            ctx,
            &rec(j, "PreToolUse", WRAP_UP)
                .str("decision", "deny")
                .raw("found", f.to_json()),
        );
        return Outcome::Refuse(why);
    }
    write(ctx, &rec(j, "PreToolUse", WRAP_UP).str("decision", "allow"));
    Outcome::Pass
}

/// After the closing box: the count of its figures, as a note.
fn figures_note(ctx: &Context, j: &Value, ti: &Map<String, Value>) -> Outcome {
    let n = figures::count_figures(&strings_of(ti, &["recap", "ask"]).join("\n"));
    write(
        ctx,
        &rec(j, "PostToolUse", WRAP_UP)
            .str("decision", "note")
            .int("figures", u64::try_from(n).unwrap_or(u64::MAX)),
    );
    if n == 0 {
        return Outcome::Pass;
    }
    let plural = if n == 1 { "" } else { "s" };
    Outcome::context(
        "PostToolUse",
        &format!(
            "Owner report check: the closing box holds {n} figure{plural}. The owner asked for the picture first (what was done, what it is good for, the conclusion, how far along) and a handful of numbers at most, each said in words (CLAUDE.md rule 6, his note of 2026-11-23). No number for \"a handful\" is recorded, so this is a note, not a refusal; keep the closing message to the picture."
        ),
    )
}

/// Before an `Artifact` call: a publish call's files and its description, title and label.
fn publish(ctx: &Context, j: &Value, ti: &Map<String, Value>, raw: &str, cwd: &str) -> Outcome {
    let action = ti
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("publish");
    if action != "publish" {
        return Outcome::Pass;
    }
    let r = Rules::read(&ctx.clone);
    let order = js::object_keys(raw, &["tool_input", "files"]);
    let mut f = Found::default();
    let mut seen = Vec::new();
    for p in page::artifact_files(ti, order.as_deref(), &ctx.cwd, cwd) {
        let scanned = page::scan_file(&r, &p);
        if scanned.read {
            seen.push(p);
        } else if scanned.missing {
            write(
                ctx,
                &rec(j, "PreToolUse", "Artifact")
                    .str("decision", "allow")
                    .str("note", "file not readable")
                    .str("file", &p),
            );
        }
        f.merge(scanned.found);
    }
    let words = strings_of(ti, &["description", "title", "label"]).join("\n");
    f.merge(find_labels(&r, &words, Mode::Text));
    if f.any() {
        let why = format!(
            "Page refused: it is published for the owner and shows {}. Say what each means in plain words or leave it out; ids and paths belong in the markdown record behind the page (CLAUDE.md rule 6), not in a section of the page.",
            f.describe()
        );
        write(
            ctx,
            &rec(j, "PreToolUse", "Artifact")
                .str("decision", "deny")
                .raw("files", strings_json(&seen))
                .raw("found", f.to_json()),
        );
        return Outcome::Refuse(why);
    }
    write(
        ctx,
        &rec(j, "PreToolUse", "Artifact")
            .str("decision", "allow")
            .raw("files", strings_json(&seen)),
    );
    Outcome::Pass
}

/// At a stop of the session (not of a helper): its last message, refused once.
fn last_message(ctx: &Context, j: &Value, tool: &str) -> Outcome {
    if j.get("agent_id").is_some_and(js::truthy) {
        return Outcome::Pass;
    }
    let msg = j
        .get("last_assistant_message")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let r = Rules::read(&ctx.clone);
    let f = find_labels(&r, msg, Mode::Text);
    if !f.any() {
        write(ctx, &rec(j, "Stop", tool).str("decision", "allow"));
        return Outcome::Pass;
    }
    if j.get("stop_hook_active") == Some(&Value::Bool(true)) {
        write(
            ctx,
            &rec(j, "Stop", tool)
                .str("decision", "allow")
                .str("note", "second stop let through")
                .raw("found", f.to_json()),
        );
        return Outcome::Pass;
    }
    let n = figures::count_figures(msg);
    let why = format!(
        "Your last message goes to the owner and shows {}. Rewrite it once in plain words: what was done, what it is good for, the conclusion, how far along; a handful of numbers (it holds {n}). If he asked for one of these by name, keep it and say so. This is asked once; the next stop is let through.",
        f.describe()
    );
    write(
        ctx,
        &rec(j, "Stop", tool)
            .str("decision", "deny")
            .raw("found", f.to_json())
            .int("figures", u64::try_from(n).unwrap_or(u64::MAX)),
    );
    Outcome::Refuse(why)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::paths;

    /// A context whose clone is a fresh folder with no unit names, writers or top-level entries.
    fn ctx(tag: &str) -> Context {
        let dir =
            std::env::temp_dir().join(format!("owner-report-unit-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap_or_default();
        let clone = format!("--clone={}", dir.display());
        Context::from_parts(vec![clone], None, &paths::cwd())
    }

    fn code(o: &Outcome) -> u8 {
        o.parts().0
    }

    #[test]
    fn a_record_id_in_the_box_is_refused() {
        let o = run(
            &ctx("box"),
            Some(
                r#"{"hook_event_name":"PreToolUse","tool_name":"mcp__ccd_turn__wrap_up","tool_input":{"ask":"apply r57-0056?"}}"#,
            ),
        );
        assert_eq!(code(&o), 2);
    }

    #[test]
    fn unreadable_input_and_null_are_let_through() {
        let c = ctx("bad");
        let codes = (
            code(&run(&c, Some("not json"))),
            code(&run(&c, Some("null"))),
        );
        assert_eq!(codes, (0, 0));
    }

    #[test]
    fn the_second_stop_is_let_through() {
        let o = run(
            &ctx("stop"),
            Some(
                r#"{"hook_event_name":"Stop","stop_hook_active":true,"last_assistant_message":"see r57-0001"}"#,
            ),
        );
        assert_eq!(code(&o), 0);
    }

    #[test]
    fn a_first_stop_with_an_id_is_refused() {
        let o = run(
            &ctx("stop1"),
            Some(r#"{"hook_event_name":"Stop","last_assistant_message":"see r57-0001"}"#),
        );
        assert_eq!(code(&o), 2);
    }

    #[test]
    fn a_helper_stop_is_not_checked() {
        let o = run(
            &ctx("helper"),
            Some(
                r#"{"hook_event_name":"Stop","agent_id":"a1","last_assistant_message":"see r57-0001"}"#,
            ),
        );
        assert_eq!(code(&o), 0);
    }

    #[test]
    fn one_figure_after_the_box_is_a_singular_note() {
        let (_, out, _) = run(
            &ctx("post"),
            Some(
                r#"{"hook_event_name":"PostToolUse","tool_name":"mcp__ccd_turn__wrap_up","tool_input":{"recap":"one of 3"}}"#,
            ),
        )
        .parts();
        assert!(out.contains("holds 1 figure."), "{out}");
    }

    #[test]
    fn money_in_a_page_description_is_refused() {
        let o = run(
            &ctx("page"),
            Some(
                r#"{"hook_event_name":"PreToolUse","tool_name":"Artifact","tool_input":{"description":"It cost $5"}}"#,
            ),
        );
        assert_eq!(code(&o), 2);
    }
}
