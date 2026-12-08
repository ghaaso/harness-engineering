//! How the session tool knows what it shows (R-090; his point 10 of `research-tree/build/briefs/TOOL-REVIEW-2026-12-01.md`:
//! "the tool never shows as fact what it does not know").
//!
//! Every fact the reader gives and every statement the page makes is a [`Known`]: **recorded** (read in a file, with the
//! [`Place`]), **worked out** (by a named [`Rule`]), or **not known** (with the reason, [`Why`]). The mechanisms are
//! borrowed: the provenance of data, and "missing is not a value". There is no way to the value but a `match` with an
//! arm for [`Known::NotKnown`]: `Known` has no `Default`, no `value()`, no `unwrap_or`, no `From<Option<T>>`, and no
//! method that hands out an `Option<T>`. So code that uses "not known" as a value does not compile:
//!
//! ```
//! use truth::{Known, Rule, Status, Why};
//! fn word(k: &Known<Status>) -> &'static str {
//!     match k {
//!         Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => value.word(),
//!         Known::NotKnown { .. } => "not known",
//!     }
//! }
//! assert_eq!(word(&Known::worked_out(Status::Quiet, Rule::JustStopped)), "quiet");
//! assert_eq!(word(&Known::not_known(Why::NoRecord)), "not known");
//! ```
//!
//! A `Known<Status>` is not a `Status`:
//!
//! ```compile_fail,E0308
//! use truth::{Known, Status, Why};
//! let k: Known<Status> = Known::not_known(Why::NoRecord);
//! let s: Status = k;
//! ```
//!
//! There is no fallback that turns "not known" into a value (today's `map_or("ended", …)` fault):
//!
//! ```compile_fail,E0599
//! use truth::{Known, Status, Why};
//! let k: Known<Status> = Known::not_known(Why::NoRecord);
//! let s: Status = k.unwrap_or(Status::Finished);
//! ```
//!
//! ```compile_fail,E0599
//! use truth::{Known, Status, Why};
//! let k: Known<Status> = Known::not_known(Why::NoRecord);
//! let s: Option<&Status> = k.value();
//! ```
//!
//! "Not known" is never a default:
//!
//! ```compile_fail,E0277
//! use truth::{Known, Status};
//! let k: Known<Status> = Default::default();
//! ```
//!
//! A missing value does not become a fact by conversion:
//!
//! ```compile_fail,E0277
//! use truth::{Known, Status};
//! let missing: Option<Status> = None;
//! let k: Known<Status> = missing.into();
//! ```
//!
//! A `match` that forgets "not known" does not compile:
//!
//! ```compile_fail,E0004
//! use truth::{Known, Status};
//! fn word(k: &Known<Status>) -> &'static str {
//!     match k {
//!         Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => value.word(),
//!     }
//! }
//! ```
//!
//! Over JSON a `Known` travels as `{"how": "recorded" | "worked out" | "not known", "value"?, "place" | "rule" | "why"}`,
//! the words of `first-page-poc/build.mjs`, so the first-page oracle and the reader compare directly.

use serde::{Deserialize, Serialize};

pub mod said;

/// A fact with how it is known. The only way to the value is a `match` with an arm for `NotKnown`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "how")]
pub enum Known<T> {
    /// Read in a record, at `place`.
    #[serde(rename = "recorded")]
    Recorded { value: T, place: Place },
    /// Worked out from records by `rule`.
    #[serde(rename = "worked out")]
    WorkedOut { value: T, rule: Rule },
    /// Not known, for the reason `why`. Carries no value, so none can be shown.
    #[serde(rename = "not known")]
    NotKnown { why: Why },
}

impl<T> Known<T> {
    /// A fact read in a record.
    pub const fn recorded(value: T, place: Place) -> Self {
        Self::Recorded { value, place }
    }

    /// A fact worked out by a named rule.
    pub const fn worked_out(value: T, rule: Rule) -> Self {
        Self::WorkedOut { value, rule }
    }

    /// A fact that is not known.
    pub const fn not_known(why: Why) -> Self {
        Self::NotKnown { why }
    }

    /// How it is known, without the value.
    pub const fn basis(&self) -> Basis {
        match self {
            Self::Recorded { .. } => Basis::Recorded,
            Self::WorkedOut { .. } => Basis::WorkedOut,
            Self::NotKnown { .. } => Basis::NotKnown,
        }
    }

