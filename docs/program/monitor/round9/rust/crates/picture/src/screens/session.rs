//! One session: what it left (picture 05): its report and earlier reports, the files it wrote, its commits and checks, its
//! helpers by label with model, time and tokens, its refused calls with what followed, its tokens against its cap, and
//! its plan as left.
//!
//! Every statement rests on the facts it reads and carries the weakest of them (R-090). A fact the data does not carry,
//! or a source this machine does not have (no hook logs, no brief with a cap, no desktop app), makes the statement that
//! needs it "not known" with that reason; nothing is guessed. The lists of the screen come after a head that says how
//! many entries follow it in its first word ("3 earlier reports", "4 helpers, all finished"): the page reads the
//! count there. A head that is not a count ("None found", "... not known") is followed by none.

use super::question::{clock, title, value};
use super::{Says, not_known, not_sent};
use crate::layout::input::{ScreenHelper, ScreenSession, ScreensInput};
use truth::said::{CheckRun, Commit, Refusal, Report};
use truth::{Known, Rule, Source, Starter, Statement, Why};

/// A helper whose end is at least this many minutes past its start is still running: the reader writes the end of a
/// running helper far past every record (`OPEN_PAD`, 100 000 minutes).
const RUNNING_FROM: f64 = 50_000.0;
const MIN_MS: f64 = 60_000.0;
const SEC_MS: f64 = 1_000.0;

/// One helper of the session: what it was started for, its model, how long it ran and its tokens.
#[derive(Debug, Clone, PartialEq)]
pub struct HelperRow {
    pub label: Statement,
    pub model: Statement,
    pub ran: Statement,
    pub tokens: Statement,
}

/// One step of the plan as left: its state and its words.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanLine {
    pub state: Statement,
    pub text: Statement,
}

/// What the screen of one session says, in the order the page draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionPage {
    /// The session's id.
    pub session: String,
    /// Its title.
    pub header: Statement,
    /// Its status word.
    pub word: Statement,
    /// Who started it.
    pub started: Statement,
    /// The kind of job its title names.
    pub kind: Statement,
    /// When it last reported.
    pub reported: Statement,
    /// Its last report, quoted in full.
    pub report: Statement,
    /// "3 earlier reports", then those, newest first.
    pub earlier_head: Statement,
    pub earlier_reports: Vec<Statement>,
    /// "8 files", then their paths.
    pub files_head: Statement,
    pub files: Vec<Statement>,
    /// "Files made by commands or downloads are not tracked": not known.
    pub untracked: Statement,
    /// "2 commits", then those; "None found".
    pub commits_head: Statement,
    pub commits: Vec<Statement>,
    /// "2 checks run", then those; "No test or check run found in its record".
    pub checks_head: Statement,
    pub checks: Vec<Statement>,
    /// Its tokens and its helpers' together.
    pub tokens: Statement,
    /// "Itself 17.7 M, its helpers 6.3 M".
    pub split: Statement,
    /// Its cap and how much of it is used, or "No cap in its records".
    pub cap: Statement,
    /// "4 helpers, all finished", then each helper's row.
    pub helpers_head: Statement,
    pub helpers: Vec<HelperRow>,
    /// "5 refused calls", then each with what followed.
    pub refusals_head: Statement,
    pub refusals: Vec<Statement>,
    /// "3 steps of its plan", then each step.
    pub plan_head: Statement,
    pub plan: Vec<PlanLine>,
    /// Whether its plan was closed when it reported.
    pub plan_note: Statement,
}

/// The screen of `session`.
#[must_use]
pub fn session(input: &ScreensInput, session: &str) -> SessionPage {
    session_at(input, session, None)
}

