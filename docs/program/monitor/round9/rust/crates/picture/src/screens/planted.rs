//! Data planted for the screens' tests: for each screen, a page's data that holds what that screen reads, each fact with
//! how it is known. The sessions are [`SESSION`] (a top session he started) and [`CHILD`] (one it started). Times are
//! epoch ms from [`MADE`], the planted reading's time.

use crate::layout::input::{PathUse, PlanStep, ScreenHelper, ScreenSession, ScreensInput};
use truth::said::{
    Ask, AskFrom, Cap, CheckRun, Commit, FindText, Meter, MeterWindow, NextTry, OlderSession,
    PlanBar, Quote, Refusal, RefusalFrom, Report, Stretch, StretchEnd, Under, Word,
};
use truth::{Known, Place, Rule, Source, Starter, Why};

/// The planted top session.
pub const SESSION: &str = "p1";
/// The session the planted top session started.
pub const CHILD: &str = "p2";
/// When the planted data was read (epoch ms).
pub const MADE: f64 = 1_765_000_000_000.0;

const MIN: f64 = 60_000.0;

/// `MADE` less `minutes`.
fn ago(minutes: f64) -> f64 {
    MADE - minutes * MIN
}

/// A line of a planted session's file.
fn line(session: &str, n: u64) -> Place {
    Place::SessionLine {
        file: format!("{session}.jsonl"),
        line: n,
    }
}

/// The planted data with no screens' facts: the reading's time and the two sessions, each with its title and starter.
fn base() -> ScreensInput {
    let mut top = ScreenSession::new(SESSION);
    top.name = "Kit build coordinator".to_owned();
    top.starter = Known::recorded(Starter::You, line(SESSION, 1));
    let mut child = ScreenSession::new(CHILD);
    child.name = "collect: plant operation texts".to_owned();
    child.starter = Known::recorded(
        Starter::Session {
            id: SESSION.to_owned(),
        },
        line(CHILD, 1),
    );
    ScreensInput {
        made: Known::recorded(
            MADE,
            Place::Read {
                source: "the session store".to_owned(),
                at_ms: MADE,
            },
        ),
        sessions: vec![top, child],
        ..ScreensInput::default()
    }
}

/// Each planted session, to change its facts.
fn each(input: &mut ScreensInput, mut f: impl FnMut(&mut ScreenSession)) {
    for s in &mut input.sessions {
        f(s);
    }
}

fn report(minutes: f64, text: &str) -> Report {
    Report {
        ms: ago(minutes),
        text: text.to_owned(),
    }
}

fn meter() -> Known<Meter> {
    Known::recorded(
        Meter {
            read_ms: ago(3.0),
            session: SESSION.to_owned(),
            windows: vec![MeterWindow {
                label: "five-hour".to_owned(),
                percent_used: 71.0,
                resets: "03:40".to_owned(),
            }],
        },
        line(SESSION, 40),
    )
}

fn refusals() -> Known<Vec<Refusal>> {
    Known::recorded(
        vec![Refusal {
            session: CHILD.to_owned(),
            ms: ago(90.0),
            hook: "tier".to_owned(),
            words: Known::recorded("the model does not fit the kind".to_owned(), line(CHILD, 7)),
            next: Known::worked_out(
                NextTry {
                    ms: ago(89.8),
                    what: "started again as collect:".to_owned(),
                },
                Rule::NextAllowedCall,
            ),
            from: RefusalFrom::Transcript,
        }],
        Place::Read {
            source: "the session store".to_owned(),
            at_ms: MADE,
        },
    )
}

/// Now: the top session asks him a question; the one it started is working with a plan of 3 steps, 1 done.
#[must_use]
pub fn now() -> ScreensInput {
    let mut input = base();
    each(&mut input, |s| {
        if s.id == SESSION {
            s.said.word = Known::worked_out(Word::AsksYou, Rule::AskedYou);
            s.said.under = Known::worked_out(
                Under {
                    sessions: 1,
                    layers: 1,
                },
                Rule::CountedFromFacts,
            );
        } else {
            s.said.word = Known::worked_out(Word::Working, Rule::InATurn);
            s.said.plan_bar = Known::recorded(
                PlanBar {
                    done: 1,
                    total: 3,
                    current: Some("Read the store".to_owned()),
                },
                line(CHILD, 12),
            );
        }
    });
    input.day.stretch = Known::worked_out(
        Stretch {
            from_ms: ago(400.0),
            to: StretchEnd::Now,
        },
        Rule::BetweenYourMessages,
    );
    input
}

