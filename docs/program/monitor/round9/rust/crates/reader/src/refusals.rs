//! What a session spent and what stopped it (ts-S5, R-097, R-098): its tokens counted once per message, the cap a record
//! states, the calls a hook refused with the hook's own words and what came next, its commits and its test runs, and
//! the plan's meter as the last session that read it saw it.
//!
//! Everything here is read from the session's own file, which every Claude Code writes, for anyone's hooks: a refusal is
//! the block's own record (`toolDenialKind` with a hook as its source, or a `stop_hook_summary` whose `hookErrors` are not
//! failures), and the hook is named from the command the record gives, whatever its language or file ending. Hook logs
//! add refusals only where a repository keeps them. A source that is absent gives "not known" with its reason.

use crate::cache::{Dec, Enc};
use crate::js::{self, display, get, truthy};
use crate::model::{HookLine, Place, SnapSession};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use truth::said::{Cap, CheckRun, Commit, Meter, MeterWindow, NextTry, Refusal, RefusalFrom};
use truth::{Known, Rule, Source, Why};

/// The most of a hook's words kept, in UTF-16 units.
const WORDS_UNITS: usize = 4_000;
/// The most of a command or a call's description kept, in UTF-16 units.
const WHAT_UNITS: usize = 200;
/// The calls kept after a refusal as its next try, at most: the first of them that is not refused too is the next try.
const CANDIDATES: usize = 8;
/// A refusal in a hook's log and one in the transcript this close (ms), of the same session and hook, are one refusal.
pub const SAME_REFUSAL_MS: f64 = 5_000.0;
/// A day in ms: the page's refusals are those of the sessions on show and those of the day before the read.
const DAY_MS: f64 = 86_400_000.0;

/// What the read keeps of one file for this unit, in the order the file gives it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ran {
    pub refusals: Vec<RawRefusal>,
    pub commits: Vec<RawCommit>,
    pub checks: Vec<RawCheck>,
    /// The last reading of the plan's meter the file holds.
    pub meter: Option<RawMeter>,
    /// Each message's id, time (epoch ms) and tokens, once per id (`Fold::finish` makes it from the fold's own count).
    pub msg_tokens: Vec<MsgTokens>,
    /// The file continues another session's (a fork or a clear): the messages it shares with that file are that file's.
    pub derived: bool,
}

/// One message's tokens: input, cache writes, cache reads and output, as its `usage` gives them.
#[derive(Debug, Clone, PartialEq)]
pub struct MsgTokens {
    pub id: String,
    pub ms: f64,
    pub tokens: f64,
}

/// A refused call (or a refused stop) as the transcript records it.
#[derive(Debug, Clone, PartialEq)]
pub struct RawRefusal {
    pub ms: f64,
    /// The hook, named from the command its record gives (`settings_hooks::hook_name`); `a <event> hook` when the record
    /// gives no command.
    pub hook: String,
    /// The hook's own words; empty when the record holds none.
    pub words: String,
    /// The tool whose call was refused (`Agent`, `Bash`, ...), or `Stop` for a refused stop.
    pub tool: String,
    /// The refused call's id; empty for a stop.
    pub call: String,
    pub place: Place,
    /// The calls of the same tool made after it, at most [`CANDIDATES`], less those refused in turn.
    pub cands: Vec<Cand>,
    /// For a refused stop: the next stop the same hook let through (time, what).
    pub next: Option<(f64, String)>,
}

/// A call made after a refusal, of the same tool.
#[derive(Debug, Clone, PartialEq)]
pub struct Cand {
    pub id: String,
    pub ms: f64,
    pub what: String,
}

/// A commit a shell call made, with the line its result was read on.
#[derive(Debug, Clone, PartialEq)]
pub struct RawCommit {
    pub ms: f64,
    pub hash: String,
    pub message: String,
    pub place: Place,
}

/// A test or check a shell call ran: `passed` is its result's word (`is_error`), `None` while no result is read or
/// when the result says the command went on in the background.
#[derive(Debug, Clone, PartialEq)]
pub struct RawCheck {
    pub ms: f64,
    pub command: String,
    pub passed: Option<bool>,
    pub place: Place,
}

/// One reading of the plan's meter (`get_usage`'s result): when, its windows, the line it was read on.
#[derive(Debug, Clone, PartialEq)]
pub struct RawMeter {
    pub ms: f64,
    pub windows: Vec<MeterWindow>,
    pub place: Place,
}

/// What a shell call waits for in its result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellWait {
    /// A `git commit`: its result prints the commit.
    Commit,
    /// A test or check: the index of its entry in [`Ran::checks`].
    Check(usize),
}

