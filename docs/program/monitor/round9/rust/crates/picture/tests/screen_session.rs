//! The screen One session (picture 05; R-095, R-096, R-102): what it says it did, what it left, its helpers by label,
//! its refused calls and what followed, its tokens against its cap and its plan as left; each statement with how it is
//! known, and "not known" with the reason for every source that is not there.

use picture::layout::input::{ScreenSession, ScreensInput};
use picture::screens::planted::{self, CHILD, SESSION};
use picture::screens::{Says, ScreenArgs, say, session};
use truth::{Basis, Known, Source, Why};

fn page(input: &ScreensInput, id: &str) -> session::SessionPage {
    session::session(input, id)
}

fn texts(p: &session::SessionPage) -> Vec<String> {
    p.statements().iter().map(|s| s.text.clone()).collect()
}

fn mine(input: &mut ScreensInput) -> Option<&mut ScreenSession> {
    input.sessions.iter_mut().find(|s| s.id == SESSION)
}

#[test]
fn the_report_and_the_earlier_reports_are_quoted_newest_first() {
    let p = page(&planted::session(), SESSION);
    assert_eq!(p.report.text, "\u{201c}Nothing committed.\u{201d}");
    assert!(picture::screens::is_quote(&p.report));
    assert_eq!(p.earlier_head.text, "2 earlier reports");
    let earlier: Vec<&str> = p.earlier_reports.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(
        earlier,
        [
            "\u{201c}Collected 12 texts.\u{201d}",
            "\u{201c}Read the store.\u{201d}"
        ]
    );
    assert_eq!(p.header.text, "Kit build coordinator");
    assert_eq!(
        p.word.text, "Status: not known",
        "the planted session has no word"
    );
    assert_eq!(p.started.text, "Started by you");
    assert_eq!(p.kind.text, "analyse");
}

#[test]
fn the_files_it_wrote_are_counted_and_named_and_the_files_commands_made_are_not_known() {
    let p = page(&planted::session(), SESSION);
    assert_eq!(p.files_head.text, "2 files");
    let files: Vec<&str> = p.files.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(
        files,
        [
            "notes/STATE.md (Write, 3 calls)",
            "notes/INDEX.md (Edit, 1 call)"
        ]
    );
    assert_eq!(
        p.untracked.text,
        "Files made by commands or downloads are not tracked: not known"
    );
    assert_eq!(p.untracked.mark, Basis::NotKnown);
    assert!(p.untracked.has_record());
}

#[test]
fn no_commit_and_one_check_are_said_as_the_record_says() {
    let p = page(&planted::session(), SESSION);
    assert_eq!(p.commits_head.text, "None found");
    assert!(p.commits.is_empty());
    assert_eq!(p.checks_head.text, "1 check run");
    assert_eq!(
        p.checks.first().map(|s| s.text.as_str()),
        Some("cargo test: passed")
    );
}

#[test]
fn the_helpers_are_listed_by_label_model_time_and_tokens() {
    let p = page(&planted::session(), SESSION);
    assert_eq!(p.helpers_head.text, "2 helpers, all finished");
    let rows: Vec<[&str; 4]> = p
        .helpers
        .iter()
        .map(|h| {
            [
                h.label.text.as_str(),
                h.model.text.as_str(),
                h.ran.text.as_str(),
                h.tokens.text.as_str(),
            ]
        })
        .collect();
    assert_eq!(
        rows,
        [
            ["collect: process design texts", "sonnet", "7 min", "1.2 M"],
            ["collect: plant operation texts", "sonnet", "8 min", "1.4 M"],
        ]
    );
}

#[test]
fn a_helper_with_no_label_says_so_and_one_that_runs_is_running() {
    let mut input = planted::session();
    let first = mine(&mut input)
        .and_then(|s| s.helpers.as_mut())
        .and_then(|list| list.first_mut());
    if let Some(h) = first {
        h.label = Known::not_known(Why::NoRecord);
        h.end = h.start + 100_000.0;
    }
    let p = page(&input, SESSION);
    assert_eq!(p.helpers_head.text, "2 helpers, 1 running");
    let first = p.helpers.first();
    assert_eq!(
        first.map(|h| (h.label.text.as_str(), h.label.mark, h.ran.text.as_str())),
        Some((
            "What it was started for: not known",
            Basis::NotKnown,
            "running now"
        ))
    );
}

