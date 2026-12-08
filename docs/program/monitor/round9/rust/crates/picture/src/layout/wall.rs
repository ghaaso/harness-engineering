//! The hooks (draw.js "hooks" and "the hooks, drawn"): the five groups in order, each hook's rows of tags (failed,
//! refused, let through, failed earlier), its width kept from frame to frame (`cfg.mem`), the wrapping of the hooks into
//! rows no wider than `maxW - 32`, which session draws a line to which hook, the anchors of hooks and sessions, and the
//! wall drawn with its heading and captions (`keep`).

use super::draw::{Attr, Seg, Tag, Val};
use super::error::LayoutError;
use super::hits::{Bounds, BoxKind, HitBox, HookAnchor, SessAnchor};
use super::input::{Level, Memory};
use super::js;
use super::shapes::{TextSpec, check, colors, dia, tag_w, text as put_text, tri};
use super::text::{MeasureText, dur, fit, tw};
use super::tree::Tree;
use super::{Ctx, Out, Put, uniq};
use super::{HOOKS_SOURCE, Readings, SECONDS};
use truth::{Known, Rule, Why};

/// Claude Code's hook events in the order a session meets them: the wall groups its hooks under these words. An event
/// the list does not hold comes after them; a hook whose event the data does not give comes last.
const EVENTS: [&str; 12] = [
    "SessionStart",
    "UserPromptSubmit",
    "PreToolUse",
    "PermissionRequest",
    "PostToolUse",
    "PostToolUseFailure",
    "Notification",
    "SubagentStart",
    "SubagentStop",
    "PreCompact",
    "Stop",
    "SessionEnd",
];

/// The caption of hooks whose event the data does not give.
const NO_EVENT: &str = "event not recorded";

/// Where an event comes on the wall.
fn event_rank(event: &str) -> (usize, usize) {
    match EVENTS.iter().position(|e| *e == event) {
        Some(k) => (0, k),
        None if event.is_empty() => (2, 0),
        None => (1, 0),
    }
}

/// Where a hook is set up, in the words the wall writes: whose settings hold it.
fn source_word(source: &str) -> &'static str {
    match source {
        "user" => "your settings",
        "project" => "this project",
        "local" => "this project, local",
        "plugin" => "a plugin",
        _ => "",
    }
}

/// The settings files looked at, in the words the wall writes.
fn read_word(source: &str) -> &'static str {
    match source {
        "user" => "your settings",
        "project" => "the project\u{2019}s settings",
        "local" => "its local settings",
        "plugin" => "its plugins",
        _ => "",
    }
}

/// A hook's result for a session, ranked `passed < refused < failed` (`rank`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HookResult {
    Passed,
    Refused,
    Failed,
}

/// The tags in each row of a hook.
#[derive(Debug, Clone, Default)]
pub struct GateRows {
    pub failed: Vec<String>,
    pub refused: Vec<String>,
    pub passed: Vec<String>,
    pub earlier: Vec<String>,
    /// The words that name each session of the rows, by its code (the rows hold the codes, which are keys).
    pub names: std::collections::BTreeMap<String, String>,
}

/// One hook on the wall (`gates[h]`).
#[derive(Debug, Clone, Default)]
pub struct Gate {
    pub id: String,
    pub name: String,
    /// Index into [`Wall::groups`].
    pub group: usize,
    /// Where it is set up (`your settings`, `this project` ...); empty when the data does not say.
    pub source: String,
    /// How often the session's transcripts record it firing, and first when (minutes); `None` when they record none.
    pub fired_n: Option<f64>,
    pub fired_first: Option<f64>,
    pub rows: GateRows,
    pub fired: bool,
    pub worst: Option<HookResult>,
    pub w: f64,
    pub x: f64,
    pub y: f64,
    pub row: usize,
}

/// A run of one group's hooks in one row (`wsegs`).
#[derive(Debug, Clone, Copy, Default)]
pub struct WallSeg {
    pub group: usize,
    pub row: usize,
    pub x0: f64,
    pub x1: f64,
}

/// A line from a session to a hook that stays drawn (`n.hookLines`, `gates[h].inc`).
#[derive(Debug, Clone, Copy)]
pub struct HookLine {
    /// Index into `Tree::all`.
    pub session: usize,
    /// Index into `Wall::gates`.
    pub gate: usize,
    pub result: HookResult,
}

/// What the hooks section placed.
#[derive(Debug, Clone, Default)]
pub struct Wall {
    /// `HOOKS_ON`: levels 0 to 2.
    pub on: bool,
    /// The captions of the groups, Claude Code's event names, in wall order.
    pub groups: Vec<String>,
    /// When no hook is drawn: the plain line saying so, and how that is known (the files looked at).
    pub none: Option<(String, String)>,
    /// Level 0: the hooks are one block (`block`), not a wall.
    pub compact: bool,
    /// The hooks block of the first page (R-001 as approved): set at level 0.
    pub block: Option<Block>,
    pub gates: Vec<Gate>,
    pub segs: Vec<WallSeg>,
    /// In draw order of their sessions.
    pub lines: Vec<HookLine>,
    pub wall_w: f64,
    pub wall_bottom: f64,
    /// Where lines leave the tree (`yA`).
    pub y_a: f64,
    pub y_wall: f64,
    /// A hook's height (`GH`) and the pitch of wrapped rows (`WP`).
    pub gh: f64,
    pub wp: f64,
    pub n_rows: usize,
}

/// The hooks as one block on the first page: "Hooks, read <time>", the refused and failed counts of the minute, each
/// with how it is known (R-090). Clicking it opens the Hooks view, where the wall stays as it is.
#[derive(Debug, Clone)]
pub struct Block {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    /// The first line as drawn: "Hooks, read 20:02", or "Hooks, read time not known".
    pub title: String,
    /// The line under the counts: how old the reading is, or that its age is not known.
    pub age_text: String,
    /// The refused and failed marks of the minute, counted.
    pub refused: usize,
    pub failed: usize,
    /// How the read time is known (the weakest fact under the title and the age line).
    pub read: Known<()>,
    /// Minutes since the read, when the read time is known.
    pub age: Option<f64>,
    /// Whether the reading is older than its limit; `None` when the read time or the limit is not known.
    pub stale: Option<bool>,
    /// The facts the age line rests on: the read, and, where the limit is known (the line or the frame then says
    /// stale or fresh), the limit and the reads under it.
    pub age_under: Vec<Known<()>>,
    /// The sessions the block stands for: every tag with a result on some hook.
    pub tags: Vec<String>,
}

