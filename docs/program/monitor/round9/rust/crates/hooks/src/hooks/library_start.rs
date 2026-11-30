//! library-start: the port of `.claude/hooks/library-start.mjs`, run as `harness-hooks library-start` (unit
//! `l3-library-start`). Not ported before: written from the JavaScript and its test file.
//! Oracle: `node crates/hooks/oracle/run.mjs library-start` (the SessionStart cases of the hooks' `selftest.mjs` run against this
//! program) and the recorded payloads of FM-01.hooks.
//!
//! At every start, resume, clear and compaction the hook puts the board's look-up table and its next open task into
//! the session's context. The text is cut from `<clone>/library/INDEX.md` at each call, kept under 9,000 UTF-16
//! units; on a read error it is a one-line pointer instead. Every call appends `{t, source, chars}` to
//! `<logs>/library-start.jsonl` and ends with exit 0.

use crate::shared::context::Context;
use crate::shared::input::{self, Input};
use crate::shared::js;
use crate::shared::log::{self, Record};
use crate::shared::outcome::Outcome;
use std::path::Path;

/// The log file under the logs folder.
const LOG: &str = "library-start.jsonl";

/// The heading line the look-up table follows (`/^## Before you do this/`).
const TABLE_HEADING: &str = "## Before you do this";

/// The most UTF-16 units the text may have before it is cut.
const MAX_UNITS: usize = 9000;

/// Where a text over [`MAX_UNITS`] is cut.
const CUT_AT: usize = 8900;

/// What follows a cut text.
const CUT_NOTE: &str = "\n... (cut; read the rest in library/INDEX.md)";

/// The first line after a compaction.
const HEAD_COMPACT: &str = "This session was just compacted. The summary is not the record: re-read library/INDEX.md now, and reopen from the files any record or document the work in hand rests on (r57-0009).";

/// The first line at any other start.
const HEAD_START: &str = "Harness-engineering library: read library/INDEX.md (the board) before anything else, and again after any compaction (r57-0009).";

/// The second line: how to look a record up.
const LOOKUP: &str = "Look a record up with Bash: `bash library/lookup.sh <id or word>` or `bash library/lookup.sh -f <id>` (the Grep tool drops the long lines). If the library has nothing, say \"not recorded\"; never answer from memory.";

/// The third line: what the hooks enforce.
const ENFORCED: &str = "Enforced by hooks here: helpers and child sessions name their kind and model (tier hook, r57-0150); no design questions to the owner (AskUserQuestion must start \"approve:\", \"cap:\" or \"fact:\", r57-0001); archived evidence is never edited and the journal is only appended to (record guard); a commit check refuses the same through shell writes.";

/// The start of the pointer given when the board cannot be read.
const ERROR_HEAD: &str = "Harness-engineering library: read library/INDEX.md before anything else (the start hook could not read it: ";

/// How many UTF-16 units of the error message the pointer keeps.
const ERROR_UNITS: usize = 120;

/// The hook's work for one call: reads the input's `source`, the board under the clone, and writes the log line.
#[must_use]
pub fn entry(ctx: &Context) -> Outcome {
    let source = source_of(&input::read_stdin());
    let board_path = ctx.clone.join("library").join("INDEX.md");
    let text = match read_board(&board_path) {
        Ok(board) => context_text(&board, &source),
        Err(message) => error_text(&message),
    };
    let rec = Record::new()
        .int("t", js::now_ms())
        .str("source", &source)
        .int("chars", u64::try_from(text.len()).unwrap_or(u64::MAX));
    log::append(&ctx.logs(), LOG, &rec);
    Outcome::Context {
        event: "SessionStart".to_owned(),
        text,
    }
}

/// `j && j.source ? String(j.source) : 'startup'`; an input that is not JSON gives `startup`. Only an object has a
/// `source` (a string's or an array's is `undefined`).
fn source_of(input: &Input) -> String {
    match input {
        Input::Json(j) => j
            .as_object()
            .and_then(|o| o.get("source"))
            .filter(|s| js::truthy(s))
            .map_or_else(|| "startup".to_owned(), js::to_string),
        Input::Unreadable => "startup".to_owned(),
    }
}

