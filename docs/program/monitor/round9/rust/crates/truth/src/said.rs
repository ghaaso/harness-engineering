//! The facts the screens of 8 December show (R-092, R-095 to R-103), as the reader sends them and the picture reads them.
//!
//! One definition for both sides: the reader serialises these types into `/data.json` (flattened into a session and into
//! the day's data), the picture deserialises them. Every field is a [`Known`]: recorded with its place, worked out by a
//! named rule, or not known with the reason. A field the data does not carry is not sent ([`crate::not_sent`]): it is
//! left out of the JSON when written and reads back as not known, so data made before these fields existed reads the
//! same as data that does not fill them, and no default value stands in for a fact.

use crate::{Basis, Known, Starter, Stated};
use serde::{Deserialize, Serialize};

/// A session's status word on the screens (R-092): the seven words of the pictures less "not known", which is
/// [`Known::NotKnown`]. "Continued by" is a relation between sessions, not a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Word {
    /// In a turn.
    #[serde(rename = "working")]
    Working,
    /// A report or a question card carries a question and no answer follows.
    #[serde(rename = "asks you")]
    AsksYou,
    /// Its last turn ended with no report after it, a plan step was in progress and nothing it started works.
    #[serde(rename = "stopped with no report")]
    StoppedNoReport,
    /// Its last turn ended with a report, whose words are quoted and not judged.
    #[serde(rename = "reported")]
    Reported,
    /// A report written while no message came from him in the project, until he marks it seen or writes again.
    #[serde(rename = "new report")]
    NewReport,
    /// The app's record or its last report says so.
    #[serde(rename = "finished")]
    Finished,
}

impl Word {
    /// Every word, in the order the screens list them.
    pub const ALL: [Self; 6] = [
        Self::Working,
        Self::AsksYou,
        Self::StoppedNoReport,
        Self::Reported,
        Self::NewReport,
        Self::Finished,
    ];

    /// The word on the page.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Working => "working",
            Self::AsksYou => "asks you",
            Self::StoppedNoReport => "stopped with no report",
            Self::Reported => "reported",
            Self::NewReport => "new report",
            Self::Finished => "finished",
        }
    }
}

impl Stated for Word {
    const FACT: crate::Fact = crate::Fact::Status;
    fn words(&self) -> String {
        self.word().to_string()
    }
}

/// A closing report of a session, quoted in full (the app's `wrap_up` recap).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// When it was written (epoch ms).
    pub ms: f64,
    /// Its words, as written.
    pub text: String,
}

/// Where a question to him comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AskFrom {
    /// The question of a closing report (`wrap_up`'s `ask`), with its offered answers (`actions`).
    Report,
    /// A question card (`AskUserQuestion`), with its options.
    Card,
}

/// A question a session put to him, with the answers it offers, in order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ask {
    /// When it was asked (epoch ms).
    pub ms: f64,
    /// The question in its own words.
    pub question: String,
    /// The answers it offers, in order; empty when it offers none.
    pub answers: Vec<String>,
    pub from: AskFrom,
}

/// His words to a session (his last message to it, the reason line of picture 02).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Quote {
    /// When he wrote them (epoch ms).
    pub ms: f64,
    pub text: String,
}

/// A plan's bar: steps done of all, and the step in progress.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanBar {
    pub done: u32,
    pub total: u32,
    /// The text of the step in progress; `None` when no step is in progress (a fact, not a gap).
    pub current: Option<String>,
}

/// A token cap a record states, quoted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cap {
    /// The cap in tokens.
    pub tokens: f64,
    /// The record's words that state it ("token limit 5.5 M", "under your 110 M cap").
    pub quote: String,
}

/// A commit a session made, from its shell calls and their results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Commit {
    pub ms: f64,
    /// The commit's short hash as the result printed it.
    pub hash: String,
    /// Its message's first line.
    pub message: String,
}

/// A test or check a session ran, from its shell calls and their results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckRun {
    pub ms: f64,
    /// The command as called.
    pub command: String,
    /// Whether it passed, as its result says, or not known.
    pub passed: Known<bool>,
}

/// The sessions under a session: how many, in how many layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Under {
    pub sessions: u32,
    pub layers: u32,
}

/// What a refusal was followed by: the next allowed call of the same session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NextTry {
    /// When the call was allowed (epoch ms).
    pub ms: f64,
    /// What the allowed call was, in plain words ("started all 3 again as collect:").
    pub what: String,
}

/// Where a refusal was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefusalFrom {
    /// The session's own file: a hook's block (`hookErrors`, a refused tool result). Anyone's Claude Code has it.
    Transcript,
    /// A hook's log (`.claude/logs/*.jsonl`).
    HookLog,
}