/// A span of time in words, never rounded to nothing: whole seconds under two minutes ("40 s"), then minutes and hours
/// as `dur` writes them ("3 min", "1 h 05 min").
fn span(seconds: f64) -> String {
    if seconds < 2.0 * SECONDS {
        format!("{seconds} s")
    } else {
        dur(seconds / SECONDS)
    }
}

/// The block's line under the counts: how old the reading is, or that nobody told its time; with "stale" and the limit
/// when the reading is older than its limit. Age and limit are compared in whole seconds (`SourceReading::stale`) and
/// shown in that unit wherever coarser words would read as equal, so the line never contradicts the word "stale"
/// (B12: "stale: read 0 min ago, limit 0").
fn age_line(age: Option<f64>, limit: Option<f64>, stale: Option<bool>) -> String {
    let secs = |minutes: f64| js::round(minutes * SECONDS);
    match (age, limit, stale) {
        (Some(a), Some(l), Some(true)) => {
            let (a, l) = (secs(a), secs(l));
            let (aw, lw) = (span(a), span(l));
            if aw == lw {
                format!("stale: read {a} s ago, limit {l} s")
            } else {
                format!("stale: read {aw} ago, limit {lw}")
            }
        }
        (Some(a), _, _) => format!("read {} ago", span(secs(a))),
        (None, _, _) => "age not known".to_string(),
    }
}

/// `rank`: `passed` 1, `refused` 2, `failed` 3; any other word has none.
fn rank(result: &str) -> Option<u8> {
    match result {
        "passed" => Some(1),
        "refused" => Some(2),
        "failed" => Some(3),
        _ => None,
    }
}

/// The result a rank word names.
fn result_of(result: &str) -> Option<HookResult> {
    match result {
        "passed" => Some(HookResult::Passed),
        "refused" => Some(HookResult::Refused),
        "failed" => Some(HookResult::Failed),
        _ => None,
    }
}

/// One of the four rows of a hook (`ROWS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RowKind {
    Failed,
    Refused,
    Passed,
    Earlier,
}

/// `ROWS`: the rows in order with the words written on them.
const ROWS: [(RowKind, &str); 4] = [
    (RowKind::Failed, "failed"),
    (RowKind::Refused, "refused"),
    (RowKind::Passed, "let through"),
    (RowKind::Earlier, "failed earlier"),
];

/// The most width a session's name has on a chip of a hook's row before it is cut, in px.
const CHIP_NAME_W: f64 = 150.0;

/// The widest a hook's chips run on one line of a row before they go on to the next, in px (titles are wider than codes).
const CHIP_LINE_W: f64 = 500.0;

/// The chips of one row, one line each: `(code, what the chip says, its width)`. The frozen layouts (titles off) keep
/// one line; with titles on, a chip that would pass `CHIP_LINE_W` starts the next line.
fn chip_lines(
    ctx: &Ctx<'_>,
    rows: &GateRows,
    tags: &[String],
    lead: f64,
) -> Vec<Vec<(String, String, f64)>> {
    let m = ctx.measure;
    let mut lines: Vec<Vec<(String, String, f64)>> = vec![Vec::new()];
    let mut x = lead;
    for t in tags {
        let chip = rows.chip(m, t);
        let w = tag_w(m, &chip);
        let full = ctx.cfg.titles && x + w > CHIP_LINE_W && x > lead;
        if full {
            lines.push(Vec::new());
            x = lead;
        }
        if let Some(line) = lines.last_mut() {
            line.push((t.clone(), chip, w));
        }
        x += w + 5.0;
    }
    lines
}

impl GateRows {
    /// What the chip of the session with this code says: its name, cut to the chip's width, else the code.
    fn chip(&self, m: &dyn MeasureText, tag: &str) -> String {
        self.names
            .get(tag)
            .map_or_else(|| tag.to_string(), |s| fit(m, s, 12.5, 700.0, CHIP_NAME_W))
    }

    fn of(&self, kind: RowKind) -> &[String] {
        match kind {
            RowKind::Failed => &self.failed,
            RowKind::Refused => &self.refused,
            RowKind::Passed => &self.passed,
            RowKind::Earlier => &self.earlier,
        }
    }
}

/// The gap after a hook inside its group (`GIN`); after a group's last hook it is `GOUT`.
const GIN: f64 = 12.0;

/// `m[h] = result`: keeps the place of a key that is already there.
fn set_result(m: &mut Vec<(String, String)>, h: &str, result: &str) {
    match m.iter_mut().find(|(k, _)| k == h) {
        Some(slot) => slot.1 = result.to_string(),
        None => m.push((h.to_string(), result.to_string())),
    }
}

/// Whether the session `id` is one the hooks are drawn for: the opened one, or the picked ones of a group, or all.
fn considered(tree: &Tree, id: &str) -> bool {
    let node = tree.all.iter().position(|n| n.id == id);
    match tree.focus {
        Some(f) => tree.all.get(f).is_some_and(|n| n.id == id),
        None => tree.group.is_none() || node.and_then(|i| tree.all.get(i)).is_some_and(|n| n.pick),
    }
}

