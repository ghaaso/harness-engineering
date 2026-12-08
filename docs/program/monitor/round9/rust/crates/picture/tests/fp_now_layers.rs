//! ts-S7: Now's tree on layers (pictures 12, 01 and 13 of `docs/program/session-tool-picture-2026-12-08/shots/`, his "Yes,
//! these", r58-1012; R-001, R-006, R-041, R-095). Layer 1 is his own top sessions, each closed box saying what is under
//! it; each layer more hangs what the boxes on show started under them; below N of N the pictures' folds stand in a
//! row each ("3 reports · 1 new", "3 earlier, continued by these", "2 finished sessions"); at N of N every session is on
//! show. The wheel, `+` and `-` change the layer on Now and the view stays Now's first page.
//!
//! The data plants the two trees and the folded pair the pictures draw, from the pictures' own facts (titles, words,
//! plans, who started whom, which sessions were continued); every expected value is read off the pictures, never the
//! new code's output (FM-01). The frozen fixture of the 8 December reading goes through the reader, which this crate
//! does not hold; the closing run (ts-S17) lays it out. On the code as it was (f7e61148) this file does not build: the
//! layout had no layer, the page no layer step.

use picture::layout::boxes::{FoldKind, layers_to, now_word, word_value};
use picture::layout::draw::{Decoded, Element, Layer};
use picture::layout::hits::{BoxKind, HitBox};
use picture::layout::input::{Config, Day, FileFacts, Level, Memory, SessionState, State};
use picture::layout::text::{ApproxMeasure, tw};
use picture::layout::{Ctx, LayerCount, Picture, layout_picture};
use picture::logic::page::Page;
use picture::logic::views::{Effect, PageName, REASON_EVERY_LAYER, REASON_FEWEST_LAYERS};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use truth::said::{PlanBar, SessionSaid, Word};
use truth::{Known, Place, Rule, Starter, Status};

type Res = Result<(), String>;

/// The minute on show.
const NOW: f64 = 1000.0;

