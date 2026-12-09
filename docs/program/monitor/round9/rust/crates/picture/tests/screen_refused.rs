//! The screen Refused calls (picture 06; R-097, R-103): refusals grouped by the hook that refused, each with the hook's
//! own words, the session and what it did next; "still stuck" only where the record shows a later allowed call; every
//! source removed is drawn as not known.

use picture::layout::input::{ScreenHookSet, ScreenHooks, ScreenSession, ScreensInput};
use picture::screens::{Says, ScreenArgs, refused, say};
use truth::said::{NextTry, Refusal, RefusalFrom};
use truth::{Basis, Known, Place, Rule, Source, Starter, Why};

/// Midnight UTC of Monday 7 December 2026, the day of picture 06.
const MON: f64 = 1_796_601_600_000.0;
/// The page's time zone of the picture (UTC+5), in minutes east of UTC.
const TZ: f64 = 300.0;
const TIER_WORDS: &str = "tier hook: start the description with the kind of job and a colon";
const COLLECT: &str = "started all 2 again as \u{201c}collect: ...\u{201d}";
const EXTRACT: &str = "started it again as \u{201c}extract: ...\u{201d}";

fn at(h: f64, m: f64) -> f64 {
    MON + ((h * 60.0 + m) - TZ) * 60_000.0
}

fn read() -> Place {
    Place::Read {
        source: "the session store".to_owned(),
        at_ms: at(23.0, 0.0),
    }
}

fn session(id: &str, name: &str) -> ScreenSession {
    let mut s = ScreenSession::new(id);
    s.name = name.to_owned();
    s.starter = Known::recorded(
        Starter::You,
        Place::SessionLine {
            file: format!("{id}.jsonl"),
            line: 1,
        },
    );
    s
}

fn refusal(
    session: &str,
    hook: &str,
    ms: f64,
    words: Option<&str>,
    next: Option<(f64, &str)>,
) -> Refusal {
    Refusal {
        session: session.to_owned(),
        ms,
        hook: hook.to_owned(),
        words: words.map_or_else(
            || Known::not_known(Why::NoRecord),
            |w| {
                Known::recorded(
                    w.to_owned(),
                    Place::SessionLine {
                        file: format!("{session}.jsonl"),
                        line: 9,
                    },
                )
            },
        ),
        next: next.map_or_else(
            || Known::not_known(Why::NoRecord),
            |(ms, what)| {
                Known::worked_out(
                    NextTry {
                        ms,
                        what: what.to_owned(),
                    },
                    Rule::NextAllowedCall,
                )
            },
        ),
        from: RefusalFrom::Transcript,
    }
}

fn data(list: Vec<Refusal>) -> ScreensInput {
    ScreensInput {
        sessions: vec![
            session("a", "Get and store what the kit lost"),
            session("b", "Trial of the session tool"),
        ],
        day: truth::said::DaySaid {
            refusals: Known::recorded(list, read()),
            ..truth::said::DaySaid::default()
        },
        ..ScreensInput::default()
    }
}