/// The hooks of the sessions drawn for, from the data's own lists (his finding tt2-0001): those each session's project,
/// its local and the user's settings set up, and those its transcripts record firing, grouped by Claude Code's event.
/// Data that sends no list for a session (older data) gives the parts it names as hooks, their event not recorded. With
/// none, the plain line that says so and the files looked at.
fn gather(ctx: &Ctx<'_>, tree: &Tree) -> (Vec<String>, Vec<Gate>, Option<(String, String)>) {
    let mut gates: Vec<(String, Gate)> = Vec::new();
    let mut add = |id: &str, name: &str, event: &str, source: &str, fired: Option<(f64, f64)>| {
        let k = match gates.iter().position(|(_, g)| g.id == id) {
            Some(k) => k,
            None => {
                let name = ctx.day.parts.get(id).map_or_else(
                    || {
                        if name.is_empty() {
                            id.to_string()
                        } else {
                            name.to_string()
                        }
                    },
                    |p| p.name.clone(),
                );
                gates.push((
                    event.to_string(),
                    Gate {
                        id: id.to_string(),
                        name,
                        source: source.to_string(),
                        ..Gate::default()
                    },
                ));
                gates.len().saturating_sub(1)
            }
        };
        if let Some((ev, g)) = gates.get_mut(k) {
            if ev.is_empty() {
                *ev = event.to_string();
            }
            if g.source.is_empty() {
                g.source = source.to_string();
            }
            if let Some((n, first)) = fired {
                g.fired_n = Some(g.fired_n.unwrap_or(0.0) + n);
                g.fired_first = Some(g.fired_first.map_or(first, |f| js::min(f, first)));
            }
        }
    };
    let (mut any, mut unsent, mut unknown) = (false, false, false);
    let (mut projects, mut read): (Vec<&str>, Vec<&str>) = (Vec::new(), Vec::new());
    for x in &ctx.state.sessions {
        if !considered(tree, &x.id) {
            continue;
        }
        any = true;
        match ctx
            .day
            .sessions
            .iter()
            .find(|s| s.id == x.id)
            .and_then(|s| s.hooks.as_ref())
        {
            None => unsent = true,
            Some(h) => {
                match &h.project {
                    Some(p) if !projects.contains(&p.as_str()) => projects.push(p),
                    Some(_) => {}
                    None => unknown = true,
                }
                for r in &h.read {
                    let w = read_word(&r.source);
                    if !w.is_empty() && !read.contains(&w) {
                        read.push(w);
                    }
                }
                for e in &h.set {
                    add(&e.part, &e.name, &e.event, source_word(&e.source), None);
                }
                for f in &h.fired {
                    add(
                        &f.part,
                        &f.name,
                        &f.event,
                        "seen firing",
                        Some((f.n, f.first)),
                    );
                }
            }
        }
    }
    if unsent {
        for (id, p) in &ctx.day.parts {
            if p.group == "Hooks" {
                add(id, &p.name, "", "", None);
            }
        }
    }
    let mut order: Vec<usize> = (0..gates.len()).collect();
    order.sort_by_key(|k| gates.get(*k).map(|(ev, _)| event_rank(ev)));
    let mut groups: Vec<String> = Vec::new();
    let mut out: Vec<Gate> = Vec::new();
    for k in order {
        let Some((ev, g)) = gates.get(k) else {
            continue;
        };
        let cap = if ev.is_empty() { NO_EVENT } else { ev.as_str() };
        if groups.last().is_none_or(|c| c != cap) {
            groups.push(cap.to_string());
        }
        out.push(Gate {
            group: groups.len().saturating_sub(1),
            ..g.clone()
        });
    }
    let none = if !out.is_empty() {
        None
    } else if !any {
        Some((
            "No session on show to read hooks for".to_string(),
            String::new(),
        ))
    } else if unknown && projects.is_empty() {
        Some((
            "Which hooks are set up is not known".to_string(),
            "no record names this session\u{2019}s project folder".to_string(),
        ))
    } else {
        let whose = if projects.len() > 1 {
            "these projects"
        } else {
            "this project"
        };
        Some((
            format!("No hooks are set up for {whose}"),
            if read.is_empty() {
                String::new()
            } else {
                format!("looked in {}: none holds a hook", read.join(", "))
            },
        ))
    };
    (groups, out, none)
}

/// Every hook's worst result per session, and the tags in each hook's rows.
fn collect_rows(ctx: &Ctx<'_>, tree: &mut Tree, gates: &mut [Gate]) {
    for x in &ctx.state.sessions {
        let node = tree.all.iter().position(|n| n.id == x.id);
        let skip = match tree.focus {
            Some(f) => tree.all.get(f).is_none_or(|n| n.id != x.id),
            None => {
                tree.group.is_some() && !node.and_then(|i| tree.all.get(i)).is_some_and(|n| n.pick)
            }
        };
        if skip {
            continue;
        }
        let shown = node
            .and_then(|i| tree.all.get(i))
            .map_or_else(|| x.tag.clone(), |n| n.shown().to_string());
        let mut m: Vec<(String, String)> = Vec::new();
        for h in ctx.cfg.hook_pass.get(&x.id).into_iter().flatten() {
            set_result(&mut m, h, "passed");
        }
        for k in &x.marks {
            let better = match m.iter().find(|(h, _)| *h == k.part) {
                None => true,
                Some((_, cur)) => {
                    matches!((rank(&k.result), rank(cur)), (Some(a), Some(b)) if a > b)
                }
            };
            if better {
                set_result(&mut m, &k.part, &k.result);
            }
        }
        for (h, res) in &m {
            let Some(gate) = gates.iter_mut().find(|g| g.id == *h) else {
                continue;
            };
            gate.rows.names.insert(x.tag.clone(), shown.clone());
            match result_of(res) {
                Some(HookResult::Passed) => gate.rows.passed.push(x.tag.clone()),
                Some(HookResult::Refused) => gate.rows.refused.push(x.tag.clone()),
                Some(HookResult::Failed) => gate.rows.failed.push(x.tag.clone()),
                None => {}
            }
        }
        if let Some(n) = node.and_then(|i| tree.all.get_mut(i)) {
            n.hook_res = m;
        }
    }
    if ctx.cfg.history {
        for n in &tree.all {
            let wanted = match tree.focus {
                Some(f) => tree.all.get(f).is_some_and(|o| o.id == n.id),
                None => tree.group.is_none() || n.pick,
            };
            if !wanted {
                continue;
            }
            for h in uniq(n.past_ids.clone()) {
                if let Some(g) = gates.iter_mut().find(|g| g.id == h)
                    && !g.rows.failed.contains(&n.tag)
                {
                    g.rows.earlier.push(n.tag.clone());
                    g.rows.names.insert(n.tag.clone(), n.shown().to_string());
                }
            }
        }
    }
}

/// `keepW(g)`: the width kept in `mem` never shrinks.
fn keep_width(mem: &mut Memory, gate: &mut Gate) {
    let key = format!("w{}", gate.id);
    let kept = mem.widths.get(&key).copied().unwrap_or(0.0);
    gate.w = js::max(kept, gate.w);
    mem.widths.insert(key, gate.w);
}

/// The width of each hook and the height of them all (the most rows any has), kept in `mem`.
fn size_gates(ctx: &Ctx<'_>, mem: &mut Memory, wall: &mut Wall) {
    let m = ctx.measure;
    let mut max_rows = 1.0_f64;
    for g in &mut wall.gates {
        g.fired = ctx.cfg.fired.get(&g.id).copied().unwrap_or(false)
            || g.fired_first.is_some_and(|f| f <= ctx.cfg.now);
        g.worst = if !g.rows.failed.is_empty() {
            Some(HookResult::Failed)
        } else if !g.rows.refused.is_empty() {
            Some(HookResult::Refused)
        } else if !g.rows.passed.is_empty() {
            Some(HookResult::Passed)
        } else {
            None
        };
        let mut w = tw(m, &g.name, 15.5, 600.0) + 30.0;
        let mut rows = 0.0_f64;
        for (kind, word) in ROWS {
            let tags = g.rows.of(kind);
            if tags.is_empty() {
                continue;
            }
            let lead = 12.0 + 18.0 + tw(m, word, 13.0, 600.0) + 8.0;
            let lines = chip_lines(ctx, &g.rows, tags, lead);
            rows += js::num(lines.len());
            for line in &lines {
                let rw = lead + line.iter().map(|(_, _, cw)| cw + 5.0).sum::<f64>();
                w = js::max(w, rw + 7.0);
            }
        }
        if let Some(line) = state_line(g) {
            w = js::max(w, tw(m, &line, 13.0, 400.0) + 26.0);
        }
        g.w = js::max(w, 112.0);
        keep_width(mem, g);
        max_rows = js::max(max_rows, rows);
    }
    let kept = mem.rows.filter(|r| js::truthy(*r)).unwrap_or(1.0);
    max_rows = js::max(kept, max_rows);
    mem.rows = Some(max_rows);
    wall.gh = 31.0 + max_rows * 25.0 + 6.0;
}