#[derive(Clone, Copy)]
enum By {
    You,
    NotKnown,
    Session(&'static str),
}

/// One planted session: id, tag (a code, never to be drawn), title, start, starter, word, plan (done, of, step).
type Planted = (
    &'static str,
    &'static str,
    &'static str,
    f64,
    By,
    Word,
    Option<(u32, u32, Option<&'static str>)>,
);

const SESSIONS: [Planted; 16] = [
    (
        "c",
        "QZC0",
        "Model build, preparation stage",
        50.0,
        By::NotKnown,
        Word::Finished,
        None,
    ),
    (
        "d",
        "QZD0",
        "Model build, top session 3",
        60.0,
        By::You,
        Word::Finished,
        None,
    ),
    (
        "a",
        "QZA0",
        "Session tool Rust migration orchestration",
        100.0,
        By::You,
        Word::Working,
        Some((3, 6, Some("Start the picture of the screens"))),
    ),
    (
        "b",
        "QZB0",
        "Harness architecture v2 design gaps",
        200.0,
        By::You,
        Word::StoppedNoReport,
        Some((
            1,
            6,
            Some("Check what the reading sessions left and count tokens"),
        )),
    ),
    (
        "b4",
        "QZB4",
        "Get and store the lost genetics and chemistry",
        210.0,
        By::Session("b"),
        Word::Reported,
        Some((1, 6, None)),
    ),
    (
        "b5",
        "QZB5",
        "Get and store what the session tree lost",
        215.0,
        By::Session("b"),
        Word::Reported,
        Some((1, 6, None)),
    ),
    (
        "b6",
        "QZB6",
        "Get and store what the kit's other fields lost",
        220.0,
        By::Session("b"),
        Word::Reported,
        Some((1, 6, None)),
    ),
    (
        "sc",
        "QZSC",
        "Side chat",
        230.0,
        By::Session("b5"),
        Word::Finished,
        None,
    ),
    (
        "a3",
        "QZA3",
        "Rust or C++ for each part of the session tool",
        300.0,
        By::Session("a"),
        Word::NewReport,
        Some((1, 5, None)),
    ),
    (
        "a4",
        "QZA4",
        "An assistant inside the session tool, yes or no",
        310.0,
        By::Session("a"),
        Word::Reported,
        Some((5, 6, None)),
    ),
    (
        "a5",
        "QZA5",
        "Trial of the session tool as a new operator",
        320.0,
        By::Session("a"),
        Word::Reported,
        Some((5, 6, None)),
    ),
    (
        "b1",
        "QZB1",
        "Read the lost genetics and chemistry texts",
        600.0,
        By::Session("b"),
        Word::NewReport,
        Some((3, 7, None)),
    ),
    (
        "b2",
        "QZB2",
        "Read the session tree's lost texts, group 1",
        610.0,
        By::Session("b"),
        Word::NewReport,
        Some((3, 7, None)),
    ),
    (
        "b3",
        "QZB3",
        "Read the kit's other fields' lost texts",
        620.0,
        By::Session("b"),
        Word::NewReport,
        Some((3, 7, None)),
    ),
    (
        "a1",
        "QZA1",
        "Session tool screens from real sessions",
        900.0,
        By::Session("a"),
        Word::Working,
        None,
    ),
    (
        "a2",
        "QZA2",
        "Session tool repair under the screen",
        910.0,
        By::Session("a"),
        Word::Working,
        Some((0, 5, Some("Read the review brief and findings"))),
    ),
];

/// The continuations the pictures name ("3 earlier, continued by these"): `by` took over the job of `from`.
const TAKES: [(&str, &str); 3] = [("b1", "b4"), ("b2", "b5"), ("b3", "b6")];

fn line(id: &str) -> Place {
    Place::SessionLine {
        file: format!("{id}.jsonl"),
        line: 1,
    }
}

/// What the data carries of each session's said facts: everything, or nothing (that source removed).
#[derive(Clone, Copy, PartialEq)]
enum Said {
    All,
    None,
}

fn said_of(p: &Planted, said: Said) -> SessionSaid {
    if said == Said::None {
        return SessionSaid::default();
    }
    let (id, .., word, plan) = *p;
    SessionSaid {
        word: Known::worked_out(word, Rule::EndedWithAReport),
        plan_bar: plan.map_or_else(
            || Known::not_known(truth::Why::NoRecord),
            |(done, total, current)| {
                Known::recorded(
                    PlanBar {
                        done,
                        total,
                        current: current.map(str::to_owned),
                    },
                    line(id),
                )
            },
        ),
        ..SessionSaid::default()
    }
}

fn day_with(rows: &[Planted], said: Said) -> Result<Day, String> {
    let mut sessions = Vec::new();
    for p in rows {
        let (id, tag, name, start, ..) = *p;
        let mut s = json!({ "id": id, "tag": tag, "name": name, "start": start, "end": null,
                            "segs": [[start, start + 30.0]], "helpers": [], "waits": [] });
        let extra = serde_json::to_value(said_of(p, said)).map_err(|e| e.to_string())?;
        if let (Some(o), Value::Object(e)) = (s.as_object_mut(), extra) {
            o.extend(e);
        }
        sessions.push(s);
    }
    let rule = serde_json::to_value(Rule::SuccessorOfASiblingsJob).map_err(|e| e.to_string())?;
    let takes: Vec<Value> = TAKES
        .iter()
        .map(|(by, from)| json!({ "by": by, "from": from, "rule": rule }))
        .collect();
    let names: Vec<String> = (0..7).map(|d| format!("Day {d}")).collect();
    serde_json::from_value(json!({
        "wkDay": 1440.0, "dayNames": names, "sessions": sessions, "parts": {}, "away": [], "takeOvers": takes,
    }))
    .map_err(|e| format!("the day does not load: {e}"))
}

fn status_of(w: Word) -> Status {
    match w {
        Word::Working => Status::Working,
        Word::AsksYou => Status::WaitsForYou,
        Word::Finished => Status::Finished,
        Word::StoppedNoReport | Word::Reported | Word::NewReport => Status::Quiet,
    }
}

/// The state at `NOW`; `starters`: whether the starters' records are there (that source removed when not).
fn state_with(rows: &[Planted], starters: bool) -> State {
    let sessions = rows
        .iter()
        .map(|&(id, tag, _, _, by, word, _)| SessionState {
            id: id.to_owned(),
            tag: tag.to_owned(),
            status: Known::worked_out(status_of(word), Rule::InATurn),
            starter: if !starters {
                truth::not_sent()
            } else {
                match by {
                    By::You => Known::recorded(Starter::You, line(id)),
                    By::NotKnown => Known::not_known(truth::Why::NoStarterRecord),
                    By::Session(p) => {
                        Known::recorded(Starter::Session { id: p.to_owned() }, line(id))
                    }
                }
            },
            ..SessionState::default()
        })
        .collect();
    State {
        clock: "16:40".into(),
        day: "Day 0".into(),
        sessions,
        ..State::default()
    }
}

fn cfg(layer: u32) -> Config {
    Config {
        now: NOW,
        level: Level::All,
        max_w: Some(1870.0),
        layer: Some(layer),
        ..Config::default()
    }
}

fn lay(day: &Day, st: &State, cfg: &Config) -> Result<Picture, String> {
    let files = FileFacts::default();
    let ctx = Ctx {
        day,
        state: st,
        cfg,
        files: &files,
        measure: &ApproxMeasure,
    };
    let p = layout_picture(&ctx, &mut Memory::default()).map_err(|e| format!("{e:?}"))?;
    if p.missing {
        return Err("the picture is missing".into());
    }
    Ok(p)
}

fn now_at(layer: u32) -> Result<Picture, String> {
    lay(
        &day_with(&SESSIONS, Said::All)?,
        &state_with(&SESSIONS, true),
        &cfg(layer),
    )
}

fn session_boxes(p: &Picture) -> Vec<&HitBox> {
    p.boxes
        .iter()
        .filter(|b| b.kind == BoxKind::Session)
        .collect()
}

fn ids(p: &Picture) -> BTreeSet<String> {
    session_boxes(p).iter().map(|b| b.id.clone()).collect()
}

fn set(v: &[&str]) -> BTreeSet<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

fn said_texts(p: &Picture) -> Vec<String> {
    p.list.statements().iter().map(|s| s.text.clone()).collect()
}

/// A keyed node: its act, its pop-up, and each text with its x, size and weight.
struct Node {
    k: String,
    act: String,
    tip: String,
    texts: Vec<(String, f64, f64, f64)>,
}

fn get<'a>(e: &'a Element, name: &str) -> Option<&'a Decoded> {
    e.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v)
}

