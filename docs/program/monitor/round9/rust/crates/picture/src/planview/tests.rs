//! The plan view against the approved drawing (FM-01): `oracle/expected.json` is what `poc.html`'s own script drew
//! for 106 places on its `data.json` (`oracle/gen.mjs`), and `oracle/input.json` is that data with only the fields
//! the layout reads. Numbers agree to 1e-9 (relative above 1), words exactly. Then the two rules of folding, on every
//! screen of the fixture and on a planted lie.

use super::data::{Plan, StepState};
use super::screen::{
    Anchor, Block, BlockKind, Geom, Head, Ink, ListEnd, Mark, Pen, Screen, Seg, Summary, WireKind,
};
use super::shape::{self, name};
use super::{PlanError, Target, View, screen};
use serde_json::Value;
use std::path::Path;

fn read(name: &str) -> Result<String, String> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("planview")
        .join("oracle")
        .join(name);
    std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))
}

fn fixture() -> Result<Plan, String> {
    serde_json::from_str(&read("input.json")?).map_err(|e| format!("input.json: {e}"))
}

fn expected() -> Result<Vec<Value>, String> {
    let v: Value =
        serde_json::from_str(&read("expected.json")?).map_err(|e| format!("expected.json: {e}"))?;
    v.get("screens")
        .and_then(Value::as_array)
        .cloned()
        .ok_or_else(|| "expected.json has no screens".to_owned())
}

fn view_of(s: &str) -> Option<View> {
    match s {
        "group" => Some(View::Group),
        "session" => Some(View::Session),
        "part" => Some(View::Part),
        "step" => Some(View::Step),
        _ => None,
    }
}

fn n32(v: &Value, key: &str) -> u32 {
    v.get(key)
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0)
}

fn target_of(v: &Value) -> Option<Target> {
    let view = view_of(v.get("view")?.as_str()?)?;
    let s = v.get("s").and_then(Value::as_str).unwrap_or("");
    let whole = v.get("whole").and_then(Value::as_bool).unwrap_or(false);
    Some(Target::new(view, s, n32(v, "part"), n32(v, "step"), whole))
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(1.0)
}

fn num_list(v: &[Value]) -> Vec<f64> {
    v.iter().filter_map(Value::as_f64).collect()
}

fn ink(i: Ink) -> &'static str {
    match i {
        Ink::Dark => "#3d4a5c",
        Ink::Rail => "#c3cad3",
        Ink::Grey => "#6f7d8f",
    }
}

fn head(h: Head) -> &'static str {
    match h {
        Head::None => "",
        Head::Dark => "ah",
        Head::Grey => "ahq",
    }
}

fn pen_diff(p: &Pen, e: &Value) -> Option<String> {
    let dash = p.dash.map_or_else(String::new, |[a, b]| format!("{a} {b}"));
    let got = (ink(p.ink), p.width, dash.as_str(), head(p.head));
    let want = (
        e.get("stroke").and_then(Value::as_str).unwrap_or(""),
        e.get("width").and_then(Value::as_f64).unwrap_or(f64::NAN),
        e.get("dash").and_then(Value::as_str).unwrap_or(""),
        e.get("head").and_then(Value::as_str).unwrap_or(""),
    );
    (got.0 != want.0 || !close(got.1, want.1) || got.2 != want.2 || got.3 != want.3)
        .then(|| format!("pen {got:?} != {want:?}"))
}

fn segs(path: &[Seg]) -> Vec<(char, Vec<f64>)> {
    path.iter()
        .map(|s| match *s {
            Seg::Move(x, y) => ('M', vec![x, y]),
            Seg::RightBy(d) => ('h', vec![d]),
            Seg::VertTo(y) => ('V', vec![y]),
            Seg::HorizTo(x) => ('H', vec![x]),
            Seg::Cubic(c) => ('C', c.to_vec()),
        })
        .collect()
}

fn nums_close(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| close(*x, *y))
}