/// A refused call (R-097).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Refusal {
    /// The session's id.
    pub session: String,
    pub ms: f64,
    /// The hook that refused, as the record names it.
    pub hook: String,
    /// The hook's own words, or not known.
    pub words: Known<String>,
    /// The next allowed call of the same session, or not known.
    pub next: Known<NextTry>,
    pub from: RefusalFrom,
}

/// One window of the plan's meter as a session read it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeterWindow {
    /// "five-hour", "week", ...
    pub label: String,
    pub percent_used: f64,
    /// When it resets, as the reading says it.
    pub resets: String,
}

/// The plan's meter: the last reading a session made (`get_usage`); there is no live source (R-098).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Meter {
    /// When it was read (epoch ms).
    pub read_ms: f64,
    /// The session that read it.
    pub session: String,
    pub windows: Vec<MeterWindow>,
}

/// Where the stretch while he was away ends.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StretchEnd {
    /// At his next message (epoch ms).
    Message { ms: f64 },
    /// It is open: from his last message to now.
    Now,
}

/// The stretch while he was away (R-096).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Stretch {
    /// His message it starts at (epoch ms).
    pub from_ms: f64,
    pub to: StretchEnd,
}

/// One older top session (R-101): the light list of every session of the projects read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OlderSession {
    pub id: String,
    pub title: String,
    /// Its first and last record over its tree (epoch ms).
    pub first_ms: f64,
    pub last_ms: f64,
    pub starter: Known<Starter>,
    pub under: Known<Under>,
}

/// The texts find searches for one session (R-099).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FindText {
    pub session: String,
    pub title: Known<String>,
    pub first_message: Known<String>,
    pub last_report: Known<String>,
}

/// What the screens read of one session, beyond the fields the views of step 1 read. Flattened into the session's
/// object of `/data.json`; a field not sent is left out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SessionSaid {
    /// Its status word (R-092).
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub word: Known<Word>,
    /// Its closing reports, oldest first.
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub reports: Known<Vec<Report>>,
    /// Its questions to him, oldest first.
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub asks: Known<Vec<Ask>>,
    /// Its first message, as find reads it.
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub first_message: Known<String>,
    /// His last message to it.
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub last_word: Known<Quote>,
    /// Its plan's bar (the app's plan, else a terminal user's task list).
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub plan_bar: Known<PlanBar>,
    /// The kind of job its title names ("analyse", "build").
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub kind: Known<String>,
    /// Its token cap, where a record states one.
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub cap: Known<Cap>,
    /// The tokens of it and every session under it, each message counted once.
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub tree_tokens: Known<f64>,
    /// Its commits.
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub commits: Known<Vec<Commit>>,
    /// Its tests and checks.
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub checks: Known<Vec<CheckRun>>,
    /// When he marked its reports seen (epoch ms).
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub seen: Known<f64>,
    /// The sessions under it.
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub under: Known<Under>,
}

/// Nothing sent: every field not known (`Why::NotSent`), never a value.
impl Default for SessionSaid {
    fn default() -> Self {
        Self {
            word: crate::not_sent(),
            reports: crate::not_sent(),
            asks: crate::not_sent(),
            first_message: crate::not_sent(),
            last_word: crate::not_sent(),
            plan_bar: crate::not_sent(),
            kind: crate::not_sent(),
            cap: crate::not_sent(),
            tree_tokens: crate::not_sent(),
            commits: crate::not_sent(),
            checks: crate::not_sent(),
            seen: crate::not_sent(),
            under: crate::not_sent(),
        }
    }
}