fn num(e: &Element, name: &str) -> f64 {
    match get(e, name) {
        Some(Decoded::Num(n)) => *n,
        _ => 0.0,
    }
}

fn texts_of(e: &Element, out: &mut Vec<(String, f64, f64, f64)>) {
    if let Some(t) = &e.text {
        let weight = num(e, "font-weight");
        out.push((
            t.clone(),
            num(e, "x"),
            num(e, "font-size"),
            if weight > 0.0 { weight } else { 400.0 },
        ));
    }
    for c in &e.children {
        texts_of(c, out);
    }
}

fn walk(e: &Element, out: &mut Vec<Node>) {
    if e.tag == "node" {
        let s = |name: &str| match get(e, name) {
            Some(Decoded::Str(s)) => s.clone(),
            _ => String::new(),
        };
        let mut t = Vec::new();
        texts_of(e, &mut t);
        out.push(Node {
            k: s("k"),
            act: s("act"),
            tip: s("tip"),
            texts: t,
        });
    }
    for c in &e.children {
        walk(c, out);
    }
}

fn nodes(p: &Picture) -> Result<Vec<Node>, String> {
    let mut out = Vec::new();
    for e in p.list.decode(Layer::Nodes).map_err(|e| format!("{e:?}"))? {
        walk(&e, &mut out);
    }
    Ok(out)
}

// ---- layers 1, 2 and 3 are pictures 12, 01 and 13 ---------------------------------------------------------------