/// The hooks block of the first page, placed under the tree and centred. Every hook's anchor is the block's, so the
/// arrows of R-004 go to the block (R-005's limit is the arrows' own).
fn place_block(ctx: &Ctx<'_>, readings: &Readings, wall: &mut Wall) {
    let m = ctx.measure;
    let now = ctx.cfg.now;
    let reading = readings.of(HOOKS_SOURCE);
    let (title, read, age, stale, limit, age_under) = match reading {
        Some(r) => {
            let read = r.read_at.ground();
            let age = match r.age(now) {
                Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => Some(value),
                Known::NotKnown { .. } => None,
            };
            let title = if read.is_known() {
                format!("Hooks, read {}", r.clock)
            } else {
                "Hooks, read time not known".to_string()
            };
            let stale = r.stale(now);
            let under = if stale.is_some() {
                r.stale_under()
            } else {
                vec![read.clone()]
            };
            (title, read, age, stale, r.limit_value(), under)
        }
        None => {
            let read = Known::not_known(Why::NotSent);
            (
                "Hooks, read time not known".to_string(),
                read.clone(),
                None,
                None,
                None,
                vec![read],
            )
        }
    };
    let count = |word: &str| ctx.state.marks.iter().filter(|k| k.result == word).count();
    let mut tags: Vec<String> = Vec::new();
    for g in &wall.gates {
        for t in g
            .rows
            .failed
            .iter()
            .chain(&g.rows.refused)
            .chain(&g.rows.passed)
        {
            if !tags.contains(t) {
                tags.push(t.clone());
            }
        }
    }
    let age_text = age_line(age, limit, stale);
    let counts_w = BLOCK_PAD * 2.0
        + 2.0 * BLOCK_MARK
        + tw(m, &format!("{} refused", count("refused")), 13.0, 400.0)
        + BLOCK_GAP
        + tw(m, &format!("{} failed", count("failed")), 13.0, 400.0);
    let w = js::max_of(&[
        BLOCK_PAD * 2.0 + tw(m, &title, 15.0, 600.0),
        counts_w,
        BLOCK_PAD * 2.0 + tw(m, &age_text, 13.0, 400.0),
        BLOCK_MIN_W,
    ]);
    let block = Block {
        x: js::r1(-w / 2.0),
        y: wall.y_wall,
        w,
        h: BLOCK_H,
        title,
        age_text,
        refused: count("refused"),
        failed: count("failed"),
        read,
        age,
        stale,
        age_under,
        tags,
    };
    wall.gh = BLOCK_H;
    wall.wall_w = w;
    wall.wp = BLOCK_H + 46.0;
    wall.wall_bottom = wall.y_wall + BLOCK_H + 12.0;
    wall.block = Some(block);
}

const BLOCK_PAD: f64 = 16.0;
const BLOCK_MARK: f64 = 16.0;
const BLOCK_GAP: f64 = 22.0;
const BLOCK_MIN_W: f64 = 240.0;
const BLOCK_H: f64 = 84.0;

/// The hooks section up to the anchors: rows, widths (kept in `mem`), wrapping, hook lines, `anchors.hook` and
/// `anchors.sess`. Writes each session's `hook_res`. At level 0 the hooks are one block and every hook's anchor is
/// the block's.
pub fn lay_wall(
    ctx: &Ctx<'_>,
    tree: &mut Tree,
    mem: &mut Memory,
    readings: &Readings,
    out: &mut Out,
) -> Result<Wall, LayoutError> {
    let level = ctx.cfg.level;
    let on = matches!(level, Level::All | Level::Hooks | Level::Session);
    let mut wall = Wall {
        on,
        compact: level == Level::All,
        y_a: tree.tree_bottom + 8.0,
        y_wall: tree.tree_bottom + 92.0,
        gh: 36.0,
        n_rows: 1,
        ..Wall::default()
    };
    wall.wall_bottom = wall.y_wall;
    if on {
        let (groups, gates, none) = gather(ctx, tree);
        wall.groups = groups;
        wall.gates = gates;
        wall.none = none;
        collect_rows(ctx, tree, &mut wall.gates);
        if wall.compact {
            place_block(ctx, readings, &mut wall);
            if let Some(b) = &wall.block {
                for g in &wall.gates {
                    out.anchors.hook.push((
                        g.id.clone(),
                        HookAnchor {
                            x: js::r1(b.x + b.w / 2.0),
                            y: b.y,
                            x0: b.x,
                            w: js::r1(b.w),
                            h: b.h,
                        },
                    ));
                }
            }
        } else if wall.gates.is_empty() {
            place_none(ctx, &mut wall);
        } else {
            size_gates(ctx, mem, &mut wall);
            let max_w = ctx.cfg.max_w.filter(|w| js::truthy(*w)).unwrap_or(1e9);
            wrap_rows(&mut wall, max_w - 32.0);
            hook_lines(ctx, tree, &mut wall);
            for g in &wall.gates {
                out.anchors.hook.push((
                    g.id.clone(),
                    HookAnchor {
                        x: js::r1(g.x + g.w / 2.0),
                        y: g.y,
                        x0: js::r1(g.x),
                        w: js::r1(g.w),
                        h: wall.gh,
                    },
                ));
            }
        }
    }
    session_anchors(tree, wall.y_a, out);
    Ok(wall)
}

/// The wall with no hook: one plain line and how it is known, inside the frame.
fn place_none(ctx: &Ctx<'_>, wall: &mut Wall) {
    let m = ctx.measure;
    let (text, under) = wall.none.clone().unwrap_or_default();
    wall.wall_w = js::max(tw(m, &text, 14.0, 600.0), tw(m, &under, 13.0, 400.0));
    wall.n_rows = 1;
    wall.gh = 44.0;
    wall.wp = wall.gh + 72.0;
    wall.wall_bottom = wall.y_wall + wall.gh + 30.0;
}

