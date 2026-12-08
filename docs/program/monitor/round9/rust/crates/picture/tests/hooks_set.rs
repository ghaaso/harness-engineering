//! ts-F3 (his finding tt2-0001, the hooks row): the hooks drawn with a session are the ones its own project's settings,
//! its local settings and the user's settings set up, and the ones its transcript records firing; never a fixed list.
//! The day's parts here hold another repository's ten hooks, as the live data did: none of them may be drawn for a
//! session whose own hooks the data names.

use picture::layout::draw::{Element, Layer};
use picture::layout::hits::BoxKind;
use picture::layout::input::{Config, Day, FileFacts, Level, Memory, SessionState, State};
use picture::layout::text::ApproxMeasure;
use picture::layout::{Ctx, Picture, layout_picture};
use serde_json::{Value, json};

type Res<T> = Result<T, String>;

/// The ten hooks of another repository, as its parts list names them.
fn other_repository_parts() -> Value {
    let mut parts = serde_json::Map::new();
    for (id, name) in [
        ("hook:library-start", "Start hook"),
        ("hook:tier-hook", "Tier hook"),
        ("hook:plan-gate", "Plan gate"),
        ("hook:record-guard", "Record guard"),
        ("hook:window-ceiling", "Window ceiling"),
        ("hook:count-gate", "Count gate"),
        ("hook:fanout-gate", "Fan-out gate"),
        ("hook:owner-report", "Owner report"),
        ("hook:journal-watch", "Journal watch"),
        ("hook:creep-gate", "Creep gate"),
    ] {
        parts.insert(
            id.to_string(),
            json!({"name": name, "group": "Hooks", "file": format!(".claude/hooks/{}.mjs", id.strip_prefix("hook:").unwrap_or(id)), "dummy": false}),
        );
    }
    Value::Object(parts)
}

/// One session of a project, `hooks` as the reader sends it.
fn session(id: &str, tag: &str, hooks: &Value) -> Value {
    json!({"id": id, "tag": tag, "name": tag, "start": 10.0, "end": null, "segs": [[10.0, 50.0]],
           "helpers": [], "waits": [], "hooks": hooks})
}

/// The picture of the hooks view (level 1) at minute 60 for `sessions`.
fn hooks_view(sessions: &[Value]) -> Res<Picture> {
    let day: Day = serde_json::from_value(json!({
        "wkDay": 1440.0, "dayNames": ["Mon"], "sessions": sessions,
        "parts": other_repository_parts(), "away": []
    }))
    .map_err(|e| e.to_string())?;
    let state = State {
        sessions: day
            .sessions
            .iter()
            .map(|s| SessionState {
                id: s.id.clone(),
                tag: s.tag.clone(),
                state: "working".into(),
                ..SessionState::default()
            })
            .collect(),
        ..State::default()
    };
    let cfg = Config {
        now: 60.0,
        level: Level::Hooks,
        ..Config::default()
    };
    let files = FileFacts::default();
    let ctx = Ctx {
        day: &day,
        state: &state,
        cfg: &cfg,
        files: &files,
        measure: &ApproxMeasure,
    };
    layout_picture(&ctx, &mut Memory::default()).map_err(|e| e.to_string())
}

fn texts_of(e: &Element, out: &mut Vec<String>) {
    if let Some(t) = &e.text {
        out.push(t.clone());
    }
    for c in &e.children {
        texts_of(c, out);
    }
}

/// Every text the picture draws.
fn texts(p: &Picture) -> Res<Vec<String>> {
    let mut out = Vec::new();
    for e in p.list.decode(Layer::Nodes).map_err(|e| e.to_string())? {
        texts_of(&e, &mut out);
    }
    Ok(out)
}

/// The hooks drawn, by id, in the order drawn.
fn hooks_drawn(p: &Picture) -> Vec<String> {
    p.boxes
        .iter()
        .filter(|b| b.kind == BoxKind::Hook)
        .map(|b| b.id.clone())
        .collect()
}

fn set(part: &str, name: &str, event: &str, source: &str, command: &str) -> Value {
    json!({"part": part, "name": name, "event": event, "matcher": "", "command": command, "source": source,
           "file": format!("/home/sam/shop/.claude/{}", if source == "user" { "../../.claude/settings.json" } else { "settings.json" })})
}

