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

// ---- ts-F4: lines by session, and the pictures' spacing, on data shaped like his ----------------------------------------
//
// His data (the top session's reading of 8 December, findings/F5-built-screens.md B1 and "the rest" (b)): a top session
// the desktop app rolled onto a second transcript file (`sessionFiles` joins them), with seven sessions started from it,
// most recorded against its current file; a session with a row of twelve sessions under it; a session whose recorded
// starter is not in the data. Every expected value is the planted record (FM-01): who started whom, and the gaps the
// approved pictures show (picture 13: 9 px between two children, 37 px from a box down to its child; picture 12: 26 px
// between rows), never the new code's output.

/// One planted file: id, tag, title, start, end, starter (by file id), whether its state is sent.
type HisFile = (
    &'static str,
    &'static str,
    &'static str,
    f64,
    Option<f64>,
    By,
    bool,
);

/// The files of his shape. `p1` and `p2` are one session (the app went on in `p2`); `p1` ended when `p2` began and its
/// state is sent as the glue sends it (with the session's facts).
const HIS: [HisFile; 24] = [
    (
        "p1",
        "QZP1",
        "Session tool Rust migration orchestration",
        100.0,
        Some(300.0),
        By::You,
        true,
    ),
    (
        "p2",
        "QZP2",
        "Session tool Rust migration orchestration",
        300.0,
        None,
        By::You,
        true,
    ),
    (
        "q",
        "QZQ0",
        "Harness architecture v2 design gaps",
        120.0,
        None,
        By::You,
        true,
    ),
    (
        "r",
        "QZR0",
        "Model build, preparation stage",
        130.0,
        None,
        By::Session("gone"),
        true,
    ),
    (
        "c1",
        "QZC1",
        "Session tool screens from real sessions",
        400.0,
        None,
        By::Session("p2"),
        true,
    ),
    (
        "c2",
        "QZC2",
        "Session tool repair under the screen",
        410.0,
        None,
        By::Session("p2"),
        true,
    ),
    (
        "c3",
        "QZC3",
        "Rust or C++ for each part of the session tool",
        420.0,
        None,
        By::Session("p2"),
        true,
    ),
    (
        "c4",
        "QZC4",
        "An assistant inside the session tool, yes or no",
        430.0,
        None,
        By::Session("p2"),
        true,
    ),
    (
        "c5",
        "QZC5",
        "Trial of the session tool as a new operator",
        440.0,
        None,
        By::Session("p2"),
        true,
    ),
    (
        "c6",
        "QZC6",
        "Early reading of the old tool's records",
        150.0,
        None,
        By::Session("p1"),
        true,
    ),
    (
        "c7",
        "QZC7",
        "Early count of the old tool's screens",
        160.0,
        None,
        By::Session("p1"),
        true,
    ),
    (
        "g1",
        "QZG1",
        "Side chat",
        500.0,
        None,
        By::Session("c1"),
        true,
    ),
    (
        "q1",
        "QZQ1",
        "Read the lost genetics and chemistry texts",
        600.0,
        None,
        By::Session("q"),
        true,
    ),
    (
        "q2",
        "QZQ2",
        "Read the session tree's lost texts, group 1",
        601.0,
        None,
        By::Session("q"),
        true,
    ),
    (
        "q3",
        "QZQ3",
        "Read the session tree's lost texts, group 2",
        602.0,
        None,
        By::Session("q"),
        true,
    ),
    (
        "q4",
        "QZQ4",
        "Read the kit's other fields' lost texts",
        603.0,
        None,
        By::Session("q"),
        true,
    ),
    (
        "q5",
        "QZQ5",
        "Get and store the lost genetics and chemistry",
        604.0,
        None,
        By::Session("q"),
        true,
    ),
    (
        "q6",
        "QZQ6",
        "Get and store what the session tree lost",
        605.0,
        None,
        By::Session("q"),
        true,
    ),
    (
        "q7",
        "QZQ7",
        "Get and store what the kit's other fields lost",
        606.0,
        None,
        By::Session("q"),
        true,
    ),
    (
        "q8",
        "QZQ8",
        "Count the tokens of the reading sessions",
        607.0,
        None,
        By::Session("q"),
        true,
    ),
    (
        "q9",
        "QZQ9",
        "Check what the reading sessions left",
        608.0,
        None,
        By::Session("q"),
        true,
    ),
    (
        "qa",
        "QZQA",
        "Write the design gaps down",
        609.0,
        None,
        By::Session("q"),
        true,
    ),
    (
        "qb",
        "QZQB",
        "Compare the gaps with the record book",
        610.0,
        None,
        By::Session("q"),
        true,
    ),
    (
        "qc",
        "QZQC",
        "Hand the gaps over to the top session",
        611.0,
        None,
        By::Session("q"),
        true,
    ),
];