/// One coordinator: its tree's tokens against the cap its brief states; the session it started reported.
#[must_use]
pub fn tree() -> ScreensInput {
    let mut input = base();
    each(&mut input, |s| {
        if s.id == SESSION {
            s.said.cap = Known::recorded(
                Cap {
                    tokens: 110_000_000.0,
                    quote: "under your 110 M cap".to_owned(),
                },
                line(SESSION, 30),
            );
            s.said.tree_tokens = Known::worked_out(98_100_000.0, Rule::CountedFromFacts);
            s.said.last_word = Known::recorded(
                Quote {
                    ms: ago(500.0),
                    text: "start when limit resets".to_owned(),
                },
                line(SESSION, 20),
            );
        } else {
            s.said.word = Known::worked_out(Word::Reported, Rule::EndedWithAReport);
            s.said.reports =
                Known::recorded(vec![report(60.0, "Collected 12 texts.")], line(CHILD, 50));
        }
    });
    input
}

/// One session: its report, no commit, one check that passed, and no cap (no brief states one).
#[must_use]
pub fn session() -> ScreensInput {
    let mut input = base();
    each(&mut input, |s| {
        s.said.reports = Known::recorded(vec![report(30.0, "Nothing committed.")], line(&s.id, 60));
        s.said.commits = Known::recorded(Vec::<Commit>::new(), line(&s.id, 60));
        s.said.checks = Known::recorded(
            vec![CheckRun {
                ms: ago(35.0),
                command: "cargo test".to_owned(),
                passed: Known::recorded(true, line(&s.id, 58)),
            }],
            line(&s.id, 57),
        );
        s.said.cap = Known::not_known(Why::SourceAbsent {
            source: Source::Briefs,
        });
        s.said.kind = Known::recorded("analyse".to_owned(), line(&s.id, 2));
    });
    each(&mut input, |s| {
        if s.id == SESSION {
            s.said.reports = Known::recorded(
                vec![
                    report(300.0, "Read the store."),
                    report(120.0, "Collected 12 texts."),
                    report(30.0, "Nothing committed."),
                ],
                line(&s.id, 60),
            );
            s.said.cap = Known::recorded(
                Cap {
                    tokens: 32_000_000.0,
                    quote: "token limit 32 M".to_owned(),
                },
                line(&s.id, 2),
            );
            s.wrote = Some(vec![
                path_use("notes/STATE.md", "Write", 3.0),
                path_use("notes/INDEX.md", "Edit", 1.0),
            ]);
            s.tokens_total = Some(24_000_000.0);
            s.helpers = Some(vec![
                helper("h1", "collect: process design texts", 7.0, 1_200_000.0),
                helper("h2", "collect: plant operation texts", 8.0, 1_400_000.0),
            ]);
            s.plan = Some(vec![
                step("Read the repository table", "in_progress"),
                step("Log repositories", "pending"),
                step("Update the index", "completed"),
            ]);
        }
    });
    input.day.refusals = refusals();
    input
}

fn path_use(path: &str, tool: &str, n: f64) -> PathUse {
    PathUse {
        path: path.to_owned(),
        start: 1.0,
        end: 2.0,
        n,
        tool: tool.to_owned(),
    }
}

fn helper(id: &str, label: &str, minutes: f64, tokens: f64) -> ScreenHelper {
    ScreenHelper {
        id: id.to_owned(),
        kind: "collect".to_owned(),
        model: "sonnet".to_owned(),
        start: 10.0,
        end: 10.0 + minutes,
        tokens,
        label: Known::recorded(label.to_owned(), line(id, 3)),
    }
}

fn step(text: &str, status: &str) -> PlanStep {
    PlanStep {
        text: Some(text.to_owned()),
        status: Some(status.to_owned()),
    }
}

