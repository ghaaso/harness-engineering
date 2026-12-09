//! Refused calls (picture 06; R-097): grouped by reason with the hook's own words, the sessions, and what each did next
//! (the next allowed call of the same session); read from the transcript for anyone's hooks and from the hook logs
//! where present.
//!
//! The reason of a group is the hook that refused, named as the record names it: the tool cannot know what a hook is for,
//! so it writes no summary of its own. The hook's words are the record's. Whether a refusal passed on a later try is
//! known only where the data names the next allowed call of the same session; where it does not, that is said, and
//! "still stuck" is not claimed.

use super::question::{clock, title, value};
use super::{Says, not_known, not_sent};
use crate::layout::input::{ScreenHookSet, ScreensInput};
use std::collections::{BTreeMap, BTreeSet};
use truth::said::Refusal;
use truth::{Known, Place, Rule, Statement, Why};

const SEC_MS: f64 = 1_000.0;
const DAY_MS: f64 = 86_400_000.0;
/// The weekday by day number since the epoch modulo 7 (day 0 was a Thursday).
const WEEKDAYS: [(f64, &str); 7] = [
    (0.0, "Thu"),
    (1.0, "Fri"),
    (2.0, "Sat"),
    (3.0, "Sun"),
    (4.0, "Mon"),
    (5.0, "Tue"),
    (6.0, "Wed"),
];

/// One refusal: when, which session, the words it was refused with, and what the session did next.
#[derive(Debug, Clone, PartialEq)]
pub struct RefusalRow {
    pub when: Statement,
    pub session: Statement,
    /// The hook's own words for this call.
    pub words: Statement,
    pub next: Statement,
}

/// One group of refusals by the same hook.
#[derive(Debug, Clone, PartialEq)]
pub struct RefusalGroup {
    /// The hook that refused, as the record names it.
    pub reason: Statement,
    /// "10 times".
    pub count: Statement,
    /// "4 sessions".
    pub sessions: Statement,
    /// "Mon 18:51 to 19:01".
    pub span: Statement,
    /// "all passed on a later try", or how many did.
    pub outcome: Statement,
    /// The hook's own words, the first the record gives.
    pub words: Statement,
    /// When the hook runs and where it is set up, from the settings that set it up for the refusing sessions' projects
    /// ("runs before each Agent or Task call; set in the project's settings"); not known where no settings file read sets
    /// it up (ts-W4, picture 06's line under a group's title).
    pub runs: Statement,
    /// Each refusal, oldest first.
    pub rows: Vec<RefusalRow>,
}

/// What the screen says.
#[derive(Debug, Clone, PartialEq)]
pub struct Refused {
    /// "25 refused calls".
    pub headline: Statement,
    /// "None is still stuck", or how many have no later allowed call in the record.
    pub stuck: Statement,
    pub groups: Vec<RefusalGroup>,
}

/// The refused calls.
#[must_use]
pub fn refused(input: &ScreensInput) -> Refused {
    refused_at(input, None)
}

/// The refused calls, their times written in the page's time zone (`tz_minutes` east of UTC); without one no time of day
/// is made up.
#[must_use]
pub fn refused_at(input: &ScreensInput, tz_minutes: Option<f64>) -> Refused {
    let (all, under) = match value("Refused calls", &input.day.refusals) {
        Ok(found) => found,
        Err(gap) => {
            return Refused {
                headline: gap,
                stuck: not_sent("Whether any is still stuck"),
                groups: Vec::new(),
            };
        }
    };
    if all.is_empty() {
        return Refused {
            headline: Statement::new("No refused call found", vec![under.clone()]),
            stuck: Statement::new("Nothing is stuck", vec![under]),
            groups: Vec::new(),
        };
    }
    let counted = Known::worked_out((), Rule::CountedFromFacts);
    let mut by_hook: BTreeMap<&str, Vec<&Refusal>> = BTreeMap::new();
    for r in all {
        by_hook.entry(r.hook.as_str()).or_default().push(r);
    }
    let mut ordered: Vec<(&str, Vec<&Refusal>)> = by_hook.into_iter().collect();
    ordered.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(b.0)));
    let groups: Vec<RefusalGroup> = ordered
        .into_iter()
        .map(|(hook, mut rs)| {
            rs.sort_by(|a, b| a.ms.total_cmp(&b.ms));
            group(input, hook, &rs, &under, &counted, tz_minutes)
        })
        .collect();
    let without = all.iter().filter(|r| no_next(r)).count();
    let headline = Statement::new(
        count_of(all.len(), "refused call", "refused calls"),
        vec![under.clone(), counted.clone()],
    );
    let stuck = if without == 0 {
        Statement::new(
            "None is still stuck: each one passed on a later try",
            vec![under, counted, Known::worked_out((), Rule::NextAllowedCall)],
        )
    } else {
        let mut grounds = vec![under, counted];
        grounds.extend(all.iter().map(|r| r.next.ground()));
        Statement::new(
            format!(
                "{without} of them have no later allowed call in the record, so whether they are stuck is not known"
            ),
            grounds,
        )
    };
    Refused {
        headline,
        stuck,
        groups,
    }
}