/// Which session draws a line to which hook (`n.hookLines`), in the order of the sessions drawn.
fn hook_lines(ctx: &Ctx<'_>, tree: &Tree, wall: &mut Wall) {
    let level = ctx.cfg.level;
    let group_len = tree.group.as_ref().map_or(0, Vec::len);
    for &si in &tree.shown {
        let Some(n) = tree.all.get(si) else {
            continue;
        };
        if !n.card || !n.open {
            continue;
        }
        for (h, res) in &n.hook_res {
            let (Some(gate), Some(result)) =
                (wall.gates.iter().position(|g| g.id == *h), result_of(res))
            else {
                continue;
            };
            let draws = if result == HookResult::Failed {
                level != Level::All
            } else {
                matches!(level, Level::Session | Level::Files)
                    && (tree.focus == Some(si)
                        || (tree.group.is_some()
                            && n.pick
                            && (group_len == 2 || result == HookResult::Refused)))
            };
            if draws {
                wall.lines.push(HookLine {
                    session: si,
                    gate,
                    result,
                });
            }
        }
    }
}

/// `anchors.sess`: where a session's lines leave it.
fn session_anchors(tree: &Tree, y_a: f64, out: &mut Out) {
    for &si in &tree.shown {
        let Some(n) = tree.all.get(si) else {
            continue;
        };
        if !n.card {
            continue;
        }
        let anchor = if tree.rails {
            let my = n.y + js::min(n.h / 2.0, 26.0);
            SessAnchor {
                x: tree.bus_x,
                y: my,
                ya: y_a,
                pre: Some([[tree.box_x + n.w, my], [tree.bus_x, my]]),
                tag: n.tag.clone(),
            }
        } else {
            SessAnchor {
                x: js::r1(n.cx),
                y: n.y + n.h,
                ya: y_a,
                pre: None,
                tag: n.tag.clone(),
            }
        };
        out.anchors.sess.push((n.id.clone(), anchor));
    }
    js_key_order(&mut out.anchors.sess);
}

/// The array index a JavaScript object key is, if it is one (`"7"`, not `"07"`).
fn array_index(key: &str) -> Option<u32> {
    let n = key.parse::<u32>().ok()?;
    (n != u32::MAX && n.to_string() == key).then_some(n)
}

/// `Object.keys` order: keys that are array indexes first, ascending, then the others as they were set.
fn js_key_order<T>(entries: &mut [(String, T)]) {
    entries.sort_by_key(|(k, _)| array_index(k).map_or((1_u8, 0_u32), |n| (0, n)));
}

/// The hooks left to right, a new row when the next would pass `max_w` (`WALLMAX`); centres each row.
pub fn wrap_rows(wall: &mut Wall, max_w: f64) {
    let gout = 30.0;
    let (mut wxp, mut wrow, mut last_gap) = (0.0_f64, 0_usize, 0.0_f64);
    let mut rows_w: Vec<f64> = Vec::new();
    let mut at = 0_usize;
    wall.segs.clear();
    let gs: Vec<usize> = wall.gates.iter().map(|g| g.group).collect();
    let mut seg: Option<usize> = None;
    for (i, gi) in gs.iter().copied().enumerate() {
        {
            if i > 0 && gs.get(i.saturating_sub(1)) != Some(&gi) {
                seg = None;
            }
            let Some(gt) = wall.gates.get_mut(at) else {
                break;
            };
            at = at.saturating_add(1);
            if wxp > 0.0 && wxp + gt.w > max_w {
                rows_w.push(wxp - last_gap);
                wrow = wrow.saturating_add(1);
                wxp = 0.0;
                seg = None;
            }
            let si = *seg.get_or_insert_with(|| {
                wall.segs.push(WallSeg {
                    group: gi,
                    row: wrow,
                    x0: wxp,
                    x1: 0.0,
                });
                wall.segs.len().saturating_sub(1)
            });
            gt.x = wxp;
            gt.row = wrow;
            wxp += gt.w;
            if let Some(s) = wall.segs.get_mut(si) {
                s.x1 = wxp;
            }
            last_gap = if gs.get(i.saturating_add(1)) == Some(&gi) {
                GIN
            } else {
                gout
            };
            wxp += last_gap;
        }
    }
    rows_w.push(wxp - last_gap);
    wall.n_rows = wrow.saturating_add(1);
    wall.wall_w = js::max_of(&rows_w);
    wall.wp = wall.gh + 72.0;
    let half = |row: usize| rows_w.get(row).copied().unwrap_or(0.0) / 2.0;
    for g in &mut wall.gates {
        g.x -= half(g.row);
        g.y = wall.y_wall + js::num(g.row) * wall.wp;
    }
    for s in &mut wall.segs {
        s.x0 -= half(s.row);
        s.x1 -= half(s.row);
    }
    wall.wall_bottom =
        wall.y_wall + js::num(wall.n_rows.saturating_sub(1)) * wall.wp + wall.gh + 30.0;
}

/// `text(...)` into the open node: `(x, y)`, `(size, weight, fill)`, the anchor.
fn label(out: &mut Out, at: (f64, f64), t: &str, style: (f64, f64, &str), anchor: Option<&str>) {
    put_text(
        &mut out.list,
        &TextSpec {
            x: at.0,
            y: at.1,
            text: t,
            size: style.0,
            weight: style.1,
            fill: style.2,
            anchor,
            halo: false,
        },
    );
}