/// `readFileSync(path, 'utf8')`: the file's text (invalid UTF-8 as U+FFFD), or Node's error message.
fn read_board(path: &Path) -> Result<String, String> {
    if path.is_dir() {
        return Err("EISDIR: illegal operation on a directory, read".to_owned());
    }
    let shown = path.to_string_lossy();
    match std::fs::read(path) {
        Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).into_owned()),
        Err(e) => Err(match e.kind() {
            std::io::ErrorKind::NotFound => {
                format!("ENOENT: no such file or directory, open '{shown}'")
            }
            std::io::ErrorKind::PermissionDenied => {
                format!("EACCES: permission denied, open '{shown}'")
            }
            _ => format!("{e}, open '{shown}'"),
        }),
    }
}

/// `text.split(/\r?\n/)`: split at each `\n`, and a `\r` just before a `\n` goes with it.
fn split_lines(text: &str) -> Vec<&str> {
    let mut parts: Vec<&str> = text.split('\n').collect();
    let last = parts.len().saturating_sub(1);
    for (i, part) in parts.iter_mut().enumerate() {
        if i < last {
            *part = part.strip_suffix('\r').unwrap_or(part);
        }
    }
    parts
}

/// The byte length of a match of `/^\d+\.\s+/` at the start of `line`, if it matches (`\d` is ASCII, `\s`
/// JavaScript's white space).
fn numbered_prefix(line: &str) -> Option<usize> {
    let after_digits = line.trim_start_matches(|c: char| c.is_ascii_digit());
    if after_digits.len() == line.len() {
        return None;
    }
    let rest = after_digits.strip_prefix('.')?;
    let after_spaces = rest.trim_start_matches(js::is_space);
    if after_spaces.len() == rest.len() {
        return None;
    }
    Some(line.len().saturating_sub(after_spaces.len()))
}

/// `/^\d+\.\s+NEXT\b/.test(line)`: the numbered prefix, `NEXT`, then the end or a character that is not a word
/// character (`[A-Za-z0-9_]`).
fn is_next_line(line: &str) -> bool {
    numbered_prefix(line)
        .and_then(|n| line.get(n..))
        .and_then(|rest| rest.strip_prefix("NEXT"))
        .is_some_and(|after| {
            after
                .chars()
                .next()
                .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'))
        })
}

/// The look-up table: the lines after the first `## Before you do this` line up to the next `## ` line (or the end),
/// joined by `\n`.
fn table_of(board: &[&str]) -> String {
    let Some(t0) = board.iter().position(|l| l.starts_with(TABLE_HEADING)) else {
        return "(the look-up table was not found on the board)".to_owned();
    };
    let rest = board.get(t0.saturating_add(1)..).unwrap_or_default();
    let end = rest
        .iter()
        .position(|l| l.starts_with("## "))
        .unwrap_or(rest.len());
    rest.get(..end).unwrap_or_default().join("\n")
}

/// The next open task: the first line marked NEXT without its `<n>. ` prefix, or the fallback text.
fn next_of(board: &[&str]) -> String {
    board.iter().find(|l| is_next_line(l)).map_or_else(
        || "(no line marked NEXT on the board)".to_owned(),
        |l| {
            numbered_prefix(l)
                .and_then(|n| l.get(n..))
                .unwrap_or(l)
                .to_owned()
        },
    )
}

/// The context text from the board's text, as UTF-16 units, cut as the JavaScript cuts it.
fn context_text(board_text: &str, source: &str) -> Vec<u16> {
    let board = split_lines(board_text);
    let head = if source == "compact" {
        HEAD_COMPACT
    } else {
        HEAD_START
    };
    let table = table_of(&board);
    let next = format!("Next open task on the board: {}", next_of(&board));
    let text = [
        head,
        LOOKUP,
        ENFORCED,
        "",
        "Before you do this, look this up (from the board):",
        &table,
        "",
        &next,
    ]
    .join("\n");
    let mut units = js::utf16(&text);
    if units.len() > MAX_UNITS {
        units.truncate(CUT_AT);
        units.extend(js::utf16(CUT_NOTE));
    }
    units
}