// ---- reading the lines of a transcript (called by `transcript::Fold`) ------------------------------------------------

/// The text of a tool result's `content`: a string, or the texts of a list joined.
fn result_text(c: &Value) -> String {
    match get(c, "content") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|x| js::text(get(x, "text")))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// `[command]: words` as a hook's record gives it: the command and the words; none when the text has no brackets.
fn command_and_words(text: &str) -> Option<(&str, &str)> {
    let (_, rest) = text.split_once('[')?;
    let (command, words) = rest.split_once("]: ").or_else(|| rest.split_once(']'))?;
    Some((command.trim(), js::trim(words)))
}

/// The hook a command runs, named as the settings name it.
fn hook_of(command: &str) -> String {
    crate::settings_hooks::hook_name(command)
}

/// The words, kept to [`WORDS_UNITS`].
fn kept(words: &str) -> String {
    js::slice16(js::trim(words), WORDS_UNITS)
}

/// What a call did, in its own words: an `Agent` call's description, a shell call's first line, else nothing.
#[must_use]
pub fn what_of(input: &Value) -> String {
    let text = js::text(get(input, "description"))
        .filter(|s| !s.is_empty())
        .or_else(|| js::text(get(input, "command")))
        .unwrap_or("");
    js::slice16(js::trim(text.lines().next().unwrap_or("")), WHAT_UNITS)
}

impl Ran {
    /// A user line the hook refused a call on: `toolDenialKind` with a hook as the decision's source. Its tool result
    /// reads `<Event>:<Tool> hook error: [<command>]: <words>`.
    pub fn denial(&mut self, o: &Value, ms: f64, place: &Place) {
        if js::path(o, &["permissionDecision", "source"]).and_then(Value::as_str) != Some("hook") {
            return;
        }
        let content = js::path(o, &["message", "content"]).and_then(Value::as_array);
        for c in content.into_iter().flatten() {
            if js::text(get(c, "type")) != Some("tool_result") {
                continue;
            }
            let text = result_text(c);
            let head = text.split_once(" hook error").map_or("", |(h, _)| h);
            let (event, tool) = head.split_once(':').unwrap_or((head, ""));
            let (hook, words) = command_and_words(&text).map_or_else(
                || (format!("a {} hook", js::trim(event)), js::trim(&text)),
                |(command, words)| (hook_of(command), words),
            );
            let call = display(get(c, "tool_use_id"));
            // a call kept as the next try of an earlier refusal is not one, when it is refused in turn
            for r in &mut self.refusals {
                r.cands.retain(|x| x.id != call);
            }
            self.refusals.push(RawRefusal {
                ms,
                hook,
                words: kept(words),
                tool: js::trim(tool).to_string(),
                call,
                place: place.clone(),
                cands: Vec::new(),
                next: None,
            });
        }
    }

    /// A `stop_hook_summary`: each of its `hookErrors` that `failedHookErrorIndexes` does not list is a stop the hook
    /// refused (a record without that list does not tell a refusal from a failure, and gives none). A refused stop whose
    /// hook lets this stop through has this stop as its next try.
    pub fn stop_summary(&mut self, o: &Value, ms: f64, place: &Place) {
        let Some(failed) = get(o, "failedHookErrorIndexes").and_then(Value::as_array) else {
            return;
        };
        let failed: HashSet<u64> = failed.iter().filter_map(Value::as_u64).collect();
        let errors = get(o, "hookErrors").and_then(Value::as_array);
        let blocks: Vec<(String, String)> = errors
            .into_iter()
            .flatten()
            .enumerate()
            .filter(|(k, _)| !failed.contains(&u64::try_from(*k).unwrap_or(u64::MAX)))
            .map(|(_, e)| {
                let text = display(Some(e));
                command_and_words(&text).map_or_else(
                    || ("a Stop hook".to_string(), kept(&text)),
                    |(command, words)| (hook_of(command), kept(words)),
                )
            })
            .collect();
        for r in &mut self.refusals {
            if r.tool == "Stop" && r.next.is_none() && !blocks.iter().any(|(h, _)| *h == r.hook) {
                r.next = Some((ms, "the next stop was let through".to_string()));
            }
        }
        for (hook, words) in blocks {
            self.refusals.push(RawRefusal {
                ms,
                hook,
                words,
                tool: "Stop".to_string(),
                call: String::new(),
                place: place.clone(),
                cands: Vec::new(),
                next: None,
            });
        }
    }

