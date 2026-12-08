//! The files view draws every file a session read or wrote, by its path, whatever project it lies in (tt2-0002,
//! r58-1011): the paths come from the session's own `read` and `wrote` lists in the data, not from the parts index of
//! one repository and not from a frozen table. A file used before the day's start is still drawn (the view covers the
//! session's run and its title says so); a repository file no part names is drawn as a file of its folder. The day has
//! no parts, no hooks and no hook logs.

use picture::layout::draw::{Decoded, Element, Layer};
use picture::layout::input::{Config, Day, FileFacts, Level, Memory, SessionState, State};
use picture::layout::text::ApproxMeasure;
use picture::layout::{Ctx, Picture, layout_picture};
use serde_json::{Value, json};
use truth::{Known, Rule, Starter, Status, Why};

type Res = Result<(), String>;

const A: &str = "a1a1a1a1";

fn day_with(read: &Value, wrote: &Value) -> Result<Day, String> {
    let a = json!({ "id": A, "tag": "A", "name": "documentation", "start": 50.0, "end": null,
                    "segs": [[50.0, 700.0]], "helpers": [], "waits": [], "read": read, "wrote": wrote });
    let names: Vec<String> = (0..7).map(|d| format!("Day {d}")).collect();
    serde_json::from_value(json!({
        "wkDay": 1440.0, "dayNames": names, "sessions": [a], "parts": {}, "away": [],
    }))
    .map_err(|e| format!("the day does not load: {e}"))
}

fn picture(day: &Day) -> Result<Picture, String> {
    let st = State {
        clock: "11:40".into(),
        day: "Day 0".into(),
        sessions: vec![SessionState {
            id: A.into(),
            tag: "A".into(),
            state: "working".into(),
            status: Known::worked_out(Status::Working, Rule::InATurn),
            starter: Known::<Starter>::not_known(Why::NoStarterRecord),
            ..SessionState::default()
        }],
        ..State::default()
    };
    let cfg = Config {
        now: 700.0,
        level: Level::Files,
        open: "A".into(),
        ..Config::default()
    };
    let files = FileFacts::default();
    let ctx = Ctx {
        day,
        state: &st,
        cfg: &cfg,
        files: &files,
        measure: &ApproxMeasure,
    };
    let p = layout_picture(&ctx, &mut Memory::default()).map_err(|e| format!("{e:?}"))?;
    if p.missing {
        return Err("the picture is missing".into());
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

/// Every keyed node: its key, its tip and the texts inside it.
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
                attr(e, "tip").unwrap_or_default().to_string(),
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

fn title(n: &[(String, String, Vec<String>)]) -> String {
    n.iter()
        .find(|x| x.0 == "lab:files")
        .map(|x| x.2.join(" "))
        .unwrap_or_default()
}

#[test]
fn a_session_of_another_project_has_its_files_drawn_by_path_with_read_and_write_marks() -> Res {
    let day = day_with(
        &json!([{ "path": "C:\\proj\\docs\\a.md", "start": 605.0, "end": 605.0, "n": 1, "tool": "Read" }]),
        &json!([{ "path": "C:\\proj\\out\\plan.md", "start": 610.0, "end": 612.0, "n": 2, "tool": "Write" }]),
    )?;
    let n = nodes(&picture(&day)?)?;
    let files: Vec<&(String, String, Vec<String>)> =
        n.iter().filter(|x| x.0.starts_with("p:")).collect();
    assert_eq!(
        files.len(),
        2,
        "two file slots: {:?}",
        n.iter().map(|x| &x.0).collect::<Vec<_>>()
    );
    let plan = files
        .iter()
        .find(|x| x.0 == "p:path:C:/proj/out/plan.md")
        .ok_or("plan.md is not drawn by its path")?;
    assert!(
        plan.2.iter().any(|t| t == "plan.md"),
        "named by its file name: {:?}",
        plan.2
    );
    assert!(
        plan.2.iter().any(|t| t == "writes"),
        "marked as written: {:?}",
        plan.2
    );
    assert!(
        plan.1.contains("C:\\proj\\out\\plan.md"),
        "the tip names the path: {}",
        plan.1
    );
    assert!(
        plan.1.contains("recorded"),
        "the tip says how it is known: {}",
        plan.1
    );
    let a = files
        .iter()
        .find(|x| x.0 == "p:path:C:/proj/docs/a.md")
        .ok_or("a.md is not drawn by its path")?;
    assert!(
        a.2.iter().any(|t| t == "reads"),
        "marked as read: {:?}",
        a.2
    );
    assert!(
        n.iter().any(|x| x.0 == "fold:out"),
        "the folder `out` is drawn"
    );
    let t = title(&n);
    assert!(!t.contains("has used no file"), "title: {t}");
    Ok(())
}

#[test]
fn files_used_before_the_days_start_are_drawn_and_the_title_names_the_time() -> Res {
    let day = day_with(
        &json!([]),
        &json!([{ "path": "C:\\proj\\out\\plan.md", "start": 60.0, "end": 62.0, "n": 2, "tool": "Edit" }]),
    )?;
    let n = nodes(&picture(&day)?)?;
    assert!(n.iter().any(|x| x.0 == "p:path:C:/proj/out/plan.md"));
    let t = title(&n);
    assert!(
        t.contains("in its run"),
        "the title names the time it covers: {t}"
    );
    Ok(())
}

#[test]
fn a_repository_file_no_part_names_is_drawn_as_a_file_of_its_folder() -> Res {
    let day = day_with(
        &json!([{ "path": "docs/program/NEW-DOC.md", "start": 605.0, "end": 605.0, "n": 1, "tool": "Read" }]),
        &json!([]),
    )?;
    let n = nodes(&picture(&day)?)?;
    assert!(n.iter().any(|x| x.0 == "p:path:docs/program/NEW-DOC.md"));
    assert!(
        n.iter().any(|x| x.0 == "fold:program"),
        "{:?}",
        n.iter().map(|x| &x.0).collect::<Vec<_>>()
    );
    Ok(())
}

#[test]
fn a_session_with_no_file_says_so_for_its_run() -> Res {
    let day = day_with(&json!([]), &json!([]))?;
    let t = title(&nodes(&picture(&day)?)?);
    assert!(
        t.contains("no file") && t.contains("in its run"),
        "title: {t}"
    );
    Ok(())
}