fn geom_diff(g: &Geom, e: &Value) -> Option<String> {
    match g {
        Geom::Line(xy) => {
            let want = num_list(e.get("line")?.as_array()?);
            (!nums_close(xy, &want)).then(|| format!("line {xy:?} != {want:?}"))
        }
        Geom::Path(p) => {
            let got = segs(p);
            let want: Vec<(char, Vec<f64>)> = e
                .get("path")?
                .as_array()?
                .iter()
                .filter_map(|s| {
                    let a = s.as_array()?;
                    let c = a.first()?.as_str()?.chars().next()?;
                    Some((c, num_list(a.get(1..)?)))
                })
                .collect();
            let same = got.len() == want.len()
                && got
                    .iter()
                    .zip(&want)
                    .all(|(g, w)| g.0 == w.0 && nums_close(&g.1, &w.1));
            (!same).then(|| format!("path {got:?} != {want:?}"))
        }
    }
}

fn mark_class(m: Mark) -> &'static str {
    match m {
        Mark::Done => "done",
        Mark::DoneOnly => "doneOnly",
        Mark::Now => "now",
        Mark::Open => "open",
        Mark::Dropped => "dropped",
        Mark::Pending => "pending",
    }
}

fn summary_class(s: Summary) -> &'static str {
    match s {
        Summary::Now => "now",
        Summary::Open => "open",
        Summary::Done => "done",
        Summary::DoneOnly => "doneOnly",
        Summary::Pending => "pending",
        Summary::Dropped => "dropped",
        Summary::Mixed => "mixed",
    }
}

fn sel(b: &Block) -> &'static str {
    if b.selected { " sel" } else { "" }
}

/// The class the drawing gives each box.
fn class(b: &Block) -> String {
    match &b.kind {
        BlockKind::Session { live, .. } => format!("bx {}", if *live { "now" } else { "quiet" }),
        BlockKind::Part { summary, .. } => format!("bx {}", summary_class(*summary)),
        BlockKind::Step { mark, .. } => format!("bx {}", mark_class(*mark)),
        BlockKind::StepRow { mark, .. } => format!("bx sbx {}{}", mark_class(*mark), sel(b)),
        BlockKind::ListWritten { .. } | BlockKind::ListEnded(_) => "pill".to_owned(),
        BlockKind::Outside { .. } | BlockKind::CarriedIn { .. } => "ext".to_owned(),
        BlockKind::StepShape { .. } => "xl".to_owned(),
        BlockKind::SessionRow { live, .. } => {
            format!("sb{}{}", if *live { " now" } else { "" }, sel(b))
        }
        BlockKind::PartRow { summary, .. } => format!("pn {}{}", summary_class(*summary), sel(b)),
    }
}

fn opt_close(a: Option<f64>, e: Option<&Value>) -> bool {
    match (a, e.and_then(Value::as_f64)) {
        (Some(x), Some(y)) => close(x, y),
        (None, None) => true,
        _ => false,
    }
}

fn u32s(v: Option<&Value>) -> Vec<u32> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_u64)
                .filter_map(|n| u32::try_from(n).ok())
                .collect()
        })
        .unwrap_or_default()
}

fn step_text(plan: &Plan, sh: &str, n: u32) -> String {
    plan.sessions
        .iter()
        .find(|s| s.short == sh)
        .and_then(|s| shape::step(s, n).ok())
        .map_or_else(|| format!("<no step {n}>"), |p| p.text.clone())
}

