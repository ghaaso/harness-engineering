//! One coordinator and the sessions under it (picture 02): each with its word, report time and plan, "continued by"
//! between sessions, and the side panel: how its word is known, its plan, its last report, his last word to it, and the
//! tokens of its tree against its cap (R-098).
//!
//! The rows are the coordinator, then the sessions it started in columns: a session that started a job heads a column
//! and the sessions that continued that job (the reader's take-overs) follow it in order, so the page draws a
//! "continued by" line only between a row and the row after it ([`TreeRow::continued_by`] names that next row's title).
//! Every statement rests on the facts it reads and carries the weakest of them (R-090); a fact the data does not carry,
//! or a source this machine does not have (no brief with a cap, no desktop app's reports or plans), makes the statement
//! that needs it "not known" with that reason. Without a session named, the screen is of the session Now's headline
//! names (the first that asks him, else the first that stopped with no report), else of the first session he started
//! that started others.

use super::question::{clock, title, value};
use super::{Says, not_known, not_sent};
use crate::layout::input::{ScreenSession, ScreensInput, TakeOverFact};
use truth::said::Word;
use truth::{Known, Rule, Source, Starter, Statement, Why};

const MIN_MS: f64 = 60_000.0;
const DAY_MIN: f64 = 1_440.0;
/// The days of the week from the first day of the epoch (1 January 1970 was a Thursday).
const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
/// The longest brief quoted on a row, in characters (its first line, cut).
const BRIEF_CHARS: usize = 160;

/// One session of the tree.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeRow {
    /// The session's id (the page's key; never drawn).
    pub session: String,
    pub title: Statement,
    /// Its status word (R-092), about the session's status.
    pub word: Statement,
    /// Its last report's time, or that it has none.
    pub reported: Statement,
    /// "0 of 3 steps marked done".
    pub plan: Statement,
    /// The words that set it going: its first message, quoted (his own for the coordinator, its starter's brief for the
    /// sessions it started).
    pub reason: Statement,
    /// "Continued by <the next row's title>", the session outside the tree that continued it, or "Not continued".
    pub continued_by: Statement,
    /// Its tokens against its cap.
    pub tokens: Statement,
    /// When its last record was written: "Mon 23:24" (the time a box shows beside a word that is not a report's).
    pub last_record: Statement,
    /// "1 side chat, archived": the side chats split from it, or "No side chat".
    pub side_chats: Statement,
}

/// The side panel of the coordinator.
#[derive(Debug, Clone, PartialEq)]
pub struct TreePanel {
    /// How its word is known: the rule of the word, in words.
    pub how_word: Statement,
    /// Why it stopped: not recorded for a session that stopped with no report.
    pub why_stopped: Statement,
    /// "3 steps, 0 marked done": how many plan steps follow.
    pub plan: Statement,
    /// Each step of its plan with its state.
    pub plan_steps: Vec<Statement>,
    /// When its last report was written.
    pub report_at: Statement,
    /// Its last report, quoted in full.
    pub last_report: Statement,
    /// When he last wrote to it.
    pub word_at: Statement,
    /// His last message to it, quoted.
    pub last_word: Statement,
    /// The tokens of its tree against its cap.
    pub tokens: Statement,
    /// The cap in the record's own words, or "No cap in its records".
    pub cap: Statement,
    /// When its last record was written and how long before the reading: "Mon 23:24, 3 h 34 min ago".
    pub last_record: Statement,
    /// What the tree's tokens leave out: the side chats split from its sessions, whose files repeat the records of the
    /// session each was split from; or "No side chat".
    pub side_note: Statement,
}

/// What the screen of one coordinator says.
#[derive(Debug, Clone, PartialEq)]
pub struct Tree {
    /// The coordinator's id.
    pub session: String,
    pub title: Statement,
    /// "6 sessions it started": how many rows follow the coordinator's own.
    pub shown: Statement,
    /// The coordinator first, then the sessions it started, column by column.
    pub rows: Vec<TreeRow>,
    pub panel: TreePanel,
}

