//! Tests of the plan view's drawing (unit pv-view-2). The data is the reader's output on its frozen fixture of the
//! approved drawing's six sessions (`crates/reader/oracle/plan/expected.json`, made by the drawing's own extractor).
//! The expected shapes come from the drawing's hand-back (`C:/planview-poc/v2/HANDBACK.md`, measured by its script):
//! the group "6 sessions, 13 links, 3 sessions with several parents, no cycle" (a DAG); session 1 "9 lists, 7 parts,
//! 20 steps ... work went back twice" (a graph). The checks themselves (C-081 to C-086) are run on these states by the
//! glue's test, through `checks/pv-plan.mjs`.

use std::path::Path;

use super::super::screen::{Target, View};
use super::super::{Plan, levels};
use super::*;
use crate::layout::draw::{DrawList, Element, Layer};

fn data() -> Result<String, String> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("reader")
        .join("oracle")
        .join("plan")
        .join("expected.json");
    std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))
}

fn load() -> Result<(Plan, Facts), String> {
    let text = data()?;
    let plan: Plan = serde_json::from_str(&text).map_err(|e| format!("plan: {e}"))?;
    let facts: Facts = serde_json::from_str(&text).map_err(|e| format!("facts: {e}"))?;
    Ok((plan, facts))
}

/// Every place of the walk: the group, each session, each part, each step, and everything at once from each.
fn places(plan: &Plan) -> Vec<Target> {
    let mut out = vec![
        Target::new(View::Group, "", 0, 0, false),
        Target::new(View::Group, "", 0, 0, true),
    ];
    for s in &plan.sessions {
        out.push(Target::new(View::Session, &s.short, 0, 0, false));
        for p in &s.shape.parts {
            out.push(Target::new(View::Part, &s.short, p.n, 0, false));
            for &n in &p.steps {
                out.push(Target::new(View::Step, &s.short, p.n, n, false));
            }
        }
    }
    out
}

fn texts(e: &[Element], out: &mut Vec<String>) {
    for x in e {
        if let Some(t) = &x.text {
            out.push(t.clone());
        }
        texts(&x.children, out);
    }
}

#[test]
fn every_place_draws_and_decodes() -> Result<(), String> {
    let (plan, facts) = load()?;
    let mut list = DrawList::default();
    let mut n = 0_usize;
    for t in places(&plan) {
        let sc = levels::screen(&plan, &t).map_err(|e| format!("{t:?}: {e}"))?;
        draw(&plan, &facts, &sc, -300.0, &mut list).map_err(|e| format!("{t:?}: {e}"))?;
        for layer in [Layer::Nodes, Layer::Lines, Layer::Over] {
            list.decode(layer).map_err(|e| format!("{t:?}: {e}"))?;
        }
        let nodes = list.decode(Layer::Nodes).map_err(|e| e.to_string())?;
        // one keyed node a box, plus the band and the key (and the step up close at the step level)
        let extra = if t.view == View::Step { 3 } else { 2 };
        assert_eq!(nodes.len(), sc.blocks.len().saturating_add(extra), "{t:?}");
        let lines = list.decode(Layer::Lines).map_err(|e| e.to_string())?;
        assert_eq!(lines.len(), sc.wires.len() + sc.labels.len(), "{t:?}");
        n = n.saturating_add(1);
    }
    assert!(n > 60, "only {n} places walked");
    Ok(())
}

#[test]
fn boxes_say_what_the_plan_says() -> Result<(), String> {
    let (plan, facts) = load()?;
    let mut list = DrawList::default();
    let sc = levels::screen(&plan, &Target::new(View::Group, "", 0, 0, false))
        .map_err(|e| e.to_string())?;
    draw(&plan, &facts, &sc, -300.0, &mut list).map_err(|e| e.to_string())?;
    let mut all = Vec::new();
    texts(
        &list.decode(Layer::Nodes).map_err(|e| e.to_string())?,
        &mut all,
    );
    let words = all.join(" ");
    for s in &plan.sessions {
        let first = name(&s.title);
        let head = first.split(' ').take(2).collect::<Vec<_>>().join(" ");
        assert!(
            words.contains(&head),
            "session {} not named on the group view",
            s.short
        );
    }
    // the step up close names every helper and every changed file's short name (or its fitted head)
    let s = plan.sessions.first().ok_or("no session")?;
    let f = facts.session(&s.short).ok_or("no facts")?;
    for x in &f.plan.steps {
        let Some(p) = part_of(s, x.n) else { continue };
        let sc = levels::screen(&plan, &Target::new(View::Step, &s.short, p, x.n, false))
            .map_err(|e| e.to_string())?;
        draw(&plan, &facts, &sc, -300.0, &mut list).map_err(|e| e.to_string())?;
        let mut all = Vec::new();
        texts(
            &list.decode(Layer::Nodes).map_err(|e| e.to_string())?,
            &mut all,
        );
        for h in x.helpers.iter().take(4) {
            let head: String = h.desc.chars().take(20).collect();
            assert!(
                all.iter().any(|t| t.starts_with(&head)),
                "step {}: helper {} not shown",
                x.n,
                h.desc
            );
        }
        for fl in x.files.iter().take(14) {
            let head: String = fl.short.chars().take(12).collect();
            assert!(
                all.iter().any(|t| t.starts_with(&head)),
                "step {}: file {} not shown",
                x.n,
                fl.short
            );
        }
    }
    Ok(())
}