/// The one-line pointer when the board could not be read; the message is cut to 120 UTF-16 units.
fn error_text(message: &str) -> Vec<u16> {
    let mut units = js::utf16(ERROR_HEAD);
    let mut msg = js::utf16(message);
    msg.truncate(ERROR_UNITS);
    units.extend(msg);
    units.extend(js::utf16(")."));
    units
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn text(units: &[u16]) -> String {
        String::from_utf16_lossy(units)
    }

    const BOARD: &str = "# Board\r\n\r\n## Before you do this\r\n| a | b |\r\n| c | d |\r\n## Next\r\n1. done\r\n2.  NEXT: build it\r\n3. NEXT again\r\n";

    #[test]
    fn source_is_startup_without_json_or_a_truthy_source() {
        assert_eq!(source_of(&Input::Unreadable), "startup");
        assert_eq!(source_of(&Input::Json(json!(null))), "startup");
        assert_eq!(source_of(&Input::Json(json!({"source": ""}))), "startup");
        assert_eq!(source_of(&Input::Json(json!({"source": 0}))), "startup");
        assert_eq!(source_of(&Input::Json(json!("compact"))), "startup");
    }

    #[test]
    fn source_is_the_string_of_a_truthy_source() {
        assert_eq!(
            source_of(&Input::Json(json!({"source": "compact"}))),
            "compact"
        );
        assert_eq!(source_of(&Input::Json(json!({"source": 5}))), "5");
        assert_eq!(
            source_of(&Input::Json(json!({"source": {}}))),
            "[object Object]"
        );
    }

    #[test]
    fn lines_split_at_crlf_and_lf_and_a_last_cr_stays() {
        assert_eq!(split_lines("a\r\nb\nc\r"), vec!["a", "b", "c\r"]);
        assert_eq!(split_lines("a\r\r\nb"), vec!["a\r", "b"]);
    }

    #[test]
    fn the_next_line_needs_digits_a_dot_space_and_a_whole_word() {
        assert!(is_next_line("12.\u{a0}NEXT"));
        assert!(is_next_line("1. NEXT: x"));
        assert!(!is_next_line("1.NEXT x"));
        assert!(!is_next_line("1. NEXTS x"));
        assert!(!is_next_line("1. NEXT_x"));
        assert!(!is_next_line(". NEXT x"));
        assert!(!is_next_line(" 1. NEXT x"));
    }

    #[test]
    fn startup_text_holds_the_table_and_the_first_next_line() {
        let t = text(&context_text(BOARD, "startup"));
        let want = format!(
            "{HEAD_START}\n{LOOKUP}\n{ENFORCED}\n\nBefore you do this, look this up (from the board):\n| a | b |\n| c | d |\n\nNext open task on the board: NEXT: build it"
        );
        assert_eq!(t, want);
    }

    #[test]
    fn compact_text_starts_with_the_compaction_line() {
        let t = text(&context_text(BOARD, "compact"));
        assert!(t.starts_with("This session was just compacted."));
    }

    #[test]
    fn a_board_without_heading_or_next_gives_both_fallbacks() {
        let t = text(&context_text("nothing here\n", "startup"));
        assert!(t.contains(
            "look this up (from the board):\n(the look-up table was not found on the board)\n"
        ));
        assert!(t.ends_with("Next open task on the board: (no line marked NEXT on the board)"));
    }

    #[test]
    fn a_table_without_a_following_heading_runs_to_the_end() {
        let t = text(&context_text("## Before you do this now\nx\ny", "s"));
        assert!(t.contains("(from the board):\nx\ny\n\nNext"));
    }

    #[test]
    fn a_long_text_is_cut_at_8900_units_with_the_note() {
        let board = format!("## Before you do this\n{}", "\u{1f600}".repeat(5000));
        let units = context_text(&board, "startup");
        assert_eq!(units.len(), CUT_AT.saturating_add(js::len(CUT_NOTE)));
        assert!(text(&units).ends_with(CUT_NOTE));
    }

    #[test]
    fn a_text_of_exactly_9000_units_is_not_cut() {
        let base = context_text("## Before you do this\n", "startup").len();
        let fill = "x".repeat(MAX_UNITS.saturating_sub(base));
        let units = context_text(&format!("## Before you do this\n{fill}"), "startup");
        assert_eq!(units.len(), MAX_UNITS);
    }

    #[test]
    fn a_missing_board_gives_nodes_enoent_message() {
        let path = std::env::temp_dir()
            .join("library-start-test-missing")
            .join("INDEX.md");
        let msg = read_board(&path).err().unwrap_or_default();
        assert!(msg.starts_with("ENOENT: no such file or directory, open '"));
    }

    #[test]
    fn the_pointer_keeps_120_units_of_the_message() {
        let t = text(&error_text(&"m".repeat(200)));
        assert_eq!(t, format!("{ERROR_HEAD}{}).", "m".repeat(ERROR_UNITS)));
    }

    #[test]
    fn a_folder_in_place_of_the_board_is_eisdir() {
        let msg = read_board(&std::env::temp_dir()).err().unwrap_or_default();
        assert_eq!(msg, "EISDIR: illegal operation on a directory, read");
    }
}