/// The screen of `session`, its times written in the page's time zone (`tz_minutes` east of UTC); without one no time
/// of day is made up.
#[must_use]
pub fn session_at(input: &ScreensInput, session: &str, tz_minutes: Option<f64>) -> SessionPage {
    let Some(s) = input.sessions.iter().find(|s| s.id == session) else {
        return none(session);
    };
    let read = input.made.ground();
    let (reported, report, earlier_head, earlier_reports) = reports_of(input, s, tz_minutes);
    let (files_head, files) = files_wrote(s, &read);
    let (commits_head, commits) = commits_of(s);
    let (checks_head, checks) = checks_of(s);
    let (helpers_head, helpers) = helpers_of(s, &read);
    let (plan_head, plan, plan_note) = plan_of(s, &read);
    let (tokens, split, cap) = tokens_of(s, &read);
    SessionPage {
        session: session.to_owned(),
        header: Statement::new(title(s), vec![read]),
        word: word(s),
        started: started(input, s),
        kind: kind(s),
        reported,
        report,
        earlier_head,
        earlier_reports,
        files_head,
        files,
        untracked: untracked(),
        commits_head,
        commits,
        checks_head,
        checks,
        tokens,
        split,
        cap,
        helpers_head,
        helpers,
        refusals_head: refusals_head(input, s),
        refusals: refusals(input, s, tz_minutes),
        plan_head,
        plan,
        plan_note,
    }
}

/// The screen of a session the data does not hold: every statement not known, there being no record of it.
fn none(session: &str) -> SessionPage {
    let gap = |what: &str| not_known(what, Why::NoRecord);
    SessionPage {
        session: session.to_owned(),
        header: gap("Session"),
        word: gap("Status"),
        started: gap("Started by"),
        kind: gap("Kind of job"),
        reported: gap("Its last report"),
        report: gap("Its report"),
        earlier_head: gap("Earlier reports"),
        earlier_reports: Vec::new(),
        files_head: gap("Files it wrote"),
        files: Vec::new(),
        untracked: untracked(),
        commits_head: gap("Commits"),
        commits: Vec::new(),
        checks_head: gap("Tests and checks"),
        checks: Vec::new(),
        tokens: gap("Its tokens"),
        split: gap("Its tokens by who spent them"),
        cap: gap("Its cap"),
        helpers_head: gap("Helpers"),
        helpers: Vec::new(),
        refusals_head: gap("Refused calls"),
        refusals: Vec::new(),
        plan_head: gap("Its plan"),
        plan: Vec::new(),
        plan_note: gap("Whether its plan was closed"),
    }
}

/// The statement that is not known for the reason a fact gives.
fn gap_of<T>(what: &str, fact: &Known<T>) -> Statement {
    match fact {
        Known::NotKnown { why } => not_known(what, why.clone()),
        Known::Recorded { .. } | Known::WorkedOut { .. } => not_sent(what),
    }
}

/// How many: "1 file", "8 files".
fn counted(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

/// Tokens in the pictures' words: "17.7 M", "52 k".
fn millions(tokens: f64) -> String {
    if tokens >= 100_000.0 {
        format!("{:.1} M", tokens / 1_000_000.0)
    } else {
        format!("{:.0} k", tokens / 1_000.0)
    }
}

fn word(s: &ScreenSession) -> Statement {
    let st = match &s.said.word {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
            Statement::new(value.word(), vec![s.said.word.ground()])
        }
        Known::NotKnown { why } => not_known("Status", why.clone()),
    };
    st.about(&s.id, &s.said.word)
}

fn started(input: &ScreensInput, s: &ScreenSession) -> Statement {
    let st = match &s.starter {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
            let who = match value {
                Starter::You => "you".to_owned(),
                Starter::Session { id } => input
                    .sessions
                    .iter()
                    .find(|o| o.id == *id)
                    .map_or_else(|| id.clone(), |o| title(o).to_owned()),
            };
            Statement::new(format!("Started by {who}"), vec![s.starter.ground()])
        }
        Known::NotKnown { why } => not_known("Started by", why.clone()),
    };
    st.about(&s.id, &s.starter)
}