    /// A tool call: kept as the next try of each earlier refusal of the same tool that has room for one.
    pub fn call(&mut self, name: &str, id: &str, input: &Value, ms: f64) {
        for r in &mut self.refusals {
            if r.tool == name && r.call != id && r.cands.len() < CANDIDATES {
                r.cands.push(Cand {
                    id: id.to_string(),
                    ms,
                    what: what_of(input),
                });
            }
        }
    }

    /// A shell call: what its result is waited for, when it commits or runs a test or check.
    pub fn shell(&mut self, command: &str, ms: f64, place: &Place) -> Option<ShellWait> {
        if is_commit(command) {
            return Some(ShellWait::Commit);
        }
        if is_check(command) {
            self.checks.push(RawCheck {
                ms,
                command: js::slice16(js::trim(command), WHAT_UNITS),
                passed: None,
                place: place.clone(),
            });
            return Some(ShellWait::Check(self.checks.len().saturating_sub(1)));
        }
        None
    }

    /// The result of a shell call waited for.
    pub fn shell_result(&mut self, wait: ShellWait, c: &Value, ms: f64, place: &Place) {
        let failed = truthy(get(c, "is_error"));
        let text = result_text(c);
        match wait {
            ShellWait::Commit => {
                if !failed && let Some((hash, message)) = commit_in(&text) {
                    self.commits.push(RawCommit {
                        ms,
                        hash,
                        message,
                        place: place.clone(),
                    });
                }
            }
            ShellWait::Check(k) => {
                if let Some(x) = self.checks.get_mut(k) {
                    x.passed = if text.contains("running in background") {
                        None
                    } else {
                        Some(!failed)
                    };
                    x.place = place.clone();
                }
            }
        }
    }

    /// The result of a `get_usage` call: the plan's windows as it read them. A result that is not the meter's JSON is
    /// no reading.
    pub fn usage_result(&mut self, c: &Value, ms: f64, place: &Place) {
        let Ok(v) = serde_json::from_str::<Value>(&result_text(c)) else {
            return;
        };
        let Some(list) = js::path(&v, &["plan", "windows"]).and_then(Value::as_array) else {
            return;
        };
        let windows = list
            .iter()
            .map(|w| MeterWindow {
                label: js::display_or_empty(get(w, "label")),
                percent_used: js::num(get(w, "percentUsed")),
                resets: js::text(get(w, "resetsAt"))
                    .or_else(|| js::text(get(w, "resetsIn")))
                    .unwrap_or("")
                    .to_string(),
            })
            .collect();
        self.meter = Some(RawMeter {
            ms,
            windows,
            place: place.clone(),
        });
    }

    /// This file's facts joined with another file's of the same session (a helper's): lists in time order, the later
    /// meter.
    pub fn join(&mut self, other: &Self) {
        self.refusals.extend(other.refusals.iter().cloned());
        self.commits.extend(other.commits.iter().cloned());
        self.checks.extend(other.checks.iter().cloned());
        self.msg_tokens.extend(other.msg_tokens.iter().cloned());
        self.derived = self.derived || other.derived;
        if let Some(m) = &other.meter
            && self.meter.as_ref().is_none_or(|x| x.ms < m.ms)
        {
            self.meter = Some(m.clone());
        }
        self.refusals.sort_by(|a, b| a.ms.total_cmp(&b.ms));
        self.commits.sort_by(|a, b| a.ms.total_cmp(&b.ms));
        self.checks.sort_by(|a, b| a.ms.total_cmp(&b.ms));
    }
}

/// Whether a command makes a commit (`git commit`, `git -c x commit`), in any of its parts.
fn is_commit(command: &str) -> bool {
    command
        .split(['\n', ';', '|', '&'])
        .map(|part| part.split_whitespace().collect::<Vec<_>>())
        .any(|words| {
            let git = words.iter().position(|w| {
                let w = w.trim_matches(['"', '\'']);
                w == "git" || w.ends_with("/git") || w.ends_with("git.exe")
            });
            git.is_some_and(|k| {
                words
                    .get(k.saturating_add(1)..)
                    .is_some_and(|rest| rest.contains(&"commit"))
            })
        })
}

/// The commands that run tests or checks, as their tools are called.
const CHECKS: [&str; 16] = [
    "cargo test",
    "cargo clippy",
    "cargo check",
    "cargo nextest",
    "cargo fmt --all --check",
    "npm test",
    "npm run test",
    "pnpm test",
    "yarn test",
    "node --test",
    "pytest",
    "go test",
    "dotnet test",
    "mvn test",
    "gradle test",
    "checks/run.mjs",
];