/// The tree of the coordinator `session`.
#[must_use]
pub fn tree(input: &ScreensInput, session: &str) -> Tree {
    tree_at(input, session, None)
}

/// The tree of the coordinator `session` (Now's headline session when empty), its times written in the page's time
/// zone (`tz_minutes` east of UTC); without one no time of day is made up.
#[must_use]
pub fn tree_at(input: &ScreensInput, session: &str, tz_minutes: Option<f64>) -> Tree {
    let found = if session.is_empty() {
        pick(input)
    } else {
        input.sessions.iter().find(|s| s.id == session)
    };
    let Some(root) = found else {
        let why = if input.sessions.is_empty() {
            Why::NotSent
        } else {
            Why::NoRecord
        };
        return none(session, &why);
    };
    let kids = started_by(input, &root.id);
    let order = columns(input, &kids);
    let mut rows = vec![row(input, root, None, &kids, tz_minutes)];
    for (i, s) in order.iter().enumerate() {
        let next = order.get(i.saturating_add(1)).copied();
        rows.push(row(input, s, next, &kids, tz_minutes));
    }
    let read = input.made.ground();
    let shown = match kids.len() {
        0 => Statement::new("It started no session", vec![read]),
        n => Statement::new(
            format!(
                "{n} {} it started",
                if n == 1 { "session" } else { "sessions" }
            ),
            vec![read, Known::worked_out((), Rule::CountedFromFacts)],
        ),
    };
    Tree {
        session: root.id.clone(),
        title: Statement::new(title(root), vec![input.made.ground()]),
        shown,
        rows,
        panel: panel(input, root, &order, tz_minutes),
    }
}

/// The screen when no coordinator is found: every statement not known for `why`.
fn none(session: &str, why: &Why) -> Tree {
    let gap = |what: &str| not_known(what, why.clone());
    Tree {
        session: session.to_owned(),
        title: gap("Coordinator"),
        shown: gap("Sessions it started"),
        rows: Vec::new(),
        panel: TreePanel {
            how_word: gap("How its word is known"),
            why_stopped: gap("Why it stopped"),
            plan: gap("Plan"),
            plan_steps: Vec::new(),
            report_at: gap("When it last reported"),
            last_report: gap("Last report"),
            word_at: gap("When you last wrote to it"),
            last_word: gap("Your last word"),
            tokens: gap("Tokens of its tree"),
            cap: gap("Its cap"),
            last_record: gap("Its last record"),
            side_note: gap("Its side chats"),
        },
    }
}

/// The word of a session when it is known.
const fn word_value(s: &ScreenSession) -> Option<Word> {
    match &s.said.word {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => Some(*value),
        Known::NotKnown { .. } => None,
    }
}

/// The id of the session that started `s`, when a record or a rule names one.
fn starter_id(s: &ScreenSession) -> Option<&str> {
    match &s.starter {
        Known::Recorded {
            value: Starter::Session { id },
            ..
        }
        | Known::WorkedOut {
            value: Starter::Session { id },
            ..
        } => Some(id),
        _ => None,
    }
}

const fn started_by_you(s: &ScreenSession) -> bool {
    matches!(
        &s.starter,
        Known::Recorded {
            value: Starter::You,
            ..
        } | Known::WorkedOut {
            value: Starter::You,
            ..
        }
    )
}

/// The sessions `id` started, in the data's order.
fn started_by<'a>(input: &'a ScreensInput, id: &str) -> Vec<&'a ScreenSession> {
    input
        .sessions
        .iter()
        .filter(|s| starter_id(s) == Some(id) && s.id != id)
        .collect()
}

/// The coordinator when none is named: Now's headline session (the first that asks him, else the first that stopped
/// with no report), else the first session he started that started others.
fn pick(input: &ScreensInput) -> Option<&ScreenSession> {
    let first = |want: Word| input.sessions.iter().find(|s| word_value(s) == Some(want));
    first(Word::AsksYou)
        .or_else(|| first(Word::StoppedNoReport))
        .or_else(|| {
            input
                .sessions
                .iter()
                .find(|s| started_by_you(s) && !started_by(input, &s.id).is_empty())
        })
}