/// What a test takes away: nothing, the reader's joins (`sessionFiles`), the starters' records, or the first file's
/// own state (as a session the app rolled over long ago carries it, `fp_join_boxes.rs`).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Gone {
    Nothing,
    Joins,
    Starters,
    FirstFileState,
}

fn his_day(files: &[HisFile], gone: Gone) -> Result<Day, String> {
    let said = serde_json::to_value(SessionSaid {
        word: Known::worked_out(Word::Working, Rule::InATurn),
        ..SessionSaid::default()
    })
    .map_err(|e| e.to_string())?;
    let mut sessions = Vec::new();
    for &(id, tag, name, start, end, ..) in files {
        let mut s = json!({ "id": id, "tag": tag, "name": name, "start": start, "end": end,
                            "segs": [[start, start + 30.0]], "helpers": [], "waits": [] });
        if let (Some(o), Value::Object(e)) = (s.as_object_mut(), said.clone()) {
            o.extend(e);
        }
        sessions.push(s);
    }
    let mut joins: Vec<Value> = vec![json!({ "id": "p2", "files": ["p1", "p2"] })];
    joins.extend(
        files
            .iter()
            .filter(|f| !matches!(f.0, "p1" | "p2"))
            .map(|f| json!({ "id": f.0, "files": [f.0] })),
    );
    let names: Vec<String> = (0..7).map(|d| format!("Day {d}")).collect();
    let mut d = json!({ "wkDay": 1440.0, "dayNames": names, "sessions": sessions, "parts": {}, "away": [] });
    if gone != Gone::Joins
        && let Some(o) = d.as_object_mut()
    {
        o.insert("sessionFiles".into(), Value::Array(joins));
    }
    serde_json::from_value(d).map_err(|e| format!("the day does not load: {e}"))
}