    /// Whether there is a value (recorded or worked out).
    pub const fn is_known(&self) -> bool {
        !matches!(self, Self::NotKnown { .. })
    }

    /// The same fact borrowing its value; the place, rule or reason is copied.
    pub fn as_ref(&self) -> Known<&T> {
        match self {
            Self::Recorded { value, place } => Known::Recorded {
                value,
                place: place.clone(),
            },
            Self::WorkedOut { value, rule } => Known::WorkedOut { value, rule: *rule },
            Self::NotKnown { why } => Known::NotKnown { why: why.clone() },
        }
    }

    /// The value changed by `f`, known the same way. "Not known" stays not known: `f` is not called.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Known<U> {
        match self {
            Self::Recorded { value, place } => Known::Recorded {
                value: f(value),
                place,
            },
            Self::WorkedOut { value, rule } => Known::WorkedOut {
                value: f(value),
                rule,
            },
            Self::NotKnown { why } => Known::NotKnown { why },
        }
    }

    /// What the fact rests on, without its value: the record under a statement (`Statement::under`).
    pub fn ground(&self) -> Known<()> {
        self.as_ref().map(|_| ())
    }

    /// Whether the data given to the page did not carry the fact (`Why::NotSent`). A field of the screens' data that is
    /// not sent is left out of the JSON, so data made before the field existed and data that does not fill it read the
    /// same: not known.
    pub const fn is_not_sent(&self) -> bool {
        matches!(self, Self::NotKnown { why: Why::NotSent })
    }
}

/// The value made when the data given to the page did not carry a fact (serde's `default` for a `Known` field).
pub const fn not_sent<T>() -> Known<T> {
    Known::NotKnown { why: Why::NotSent }
}

/// How a fact is known, ordered from the weakest: `NotKnown < WorkedOut < Recorded`. A statement takes the weakest
/// basis of the facts under it (SKILLS-RUN rule B4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Basis {
    #[serde(rename = "not known")]
    NotKnown,
    #[serde(rename = "worked out")]
    WorkedOut,
    #[serde(rename = "recorded")]
    Recorded,
}

impl Basis {
    /// The word for the basis, as the oracle and the page write it.
    pub const fn word(self) -> &'static str {
        match self {
            Self::NotKnown => "not known",
            Self::WorkedOut => "worked out",
            Self::Recorded => "recorded",
        }
    }
}

/// The weakest basis of the facts under a statement; with no fact under it, `NotKnown` (a statement with no record).
pub fn weakest(under: &[Known<()>]) -> Basis {
    under
        .iter()
        .map(Known::basis)
        .min()
        .unwrap_or(Basis::NotKnown)
}

/// Where a record was read. Paths are the reader's display form (forward slashes, FM-22).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Place {
    /// A line of a session's own file (a launch record, the first message, a closing report, a title).
    SessionLine { file: String, line: u64 },
    /// A key of the desktop app's own record of a session (`claude-code-sessions/**/local_*.json`).
    AppRecord { file: String, field: AppField },
    /// A line of a hook's log.
    HookLog { file: String, line: u64 },
    /// The reader's own read of a source, at a time (epoch ms): "Hooks, read 19:38".
    Read { source: String, at_ms: f64 },
    /// Two records that agree (the starter named by the launch record and by the app's `spawnedFrom`).
    Both {
        first: Box<Place>,
        second: Box<Place>,
    },
}

/// The keys of the app's session record that a fact may rest on, named as the record names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AppField {
    SessionId,
    CliSessionId,
    LastAssistantCliSessionId,
    Title,
    SpawnedFrom,
    IsArchived,
    ArchiveSetAtMs,
    PostTurnSummary,
    LastTurnEdgeAt,
    LastActivityAt,
    CreatedAt,
    /// `priorCliSessionIds`: the earlier session files of the same session, before the app moved it onto a new file.
    PriorCliSessionIds,
}