/// While you were away: a stretch between two of his messages, a report in it, and a refusal in it.
#[must_use]
pub fn away() -> ScreensInput {
    let mut input = base();
    input.day.stretch = Known::worked_out(
        Stretch {
            from_ms: ago(450.0),
            to: StretchEnd::Message { ms: ago(5.0) },
        },
        Rule::BetweenYourMessages,
    );
    each(&mut input, |s| {
        if s.id == CHILD {
            s.said.word = Known::worked_out(Word::NewReport, Rule::NoMessageFromYouSince);
            s.said.reports =
                Known::recorded(vec![report(100.0, "Done; nothing waits.")], line(CHILD, 70));
        }
    });
    input.day.refusals = refusals();
    input
}

/// Hand over: a report not picked up, his last word, the tree's tokens and the meter.
#[must_use]
pub fn handover() -> ScreensInput {
    let mut input = tree();
    input.day.meter = meter();
    input
}

/// Refused calls: one refusal read from the transcript, with the hook's words and the next allowed call.
#[must_use]
pub fn refused() -> ScreensInput {
    let mut input = base();
    input.day.refusals = refusals();
    input
}

/// Tokens: the tree against its cap, the 24-hour total, and the meter as last read.
#[must_use]
pub fn tokens() -> ScreensInput {
    let mut input = tree();
    input.day.tokens_24h = Known::worked_out(141_400_000.0, Rule::CountedFromFacts);
    input.day.meter = meter();
    input
}

/// Find: the texts of both sessions; the child's first message is not known.
#[must_use]
pub fn find() -> ScreensInput {
    let mut input = base();
    input.day.find = Known::recorded(
        vec![
            FindText {
                session: SESSION.to_owned(),
                title: Known::recorded("Kit build coordinator".to_owned(), line(SESSION, 2)),
                first_message: Known::recorded("lost genetics texts".to_owned(), line(SESSION, 3)),
                last_report: Known::recorded("Collected the texts.".to_owned(), line(SESSION, 90)),
            },
            FindText {
                session: CHILD.to_owned(),
                title: Known::recorded("collect: plant operation texts".to_owned(), line(CHILD, 2)),
                first_message: Known::not_known(Why::NoRecord),
                last_report: Known::recorded("Collected 12 texts.".to_owned(), line(CHILD, 50)),
            },
        ],
        Place::Read {
            source: "the session store".to_owned(),
            at_ms: MADE,
        },
    );
    input
}

/// A question: the top session's report asks him with two offered answers.
#[must_use]
pub fn question() -> ScreensInput {
    let mut input = base();
    each(&mut input, |s| {
        if s.id == SESSION {
            s.said.word = Known::worked_out(Word::AsksYou, Rule::AskedYou);
            s.said.reports =
                Known::recorded(vec![report(20.0, "Two ways to go on.")], line(SESSION, 80));
            s.said.asks = Known::recorded(
                vec![Ask {
                    ms: ago(20.0),
                    question: "Which way shall I go on?".to_owned(),
                    answers: vec!["The first".to_owned(), "The second".to_owned()],
                    from: AskFrom::Report,
                }],
                line(SESSION, 80),
            );
        }
    });
    input
}

/// Stop: the top session works on a step and has one session under it that works.
#[must_use]
pub fn stop() -> ScreensInput {
    let mut input = now();
    each(&mut input, |s| {
        if s.id == SESSION {
            s.said.word = Known::worked_out(Word::Working, Rule::InATurn);
        }
    });
    input
}

/// Older sessions: one older top session with two under it, and one session whose starter is not known.
#[must_use]
pub fn older() -> ScreensInput {
    let mut input = base();
    input.day.older = Known::recorded(
        vec![OlderSession {
            id: "o1".to_owned(),
            title: "Read the library".to_owned(),
            first_ms: ago(6.0 * 1440.0),
            last_ms: ago(5.0 * 1440.0),
            starter: Known::recorded(Starter::You, line("o1", 1)),
            under: Known::worked_out(
                Under {
                    sessions: 2,
                    layers: 1,
                },
                Rule::CountedFromFacts,
            ),
        }],
        Place::Read {
            source: "the session store".to_owned(),
            at_ms: MADE,
        },
    );
    input.day.older_not_known = Known::worked_out(1, Rule::CountedFromFacts);
    input
}
