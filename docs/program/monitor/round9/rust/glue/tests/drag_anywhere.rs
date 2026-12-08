//! A box can be dragged to any place and stays where it is put (the owner, tt2-0011: "they are limited in a space i
//! cant drag wherever tf i want"; finding B2 of the built screens). Let go past the picture's bounds, the box is where
//! the hand put it, the next picture's bounds hold it, the stage can scroll to it, a refresh keeps it there, and no
//! other box moves.
//!
//! Driven through the glue's own exports, as the page drives it: the pointer's points are in the picture element's
//! px (the page's `rel`), so `picture px * s + t` under the camera the frame gave.

use serde_json::{Value, json};

/// The epoch ms of minute 0.
const BASE: f64 = 1_000_000.0;
/// The page is read and shown at 20:00 of the day that starts at minute 1440.
const NOW: f64 = 2640.0;

fn data() -> Value {
    let you = json!({ "how": "recorded", "value": { "kind": "you" },
                      "place": { "kind": "session_line", "file": "s.jsonl", "line": 1 } });
    let working = json!({ "how": "worked out", "value": "working", "rule": "in a turn" });
    let session = |id: &str, tag: &str, start: f64| {
        json!({ "id": id, "tag": tag, "name": format!("Session {tag}"), "start": start, "end": null,
                "segs": [[start, NOW]], "helpers": [], "waits": [], "steps": [], "owner": [],
                "status": working, "starter": you })
    };
    let ids = [
        ("d1a90000", "DA", 2500.0),
        ("d1b90000", "DB", 2510.0),
        ("d1c90000", "DC", 2520.0),
    ];
    json!({
        "replayStart": 1440.0,
        "replayEnd": NOW,
        "baseMs": BASE,
        "madeMs": BASE + NOW * 60_000.0,
        "sessions": ids.iter().map(|(id, tag, st)| session(id, tag, *st)).collect::<Vec<_>>(),
        "firstPage": ids.iter().map(|(id, _, _)| json!({ "id": id, "status": working, "starter": you })).collect::<Vec<_>>(),
        "parts": [],
        "events": [],
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Rect {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
}

struct Seen {
    boxes: Vec<(String, Rect)>,
    bb: Rect,
    cam: [f64; 5],
}

fn rect(v: &Value) -> Rect {
    let n = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
    Rect {
        x0: n("x0"),
        y0: n("y0"),
        x1: n("x1"),
        y1: n("y1"),
    }
}

fn err<E>(what: &'static str) -> impl FnOnce(E) -> String {
    move |_| format!("{what} failed")
}

/// One frame on a stage `w` by `h`, then what it drew.
fn frame(ts: &mut f64, w: f64, h: f64) -> Result<Seen, String> {
    *ts += 16.0;
    glue::frame(*ts, w, h, 1000.0 + *ts).map_err(err("frame"))?;
    let st: Value =
        serde_json::from_str(&glue::state().map_err(err("state"))?).map_err(|e| e.to_string())?;
    let boxes = st
        .get("boxes")
        .and_then(Value::as_array)
        .ok_or("no boxes")?
        .iter()
        .filter(|b| b.get("kind").and_then(Value::as_str) == Some("session"))
        .filter_map(|b| Some((b.get("id")?.as_str()?.to_owned(), rect(b))))
        .collect();
    let cam = st.get("cam").ok_or("no camera")?;
    let c = |k: &str| cam.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
    Ok(Seen {
        boxes,
        bb: rect(st.get("bb").ok_or("no bounds")?),
        cam: [c("s"), c("tx"), c("ty"), c("w"), c("h")],
    })
}

fn at(seen: &Seen, id: &str) -> Result<Rect, String> {
    seen.boxes
        .iter()
        .find(|(k, _)| k == id)
        .map(|(_, r)| *r)
        .ok_or_else(|| format!("box {id} is not drawn"))
}

fn input(kind: &str, p: [f64; 2]) -> Result<(), String> {
    glue::input(kind, p[0], p[1], 0.0, "").map_err(err("input"))?;
    Ok(())
}

/// Drags the first session's box so its top left lies `beyond` past the picture's bounds (past the top left for a
/// negative offset, past the bottom right for a positive one), on a stage `w` by `h`, and checks where everything is.
fn drag_past_the_bounds(w: f64, h: f64, beyond: [f64; 2]) -> Result<(), String> {
    glue::update(&data().to_string()).map_err(err("update"))?;
    let set = json!({ "page": "now", "now": NOW, "level": 0, "paused": true, "instant": true });
    glue::input("set", 0.0, 0.0, 0.0, &set.to_string()).map_err(err("set"))?;
    let mut ts = 0.0;
    let before = frame(&mut ts, w, h)?;
    let (id, held) = before.boxes.first().cloned().ok_or("no session box")?;
    let [s, tx, ty, _, _] = before.cam;
    let to = [
        if beyond[0] < 0.0 {
            before.bb.x0 + beyond[0]
        } else {
            before.bb.x1 + beyond[0]
        },
        if beyond[1] < 0.0 {
            before.bb.y0 + beyond[1]
        } else {
            before.bb.y1 + beyond[1]
        },
    ];
    let press = [
        f64::midpoint(held.x0, held.x1) * s + tx,
        f64::midpoint(held.y0, held.y1) * s + ty,
    ];
    let hand = [
        press[0] + (to[0] - held.x0) * s,
        press[1] + (to[1] - held.y0) * s,
    ];
    input("down", press)?;
    input("move", [press[0] + 12.0, press[1] + 12.0])?;
    frame(&mut ts, w, h)?;
    // the hand goes there and stays a while: the page sends its point again on the next frames
    for _ in 0..4 {
        input("move", hand)?;
        frame(&mut ts, w, h)?;
    }
    input("up", hand)?;
    frame(&mut ts, w, h)?;
    let after = frame(&mut ts, w, h)?;
    let now = at(&after, &id)?;
    assert!(
        (now.x0 - to[0]).abs() < 0.5 && (now.y0 - to[1]).abs() < 0.5,
        "let go at {to:?}, the box is at ({}, {})",
        now.x0,
        now.y0
    );
    // no other box moves
    for (other, r) in before.boxes.iter().filter(|(k, _)| *k != id) {
        assert_eq!(at(&after, other)?, *r, "box {other} moved");
    }
    // the next picture's bounds hold it, and the stage can scroll to all of it: the glue's scroll runs from 0 to the
    // camera's size less the stage's (glue.js placeKept), so the box lies within the camera's size, or the stage's
    let b = after.bb;
    assert!(
        b.x0 <= now.x0 && b.y0 <= now.y0 && now.x1 <= b.x1 && now.y1 <= b.y1,
        "the bounds {b:?} do not hold the box {now:?}"
    );
    let [s, tx, ty, cw, ch] = after.cam;
    let reach = [cw.max(w), ch.max(h)];
    let on = [
        now.x0 * s + tx,
        now.y0 * s + ty,
        now.x1 * s + tx,
        now.y1 * s + ty,
    ];
    assert!(
        on[0] >= -0.5 && on[1] >= -0.5 && on[2] <= reach[0] + 0.5 && on[3] <= reach[1] + 0.5,
        "the box lies at {on:?} on a stage that scrolls over {reach:?}"
    );
    // a refresh keeps it there
    glue::update(&data().to_string()).map_err(err("update"))?;
    let again = frame(&mut ts, w, h)?;
    assert_eq!(at(&again, &id)?, now, "a refresh moved the box");
    Ok(())
}

#[test]
fn a_box_let_go_left_of_and_above_the_picture_stays_there_on_a_wide_stage() -> Result<(), String> {
    drag_past_the_bounds(1870.0, 1000.0, [-400.0, -300.0])
}

#[test]
fn a_box_let_go_right_of_and_below_the_picture_stays_there_on_a_wide_stage() -> Result<(), String> {
    drag_past_the_bounds(1870.0, 1000.0, [3000.0, 2000.0])
}

#[test]
fn a_box_let_go_left_of_and_above_the_picture_stays_there_on_a_stage_that_scrolls()
-> Result<(), String> {
    drag_past_the_bounds(320.0, 240.0, [-400.0, -300.0])
}

#[test]
fn a_box_let_go_right_of_and_below_the_picture_stays_there_on_a_stage_that_scrolls()
-> Result<(), String> {
    drag_past_the_bounds(320.0, 240.0, [3000.0, 2000.0])
}