/// The wall's frame, its heading and the group captions, with the areas a result label must keep clear (`keep`).
fn draw_frame(ctx: &Ctx<'_>, wall: &Wall, out: &mut Out) {
    let m = ctx.measure;
    let (wx0, wy0) = (-wall.wall_w / 2.0 - 16.0, wall.y_wall - 36.0);
    let below = js::num(wall.n_rows.saturating_sub(1)) * wall.wp + wall.gh;
    let (frame_h, node_h) = (below + 44.0, 36.0 + below + 34.0);
    out.begin_put(&Put {
        key: "wall",
        kind: "wall",
        x: wx0,
        y: wy0,
        w: wall.wall_w + 32.0,
        h: node_h,
        act: "",
        back: true,
        tip: "",
    });
    out.list.open(
        Tag::Rect,
        &[
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(24.0)),
            (Attr::Width, Val::Num(js::r1(wall.wall_w + 32.0))),
            (Attr::Height, Val::Num(frame_h)),
            (Attr::Rx, Val::Num(12.0)),
            (Attr::Fill, Val::Str(colors::SOFTER)),
            (Attr::Stroke, Val::Str("#e1e4e9")),
        ],
    );
    out.list.end();
    label(out, (0.0, 15.0), "Hooks", (14.5, 700.0, colors::GREY), None);
    out.keep.push(Bounds {
        x0: wx0,
        y0: wy0 + 2.0,
        x1: wx0 + tw(m, "Hooks", 14.5, 700.0),
        y1: wy0 + 19.0,
    });
    {
        for s in &wall.segs {
            let Some(cap) = wall.groups.get(s.group) else {
                continue;
            };
            let in_group = wall.gates.iter().filter(|g| g.group == s.group).count();
            let sy = js::num(s.row) * wall.wp;
            let cw = tw(m, cap, 13.0, 400.0) / 2.0;
            let cx = (s.x0 + s.x1) / 2.0;
            out.keep.push(Bounds {
                x0: cx - cw,
                y0: wy0 + sy + wall.gh + 46.0,
                x1: cx + cw,
                y1: wy0 + sy + wall.gh + 62.0,
            });
            label(
                out,
                (cx - wx0, sy + wall.gh + 58.0),
                cap,
                (13.0, 400.0, colors::GREY),
                Some("middle"),
            );
            if in_group > 1 {
                let d = [
                    Seg::M(js::r1(s.x0 - wx0), sy + wall.gh + 42.0),
                    Seg::H(js::r1(s.x1 - wx0)),
                ];
                out.list.open(
                    Tag::Path,
                    &[
                        (Attr::D, Val::Path(&d)),
                        (Attr::Stroke, Val::Str("#cfd4db")),
                        (Attr::StrokeWidth, Val::Num(1.5)),
                    ],
                );
                out.list.end();
            }
        }
    }
    if let Some((text, under)) = &wall.none {
        label(out, (16.0, 54.0), text, (14.0, 600.0, colors::INK), None);
        label(out, (16.0, 76.0), under, (13.0, 400.0, colors::GREY), None);
    }
    out.list.end();
}

/// What a tag chip says on click: the kind of event it opens, none for a pass.
fn event_of(kind: RowKind) -> Option<&'static str> {
    match kind {
        RowKind::Passed => None,
        RowKind::Refused => Some("refused"),
        RowKind::Failed | RowKind::Earlier => Some("failed"),
    }
}

/// One tag chip of a row at `(x, ry, w)`, wrapped in its event group when it opens something.
fn draw_chip_tag(
    kind: RowKind,
    g: &Gate,
    (t, said): (&str, &str),
    at: (f64, f64, f64),
    out: &mut Out,
) {
    let (x, ry, w) = at;
    let ev = event_of(kind);
    if let Some(ev) = ev {
        let data = format!("{ev}|{t}|{}", g.id);
        out.list.open(
            Tag::G,
            &[
                (Attr::Class, Val::Str("ev")),
                (Attr::DataEv, Val::Str(&data)),
            ],
        );
        out.list.open(Tag::Title, &[]);
        out.list.content(if ev == "refused" {
            "Open what was refused"
        } else {
            "Open what failed"
        });
        out.list.end();
    }
    let fill = match kind {
        RowKind::Failed => colors::FAIL,
        RowKind::Refused => colors::REF_BG,
        RowKind::Passed | RowKind::Earlier => "#fff",
    };
    let stroke = match kind {
        RowKind::Failed | RowKind::Earlier => colors::FAIL,
        RowKind::Refused => colors::REF,
        RowKind::Passed => colors::PASS,
    };
    out.list.open(
        Tag::Rect,
        &[
            (Attr::X, Val::Num(js::r1(x))),
            (Attr::Y, Val::Num(ry + 1.0)),
            (Attr::Width, Val::Num(js::r1(w))),
            (Attr::Height, Val::Num(20.0)),
            (Attr::Rx, Val::Num(5.0)),
            (Attr::Fill, Val::Str(fill)),
            (Attr::Stroke, Val::Str(stroke)),
            (Attr::StrokeWidth, Val::Num(1.3)),
        ],
    );
    out.list.end();
    let tag_fill = match kind {
        RowKind::Failed => "#fff",
        RowKind::Earlier => colors::FAIL,
        RowKind::Refused => "#8a5300",
        RowKind::Passed => "#0f6f49",
    };
    label(
        out,
        (x + w / 2.0, ry + 15.4),
        said,
        (12.5, 700.0, tag_fill),
        Some("middle"),
    );
    if ev.is_some() {
        out.list.end();
    }
}

/// One row of a hook (the mark, the word, one chip per tag) at height `ry`.
fn draw_row(ctx: &Ctx<'_>, g: &Gate, kind: RowKind, word: &str, ry: f64, out: &mut Out) -> usize {
    let m = ctx.measure;
    let (x0, cy) = (12.0_f64, ry + 11.0);
    match kind {
        RowKind::Failed => tri(&mut out.list, x0 + 6.0, cy, 5.5, colors::FAIL, None),
        RowKind::Earlier => tri(&mut out.list, x0 + 6.0, cy, 5.0, "#fff", Some(colors::FAIL)),
        RowKind::Refused => dia(&mut out.list, x0 + 6.0, cy, 6.0, colors::REF),
        RowKind::Passed => check(&mut out.list, x0, cy, colors::PASS),
    }
    let word_fill = match kind {
        RowKind::Refused => "#9a5d00",
        RowKind::Passed => "#3c7f66",
        RowKind::Failed | RowKind::Earlier => colors::FAIL,
    };
    label(
        out,
        (x0 + 18.0, ry + 15.6),
        word,
        (13.0, 600.0, word_fill),
        None,
    );
    let lead = x0 + 18.0 + tw(m, word, 13.0, 600.0) + 8.0;
    let lines = chip_lines(ctx, &g.rows, g.rows.of(kind), lead);
    let mut y = ry;
    for line in &lines {
        let mut x = lead;
        for (t, chip, w) in line {
            draw_chip_tag(kind, g, (t, chip), (x, y, *w), out);
            x += w + 5.0;
        }
        y += 25.0;
    }
    lines.len()
}

/// The line under a hook's name when it has no rows: where it is set up, and whether it fired (`not fired today`,
/// `fired 3 times` as its transcripts record, `quiet now`).
fn state_line(g: &Gate) -> Option<String> {
    let any = g.worst.is_some() || !g.rows.earlier.is_empty();
    let state = if !g.fired {
        "not fired today".to_string()
    } else if any {
        return None;
    } else {
        match g.fired_n {
            Some(n) if js::feq(n, 1.0) => "fired once".to_string(),
            Some(n) => format!("fired {n} times"),
            None => "quiet now".to_string(),
        }
    };
    Some(if g.source.is_empty() || g.source == "seen firing" {
        state
    } else {
        format!("{} \u{b7} {state}", g.source)
    })
}