impl SessionSaid {
    /// How each field is known, by its name on the wire, in the order of the fields.
    pub fn bases(&self) -> [(&'static str, Basis); 13] {
        [
            ("word", self.word.basis()),
            ("reports", self.reports.basis()),
            ("asks", self.asks.basis()),
            ("firstMessage", self.first_message.basis()),
            ("lastWord", self.last_word.basis()),
            ("planBar", self.plan_bar.basis()),
            ("kind", self.kind.basis()),
            ("cap", self.cap.basis()),
            ("treeTokens", self.tree_tokens.basis()),
            ("commits", self.commits.basis()),
            ("checks", self.checks.basis()),
            ("seen", self.seen.basis()),
            ("under", self.under.basis()),
        ]
    }
}

/// What the screens read of the day, beyond the fields the views of step 1 read. Flattened into `/data.json`; a field
/// not sent is left out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DaySaid {
    /// Every refused call of the sessions read (R-097).
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub refusals: Known<Vec<Refusal>>,
    /// The plan's meter, the last reading a session made (R-098).
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub meter: Known<Meter>,
    /// The stretch while he was away (R-096).
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub stretch: Known<Stretch>,
    /// Tokens of every session in the 24 hours before the read, each message counted once (R-098).
    #[serde(rename = "tokens24h", skip_serializing_if = "Known::is_not_sent")]
    pub tokens_24h: Known<f64>,
    /// Every older top session, newest record first (R-101).
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub older: Known<Vec<OlderSession>>,
    /// How many sessions of the projects read have a starter that is not known (R-101).
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub older_not_known: Known<u64>,
    /// The texts find searches, one entry per session read (R-099).
    #[serde(skip_serializing_if = "Known::is_not_sent")]
    pub find: Known<Vec<FindText>>,
}

/// Nothing sent: every field not known (`Why::NotSent`), never a value.
impl Default for DaySaid {
    fn default() -> Self {
        Self {
            refusals: crate::not_sent(),
            meter: crate::not_sent(),
            stretch: crate::not_sent(),
            tokens_24h: crate::not_sent(),
            older: crate::not_sent(),
            older_not_known: crate::not_sent(),
            find: crate::not_sent(),
        }
    }
}

impl DaySaid {
    /// How each field is known, by its name on the wire, in the order of the fields.
    pub fn bases(&self) -> [(&'static str, Basis); 7] {
        [
            ("refusals", self.refusals.basis()),
            ("meter", self.meter.basis()),
            ("stretch", self.stretch.basis()),
            ("tokens24h", self.tokens_24h.basis()),
            ("older", self.older.basis()),
            ("olderNotKnown", self.older_not_known.basis()),
            ("find", self.find.basis()),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Place, Rule, Source, Why};

    #[test]
    fn a_session_with_none_of_the_fields_reads_every_one_as_not_sent() {
        let said: Result<SessionSaid, _> = serde_json::from_str(r#"{"id":"a1","name":"x"}"#);
        assert!(
            said.as_ref().is_ok_and(|s| *s == SessionSaid::default()
                && s.bases().iter().all(|(_, b)| *b == Basis::NotKnown)),
            "{said:?}"
        );
    }

    #[test]
    fn a_day_with_none_of_the_fields_reads_every_one_as_not_sent() {
        let said: Result<DaySaid, _> = serde_json::from_str(r#"{"sessions":[],"skipped":0}"#);
        assert!(
            said.as_ref().is_ok_and(|s| *s == DaySaid::default()
                && s.bases().iter().all(|(_, b)| *b == Basis::NotKnown)),
            "{said:?}"
        );
    }

    #[test]
    fn nothing_sent_writes_no_key() {
        let s = serde_json::to_string(&SessionSaid::default()).unwrap_or_default();
        let d = serde_json::to_string(&DaySaid::default()).unwrap_or_default();
        assert_eq!((s.as_str(), d.as_str()), ("{}", "{}"));
    }

    #[test]
    fn a_reason_other_than_not_sent_is_written_and_read_back() {
        let said = SessionSaid {
            cap: Known::not_known(Why::SourceAbsent {
                source: Source::Briefs,
            }),
            word: Known::worked_out(Word::StoppedNoReport, Rule::EndedWithNoReport),
            reports: Known::recorded(
                vec![Report {
                    ms: 1.0,
                    text: "done".to_string(),
                }],
                Place::SessionLine {
                    file: "a.jsonl".to_string(),
                    line: 4,
                },
            ),
            ..SessionSaid::default()
        };
        let text = serde_json::to_string(&said).unwrap_or_default();
        let back: Result<SessionSaid, _> = serde_json::from_str(&text);
        assert!(back.is_ok_and(|b| b == said), "{text}");
    }

    #[test]
    fn every_word_is_its_json_word() {
        for w in Word::ALL {
            let text = serde_json::to_string(&w).unwrap_or_default();
            assert_eq!(text, format!("\"{}\"", w.word()));
        }
    }

    #[test]
    fn every_new_rule_name_is_its_json_word() {
        for r in [
            Rule::EndedWithNoReport,
            Rule::EndedWithAReport,
            Rule::NoMessageFromYouSince,
            Rule::NextAllowedCall,
            Rule::BetweenYourMessages,
            Rule::MatchedYourWords,
        ] {
            let text = serde_json::to_string(&r).unwrap_or_default();
            assert_eq!(text, format!("\"{}\"", r.name()));
        }
    }
}