/// Whether a command runs a test or a check.
fn is_check(command: &str) -> bool {
    let c = command.replace('\\', "/");
    CHECKS.iter().any(|k| c.contains(k))
}

/// The commit a `git commit` result prints: `[branch hash] message` (or `[branch (root-commit) hash] message`).
fn commit_in(text: &str) -> Option<(String, String)> {
    text.lines().find_map(|line| {
        let rest = line.trim_start().strip_prefix('[')?;
        let (inside, message) = rest.split_once("] ")?;
        let hash = inside.split_whitespace().last()?;
        let hex = (7..=40).contains(&hash.len()) && hash.chars().all(|c| c.is_ascii_hexdigit());
        hex.then(|| (hash.to_string(), message.trim().to_string()))
    })
}

// ---- the token cap a record states ------------------------------------------------------------------------------------

/// A number with its unit as a record writes it (`13.2 M`, `110M`, `500 K`): tokens.
fn tokens_of(number: &str, unit: &str) -> Option<f64> {
    let n: f64 = number.replace(',', "").parse().ok()?;
    let scale = match unit.to_ascii_lowercase().as_str() {
        "m" | "million" => 1.0e6,
        "k" | "thousand" => 1.0e3,
        _ => return None,
    };
    (n.is_finite() && n > 0.0).then_some(n * scale)
}

/// A word with its leading and trailing punctuation taken off.
fn bare(w: &str) -> &str {
    w.trim_matches(|c: char| !c.is_alphanumeric() && c != '.')
        .trim_end_matches('.')
}

/// The amount at the words from `k` on: `13.2 M` (two words) or `110M` (one), and how many words it takes.
fn amount_at(words: &[&str], k: usize) -> Option<(f64, usize)> {
    let first = bare(words.get(k)?);
    let split = first
        .char_indices()
        .find(|(_, c)| c.is_ascii_alphabetic())
        .map(|(i, _)| i);
    if let Some(i) = split.filter(|i| *i > 0) {
        let (n, u) = (first.get(..i)?, first.get(i..)?);
        return tokens_of(n, u).map(|t| (t, 1));
    }
    let unit = bare(words.get(k.saturating_add(1))?);
    tokens_of(first, unit).map(|t| (t, 2))
}

/// The words from `from` to `to` (not included) as the text gives them, without a closing mark.
fn quote(words: &[&str], from: usize, to: usize) -> String {
    words
        .get(from..to)
        .map(|w| w.join(" "))
        .unwrap_or_default()
        .trim_end_matches(['.', ',', ';', ':', ')'])
        .to_string()
}

/// The first cap a text states, with the words that state it: `token limit 13.2 M`, or `110 M cap` (`110M token cap`).
#[must_use]
pub fn cap_in(text: &str) -> Option<Cap> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let lower = |k: usize| words.get(k).map(|w| bare(w).to_ascii_lowercase());
    for k in 0..words.len() {
        let w = lower(k).unwrap_or_default();
        if w == "token" && lower(k.saturating_add(1)).as_deref() == Some("limit") {
            let at = k.saturating_add(2);
            if let Some((tokens, n)) = amount_at(&words, at) {
                return Some(Cap {
                    tokens,
                    quote: quote(&words, k, at.saturating_add(n)),
                });
            }
        }
        if w == "cap" && k > 0 {
            // `110 M cap`, `110M cap`, `110 M token cap`
            let end = if lower(k.saturating_sub(1)).as_deref() == Some("token") {
                k.saturating_sub(1)
            } else {
                k
            };
            for n in [2usize, 1] {
                let Some(from) = end.checked_sub(n) else {
                    continue;
                };
                if let Some((tokens, _)) = amount_at(&words, from).filter(|(_, used)| *used == n) {
                    return Some(Cap {
                        tokens,
                        quote: quote(&words, from, k.saturating_add(1)),
                    });
                }
            }
        }
    }
    None
}

/// A session's cap, where a record of it states one, quoted: its first message (a brief), then its reports newest
/// first, then his last message to it. `briefs` tells whether any session of the read states a cap: when none does,
/// the source is absent (no set-up that writes caps), else this session's records simply state none.
#[must_use]
pub fn cap_of(s: &SnapSession, briefs: bool) -> Known<Cap> {
    let first = s
        .said
        .first
        .as_ref()
        .and_then(|m| Some((cap_in(&m.text)?, m.place.clone()?)));
    let reports = || {
        s.wraps
            .iter()
            .rev()
            .find_map(|w| Some((cap_in(&w.text)?, w.place.clone()?)))
    };
    let last = || {
        s.said
            .last_human
            .as_ref()
            .and_then(|m| Some((cap_in(&m.text)?, m.place.clone()?)))
    };
    match first.or_else(reports).or_else(last) {
        Some((cap, place)) => Known::recorded(cap, place),
        None if briefs => Known::not_known(Why::NoRecord),
        None => Known::not_known(Why::SourceAbsent {
            source: Source::Briefs,
        }),
    }
}