/// The inside of a hook at levels 1 and 2: its name, its state and a row for each kind of result it has.
fn draw_full(ctx: &Ctx<'_>, g: &Gate, out: &mut Out) {
    let fill = if g.fired { colors::INK } else { colors::FAINT };
    label(
        out,
        (g.w / 2.0, 23.0),
        &g.name,
        (15.5, 600.0, fill),
        Some("middle"),
    );
    if let Some(line) = state_line(g) {
        label(
            out,
            (g.w / 2.0, 47.0),
            &line,
            (
                13.0,
                400.0,
                if g.fired { colors::GREY } else { colors::FAINT },
            ),
            Some("middle"),
        );
    }
    let mut ry = 33.0;
    for (kind, word) in ROWS {
        if g.rows.of(kind).is_empty() {
            continue;
        }
        let used = draw_row(ctx, g, kind, word, ry, out);
        ry += 25.0 * js::num(used);
    }
}

/// One text of the block, said with the facts it rests on (R-090): the mark of the weakest of them is the text's.
fn say_text(
    out: &mut Out,
    at: (f64, f64),
    style: (f64, f64, &str),
    text: &str,
    under: &[Known<()>],
) {
    out.list.open(
        Tag::Text,
        &[
            (Attr::X, Val::Num(js::r1(at.0))),
            (Attr::Y, Val::Num(js::r1(at.1))),
            (Attr::FontSize, Val::Num(style.0)),
            (Attr::FontWeight, Val::Num(style.1)),
            (Attr::Fill, Val::Str(style.2)),
        ],
    );
    out.list.say(text, under);
    out.list.end();
}

/// The hooks block of the first page: its frame (dashed when the reading is stale or its time is not known), its title
/// with the read time, the refused and failed counts each with its mark, and how old the reading is.
fn draw_block(b: &Block, ctx: &Ctx<'_>, out: &mut Out) {
    let m = ctx.measure;
    out.begin_put(&Put {
        key: "hooks",
        kind: "block",
        x: b.x,
        y: b.y,
        w: b.w,
        h: b.h,
        act: "hooks",
        back: false,
        tip: "Hooks \u{b7} click opens the Hooks view",
    });
    let (stroke, width) = if b.failed > 0 {
        (colors::FAIL, 3.0)
    } else if b.refused > 0 {
        (colors::REF, 2.2)
    } else {
        ("#c5cbd6", 1.4)
    };
    let mut attrs = vec![
        (Attr::Class, Val::Str("hit")),
        (Attr::X, Val::Num(0.0)),
        (Attr::Y, Val::Num(0.0)),
        (Attr::Width, Val::Num(js::r1(b.w))),
        (Attr::Height, Val::Num(b.h)),
        (Attr::Rx, Val::Num(10.0)),
        (Attr::Fill, Val::Str("#fff")),
        (Attr::Stroke, Val::Str(stroke)),
        (Attr::StrokeWidth, Val::Num(width)),
    ];
    if b.stale != Some(false) {
        attrs.push((Attr::StrokeDasharray, Val::Str("5 4")));
    }
    out.list.open(Tag::Rect, &attrs);
    out.list.end();
    let counted = Known::worked_out((), Rule::CountedFromFacts);
    let read_fill = match (b.read.is_known(), b.stale) {
        (false, _) => colors::FAINT,
        (true, Some(true)) => colors::FAIL,
        (true, _) => colors::GREY,
    };
    say_text(
        out,
        (BLOCK_PAD, 28.0),
        (15.0, 600.0, colors::INK),
        &b.title,
        std::slice::from_ref(&b.read),
    );
    let refused = format!("{} refused", b.refused);
    let failed = format!("{} failed", b.failed);
    let rw = tw(m, &refused, 13.0, 400.0);
    let fx = BLOCK_PAD + BLOCK_MARK + rw + BLOCK_GAP;
    dia(&mut out.list, BLOCK_PAD + 6.0, 47.0, 6.0, colors::REF);
    tri(&mut out.list, fx + 6.0, 47.0, 5.5, colors::FAIL, None);
    for (x, text, w) in [
        (BLOCK_PAD + BLOCK_MARK, &refused, rw),
        (fx + BLOCK_MARK, &failed, tw(m, &failed, 13.0, 400.0)),
    ] {
        say_text(
            out,
            (x, 52.0),
            (13.0, 400.0, colors::INK),
            text,
            std::slice::from_ref(&counted),
        );
        let d = [Seg::M(js::r1(x), 56.0), Seg::H(js::r1(x + w))];
        out.list.open(
            Tag::Path,
            &[
                (Attr::D, Val::Path(&d)),
                (Attr::Stroke, Val::Str(colors::LINE)),
                (Attr::StrokeWidth, Val::Num(1.2)),
                (Attr::StrokeDasharray, Val::Str("3 3")),
            ],
        );
        out.list.end();
    }
    say_text(
        out,
        (BLOCK_PAD, 74.0),
        (13.0, 400.0, read_fill),
        &b.age_text,
        &b.age_under,
    );
    out.list.end();
    out.keep.push(Bounds {
        x0: b.x,
        y0: b.y,
        x1: b.x + b.w,
        y1: b.y + b.h,
    });
    out.boxes.push(HitBox {
        kind: BoxKind::Hook,
        id: "hooks".to_string(),
        tag: String::new(),
        tags: b.tags.clone(),
        at: Bounds {
            x0: b.x,
            y0: b.y,
            x1: b.x + b.w,
            y1: b.y + b.h,
        },
    });
}

