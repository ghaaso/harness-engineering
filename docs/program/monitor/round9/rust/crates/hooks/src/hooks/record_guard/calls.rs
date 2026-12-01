//! The record guard's git, PowerShell, inline code and question checks (unit `l3-record-guard-calls`): `gitCmd`,
//! `psCommand`, `psParams`, `splitArgs`, `execCalls`, `readScript`, `evalArg`, `checkCode` and `checkQuestions` of
//! the JavaScript, and the tool dispatch of its last lines, which `super::entry` calls.
//!
//! The JavaScript's regular expressions are matched here by small hand matchers over the text's characters (FM-26:
//! std only); each says which expression it stands for.
//!
//! Where the JavaScript throws an error that is no refusal (a `TypeError`, a `SyntaxError`), its hook lets the whole
//! call through; these functions give `None` there, so the reading of the rest of the command line goes on.

mod code;
mod git;
mod glob;
mod ps;
#[cfg(test)]
mod tests;

use super::protect::{self, Mode, Word};
use super::shell::host::Host;
use super::shell::judge::World;
use super::shell::{self, Dialect};
use super::{Call, Refusal};
use crate::shared::js;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// The language of inline code (`node -e`, `python -c`, `perl -e`, `ruby -e`, PowerShell's .NET calls).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    /// JavaScript run by node.
    #[default]
    Node,
    /// Python.
    Python,
    /// Perl.
    Perl,
    /// Ruby.
    Ruby,
    /// PowerShell's .NET file calls: the JavaScript's `'ps'`, whose string literals are read raw.
    DotNet,
}

/// Why a judging stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Halt {
    /// The command writes what may not be written.
    Refuse(Refusal),
    /// The JavaScript would throw an error that is no refusal here.
    Fault,
}

/// One step of a judging.
type Step<T> = Result<T, Halt>;

fn check(r: Option<Refusal>) -> Step<()> {
    r.map_or(Ok(()), |r| Err(Halt::Refuse(r)))
}

fn settle(s: Step<()>) -> Option<Refusal> {
    match s {
        Err(Halt::Refuse(r)) => Some(r),
        Ok(()) | Err(Halt::Fault) => None,
    }
}

/// The JavaScript's `gitCmd(args, cwd)`: the refusal for what a git command would write or restore, or `None`.
#[must_use]
pub fn git_cmd(call: &mut Call, args: &[Word], cwd: &Path) -> Option<Refusal> {
    settle(git::git_cmd(call, args, cwd))
}

/// The JavaScript's `psCommand(name, args, ctx, cwd, prev)` for one PowerShell command (cmdlet or alias).
#[must_use]
pub fn ps_command(call: &mut Call, name: &str, args: &[Word], cwd: &Path) -> Option<Refusal> {
    settle(ps::ps_command(call, name, args, cwd))
}

/// The JavaScript's `checkCode(code, cwd, lang)`: file calls with literal paths, and commands run, in inline code.
#[must_use]
pub fn check_code(call: &mut Call, code: &str, cwd: &Path, lang: Lang) -> Option<Refusal> {
    check_code_with(&mut Host, call, code, cwd, lang)
}

/// [`check_code`] with each write, and each command the code runs, judged by `world` (the owner guard's rules).
#[must_use]
pub(crate) fn check_code_with<W: World>(
    world: &mut W,
    call: &mut Call,
    code: &str,
    cwd: &Path,
    lang: Lang,
) -> Option<Refusal> {
    settle(code::check_code(world, call, code, cwd, lang))
}

/// The refusal of a question to the owner (r57-0001).
const QUESTION_WHY: &str = "record guard (r57-0001, CLAUDE.md rule 7): no design questions to the owner. A mechanism \
     comes from the recorded research, a parameter is computed from measurements, a missing fact is measured. Ask him \
     only for his word on an action (\"approve: ...\"), a token cap (\"cap: ...\") or a fact only he can read (\"fact: \
     ...\"): start each question with that kind and a colon. If it is a design choice, decide it from the library \
     (library/INDEX.md) and show him how the conclusion was reached (r57-0027).";

/// `String(q && q.question || '')`.
fn question_text(q: &Value) -> String {
    q.get("question")
        .filter(|v| js::truthy(v))
        .map(js::to_string)
        .unwrap_or_default()
}

/// `/^\s*(approve|cap|fact)\s*:/i`.
fn has_kind(text: &str) -> bool {
    let rest = text.trim_start_matches(js::is_space);
    ["approve", "cap", "fact"].iter().any(|k| {
        rest.get(..k.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(k))
            && rest
                .get(k.len()..)
                .is_some_and(|t| t.trim_start_matches(js::is_space).starts_with(':'))
    })
}

/// The whole text of the first question without a kind, when the JavaScript refuses the call: `None` when every
/// question has one, and when that first one is `null` (the JavaScript's `bad[0].question` then throws).
#[must_use]
pub(super) fn bad_question(tool_input: &Value) -> Option<String> {
    let qs = tool_input.get("questions").and_then(Value::as_array)?;
    let bad = qs.iter().find(|q| !has_kind(&question_text(q)))?;
    (!bad.is_null()).then(|| question_text(bad))
}

/// The JavaScript's `checkQuestions()`: the refusal for an AskUserQuestion call with this tool input, or `None`.
#[must_use]
pub fn check_questions(tool_input: &Value) -> Option<Refusal> {
    bad_question(tool_input).map(|q| Refusal {
        what: cut_utf16(&q, 80),
        why: QUESTION_WHY.to_owned(),
    })
}

