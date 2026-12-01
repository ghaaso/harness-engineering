//! The layout of the picture: the port of `tool/src/draw.js` (`layoutPicture`).
//!
//! One call lays out one minute at one level of detail and returns a flat draw list (FM-15) with the places the page
//! needs (anchors, boxes, keep) and the header facts. The sections run in draw.js's order, because each reads what the
//! one before it placed and because the order of nodes, lines and boxes is part of the output:
//!
//! 1. `tree`: the sessions of the day (or the one opened), rows, columns, rails, the clock and folded stretches.
//! 2. `wall`: the hooks' rows, widths, wrapping, and which session draws a line to which hook.
//! 3. `lines`: you, the lines of the tree, the lines to the hooks, the waiting line.
//! 4. `cards`: the session cards and pills, and the actions beside an opened session.
//! 5. `wall::draw_wall`: the hooks drawn.
//! 6. `helpers` (level 2, one session) or `group` (level 2, several opened together).
//! 7. `files`, `tracks`, `labels` (level 3): the files by folder, the link lines, the title and notes.
//! 8. the header facts.
//!
//! Work units of phase B (`research-tree/build/rust-plan/l2-layout-*.json`) follow these sections; each is checked
//! against draw.js on the frozen fixture by its own oracle (`crates/picture/oracle/`).

pub mod boxes;
pub mod cards;
pub mod draw;
pub mod error;
pub mod files;
pub mod group;
pub mod helpers;
pub mod hits;
pub mod input;
pub mod js;
pub mod labels;
pub mod lines;
pub mod parts;
pub mod shapes;
pub mod text;
pub mod tracks;
pub mod tree;
pub mod wall;

use draw::{DrawList, NodeHead};
use error::LayoutError;
use hits::{Anchors, Bounds, HitBox};
use input::{Config, Day, FileFacts, Memory, State};
use text::MeasureText;

/// Everything a section reads and nothing it writes.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub day: &'a Day,
    pub state: &'a State,
    pub cfg: &'a Config,
    pub files: &'a FileFacts,
    pub measure: &'a dyn MeasureText,
}

/// What the sections write: the draw list and the places, in the order draw.js pushes them.
#[derive(Debug, Clone, Default)]
pub struct Out {
    pub list: DrawList,
    pub bb: Bounds,
    pub anchors: Anchors,
    pub boxes: Vec<HitBox>,
    /// Areas a result label must not cover: the hooks' heading and captions.
    pub keep: Vec<Bounds>,
}

/// `put(k, kind, x, y, w, h, html, act, back, tip)` without the html, which the caller writes before `list.end()`.
#[derive(Debug, Clone, Copy)]
pub struct Put<'a> {
    pub key: &'a str,
    pub kind: &'a str,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub act: &'a str,
    pub back: bool,
    pub tip: &'a str,
}

impl Out {
    /// Opens a keyed node at `r1(x), r1(y)` and grows `bb` by its box; the caller writes its elements and calls
    /// `self.list.end()`.
    pub fn begin_put(&mut self, p: &Put<'_>) {
        self.list.begin_node(&NodeHead {
            key: p.key.to_string(),
            kind: p.kind.to_string(),
            x: js::r1(p.x),
            y: js::r1(p.y),
            act: p.act.to_string(),
            back: p.back,
            tip: p.tip.to_string(),
        });
        self.bb.ext(p.x, p.y, p.x + p.w, p.y + p.h);
    }
}

/// `r.sel`: the picked file at level 3.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SelInfo {
    pub id: String,
    pub out: f64,
    pub inn: f64,
    pub lines: f64,
    pub marked: f64,
    pub folded: f64,
    pub most: f64,
}

/// The header facts draw.js returns beside the picture.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Header {
    pub clock: String,
    pub day: String,
    pub working: f64,
    pub helpers: f64,
    pub waiting_tags: Vec<String>,
    pub fail_hooks: Vec<String>,
    pub fail_tags: Vec<String>,
    /// The tags opened together, when several are.
    pub group: Option<Vec<String>>,
    /// How the sessions opened together relate.
    pub rel: String,
    /// `[tag, part]` of each failed mark.
    pub fails: Vec<(String, String)>,
    pub focus: String,
    pub focus_state: String,
    pub rails: bool,
    pub sel: Option<SelInfo>,
    /// The tags drawn as cards.
    pub tags: Vec<String>,
}