/// Whether a session states a cap anywhere `cap_of` looks.
#[must_use]
pub fn states_a_cap(s: &SnapSession) -> bool {
    cap_of(s, true).is_known()
}

// ---- the page's facts --------------------------------------------------------------------------------------------------

/// Each session's own tokens and message count, and every message once with its time and tokens (`owned`).
type Owned<'a> = (Vec<(f64, usize)>, HashMap<&'a str, (f64, f64)>);

/// Whether the read counted any message of the session's file: without one, its file gave no record to count from.
fn has_records(s: &SnapSession) -> bool {
    !s.ran.msg_tokens.is_empty()
}

/// Each message's tokens, counted once over the read: a message id belongs to the first session (in the read's order)
/// whose files hold it, so a side chat's or a fork's copy of earlier messages adds nothing. Gives each session's own
/// count and how many messages it owns (in the order of `sessions`), and every message once with its time and tokens.
fn owned(sessions: &[SnapSession]) -> Owned<'_> {
    let mut seen: HashMap<&str, (f64, f64)> = HashMap::new();
    // a file that continues another is taken after those that do not: a copy of a message is never its owner
    let mut order: Vec<usize> = (0..sessions.len()).collect();
    order.sort_by_key(|k| sessions.get(*k).is_some_and(|s| s.ran.derived));
    let mut own = vec![(0.0, 0usize); sessions.len()];
    for k in order {
        let (Some(s), Some(slot)) = (sessions.get(k), own.get_mut(k)) else {
            continue;
        };
        for m in &s.ran.msg_tokens {
            if !seen.contains_key(m.id.as_str()) {
                seen.insert(m.id.as_str(), (m.ms, m.tokens));
                slot.0 += m.tokens;
                slot.1 = slot.1.saturating_add(1);
            }
        }
    }
    (own, seen)
}

/// The tokens of each session's tree: its own and those of every session under it (by the launch records), each
/// message counted once over the read. Not known for a session with no message counted under it.
#[must_use]
pub fn tree_tokens(sessions: &[SnapSession]) -> HashMap<String, Known<f64>> {
    let (own, _) = owned(sessions);
    let mut children: HashMap<&str, Vec<usize>> = HashMap::new();
    for (k, s) in sessions.iter().enumerate() {
        if !s.parent.is_empty() && s.parent != s.id {
            children.entry(s.parent.as_str()).or_default().push(k);
        }
    }
    sessions
        .iter()
        .enumerate()
        .map(|(k, s)| {
            let mut sum = 0.0;
            let mut n = 0usize;
            let mut stack = vec![k];
            let mut visited: HashSet<usize> = HashSet::new();
            while let Some(i) = stack.pop() {
                if !visited.insert(i) {
                    continue;
                }
                if let Some((t, c)) = own.get(i) {
                    sum += t;
                    n = n.saturating_add(*c);
                }
                if let Some(kids) = sessions.get(i).and_then(|x| children.get(x.id.as_str())) {
                    stack.extend(kids.iter().copied());
                }
            }
            let known = if n == 0 {
                Known::not_known(Why::NoRecord)
            } else {
                Known::worked_out(sum, Rule::CountedFromFacts)
            };
            (s.id.clone(), known)
        })
        .collect()
}

/// The tokens of every session of the read in the day before `made`, each message counted once.
#[must_use]
pub fn tokens_24h(sessions: &[SnapSession], made: f64) -> Known<f64> {
    let (_, seen) = owned(sessions);
    if seen.is_empty() {
        return Known::not_known(Why::NoRecord);
    }
    let sum = seen
        .values()
        .filter(|(ms, _)| *ms <= made && *ms > made - DAY_MS)
        .map(|(_, t)| t)
        .sum();
    Known::worked_out(sum, Rule::CountedFromFacts)
}

/// A session's commits, from its shell calls and their results (its helpers' with them). Not known when its file
/// gave no message.
#[must_use]
pub fn commits_of(s: &SnapSession) -> Known<Vec<Commit>> {
    if !has_records(s) {
        return Known::not_known(Why::NoRecord);
    }
    Known::worked_out(
        s.ran
            .commits
            .iter()
            .map(|c| Commit {
                ms: c.ms,
                hash: c.hash.clone(),
                message: c.message.clone(),
            })
            .collect(),
        Rule::CountedFromFacts,
    )
}

