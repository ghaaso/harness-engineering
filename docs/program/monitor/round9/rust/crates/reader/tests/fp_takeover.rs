//! The take-over rules against the first-page oracle (fp-R3; R-001, R-007; FM-01): `first-page-poc/build.mjs` section 3,
//! kept in `migration/checks/first-page-js/` and run by `migration/checks/first-page-oracle.mjs` on the first-page
//! fixture, gives for every session who it took over from, by which rule, with which quote. The Rust rules, given the
//! same sessions as the script holds them, must give the same: none missing, none extra, none with another value.
//!
//! The oracle is run here (`node`, offline, into a folder under the temporary folder) unless `FP_ORACLE_OUT` names a
//! folder an earlier run made. `FP_FIXTURE` names another fixture. Neither being there is a failure, not a skip.

use reader::takeover::{TakeOverInput, take_overs};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use truth::{Known, Place, Rule, Starter};

const FIXTURE: &str = "C:/rust-work/fixtures/20261201T1802Z-fp";

fn checks_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("migration")
        .join("checks")
}

/// The folder holding `facts.json` and `measured.json`: a given one, or a fresh run of the oracle.
fn oracle_out() -> Result<PathBuf, String> {
    if let Ok(given) = std::env::var("FP_ORACLE_OUT") {
        return Ok(PathBuf::from(given));
    }
    let fixture = std::env::var("FP_FIXTURE").unwrap_or_else(|_| FIXTURE.to_owned());
    let out = std::env::temp_dir().join(format!("fp-takeover-oracle-{}", std::process::id()));
    if out.exists() {
        std::fs::remove_dir_all(&out).map_err(|e| format!("clearing {}: {e}", out.display()))?;
    }
    let run = Command::new("node")
        .arg(checks_dir().join("first-page-oracle.mjs"))
        .arg("--fixture")
        .arg(&fixture)
        .arg("--out")
        .arg(&out)
        .output()
        .map_err(|e| format!("running node: {e}"))?;
    if !run.status.success() {
        return Err(format!(
            "the oracle failed: {}",
            String::from_utf8_lossy(&run.stdout)
        ));
    }
    Ok(out)
}

fn read_json(dir: &Path, name: &str) -> Result<Value, String> {
    let text = std::fs::read_to_string(dir.join(name)).map_err(|e| format!("{name}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("{name}: {e}"))
}

fn text_of<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn find_measured<'a>(measured: &'a [Value], short: &str) -> Option<&'a Value> {
    measured.iter().find(|m| text_of(m, "s") == short)
}

/// One session as the script holds it: its fields from facts.json and measured.json, as build.mjs section 1 makes them.
struct Held {
    id: String,
    title: String,
    text: String,
    start_ms: f64,
    starter: Known<Starter>,
    want: Option<Value>,
}

fn held(facts: &Value, measured: &[Value]) -> Result<Vec<Held>, String> {
    let sessions = facts
        .get("sessions")
        .and_then(Value::as_array)
        .ok_or("facts.json has no sessions")?;
    let mut out = Vec::new();
    for f in sessions {
        let id = text_of(f, "id").to_owned();
        let files: Vec<&str> = f
            .get("files")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let first = files.first().and_then(|s| find_measured(measured, s));
        let last = files.last().and_then(|s| find_measured(measured, s));
        let text = first
            .and_then(|m| m.get("firstUser"))
            .map(|u| text_of(u, "text"))
            .unwrap_or("")
            .to_owned();
        let start_ms = last
            .and_then(|m| m.get("app"))
            .and_then(|a| a.get("createdAt"))
            .and_then(Value::as_f64)
            .or_else(|| first.and_then(|m| m.get("t0")).and_then(Value::as_f64))
            .unwrap_or(0.0);
        let starter_json = f.get("starter").ok_or("a session has no starter")?;
        let place = Place::Read {
            source: "oracle".to_owned(),
            at_ms: 0.0,
        };
        let starter = match text_of(starter_json, "kind") {
            "session" => Known::recorded(
                Starter::Session {
                    id: text_of(starter_json, "by").to_owned(),
                },
                place,
            ),
            "you" => Known::recorded(Starter::You, place),
            other => return Err(format!("starter kind {other} is not one the oracle gives")),
        };
        out.push(Held {
            id,
            title: text_of(f, "title").to_owned(),
            text,
            start_ms,
            starter,
            want: f.get("tookOverFrom").filter(|t| !t.is_null()).cloned(),
        });
    }
    Ok(out)
}