/// The layout of one minute: draw.js's return value. `missing` is draw.js's `{missing: true}` (the opened session is not
/// there at this minute); then the rest is empty.
#[derive(Debug, Clone, Default)]
pub struct Picture {
    pub list: DrawList,
    pub bb: Bounds,
    pub anchors: Anchors,
    pub boxes: Vec<HitBox>,
    pub keep: Vec<Bounds>,
    pub header: Header,
    pub missing: bool,
}

/// Which sessions draw.js's `all` holds and which of them the level opens: the opened session (`foc`), or the sessions
/// opened together (`GRP`), or neither (levels 0 and 1). Read from the day and the state, so the header does not wait
/// for the tree.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Selection {
    /// The opened tag is not there at this minute (`{missing: true}`).
    pub missing: bool,
    /// The tag and state of `foc`.
    pub focus: Option<(String, String)>,
    /// The tags of `GRP`, when two or more of the sessions asked for are there.
    pub group: Option<Vec<String>>,
}

/// The sessions of the day as draw.js lists them: started by `now` and not ended before the day began, in start order,
/// each with its state at `now` (`ended` when `st.sessions` has none).
fn sessions_of_day<'a>(ctx: &Ctx<'a>) -> Vec<(&'a input::Session, &'a str)> {
    let day0 = (ctx.cfg.now / 1440.0).floor() * 1440.0;
    let mut all: Vec<(&input::Session, &str)> = ctx
        .day
        .sessions
        .iter()
        .filter(|s| s.start <= ctx.cfg.now && s.end.is_none_or(|e| e >= day0))
        .map(|s| {
            let state = ctx
                .state
                .sessions
                .iter()
                .find(|x| x.id == s.id)
                .map_or("ended", |x| x.state.as_str());
            (s, state)
        })
        .collect();
    all.sort_by(|a, b| js::cmp_num(a.0.start, b.0.start));
    all
}

/// draw.js's choice of `GRP` and `foc` (from "several sessions opened together" to `{missing: true}`).
#[must_use]
pub fn select(ctx: &Ctx<'_>) -> Selection {
    let all = sessions_of_day(ctx);
    let level = ctx.cfg.level;
    let mut sel = Selection::default();
    if level == input::Level::Session
        && let Some(asked) = ctx.cfg.group.as_ref().filter(|g| g.len() > 1)
    {
        let tags: Vec<String> = all
            .iter()
            .filter(|(s, _)| asked.contains(&s.tag))
            .map(|(s, _)| s.tag.clone())
            .collect();
        if tags.len() >= 2 {
            sel.group = Some(tags);
        }
    }
    let opens = matches!(level, input::Level::Session | input::Level::Files);
    if opens && sel.group.is_none() {
        match all.iter().find(|(s, _)| s.tag == ctx.cfg.open) {
            Some((s, state)) => sel.focus = Some((s.tag.clone(), (*state).to_string())),
            None => sel.missing = true,
        }
    }
    sel
}

/// `uniq(a)`: the first of each value, in order.
fn uniq(items: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for v in items {
        if !out.contains(&v) {
            out.push(v);
        }
    }
    out
}

