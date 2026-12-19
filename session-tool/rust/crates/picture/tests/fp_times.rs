//! fp-R9's oracle (PLAN.md step 8.5; R-090, his point 10: the tool never shows as fact what it does not know). A session
//! whose times are not known (C-090's planted H4: its file holds no dated record) reaches the page as not known: the
//! page input loads it (today's `start: f64` stopped the whole day from loading), it is on the page at every minute as a
//! box whose status is not known, never running, and neither the History clock nor the times beside an opened session
//! write a time or a play-back for it. Every expected value is the rule of C-090, not the new code's output (FM-01). On
//! the old shapes (`start: f64`, `end: null` read as open, the `start <= now` filters) the day does not load and every
//! test here fails.

use picture::layout::draw::{Decoded, Element, Layer};
use picture::layout::input::{Config, Day, FileFacts, Level, Memory, SessionState, State, Times};
use picture::layout::text::ApproxMeasure;
use picture::layout::tree::select_sessions;
use picture::layout::{Ctx, Picture, layout_picture};
use serde_json::{Value, json};
use truth::{Known, Rule, Starter, Status, Why};

type Res = Result<(), String>;

/// H4 of `checks/truth.mjs` (`PLANTED.H4`, short id) and a dated session beside it.
const H4: &str = "e8e8e8e8";
const A: &str = "a1a1a1a1";

/// The session as the reader writes it (`model::Times`): no `start`, no `end`, and `times` not known.
fn h4_as_the_reader_writes_it() -> Value {
    json!({ "id": H4, "tag": "H4", "name": "planted", "segs": [], "helpers": [], "waits": [],
            "times": { "how": "not known", "why": { "kind": "no_record" } } })
}

/// The day as the glue hands it to the layout (`parse_data`: `serde_json::from_value` of the sessions as read).
fn day_with(h4: &Value) -> Result<Day, String> {
    let a = json!({ "id": A, "tag": "A", "name": "dated", "start": 600.0, "end": null,
                    "segs": [[600.0, 690.0]], "helpers": [], "waits": [] });
    let names: Vec<String> = (0..7).map(|d| format!("Day {d}")).collect();
    serde_json::from_value(json!({
        "wkDay": 1440.0, "dayNames": names, "sessions": [a, h4], "parts": {}, "away": [],
    }))
    .map_err(|e| format!("the day does not load: {e}"))
}

/// The state the glue gives: A works; H4 has no state word and its status is not known.
fn state() -> State {
    State {
        clock: "11:40".into(),
        day: "Day 0".into(),
        sessions: vec![
            SessionState {
                id: A.into(),
                tag: "A".into(),
                state: "working".into(),
                status: Known::worked_out(Status::Working, Rule::InATurn),
                starter: Known::not_known(Why::NoStarterRecord),
                ..SessionState::default()
            },
            SessionState {
                id: H4.into(),
                tag: "H4".into(),
                status: Known::not_known(Why::NoRecord),
                starter: Known::<Starter>::not_known(Why::NoStarterRecord),
                ..SessionState::default()
            },
        ],
        ..State::default()
    }
}

fn config(now: f64, level: Level, open: &str, history: bool) -> Config {
    Config {
        now,
        level,
        open: open.into(),
        history,
        ..Config::default()
    }
}

fn picture(day: &Day, cfg: &Config) -> Result<Picture, String> {
    let st = state();
    let files = FileFacts::default();
    let ctx = Ctx {
        day,
        state: &st,
        cfg,
        files: &files,
        measure: &ApproxMeasure,
    };
    let p = layout_picture(&ctx, &mut Memory::default()).map_err(|e| format!("{e:?}"))?;
    if p.missing {
        return Err(format!("the picture at {} is missing", cfg.now));
    }
    Ok(p)
}

fn attr<'a>(e: &'a Element, name: &str) -> Option<&'a str> {
    e.attrs
        .iter()
        .find(|(k, _)| k == name)
        .and_then(|(_, v)| match v {
            Decoded::Str(s) => Some(s.as_str()),
            Decoded::Num(_) | Decoded::Path(_) => None,
        })
}

/// Every keyed node of the picture, with the texts inside it.
fn nodes(p: &Picture) -> Result<Vec<(String, String, Vec<String>)>, String> {
    fn texts(e: &Element, out: &mut Vec<String>) {
        out.extend(e.text.clone());
        for c in &e.children {
            texts(c, out);
        }
    }
    fn walk(e: &Element, out: &mut Vec<(String, String, Vec<String>)>) {
        if e.tag == "node" {
            let mut t = Vec::new();
            texts(e, &mut t);
            out.push((
                attr(e, "k").unwrap_or_default().to_string(),
                attr(e, "act").unwrap_or_default().to_string(),
                t,
            ));
        }
        for c in &e.children {
            walk(c, out);
        }
    }
    let mut out = Vec::new();
    for e in &p.list.decode(Layer::Nodes).map_err(|e| format!("{e:?}"))? {
        walk(e, &mut out);
    }
    Ok(out)
}