#[test]
fn layer_one_is_picture_12_his_trees_closed_with_what_is_under_them_and_the_finished_pair_folded()
-> Res {
    let p = now_at(1)?;
    assert_eq!(p.header.layers, Some(LayerCount { at: 1, of: 3 }));
    // his two trees and the fold of the two finished sessions, standing at its last box
    assert_eq!(ids(&p), set(&["a", "b", "d"]));
    let said = said_texts(&p);
    assert!(said.iter().any(|t| t == "2 finished sessions"), "{said:?}");
    // the line under each closed tree, wrapped whole inside its box (nothing cut)
    let all = said.join(" ");
    assert!(
        all.contains("Under it: 2 working · 1 new report · 2 earlier reports"),
        "picture 12's line under the orchestration: {said:?}"
    );
    assert!(
        all.contains("Under it: 3 new reports · 3 earlier reports · 1 finished"),
        "{said:?}"
    );
    assert!(
        !said
            .iter()
            .any(|t| t.starts_with("Under it") && t.ends_with('…')),
        "{said:?}"
    );
    assert!(
        said.iter().any(|t| t == "working") && said.iter().any(|t| t == "stopped with no report"),
        "{said:?}"
    );
    assert!(
        said.iter().any(|t| t.starts_with("3 of 6")),
        "the orchestration's plan: {said:?}"
    );
    assert!(
        said.iter().any(|t| t.starts_with("Start the picture")),
        "its step: {said:?}"
    );
    Ok(())
}

#[test]
fn layer_two_is_picture_01_with_its_two_folds_under_the_trees() -> Res {
    let p = now_at(2)?;
    assert_eq!(p.header.layers, Some(LayerCount { at: 2, of: 3 }));
    // a1 and a2 work; a3 to a5 reported and fold at a5; b4 to b6 were continued and fold at b6; b1 to b3 stand
    assert_eq!(
        ids(&p),
        set(&["a", "a1", "a2", "a5", "b", "b1", "b2", "b3", "b6", "d"])
    );
    let said = said_texts(&p);
    for fold in [
        "3 reports · 1 new",
        "3 earlier, continued by these",
        "2 finished sessions",
    ] {
        assert!(said.iter().any(|t| t == fold), "{fold}: {said:?}");
    }
    // the trees are open at layer 2: nothing says what is under them
    assert!(!said.iter().any(|t| t.starts_with("Under it")), "{said:?}");
    let acts: Vec<String> = nodes(&p)?.into_iter().map(|n| n.act).collect();
    for at in ["fold:a5", "fold:b6", "fold:d"] {
        assert!(acts.iter().any(|a| a == at), "{at}: {acts:?}");
    }
    Ok(())
}

#[test]
fn layer_three_is_picture_13_every_session_and_nothing_folded() -> Res {
    let p = now_at(3)?;
    assert_eq!(p.header.layers, Some(LayerCount { at: 3, of: 3 }));
    let all: Vec<&str> = SESSIONS.iter().map(|s| s.0).collect();
    assert_eq!(ids(&p), set(&all));
    assert!(!nodes(&p)?.iter().any(|n| n.act.starts_with("fold:")));
    // a layer asked past N is N
    let past = now_at(9)?;
    assert_eq!(past.header.layers, Some(LayerCount { at: 3, of: 3 }));
    assert_eq!(ids(&past), set(&all));
    Ok(())
}

#[test]
fn no_code_is_drawn_in_any_box_or_said_in_its_pop_up_at_any_layer() -> Res {
    for layer in 1..=3 {
        let p = now_at(layer)?;
        for n in nodes(&p)? {
            for (t, ..) in &n.texts {
                assert!(!t.contains("QZ"), "layer {layer}: a code drawn: {t}");
            }
            assert!(
                !n.tip.contains("QZ"),
                "layer {layer}: a code in the pop-up: {}",
                n.tip
            );
        }
    }
    Ok(())
}

// ---- R-006 and R-041 at each layer --------------------------------------------------------------------------------

fn overlap(a: &HitBox, b: &HitBox) -> bool {
    let w = a.at.x1.min(b.at.x1) - a.at.x0.max(b.at.x0);
    let h = a.at.y1.min(b.at.y1) - a.at.y0.max(b.at.y0);
    w > 0.5 && h > 0.5
}