/// The take-over by which `by` continued another session, if the data has one.
fn take_of<'a>(input: &'a ScreensInput, by: &str) -> Option<&'a TakeOverFact> {
    input
        .take_overs
        .as_ref()
        .and_then(|l| l.iter().find(|t| t.by == by))
}

/// The sessions the coordinator started, column by column: each session that does not continue one of them heads a
/// column, followed by the first session that continued it, and so on. A session left over (a loop of take-overs)
/// heads a column of its own.
fn columns<'a>(input: &ScreensInput, kids: &[&'a ScreenSession]) -> Vec<&'a ScreenSession> {
    let next_of = |id: &str| {
        kids.iter()
            .copied()
            .find(|k| take_of(input, &k.id).is_some_and(|t| t.from == id))
    };
    let continues_a_kid = |k: &ScreenSession| {
        take_of(input, &k.id).is_some_and(|t| t.from != k.id && kids.iter().any(|o| o.id == t.from))
    };
    let mut out: Vec<&ScreenSession> = Vec::new();
    for h in kids.iter().copied().filter(|k| !continues_a_kid(k)) {
        let mut at = Some(h);
        while let Some(s) = at {
            if out.iter().any(|o| o.id == s.id) {
                break;
            }
            out.push(s);
            at = next_of(&s.id);
        }
    }
    for k in kids {
        if !out.iter().any(|o| o.id == k.id) {
            out.push(k);
        }
    }
    out
}

/// "Mon 19:21": the day and time of `ms` in the page's time zone.
fn day_time(ms: f64, tz: f64) -> String {
    let k = ((ms / MIN_MS + tz) / DAY_MIN).floor().rem_euclid(7.0);
    let day = DAYS
        .iter()
        .zip(0_u8..)
        .find(|(_, i)| (f64::from(*i) - k).abs() < 0.5)
        .map_or("", |(d, _)| *d);
    format!("{day} {}", clock(ms, tz))
}

/// A time of the records: "Mon 19:21" with the page's time zone, else how long before the reading.
fn when(
    input: &ScreensInput,
    ms: f64,
    under: &Known<()>,
    tz: Option<f64>,
    what: &str,
) -> Statement {
    if let Some(z) = tz {
        return Statement::new(day_time(ms, z), vec![under.clone()]);
    }
    match value("The reading", &input.made) {
        Ok((made, u)) => {
            let min = ((*made - ms) / MIN_MS).floor().max(0.0);
            Statement::new(
                format!("{min} min before this was read"),
                vec![
                    under.clone(),
                    u,
                    Known::worked_out((), Rule::CountedFromFacts),
                ],
            )
        }
        Err(_) => not_sent(what),
    }
}

/// The word on a row: the pictures write "stopped, no report".
const fn row_word(w: Word) -> &'static str {
    match w {
        Word::StoppedNoReport => "stopped, no report",
        other => other.word(),
    }
}

fn word(s: &ScreenSession) -> Statement {
    match value("Status", &s.said.word) {
        Ok((w, under)) => Statement::new(row_word(*w), vec![under]),
        Err(gap) => gap,
    }
    .about(s.id.clone(), &s.said.word)
}

/// When it last reported: the time alone after "reported" or "new report", else "last report <time>"; "No report" when
/// its reports are known and it wrote none.
fn reported(input: &ScreensInput, s: &ScreenSession, tz: Option<f64>) -> Statement {
    let (list, under) = match value("When it reported", &s.said.reports) {
        Ok(r) => r,
        Err(gap) => return gap,
    };
    let Some(last) = list.last() else {
        return Statement::new("No report", vec![under]);
    };
    let at = when(input, last.ms, &under, tz, "When it reported");
    if matches!(word_value(s), Some(Word::Reported | Word::NewReport))
        || at.mark == truth::Basis::NotKnown
    {
        at
    } else {
        Statement::new(format!("last report {}", at.text), at.under)
    }
}