fn his_state(files: &[HisFile], gone: Gone) -> State {
    let sessions = files
        .iter()
        .filter(|f| f.6 && !(gone == Gone::FirstFileState && f.0 == "p1"))
        .map(|&(id, tag, _, _, _, by, _)| SessionState {
            id: id.to_owned(),
            tag: tag.to_owned(),
            status: Known::worked_out(Status::Working, Rule::InATurn),
            starter: match (gone, by) {
                (Gone::Starters, _) => truth::not_sent(),
                (_, By::You) => Known::recorded(Starter::You, line(id)),
                (_, By::NotKnown) => Known::not_known(truth::Why::NoStarterRecord),
                (_, By::Session(p)) => {
                    Known::recorded(Starter::Session { id: p.to_owned() }, line(id))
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

fn cfg_at(layer: u32, width: f64) -> Config {
    Config {
        max_w: Some(width),
        ..cfg(layer)
    }
}

/// The box a file stands in: its session's first file where the reader joined it, else itself.
fn head(id: &str, gone: Gone) -> &str {
    if id == "p2" && gone != Gone::Joins {
        "p1"
    } else {
        id
    }
}

fn tag_of(id: &str) -> Option<&'static str> {
    HIS.iter().find(|f| f.0 == id).map(|f| f.1)
}

/// The starter lines drawn into session boxes: (from, to) page keys, read from the lines buffer.
fn starter_lines(p: &Picture) -> Result<BTreeSet<(String, String)>, String> {
    let s = |e: &Element, name: &str| match get(e, name) {
        Some(Decoded::Str(v)) => v.clone(),
        _ => String::new(),
    };
    Ok(p.list
        .decode(Layer::Lines)
        .map_err(|e| format!("{e:?}"))?
        .iter()
        .filter(|e| e.tag == "path" && s(e, "data-to").starts_with("s:"))
        .map(|e| (s(e, "data-from"), s(e, "data-to")))
        .collect())
}

/// The lines the records give the boxes on show: from him where he is recorded as the starter, from the box of the
/// session a record names where that box is on show, none for anything else (R-090).
fn lines_owed(p: &Picture, gone: Gone) -> Result<BTreeSet<(String, String)>, String> {
    let on: BTreeSet<String> = ids(p);
    let mut owed = BTreeSet::new();
    for id in &on {
        let f = HIS
            .iter()
            .find(|f| f.0 == id)
            .ok_or_else(|| format!("{id} planted"))?;
        let to = format!("s:{}", f.1);
        match (gone, f.5) {
            (Gone::Starters, _) | (_, By::NotKnown) => {}
            (_, By::You) => {
                owed.insert(("you".to_owned(), to));
            }
            (_, By::Session(s)) => {
                let h = head(s, gone);
                if on.contains(h) {
                    let from = tag_of(h).ok_or_else(|| format!("{h} planted"))?;
                    owed.insert((format!("s:{from}"), to));
                }
            }
        }
    }
    Ok(owed)
}

#[test]
fn a_child_of_a_starter_on_two_files_has_its_line_at_every_layer() -> Res {
    for gone in [Gone::Nothing, Gone::Joins, Gone::Starters] {
        let day = his_day(&HIS, gone)?;
        let st = his_state(&HIS, gone);
        let of = if gone == Gone::Starters { 1 } else { 3 };
        for layer in 1..=of {
            let p = lay(&day, &st, &cfg_at(layer, 1870.0))?;
            assert_eq!(
                p.header.layers,
                Some(LayerCount { at: layer, of }),
                "{gone:?}"
            );
            let drawn = starter_lines(&p)?;
            let owed = lines_owed(&p, gone)?;
            assert_eq!(drawn, owed, "{gone:?}, layer {layer}: the lines drawn");
            if gone == Gone::Nothing && layer >= 2 {
                for c in ["c1", "c2", "c3", "c4", "c5", "c6", "c7"] {
                    let to = format!("s:{}", tag_of(c).ok_or("c")?);
                    assert!(
                        drawn.contains(&("s:QZP1".to_owned(), to)),
                        "layer {layer}: {c} has no line from its starter's box: {drawn:?}"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn one_app_session_on_two_transcript_files_is_one_box_with_his_line_at_every_layer() -> Res {
    for gone in [Gone::Nothing, Gone::FirstFileState] {
        let day = his_day(&HIS, gone)?;
        let st = his_state(&HIS, gone);
        for layer in 1..=3 {
            let p = lay(&day, &st, &cfg_at(layer, 1870.0))?;
            let on = ids(&p);
            assert!(
                on.contains("p1") && !on.contains("p2"),
                "{gone:?}, layer {layer}: {on:?}"
            );
            let drawn = starter_lines(&p)?;
            assert!(
                drawn.contains(&("you".to_owned(), "s:QZP1".to_owned())),
                "{gone:?}, layer {layer}: no line from him to the session on two files: {drawn:?}"
            );
            assert_eq!(drawn, lines_owed(&p, gone)?, "{gone:?}, layer {layer}");
        }
    }
    Ok(())
}

#[test]
fn a_starter_not_in_the_data_stays_not_known_with_no_line() -> Res {
    for gone in [Gone::Nothing, Gone::Joins] {
        let day = his_day(&HIS, gone)?;
        let st = his_state(&HIS, gone);
        for layer in 1..=3 {
            let p = lay(&day, &st, &cfg_at(layer, 1870.0))?;
            assert!(ids(&p).contains("r"), "{gone:?}, layer {layer}");
            let drawn = starter_lines(&p)?;
            assert!(
                !drawn.iter().any(|(_, to)| to == "s:QZR0"),
                "{gone:?}, layer {layer}: a line into a box whose starter is not in the data: {drawn:?}"
            );
            let tab = nodes(&p)?
                .into_iter()
                .find(|n| n.k == "s:r")
                .ok_or("r's node")?;
            assert!(
                tab.texts
                    .iter()
                    .any(|(t, ..)| t.contains("not on show") || t.contains("not known")),
                "{gone:?}, layer {layer}: {:?}",
                tab.texts
            );
        }
    }
    Ok(())
}

/// The least gap between two boxes side by side in the approved pictures (picture 13).
const PICTURE_GAP_X: f64 = 9.0;
/// The least gap between two rows of boxes in the approved pictures (picture 12: a box and the fold row under it).
const PICTURE_GAP_Y: f64 = 26.0;
/// The least gap from a box down to the box it started in the approved pictures (picture 13: the model build's pair).
const PICTURE_GAP_KID: f64 = 37.0;

#[test]
fn on_his_shape_no_two_boxes_are_closer_than_the_pictures_and_rows_stay_whole_on_a_wide_page() -> Res
{
    let day = his_day(&HIS, Gone::Nothing)?;
    let st = his_state(&HIS, Gone::Nothing);
    for width in [1870.0, 1000.0] {
        for layer in 1..=3 {
            let p = lay(&day, &st, &cfg_at(layer, width))?;
            let bs = session_boxes(&p);
            for (i, a) in bs.iter().enumerate() {
                for (j, b) in bs.iter().enumerate() {
                    if j <= i {
                        continue;
                    }
                    let gx = (b.at.x0 - a.at.x1).max(a.at.x0 - b.at.x1);
                    let gy = (b.at.y0 - a.at.y1).max(a.at.y0 - b.at.y1);
                    let near = if gy < 0.0 {
                        gx < PICTURE_GAP_X - 0.5
                    } else if gx < 0.0 {
                        gy < PICTURE_GAP_Y - 0.5
                    } else {
                        false
                    };
                    assert!(
                        !near,
                        "{width} px, layer {layer}: {} and {} are {gx:.1} px / {gy:.1} px apart",
                        a.id, b.id
                    );
                }
            }
            let at = |id: &str| bs.iter().find(|b| b.id == id);
            for f in &HIS {
                let By::Session(s) = f.5 else { continue };
                let (Some(kid), Some(parent)) = (at(f.0), at(head(s, Gone::Nothing))) else {
                    continue;
                };
                let gap = kid.at.y0 - parent.at.y1;
                assert!(
                    gap >= PICTURE_GAP_KID - 0.5,
                    "{width} px, layer {layer}: {} stands {gap:.1} px under {}",
                    f.0,
                    parent.id
                );
            }
            // on a page as wide as the pictures', every row of children is one row
            if width >= 1870.0 {
                for starter in ["p1", "q"] {
                    let tops: Vec<f64> = HIS
                        .iter()
                        .filter(
                            |f| matches!(f.5, By::Session(s) if head(s, Gone::Nothing) == starter),
                        )
                        .filter_map(|f| at(f.0))
                        .map(|b| b.at.y0)
                        .collect();
                    let spread = tops.iter().copied().fold(f64::MIN, f64::max)
                        - tops.iter().copied().fold(f64::MAX, f64::min);
                    assert!(
                        tops.is_empty() || spread < 0.5,
                        "{width} px, layer {layer}: the children of {starter} wrap into rows at {tops:?}"
                    );
                }
            }
        }
    }
    Ok(())
}