#[test]
fn no_box_lies_over_another_and_every_text_stays_inside_its_box_at_each_layer() -> Res {
    for layer in 1..=3 {
        let p = now_at(layer)?;
        let bs = session_boxes(&p);
        for (i, a) in bs.iter().enumerate() {
            for (j, b) in bs.iter().enumerate() {
                assert!(
                    j <= i || !overlap(a, b),
                    "layer {layer}: {} over {}",
                    a.id,
                    b.id
                );
            }
        }
        let ns = nodes(&p)?;
        let mut boxed = 0;
        for n in &ns {
            let Some(b) = bs.iter().find(|b| n.k == format!("s:{}", b.id)) else {
                continue;
            };
            boxed += 1;
            let w = b.at.x1 - b.at.x0;
            for (t, x, size, weight) in &n.texts {
                let right = x + tw(&ApproxMeasure, t, *size, *weight);
                assert!(
                    right <= w + 1.0,
                    "layer {layer}: \"{t}\" ends at {right}, past its box ({w})"
                );
            }
        }
        assert_eq!(boxed, bs.len(), "layer {layer}: every box has its node");
    }
    Ok(())
}

#[test]
fn a_refresh_with_new_words_steps_and_plans_moves_no_box_at_any_layer() -> Res {
    let mut changed = SESSIONS;
    for p in &mut changed {
        match p.0 {
            // a plan comes, a plan goes, a step moves on, a word changes between two that do not fold
            "a1" => p.6 = Some((1, 4, Some("Draw the boxes"))),
            "a2" => {
                p.5 = Word::AsksYou;
                p.6 = None;
            }
            "a" => {
                p.6 = Some((
                    4,
                    6,
                    Some("Build the layers on Now, the wheel and the folds"),
                ))
            }
            "b" => p.6 = Some((2, 6, None)),
            _ => {}
        }
    }
    let at = |p: &Picture| -> Vec<(String, [f64; 4])> {
        session_boxes(p)
            .iter()
            .map(|b| (b.id.clone(), [b.at.x0, b.at.y0, b.at.x1, b.at.y1]))
            .collect()
    };
    for layer in 1..=3 {
        let before = now_at(layer)?;
        let after = lay(
            &day_with(&changed, Said::All)?,
            &state_with(&changed, true),
            &cfg(layer),
        )?;
        assert_eq!(at(&before), at(&after), "layer {layer}: a box moved");
    }
    Ok(())
}

// ---- the fold rule -------------------------------------------------------------------------------------------------

#[test]
fn a_fold_never_holds_a_session_that_works_asks_or_stopped() -> Res {
    // a4 asks him, a3 stopped and the side chat works: none may be folded, nor the box it is in
    let mut rows = SESSIONS;
    for p in &mut rows {
        match p.0 {
            "a4" => p.5 = Word::AsksYou,
            "sc" => p.5 = Word::Working,
            "a3" => p.5 = Word::StoppedNoReport,
            _ => {}
        }
    }
    let day = day_with(&rows, Said::All)?;
    let st = state_with(&rows, true);
    for layer in 1..=3 {
        let l = layers_to(&day.sessions, &st.sessions, &day.took_over(), layer, NOW);
        for f in l.levels.iter().flat_map(|v| &v.folds) {
            for b in &f.boxes {
                for &m in &b.members {
                    let s = day.sessions.get(m).ok_or("no session")?;
                    let x = st.sessions.iter().find(|x| x.id == s.id);
                    let w = word_value(&now_word(s, x));
                    assert!(
                        !matches!(
                            w,
                            Some(Word::Working | Word::AsksYou | Word::StoppedNoReport) | None
                        ),
                        "layer {layer}: {} ({w:?}) is folded in {:?}",
                        s.id,
                        f.kind
                    );
                }
            }
        }
    }
    // the continued fold lost b5 (the side chat under it works): two are left, still a fold
    let l = layers_to(&day.sessions, &st.sessions, &day.took_over(), 2, NOW);
    let cont = l
        .levels
        .iter()
        .flat_map(|v| &v.folds)
        .find(|f| f.kind == FoldKind::Continued)
        .ok_or("no continued fold")?;
    let b5 = day.sessions.iter().position(|s| s.id == "b5").ok_or("b5")?;
    assert!(!cont.boxes.iter().any(|b| b.root == b5));
    assert_eq!(cont.boxes.len(), 2);
    Ok(())
}