/// "0 of 3 steps marked done" from its plan's bar; "No plan record yet" (not known) when the records carry none.
fn plan(s: &ScreenSession) -> Statement {
    match &s.said.plan_bar {
        Known::Recorded { value: p, .. } | Known::WorkedOut { value: p, .. } => Statement::new(
            format!("{} of {} steps marked done", p.done, p.total),
            vec![s.said.plan_bar.ground()],
        ),
        Known::NotKnown { why } => {
            Statement::new("No plan record yet", vec![Known::not_known(why.clone())])
        }
    }
}

/// Its first message's first line, quoted and cut.
fn reason(s: &ScreenSession) -> Statement {
    match value("The words that started it", &s.said.first_message) {
        Ok((text, under)) => {
            let line = text
                .lines()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("")
                .trim();
            if line.is_empty() {
                return Statement::new("Its first message has no words", vec![under]);
            }
            let cut: String = line.chars().take(BRIEF_CHARS).collect();
            let more = if line.chars().count() > BRIEF_CHARS {
                "\u{2026}"
            } else {
                ""
            };
            Statement::new(format!("\u{201c}{cut}{more}\u{201d}"), vec![under])
        }
        Err(gap) => gap,
    }
}

/// Who continued it: the next row when that row continued it, a session outside the tree that did, or no one.
fn continued_by(
    input: &ScreensInput,
    s: &ScreenSession,
    next: Option<&ScreenSession>,
    kids: &[&ScreenSession],
) -> Statement {
    let Some(takes) = &input.take_overs else {
        return not_sent("Whether it was continued");
    };
    if let Some(n) = next
        && let Some(t) = take_of(input, &n.id).filter(|t| t.from == s.id)
    {
        return Statement::new(
            format!("Continued by {}", title(n)),
            vec![Known::worked_out((), t.rule)],
        );
    }
    let outside = takes
        .iter()
        .find(|t| t.from == s.id && !kids.iter().any(|k| k.id == t.by));
    if let Some(t) = outside {
        let who = input
            .sessions
            .iter()
            .find(|o| o.id == t.by)
            .map_or_else(|| t.by.clone(), |o| title(o).to_owned());
        return Statement::new(
            format!("Continued by {who}, a session outside this tree"),
            vec![Known::worked_out((), t.rule)],
        );
    }
    Statement::new(
        "Not continued",
        vec![
            input.made.ground(),
            Known::worked_out((), Rule::CountedFromFacts),
        ],
    )
}

/// Tokens in millions with one decimal: "24.0".
fn m1(tokens: f64) -> String {
    format!("{:.1}", tokens / 1_000_000.0)
}

/// Its tokens and what they rest on: the tree's count where the data has it, else its own and its helpers'.
fn tokens_of(input: &ScreensInput, s: &ScreenSession) -> Result<(f64, Known<()>), Why> {
    match &s.said.tree_tokens {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
            Ok((*value, s.said.tree_tokens.ground()))
        }
        Known::NotKnown { why } => s
            .tokens_total
            .filter(|t| t.is_finite() && *t > 0.0)
            .map(|t| (t, input.made.ground()))
            .ok_or_else(|| why.clone()),
    }
}

/// "24.0 of 32.0 M tokens" against the cap a record states, else "24.0 M tokens".
fn row_tokens(input: &ScreensInput, s: &ScreenSession) -> Statement {
    let (t, under) = match tokens_of(input, s) {
        Ok(x) => x,
        Err(why) => return not_known("Tokens", why),
    };
    let counted = Known::worked_out((), Rule::CountedFromFacts);
    match &s.said.cap {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => Statement::new(
            format!("{} of {} M tokens", m1(t), m1(value.tokens)),
            vec![under, s.said.cap.ground(), counted],
        ),
        Known::NotKnown { .. } => {
            Statement::new(format!("{} M tokens", m1(t)), vec![under, counted])
        }
    }
}

fn row(
    input: &ScreensInput,
    s: &ScreenSession,
    next: Option<&ScreenSession>,
    kids: &[&ScreenSession],
    tz: Option<f64>,
) -> TreeRow {
    TreeRow {
        session: s.id.clone(),
        title: Statement::new(title(s), vec![s.starter.ground()]),
        word: word(s),
        reported: reported(input, s, tz),
        plan: plan(s),
        reason: reason(s),
        continued_by: continued_by(input, s, next, kids),
        tokens: row_tokens(input, s),
        last_record: last_record(input, s, tz),
        side_chats: side_chats(s),
    }
}