/// `layoutPicture(D, cfg, measureText)`. `mem` is `cfg.mem`, kept by the caller between frames (the hooks' wall reads
/// and grows it). The sections after the tree are wired here as their units land; until then they add nothing.
pub fn layout_picture(ctx: &Ctx<'_>, mem: &mut Memory) -> Result<Picture, LayoutError> {
    if select(ctx).missing {
        return Ok(Picture {
            missing: true,
            ..Picture::default()
        });
    }
    let mut out = Out::default();
    let mut tree = tree::lay_tree(ctx, &mut out)?;
    if tree.missing {
        return Ok(Picture {
            missing: true,
            ..Picture::default()
        });
    }
    let wall = wall::lay_wall(ctx, &mut tree, mem, &mut out)?;
    lines::draw_tree_lines(ctx, &tree, &wall, &mut out);
    lines::draw_hook_lines(ctx, &tree, &wall, &mut out);
    lines::draw_waiting(ctx, &tree, &mut out);
    cards::draw_sessions(ctx, &mut tree, &mut out);
    cards::draw_focus_ops(ctx, &tree, &mut out);
    wall::draw_wall(ctx, &wall, &mut out);
    let mut hs = tree::focus_helpers(ctx, &tree);
    if ctx.cfg.level == input::Level::Session && tree.focus.is_some() {
        let lay = helpers::lay_helpers(ctx, &tree, &wall, &mut hs);
        let parts = helpers::lay_parts(ctx, &tree, &wall, &hs, &lay);
        helpers::draw_helpers(ctx, &tree, &wall, &hs, &lay, &parts, &mut out);
    }
    let rel = group::draw_group(ctx, &tree, &wall, &mut out);
    let mut sel = None;
    if ctx.cfg.level == input::Level::Files && tree.focus.is_some() {
        let mut laid = files::lay_files(ctx, &tree, &hs);
        files::draw_files(ctx, &tree, &wall, &mut laid, &mut out);
        let drawn = tracks::draw_tracks(ctx, &laid, &mut out);
        sel = labels::draw_file_labels(ctx, &tree, &laid, drawn, &mut out);
    }
    let mut header = header(ctx, &tree);
    header.rel = rel;
    header.sel = sel;
    Ok(Picture {
        list: out.list,
        bb: out.bb,
        anchors: out.anchors,
        boxes: out.boxes,
        keep: out.keep,
        header,
        missing: false,
    })
}