#[test]
fn the_page_input_reads_a_session_with_no_times_as_not_known() -> Res {
    let day = day_with(&h4_as_the_reader_writes_it())?;
    let h4 = day
        .sessions
        .iter()
        .find(|s| s.id == H4)
        .ok_or("H4 is not in the day")?;
    match &h4.times {
        Times::NotKnown(Why::NoRecord) => Ok(()),
        other => Err(format!("H4's times read as {other:?}")),
    }
}

#[test]
fn a_null_start_and_end_is_not_known_never_open() -> Res {
    // fp-R8's shape: `start: null` stopped the day loading, and `end: null` means "still running"
    let mut h4 = h4_as_the_reader_writes_it();
    let o = h4.as_object_mut().ok_or("not an object")?;
    o.remove("times");
    o.insert("start".into(), Value::Null);
    o.insert("end".into(), Value::Null);
    let day = day_with(&h4)?;
    let h4 = day
        .sessions
        .iter()
        .find(|s| s.id == H4)
        .ok_or("H4 is not in the day")?;
    match &h4.times {
        Times::NotKnown(Why::NotSent) => Ok(()),
        other => Err(format!("a null start and end read as {other:?}")),
    }
}

#[test]
fn a_dated_session_reads_as_before() -> Res {
    let day = day_with(&h4_as_the_reader_writes_it())?;
    let a = day
        .sessions
        .iter()
        .find(|s| s.id == A)
        .ok_or("A is not in the day")?;
    if a.times
        == (Times::Dated {
            start: 600.0,
            end: None,
        })
    {
        Ok(())
    } else {
        Err(format!("A's times read as {:?}", a.times))
    }
}

#[test]
fn it_is_kept_at_every_minute_and_drawn_as_a_box_that_is_not_running() -> Res {
    let day = day_with(&h4_as_the_reader_writes_it())?;
    let mut wrong = Vec::new();
    // 500 is before every dated start; a time not known places it neither before nor after. Every session is kept by
    // the time filters at both; Now then draws the open ones only, so H4 (not open) has its box on History
    for now in [500.0, 700.0] {
        for history in [false, true] {
            let cfg = config(now, Level::All, "", history);
            let p = picture(&day, &cfg)?;
            if history && !nodes(&p)?.iter().any(|n| n.0 == format!("s:{H4}")) {
                wrong.push(format!("at {now} (history {history}) no box for H4"));
            }
            let st = state();
            let files = FileFacts::default();
            let ctx = Ctx {
                day: &day,
                state: &st,
                cfg: &cfg,
                files: &files,
                measure: &ApproxMeasure,
            };
            let tree = select_sessions(&ctx).map_err(|e| format!("{e:?}"))?;
            match tree.all.iter().find(|n| n.id == H4) {
                None => wrong.push(format!("at {now} H4 is not among the sessions")),
                Some(n) if n.open || n.start.is_some() => wrong.push(format!(
                    "at {now} H4 is drawn open {} at start {:?}",
                    n.open, n.start
                )),
                Some(_) => {}
            }
        }
    }
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(wrong.join("; "))
    }
}

#[test]
fn the_history_clock_writes_no_time_for_it() -> Res {
    let day = day_with(&h4_as_the_reader_writes_it())?;
    let all = nodes(&picture(&day, &config(700.0, Level::All, "", true))?)?;
    if !all.iter().any(|n| n.0 == format!("tm:{A}")) {
        return Err(
            "the clock wrote no time for the dated session: the test does not see the clock".into(),
        );
    }
    let made_up: Vec<&(String, String, Vec<String>)> = all
        .iter()
        .filter(|n| {
            n.0 == format!("tm:{H4}")
                || n.1
                    .strip_prefix("t:")
                    .is_some_and(|v| v.parse::<f64>().is_err())
        })
        .collect();
    if made_up.is_empty() {
        Ok(())
    } else {
        Err(format!("a time for H4: {made_up:?}"))
    }
}

#[test]
fn the_times_beside_an_opened_session_write_none_for_it() -> Res {
    let day = day_with(&h4_as_the_reader_writes_it())?;
    let dated = nodes(&picture(&day, &config(700.0, Level::Session, "A", true))?)?;
    if !dated.iter().any(|n| n.0 == format!("tm:{A}")) {
        return Err(
            "no time beside the opened dated session: the test does not see draw_times".into(),
        );
    }
    let opened = nodes(&picture(&day, &config(700.0, Level::Session, "H4", true))?)?;
    match opened.iter().find(|n| n.0 == format!("tm:{H4}")) {
        Some(n) => Err(format!("a time beside H4: {n:?}")),
        None => Ok(()),
    }
}

#[test]
fn its_box_says_not_known_and_no_status_word() -> Res {
    let day = day_with(&h4_as_the_reader_writes_it())?;
    let all = nodes(&picture(&day, &config(700.0, Level::Session, "H4", false))?)?;
    let h4 = all
        .iter()
        .find(|n| n.0 == format!("s:{H4}"))
        .ok_or("no box for H4")?;
    let words = ["working", "waits for you", "quiet", "finished", "abandoned"];
    let said: Vec<&String> =
        h4.2.iter()
            .filter(|t| words.iter().any(|w| t.starts_with(w)))
            .collect();
    if !h4.2.iter().any(|t| t.contains("not known")) || !said.is_empty() {
        return Err(format!("H4's box says {:?}", h4.2));
    }
    Ok(())
}