fn session_box_diff(plan: &Plan, b: &BlockKind, e: &Value) -> Option<String> {
    let BlockKind::Session {
        index,
        live,
        strip,
        finished_last,
        current,
        next,
        more_next,
        left_behind,
    } = b
    else {
        return None;
    };
    let s = plan.sessions.get(usize::try_from(*index).ok()?)?;
    let marks: Vec<Vec<&str>> = strip
        .iter()
        .map(|p| p.iter().map(|m| mark_class(*m)).collect())
        .collect();
    let wstrip: Vec<Vec<&str>> = e
        .get("strip")?
        .as_array()?
        .iter()
        .map(|p| {
            p.as_array()
                .map(|a| a.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default()
        })
        .collect();
    let words = |n: Option<u32>, nil: &str| {
        n.map_or_else(|| nil.to_owned(), |n| step_text(plan, &s.short, n))
    };
    let nx = words(*next, "nothing left on the list");
    let picks = vec![
        (
            "Finished last".to_owned(),
            words(*finished_last, "nothing ticked done"),
        ),
        (
            (if *live { "Now" } else { "Stopped on" }).to_owned(),
            words(*current, "no step in progress"),
        ),
        (
            (if *live { "Next" } else { "Not reached" }).to_owned(),
            if *more_next > 0 {
                format!("{nx} and {more_next} more")
            } else {
                nx
            },
        ),
    ];
    let wpicks: Vec<(String, String)> = e
        .get("picks")?
        .as_array()?
        .iter()
        .filter_map(|p| {
            let a = p.as_array()?;
            Some((
                a.first()?.as_str()?.to_owned(),
                a.get(1)?.as_str()?.to_owned(),
            ))
        })
        .collect();
    let lb = e.get("leftBehind").and_then(Value::as_bool);
    (marks != wstrip || picks != wpicks || Some(*left_behind) != lb).then(|| {
        format!("session box {marks:?} {picks:?} {left_behind} != {wstrip:?} {wpicks:?} {lb:?}")
    })
}

/// The words and step numbers a box shows, as the drawing wrote them.
fn content(plan: &Plan, sh: &str, b: &Block, e: &Value) -> Option<String> {
    let text = e.get("text").and_then(Value::as_str).unwrap_or("");
    let want_text = |got: String| (got != text).then(|| format!("text {got:?} != {text:?}"));
    match &b.kind {
        BlockKind::Session { .. } => session_box_diff(plan, &b.kind, e),
        BlockKind::Part {
            own,
            ghosts,
            kept_done,
            ..
        } => {
            let want = (
                u32s(e.get("own")),
                u32s(e.get("ghosts")),
                u32s(e.get("keptDone")),
            );
            let got = (own.clone(), ghosts.clone(), kept_done.clone());
            (got != want).then(|| format!("part box {got:?} != {want:?}"))
        }
        BlockKind::PartRow { cells, .. } => {
            let got: Vec<(u32, bool, bool)> =
                cells.iter().map(|c| (c.step, c.marked, c.ghost)).collect();
            let want: Vec<(u32, bool, bool)> = e
                .get("cells")?
                .as_array()?
                .iter()
                .map(|c| {
                    (
                        n32(c, "step"),
                        c.get("marked").and_then(Value::as_bool).unwrap_or(false),
                        c.get("ghost").and_then(Value::as_bool).unwrap_or(false),
                    )
                })
                .collect();
            (got != want).then(|| format!("cells {got:?} != {want:?}"))
        }
        BlockKind::Outside { titles, .. } => {
            want_text(format!("Started, outside this group{}", titles.concat()))
        }
        BlockKind::CarriedIn { steps } => {
            let s = plan.sessions.iter().find(|s| s.short == sh)?;
            let lines: Vec<String> = steps
                .iter()
                .map(|&n| {
                    let from = shape::part_of(s, n).map_or_else(String::new, |k| k.to_string());
                    format!("step {n}, {} (from part {from})", step_text(plan, sh, n))
                })
                .collect();
            want_text(format!(
                "Also on this list, carried in unfinished{}",
                lines.concat()
            ))
        }
        BlockKind::ListWritten { part, .. } => want_text(if *part > 1 {
            format!("List writtenafter part {}", part.saturating_sub(1))
        } else {
            "List written".to_owned()
        }),
        BlockKind::ListEnded(end) => want_text(match end {
            ListEnd::Rewritten { part, .. } => format!("List rewrittenpart {part}"),
            ListEnd::Still => "Still the listnow".to_owned(),
            ListEnd::Quiet { .. } => "Session went quiet".to_owned(),
        }),
        BlockKind::Step { .. }
        | BlockKind::StepRow { .. }
        | BlockKind::StepShape { .. }
        | BlockKind::SessionRow { .. } => None,
    }
}

fn anchor(a: Anchor) -> &'static str {
    match a {
        Anchor::Start => "start",
        Anchor::Middle => "middle",
        Anchor::End => "end",
    }
}

