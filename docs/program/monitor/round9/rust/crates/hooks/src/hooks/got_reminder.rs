//! got-reminder: the port of `.claude/hooks/got-reminder.mjs`, run as `harness-hooks got-reminder` (unit
//! `l3-fix-hook-table`). Not ported before: written from the JavaScript and its test file; the tests' expected
//! outputs are the JavaScript hook's own outputs on the same inputs.
//! Oracle: C-051 and FM-01.hooks (the recorded `UserPromptSubmit` payloads, against the JavaScript hook).
//!
//! A `UserPromptSubmit` reminder (owner ruling r58-0027). When the owner's message names the graph-of-thoughts method
//! (graph of thoughts, graph thinking, tree of thoughts, forest of thoughts; any case, hyphens, underscores or spaces
//! between the words) it adds the rule's six points as context; otherwise it writes nothing. It refuses nothing,
//! writes no log, and ends with exit 0 on every input, unreadable ones included.
//!
//! `METHOD_RE` (`/\b(?:graph|tree|forest)[\s_-]+of[\s_-]+thoughts?\b|\bgraph[\s_-]+thinking\b/i`) is matched with std
//! alone (FM-26). Without the `u` flag JavaScript's `i` folds ASCII letters only (a letter above U+007F never folds to
//! one below it), `\b` and `\w` are ASCII, and `\s` is [`js::is_space`]; the matcher below keeps each of these.

use crate::shared::context::Context;
use crate::shared::input::{self, Input};
use crate::shared::js;
use crate::shared::outcome::Outcome;

/// The note added as context (`NOTE`), word for word: its lines joined by `\n`.
const NOTE: &str = concat!(
    "The owner named the graph-of-thoughts method (r58-0027). Rule: ",
    "docs/program/RESEARCH-METHOD-RULES-2026-11-25.md",
    ", last section. Run the method, in the open:\n",
    "1. Say first which parts of the method will be run and which cannot, and why; never a weaker form silently.\n",
    "2. GRAPH-PLAN.md in the search folder before the first thought: parts and dependencies, thoughts per part and by which\n",
    "   separate runs, the criteria sheet, how many kept, the combinations and by whom, the improvement loop and stop rule, the token budget.\n",
    "3. Every thought, score, selection and the final result is a line of thoughts.jsonl in that folder.\n",
    "4. The minimums are checked by script: node tools/check-got.mjs <folder> (two parts, three generated per part, scored before\n",
    "   use, more than one kept or why, three scored aggregates, a scored refine of an aggregate, a final aggregate or refine).\n",
    "5. The account comes from the records: node tools/check-got.mjs <folder> --ledger, word for word under \"What was actually done\";\n",
    "   a round is a pass with new thoughts generated and scored, a re-reading is called a re-reading.\n",
    "6. A shortfall is said, not hidden: the ledger lists unmet minimums first. A hypothesis carries \"Search: <folder>\" or\n",
    "   \"Not reached by a graph of thoughts: <what was done instead>\".",
);

/// The hook event the context is given for.
const EVENT: &str = "UserPromptSubmit";

/// The first words of the regex's first branch (`(?:graph|tree|forest)`).
const METHOD_HEADS: [&str; 3] = ["graph", "tree", "forest"];

/// The hook's work for one call: reads the call on standard input.
#[must_use]
pub fn entry(_ctx: &Context) -> Outcome {
    outcome_for(&input::read_stdin())
}

/// How the hook ends on one input. An input that is not JSON ends as the JavaScript's `catch` (exit 0, nothing
/// written). The note is written as `JSON.stringify(...) + '\n'`.
fn outcome_for(input: &Input) -> Outcome {
    match input {
        Input::Json(j) if names_method(&prompt_of(j)) => {
            let (_, json, _) = Outcome::context(EVENT, NOTE).parts();
            Outcome::Say(format!("{json}\n"))
        }
        Input::Json(_) | Input::Unreadable => Outcome::Pass,
    }
}

/// `String((j && j.prompt) || '')`: only an object has a `prompt`; a falsy prompt is the empty text.
fn prompt_of(j: &serde_json::Value) -> String {
    j.as_object()
        .and_then(|o| o.get("prompt"))
        .filter(|p| js::truthy(p))
        .map_or_else(String::new, js::to_string)
}

/// `METHOD_RE.test(text)`: some place in the text where a word starts (`\b` before a word character) and either
/// branch of the regex matches.
fn names_method(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let mut after_word = false;
    for (i, c) in chars.iter().enumerate() {
        if !after_word && chars.get(i..).is_some_and(branch_matches) {
            return true;
        }
        after_word = is_word(*c);
    }
    false
}

/// Either branch at the start of `s`: `(?:graph|tree|forest)[\s_-]+of[\s_-]+thoughts?\b` or
/// `graph[\s_-]+thinking\b`.
fn branch_matches(s: &[char]) -> bool {
    let first = METHOD_HEADS.iter().any(|head| {
        word_ci(s, head)
            .and_then(separators)
            .and_then(|r| word_ci(r, "of"))
            .and_then(separators)
            .and_then(|r| word_ci(r, "thought"))
            // `s?` then `\b`: after an `s` the boundary is tried, and giving the `s` back leaves `t` before `s`,
            // two word characters, so no boundary there either.
            .is_some_and(|r| ends_word(word_ci(r, "s").unwrap_or(r)))
    });
    first
        || word_ci(s, "graph")
            .and_then(separators)
            .and_then(|r| word_ci(r, "thinking"))
            .is_some_and(ends_word)
}