fn no_next(r: &Refusal) -> bool {
    matches!(r.next, Known::NotKnown { .. })
}

fn group(
    input: &ScreensInput,
    hook: &str,
    rs: &[&Refusal],
    under: &Known<()>,
    counted: &Known<()>,
    tz: Option<f64>,
) -> RefusalGroup {
    let sessions: BTreeSet<&str> = rs.iter().map(|r| r.session.as_str()).collect();
    let passed = rs.iter().filter(|r| !no_next(r)).count();
    let mut outcome_under = vec![under.clone(), counted.clone()];
    outcome_under.extend(rs.iter().map(|r| r.next.ground()));
    let outcome = if passed == rs.len() {
        Statement::new(
            "all passed on a later try",
            vec![
                under.clone(),
                counted.clone(),
                Known::worked_out((), Rule::NextAllowedCall),
            ],
        )
    } else if passed == 0 {
        Statement::new("no later allowed call is in the record", outcome_under)
    } else {
        Statement::new(
            format!(
                "{passed} of {} passed on a later try; for the rest no later allowed call is in the record",
                rs.len()
            ),
            outcome_under,
        )
    };
    let words = rs
        .iter()
        .find_map(|r| match &r.words {
            Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
                Some(Statement::new(value.clone(), vec![r.words.ground()]))
            }
            Known::NotKnown { .. } => None,
        })
        .unwrap_or_else(|| {
            let why = rs
                .iter()
                .find_map(|r| match &r.words {
                    Known::NotKnown { why } => Some(why.clone()),
                    Known::Recorded { .. } | Known::WorkedOut { .. } => None,
                })
                .unwrap_or(Why::NoRecord);
            not_known("The hook's words", why)
        });
    RefusalGroup {
        reason: Statement::new(hook, vec![under.clone()]),
        count: Statement::new(
            count_of(rs.len(), "time", "times"),
            vec![under.clone(), counted.clone()],
        ),
        sessions: Statement::new(
            count_of(sessions.len(), "session", "sessions"),
            vec![under.clone(), counted.clone()],
        ),
        span: span(rs, under, tz),
        outcome,
        words,
        runs: runs(input, hook, rs),
        rows: rs.iter().map(|r| row(input, r, under, tz)).collect(),
    }
}

fn row(input: &ScreensInput, r: &Refusal, under: &Known<()>, tz: Option<f64>) -> RefusalRow {
    let session = input.sessions.iter().find(|s| s.id == r.session);
    let words = match &r.words {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
            Statement::new(value.clone(), vec![r.words.ground()])
        }
        Known::NotKnown { why } => not_known("Its words", why.clone()),
    };
    let next = match &r.next {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
            let secs = ((value.ms - r.ms) / SEC_MS).round().max(0.0);
            Statement::new(
                format!("{}; passed within {secs:.0} s", value.what),
                vec![under.clone(), r.next.ground()],
            )
        }
        Known::NotKnown { why } => not_known("What it did next", why.clone()),
    };
    let when = match tz {
        Some(z) => Statement::new(at(r.ms, z), vec![under.clone()]),
        None => not_known("When", Why::NotSent),
    };
    RefusalRow {
        when,
        session: Statement::new(
            session.map_or(r.session.as_str(), title),
            vec![under.clone()],
        ),
        words,
        next,
    }
}

/// "Mon 18:51" in the page's time zone.
fn at(ms: f64, tz: f64) -> String {
    let day = (ms / DAY_MS + tz / 1440.0).floor().rem_euclid(7.0);
    let name = WEEKDAYS
        .iter()
        .find(|(d, _)| (day - d).abs() < 0.5)
        .map_or("", |(_, n)| n);
    format!("{name} {}", clock(ms, tz))
}