fn arr(e: &Value, key: &str) -> Vec<Value> {
    e.get(key)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn frame_diff(got: &Screen, e: &Value, d: &mut Vec<String>) {
    let crumbs = arr(e, "crumbs");
    if crumbs.len() != got.crumbs.len() {
        d.push(format!("{} crumbs != {}", got.crumbs.len(), crumbs.len()));
    }
    let last = got.crumbs.len().saturating_sub(1);
    for (k, (c, w)) in got.crumbs.iter().zip(&crumbs).enumerate() {
        let label = w.get("label").and_then(Value::as_str).unwrap_or("");
        let t = w.get("target").and_then(target_of);
        if c.label != label
            || (k < last && Some(&c.target) != t.as_ref())
            || (k == last && t.is_some())
        {
            d.push(format!(
                "crumb {k}: {:?} {:?} != {label:?} {t:?}",
                c.label, c.target
            ));
        }
    }
    let up = e.get("up").and_then(target_of);
    if got.up != up {
        d.push(format!("up {:?} != {up:?}", got.up));
    }
    let zoom: Vec<Option<Target>> = arr(e, "zoom").iter().map(target_of).collect();
    if zoom != got.zoom.iter().cloned().map(Some).collect::<Vec<_>>() {
        d.push(format!("zoom {:?} != {zoom:?}", got.zoom));
    }
}

fn lines_diff(got: &Screen, e: &Value, d: &mut Vec<String>) {
    let lines = arr(e, "lines");
    if lines.len() != got.wires.len() {
        d.push(format!("{} lines != {}", got.wires.len(), lines.len()));
    }
    for (k, (w, l)) in got.wires.iter().zip(&lines).enumerate() {
        if let Some(x) = geom_diff(&w.geom, l).or_else(|| pen_diff(&w.pen, l)) {
            d.push(format!("line {k} ({:?}): {x}", w.kind));
        }
    }
    let labels = arr(e, "labels");
    if labels.len() != got.labels.len() {
        d.push(format!("{} labels != {}", got.labels.len(), labels.len()));
    }
    for (k, (g, l)) in got.labels.iter().zip(&labels).enumerate() {
        let same = opt_close(Some(g.x), l.get("x"))
            && opt_close(Some(g.y), l.get("y"))
            && opt_close(Some(g.size), l.get("size"))
            && l.get("anchor").and_then(Value::as_str) == Some(anchor(g.anchor))
            && l.get("text").and_then(Value::as_str) == Some(g.text.as_str());
        if !same {
            d.push(format!("label {k}: {g:?} != {l}"));
        }
    }
}

fn blocks_diff(plan: &Plan, got: &Screen, e: &Value, d: &mut Vec<String>) {
    let sh = got.at.session.clone().unwrap_or_default();
    let blocks = arr(e, "blocks");
    if blocks.len() != got.blocks.len() {
        d.push(format!("{} boxes != {}", got.blocks.len(), blocks.len()));
    }
    for (k, (b, w)) in got.blocks.iter().zip(&blocks).enumerate() {
        let cls = w.get("cls").and_then(Value::as_str).unwrap_or("");
        if class(b) != cls {
            d.push(format!("box {k}: class {:?} != {cls:?}", class(b)));
        }
        let t = w.get("target").and_then(target_of);
        if !matches!(b.kind, BlockKind::PartRow { .. }) && b.target != t {
            d.push(format!("box {k}: target {:?} != {t:?}", b.target));
        }
        let r = b.rect;
        if !(opt_close(Some(r.x), w.get("x"))
            && opt_close(Some(r.y), w.get("y"))
            && opt_close(r.w, w.get("w"))
            && opt_close(r.h, w.get("h")))
        {
            d.push(format!(
                "box {k} ({cls}): {r:?} != {} {} {} {}",
                w["x"], w["y"], w["w"], w["h"]
            ));
        }
        if let Some(x) = content(plan, &sh, b, w) {
            d.push(format!("box {k} ({cls}): {x}"));
        }
    }
}

/// Every difference between one Rust screen and what the drawing drew for the same place.
fn diff(plan: &Plan, got: &Screen, e: &Value) -> Vec<String> {
    let mut d = Vec::new();
    frame_diff(got, e, &mut d);
    lines_diff(got, e, &mut d);
    blocks_diff(plan, got, e, &mut d);
    d
}

fn all_screens(plan: &Plan) -> Result<Vec<(Value, Screen)>, String> {
    expected()?
        .into_iter()
        .map(|e| {
            let at = e
                .get("query")
                .and_then(target_of)
                .ok_or("a screen without a query")?;
            let got = screen(plan, &at).map_err(|x| format!("{at:?}: {x}"))?;
            Ok((e, got))
        })
        .collect()
}

#[test]
fn every_screen_should_equal_what_the_approved_drawing_drew() -> Result<(), String> {
    let plan = fixture()?;
    let screens = all_screens(&plan)?;
    let mut bad = Vec::new();
    for (e, got) in &screens {
        for x in diff(&plan, got, e) {
            bad.push(format!("{}: {x}", e["query"]));
        }
    }
    let views: Vec<(View, bool)> = screens
        .iter()
        .map(|(_, s)| (s.at.view, s.at.whole))
        .collect();
    let five = [
        (View::Group, false),
        (View::Session, false),
        (View::Part, false),
        (View::Step, false),
        (View::Group, true),
    ];
    if let Some(missing) = five.iter().find(|v| !views.contains(v)) {
        bad.push(format!("no screen of {missing:?} in the oracle"));
    }
    if bad.is_empty() {
        Ok(())
    } else {
        let n = bad.len();
        let first: Vec<String> = bad.into_iter().take(25).collect();
        Err(format!(
            "{n} differences over {} screens; the first:\n{}",
            screens.len(),
            first.join("\n")
        ))
    }
}

fn place(plan: &Plan, at: &Target) -> Result<Screen, String> {
    screen(plan, at).map_err(|e| format!("{at:?}: {e}"))
}

fn carries(sc: &Screen, a: i64, b: i64) -> bool {
    sc.wires.iter().any(|w| w.links.contains(&(a, b)))
}

fn group_hides(plan: &Plan) -> Result<Vec<String>, String> {
    let mut bad = Vec::new();
    let group = place(plan, &Target::new(View::Group, "", 0, 0, false))?;
    for l in &plan.structure.links {
        if !carries(
            &group,
            shape::place_id(plan, &l.from),
            shape::place_id(plan, &l.to),
        ) {
            bad.push(format!("group: link {} to {} not drawn", l.from, l.to));
        }
    }
    for (i, s) in (0_u32..).zip(plan.sessions.iter()) {
        let leaves = plan.structure.leaving.iter().any(|l| l.from == s.short);
        let bx = group
            .blocks
            .iter()
            .find(|b| matches!(b.kind, BlockKind::Session { index, .. } if index == i));
        let inside =
            |x: f64| bx.is_some_and(|b| x > b.rect.x && x < b.rect.x + b.rect.w.unwrap_or(0.0));
        let stub = group.wires.iter().any(|w| {
            w.kind == WireKind::Leaving && matches!(w.geom, Geom::Line([x, ..]) if inside(x))
        });
        if leaves != stub {
            bad.push(format!(
                "group: {} starts sessions outside the group: {leaves}; stub drawn: {stub}",
                s.short
            ));
        }
    }
    Ok(bad)
}

/// Every link of the level whose end lies inside a folded box is drawn: to the other box, or as a stub at its edge.
#[test]
fn a_folded_box_should_never_hide_a_link_that_leaves_it() -> Result<(), String> {
    let plan = fixture()?;
    let mut bad = group_hides(&plan)?;
    for s in &plan.sessions {
        let ses = place(&plan, &Target::new(View::Session, &s.short, 0, 0, false))?;
        for e in &s.shape.edges {
            let (Some(pa), Some(pb)) = (shape::part_of(s, e.a), shape::part_of(s, e.b)) else {
                continue;
            };
            if pa != pb && !carries(&ses, i64::from(pa), i64::from(pb)) {
                bad.push(format!(
                    "session {}: steps {} to {} cross parts {pa} to {pb}, no line",
                    s.short, e.a, e.b
                ));
            }
        }
        for p in &s.shape.parts {
            let Some(&first) = p.steps.first() else {
                continue;
            };
            let pv = place(&plan, &Target::new(View::Part, &s.short, p.n, 0, false))?;
            let sv = place(&plan, &Target::new(View::Step, &s.short, p.n, first, false))?;
            for e in s
                .shape
                .edges
                .iter()
                .filter(|e| p.steps.contains(&e.a) || p.steps.contains(&e.b))
            {
                let (a, b) = (i64::from(e.a), i64::from(e.b));
                if !carries(&pv, a, b) {
                    bad.push(format!(
                        "part {} of {}: link {a} to {b} not drawn",
                        p.n, s.short
                    ));
                }
                if !carries(&sv, a, b) {
                    bad.push(format!(
                        "step level, part {} of {}: link {a} to {b} not drawn",
                        p.n, s.short
                    ));
                }
            }
        }
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join("\n"))
    }
}