/// The wall and each hook drawn (`wall`, `h:` nodes), the heading and captions into `keep`, hooks into `boxes`; at
/// level 0 the one hooks block instead.
pub fn draw_wall(ctx: &Ctx<'_>, wall: &Wall, out: &mut Out) {
    if !wall.on {
        return;
    }
    if let Some(b) = &wall.block {
        draw_block(b, ctx, out);
        return;
    }
    draw_frame(ctx, wall, out);
    for g in &wall.gates {
        let (stroke, width) = match g.worst {
            Some(HookResult::Failed) => (colors::FAIL, 3.0),
            Some(HookResult::Refused) => (colors::REF, 2.2),
            Some(HookResult::Passed) => (colors::PASS, 1.6),
            None => ("#c3c9d2", 1.6),
        };
        let cap = wall.groups.get(g.group).map_or("", String::as_str);
        let tip = if g.source.is_empty() {
            format!(
                "{} \u{b7} {}{}",
                g.name, cap, " · click opens it at the side"
            )
        } else {
            format!(
                "{} \u{b7} {} \u{b7} {}{}",
                g.name, cap, g.source, " · click opens it at the side"
            )
        };
        let act = format!("h:{}", g.id);
        out.begin_put(&Put {
            key: &format!("h:{}", g.id),
            kind: "gate",
            x: g.x,
            y: g.y,
            w: g.w,
            h: wall.gh,
            act: &act,
            back: false,
            tip: &tip,
        });
        let mut attrs = vec![
            (Attr::Class, Val::Str("hit")),
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(0.0)),
            (Attr::Width, Val::Num(js::r1(g.w))),
            (Attr::Height, Val::Num(wall.gh)),
            (Attr::Rx, Val::Num(9.0)),
            (
                Attr::Fill,
                Val::Str(if g.fired { "#fff" } else { colors::SOFTER }),
            ),
            (Attr::Stroke, Val::Str(stroke)),
            (Attr::StrokeWidth, Val::Num(width)),
        ];
        if !g.fired {
            attrs.push((Attr::StrokeDasharray, Val::Str("5 4")));
        }
        out.list.open(Tag::Rect, &attrs);
        out.list.end();
        draw_full(ctx, g, out);
        out.list.end();
        let tags = uniq(
            [
                &g.rows.failed,
                &g.rows.refused,
                &g.rows.passed,
                &g.rows.earlier,
            ]
            .into_iter()
            .flatten()
            .cloned()
            .collect(),
        );
        out.boxes.push(HitBox {
            kind: BoxKind::Hook,
            id: g.id.clone(),
            tag: String::new(),
            tags,
            at: Bounds {
                x0: g.x,
                y0: g.y,
                x1: g.x + g.w,
                y1: g.y + wall.gh,
            },
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::SourceReading;
    use crate::layout::input::{Config, Day, FileFacts, Mark, State};
    use crate::layout::text::ApproxMeasure;
    use truth::{Basis, Place};

    fn read_place(at_ms: f64) -> Place {
        Place::Read {
            source: HOOKS_SOURCE.into(),
            at_ms,
        }
    }

    /// The block at minute 100, read at `read_at`, its limit `limit` minutes (worked out from two reads) or not known.
    fn block_with(
        read_at: Option<Known<f64>>,
        limit: Option<f64>,
        marks: &[(&str, &str)],
    ) -> Result<Block, String> {
        let day = Day::default();
        let state = State {
            marks: marks
                .iter()
                .map(|(tag, result)| Mark {
                    tag: (*tag).into(),
                    part: "hook:x".into(),
                    result: (*result).into(),
                })
                .collect(),
            ..State::default()
        };
        let cfg = Config {
            now: 100.0,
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
        let readings = Readings {
            sources: read_at
                .map(|at| SourceReading {
                    source: HOOKS_SOURCE.into(),
                    clock: "20:02".into(),
                    read_at: at,
                    limit: limit.map_or_else(
                        || Known::not_known(Why::NoRecord),
                        |l| Known::worked_out(l, Rule::CountedFromFacts),
                    ),
                    limit_reads: limit
                        .map(|l| {
                            vec![
                                Known::recorded((), read_place(0.0)),
                                Known::recorded((), read_place(l * 60_000.0)),
                            ]
                        })
                        .unwrap_or_default(),
                })
                .into_iter()
                .collect(),
        };
        let mut wall = Wall {
            y_wall: 300.0,
            ..Wall::default()
        };
        place_block(&ctx, &readings, &mut wall);
        wall.block.ok_or_else(|| "no block was placed".to_string())
    }

    fn block_of(read_at: Option<Known<f64>>, marks: &[(&str, &str)]) -> Result<Block, String> {
        block_with(read_at, Some(15.0), marks)
    }

    fn at(minute: f64) -> Known<f64> {
        Known::recorded(minute, read_place(0.0))
    }

    #[test]
    fn the_block_says_when_it_was_read_and_counts_refused_and_failed() -> Result<(), String> {
        let b = block_of(
            Some(at(95.0)),
            &[
                ("A", "refused"),
                ("B", "failed"),
                ("A", "refused"),
                ("C", "passed"),
            ],
        )?;
        assert_eq!(b.title, "Hooks, read 20:02");
        assert_eq!((b.refused, b.failed), (2, 1));
        assert_eq!(b.age, Some(5.0));
        assert_eq!(b.stale, Some(false));
        assert_eq!(b.age_text, "read 5 min ago");
        assert!(b.read.is_known());
        assert!((b.x + b.w / 2.0).abs() < 0.1, "centred under the tree");
        Ok(())
    }

    #[test]
    fn a_reading_past_its_limit_is_stale_and_says_so_with_the_unit() -> Result<(), String> {
        let b = block_of(Some(at(60.0)), &[])?;
        assert_eq!(b.stale, Some(true));
        assert_eq!(b.age_text, "stale: read 40 min ago, limit 15 min");
        assert_eq!((b.refused, b.failed), (0, 0));
        // the line rests on the read, the worked-out limit and the two reads under it
        assert_eq!(b.age_under.len(), 4);
        assert_eq!(truth::weakest(&b.age_under), Basis::WorkedOut);
        Ok(())
    }

    #[test]
    fn a_limit_under_a_minute_is_written_in_seconds_never_as_zero() -> Result<(), String> {
        // B12: the limit was 0.25 min printed "limit 0" and every read was stale
        let fresh = block_with(Some(at(100.0 - 12.0 / 60.0)), Some(0.25), &[])?;
        assert_eq!(fresh.stale, Some(false));
        assert_eq!(fresh.age_text, "read 12 s ago");
        let late = block_with(Some(at(98.0)), Some(0.25), &[])?;
        assert_eq!(late.stale, Some(true));
        assert_eq!(late.age_text, "stale: read 2 min ago, limit 15 s");
        let later = block_with(Some(at(90.0)), Some(0.25), &[])?;
        assert_eq!(later.age_text, "stale: read 10 min ago, limit 15 s");
        // words that would read as equal ("3 min" and "3 min") are given in seconds
        let close = block_with(Some(at(100.0 - 3.3)), Some(3.1), &[])?;
        assert_eq!(close.stale, Some(true));
        assert_eq!(close.age_text, "stale: read 198 s ago, limit 186 s");
        Ok(())
    }

    #[test]
    fn with_its_limit_not_known_the_block_says_the_age_and_neither_stale_nor_fresh()
    -> Result<(), String> {
        let b = block_with(Some(at(80.0)), None, &[])?;
        assert_eq!(b.stale, None);
        assert_eq!(b.age_text, "read 20 min ago");
        assert_eq!(b.age_under, vec![b.read.clone()]);
        Ok(())
    }

    #[test]
    fn a_read_time_nobody_gave_is_drawn_as_not_known_never_as_fresh() -> Result<(), String> {
        for given in [None, Some(Known::not_known(Why::NoRecord))] {
            let b = block_of(given, &[])?;
            assert_eq!(b.title, "Hooks, read time not known");
            assert_eq!(b.age_text, "age not known");
            assert_eq!((b.age, b.stale), (None, None));
            assert!(!b.read.is_known());
        }
        Ok(())
    }
}
