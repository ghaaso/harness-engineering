//! Who took over from whom (R-001 and R-007 as approved): worked out, never recorded, by the two named rules of
//! `first-page-poc/build.mjs` (lines 65 to 76): `Rule::NamesTheSessionItFollows` (the title or first message names the
//! session it follows by its short id) and `Rule::SuccessorOfASiblingsJob` ("you are the successor of ..." and exactly
//! one earlier session of the same recorded starter fits the words, by the longest common run of at least 3 words).
//! Drawn as a dashed arrow; the rule is given on demand.
//!
//! The caller passes every session the rules may name, the starters read from their own files included (as
//! `build.mjs` reads a starter that is not on show): a session named by a short id that is not in the list is not found,
//! and nothing is guessed in its place. `TakeOver::from` is the `id` the caller gave the session it follows.
//! Text lengths and cuts count UTF-16 units, as the JavaScript they are checked against does.

use crate::model::TakeOver;
use regex::Regex;
use std::collections::HashMap;
use truth::{Known, Rule, Starter};

/// What the take-over rules read of one session.
#[derive(Debug, Clone, Copy)]
pub struct TakeOverInput<'a> {
    pub id: &'a str,
    pub title: &'a str,
    /// Its first message's text, system reminders removed.
    pub first_text: &'a str,
    pub start_ms: f64,
    pub starter: &'a Known<Starter>,
}

/// The first rule's titles: "after 1a2b3c4d" or "successor of 1a2b3c4d".
const TITLE_NAMES: &str = r"(?i)(?-u:\b)(after|successor of)\s+([0-9a-f]{8})(?-u:\b)";
/// The first rule's first messages.
const TEXT_NAMES: &str =
    r"(?i)(successor of|previous top,?|previous session \(transcript)\s+([0-9a-f]{8})(?-u:\b)";
/// The second rule's phrase and the job it names.
const SUCCESSOR_OF_JOB: &str = r"(?i)you are the successor of ([^.\n]{5,100})";
/// What a cut removes from the end: a separator and the part word after it.
const CUT_TAIL: &str = r"[\s,;:]+\S*$";
/// How many UTF-16 units of a sibling's first message the second rule reads.
const SIBLING_TEXT_UNITS: usize = 3000;
/// The fewest words a common run must have to count.
const MIN_RUN: usize = 3;

/// The first `n` UTF-16 units of `s`.
fn units_prefix(s: &str, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&units)
}

/// `s` with each run of white space as one space.
fn collapse(spaces: &Regex, s: &str) -> String {
    spaces.replace_all(s, " ").into_owned()
}

/// `build.mjs`'s `cut`: white space collapsed, trimmed, shortened to `n` units with an ellipsis at a word end.
fn cut(spaces: &Regex, tail: &Regex, s: &str, n: usize) -> String {
    let flat = collapse(spaces, s);
    let flat = flat.trim();
    if flat.encode_utf16().count() <= n {
        return flat.to_owned();
    }
    let head = units_prefix(flat, n.saturating_sub(1));
    let mut out = tail.replace(&head, "").into_owned();
    out.push('…');
    out
}

/// `build.mjs`'s `short`: the first 8 characters of the id without `local_`.
fn short(id: &str) -> String {
    id.strip_prefix("local_")
        .unwrap_or(id)
        .chars()
        .take(8)
        .collect()
}