fn done_without_undone(plan: &Plan, sc: &Screen) -> Vec<String> {
    let mut bad = Vec::new();
    for b in &sc.blocks {
        let (part, said) = match &b.kind {
            BlockKind::Part { part, summary, .. } | BlockKind::PartRow { part, summary, .. } => {
                (*part, *summary)
            }
            _ => continue,
        };
        if !matches!(said, Summary::Done | Summary::DoneOnly) {
            continue;
        }
        let sh = b
            .target
            .as_ref()
            .and_then(|t| t.session.as_deref())
            .unwrap_or("");
        let Some(s) = plan.sessions.iter().find(|s| s.short == sh) else {
            bad.push(format!("part {part}: its box leads to no session"));
            continue;
        };
        let Ok(p) = shape::part(s, part) else {
            continue;
        };
        for &n in &p.steps {
            if let Ok(x) = shape::step(s, n)
                && !matches!(x.state, StepState::Done | StepState::DoneOnly)
            {
                bad.push(format!(
                    "{sh}: part {part} says {said:?}, step {n} is {:?}",
                    x.state
                ));
            }
        }
    }
    bad
}

#[test]
fn a_folded_box_should_never_say_done_while_a_step_is_not_done() -> Result<(), String> {
    let plan = fixture()?;
    let mut bad = Vec::new();
    for s in &plan.sessions {
        for whole in [false, true] {
            bad.extend(done_without_undone(
                &plan,
                &place(&plan, &Target::new(View::Session, &s.short, 0, 0, whole))?,
            ));
        }
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join("\n"))
    }
}