/// "Mon 18:51 to 19:01": the first and the last refusal of a group.
fn span(rs: &[&Refusal], under: &Known<()>, tz: Option<f64>) -> Statement {
    let (Some(z), Some(first), Some(last)) = (tz, rs.first(), rs.last()) else {
        return not_known("When", Why::NotSent);
    };
    let (a, b) = (at(first.ms, z), at(last.ms, z));
    let text = if rs.len() == 1 || a == b {
        a
    } else if last.ms - first.ms < DAY_MS && a.split(' ').next() == b.split(' ').next() {
        format!("{a} to {}", clock(last.ms, z))
    } else {
        format!("{a} to {b}")
    };
    Statement::new(text, vec![under.clone()])
}

/// When a hook runs, in words, from Claude Code's event it is set on and the tools it is set for.
fn when_it_runs(h: &ScreenHookSet) -> String {
    let tools = h.matcher.trim();
    let each = if tools.is_empty() || tools == "*" {
        "every tool call".to_owned()
    } else {
        format!(
            "each {} call",
            tools
                .split('|')
                .map(str::trim)
                .collect::<Vec<_>>()
                .join(" or ")
        )
    };
    match h.event.as_str() {
        "PreToolUse" => format!("runs before {each}"),
        "PostToolUse" => format!("runs after {each}"),
        "UserPromptSubmit" => "runs on each message you send".to_owned(),
        "Stop" => "runs when a turn ends".to_owned(),
        "SubagentStop" => "runs when a helper ends".to_owned(),
        "SessionStart" => "runs when a session starts".to_owned(),
        "SessionEnd" => "runs when a session ends".to_owned(),
        "PreCompact" => "runs before the conversation is compacted".to_owned(),
        "Notification" => "runs on each notification".to_owned(),
        other => format!("runs on Claude Code's {other} event"),
    }
}

/// Where a hook is set up, in words.
fn set_in(source: &str) -> &'static str {
    match source {
        "user" => "your user settings",
        "project" => "the project's settings",
        "local" => "the project's local settings",
        "plugin" => "a plugin",
        _ => "a settings file",
    }
}

/// When the hook of a group runs and where it is set up: read from the settings of the refusing sessions' projects
/// (the reader's `hooks` of each session). Not sent when no session of the group sends its hooks; not known when the
/// hooks sent set up no hook of this name (the record that names the hook is then a transcript or a log alone).
fn runs(input: &ScreensInput, hook: &str, rs: &[&Refusal]) -> Statement {
    let mut sent = false;
    let mut found: Vec<&ScreenHookSet> = Vec::new();
    for r in rs {
        let Some(h) = input
            .sessions
            .iter()
            .find(|s| s.id == r.session)
            .and_then(|s| s.hooks.as_ref())
        else {
            continue;
        };
        sent = true;
        for set in h.set.iter().filter(|x| x.name == hook) {
            if !found
                .iter()
                .any(|f| f.event == set.event && f.matcher == set.matcher && f.file == set.file)
            {
                found.push(set);
            }
        }
    }
    if found.is_empty() {
        return if sent {
            not_known("When it runs", Why::NoRecord)
        } else {
            not_sent("When it runs")
        };
    }
    // the settings were read with the store, at the reading's time
    let at_ms = match &input.made {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => *value,
        Known::NotKnown { why } => return not_known("When it runs", why.clone()),
    };
    let mut whens: Vec<String> = Vec::new();
    let mut wheres: Vec<&str> = Vec::new();
    for f in &found {
        let w = when_it_runs(f);
        if !whens.contains(&w) {
            whens.push(w);
        }
        let place = set_in(&f.source);
        if !wheres.contains(&place) {
            wheres.push(place);
        }
    }
    let under = found
        .iter()
        .map(|f| {
            Known::recorded(
                (),
                Place::Read {
                    source: f.file.clone(),
                    at_ms,
                },
            )
        })
        .collect();
    Statement::new(
        format!("{}; set in {}", whens.join(" and "), wheres.join(" and ")),
        under,
    )
}

fn count_of(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

impl Says for Refused {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.headline, &self.stuck];
        for g in &self.groups {
            out.extend([
                &g.reason,
                &g.count,
                &g.sessions,
                &g.span,
                &g.outcome,
                &g.words,
                &g.runs,
            ]);
            for r in &g.rows {
                out.extend([&r.when, &r.session, &r.words, &r.next]);
            }
        }
        out
    }
}