#[test]
fn take_overs_equal_the_first_page_oracle() -> Result<(), String> {
    let out = oracle_out()?;
    let facts = read_json(&out, "facts.json")?;
    let measured_all = read_json(&out, "measured.json")?;
    let measured = measured_all
        .get("sessions")
        .and_then(Value::as_array)
        .ok_or("measured.json has no sessions")?;
    let sessions = held(&facts, measured)?;
    let inputs: Vec<TakeOverInput<'_>> = sessions
        .iter()
        .map(|s| TakeOverInput {
            id: &s.id,
            title: &s.title,
            first_text: &s.text,
            start_ms: s.start_ms,
            starter: &s.starter,
        })
        .collect();
    let got = take_overs(&inputs);
    assert_eq!(
        got.len(),
        sessions.len(),
        "one answer for each session, in order"
    );
    let mut wrong = Vec::new();
    let mut found = 0_usize;
    for (s, g) in sessions.iter().zip(&got) {
        let want = s.want.as_ref().map(|w| {
            (
                text_of(w, "from").to_owned(),
                text_of(w, "rule").to_owned(),
                text_of(w, "record").to_owned(),
            )
        });
        let have = match g {
            Some(t) => {
                found = found.saturating_add(1);
                let rule = serde_json::to_value(t.rule)
                    .map_err(|e| e.to_string())?
                    .as_str()
                    .unwrap_or("")
                    .to_owned();
                Some((t.from.clone(), rule, t.quote.clone()))
            }
            None => None,
        };
        if want != have {
            wrong.push(format!("{}: expected {want:?}, got {have:?}", s.id));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} differ:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert!(
        found > 0,
        "the oracle holds take-overs; none found is an empty list"
    );
    let counted = facts
        .get("counts")
        .and_then(|c| c.get("takeOver"))
        .and_then(|t| t.get("workedOut"))
        .and_then(Value::as_u64);
    assert_eq!(counted, u64::try_from(found).ok());
    Ok(())
}

// ---- cases of the rules' edges, written by hand from build.mjs section 3 --------------------------------------------

const YOU: Known<Starter> = Known::Recorded {
    value: Starter::You,
    place: Place::Read {
        source: String::new(),
        at_ms: 0.0,
    },
};

fn started_by(id: &str) -> Known<Starter> {
    Known::recorded(
        Starter::Session { id: id.to_owned() },
        Place::Read {
            source: String::new(),
            at_ms: 0.0,
        },
    )
}

fn input<'a>(
    id: &'a str,
    title: &'a str,
    text: &'a str,
    start_ms: f64,
    starter: &'a Known<Starter>,
) -> TakeOverInput<'a> {
    TakeOverInput {
        id,
        title,
        first_text: text,
        start_ms,
        starter,
    }
}

#[test]
fn a_title_naming_a_session_gives_the_first_rule() {
    let you = YOU;
    let all = [
        input("aaaaaaaa-1", "the first", "", 1.0, &you),
        input("bbbbbbbb-2", "after aaaaaaaa", "", 2.0, &you),
    ];
    let got = take_overs(&all);
    assert_eq!(got.len(), 2);
    assert!(got.first().is_some_and(Option::is_none));
    let t = got.get(1).and_then(Option::as_ref);
    assert_eq!(t.map(|t| t.from.as_str()), Some("aaaaaaaa-1"));
    assert_eq!(t.map(|t| t.rule), Some(Rule::NamesTheSessionItFollows));
    assert_eq!(
        t.map(|t| t.quote.as_str()),
        Some("title: \"after aaaaaaaa\"")
    );
}

#[test]
fn the_first_message_names_a_session_and_its_white_space_is_collapsed() {
    let you = YOU;
    let all = [
        input("aaaaaaaa-1", "one", "", 1.0, &you),
        input(
            "bbbbbbbb-2",
            "two",
            "Previous top,\n aaaaaaaa is gone",
            2.0,
            &you,
        ),
    ];
    let t = take_overs(&all).into_iter().nth(1).flatten();
    assert_eq!(
        t.map(|t| t.quote),
        Some("first message: \"Previous top, aaaaaaaa\"".to_owned())
    );
}

#[test]
fn a_named_session_that_is_not_in_the_list_is_not_guessed() {
    let you = YOU;
    let all = [input("bbbbbbbb-2", "after cccccccc", "", 2.0, &you)];
    assert_eq!(take_overs(&all), vec![None]);
}