#[test]
fn a_done_part_with_one_step_reopened_should_not_say_done() -> Result<(), String> {
    let mut plan = fixture()?;
    let found = plan.sessions.iter().enumerate().find_map(|(i, s)| {
        s.shape
            .parts
            .iter()
            .find(|p| shape::summary(s, p).ok() == Some(Summary::Done))
            .and_then(|p| Some((i, p.n, *p.steps.last()?)))
    });
    let (si, part, n) = found.ok_or("the fixture has no done part")?;
    let s = plan.sessions.get_mut(si).ok_or("no session")?;
    let st = usize::try_from(n)
        .ok()
        .and_then(|n| n.checked_sub(1))
        .and_then(|i| s.plan.steps.get_mut(i))
        .ok_or("no step")?;
    st.state = StepState::Open;
    let s = plan.sessions.get(si).ok_or("no session")?;
    let said = shape::summary(s, shape::part(s, part).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    if said == Summary::Open {
        Ok(())
    } else {
        Err(format!("part {part} with step {n} reopened says {said:?}"))
    }
}

#[test]
fn a_place_not_in_the_data_should_be_an_error_not_a_panic() -> Result<(), String> {
    let plan = fixture()?;
    let sh = plan
        .sessions
        .first()
        .map(|s| s.short.clone())
        .ok_or("no session")?;
    let got = screen(&plan, &Target::new(View::Part, &sh, 99, 0, false));
    if matches!(got, Err(PlanError::Missing("part", _))) {
        Ok(())
    } else {
        Err(format!("{got:?}"))
    }
}

#[test]
fn name_should_drop_the_kind_and_raise_the_first_letter() {
    assert_eq!(
        name("design: plan view, second drawing"),
        "Plan view, second drawing"
    );
}