/// "Mon 23:24": when its last record was written.
fn last_record(input: &ScreensInput, s: &ScreenSession, tz: Option<f64>) -> Statement {
    match value("Its last record", &s.last_record) {
        Ok((ms, under)) => when(input, *ms, &under, tz, "Its last record"),
        Err(gap) => gap,
    }
}

/// "Mon 23:24, 3 h 34 min ago": its last record, and how long before the reading it was written. Without the page's
/// time zone the time is already said as minutes before the reading.
fn last_record_ago(input: &ScreensInput, s: &ScreenSession, tz: Option<f64>) -> Statement {
    let at = last_record(input, s, tz);
    let (true, Ok((ms, _)), Ok((made, read))) = (
        tz.is_some(),
        value("Its last record", &s.last_record),
        value("The reading", &input.made),
    ) else {
        return at;
    };
    let min = ((*made - *ms) / MIN_MS).floor().max(0.0);
    let (d, h, m) = (
        (min / DAY_MIN).floor(),
        ((min % DAY_MIN) / 60.0).floor(),
        min % 60.0,
    );
    let ago = if d >= 1.0 {
        format!("{d:.0} d {h:.0} h ago")
    } else if h >= 1.0 {
        format!("{h:.0} h {m:.0} min ago")
    } else {
        format!("{m:.0} min ago")
    };
    let mut under = at.under.clone();
    under.extend([read, Known::worked_out((), Rule::CountedFromFacts)]);
    Statement::new(format!("{}, {ago}", at.text), under)
}

/// "side chat" or "side chats".
const fn chats(n: usize) -> &'static str {
    if n == 1 { "side chat" } else { "side chats" }
}

/// "1 side chat, archived": how many side chats were split from it and whether the app's record says each is archived;
/// where that cannot be read it is said, and the statement carries the not known.
fn side_chats(s: &ScreenSession) -> Statement {
    let (list, under) = match value("Its side chats", &s.side_chats) {
        Ok(x) => x,
        Err(gap) => return gap,
    };
    if list.is_empty() {
        return Statement::new("No side chat", vec![under]);
    }
    let n = list.len();
    let mut grounds = vec![under, Known::worked_out((), Rule::CountedFromFacts)];
    grounds.extend(list.iter().map(|c| c.archived.ground()));
    let archived = list
        .iter()
        .filter(|c| matches!(c.archived, Known::Recorded { value: true, .. }))
        .count();
    let unknown = list.iter().filter(|c| !c.archived.is_known()).count();
    let text = if unknown > 0 {
        format!(
            "{n} {}; whether {} archived is not known",
            chats(n),
            if n == 1 { "it is" } else { "they are" }
        )
    } else if archived == n {
        format!("{n} {}, archived", chats(n))
    } else if archived == 0 {
        format!("{n} {}, not archived", chats(n))
    } else {
        format!("{n} {}, {archived} archived", chats(n))
    };
    Statement::new(text, grounds)
}