#[test]
fn the_tokens_are_split_and_set_against_the_cap_the_brief_states() {
    let p = page(&planted::session(), SESSION);
    assert_eq!(p.tokens.text, "24.0 M");
    assert_eq!(p.split.text, "Itself 21.4 M, its helpers 2.6 M");
    assert_eq!(
        p.cap.text,
        "75 % of its 32.0 M cap, \u{201c}token limit 32 M\u{201d}"
    );
    assert_eq!(p.cap.mark, Basis::WorkedOut);
}

#[test]
fn with_no_brief_there_is_no_cap_in_its_records_and_no_percentage_is_made_up() {
    let p = page(&planted::session(), CHILD);
    assert_eq!(p.cap.text, "No cap in its records");
    assert_eq!(p.cap.mark, Basis::NotKnown);
    assert!(p.cap.has_record());
    assert_eq!(p.tokens.text, "Its tokens: not known");
}

#[test]
fn the_plan_is_listed_as_left_and_says_it_was_not_closed() {
    let p = page(&planted::session(), SESSION);
    assert_eq!(p.plan_head.text, "3 steps of its plan");
    let steps: Vec<(&str, &str)> = p
        .plan
        .iter()
        .map(|l| (l.state.text.as_str(), l.text.text.as_str()))
        .collect();
    assert_eq!(
        steps,
        [
            ("in progress", "Read the repository table"),
            ("not started", "Log repositories"),
            ("done", "Update the index"),
        ]
    );
    assert_eq!(
        p.plan_note.text,
        "It reported with 2 of 3 steps not done: its plan was not closed"
    );
}

#[test]
fn a_refused_call_is_said_with_the_hooks_words_and_what_passed_next() {
    let p = page(&planted::session(), CHILD);
    assert_eq!(p.refusals_head.text, "1 refused call");
    let say = p.refusals.first().map(|s| (s.text.as_str(), s.mark));
    assert_eq!(
        say,
        Some((
            "Refused by tier: the model does not fit the kind. It passed 12 s later: started again as collect:",
            Basis::WorkedOut
        ))
    );
    let none = page(&planted::session(), SESSION);
    assert_eq!(none.refusals_head.text, "No refused call found");
}

#[test]
fn the_time_of_a_refusal_and_of_the_report_needs_the_pages_time_zone() {
    let input = planted::session();
    let args = |tz: Option<f64>, id: &str| ScreenArgs {
        session: Some(id.to_owned()),
        tz_minutes: tz,
        ..ScreenArgs::default()
    };
    let all = |tz, id: &str| say("05", &input, &args(tz, id)).map(|(_, l)| l);
    let with = all(Some(0.0), CHILD).unwrap_or_default();
    assert!(
        with.iter()
            .any(|s| s.text.starts_with("Refused at 04:16 by tier")),
        "{:?}",
        with.iter().map(|s| &s.text).collect::<Vec<_>>()
    );
    let without = all(None, CHILD).unwrap_or_default();
    assert!(without.iter().all(|s| !s.text.contains(" at 04:")));
    let top = all(Some(0.0), SESSION).unwrap_or_default();
    assert!(
        top.iter()
            .any(|s| s.text == "Reported 05:16, 30 min before this was read"),
        "{:?}",
        top.iter().map(|s| &s.text).collect::<Vec<_>>()
    );
}

#[test]
fn every_head_counts_the_entries_that_follow_it() {
    let p = page(&planted::session(), SESSION);
    let leading = |s: &truth::Statement| {
        s.text
            .split_whitespace()
            .next()
            .and_then(|w| w.parse::<usize>().ok())
            .unwrap_or(0)
    };
    assert_eq!(leading(&p.earlier_head), p.earlier_reports.len());
    assert_eq!(leading(&p.files_head), p.files.len());
    assert_eq!(leading(&p.commits_head), p.commits.len());
    assert_eq!(leading(&p.checks_head), p.checks.len());
    assert_eq!(leading(&p.helpers_head), p.helpers.len());
    assert_eq!(leading(&p.refusals_head), p.refusals.len());
    assert_eq!(leading(&p.plan_head), p.plan.len());
    let c = page(&planted::session(), CHILD);
    assert_eq!(leading(&c.refusals_head), c.refusals.len());
}