#[test]
fn refusals_are_grouped_by_hook_with_the_hooks_words_and_what_each_session_did_next()
-> Result<(), String> {
    let input = data(vec![
        refusal(
            "a",
            "tier",
            at(18.0, 51.0),
            Some(TIER_WORDS),
            Some((at(18.0, 51.5), COLLECT)),
        ),
        refusal(
            "b",
            "owner-report",
            at(18.0, 48.0),
            Some("a report carried file paths"),
            Some((at(18.0, 49.0), "sent it again")),
        ),
        refusal(
            "b",
            "tier",
            at(19.0, 1.0),
            Some(TIER_WORDS),
            Some((at(19.0, 1.0) + 7_000.0, EXTRACT)),
        ),
    ]);
    let r = refused::refused_at(&input, Some(TZ));
    assert_eq!(r.headline.text, "3 refused calls");
    assert_eq!(
        r.stuck.text,
        "None is still stuck: each one passed on a later try"
    );
    let reasons: Vec<&str> = r.groups.iter().map(|g| g.reason.text.as_str()).collect();
    assert_eq!(reasons, ["tier", "owner-report"], "the biggest group first");
    let tier = r.groups.first().ok_or("no group")?;
    assert_eq!(tier.count.text, "2 times");
    assert_eq!(tier.sessions.text, "2 sessions");
    assert_eq!(tier.span.text, "Mon 18:51 to 19:01");
    assert_eq!(tier.outcome.text, "all passed on a later try");
    assert_eq!(tier.words.text, TIER_WORDS);
    let rows: Vec<(&str, &str, String)> = tier
        .rows
        .iter()
        .map(|x| {
            (
                x.when.text.as_str(),
                x.session.text.as_str(),
                x.next.text.clone(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (
                "Mon 18:51",
                "Get and store what the kit lost",
                format!("{COLLECT}; passed within 30 s")
            ),
            (
                "Mon 19:01",
                "Trial of the session tool",
                format!("{EXTRACT}; passed within 7 s")
            ),
        ]
    );
    let other = r.groups.get(1).ok_or("no second group")?;
    assert_eq!(
        (other.count.text.as_str(), other.span.text.as_str()),
        ("1 time", "Mon 18:48")
    );
    Ok(())
}

#[test]
fn a_refusal_with_no_later_call_in_the_record_is_not_called_stuck_and_not_called_passed()
-> Result<(), String> {
    let input = data(vec![
        refusal(
            "a",
            "tier",
            at(10.0, 0.0),
            Some("w"),
            Some((at(10.0, 1.0), "again")),
        ),
        refusal("a", "tier", at(11.0, 0.0), Some("w"), None),
    ]);
    let r = refused::refused_at(&input, Some(TZ));
    let g = r.groups.first().ok_or("no group")?;
    assert_eq!(
        g.outcome.text,
        "1 of 2 passed on a later try; for the rest no later allowed call is in the record"
    );
    assert_eq!(g.outcome.mark, Basis::NotKnown);
    assert!(
        r.stuck
            .text
            .starts_with("1 of them have no later allowed call in the record"),
        "{}",
        r.stuck.text
    );
    let second = g.rows.get(1).ok_or("no second row")?;
    assert_eq!(second.next.text, "What it did next: not known");
    assert_eq!(second.next.mark, Basis::NotKnown);
    Ok(())
}

#[test]
fn the_words_of_a_refusal_the_record_does_not_give_are_not_known_never_made_up()
-> Result<(), String> {
    let input = data(vec![refusal(
        "a",
        "tier",
        at(10.0, 0.0),
        None,
        Some((at(10.0, 1.0), "again")),
    )]);
    let r = refused::refused_at(&input, Some(TZ));
    let g = r.groups.first().ok_or("no group")?;
    assert_eq!(g.words.text, "The hook's words: not known");
    assert_eq!(
        g.rows.first().map(|x| x.words.text.as_str()),
        Some("Its words: not known")
    );
    Ok(())
}

#[test]
fn without_a_time_zone_no_time_of_day_is_made_up() -> Result<(), String> {
    let input = data(vec![refusal(
        "a",
        "tier",
        at(10.0, 0.0),
        Some("w"),
        Some((at(10.0, 1.0), "again")),
    )]);
    let r = refused::refused(&input);
    let g = r.groups.first().ok_or("no group")?;
    assert_eq!(
        g.rows.first().map(|x| x.when.text.as_str()),
        Some("When: not known")
    );
    assert_eq!(g.span.text, "When: not known");
    Ok(())
}

#[test]
fn a_session_the_data_does_not_hold_is_named_by_its_id() -> Result<(), String> {
    let input = data(vec![refusal("zz", "tier", at(10.0, 0.0), Some("w"), None)]);
    let r = refused::refused_at(&input, Some(TZ));
    let g = r.groups.first().ok_or("no group")?;
    assert_eq!(g.rows.first().map(|x| x.session.text.as_str()), Some("zz"));
    Ok(())
}

#[test]
fn with_the_refusals_not_sent_or_their_source_absent_the_screen_says_not_known_with_the_reason() {
    let mut input = data(Vec::new());
    input.day.refusals = Known::not_known(Why::SourceAbsent {
        source: Source::HookLogs,
    });
    let r = refused::refused_at(&input, Some(TZ));
    assert!(r.groups.is_empty());
    assert_eq!(r.headline.text, "Refused calls: not known");
    assert_eq!(r.headline.mark, Basis::NotKnown);
    assert!(r.headline.has_record());
    let none = refused::refused(&ScreensInput::default());
    assert_eq!(none.headline.mark, Basis::NotKnown);
    assert_eq!(none.stuck.mark, Basis::NotKnown);
}

#[test]
fn no_refusal_found_is_a_recorded_fact_not_a_gap() {
    let r = refused::refused_at(&data(Vec::new()), Some(TZ));
    assert_eq!(r.headline.text, "No refused call found");
    assert_eq!(r.headline.mark, Basis::Recorded);
    assert!(r.groups.is_empty());
}

#[test]
fn the_page_asks_for_it_by_name_and_gets_every_statement_with_its_record() -> Result<(), String> {
    let input = data(vec![refusal(
        "a",
        "tier",
        at(10.0, 0.0),
        Some("w"),
        Some((at(10.0, 1.0), "again")),
    )]);
    let args = ScreenArgs {
        tz_minutes: Some(TZ),
        ..ScreenArgs::default()
    };
    let (_, all) = say("refused", &input, &args).ok_or("no screen named refused")?;
    assert_eq!(
        all.len(),
        refused::refused_at(&input, Some(TZ)).statements().len()
    );
    assert!(all.iter().all(truth::Statement::has_record));
    assert_eq!(all.first().map(|s| s.text.as_str()), Some("1 refused call"));
    Ok(())
}

// ---- ts-W4: picture 06's line under a group's title: when the hook runs and where it is set up -------------------------

fn hook(name: &str, event: &str, matcher: &str, source: &str) -> ScreenHookSet {
    ScreenHookSet {
        name: name.to_owned(),
        event: event.to_owned(),
        matcher: matcher.to_owned(),
        source: source.to_owned(),
        file: format!("{source}/settings.json"),
    }
}

/// Two refusals by the tier hook and one by the owner report, the reading's time known, each session's hooks as `set`.
fn with_hooks(set: Option<&[ScreenHookSet]>) -> ScreensInput {
    let mut input = data(vec![
        refusal("a", "tier", at(18.0, 51.0), Some(TIER_WORDS), None),
        refusal("b", "tier", at(19.0, 1.0), Some(TIER_WORDS), None),
        refusal("b", "owner-report", at(18.0, 48.0), None, None),
    ]);
    input.made = Known::recorded(at(23.0, 0.0), read());
    for s in &mut input.sessions {
        s.hooks = set.map(|set| ScreenHooks {
            project: Some("p".to_owned()),
            set: set.to_vec(),
        });
    }
    input
}

#[test]
fn each_group_says_when_its_hook_runs_and_where_it_is_set_up_from_the_settings()
-> Result<(), String> {
    let input = with_hooks(Some(&[
        hook("tier", "PreToolUse", "Agent|Task", "project"),
        hook(
            "owner-report",
            "PreToolUse",
            "mcp__ccd_turn__wrap_up",
            "project",
        ),
        hook("owner-report", "Stop", "", "project"),
        hook("format", "PostToolUse", "Edit", "user"),
    ]));
    let r = refused::refused_at(&input, Some(TZ));
    let tier = r.groups.first().ok_or("no group")?;
    assert_eq!(tier.reason.text, "tier");
    assert_eq!(
        tier.runs.text,
        "runs before each Agent or Task call; set in the project's settings"
    );
    assert_eq!(tier.runs.mark, Basis::Recorded);
    let report = r.groups.get(1).ok_or("no second group")?;
    assert_eq!(
        report.runs.text,
        "runs before each mcp__ccd_turn__wrap_up call and runs when a turn ends; set in the project's settings"
    );
    // the line follows the hook's words in the page's order
    let all = r.statements();
    let at_words = all
        .iter()
        .position(|s| s.text == TIER_WORDS)
        .ok_or("no words")?;
    assert_eq!(
        all.get(at_words + 1).map(|s| s.text.as_str()),
        Some(tier.runs.text.as_str())
    );
    Ok(())
}

#[test]
fn with_the_settings_removed_when_a_hook_runs_is_not_known_never_made_up() -> Result<(), String> {
    // the hooks were read and no settings file sets this hook up
    let r = refused::refused_at(&with_hooks(Some(&[])), Some(TZ));
    for g in &r.groups {
        assert_eq!(g.runs.text, "When it runs: not known");
        assert_eq!(g.runs.mark, Basis::NotKnown);
        assert_eq!(g.runs.under, vec![Known::<()>::not_known(Why::NoRecord)]);
    }
    // the data sent no hooks at all
    let r = refused::refused_at(&with_hooks(None), Some(TZ));
    for g in &r.groups {
        assert_eq!(g.runs.mark, Basis::NotKnown);
        assert_eq!(g.runs.under, vec![Known::<()>::not_known(Why::NotSent)]);
    }
    // the reading's time not known: the settings' read cannot be dated
    let mut input = with_hooks(Some(&[hook("tier", "PreToolUse", "Agent|Task", "project")]));
    input.made = truth::not_sent();
    let r = refused::refused_at(&input, Some(TZ));
    assert_eq!(r.groups.first().map(|g| g.runs.mark), Some(Basis::NotKnown));
    Ok(())
}