/// The tool dispatch of the JavaScript's last lines: the file tools to `protect`, Bash and PowerShell to
/// `shell::judge_shell` in the matching [`Dialect`], AskUserQuestion to [`check_questions`].
#[must_use]
pub fn judge(call: &mut Call, tool_input: &Value, dialect: Dialect) -> Option<Refusal> {
    match call.tool.as_str() {
        "AskUserQuestion" => check_questions(tool_input),
        "Write" | "Edit" | "MultiEdit" | "NotebookEdit" => {
            protect::check_file_tool(call, tool_input)
        }
        "Bash" | "PowerShell" => {
            let cmd = tool_input
                .get("command")
                .filter(|v| js::truthy(v))
                .map(js::to_string)
                .unwrap_or_default();
            // `/journal/i`: without the `u` flag only ASCII letters fold
            call.names_journal = cmd.to_ascii_lowercase().contains("journal");
            let cwd = call.cwd.clone();
            shell::judge_shell(call, &cmd, dialect, &cwd, 0).or_else(|| {
                (dialect == Dialect::Ps)
                    .then(|| check_code(call, &cmd, &cwd, Lang::DotNet))
                    .flatten()
            })
        }
        _ => None,
    }
}

// ---- helpers the three families share ----

/// A word with no expansion, glob or quotes (the JavaScript's `word(v)`).
fn word(v: String) -> Word {
    Word {
        v,
        ..Word::default()
    }
}

/// `protect::hit` as a step.
fn hit(call: &mut Call, t: &Word, mode: Mode, cwd: &Path, verb: &str) -> Step<()> {
    check(protect::hit(call, t, mode, cwd, verb))
}

/// The JavaScript's `hitPath(p, mode, cwd, verb)`.
fn hit_path(call: &mut Call, p: &str, mode: Mode, cwd: &Path, verb: &str) -> Step<()> {
    hit(call, &word(p.to_owned()), mode, cwd, verb)
}

/// The JavaScript's `canonical(p, cwd)`: `None` for its `null`.
fn canonical(p: &str, cwd: &Path) -> Step<Option<PathBuf>> {
    if p.is_empty() || p.contains('\0') {
        return Ok(None);
    }
    match protect::canonical(p, cwd) {
        Ok(x) if x.as_os_str().is_empty() => Ok(None),
        Ok(x) => Ok(Some(x)),
        Err(r) => Err(Halt::Refuse(r)),
    }
}

/// `path.win32.join(a, b)` for a real path `a` the guard made: the two joined by `\`. `hit` makes the result real,
/// which normalises it as Node's `join` would.
fn join(a: &str, b: &str) -> String {
    if b.is_empty() {
        return a.to_owned();
    }
    if a.is_empty() {
        return b.to_owned();
    }
    if a.ends_with(['\\', '/']) {
        [a, b].concat()
    } else {
        [a, "\\", b].concat()
    }
}

/// The JavaScript's `operands(args, valued)` read as sh: the words that are not options; an option in `valued`
/// takes the next word.
fn operands(args: &[Word], valued: &[&str]) -> Vec<Word> {
    let mut out = Vec::new();
    let mut end = false;
    let mut k = 0usize;
    while let Some(a) = args.get(k) {
        k = k.saturating_add(1);
        if end || !a.v.starts_with('-') || a.v == "-" {
            out.push(a.clone());
            continue;
        }
        if a.v == "--" {
            end = true;
            continue;
        }
        if valued.contains(&a.v.as_str()) {
            k = k.saturating_add(1);
        }
    }
    out
}

/// The JavaScript's `optionsOf(args)`: the options before `--`.
fn options_of(args: &[Word]) -> Vec<String> {
    args.iter()
        .take_while(|a| a.v != "--")
        .filter(|a| a.v.starts_with('-') && a.v != "-")
        .map(|a| a.v.clone())
        .collect()
}

/// `/^-[a-zA-Z]*<ch>/`: an option whose leading letters hold `ch`.
fn letters_hold(o: &str, ch: char) -> bool {
    o.strip_prefix('-').is_some_and(|r| {
        r.chars()
            .take_while(char::is_ascii_alphabetic)
            .any(|c| c == ch)
    })
}

/// `String(s).slice(0, n)`: the first `n` UTF-16 units.
fn cut_utf16(s: &str, n: usize) -> String {
    let u = js::utf16(s);
    String::from_utf16_lossy(u.get(..n).unwrap_or(&u))
}

/// The lexer's mark around a variable's name in a word.
const MARK: char = '\u{1}';

/// The JavaScript's `dynRefusal(what)`: a write the guard cannot place, in a command that names the journal.
fn dyn_refusal(what: &str) -> Refusal {
    let mut shown = String::with_capacity(what.len());
    let mut rest = what;
    while let Some(start) = rest.find(MARK) {
        let after = rest.get(start.saturating_add(1)..).unwrap_or_default();
        let Some(end) = after.find(MARK) else { break };
        shown.push_str(rest.get(..start).unwrap_or_default());
        shown.push('$');
        shown.push_str(after.get(..end).unwrap_or_default());
        rest = after.get(end.saturating_add(1)..).unwrap_or_default();
    }
    shown.push_str(rest);
    Refusal {
        what: cut_utf16(what, 120),
        why: format!(
            "record guard (library/README.md rule 1, r57-0056): this command names the journal and writes to {}, \
             a path the guard cannot read, so whether it writes under library/journal/ cannot be told. Records are \
             added only through node tools/journal.mjs; write anything else to a literal path.",
            cut_utf16(&shown, 120)
        ),
    }
}