fn hooks(set: &[Value], fired: &[Value]) -> Value {
    json!({"project": "/home/sam/shop", "set": set, "fired": fired, "read": [
        {"file": "/home/sam/.claude/settings.json", "source": "user", "found": true},
        {"file": "/home/sam/shop/.claude/settings.json", "source": "project", "found": false},
        {"file": "/home/sam/shop/.claude/settings.local.json", "source": "local", "found": false}
    ]})
}

#[test]
fn a_project_with_no_hooks_draws_no_boxes_and_says_so_in_plain_words() -> Res<()> {
    let p = hooks_view(&[session("aaaa1111", "A1", &hooks(&[], &[]))])?;
    assert_eq!(hooks_drawn(&p), Vec::<String>::new(), "no hook is drawn");
    assert!(p.anchors.hook.is_empty(), "no hook anchor");
    let t = texts(&p)?;
    assert!(
        t.iter()
            .any(|x| x.contains("No hooks are set up for this project")),
        "the row says so: {t:?}"
    );
    Ok(())
}

#[test]
fn hooks_with_other_names_are_drawn_by_those_names_grouped_by_claude_codes_event() -> Res<()> {
    let h = hooks(
        &[
            set("hook:lint", "lint", "PostToolUse", "project", "lint.sh"),
            set(
                "hook:guard",
                "guard",
                "PreToolUse",
                "project",
                "node guard.js",
            ),
        ],
        &[],
    );
    let p = hooks_view(&[session("aaaa1111", "A1", &h)])?;
    assert_eq!(hooks_drawn(&p), vec!["hook:guard", "hook:lint"]);
    let t = texts(&p)?;
    for want in ["guard", "lint", "PreToolUse", "PostToolUse"] {
        assert!(t.iter().any(|x| x == want), "{want} is drawn: {t:?}");
    }
    for gone in ["when a helper starts", "writes to the record", "Tier hook"] {
        assert!(!t.iter().any(|x| x.contains(gone)), "{gone} is not drawn");
    }
    Ok(())
}

#[test]
fn a_hook_of_the_users_settings_is_drawn_under_each_project_marked_as_the_users() -> Res<()> {
    let user = set("hook:notify", "notify", "Stop", "user", "notify-send done");
    let a = hooks(std::slice::from_ref(&user), &[]);
    let mut b = hooks(&[user], &[]);
    if let Some(o) = b.as_object_mut() {
        o.insert("project".into(), json!("/home/sam/farm"));
    }
    for s in [session("aaaa1111", "A1", &a), session("bbbb2222", "B1", &b)] {
        let p = hooks_view(&[s])?;
        assert_eq!(hooks_drawn(&p), vec!["hook:notify"]);
        let t = texts(&p)?;
        assert!(
            t.iter().any(|x| x.contains("your settings")),
            "marked as the user's: {t:?}"
        );
    }
    Ok(())
}

#[test]
fn a_hook_that_fired_only_in_the_transcript_is_drawn_as_fired() -> Res<()> {
    let h = hooks(
        &[],
        &[
            json!({"part": "hook:check", "name": "check", "event": "PreToolUse", "n": 3, "first": 20.0, "last": 40.0}),
        ],
    );
    let p = hooks_view(&[session("aaaa1111", "A1", &h)])?;
    assert_eq!(hooks_drawn(&p), vec!["hook:check"]);
    let t = texts(&p)?;
    assert!(
        !t.iter().any(|x| x.contains("not fired")),
        "drawn as fired: {t:?}"
    );
    assert!(
        t.iter().any(|x| x.contains("fired 3 times")),
        "says it fired, from the transcript: {t:?}"
    );
    Ok(())
}

#[test]
fn another_repositorys_hooks_are_never_drawn_under_a_session_of_this_project() -> Res<()> {
    // two sessions: one of a project whose hooks are this repository's names, one of a project with none; the view opened
    // on the second draws none of the first's
    let theirs = hooks(
        &[set(
            "hook:tier-hook",
            "tier-hook",
            "PreToolUse",
            "project",
            "node .claude/hooks/tier-hook.mjs",
        )],
        &[],
    );
    let day_sessions = [
        session("aaaa1111", "A1", &theirs),
        session("bbbb2222", "B1", &hooks(&[], &[])),
    ];
    let both = hooks_view(&day_sessions)?;
    assert_eq!(hooks_drawn(&both), vec!["hook:tier-hook"]);
    let only_b = hooks_view(&day_sessions[1..])?;
    assert!(
        hooks_drawn(&only_b).is_empty(),
        "{:?}",
        hooks_drawn(&only_b)
    );
    Ok(())
}