/// The header facts (the end of draw.js): from the state at `now` and what the tree chose to show. `rel` and `sel` are
/// written by the group and files sections.
#[must_use]
pub fn header(ctx: &Ctx<'_>, tree: &tree::Tree) -> Header {
    let st = ctx.state;
    let hook_name = |id: &str| {
        ctx.day
            .parts
            .get(id)
            .map_or_else(|| id.to_string(), |p| p.name.clone())
    };
    let failed: Vec<&input::Mark> = st.marks.iter().filter(|m| m.result == "failed").collect();
    let sel = select(ctx);
    let (focus, focus_state) = sel.focus.unwrap_or_default();
    let mut fail_tags = uniq(failed.iter().map(|m| m.tag.clone()).collect());
    fail_tags.reverse();
    Header {
        clock: st.clock.clone(),
        day: st.day.clone(),
        working: st.counts.working,
        helpers: st.counts.helpers,
        waiting_tags: st
            .sessions
            .iter()
            .filter(|s| s.state == "waiting")
            .map(|s| s.tag.clone())
            .collect(),
        fail_hooks: uniq(failed.iter().map(|m| hook_name(&m.part)).collect()),
        fail_tags,
        group: sel.group,
        fails: failed
            .iter()
            .map(|m| (m.tag.clone(), m.part.clone()))
            .collect(),
        focus,
        focus_state,
        rails: tree.rails,
        tags: tree
            .shown
            .iter()
            .filter_map(|&i| tree.all.get(i))
            .filter(|n| n.card)
            .map(|n| n.tag.clone())
            .collect(),
        ..Header::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use input::{Config, Counts, Day, FileFacts, Level, Mark, Session, SessionState, State};
    use text::ApproxMeasure;

    fn session(id: &str, tag: &str, start: f64) -> Session {
        Session {
            id: id.into(),
            tag: tag.into(),
            start,
            ..Session::default()
        }
    }

    fn fixture(level: Level, open: &str, group: Option<Vec<String>>) -> (Day, State, Config) {
        let day = Day {
            wk_day: 1440.0,
            sessions: vec![
                session("b", "BR2", 20.0),
                session("a", "BR1", 10.0),
                session("z", "OLD", -5000.0),
            ],
            parts: [(
                "hook:x".to_string(),
                input::Part {
                    name: "Hook X".into(),
                    ..input::Part::default()
                },
            )]
            .into_iter()
            .collect(),
            ..Day::default()
        };
        let mark = |tag: &str, part: &str, result: &str| Mark {
            tag: tag.into(),
            part: part.into(),
            result: result.into(),
        };
        let state = State {
            clock: "00:30".into(),
            day: "Wed 18 Nov".into(),
            counts: Counts {
                working: 1.0,
                helpers: 2.0,
            },
            sessions: vec![
                SessionState {
                    id: "a".into(),
                    tag: "BR1".into(),
                    state: "waiting".into(),
                    ..SessionState::default()
                },
                SessionState {
                    id: "b".into(),
                    tag: "BR2".into(),
                    state: "working".into(),
                    ..SessionState::default()
                },
            ],
            marks: vec![
                mark("BR2", "hook:x", "failed"),
                mark("BR1", "hook:y", "failed"),
                mark("BR2", "hook:x", "failed"),
                mark("BR1", "hook:x", "refused"),
            ],
        };
        let cfg = Config {
            now: 30.0,
            level,
            open: open.into(),
            group,
            ..Config::default()
        };
        (day, state, cfg)
    }

    fn run(level: Level, open: &str, group: Option<Vec<String>>) -> Result<Picture, LayoutError> {
        let (day, state, cfg) = fixture(level, open, group);
        let files = FileFacts::default();
        let ctx = Ctx {
            day: &day,
            state: &state,
            cfg: &cfg,
            files: &files,
            measure: &ApproxMeasure,
        };
        layout_picture(&ctx, &mut Memory::default())
    }

    #[test]
    fn header_facts_come_from_the_state() -> Result<(), LayoutError> {
        let p = run(Level::All, "", None)?;
        let h = &p.header;
        assert_eq!((h.clock.as_str(), h.day.as_str()), ("00:30", "Wed 18 Nov"));
        assert!(js::feq(h.working, 1.0) && js::feq(h.helpers, 2.0));
        assert_eq!(h.waiting_tags, vec!["BR1"]);
        assert_eq!(h.fail_hooks, vec!["Hook X", "hook:y"]);
        assert_eq!(h.fail_tags, vec!["BR1", "BR2"]);
        assert_eq!(h.fails.len(), 3);
        assert_eq!(h.focus, "");
        assert_eq!(h.group, None);
        Ok(())
    }

    #[test]
    fn one_session_opens_its_state() -> Result<(), LayoutError> {
        let p = run(Level::Session, "BR1", None)?;
        assert!(!p.missing);
        assert_eq!(
            (p.header.focus.as_str(), p.header.focus_state.as_str()),
            ("BR1", "waiting")
        );
        Ok(())
    }

    #[test]
    fn a_session_without_a_state_entry_is_ended() {
        let (day, state, cfg) = fixture(Level::Session, "OLD", None);
        let files = FileFacts::default();
        let ctx = Ctx {
            day: &day,
            state: &state,
            cfg: &cfg,
            files: &files,
            measure: &ApproxMeasure,
        };
        assert_eq!(
            select(&ctx).focus,
            Some(("OLD".to_string(), "ended".to_string()))
        );
    }

    #[test]
    fn a_tag_that_is_not_there_is_missing() -> Result<(), LayoutError> {
        assert!(run(Level::Files, "NOPE", None)?.missing);
        Ok(())
    }

    #[test]
    fn the_group_is_in_start_order_and_needs_two() -> Result<(), LayoutError> {
        let both = vec!["BR2".to_string(), "BR1".to_string()];
        let p = run(Level::Session, "BR2", Some(both))?;
        assert_eq!(
            p.header.group,
            Some(vec!["BR1".to_string(), "BR2".to_string()])
        );
        assert_eq!(p.header.focus, "");
        let one_there = vec!["BR2".to_string(), "NOPE".to_string()];
        let q = run(Level::Session, "BR2", Some(one_there))?;
        assert_eq!(q.header.group, None);
        assert_eq!(q.header.focus, "BR2");
        Ok(())
    }

    #[test]
    fn put_rounds_the_place_and_grows_the_extent() {
        let mut out = Out::default();
        out.begin_put(&Put {
            key: "k",
            kind: "card",
            x: 1.26,
            y: 2.0,
            w: 10.0,
            h: 5.0,
            act: "",
            back: false,
            tip: "",
        });
        out.list.end();
        assert!((out.bb.x1 - 11.26).abs() < 1e-9);
        assert!(js::feq(out.bb.y1, 7.0));
        assert_eq!(out.list.decode(draw::Layer::Nodes).map(|n| n.len()), Ok(1));
    }
}