/// `s` after `word` matched with ASCII letters folded (`/i` without `u`), or `None`.
fn word_ci<'a>(mut s: &'a [char], word: &str) -> Option<&'a [char]> {
    for w in word.chars() {
        let (c, rest) = s.split_first()?;
        if !c.eq_ignore_ascii_case(&w) {
            return None;
        }
        s = rest;
    }
    Some(s)
}

/// `s` after `[\s_-]+`, or `None` when it does not start with one.
fn separators(s: &[char]) -> Option<&[char]> {
    let n = s
        .iter()
        .take_while(|c| **c == '_' || **c == '-' || js::is_space(**c))
        .count();
    if n == 0 { None } else { s.get(n..) }
}

/// `\b` after a word character: the text ends or the next character is not a word character.
fn ends_word(s: &[char]) -> bool {
    !s.first().is_some_and(|c| is_word(*c))
}

/// `\w` without the `u` flag: `[A-Za-z0-9_]`.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

#[cfg(test)]
mod tests {
    use super::{NOTE, outcome_for};
    use crate::shared::input;

    /// What `node .claude/hooks/got-reminder.mjs` wrote on standard output for each input that names the method
    /// (taken from the JavaScript hook's run, 2026-12-01).
    const JS_NOTE_OUT: &str = concat!(
        r##"{"hookSpecificOutput":{"hookEventName":"UserPromptSubmit","additionalContext":"The owner named the graph-of-thoughts method (r58-0027). Rule: docs/program/RESEARCH-METHOD-RULES-2026-11-25.md, last section. Run the method, in the open:\n1. Say first which parts of the method will be run and which cannot, and why; never a weaker form silently.\n2. GRAPH-PLAN.md in the search folder before the first thought: parts and dependencies, thoughts per part and by which\n   separate runs, the criteria sheet, how many kept, the combinations and by whom, the improvement loop and stop rule, the token budget.\n3. Every thought, score, selection and the final result is a line of thoughts.jsonl in that folder.\n4. The minimums are checked by script: node tools/check-got.mjs <folder> (two parts, three generated per part, scored before\n   use, more than one kept or why, three scored aggregates, a scored refine of an aggregate, a final aggregate or refine).\n5. The account comes from the records: node tools/check-got.mjs <folder> --ledger, word for word under \"What was actually done\";\n   a round is a pass with new thoughts generated and scored, a re-reading is called a re-reading.\n6. A shortfall is said, not hidden: the ledger lists unmet minimums first. A hypothesis carries \"Search: <folder>\" or\n   \"Not reached by a graph of thoughts: <what was done instead>\"."}}"##,
        "\n"
    );

    /// The call as the JavaScript test file builds it.
    fn payload(prompt: &str) -> String {
        serde_json::json!({ "hook_event_name": "UserPromptSubmit", "session_id": "s", "prompt": prompt }).to_string()
    }

    /// Exit code, standard output and standard error of the hook on raw input.
    fn run(raw: &str) -> (u8, String, String) {
        outcome_for(&input::parse(raw.as_bytes())).parts()
    }

    fn says_note(raw: &str) {
        assert_eq!(
            run(raw),
            (0, JS_NOTE_OUT.to_owned(), String::new()),
            "{raw}"
        );
    }

    fn says_nothing(raw: &str) {
        assert_eq!(run(raw), (0, String::new(), String::new()), "{raw}");
    }

    #[test]
    fn a_message_naming_the_method_gets_the_rule_as_context() {
        for p in [
            "run the model as a real Graph of Thought please",
            "do graph-of-thoughts on it",
            "GRAPH THINKING, not a drawing",
            "try a tree of thoughts",
            "a forest_of_thoughts would do",
        ] {
            says_note(&payload(p));
        }
        assert!(
            NOTE.contains("RESEARCH-METHOD-RULES-2026-11-25.md") && NOTE.contains("check-got.mjs")
        );
        assert!(NOTE.split('\n').count() <= 12, "at most twelve lines");
    }

    #[test]
    fn any_other_message_or_input_that_is_not_json_adds_nothing() {
        for p in [
            "plot the graph of the losses",
            "my thoughts on the tree model",
            "a knowledge graph thought through",
        ] {
            says_nothing(&payload(p));
        }
        says_nothing("{not json");
    }

    /// Edge cases of the regex and of `j && j.prompt`, each with the JavaScript hook's result on the same input.
    #[test]
    fn the_regex_edges_end_as_the_javascript_ends() {
        for p in [
            "graph of thought.",
            "graph\u{feff}of\u{3000}thoughts",
            "graph -_ \t of\nthoughts",
            "graph  thinking!",
            "\u{c4} graph of thoughtS",
            "\u{fb01} graph thinking",
            "tree of thought\u{212a}",
        ] {
            says_note(&payload(p));
        }
        for p in [
            "graph of thoughtss",
            "subgraph of thoughts",
            "graph of thoughts_x",
            "graph\u{85}of thoughts",
            "graphof thoughts",
            "graph thinkings",
            "x graph of thoughtsgraph thinking",
            "graph o\u{17f} thoughts",
        ] {
            says_nothing(&payload(p));
        }
        says_note(r#"{"prompt":["a","graph of thoughts"]}"#);
        for raw in [
            r#"{"prompt":0}"#,
            r#"["graph of thoughts"]"#,
            "null",
            r#""graph of thoughts""#,
            "",
        ] {
            says_nothing(raw);
        }
    }
}
