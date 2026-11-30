//! The hooks (draw.js "hooks" and "the hooks, drawn"): the five groups in order, each hook's rows of tags (failed,
//! refused, let through, failed earlier), its width kept from frame to frame (`cfg.mem`), the wrapping of the hooks into
//! rows no wider than `maxW - 32`, which session draws a line to which hook, the anchors of hooks and sessions, and the
//! wall drawn with its heading and captions (`keep`).

use super::error::LayoutError;
use super::input::Memory;
use super::tree::Tree;
use super::{Ctx, Out};

/// One group of hooks under a caption.
#[derive(Debug, Clone, Copy)]
pub struct HookGroup {
    pub cap: &'static str,
    pub hooks: &'static [&'static str],
}

/// `GROUPS` of draw.js.
pub const GROUPS: [HookGroup; 5] = [
    HookGroup {
        cap: "when a session starts",
        hooks: &["hook:library-start"],
    },
    HookGroup {
        cap: "the session\u{2019}s window",
        hooks: &["hook:window-ceiling"],
    },
    HookGroup {
        cap: "when a helper starts",
        hooks: &[
            "hook:tier-hook",
            "hook:plan-gate",
            "hook:count-gate",
            "hook:fanout-gate",
            "hook:creep-gate",
        ],
    },
    HookGroup {
        cap: "writes to the record",
        hooks: &["hook:record-guard", "hook:journal-watch"],
    },
    HookGroup {
        cap: "what reaches you",
        hooks: &["hook:owner-report"],
    },
];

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
}

/// One hook on the wall (`gates[h]`).
#[derive(Debug, Clone, Default)]
pub struct Gate {
    pub id: String,
    pub name: String,
    /// Index into `GROUPS`.
    pub group: usize,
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
    /// `COMPACT`: level 0.
    pub compact: bool,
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

/// The hooks section up to the anchors: rows, widths (kept in `mem`), wrapping, hook lines, `anchors.hook` and
/// `anchors.sess`. Writes each session's `hook_res`.
pub fn lay_wall(
    _ctx: &Ctx<'_>,
    _tree: &mut Tree,
    _mem: &mut Memory,
    _out: &mut Out,
) -> Result<Wall, LayoutError> {
    Ok(Wall::default())
}

/// The hooks left to right, a new row when the next would pass `max_w` (`WALLMAX`); centres each row.
pub fn wrap_rows(_wall: &mut Wall, _max_w: f64) {}

/// The wall and each hook drawn (`wall`, `h:` nodes), the heading and captions into `keep`, hooks into `boxes`.
pub fn draw_wall(_ctx: &Ctx<'_>, _wall: &Wall, _out: &mut Out) {}