// ---- each source removed gives not known, never a guess ------------------------------------------------------------

#[test]
fn with_no_words_or_plans_sent_the_boxes_say_not_known_and_nothing_folds_by_a_guess() -> Res {
    // the screens' facts removed: the reader's status gives working and finished where it says so; the stopped and
    // reported ones (quiet to the reader) have no word of the pictures, so they keep the reader's word and never fold
    let day = day_with(&SESSIONS, Said::None)?;
    let st = state_with(&SESSIONS, true);
    for layer in 1..=3 {
        let p = lay(&day, &st, &cfg(layer))?;
        let said = said_texts(&p);
        assert!(
            said.iter()
                .any(|t| t.contains("its plan") && t.contains("not known")),
            "layer {layer}: {said:?}"
        );
        assert!(
            !said.iter().any(|t| t.contains(" of 6")),
            "layer {layer}: a plan was made up: {said:?}"
        );
        assert!(
            !said
                .iter()
                .any(|t| t.contains("reports") || t.contains("continued")),
            "layer {layer}: {said:?}"
        );
        let l = layers_to(&day.sessions, &st.sessions, &day.took_over(), layer, NOW);
        for f in l.levels.iter().flat_map(|v| &v.folds) {
            assert_eq!(
                f.kind,
                FoldKind::Finished,
                "layer {layer}: only the reader's finished may fold"
            );
        }
    }
    // the starters' records removed: every session is a top box of its own and says its starter is not known; no
    // layer hangs under another by a guess
    let st = state_with(&SESSIONS, false);
    let p = lay(&day_with(&SESSIONS, Said::All)?, &st, &cfg(2))?;
    assert_eq!(p.header.layers, Some(LayerCount { at: 1, of: 1 }));
    let said = said_texts(&p);
    assert!(said.iter().any(|t| t == "starter not known"), "{said:?}");
    Ok(())
}

// ---- the wheel, `+` and `-` on Now ---------------------------------------------------------------------------------

fn toast(e: &[Effect]) -> Option<&str> {
    e.iter().find_map(|x| match x {
        Effect::Toast(t) => Some(t.as_str()),
        _ => None,
    })
}

#[test]
fn on_now_the_wheel_and_the_keys_change_the_layer_and_the_view_stays_now() {
    let mut page = Page::default();
    page.set_layers(3);
    assert_eq!(
        (page.view.page, page.view.level),
        (PageName::Now, Level::All)
    );
    assert_eq!(page.layer_on_show(), 2, "Now opens at 2 of N (picture 01)");
    assert_eq!(page.config(1870.0).layer, Some(2));
    // the wheel out shows more, far from every box; in shows fewer
    page.on_wheel(1000.0, 100.0, false, [5.0, 5.0], false);
    assert_eq!(page.layer_on_show(), 3);
    let e = page.on_wheel(2000.0, 100.0, false, [5.0, 5.0], false);
    assert_eq!(toast(&e), Some(REASON_EVERY_LAYER));
    page.on_wheel(3000.0, -100.0, false, [5.0, 5.0], false);
    page.on_wheel(4000.0, -100.0, false, [5.0, 5.0], false);
    assert_eq!(page.layer_on_show(), 1);
    let e = page.layer_step(false, 5000.0);
    assert_eq!(toast(&e), Some(REASON_FEWEST_LAYERS));
    assert_eq!(
        (page.view.page, page.view.level),
        (PageName::Now, Level::All),
        "the view stays Now"
    );
    // a fold opens every layer
    page.on_click("fold:d", false, 6000.0);
    assert_eq!(page.layer_on_show(), 3);
    // the other views and History keep the old steps: no layer there
    page.view.level = Level::Hooks;
    assert_eq!(page.config(1870.0).layer, None);
    page.on_wheel(7000.0, 100.0, false, [5.0, 5.0], false);
    assert_eq!(
        page.view.level,
        Level::All,
        "the wheel out at Hooks goes back to Now's first page"
    );
    page.view.page = PageName::History;
    assert_eq!(page.config(1870.0).layer, None);
}