/// Every rule the page names: one list (`first-page-poc/README.md`, "The rules"; `build.mjs` names them so).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Rule {
    /// Took over: the title or first message names the session it follows.
    #[serde(rename = "names the session it follows")]
    NamesTheSessionItFollows,
    /// Took over: "you are the successor of ..." and exactly one earlier session of the same starter fits the words.
    #[serde(
        rename = "says it is the successor of a job one earlier session of the same starter had"
    )]
    SuccessorOfASiblingsJob,
    /// Working: in a turn, its last record younger than the in-turn threshold.
    #[serde(rename = "in a turn")]
    InATurn,
    /// Waits for you: its last turn asked him, no message from him since, nobody took the job over.
    #[serde(rename = "asked you")]
    AskedYou,
    /// Quiet: its turn is over, sessions or helpers under it still work.
    #[serde(rename = "work under it")]
    WorkUnderIt,
    /// Finished: handed over to the session that took it over.
    #[serde(rename = "handed over")]
    HandedOver,
    /// Finished: the app's summary of its last turn says completed.
    #[serde(rename = "said done")]
    SaidDone,
    /// Finished: its starter finished after it.
    #[serde(rename = "its starter is done")]
    ItsStarterIsDone,
    /// Quiet: stopped less than the picked-up threshold ago.
    #[serde(rename = "just stopped")]
    JustStopped,
    /// Abandoned: none of the rules above, and stopped longer ago than the picked-up threshold.
    #[serde(rename = "left unfinished")]
    LeftUnfinished,
    /// A count or a mark made from other facts (the count of waits, "waits inside", "work inside"); its statement
    /// lists the facts under it.
    #[serde(rename = "counted from the facts under it")]
    CountedFromFacts,
    /// Stopped with no report: its last turn ended with no report after it, a plan step was in progress, and nothing
    /// it started works (R-092).
    #[serde(rename = "its last turn ended with no report")]
    EndedWithNoReport,
    /// Reported: its last turn ended with a report (R-092).
    #[serde(rename = "its last turn ended with a report")]
    EndedWithAReport,
    /// New report: written while no message came from him in the project, and not marked seen since (R-092).
    #[serde(rename = "no message from you in the project since")]
    NoMessageFromYouSince,
    /// What a refused call was followed by: the next allowed call of the same session (R-097).
    #[serde(rename = "the next allowed call of the same session")]
    NextAllowedCall,
    /// The stretch while he was away: between his last two messages in the project, or from his last to now (R-096).
    #[serde(rename = "between your messages")]
    BetweenYourMessages,
    /// A hit of find: the words typed matched a word of its title, first message or last report (R-099).
    #[serde(rename = "matched the words you typed")]
    MatchedYourWords,
}

impl Rule {
    /// The rule's name as the page and the oracle write it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::NamesTheSessionItFollows => "names the session it follows",
            Self::SuccessorOfASiblingsJob => {
                "says it is the successor of a job one earlier session of the same starter had"
            }
            Self::InATurn => "in a turn",
            Self::AskedYou => "asked you",
            Self::WorkUnderIt => "work under it",
            Self::HandedOver => "handed over",
            Self::SaidDone => "said done",
            Self::ItsStarterIsDone => "its starter is done",
            Self::JustStopped => "just stopped",
            Self::LeftUnfinished => "left unfinished",
            Self::CountedFromFacts => "counted from the facts under it",
            Self::EndedWithNoReport => "its last turn ended with no report",
            Self::EndedWithAReport => "its last turn ended with a report",
            Self::NoMessageFromYouSince => "no message from you in the project since",
            Self::NextAllowedCall => "the next allowed call of the same session",
            Self::BetweenYourMessages => "between your messages",
            Self::MatchedYourWords => "matched the words you typed",
        }
    }
}

/// Why a fact is not known.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Why {
    /// No record to tell (a status with no record after the start).
    NoRecord,
    /// No launch record, and the first message is not marked as typed by him.
    NoStarterRecord,
    /// A launch record names a session found in no file.
    StarterHasNoFile { id: String },
    /// Two records name different starters; both are named.
    RecordsDisagree { first: Place, second: Place },
    /// History: no record dated by that time tells it (the app's summary and archive flag hold only the latest state).
    NoRecordByThen { at_ms: f64 },
    /// The data given to the page did not carry the fact.
    NotSent,
    /// The source the fact rests on is not on this machine: a Claude Code without the desktop app, the owner's hook
    /// logs or his briefs (R-103).
    SourceAbsent { source: Source },
}