fn kind(s: &ScreenSession) -> Statement {
    match value("Kind of job", &s.said.kind) {
        Ok((k, under)) => Statement::new(k.clone(), vec![under]),
        Err(gap) => gap,
    }
}

/// The time of a report: "Reported 19:21" in the page's time zone, else how long before the reading.
fn reported_at(
    input: &ScreensInput,
    last: &Report,
    under: &Known<()>,
    tz: Option<f64>,
) -> Statement {
    let made = value("The reading", &input.made).ok().map(|(made, u)| {
        let min = ((*made - last.ms) / MIN_MS).floor().max(0.0);
        (min, u)
    });
    let rule = Known::worked_out((), Rule::CountedFromFacts);
    match (tz, made) {
        (Some(z), Some((min, u))) => Statement::new(
            format!(
                "Reported {}, {min} min before this was read",
                clock(last.ms, z)
            ),
            vec![under.clone(), u, rule],
        ),
        (Some(z), None) => Statement::new(
            format!("Reported {}", clock(last.ms, z)),
            vec![under.clone()],
        ),
        (None, Some((min, u))) => Statement::new(
            format!("Reported {min} min before this was read"),
            vec![under.clone(), u, rule],
        ),
        (None, None) => not_sent("When it reported"),
    }
}

/// When it reported, its last report quoted, and the earlier reports newest first.
fn reports_of(
    input: &ScreensInput,
    s: &ScreenSession,
    tz: Option<f64>,
) -> (Statement, Statement, Statement, Vec<Statement>) {
    let (list, under) = match value("Its report", &s.said.reports) {
        Ok(r) => r,
        Err(gap) => {
            let again = |what: &str| gap_of(what, &s.said.reports);
            return (
                again("Its last report"),
                gap,
                again("Earlier reports"),
                Vec::new(),
            );
        }
    };
    let quote =
        |r: &Report| Statement::new(format!("\u{201c}{}\u{201d}", r.text), vec![under.clone()]);
    let Some((last, before)) = list.split_last() else {
        let said = |text: &str| Statement::new(text, vec![under.clone()]);
        return (
            said("It has not reported"),
            said("It has written no report"),
            said("No earlier report"),
            Vec::new(),
        );
    };
    let earlier: Vec<Statement> = before.iter().rev().map(quote).collect();
    let head = match earlier.len() {
        0 => Statement::new("No earlier report", vec![under.clone()]),
        n => Statement::new(
            counted(n, "earlier report", "earlier reports"),
            vec![under.clone(), Known::worked_out((), Rule::CountedFromFacts)],
        ),
    };
    (
        reported_at(input, last, &under, tz),
        quote(last),
        head,
        earlier,
    )
}

/// "8 files" and each path with the tool of its first call and how many calls wrote it.
fn files_wrote(s: &ScreenSession, read: &Known<()>) -> (Statement, Vec<Statement>) {
    let Some(list) = &s.wrote else {
        return (not_sent("Files it wrote"), Vec::new());
    };
    if list.is_empty() {
        return (
            Statement::new("No file written by a call found", vec![read.clone()]),
            Vec::new(),
        );
    }
    let head = Statement::new(
        counted(list.len(), "file", "files"),
        vec![read.clone(), Known::worked_out((), Rule::CountedFromFacts)],
    );
    let each = list
        .iter()
        .map(|f| {
            Statement::new(
                format!("{} ({}, {})", f.path, f.tool, calls(f.n)),
                vec![read.clone()],
            )
        })
        .collect();
    (head, each)
}

/// "1 call", "3 calls" of a count the data holds as a number.
fn calls(n: f64) -> String {
    if (n - 1.0).abs() < 0.5 {
        "1 call".to_owned()
    } else {
        format!("{n:.0} calls")
    }
}