#[test]
fn every_box_leads_where_its_path_says() -> Result<(), String> {
    let (plan, facts) = load()?;
    for t in places(&plan).iter().filter(|t| !t.whole) {
        let sc = levels::screen(&plan, t).map_err(|e| e.to_string())?;
        for b in &sc.blocks {
            let Some(to) = &b.target else { continue };
            let path = path_of(&plan, &facts, to);
            let back = target_of(&plan, &facts, &path).map_err(|e| format!("{path:?}: {e}"))?;
            let again = levels::screen(&plan, &back).map_err(|e| e.to_string())?;
            let want = levels::screen(&plan, to).map_err(|e| e.to_string())?;
            assert_eq!(again.at, want.at, "{path:?}");
        }
    }
    assert!(target_of(&plan, &facts, &["no such session".to_owned()]).is_err());
    Ok(())
}

#[test]
fn the_form_drawn_is_the_form_measured() -> Result<(), String> {
    let (plan, facts) = load()?;
    let g = levels::screen(&plan, &Target::new(View::Group, "", 0, 0, false))
        .map_err(|e| e.to_string())?;
    let st = level_state(&plan, &facts, &g).map_err(|e| e.to_string())?;
    let data = st.data.as_ref().ok_or("no group data")?;
    let m = measure(&data_inside(data));
    // the drawing's hand-back: 6 sessions, 13 links, 3 with several parents, no cycle
    assert_eq!(
        (m.nodes, m.multi_parent, m.cycles, m.form),
        (6, 3, 0, "dag")
    );
    assert_eq!(
        data.links
            .iter()
            .filter(|l| !l.to.starts_with("outside"))
            .count(),
        13
    );
    assert_eq!(st.form, "dag");
    let s = plan.sessions.first().ok_or("no session")?;
    let sc = levels::screen(&plan, &Target::new(View::Session, &s.short, 0, 0, false))
        .map_err(|e| e.to_string())?;
    let st = level_state(&plan, &facts, &sc).map_err(|e| e.to_string())?;
    // the checks' reading of a plan (unit l2-fix-planview-content): a reworded item is a step of its own, so the work
    // never went back to a step (pv-plan.mjs planOfTranscript: 18 moves in time, none back), but its written order and
    // its order in time together hold a cycle; nine lists added steps
    assert_eq!(
        st.form, "graph",
        "session 1: written order and order in time hold a cycle"
    );
    assert_eq!(st.boxes.len(), 9);
    assert_eq!(st.steps.as_ref().map(Vec::len), Some(26));
    Ok(())
}

/// The group's data without the stubs of sessions started outside it.
fn data_inside(d: &LevelData) -> LevelData {
    LevelData {
        nodes: d.nodes.iter().filter(|n| !n.outside).cloned().collect(),
        links: d
            .links
            .iter()
            .filter(|l| !l.to.starts_with("outside"))
            .cloned()
            .collect(),
    }
}

#[test]
fn measure_names_tree_dag_and_graph() {
    let node = |k: &str| DataNode {
        key: k.to_owned(),
        parent: None,
        status: None,
        outside: false,
    };
    let l = |a: &str, b: &str| link(a.to_owned(), b.to_owned(), "x");
    let nodes = vec![node("a"), node("b"), node("c")];
    let tree = LevelData {
        nodes: nodes.clone(),
        links: vec![l("a", "b"), l("a", "c")],
    };
    let dag = LevelData {
        nodes: nodes.clone(),
        links: vec![l("a", "b"), l("a", "c"), l("b", "c")],
    };
    let graph = LevelData {
        nodes: nodes.clone(),
        links: vec![l("a", "b"), l("b", "c"), l("c", "b")],
    };
    let selfloop = LevelData {
        nodes,
        links: vec![l("a", "a")],
    };
    assert_eq!(measure(&tree).form, "tree");
    assert_eq!(measure(&dag).form, "dag");
    assert_eq!((measure(&graph).form, measure(&graph).cycles), ("graph", 1));
    assert_eq!(measure(&selfloop).form, "graph");
}

#[test]
fn a_folded_box_never_says_done_over_unfinished_steps() -> Result<(), String> {
    let (plan, facts) = load()?;
    let mut boxes = 0_usize;
    for s in &plan.sessions {
        let sc = levels::screen(&plan, &Target::new(View::Session, &s.short, 0, 0, false))
            .map_err(|e| e.to_string())?;
        let st = level_state(&plan, &facts, &sc).map_err(|e| e.to_string())?;
        let data = st.data.ok_or("no data")?;
        for b in st.boxes.iter().filter(|b| b.folded) {
            boxes = boxes.saturating_add(1);
            if matches!(b.status.as_deref(), Some("done" | "doneOnly")) {
                for k in &b.hides {
                    let n = data
                        .nodes
                        .iter()
                        .find(|n| n.key == *k)
                        .ok_or("hidden node not in the data")?;
                    assert!(
                        matches!(n.status.as_deref(), Some("done" | "doneOnly")),
                        "{} says done over {k}",
                        b.key
                    );
                }
            }
        }
    }
    assert!(boxes > 10);
    Ok(())
}

#[test]
fn times_read_as_the_drawing_writes_them() {
    // 1795517067953 ms is 24 Nov 2026, 10:44 UTC; the drawing was read at UTC+5 (offset -300)
    assert_eq!(hm(1_795_517_067_953.0, -300.0), "15:44");
    assert_eq!(dm(1_795_517_067_953.0, -300.0), "24 Nov");
    assert_eq!(dm(0.0, 0.0), "1 Jan");
    assert_eq!(dur(24.0 * 60_000.0), "24 min");
    assert_eq!(dur(226.0 * 60_000.0), "3 h 46 min");
    assert_eq!(tokens_words(8_700_000.0), "8.7 M");
}