/// A source of facts that only some set-ups have (R-103; TOOL-SCREENS-STATE.md, "Absent on another machine").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// The desktop app's own records of its sessions (`claude-code-sessions/**/local_*.json`).
    AppRecords,
    /// The desktop app's tools written into a session file: reports and questions (`wrap_up`), plans (`update_plan`),
    /// the plan's meter (`get_usage`). A Claude Code in a terminal has none.
    AppTools,
    /// Hook logs of the repository's own hooks (`.claude/logs/*.jsonl`).
    HookLogs,
    /// A brief that states a token cap (`token limit N M` in a first message).
    Briefs,
    /// The tool's own record of what he marked seen.
    SeenRecord,
}

impl Source {
    /// The source in plain words, as a screen names what it could not read.
    pub const fn words(self) -> &'static str {
        match self {
            Self::AppRecords => "the desktop app's records",
            Self::AppTools => "the desktop app's reports, plans and meter",
            Self::HookLogs => "hook logs",
            Self::Briefs => "briefs that state a cap",
            Self::SeenRecord => "the record of what you marked seen",
        }
    }
}

/// A session's status word (R-092). "Not known" is not a status: it is [`Known::NotKnown`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Status {
    #[serde(rename = "working")]
    Working,
    #[serde(rename = "waits for you")]
    WaitsForYou,
    #[serde(rename = "quiet")]
    Quiet,
    #[serde(rename = "finished")]
    Finished,
    #[serde(rename = "abandoned")]
    Abandoned,
}

impl Status {
    /// The word on the page.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Working => "working",
            Self::WaitsForYou => "waits for you",
            Self::Quiet => "quiet",
            Self::Finished => "finished",
            Self::Abandoned => "abandoned",
        }
    }
}

/// Who started a session. "Not known" is not a starter: it is [`Known::NotKnown`], and is never drawn as a line from him.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Starter {
    /// He started it: no launch record, and its first message is marked as typed by him.
    You,
    /// Another session started it, by its id (on show or not).
    Session { id: String },
}

/// The fact of a session a statement is about, as C-090 names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fact {
    /// Who started it: a line to it, or a line from him.
    Starter,
    /// Its status word, or the mark that stands for it.
    Status,
}

/// A kind of value a statement can be about: it names its fact and gives the value in the words C-090 reads.
pub trait Stated {
    /// The fact a value of this kind is.
    const FACT: Fact;
    /// The value in words: `"you"` or the starting session's id for a starter, the word for a status.
    fn words(&self) -> String;
}

impl Stated for Starter {
    const FACT: Fact = Fact::Starter;
    fn words(&self) -> String {
        match self {
            Self::You => "you".to_string(),
            Self::Session { id } => id.clone(),
        }
    }
}

impl Stated for Status {
    const FACT: Fact = Fact::Status;
    fn words(&self) -> String {
        self.word().to_string()
    }
}

/// What a statement says about one session: `{"session", "fact", "value"?}` over JSON (C-090 reads it). It is made only
/// from the fact's [`Known`] ([`About::of`]), whose `NotKnown` arm gives no value: "not known" never becomes a value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct About {
    session: String,
    fact: Fact,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    value: Option<String>,
}

impl About {
    /// What a statement says about `session`'s fact `known`: its value in words when it is recorded or worked out,
    /// none when it is not known.
    pub fn of<T: Stated>(session: impl Into<String>, known: &Known<T>) -> Self {
        let value = match known {
            Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => Some(value.words()),
            Known::NotKnown { .. } => None,
        };
        Self {
            session: session.into(),
            fact: T::FACT,
            value,
        }
    }

    /// The session the statement is about.
    pub fn session(&self) -> &str {
        &self.session
    }

    /// Which of its facts.
    pub const fn fact(&self) -> Fact {
        self.fact
    }

    /// The value said, in words; `None` when the fact is not known.
    pub fn value(&self) -> Option<&str> {
        self.value.as_deref()
    }
}

/// One statement the page makes: its text, its mark (the weakest basis under it), the facts it rests on and, for a
/// starter or a status, the session and fact it is about (C-090).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Statement {
    pub text: String,
    pub mark: Basis,
    pub under: Vec<Known<()>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    about: Option<About>,
}

impl Statement {
    /// A statement resting on `under`; its mark is the weakest of them. It is about no one fact (see [`Self::about`]).
    pub fn new(text: impl Into<String>, under: Vec<Known<()>>) -> Self {
        let mark = weakest(&under);
        Self {
            text: text.into(),
            mark,
            under,
            about: None,
        }
    }