/// What the page cannot know: a file a command made is not in any call's arguments.
fn untracked() -> Statement {
    not_known(
        "Files made by commands or downloads are not tracked",
        Why::NoRecord,
    )
}

/// "None found" or the commits, each with its hash and the first line of its message.
fn commits_of(s: &ScreenSession) -> (Statement, Vec<Statement>) {
    let (list, under): (&Vec<Commit>, Known<()>) = match value("Commits", &s.said.commits) {
        Ok(r) => r,
        Err(gap) => return (gap, Vec::new()),
    };
    if list.is_empty() {
        return (Statement::new("None found", vec![under]), Vec::new());
    }
    let head = Statement::new(
        counted(list.len(), "commit", "commits"),
        vec![under.clone(), Known::worked_out((), Rule::CountedFromFacts)],
    );
    let each = list
        .iter()
        .map(|c| Statement::new(format!("{} {}", c.hash, c.message), vec![under.clone()]))
        .collect();
    (head, each)
}

/// "No test or check run found" or the checks, each with how it ended as its result says.
fn checks_of(s: &ScreenSession) -> (Statement, Vec<Statement>) {
    let (list, under): (&Vec<CheckRun>, Known<()>) = match value("Tests and checks", &s.said.checks)
    {
        Ok(r) => r,
        Err(gap) => return (gap, Vec::new()),
    };
    if list.is_empty() {
        return (
            Statement::new("No test or check run found in its record", vec![under]),
            Vec::new(),
        );
    }
    let head = Statement::new(
        counted(list.len(), "check run", "checks run"),
        vec![under.clone(), Known::worked_out((), Rule::CountedFromFacts)],
    );
    let each = list
        .iter()
        .map(|c| {
            let how = match &c.passed {
                Known::Recorded { value: true, .. } | Known::WorkedOut { value: true, .. } => {
                    "passed"
                }
                Known::Recorded { .. } | Known::WorkedOut { .. } => "failed",
                Known::NotKnown { .. } => "its result is not known",
            };
            Statement::new(
                format!("{}: {how}", c.command),
                vec![under.clone(), c.passed.ground()],
            )
        })
        .collect();
    (head, each)
}

/// Whether the helper is still running, from the end the reader writes.
fn running(h: &ScreenHelper) -> bool {
    h.end - h.start >= RUNNING_FROM
}

/// "4 helpers, all finished" and each helper by label, model, time and tokens.
fn helpers_of(s: &ScreenSession, read: &Known<()>) -> (Statement, Vec<HelperRow>) {
    let Some(list) = &s.helpers else {
        return (not_sent("Helpers"), Vec::new());
    };
    if list.is_empty() {
        return (
            Statement::new("It has started no helper", vec![read.clone()]),
            Vec::new(),
        );
    }
    let counted_from = Known::worked_out((), Rule::CountedFromFacts);
    let going = list.iter().filter(|h| running(h)).count();
    let tail = match going {
        0 if list.len() == 1 => "finished".to_owned(),
        0 => "all finished".to_owned(),
        n => format!("{n} running"),
    };
    let head = Statement::new(
        format!("{}, {tail}", counted(list.len(), "helper", "helpers")),
        vec![read.clone(), counted_from.clone()],
    );
    let rows = list
        .iter()
        .map(|h| HelperRow {
            label: match &h.label {
                Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
                    Statement::new(value.clone(), vec![h.label.ground()])
                }
                Known::NotKnown { why } => not_known("What it was started for", why.clone()),
            },
            model: if h.model.trim().is_empty() {
                not_known("Model", Why::NoRecord)
            } else {
                Statement::new(h.model.clone(), vec![read.clone()])
            },
            ran: ran(h, read, &counted_from),
            tokens: if h.tokens > 0.0 {
                Statement::new(millions(h.tokens), vec![read.clone()])
            } else {
                not_known("Tokens", Why::NoRecord)
            },
        })
        .collect();
    (head, rows)
}