/// A session's tests and checks, each with its result as recorded or not known. Not known when its file gave no
/// message.
#[must_use]
pub fn checks_of(s: &SnapSession) -> Known<Vec<CheckRun>> {
    if !has_records(s) {
        return Known::not_known(Why::NoRecord);
    }
    Known::worked_out(
        s.ran
            .checks
            .iter()
            .map(|c| CheckRun {
                ms: c.ms,
                command: c.command.clone(),
                passed: c.passed.map_or_else(
                    || Known::not_known(Why::NoRecord),
                    |p| Known::recorded(p, c.place.clone()),
                ),
            })
            .collect(),
        Rule::CountedFromFacts,
    )
}

/// The plan's meter: the last reading any session of the read made. Without the desktop app's tools in the read the
/// source is absent.
#[must_use]
pub fn meter_of(sessions: &[SnapSession], app_tools: bool) -> Known<Meter> {
    let last = sessions
        .iter()
        .filter_map(|s| s.ran.meter.as_ref().map(|m| (s, m)))
        .max_by(|a, b| a.1.ms.total_cmp(&b.1.ms));
    match last {
        Some((s, m)) => Known::recorded(
            Meter {
                read_ms: m.ms,
                session: s.id.clone(),
                windows: m.windows.clone(),
            },
            m.place.clone(),
        ),
        None if app_tools => Known::not_known(Why::NoRecord),
        None => Known::not_known(Why::SourceAbsent {
            source: Source::AppTools,
        }),
    }
}

/// The next try of a refusal the transcript records: for a stop, the next stop its hook let through; for a call, the
/// first later call of the same tool that was not refused in turn.
fn next_of(r: &RawRefusal) -> Known<NextTry> {
    let next = r
        .next
        .clone()
        .or_else(|| r.cands.first().map(|c| (c.ms, c.what.clone())));
    next.map_or_else(
        || Known::not_known(Why::NoRecord),
        |(ms, what)| {
            let what = if what.is_empty() {
                r.tool.clone()
            } else {
                what
            };
            Known::worked_out(NextTry { ms, what }, Rule::NextAllowedCall)
        },
    )
}

/// A hook log's refusal as the page gives it: its words where the line has them, and the next line of the same log
/// and session that let a call through.
fn log_refusal(h: &HookLine, hooks: &[HookLine], made: f64) -> Refusal {
    let name = h.part.strip_prefix("hook:").unwrap_or(&h.part);
    let next = hooks
        .iter()
        .filter(|x| x.log == h.log && x.session == h.session && x.result == "passed" && x.ms > h.ms)
        .min_by(|a, b| a.ms.total_cmp(&b.ms));
    Refusal {
        session: h.session.clone(),
        ms: h.ms,
        hook: name.to_string(),
        words: if h.words.is_empty() {
            Known::not_known(Why::NoRecord)
        } else {
            Known::recorded(
                h.words.clone(),
                Place::Read {
                    source: format!("hook log {}, the line at byte {}", h.log, h.off),
                    at_ms: made,
                },
            )
        },
        next: next.map_or_else(
            || Known::not_known(Why::NoRecord),
            |x| {
                let what = if x.what.is_empty() {
                    format!("{name} let the next call through")
                } else {
                    x.what.clone()
                };
                Known::worked_out(NextTry { ms: x.ms, what }, Rule::NextAllowedCall)
            },
        ),
        from: RefusalFrom::HookLog,
    }
}