#[test]
fn each_source_removed_in_turn_gives_not_known_with_its_reason_and_never_a_guess() {
    let planted_session = planted::session();
    // the hook logs are not there
    let mut input = planted_session.clone();
    input.day.refusals = Known::not_known(Why::SourceAbsent {
        source: Source::HookLogs,
    });
    let p = page(&input, CHILD);
    assert_eq!(p.refusals_head.text, "Refused calls: not known");
    assert_eq!(p.refusals_head.mark, Basis::NotKnown);
    assert!(p.refusals.is_empty());
    // the desktop app's tools are not there: no report
    let mut input = planted_session.clone();
    if let Some(s) = mine(&mut input) {
        s.said.reports = Known::not_known(Why::SourceAbsent {
            source: Source::AppTools,
        });
    }
    let p = page(&input, SESSION);
    assert_eq!(p.report.text, "Its report: not known");
    assert_eq!(p.reported.mark, Basis::NotKnown);
    assert_eq!(p.earlier_head.mark, Basis::NotKnown);
    assert!(p.earlier_reports.is_empty());
    // no files, helpers, plan or tokens in the data
    let mut input = planted_session.clone();
    if let Some(s) = mine(&mut input) {
        s.wrote = None;
        s.helpers = None;
        s.plan = None;
        s.tokens_total = None;
        s.said.commits = Known::not_known(Why::NotSent);
        s.said.checks = Known::not_known(Why::NotSent);
    }
    let p = page(&input, SESSION);
    for (what, st) in [
        ("files", &p.files_head),
        ("helpers", &p.helpers_head),
        ("plan", &p.plan_head),
        ("plan note", &p.plan_note),
        ("tokens", &p.tokens),
        ("split", &p.split),
        ("commits", &p.commits_head),
        ("checks", &p.checks_head),
    ] {
        assert_eq!(st.mark, Basis::NotKnown, "{what}: {}", st.text);
        assert!(st.has_record(), "{what}");
        assert!(st.text.ends_with("not known"), "{what}: {}", st.text);
    }
    assert!(p.files.is_empty() && p.helpers.is_empty() && p.plan.is_empty());
    // no reading time
    let mut input = planted_session;
    input.made = truth::not_sent();
    let p = page(&input, SESSION);
    assert_eq!(p.reported.mark, Basis::NotKnown);
}

#[test]
fn a_session_the_data_does_not_hold_is_not_known_in_every_statement() {
    let p = page(&planted::session(), "nobody");
    let wrong: Vec<String> = p
        .statements()
        .iter()
        .filter(|s| s.mark != Basis::NotKnown || !s.has_record())
        .map(|s| s.text.clone())
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
    assert!(texts(&p).len() >= 15);
}

#[test]
fn the_data_the_reader_writes_reads_into_the_screen() -> Result<(), String> {
    let text = r#"{"madeMs": 1765000000000, "sessions": [{"id": "a1", "name": "Kit build",
      "starter": {"how": "not known", "why": {"kind": "no_record"}}, "tokensTotal": 3000000,
      "helpers": [{"id": "h", "kind": "collect", "model": "sonnet", "start": 1, "end": 5, "tokens": 500000,
                   "parts": [], "label": {"how": "recorded", "value": "collect: a", "place": {"kind": "read", "source": "the call", "at_ms": 1}}}],
      "wrote": [{"path": "a.md", "start": 1, "end": 2, "n": 2, "tool": "Write"}],
      "plan": [{"text": "Do it", "status": "completed"}, {"text": 5}, {}]}]}"#;
    let input: ScreensInput = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let p = page(&input, "a1");
    assert_eq!(
        p.files.first().map(|s| s.text.as_str()),
        Some("a.md (Write, 2 calls)")
    );
    assert_eq!(p.split.text, "Itself 2.5 M, its helpers 0.5 M");
    assert_eq!(p.plan.len(), 3);
    let odd: Vec<&str> = p
        .plan
        .iter()
        .skip(1)
        .map(|l| l.text.text.as_str())
        .collect();
    assert_eq!(odd, ["The step: not known", "The step: not known"]);
    assert_eq!(
        p.cap.text, "Its cap: not known",
        "data with no cap key says nothing of a cap"
    );
    Ok(())
}