fn ran(h: &ScreenHelper, read: &Known<()>, counted_from: &Known<()>) -> Statement {
    let min = h.end - h.start;
    if running(h) {
        return Statement::new("running now", vec![read.clone(), counted_from.clone()]);
    }
    if !min.is_finite() || min < 0.0 {
        return not_known("How long it ran", Why::NoRecord);
    }
    let text = if min < 1.0 {
        "under 1 min".to_owned()
    } else {
        format!("{min:.0} min")
    };
    Statement::new(text, vec![read.clone(), counted_from.clone()])
}

/// The refusals of this session in the data's list of every refused call: the ones that are this session's, and the
/// list they are read from.
fn refusals_of<'a>(
    input: &'a ScreensInput,
    s: &ScreenSession,
) -> Result<(Vec<&'a Refusal>, Known<()>), Statement> {
    let (all, under) = value("Refused calls", &input.day.refusals)?;
    Ok((all.iter().filter(|r| r.session == s.id).collect(), under))
}

fn refusals_head(input: &ScreensInput, s: &ScreenSession) -> Statement {
    match refusals_of(input, s) {
        Err(gap) => gap,
        Ok((mine, under)) if mine.is_empty() => {
            Statement::new("No refused call found", vec![under])
        }
        Ok((mine, under)) => Statement::new(
            counted(mine.len(), "refused call", "refused calls"),
            vec![under, Known::worked_out((), Rule::CountedFromFacts)],
        ),
    }
}

/// Each refused call: when, by which hook, in its words, and what the session did next.
fn refusals(input: &ScreensInput, s: &ScreenSession, tz: Option<f64>) -> Vec<Statement> {
    let Ok((mine, under)) = refusals_of(input, s) else {
        return Vec::new();
    };
    mine.into_iter()
        .map(|r| {
            let at = tz.map_or_else(String::new, |z| format!(" at {}", clock(r.ms, z)));
            let words = match &r.words {
                Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
                    format!(": {value}")
                }
                Known::NotKnown { .. } => ", its words are not known".to_owned(),
            };
            let next = match &r.next {
                Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
                    let secs = ((value.ms - r.ms) / SEC_MS).round().max(0.0);
                    format!(". It passed {secs:.0} s later: {}", value.what)
                }
                Known::NotKnown { .. } => ". What it did next is not known".to_owned(),
            };
            Statement::new(
                format!("Refused{at} by {}{words}{next}", r.hook),
                vec![under.clone(), r.words.ground(), r.next.ground()],
            )
        })
        .collect()
}

/// Its tokens, who spent them, and its cap with how much of it is used.
fn tokens_of(s: &ScreenSession, read: &Known<()>) -> (Statement, Statement, Statement) {
    let counted_from = Known::worked_out((), Rule::CountedFromFacts);
    let total = s.tokens_total.filter(|t| t.is_finite() && *t > 0.0);
    let tokens = match total {
        Some(t) => Statement::new(millions(t), vec![read.clone(), counted_from.clone()]),
        None => not_known("Its tokens", Why::NoRecord),
    };
    let split = match (total, &s.helpers) {
        (Some(t), Some(list)) => {
            let theirs: f64 = list.iter().map(|h| h.tokens.max(0.0)).sum();
            Statement::new(
                format!(
                    "Itself {}, its helpers {}",
                    millions((t - theirs).max(0.0)),
                    millions(theirs)
                ),
                vec![read.clone(), counted_from.clone()],
            )
        }
        _ => not_known("Its tokens by who spent them", Why::NoRecord),
    };
    let cap = match &s.said.cap {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => {
            let mut under = vec![s.said.cap.ground()];
            let text = match total {
                Some(t) => {
                    under.extend([read.clone(), counted_from]);
                    format!(
                        "{:.0} % of its {} cap, \u{201c}{}\u{201d}",
                        (t / value.tokens * 100.0).round(),
                        millions(value.tokens),
                        value.quote
                    )
                }
                None => format!(
                    "Cap {}, \u{201c}{}\u{201d}",
                    millions(value.tokens),
                    value.quote
                ),
            };
            Statement::new(text, under)
        }
        Known::NotKnown {
            why:
                why @ (Why::SourceAbsent {
                    source: Source::Briefs,
                }
                | Why::NoRecord),
        } => Statement::new("No cap in its records", vec![Known::not_known(why.clone())]),
        Known::NotKnown { why } => not_known("Its cap", why.clone()),
    };
    (tokens, split, cap)
}