    /// The statement as one about `session`'s fact `known` (a starter or a status). The fact's record joins those under
    /// it, once, and the mark is taken again, so the statement is never marked stronger than the fact it states; the
    /// value is said only when the fact is known ([`About::of`]).
    #[must_use]
    pub fn about<T: Stated>(mut self, session: impl Into<String>, known: &Known<T>) -> Self {
        let ground = known.ground();
        if !self.under.contains(&ground) {
            self.under.push(ground);
        }
        self.mark = weakest(&self.under);
        self.about = Some(About::of(session, known));
        self
    }

    /// The session and fact it is about, when it is about one.
    pub const fn topic(&self) -> Option<&About> {
        self.about.as_ref()
    }

    /// Whether a record lies under it. A statement without one fails C-090.
    pub const fn has_record(&self) -> bool {
        !self.under.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(n: u64) -> Place {
        Place::SessionLine {
            file: "a.jsonl".to_string(),
            line: n,
        }
    }

    #[test]
    fn the_basis_orders_from_the_weakest() {
        assert!(Basis::NotKnown < Basis::WorkedOut && Basis::WorkedOut < Basis::Recorded);
    }

    #[test]
    fn a_statement_takes_the_weakest_fact_under_it() {
        let under = vec![
            Known::recorded((), line(1)),
            Known::worked_out((), Rule::AskedYou),
        ];
        assert_eq!(
            Statement::new("waits for you", under).mark,
            Basis::WorkedOut
        );
        let with_gap = vec![
            Known::recorded((), line(1)),
            Known::not_known(Why::NoRecord),
        ];
        assert_eq!(Statement::new("x", with_gap).mark, Basis::NotKnown);
    }

    #[test]
    fn a_statement_with_nothing_under_it_is_not_known_and_has_no_record() {
        let s = Statement::new("20:02", Vec::new());
        assert_eq!(s.mark, Basis::NotKnown);
        assert!(!s.has_record());
    }

    #[test]
    fn map_keeps_how_it_is_known_and_never_calls_on_not_known() {
        let k: Known<u32> = Known::not_known(Why::NotSent);
        let mut called = false;
        let m = k.map(|v| {
            called = true;
            v
        });
        assert!(!called && m.basis() == Basis::NotKnown);
        let r = Known::recorded(2_u32, line(3)).map(|v| v.saturating_mul(2));
        assert_eq!(r, Known::recorded(4, line(3)));
    }

    #[test]
    fn ground_drops_the_value_and_keeps_the_record() {
        let k = Known::recorded(Starter::You, line(7));
        assert_eq!(k.ground(), Known::recorded((), line(7)));
        assert!(k.is_known());
    }

    #[test]
    fn json_uses_the_words_of_the_oracle() {
        let k = Known::worked_out(Status::WaitsForYou, Rule::AskedYou);
        let text = serde_json::to_string(&k).unwrap_or_default();
        assert_eq!(
            text,
            r#"{"how":"worked out","value":"waits for you","rule":"asked you"}"#
        );
        let n: Known<Status> = Known::not_known(Why::StarterHasNoFile {
            id: "x".to_string(),
        });
        let text = serde_json::to_string(&n).unwrap_or_default();
        assert_eq!(
            text,
            r#"{"how":"not known","why":{"kind":"starter_has_no_file","id":"x"}}"#
        );
    }

    #[test]
    fn json_round_trips_every_kind() {
        let both = Place::Both {
            first: Box::new(line(1)),
            second: Box::new(Place::AppRecord {
                file: "local_1.json".to_string(),
                field: AppField::SpawnedFrom,
            }),
        };
        let facts = vec![
            Known::recorded(
                Starter::Session {
                    id: "s1".to_string(),
                },
                both,
            ),
            Known::recorded(Starter::You, line(2)),
            Known::not_known(Why::RecordsDisagree {
                first: line(1),
                second: line(2),
            }),
        ];
        let text = serde_json::to_string(&facts).unwrap_or_default();
        let back: Result<Vec<Known<Starter>>, _> = serde_json::from_str(&text);
        assert!(back.is_ok_and(|b| b == facts));
    }

    #[test]
    fn a_missing_field_reads_as_not_sent() {
        #[derive(Deserialize)]
        struct Row {
            #[serde(default = "not_sent")]
            status: Known<Status>,
        }
        let row: Result<Row, _> = serde_json::from_str("{}");
        assert!(row.is_ok_and(|r| r.status == Known::not_known(Why::NotSent)));
    }

    #[test]
    fn every_rule_name_is_its_json_word() {
        let all = [
            Rule::NamesTheSessionItFollows,
            Rule::SuccessorOfASiblingsJob,
            Rule::InATurn,
            Rule::AskedYou,
            Rule::WorkUnderIt,
            Rule::HandedOver,
            Rule::SaidDone,
            Rule::ItsStarterIsDone,
            Rule::JustStopped,
            Rule::LeftUnfinished,
            Rule::CountedFromFacts,
        ];
        for r in all {
            let text = serde_json::to_string(&r).unwrap_or_default();
            assert_eq!(text, format!("\"{}\"", r.name()));
        }
    }

    #[test]
    fn a_new_statement_is_about_nothing_and_writes_no_about() {
        let s = Statement::new("Kit build", vec![Known::recorded((), line(1))]);
        assert!(s.topic().is_none());
        let text = serde_json::to_string(&s).unwrap_or_default();
        assert!(!text.contains("about"), "{text}");
    }

    #[test]
    fn a_known_starter_is_said_with_its_value() {
        let k = Known::recorded(
            Starter::Session {
                id: "s1".to_string(),
            },
            line(2),
        );
        let s = Statement::new("started by A1", Vec::new()).about("c1", &k);
        assert_eq!(s.mark, Basis::Recorded);
        assert_eq!(s.under, vec![Known::recorded((), line(2))]);
        let text = serde_json::to_string(&s).unwrap_or_default();
        assert!(
            text.ends_with(r#""about":{"session":"c1","fact":"starter","value":"s1"}}"#),
            "{text}"
        );
        let you = Statement::new("started by you", Vec::new())
            .about("c2", &Known::recorded(Starter::You, line(3)));
        assert_eq!(you.topic().and_then(About::value), Some("you"));
    }

    #[test]
    fn not_known_never_becomes_a_value() {
        let k: Known<Starter> = Known::not_known(Why::StarterHasNoFile {
            id: "x".to_string(),
        });
        let s = Statement::new("A1", vec![Known::recorded((), line(1))]).about("k1", &k);
        assert_eq!(
            s.mark,
            Basis::NotKnown,
            "the statement takes the fact's gap"
        );
        let about = s.topic();
        assert_eq!(about.map(About::fact), Some(Fact::Starter));
        assert_eq!(about.and_then(About::value), None);
        let text = serde_json::to_string(&s).unwrap_or_default();
        assert!(
            text.ends_with(r#""about":{"session":"k1","fact":"starter"}}"#),
            "{text}"
        );
        let st: Known<Status> = Known::not_known(Why::NoRecord);
        let s = Statement::new("not known", Vec::new()).about("h4", &st);
        assert_eq!(s.topic().and_then(About::value), None);
        assert_eq!(s.mark, Basis::NotKnown);
    }

    #[test]
    fn a_fact_already_under_the_statement_is_not_added_twice() {
        let k = Known::worked_out(Status::Quiet, Rule::JustStopped);
        let s = Statement::new("quiet 4 min", vec![k.ground()]).about("q1", &k);
        assert_eq!(s.under.len(), 1);
        assert_eq!(s.mark, Basis::WorkedOut);
        assert_eq!(s.topic().and_then(About::value), Some("quiet"));
        assert_eq!(s.topic().map(About::fact), Some(Fact::Status));
    }

    #[test]
    fn a_statement_with_its_about_round_trips() {
        let s = Statement::new("waits for you", Vec::new()).about(
            "w1",
            &Known::worked_out(Status::WaitsForYou, Rule::AskedYou),
        );
        let text = serde_json::to_string(&s).unwrap_or_default();
        let back: Result<Statement, _> = serde_json::from_str(&text);
        assert!(back.is_ok_and(|b| b == s));
    }

    #[test]
    fn every_status_word_is_its_json_word() {
        for s in [
            Status::Working,
            Status::WaitsForYou,
            Status::Quiet,
            Status::Finished,
            Status::Abandoned,
        ] {
            let text = serde_json::to_string(&s).unwrap_or_default();
            assert_eq!(text, format!("\"{}\"", s.word()));
        }
    }
}