/// Every refused call of the sessions on show and of the day before `made`: from each session's file (its helpers'
/// with it) for anyone's hooks, and from hook logs where a repository keeps them. A log's refusal that the transcript
/// records too (the same call, or the same session and hook within [`SAME_REFUSAL_MS`]) is one refusal, the
/// transcript's. Not known when no session of the read gave a message.
#[must_use]
pub fn refusals_of(
    sessions: &[SnapSession],
    shown: &HashSet<&str>,
    hooks: &[HookLine],
    made: f64,
) -> Known<Vec<Refusal>> {
    if !sessions.iter().any(has_records) {
        return Known::not_known(Why::NoRecord);
    }
    let wanted = |id: &str, ms: f64| shown.contains(id) || ms > made - DAY_MS;
    let mut out: Vec<Refusal> = Vec::new();
    for s in sessions {
        for r in s.ran.refusals.iter().filter(|r| wanted(&s.id, r.ms)) {
            out.push(Refusal {
                session: s.id.clone(),
                ms: r.ms,
                hook: r.hook.clone(),
                words: if r.words.is_empty() {
                    Known::not_known(Why::NoRecord)
                } else {
                    Known::recorded(r.words.clone(), r.place.clone())
                },
                next: next_of(r),
                from: RefusalFrom::Transcript,
            });
        }
    }
    let by_id: HashMap<&str, &SnapSession> = sessions.iter().map(|s| (s.id.as_str(), s)).collect();
    for h in hooks.iter().filter(|h| h.result == "refused") {
        let Some(s) = by_id.get(h.session.as_str()) else {
            continue;
        };
        let name = h.part.strip_prefix("hook:").unwrap_or(&h.part);
        let same = s.ran.refusals.iter().any(|r| {
            (!h.tu.is_empty() && r.call == h.tu)
                || (r.hook == name && (r.ms - h.ms).abs() <= SAME_REFUSAL_MS)
        });
        if !same && wanted(&h.session, h.ms) {
            out.push(log_refusal(h, hooks, made));
        }
    }
    out.sort_by(|a, b| a.ms.total_cmp(&b.ms));
    Known::worked_out(out, Rule::CountedFromFacts)
}

/// The words a hook's log line gives for its decision: `why`, `reason` or `message`, else what it `found`.
#[must_use]
pub fn log_words(line: &Value) -> String {
    let said = ["why", "reason", "message"]
        .iter()
        .find_map(|k| js::text(get(line, k)).filter(|s| !s.is_empty()));
    match said {
        Some(s) => kept(s),
        None => get(line, "found")
            .filter(|v| truthy(Some(v)))
            .map_or_else(String::new, |v| kept(&format!("found {v}"))),
    }
}

// ---- the cache file: written and read back field by field, in this order --------------------------------------------

fn put_place(e: &mut Enc, p: &Place) {
    e.opt_str(serde_json::to_string(p).ok().as_deref());
}

fn take_place(d: &mut Dec<'_>) -> Option<Place> {
    serde_json::from_str(&d.opt_str()??).ok()
}

/// Writes what [`Ran`] keeps of a file (its `msg_tokens` are made by the fold, not kept).
pub(crate) fn put_ran(e: &mut Enc, r: &Ran) {
    e.len(r.refusals.len());
    for x in &r.refusals {
        e.f64(x.ms);
        e.str(&x.hook);
        e.str(&x.words);
        e.str(&x.tool);
        e.str(&x.call);
        put_place(e, &x.place);
        e.len(x.cands.len());
        for c in &x.cands {
            e.str(&c.id);
            e.f64(c.ms);
            e.str(&c.what);
        }
        e.bool(x.next.is_some());
        if let Some((ms, what)) = &x.next {
            e.f64(*ms);
            e.str(what);
        }
    }
    e.len(r.commits.len());
    for c in &r.commits {
        e.f64(c.ms);
        e.str(&c.hash);
        e.str(&c.message);
        put_place(e, &c.place);
    }
    e.len(r.checks.len());
    for c in &r.checks {
        e.f64(c.ms);
        e.str(&c.command);
        e.len(match c.passed {
            None => 0,
            Some(false) => 1,
            Some(true) => 2,
        });
        put_place(e, &c.place);
    }
    e.bool(r.derived);
    e.bool(r.meter.is_some());
    if let Some(m) = &r.meter {
        e.f64(m.ms);
        e.len(m.windows.len());
        for w in &m.windows {
            e.str(&w.label);
            e.f64(w.percent_used);
            e.str(&w.resets);
        }
        put_place(e, &m.place);
    }
}