/// What the tree's tokens leave out: the tokens of the side chats split from its sessions. A side chat's file repeats
/// the records of the session it was split from up to the fork, and no record separates that copied part, so the note
/// carries a not known.
fn side_note(input: &ScreensInput, rows: &[&ScreenSession]) -> Statement {
    let mut grounds: Vec<Known<()>> = Vec::new();
    let mut ids: Vec<&str> = Vec::new();
    for s in rows {
        match &s.side_chats {
            Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
                grounds.push(s.side_chats.ground());
                ids.extend(value.iter().map(|c| c.id.as_str()));
            }
            Known::NotKnown { why } => return not_known("Its side chats", why.clone()),
        }
    }
    if ids.is_empty() {
        return Statement::new(
            "No side chat was split from a session of this tree",
            grounds,
        );
    }
    let n = ids.len();
    let mut sum = 0.0;
    let mut missing = false;
    for id in &ids {
        match input
            .sessions
            .iter()
            .find(|o| o.id == *id)
            .map(|o| tokens_of(input, o))
        {
            Some(Ok((t, under))) => {
                sum += t;
                grounds.push(under);
            }
            Some(Err(why)) => {
                missing = true;
                grounds.push(Known::not_known(why));
            }
            None => {
                missing = true;
                grounds.push(Known::not_known(Why::NoRecord));
            }
        }
    }
    grounds.push(Known::worked_out((), Rule::CountedFromFacts));
    // the part copied from the session it was split from is not separated in any record
    grounds.push(Known::not_known(Why::NoRecord));
    let (whose, are, them, they) = if n == 1 {
        (
            "The side chat\u{2019}s".to_owned(),
            "is",
            "it",
            "the session it was",
        )
    } else {
        (
            format!("The {n} side chats\u{2019}"),
            "are",
            "them",
            "the sessions they were",
        )
    };
    let (amount, are) = if missing {
        ("tokens".to_owned(), "are")
    } else {
        (format!("{} M", m1(sum)), are)
    };
    Statement::new(
        format!(
            "{whose} {amount} {are} left out: part of {them} is copied from {they} split from."
        ),
        grounds,
    )
}

/// How its word is known: the rule behind the word, in words.
fn how_word(s: &ScreenSession) -> Statement {
    let (w, under) = match value("How its word is known", &s.said.word) {
        Ok(x) => x,
        Err(gap) => return gap,
    };
    let text = match w {
        Word::Working => "It is in a turn: its last record is younger than the in-turn time.",
        Word::AsksYou => "Its last turn asked you a question and no answer from you follows.",
        Word::StoppedNoReport => {
            "Its last turn ended and no report follows it. A plan step was in progress and nothing it started is working."
        }
        Word::Reported => "Its last turn ended with a report.",
        Word::NewReport => {
            "Its last turn ended with a report written while no message came from you in this project."
        }
        Word::Finished => "The app's record or its last report says it is finished.",
    };
    Statement::new(text, vec![under])
}

/// Why it stopped: never recorded for a session that stopped with no report.
fn why_stopped(s: &ScreenSession) -> Statement {
    match value("Why it stopped", &s.said.word) {
        Ok((Word::StoppedNoReport, _)) => Statement::new(
            "Why it stopped is not recorded.",
            vec![Known::not_known(Why::NoRecord)],
        ),
        Ok((_, under)) => Statement::new("It did not stop without a report", vec![under]),
        Err(gap) => gap,
    }
}

/// The words of a plan step's status.
fn step_state(status: Option<&str>) -> Option<&'static str> {
    match status? {
        "completed" => Some("done"),
        "in_progress" => Some("in progress"),
        "pending" => Some("not begun"),
        _ => None,
    }
}

/// "3 steps, 0 marked done" and each step with its state.
fn plan_steps(input: &ScreensInput, s: &ScreenSession) -> (Statement, Vec<Statement>) {
    let read = input.made.ground();
    let Some(steps) = &s.plan else {
        return (not_sent("Plan"), Vec::new());
    };
    if steps.is_empty() {
        return (Statement::new("It has no plan", vec![read]), Vec::new());
    }
    let done = steps
        .iter()
        .filter(|p| step_state(p.status.as_deref()) == Some("done"))
        .count();
    let head = Statement::new(
        format!(
            "{} {}, {done} marked done",
            steps.len(),
            if steps.len() == 1 { "step" } else { "steps" }
        ),
        vec![read.clone(), Known::worked_out((), Rule::CountedFromFacts)],
    );
    let each = steps
        .iter()
        .map(|p| match (&p.text, step_state(p.status.as_deref())) {
            (Some(t), Some(st)) => Statement::new(format!("{t} \u{b7} {st}"), vec![read.clone()]),
            (Some(t), None) => Statement::new(
                format!("{t} \u{b7} its state is not known"),
                vec![read.clone(), Known::not_known(Why::NoRecord)],
            ),
            (None, _) => not_known("The step", Why::NoRecord),
        })
        .collect();
    (head, each)
}