#[test]
fn an_upper_case_id_is_not_found_as_the_script_does_not_find_it() {
    let you = YOU;
    let all = [
        input("abcdef01-1", "one", "", 1.0, &you),
        input("bbbbbbbb-2", "after ABCDEF01", "", 2.0, &you),
    ];
    assert_eq!(take_overs(&all), vec![None, None]);
}

#[test]
fn a_session_naming_itself_falls_to_the_second_rule_and_finds_nothing() {
    let you = YOU;
    let all = [input("aaaaaaaa-1", "after aaaaaaaa", "", 1.0, &you)];
    assert_eq!(take_overs(&all), vec![None]);
}

#[test]
fn a_title_that_names_an_absent_session_hides_the_first_message_naming_a_present_one() {
    let you = YOU;
    let all = [
        input("aaaaaaaa-1", "one", "", 1.0, &you),
        input(
            "bbbbbbbb-2",
            "after cccccccc",
            "successor of aaaaaaaa",
            2.0,
            &you,
        ),
    ];
    assert_eq!(take_overs(&all), vec![None, None]);
}

#[test]
fn the_second_rule_takes_the_one_sibling_that_fits_by_three_words() {
    let boss = started_by("boss");
    let all = [
        input(
            "sibling1-x",
            "field session B",
            "You run field session B of the kit's research and architecture",
            1.0,
            &boss,
        ),
        input(
            "sibling2-x",
            "other",
            "something else entirely here",
            2.0,
            &boss,
        ),
        input(
            "newcomer-x",
            "new",
            "You are the successor of field session B of the kit's research and architecture. Go.",
            9.0,
            &boss,
        ),
    ];
    let t = take_overs(&all).into_iter().nth(2).flatten();
    assert_eq!(t.as_ref().map(|t| t.from.as_str()), Some("sibling1-x"));
    assert_eq!(
        t.as_ref().map(|t| t.rule),
        Some(Rule::SuccessorOfASiblingsJob)
    );
    assert_eq!(
        t.map(|t| t.quote),
        Some(
            "first message: \"successor of field session B of the kit's research and architecture\""
                .to_owned()
        )
    );
}

#[test]
fn the_second_rule_needs_a_clear_winner_a_recorded_session_starter_and_an_earlier_sibling() {
    let boss = started_by("boss");
    let other = started_by("other");
    let you = YOU;
    let job = "You are the successor of field session B of the kit.";
    // a tie between two siblings
    let tie = [
        input("sibling1-x", "field session B", "", 1.0, &boss),
        input("sibling2-x", "field session B", "", 2.0, &boss),
        input("newcomer-x", "new", job, 9.0, &boss),
    ];
    assert_eq!(take_overs(&tie).get(2), Some(&None));
    // a fit of two words only
    let short_run = [
        input("sibling1-x", "field session", "", 1.0, &boss),
        input("newcomer-x", "new", job, 9.0, &boss),
    ];
    assert_eq!(take_overs(&short_run).get(1), Some(&None));
    // the sibling has another starter
    let stranger = [
        input("sibling1-x", "field session B", "", 1.0, &other),
        input("newcomer-x", "new", job, 9.0, &boss),
    ];
    assert_eq!(take_overs(&stranger).get(1), Some(&None));
    // the sibling is later
    let later = [
        input("sibling1-x", "field session B", "", 10.0, &boss),
        input("newcomer-x", "new", job, 9.0, &boss),
    ];
    assert_eq!(take_overs(&later).get(1), Some(&None));
    // the one who took over was started by him
    let by_you = [
        input("sibling1-x", "field session B", "", 1.0, &you),
        input("newcomer-x", "new", job, 9.0, &you),
    ];
    assert_eq!(take_overs(&by_you).get(1), Some(&None));
    // a starter that is not known
    let unknown = Known::not_known(truth::Why::NoStarterRecord);
    let none_known = [
        input("sibling1-x", "field session B", "", 1.0, &boss),
        input("newcomer-x", "new", job, 9.0, &unknown),
    ];
    assert_eq!(take_overs(&none_known).get(1), Some(&None));
}

#[test]
fn a_short_job_is_quoted_whole_and_an_empty_list_gives_an_empty_list() {
    let boss = started_by("boss");
    let all = [
        input("sibling1-x", "field session B", "", 1.0, &boss),
        input(
            "newcomer-x",
            "new",
            "you are the successor of  field   session B\nnext line",
            9.0,
            &boss,
        ),
    ];
    let t = take_overs(&all).into_iter().nth(1).flatten();
    assert_eq!(
        t.map(|t| t.quote),
        Some("first message: \"successor of field session B\"".to_owned())
    );
    assert!(take_overs(&[]).is_empty());
}
