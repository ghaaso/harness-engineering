//! fp-K8's oracle (PLAN.md step 9.5; R-028 as changed, R-090, R-009; his points 9 and 10; audit B9, B10; C-015, C-021,
//! C-023). History, live and resting at its end, moves on with each new read instead of showing every session "not
//! known" once the read is a few seconds past its minute; its clock runs in order, with a time for every box and a
//! folded stretch always between the sessions before it and after it; a band's words wrap inside the band at 600 px
//! instead of pushing the page sideways; and a band says what the records hold ("no record read"), never "nothing
//! ran". Every expected value is the rule above, not the new code's output (FM-01). On the build before this row, every
//! test here but the guard fails.

use picture::layout::draw::{Decoded, Element, Layer};
use picture::layout::input::{Config, Day, FileFacts, Level, Memory, SessionState, State};
use picture::layout::text::ApproxMeasure;
use picture::layout::{Ctx, Picture, layout_picture};
use picture::logic::camera::max_width;
use picture::logic::clock::Clock;
use picture::logic::views::{PageName, View};
use serde_json::{Value, json};
use truth::{Known, Rule, Starter, Status, Why};

type Res = Result<(), String>;

/// Five sessions he started, by start: three before a quiet stretch from 12:00 to 15:05 and two after it. The first
/// three wait for him through the stretch.
const DAY: [(&str, &str, f64, f64); 5] = [
    ("a1a1a1a1", "TMBP", 600.0, 650.0),
    ("b2b2b2b2", "ISFT", 640.0, 690.0),
    ("c3c3c3c3", "TMB2", 700.0, 720.0),
    ("d4d4d4d4", "FPCA", 905.0, 950.0),
    ("e5e5e5e5", "RMTA", 930.0, 990.0),
];
const GAP: (f64, f64) = (720.0, 905.0);
const NOW: f64 = 1000.0;

fn day() -> Result<Day, String> {
    let sessions: Vec<Value> = DAY
        .iter()
        .map(|&(id, tag, start, end)| {
            let waits = if end <= GAP.0 {
                json!([[GAP.0 - 5.0, GAP.1 + 5.0, "asks"]])
            } else {
                json!([])
            };
            json!({ "id": id, "tag": tag, "name": format!("work of {tag}"), "start": start, "end": end,
                    "segs": [[start, end]], "helpers": [], "waits": waits })
        })
        .collect();
    let names: Vec<String> = (0..7).map(|d| format!("Day {d}")).collect();
    serde_json::from_value(json!({
        "wkDay": 1440.0, "dayNames": names, "sessions": sessions, "parts": {}, "away": [],
    }))
    .map_err(|e| format!("the day does not load: {e}"))
}

fn state() -> State {
    State {
        clock: "16:40".into(),
        day: "Day 0".into(),
        sessions: DAY
            .iter()
            .map(|&(id, tag, ..)| SessionState {
                id: id.into(),
                tag: tag.into(),
                state: "ended".into(),
                status: Known::worked_out(Status::Finished, Rule::InATurn),
                starter: Known::<Starter>::not_known(Why::NoStarterRecord),
                ..SessionState::default()
            })
            .collect(),
        ..State::default()
    }
}

/// History of the day at `NOW` on a stage `stage_w` px wide, as the page asks for it.
fn history(stage_w: f64) -> Result<Picture, String> {
    let (day, st, files) = (day()?, state(), FileFacts::default());
    let cfg = Config {
        now: NOW,
        level: Level::All,
        history: true,
        max_w: Some(max_width(stage_w)),
        ..Config::default()
    };
    let ctx = Ctx {
        day: &day,
        state: &st,
        cfg: &cfg,
        files: &files,
        measure: &ApproxMeasure,
    };
    layout_picture(&ctx, &mut Memory::default()).map_err(|e| format!("{e:?}"))
}

/// A keyed node of the picture: its key, its place and the texts inside it.
struct Node {
    k: String,
    y: f64,
    texts: Vec<String>,
}

fn nodes(p: &Picture) -> Result<Vec<Node>, String> {
    fn texts(e: &Element, out: &mut Vec<String>) {
        out.extend(e.text.clone());
        for c in &e.children {
            texts(c, out);
        }
    }
    fn walk(e: &Element, out: &mut Vec<Node>) {
        if e.tag == "node" {
            let get = |name: &str| e.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v);
            let mut t = Vec::new();
            texts(e, &mut t);
            out.push(Node {
                k: match get("k") {
                    Some(Decoded::Str(s)) => s.clone(),
                    _ => String::new(),
                },
                y: match get("y") {
                    Some(Decoded::Num(n)) => *n,
                    _ => f64::NAN,
                },
                texts: t,
            });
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

/// The clock as the glue runs it live: Now follows the wall clock, then History is opened at minute 600.
fn live_history_at_600() -> (Clock, View) {
    let mut c = Clock::new(0.0, 600.0, 1.0, true, false);
    c.live = true;
    c.follow = true;
    let mut view = View::default();
    c.step(1000.0, 600.0, &[], false);
    let m = c.m;
    c.set_page(&mut view, PageName::History, m);
    c.step(1016.0, 600.0, &[], false);
    (c, view)
}

#[test]
fn live_history_resting_at_its_end_moves_on_to_each_new_read() -> Res {
    let (mut c, _) = live_history_at_600();
    // the next read, 4 s on: the glue sets the end to the read's minute; the frame after it comes a moment later
    let read = 600.0 + 4.0 / 60.0;
    c.t1 = read;
    c.step(5000.0, read + 0.5 / 60.0, &[], true);
    if c.m >= read && c.m <= c.t1 {
        Ok(())
    } else {
        Err(format!(
            "History stays at minute {} after a read at {read} (end {}): the read is shown as not known",
            c.m, c.t1
        ))
    }
}

#[test]
fn live_history_moved_back_stays_where_he_put_it() -> Res {
    let (mut c, _) = live_history_at_600();
    c.nudge(-1.0);
    let back = c.m;
    c.t1 = 600.0 + 4.0 / 60.0;
    c.step(5000.0, 600.1, &[], true);
    if (c.m - back).abs() < 1e-9 {
        Ok(())
    } else {
        Err(format!(
            "History moved from minute {back} to {} on a read",
            c.m
        ))
    }
}

#[test]
fn every_box_on_the_history_clock_has_its_own_time() -> Res {
    let all = nodes(&history(1870.0)?)?;
    let missing: Vec<&str> = DAY
        .iter()
        .map(|d| d.0)
        .filter(|id| !all.iter().any(|n| n.k == format!("tm:{id}")))
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!("no time on the clock for {missing:?}"))
    }
}