/// The words of a plan step's status.
fn step_state(status: Option<&str>) -> Option<&'static str> {
    match status? {
        "completed" => Some("done"),
        "in_progress" => Some("in progress"),
        "pending" => Some("not started"),
        _ => None,
    }
}

/// The plan as it was left: each step with its state, and whether it was closed when the session reported.
fn plan_of(s: &ScreenSession, read: &Known<()>) -> (Statement, Vec<PlanLine>, Statement) {
    let Some(steps) = &s.plan else {
        return (
            not_sent("Its plan"),
            Vec::new(),
            not_sent("Whether its plan was closed"),
        );
    };
    if steps.is_empty() {
        return (
            Statement::new("It has no plan", vec![read.clone()]),
            Vec::new(),
            Statement::new("There is no plan to close", vec![read.clone()]),
        );
    }
    let lines: Vec<PlanLine> = steps
        .iter()
        .map(|p| PlanLine {
            state: step_state(p.status.as_deref()).map_or_else(
                || not_known("State of the step", Why::NoRecord),
                |w| Statement::new(w, vec![read.clone()]),
            ),
            text: p.text.as_ref().map_or_else(
                || not_known("The step", Why::NoRecord),
                |t| Statement::new(t.clone(), vec![read.clone()]),
            ),
        })
        .collect();
    let counted_from = Known::worked_out((), Rule::CountedFromFacts);
    let head = Statement::new(
        counted(lines.len(), "step of its plan", "steps of its plan"),
        vec![read.clone(), counted_from.clone()],
    );
    let open = steps
        .iter()
        .filter(|p| step_state(p.status.as_deref()) != Some("done"))
        .count();
    let reported = matches!(
        &s.said.reports,
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } if !value.is_empty()
    );
    let note = if open == 0 {
        Statement::new(
            "Its plan is closed: every step is done",
            vec![read.clone(), counted_from],
        )
    } else if reported {
        Statement::new(
            format!(
                "It reported with {open} of {} steps not done: its plan was not closed",
                steps.len()
            ),
            vec![read.clone(), s.said.reports.ground(), counted_from],
        )
    } else {
        Statement::new(
            format!("{open} of {} steps are not done", steps.len()),
            vec![read.clone(), counted_from],
        )
    };
    (head, lines, note)
}

impl Says for SessionPage {
    fn statements(&self) -> Vec<&Statement> {
        let mut out = vec![
            &self.header,
            &self.word,
            &self.started,
            &self.kind,
            &self.reported,
            &self.report,
            &self.earlier_head,
        ];
        out.extend(&self.earlier_reports);
        out.push(&self.files_head);
        out.extend(&self.files);
        out.push(&self.untracked);
        out.push(&self.commits_head);
        out.extend(&self.commits);
        out.push(&self.checks_head);
        out.extend(&self.checks);
        out.extend([&self.tokens, &self.split, &self.cap, &self.helpers_head]);
        for h in &self.helpers {
            out.extend([&h.label, &h.model, &h.ran, &h.tokens]);
        }
        out.push(&self.refusals_head);
        out.extend(&self.refusals);
        out.push(&self.plan_head);
        for p in &self.plan {
            out.extend([&p.state, &p.text]);
        }
        out.push(&self.plan_note);
        out
    }
}