/// Reads back what [`put_ran`] wrote.
pub(crate) fn take_ran(d: &mut Dec<'_>) -> Option<Ran> {
    let refusals = d.list(|d| {
        Some(RawRefusal {
            ms: d.f64()?,
            hook: d.str()?,
            words: d.str()?,
            tool: d.str()?,
            call: d.str()?,
            place: take_place(d)?,
            cands: d.list(|d| {
                Some(Cand {
                    id: d.str()?,
                    ms: d.f64()?,
                    what: d.str()?,
                })
            })?,
            next: if d.bool()? {
                Some((d.f64()?, d.str()?))
            } else {
                None
            },
        })
    })?;
    let commits = d.list(|d| {
        Some(RawCommit {
            ms: d.f64()?,
            hash: d.str()?,
            message: d.str()?,
            place: take_place(d)?,
        })
    })?;
    let checks = d.list(|d| {
        Some(RawCheck {
            ms: d.f64()?,
            command: d.str()?,
            passed: match d.len()? {
                0 => None,
                1 => Some(false),
                _ => Some(true),
            },
            place: take_place(d)?,
        })
    })?;
    let derived = d.bool()?;
    let meter = if d.bool()? {
        Some(RawMeter {
            ms: d.f64()?,
            windows: d.list(|d| {
                Some(MeterWindow {
                    label: d.str()?,
                    percent_used: d.f64()?,
                    resets: d.str()?,
                })
            })?,
            place: take_place(d)?,
        })
    } else {
        None
    };
    Some(Ran {
        refusals,
        commits,
        checks,
        meter,
        msg_tokens: Vec::new(),
        derived,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn at(line: u64) -> Place {
        Place::SessionLine {
            file: "a.jsonl".to_string(),
            line,
        }
    }

    #[test]
    fn a_brief_states_its_cap_as_a_token_limit() {
        let cap = cap_in("Deliverable: x. token limit 13.2 M (expected about 8 M, basis r57-0173)");
        assert_eq!(
            cap,
            Some(Cap {
                tokens: 13.2e6,
                quote: "token limit 13.2 M".to_string()
            })
        );
    }

    #[test]
    fn a_session_states_a_cap_in_its_own_words() {
        let cap = cap_in("The tree stays under your 110 M cap, at 98.1 M.");
        assert_eq!(
            cap,
            Some(Cap {
                tokens: 110.0e6,
                quote: "110 M cap".to_string()
            })
        );
    }

    #[test]
    fn a_text_with_no_cap_states_none() {
        assert_eq!(
            cap_in("We capped the list at 4 items; 30 M tokens spent."),
            None
        );
    }

    #[test]
    fn a_commit_result_gives_its_hash_and_message() {
        assert_eq!(
            commit_in("[bilal/build d3efcb77] Session tool repair: go on\n 3 files changed"),
            Some((
                "d3efcb77".to_string(),
                "Session tool repair: go on".to_string()
            ))
        );
    }

    #[test]
    fn a_git_commit_behind_options_is_a_commit_and_a_log_is_not() {
        assert_eq!(
            (
                is_commit("cd x && git -c core.longpaths=true commit -F msg.txt"),
                is_commit("git log --oneline -3 && echo commit")
            ),
            (true, false)
        );
    }

    #[test]
    fn a_refused_stop_whose_hook_lets_the_next_stop_through_has_that_as_its_next_try() {
        let mut r = Ran::default();
        r.stop_summary(
            &json!({"hookErrors": ["[node \"x/owner-report.mjs\"]: Rewrite it in plain words.\n"],
                    "failedHookErrorIndexes": []}),
            1_000.0,
            &at(1),
        );
        r.stop_summary(
            &json!({"hookErrors": [], "failedHookErrorIndexes": []}),
            31_000.0,
            &at(2),
        );
        let got = r
            .refusals
            .iter()
            .map(|x| (x.hook.as_str(), x.words.as_str(), x.next.clone()))
            .collect::<Vec<_>>();
        assert_eq!(
            got,
            [(
                "owner-report",
                "Rewrite it in plain words.",
                Some((31_000.0, "the next stop was let through".to_string()))
            )]
        );
    }

    #[test]
    fn a_failed_hook_in_a_stop_summary_is_no_refusal() {
        let mut r = Ran::default();
        r.stop_summary(
            &json!({"hookErrors": ["[sh lint.sh]: boom"], "failedHookErrorIndexes": [0]}),
            1.0,
            &at(1),
        );
        assert!(r.refusals.is_empty());
    }

    #[test]
    fn a_retry_refused_in_turn_is_not_the_next_try() {
        let denial = |id: &str| {
            json!({"toolDenialKind": "permission-rule",
                   "permissionDecision": {"source": "hook"},
                   "message": {"content": [{"type": "tool_result", "tool_use_id": id, "is_error": true,
                       "content": "PreToolUse:Agent hook error: [python3 gate.py]: say the kind first"}]}})
        };
        let mut r = Ran::default();
        r.denial(&denial("a1"), 1_000.0, &at(1));
        r.call("Agent", "a2", &json!({"description": "say OK"}), 2_000.0);
        r.denial(&denial("a2"), 2_500.0, &at(3));
        r.call(
            "Agent",
            "a3",
            &json!({"description": "collect: say OK"}),
            9_000.0,
        );
        let first = r.refusals.first().map(next_of);
        assert_eq!(
            first,
            Some(Known::worked_out(
                NextTry {
                    ms: 9_000.0,
                    what: "collect: say OK".to_string()
                },
                Rule::NextAllowedCall
            ))
        );
    }
}