/// The tokens of the tree against its cap, and the cap in the record's own words.
fn tree_tokens(input: &ScreensInput, s: &ScreenSession) -> (Statement, Statement) {
    let counted = Known::worked_out((), Rule::CountedFromFacts);
    let tokens = match (tokens_of(input, s), &s.said.cap) {
        (Err(why), _) => not_known("Tokens of its tree", why),
        (Ok((t, under)), Known::Recorded { value, .. } | Known::WorkedOut { value, .. })
            if value.tokens > 0.0 =>
        {
            Statement::new(
                format!(
                    "{} of {:.0} M, {:.0} % of the cap",
                    m1(t),
                    value.tokens / 1_000_000.0,
                    (t / value.tokens * 100.0).floor()
                ),
                vec![under, s.said.cap.ground(), counted],
            )
        }
        (Ok((t, under)), _) => Statement::new(format!("{} M", m1(t)), vec![under, counted]),
    };
    let cap = match &s.said.cap {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => Statement::new(
            format!("\u{201c}{}\u{201d}", value.quote),
            vec![s.said.cap.ground()],
        ),
        Known::NotKnown {
            why:
                why @ (Why::SourceAbsent {
                    source: Source::Briefs,
                }
                | Why::NoRecord),
        } => Statement::new("No cap in its records", vec![Known::not_known(why.clone())]),
        Known::NotKnown { why } => not_known("Its cap", why.clone()),
    };
    (tokens, cap)
}

fn panel(
    input: &ScreensInput,
    s: &ScreenSession,
    kids: &[&ScreenSession],
    tz: Option<f64>,
) -> TreePanel {
    let (plan, plan_steps) = plan_steps(input, s);
    let (report_at, last_report) = match value("Its last report", &s.said.reports) {
        Ok((list, under)) => match list.last() {
            Some(r) => (
                when(input, r.ms, &under, tz, "When it last reported"),
                Statement::new(format!("\u{201c}{}\u{201d}", r.text), vec![under]),
            ),
            None => (
                Statement::new("It has not reported", vec![under.clone()]),
                Statement::new("It has written no report", vec![under]),
            ),
        },
        Err(gap) => (
            Statement::new("When it last reported: not known", gap.under.clone()),
            gap,
        ),
    };
    let (word_at, last_word) = match value("Your last word", &s.said.last_word) {
        Ok((q, under)) => (
            when(input, q.ms, &under, tz, "When you last wrote to it"),
            Statement::new(format!("\u{201c}{}\u{201d}", q.text), vec![under]),
        ),
        Err(gap) => (
            Statement::new("When you last wrote to it: not known", gap.under.clone()),
            gap,
        ),
    };
    let (tokens, cap) = tree_tokens(input, s);
    TreePanel {
        how_word: how_word(s),
        why_stopped: why_stopped(s),
        plan,
        plan_steps,
        report_at,
        last_report,
        word_at,
        last_word,
        tokens,
        cap,
        last_record: last_record_ago(input, s, tz),
        side_note: side_note(
            input,
            &std::iter::once(s)
                .chain(kids.iter().copied())
                .collect::<Vec<_>>(),
        ),
    }
}

impl Says for Tree {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![&self.title, &self.shown];
        for r in &self.rows {
            out.extend([
                &r.title,
                &r.word,
                &r.reported,
                &r.plan,
                &r.reason,
                &r.continued_by,
                &r.tokens,
            ]);
        }
        let p = &self.panel;
        out.extend([&p.how_word, &p.why_stopped, &p.plan]);
        out.extend(&p.plan_steps);
        out.extend([
            &p.report_at,
            &p.last_report,
            &p.word_at,
            &p.last_word,
            &p.tokens,
            &p.cap,
        ]);
        // added after the panel (ts-W4), so every place before them stays: the panel's last record and side note,
        // then each row's last record and side chats
        out.extend([&p.last_record, &p.side_note]);
        for r in &self.rows {
            out.extend([&r.last_record, &r.side_chats]);
        }
        out
    }
}