#[test]
fn the_clock_runs_in_order_with_the_band_between() -> Res {
    let all = nodes(&history(1870.0)?)?;
    let band = all
        .iter()
        .find(|n| n.k == format!("band:{}", GAP.0))
        .ok_or("no band for the quiet stretch")?;
    let mut wrong = Vec::new();
    let mut last: Option<(&str, f64)> = None;
    for &(id, tag, start, _) in &DAY {
        let Some(t) = all.iter().find(|n| n.k == format!("tm:{id}")) else {
            continue;
        };
        if let Some((prev, y)) = last
            && t.y <= y
        {
            wrong.push(format!("{tag} at {} is not below {prev} at {y}", t.y));
        }
        let before = start < GAP.1;
        if before == (t.y > band.y) {
            wrong.push(format!(
                "{tag} (start {start}) at {} is on the wrong side of the band at {}",
                t.y, band.y
            ));
        }
        last = Some((tag, t.y));
    }
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(wrong.join("; "))
    }
}

#[test]
fn at_600_px_the_band_and_its_chip_stay_inside_the_page() -> Res {
    let p = history(600.0)?;
    let wide = p.bb.x1 - p.bb.x0;
    let room = max_width(600.0);
    if wide <= room + 1.0 {
        Ok(())
    } else {
        Err(format!(
            "History is {wide} px wide where the page gives {room}: it scrolls sideways"
        ))
    }
}

/// The keys of the operations drawn beside TMB2, opened alone while it waits for him, in History (`history`) or at Now.
fn ops_beside_a_waiting_session(history: bool) -> Result<Vec<String>, String> {
    let (day, files) = (day()?, FileFacts::default());
    let mut st = state();
    for s in &mut st.sessions {
        if s.tag == "TMB2" {
            s.state = "waiting".into();
            s.status = Known::worked_out(Status::WaitsForYou, Rule::AskedYou);
        }
    }
    let cfg = Config {
        now: NOW,
        level: Level::Session,
        open: "TMB2".into(),
        history,
        max_w: Some(max_width(1870.0)),
        ..Config::default()
    };
    let ctx = Ctx {
        day: &day,
        state: &st,
        cfg: &cfg,
        files: &files,
        measure: &ApproxMeasure,
    };
    let p = layout_picture(&ctx, &mut Memory::default()).map_err(|e| format!("{e:?}"))?;
    Ok(nodes(&p)?
        .into_iter()
        .map(|n| n.k)
        .filter(|k| k.starts_with("op:"))
        .collect())
}

/// O1 (R-028, R-026): History is a record. A session that waited at the History minute is not offered Answer or Stop
/// there: an answer or a stop given from History would reach the session as it is now, not as it was then. Open in the
/// app stays. At Now the same waiting session is offered Answer (the case holds).
#[test]
fn history_offers_no_answer_or_stop_at_a_past_minute() -> Res {
    let now = ops_beside_a_waiting_session(false)?;
    if !now.iter().any(|k| k == "op:answer") {
        return Err(format!(
            "at Now the waiting session is offered {now:?}: the case does not hold"
        ));
    }
    let past = ops_beside_a_waiting_session(true)?;
    let acts: Vec<&String> = past
        .iter()
        .filter(|k| *k == "op:answer" || *k == "op:stop")
        .collect();
    if acts.is_empty() && past.iter().any(|k| k == "op:app") {
        Ok(())
    } else {
        Err(format!("History offers {past:?} beside a past wait"))
    }
}

#[test]
fn a_band_says_no_record_was_read_not_that_nothing_ran() -> Res {
    for stage_w in [1870.0, 600.0] {
        let all = nodes(&history(stage_w)?)?;
        let words: Vec<String> = all
            .iter()
            .filter(|n| n.k.starts_with("bandt:"))
            .flat_map(|n| n.texts.clone())
            .collect();
        let joined = words.join(" ");
        if words.is_empty()
            || joined.contains("nothing ran")
            || !joined.contains("no record read for 3 h 05 min")
        {
            return Err(format!("at {stage_w} px the band says {words:?}"));
        }
    }
    Ok(())
}