/// `build.mjs`'s `words`: lower case, only `a-z`, `0-9`, `'` kept, split on spaces.
fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '\'' {
                c
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

/// The longest run of words both lists share, wherever it starts in each.
fn common_run(a: &[String], b: &[String]) -> usize {
    let mut best = 0;
    for i in 0..a.len() {
        let Some(from_a) = a.get(i..) else { continue };
        for j in 0..b.len() {
            let Some(from_b) = b.get(j..) else { continue };
            let run = from_a
                .iter()
                .zip(from_b)
                .take_while(|(x, y)| x == y)
                .count();
            best = best.max(run);
        }
    }
    best
}

/// The id of the session that started this one, where a starter is known and is a session.
fn starting_session(starter: &Known<Starter>) -> Option<&str> {
    match starter {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => match value {
            Starter::Session { id } => Some(id.as_str()),
            Starter::You => None,
        },
        Known::NotKnown { .. } => None,
    }
}

/// The compiled patterns.
struct Patterns {
    title: Regex,
    text: Regex,
    job: Regex,
    spaces: Regex,
    tail: Regex,
}

impl Patterns {
    fn new() -> Result<Self, regex::Error> {
        Ok(Self {
            title: Regex::new(TITLE_NAMES)?,
            text: Regex::new(TEXT_NAMES)?,
            job: Regex::new(SUCCESSOR_OF_JOB)?,
            spaces: Regex::new(r"\s+")?,
            tail: Regex::new(CUT_TAIL)?,
        })
    }
}

/// The first rule: the title, else the first message, names the short id of the session it follows.
fn names_the_session(
    pat: &Patterns,
    s: &TakeOverInput<'_>,
    own: usize,
    by_short: &HashMap<String, usize>,
    all: &[TakeOverInput<'_>],
) -> Option<TakeOver> {
    let in_title = pat.title.captures(s.title);
    let in_text = pat.text.captures(s.first_text);
    let named = in_title.as_ref().or(in_text.as_ref())?;
    let wanted = named.get(2)?.as_str();
    let found = *by_short.get(wanted)?;
    if found == own {
        return None;
    }
    let from = all.get(found)?.id.to_owned();
    let quote = match (&in_title, &in_text) {
        (Some(t), _) => format!("title: \"{}\"", t.get(0)?.as_str()),
        (None, Some(x)) => format!(
            "first message: \"{}\"",
            collapse(&pat.spaces, x.get(0)?.as_str())
        ),
        (None, None) => return None,
    };
    Some(TakeOver {
        from,
        rule: Rule::NamesTheSessionItFollows,
        quote,
    })
}

/// The second rule: "you are the successor of ..." and exactly one earlier session of the same starter fits best.
fn successor_of_a_job(
    pat: &Patterns,
    s: &TakeOverInput<'_>,
    own: usize,
    all: &[TakeOverInput<'_>],
) -> Option<TakeOver> {
    let job = pat.job.captures(s.first_text)?.get(1)?.as_str().to_owned();
    let starter = starting_session(s.starter)?;
    let wanted = words(&job);
    let mut scored: Vec<(usize, &TakeOverInput<'_>)> = all
        .iter()
        .enumerate()
        .filter(|(at, c)| {
            *at != own && starting_session(c.starter) == Some(starter) && c.start_ms < s.start_ms
        })
        .map(|(_, c)| {
            let theirs = format!(
                "{} {}",
                c.title,
                units_prefix(c.first_text, SIBLING_TEXT_UNITS)
            );
            (common_run(&wanted, &words(&theirs)), c)
        })
        .collect();
    scored.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    let (best, winner) = *scored.first()?;
    let runner_up = scored.get(1).map(|(score, _)| *score);
    if best < MIN_RUN || runner_up.is_some_and(|second| best <= second) {
        return None;
    }
    Some(TakeOver {
        from: winner.id.to_owned(),
        rule: Rule::SuccessorOfASiblingsJob,
        quote: format!(
            "first message: \"successor of {}\"",
            cut(&pat.spaces, &pat.tail, &job, 60)
        ),
    })
}

/// The take-over of each session, in the order of `sessions`; `None` where neither rule finds one.
pub fn take_overs(sessions: &[TakeOverInput<'_>]) -> Vec<Option<TakeOver>> {
    let Ok(pat) = Patterns::new() else {
        return vec![None; sessions.len()];
    };
    let mut by_short: HashMap<String, usize> = HashMap::new();
    for (at, s) in sessions.iter().enumerate() {
        by_short.insert(short(s.id), at);
    }
    sessions
        .iter()
        .enumerate()
        .map(|(at, s)| {
            names_the_session(&pat, s, at, &by_short, sessions)
                .or_else(|| successor_of_a_job(&pat, s, at, sessions))
        })
        .collect()
}
