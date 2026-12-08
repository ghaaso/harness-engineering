//! The page's state and its input rules (`app.js`: the closure's variables, the wheel listener with its 620 ms lock, the
//! drag that becomes a box after 6 px, the click on the picture, the keys and the order Esc closes things in, `render`'s
//! configuration for the layout and its fall-back when the open session is missing). One [`Page`] lives in the glue;
//! every pointer or key event is one call into it (FM-15).
//!
//! Part of unit `l2-logic-views`: these rules have no callable oracle of their own; the views oracle fires the page's own
//! listeners (`oracle/views.json`, the click and key cases), and the behaviour groups of `shoot.mjs` (FM-01.picture) run
//! through the glue.

use std::collections::BTreeMap;

use crate::layout::boxes::BoxId;
use crate::layout::hits::{Bounds, BoxKind, HitBox};
use crate::layout::input::{Config, Level, Session, SessionState};
use crate::layout::js;
use crate::logic::aim::{self, BoxPick};
use crate::logic::calls::Calls;
use crate::logic::camera::{Cam, max_width, pic_pt};
use crate::logic::clock::{Clock, Saved};
use crate::logic::query::{self, Answer};
use crate::logic::views::{
    Effect, HIDE_MS, HINT_EVERY_MS, NO_SESSION_IN_BOX, NOW_LAYER, OpenedBoxes, PageName,
    REASON_EVERY_LAYER, REASON_FEWEST_LAYERS, Switch, View,
};
use truth::{Known, Status};

/// A point far off the picture: where `+` aims with no cursor on it.
const OFF_PICTURE: [f64; 2] = [-1.0e6, -1.0e6];
/// `playFrom` plays at 10x at least.
const MIN_PLAY_FROM_SPEED: f64 = 10.0;
/// The clock's rate is the speed over this (minutes of the day per wall-clock millisecond).
const MS_PER_MINUTE: f64 = 60_000.0;

/// The wheel is ignored this long after a step (`wheelLock = t + 620`).
pub const WHEEL_LOCK_MS: f64 = 620.0;
/// A wheel turn smaller than this does nothing.
pub const WHEEL_MIN_DELTA: f64 = 4.0;
/// A click right after a drag is ignored this long.
pub const SKIP_CLICK_MS: f64 = 300.0;

/// A focused box moves this far (picture px) for one arrow key (N12).
pub const NUDGE_PX: f64 = 8.0;
/// A box's place is kept only within this distance of where the layout put it (picture px).
pub const MAX_PLACE_PX: f64 = 20_000.0;
/// At most this many places are kept; the settings file stays small (FM-33).
pub const MAX_PLACES: usize = 2_000;
/// What the page says when nothing waits for him and every status is known.
pub const NOTHING_WAITS: &str = "Nothing waits for you.";

/// A press that may become a dragged box (`drag`), screen px.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Drag {
    pub x: f64,
    pub y: f64,
    pub x1: f64,
    pub y1: f64,
    pub on: bool,
}

/// The keys the page acts on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Escape,
    Slash,
    Plus,
    Minus,
    Space,
    Right,
    Left,
    Up,
    Down,
    /// `n`: the next box that waits for him (I8).
    NextWait,
    /// `p`: the previous box that waits for him (I8).
    PrevWait,
    Other,
}

/// What is open on the page outside the picture, for Esc's order: the sheet, then the jump box, then (when not typing)
/// the newest side pane that is not kept, then one view wider.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Overlays {
    pub sheet_open: bool,
    pub jump_open: bool,
    pub typing: bool,
    pub unkept_pane: bool,
}

/// What a key did.
#[derive(Debug, Clone, PartialEq)]
pub enum KeyOutcome {
    Nothing,
    CloseSheet,
    CloseJump,
    ClosePane,
    OpenJump,
    /// The box with this id takes the keyboard focus (and the glue puts the element's focus on it).
    Focus(String),
    Steps(Vec<Effect>),
}

/// A press that landed on a box: while it is held, the box follows the pointer (his point 5).
#[derive(Debug, Clone, PartialEq)]
pub struct Grab {
    /// The box (its root session's id).
    pub id: String,
    /// Where the pointer went down, screen px relative to the picture.
    pub press: [f64; 2],
    /// The same point in picture px.
    pub press_pic: [f64; 2],
    /// The box's place when it was pressed.
    pub from: [f64; 2],
    /// The pointer has gone [`aim::DRAG_START_PX`] away: it is a move, not a click.
    pub moved: bool,
    /// Where the box was drawn when it was pressed.
    pub at: Bounds,
    /// The other session boxes as they stood then: a box in the way is pushed from where it stood, each frame anew.
    pub stood: Vec<Stood>,
    /// The boxes that cannot be given a place (hooks): the held box goes round them.
    pub fixed: Vec<Bounds>,
    /// The place the pointer last asked for.
    pub want: [f64; 2],
}

/// A session box as it stood when another was picked up: where it was drawn, and its place then.
#[derive(Debug, Clone, PartialEq)]
pub struct Stood {
    pub id: String,
    pub at: Bounds,
    pub place: [f64; 2],
}

/// The room left between a box and the one it pushed aside (picture px).
pub const PUSH_GAP: f64 = 8.0;

fn shifted(b: &Bounds, d: [f64; 2]) -> Bounds {
    Bounds {
        x0: b.x0 + d[0],
        y0: b.y0 + d[1],
        x1: b.x1 + d[0],
        y1: b.y1 + d[1],
    }
}

fn overlap(a: &Bounds, b: &Bounds) -> bool {
    a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1
}

/// The shortest move that takes `a` off `b` with [`PUSH_GAP`] between them: left, right, up or down. `None` when they
/// do not overlap.
fn way_off(a: &Bounds, b: &Bounds) -> Option<[f64; 2]> {
    if !overlap(a, b) {
        return None;
    }
    let ways = [
        [b.x0 - PUSH_GAP - a.x1, 0.0],
        [b.x1 + PUSH_GAP - a.x0, 0.0],
        [0.0, b.y0 - PUSH_GAP - a.y1],
        [0.0, b.y1 + PUSH_GAP - a.y0],
    ];
    ways.into_iter()
        .min_by(|p, q| (p[0].abs() + p[1].abs()).total_cmp(&(q[0].abs() + q[1].abs())))
}

/// The shortest straight move (left, right, up or down) that takes `a` off `pusher` and leaves it clear of every box
/// in `placed`, with [`PUSH_GAP`] between. A way that meets a placed box goes on past it, so every way ends clear.
fn clear_way(a: &Bounds, pusher: &Bounds, placed: &[Bounds]) -> [f64; 2] {
    // how far `a` goes one way to be clear of `b`
    let past = |b: &Bounds, way: usize| match way {
        0 => a.x1 - b.x0 + PUSH_GAP,
        1 => b.x1 + PUSH_GAP - a.x0,
        2 => a.y1 - b.y0 + PUSH_GAP,
        _ => b.y1 + PUSH_GAP - a.y0,
    };
    let step = |way: usize, far: f64| match way {
        0 => [-far, 0.0],
        1 => [far, 0.0],
        2 => [0.0, -far],
        _ => [0.0, far],
    };
    let mut best: Option<(f64, [f64; 2])> = None;
    for way in 0..4_usize {
        let mut far = past(pusher, way);
        let mut clear = false;
        for _ in 0..=placed.len() {
            let at = shifted(a, step(way, far));
            match placed.iter().find(|p| overlap(&at, p)) {
                Some(p) => far = js::max(far, past(p, way)) + 0.01,
                None => {
                    clear = true;
                    break;
                }
            }
        }
        if clear && best.is_none_or(|(least, _)| far < least) {
            best = Some((far, step(way, far)));
        }
    }
    best.map_or_else(|| step(3, past(pusher, 3)), |(_, d)| d)
}

/// Where a drag puts the boxes (the owner, 2026-12-03: "if the move doesn't fit, it pushes the other node and makes
/// space for it instead of overlapping"). The held box goes where the hand asks (`want`, its place). A session box in
/// its way is pushed aside by the shortest way, and pushes the next in turn; every box is pushed from where it stood
/// when the held one was picked up, so it comes back when the hand moves on. The picture has no wall: the held box
/// goes anywhere, left of and above what the layout drew too, and the picture grows to hold it (the owner, tt2-0011:
/// "they are limited in a space i cant drag wherever tf i want"). A box that cannot be given a place (`fixed`: hooks,
/// folds, labels) is passed over while the box is held (`soft`) and puts it off itself only where it is let go.
/// Returns the place of every box named.
#[must_use]
pub fn drag_places(g: &Grab, want: [f64; 2], soft: bool) -> Vec<(String, [f64; 2])> {
    let base = shifted(&g.at, [-g.from[0], -g.from[1]]);
    let mut held = shifted(&base, want);
    if !soft {
        for f in &g.fixed {
            if let Some(d) = way_off(&held, f) {
                held = shifted(&held, d);
            }
        }
    }
    // The boxes in the way. Each is moved once: by the shortest straight way that leaves it clear of the box that
    // pushed it and of every box already placed (the held one, those that cannot move, those moved before it). It is
    // then placed itself and pushes what it now lies on. So no box is moved twice, none ends on another, and it ends.
    let mut rects: Vec<Bounds> = g.stood.iter().map(|s| s.at).collect();
    let mut placed: Vec<Bounds> = std::iter::once(held)
        .chain(g.fixed.iter().copied())
        .collect();
    let mut done = vec![false; rects.len()];
    let mut queue: std::collections::VecDeque<Bounds> = std::collections::VecDeque::from([held]);
    while let Some(pusher) = queue.pop_front() {
        for (r, moved) in rects.iter_mut().zip(done.iter_mut()) {
            if *moved || !overlap(r, &pusher) {
                continue;
            }
            *r = shifted(r, clear_way(r, &pusher, &placed));
            *moved = true;
            placed.push(*r);
            queue.push_back(*r);
        }
    }
    let mut out = vec![(g.id.clone(), [held.x0 - base.x0, held.y0 - base.y0])];
    for (s, r) in g.stood.iter().zip(&rects) {
        out.push((
            s.id.clone(),
            [s.place[0] + (r.x0 - s.at.x0), s.place[1] + (r.y0 - s.at.y0)],
        ));
    }
    out
}

/// The page: what the closure of `app.js` keeps between frames, without the DOM.
#[derive(Debug, Clone, Default)]
pub struct Page {
    pub view: View,
    pub clock: Clock,
    pub calls: Calls,
    pub sessions: Vec<Session>,
    /// The boxes of the picture on show (`R.boxes`) and its camera (`curCam`).
    pub boxes: Vec<HitBox>,
    pub cam: Option<Cam>,
    pub jump: bool,
    pub dirty: bool,
    pub instant_next: bool,
    pub hide_until: f64,
    pub version: u64,
    pub wheel_lock: f64,
    pub hint_at: f64,
    pub drag: Option<Drag>,
    /// The box under a press, while the button is down.
    pub grab: Option<Grab>,
    /// Where he put each box, by box id: how far from where the layout drew it (picture px). Kept across a refresh and
    /// a change of view (the page lives on), and across a restart through [`Page::places_text`] (FM-33).
    pub places: BTreeMap<String, [f64; 2]>,
    /// The boxes opened in place, from the top (R-093): not part of the view, so a view change does not close them.
    pub opened: OpenedBoxes,
    /// `places` changed since the glue last took it to the settings file.
    pub places_dirty: bool,
    /// The box that has the keyboard focus.
    pub focus: Option<String>,
    /// The boxes whose status is known to be "waits for you", in the order of the day's sessions.
    pub waiting: Vec<String>,
    /// How many sessions' status is not known (so "nothing waits" is never said over a gap).
    pub status_unknown: usize,
    pub skip_click: f64,
    pub mouse: Option<[f64; 2]>,
    /// A hook he jumped to and until when its ring shows (wall-clock ms).
    pub flash: Option<(String, f64)>,
    pub answered: BTreeMap<String, Answer>,
    pub stopped: BTreeMap<String, f64>,
    /// Now's layer he chose (R-095); 0 until he chooses: Now opens at [`NOW_LAYER`].
    pub layer: u32,
    /// How many layers the last picture of Now had (its header's `of`); 0 until one is drawn.
    pub layers_of: u32,
}

impl Page {
    /// What the page does with the effects of a step: a redraw sets the flags (and a jump hides the arrows for
    /// [`HIDE_MS`]), a hint comes at most once in [`HINT_EVERY_MS`] (`hint`).
    fn settle(&mut self, effects: Vec<Effect>, now_ms: f64) -> Vec<Effect> {
        let mut out = Vec::with_capacity(effects.len());
        for e in effects {
            match e {
                Effect::Redraw { jump } => {
                    self.dirty = true;
                    if jump {
                        self.jump = true;
                        self.hide_until = now_ms + HIDE_MS;
                    }
                    out.push(Effect::Redraw { jump });
                }
                Effect::Hint(_) if now_ms < self.hint_at => {}
                Effect::Hint(text) => {
                    self.hint_at = now_ms + HINT_EVERY_MS;
                    out.push(Effect::Hint(text));
                }
                Effect::PlayFrom(t) if !self.clock.live => {
                    self.play_from(t);
                    self.hide_until = now_ms + HIDE_MS;
                    out.push(Effect::Redraw { jump: true });
                }
                other => out.push(other),
            }
        }
        out
    }

    /// `playFrom(t)` in a replay: History (Now's minute, speed and play saved, the minute at the end), then the minute `t`
    /// inside the replay at 10x at least, playing. A live page leaves it to `Clock::play_from` (the glue gets the effect).
    fn play_from(&mut self, t: f64) {
        if self.view.page != PageName::History {
            self.clock.saved = Some(Saved {
                m: self.clock.m,
                playing: self.clock.playing,
                speed: self.clock.speed,
            });
            self.clock.playing = false;
            self.clock.follow = false;
            self.clock.m = self.clock.t1;
            if self.view.level != Level::Files {
                self.view.sel.clear();
            }
            self.view.page = PageName::History;
            self.instant_next = true;
        }
        self.clock.m = js::min(js::max(t, self.clock.t0), self.clock.t1);
        if self.clock.speed < MIN_PLAY_FROM_SPEED {
            self.clock.speed = MIN_PLAY_FROM_SPEED;
            self.clock.rate = MIN_PLAY_FROM_SPEED / MS_PER_MINUTE;
        }
        self.clock.playing = true;
        self.dirty = true;
        self.jump = true;
    }

    /// The tags at a point (`aim`); none while no picture is on show. `client` is relative to the picture's top left, so
    /// the glue subtracts the picture's own corner.
    fn aim_at(&self, client: [f64; 2]) -> Vec<String> {
        self.cam.as_ref().map_or_else(Vec::new, |cam| {
            aim::aim(pic_pt(client, [0.0, 0.0], cam), &self.boxes)
        })
    }

    fn zoom(&mut self, client: [f64; 2], now_ms: f64) -> Vec<Effect> {
        let aimed = self.aim_at(client);
        let e = self
            .view
            .zoom_in(Some(&aimed), &self.sessions, self.clock.m);
        self.settle(e, now_ms)
    }

    /// Wider: one view back, or the reason where there is none (Esc, `-`, the wheel out, the Wider button).
    pub fn wider(&mut self, now_ms: f64) -> Vec<Effect> {
        let e = self.view.wider_step(&self.sessions, self.clock.m);
        self.settle(e, now_ms)
    }

    /// The one step button: where it goes from here, or a visible reason (R-094).
    pub fn narrower(&mut self, now_ms: f64) -> Vec<Effect> {
        let e = self.view.step(&self.sessions, self.clock.m);
        self.settle(e, now_ms)
    }

    /// A click on a box's chevron: opens it in place or closes it with what is opened below it (the view is kept).
    pub fn on_chevron(&mut self, id: &str, has_children: bool, now_ms: f64) -> Vec<Effect> {
        let e = self.opened.chevron(&BoxId(id.to_owned()), has_children);
        self.settle(e, now_ms)
    }

    /// Whether the wheel, `+` and `-` change Now's layers: on Now's first page (R-095; pictures 12 and 13). Elsewhere
    /// they change the view as before; the other views are reached from a session's page and by the step buttons.
    #[must_use]
    pub fn on_layers(&self) -> bool {
        self.view.page == PageName::Now && self.view.level == Level::All
    }

    /// Now's layer on show: his choice, else [`NOW_LAYER`], within the layers the last picture had.
    #[must_use]
    pub fn layer_on_show(&self) -> u32 {
        let l = if self.layer == 0 {
            NOW_LAYER
        } else {
            self.layer
        };
        if self.layers_of == 0 {
            l.max(1)
        } else {
            l.clamp(1, self.layers_of)
        }
    }

    /// The layers the last picture of Now had; a picture that was not Now's layered tree (0) changes nothing.
    pub const fn set_layers(&mut self, of: u32) {
        if of > 0 {
            self.layers_of = of;
        }
    }

    /// One layer more (the wheel out, `+`, a fold) or fewer (the wheel in, `-`), or the reason where there is none.
    pub fn layer_step(&mut self, more: bool, now_ms: f64) -> Vec<Effect> {
        let at = self.layer_on_show();
        let top = if self.layers_of == 0 {
            u32::MAX
        } else {
            self.layers_of
        };
        let to = if more {
            at.saturating_add(1)
        } else {
            at.saturating_sub(1)
        };
        if to < 1 {
            return vec![Effect::Toast(REASON_FEWEST_LAYERS.to_owned())];
        }
        if to > top {
            return vec![Effect::Toast(REASON_EVERY_LAYER.to_owned())];
        }
        self.layer = to;
        self.settle(vec![Effect::Redraw { jump: false }], now_ms)
    }

    /// The wheel at a point (relative to the picture's top left). `scrollable`: the picture is larger than the stage, so
    /// the wheel scrolls (unless Ctrl) and this does nothing, not even taking the lock.
    pub fn on_wheel(
        &mut self,
        now_ms: f64,
        delta_y: f64,
        ctrl: bool,
        client: [f64; 2],
        scrollable: bool,
    ) -> Vec<Effect> {
        if scrollable && !ctrl {
            return Vec::new();
        }
        if now_ms < self.wheel_lock || delta_y.abs() < WHEEL_MIN_DELTA {
            return Vec::new();
        }
        self.wheel_lock = now_ms + WHEEL_LOCK_MS;
        if self.on_layers() {
            // out shows more of the trees, in fewer (the owner, 8 December: "zooming out ... the tree would just get bigger")
            return self.layer_step(delta_y > 0.0, now_ms);
        }
        if delta_y < 0.0 {
            self.zoom(client, now_ms)
        } else {
            self.wider(now_ms)
        }
    }

    /// A key; `+` follows the cursor as the wheel does (off the picture it is at nothing).
    pub fn on_key(&mut self, key: Key, open: Overlays, now_ms: f64) -> KeyOutcome {
        if key == Key::Escape {
            if open.sheet_open {
                return KeyOutcome::CloseSheet;
            }
            if open.jump_open {
                return KeyOutcome::CloseJump;
            }
            if open.typing {
                return KeyOutcome::Nothing;
            }
            if open.unkept_pane {
                return KeyOutcome::ClosePane;
            }
            return KeyOutcome::Steps(self.wider(now_ms));
        }
        if open.typing {
            return KeyOutcome::Nothing;
        }
        if let (Some(focus), Some(d)) = (self.focus.clone(), nudge_of(key)) {
            // the page keys a box as `s:<tag>`; a place is kept by the layout's own id for it
            let id = self.place_id(&focus);
            let at = self.places.get(&id).copied().unwrap_or_default();
            let to = self.held_place(&id, [at[0] + d[0], at[1] + d[1]]);
            if (to[0] - at[0]).abs() > f64::EPSILON || (to[1] - at[1]).abs() > f64::EPSILON {
                self.put_place(&id, to);
                self.places_dirty = true;
                self.dirty = true;
            }
            return KeyOutcome::Steps(vec![Effect::Redraw { jump: false }]);
        }
        match key {
            Key::NextWait => self.step_wait(true, now_ms),
            Key::PrevWait => self.step_wait(false, now_ms),
            Key::Slash => KeyOutcome::OpenJump,
            Key::Plus if self.on_layers() => KeyOutcome::Steps(self.layer_step(true, now_ms)),
            Key::Minus if self.on_layers() => KeyOutcome::Steps(self.layer_step(false, now_ms)),
            Key::Plus => {
                let at = self.mouse.unwrap_or(OFF_PICTURE);
                KeyOutcome::Steps(self.zoom(at, now_ms))
            }
            Key::Minus => KeyOutcome::Steps(self.wider(now_ms)),
            Key::Space if !self.clock.follow => {
                self.clock.playing = !self.clock.playing;
                KeyOutcome::Steps(Vec::new())
            }
            Key::Right if !self.clock.follow => {
                self.clock.m = js::min(self.clock.t1, self.clock.m + 1.0);
                self.dirty = true;
                KeyOutcome::Steps(vec![Effect::Redraw { jump: false }])
            }
            Key::Left if !self.clock.follow => {
                self.clock.m = js::max(self.clock.t0, self.clock.m - 1.0);
                self.dirty = true;
                KeyOutcome::Steps(vec![Effect::Redraw { jump: false }])
            }
            _ => KeyOutcome::Nothing,
        }
    }

    /// `n` and `p`: the focus goes to the next (previous) box that waits for him, round the list; with none waiting the
    /// page says so, or says that some statuses are not known (never "nothing waits" over a gap).
    fn step_wait(&mut self, forward: bool, now_ms: f64) -> KeyOutcome {
        let n = self.waiting.len();
        if n == 0 {
            let text = if self.status_unknown > 0 {
                format!(
                    "Nothing is known to wait for you; the status of {} sessions is not known.",
                    self.status_unknown
                )
            } else {
                NOTHING_WAITS.to_owned()
            };
            return KeyOutcome::Steps(self.settle(vec![Effect::Hint(text)], now_ms));
        }
        let at = self
            .focus
            .as_ref()
            .and_then(|f| self.waiting.iter().position(|w| w == f));
        let last = n.saturating_sub(1);
        let next = match (at, forward) {
            (None, true) => 0,
            (None, false) => last,
            (Some(i), true) if i >= last => 0,
            (Some(i), true) => i.saturating_add(1),
            (Some(0), false) => last,
            (Some(i), false) => i.saturating_sub(1),
        };
        let Some(id) = self.waiting.get(next).cloned() else {
            return KeyOutcome::Nothing;
        };
        self.focus = Some(id.clone());
        KeyOutcome::Focus(id)
    }

    /// Which boxes wait for him, from the sessions' statuses at the minute on show: only a status that is known as
    /// "waits for you" counts; a status that is not known is counted apart and never taken for a wait.
    pub fn set_waiting(&mut self, states: &[SessionState]) {
        self.set_waiting_and_stopped(states, &[]);
    }

    /// As [`Self::set_waiting`], and a session whose word is "stopped with no report" (its id is in `stopped`) is one
    /// that needs him too: `n` and `p` stop at it as they do at a session that asks him (picture 09).
    pub fn set_waiting_and_stopped(&mut self, states: &[SessionState], stopped: &[String]) {
        self.waiting.clear();
        self.status_unknown = 0;
        for st in states {
            if stopped.contains(&st.id) {
                self.waiting.push(st.id.clone());
                continue;
            }
            match &st.status {
                Known::Recorded {
                    value: Status::WaitsForYou,
                    ..
                }
                | Known::WorkedOut {
                    value: Status::WaitsForYou,
                    ..
                } => self.waiting.push(st.id.clone()),
                Known::NotKnown { .. } => {
                    self.status_unknown = self.status_unknown.saturating_add(1)
                }
                _ => {}
            }
        }
    }

    /// The id a place is kept under for the box the page keys as `key` (`s:<tag>` or the layout's own id).
    fn place_id(&self, key: &str) -> String {
        self.boxes
            .iter()
            .find(|b| {
                b.kind == BoxKind::Session
                    && (b.id == key || key.strip_prefix("s:").is_some_and(|t| t == b.tag))
            })
            .map_or_else(|| key.to_owned(), |b| b.id.clone())
    }

    /// Where a box may be put (R-013, his point 5): `want` is the offset he asked for, anywhere (the picture grows to
    /// hold it); the box is held off every other box it did not already lie on. When the whole move
    /// does not fit it slides along one axis, else stays where it is. A box the page does not know is not held.
    fn held_place(&self, id: &str, want: [f64; 2]) -> [f64; 2] {
        let cur = self.places.get(id).copied().unwrap_or_default();
        let Some(me) = self
            .boxes
            .iter()
            .find(|b| b.kind == BoxKind::Session && b.id == id)
        else {
            return want;
        };
        // where the layout drew it, before any place
        let base = Bounds {
            x0: me.at.x0 - cur[0],
            y0: me.at.y0 - cur[1],
            x1: me.at.x1 - cur[0],
            y1: me.at.y1 - cur[1],
        };
        let others: Vec<&Bounds> = self
            .boxes
            .iter()
            .filter(|b| !std::ptr::eq(*b, me) && b.id != me.id)
            .map(|b| &b.at)
            .collect();
        let free = |p: [f64; 2]| {
            let r = Bounds {
                x0: base.x0 + p[0],
                y0: base.y0 + p[1],
                x1: base.x1 + p[0],
                y1: base.y1 + p[1],
            };
            others
                .iter()
                .all(|o| covered(&r, o) <= MOST_COVERED || covered(&base, o) > MOST_COVERED)
        };
        // how far he can go towards `to` before the first thing in the way (a box is not jumped over): walked in 64ths
        let toward = |to: [f64; 2]| {
            (1..=64_u8)
                .map(|i| f64::from(i) / 64.0)
                .map(|t| [cur[0] + (to[0] - cur[0]) * t, cur[1] + (to[1] - cur[1]) * t])
                .take_while(|p| free(*p))
                .last()
                .unwrap_or(cur)
        };
        // whole, or slid along an axis; the one that gets furthest the way he asked
        let ask = [want[0] - cur[0], want[1] - cur[1]];
        [want, [want[0], cur[1]], [cur[0], want[1]]]
            .into_iter()
            .map(toward)
            .max_by(|p, q| {
                let gain = |r: &[f64; 2]| (r[0] - cur[0]) * ask[0] + (r[1] - cur[1]) * ask[1];
                gain(p).total_cmp(&gain(q))
            })
            .unwrap_or(cur)
    }

    /// Keeps a box's place; one back at the layout's own spot is forgotten.
    fn put_place(&mut self, id: &str, at: [f64; 2]) {
        let at = [
            at[0].clamp(-MAX_PLACE_PX, MAX_PLACE_PX),
            at[1].clamp(-MAX_PLACE_PX, MAX_PLACE_PX),
        ];
        if at == [0.0, 0.0] {
            self.places.remove(id);
        } else if self.places.contains_key(id) || self.places.len() < MAX_PLACES {
            self.places.insert(id.to_owned(), at);
        }
    }

    /// His boxes' places as text for the settings file: `id,x,y;id,x,y`, the id percent-encoded.
    #[must_use]
    pub fn places_text(&self) -> String {
        self.places
            .iter()
            .map(|(id, p)| format!("{},{},{}", encode(id), p[0], p[1]))
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Takes the places back from [`Page::places_text`]. A text that does not read changes nothing.
    ///
    /// # Errors
    /// Names the entry that is not `id,x,y` with finite numbers, or the count over [`MAX_PLACES`].
    pub fn load_places(&mut self, text: &str) -> Result<(), String> {
        let mut read = BTreeMap::new();
        for entry in text.split(';').filter(|e| !e.is_empty()) {
            let mut f = entry.split(',');
            let (Some(id), Some(x), Some(y), None) = (f.next(), f.next(), f.next(), f.next())
            else {
                return Err(format!("place {entry:?} is not id,x,y"));
            };
            let (Ok(x), Ok(y)) = (x.parse::<f64>(), y.parse::<f64>()) else {
                return Err(format!("place {entry:?}: not numbers"));
            };
            if !(x.is_finite() && y.is_finite()) {
                return Err(format!("place {entry:?}: not finite"));
            }
            read.insert(decode(id), [x, y]);
        }
        if read.len() > MAX_PLACES {
            return Err(format!("{} places, over {MAX_PLACES}", read.len()));
        }
        self.places = read;
        self.dirty = true;
        Ok(())
    }

    /// The text for the settings file, once, when the places changed.
    pub fn take_places(&mut self) -> Option<String> {
        std::mem::take(&mut self.places_dirty).then(|| self.places_text())
    }

    /// The start state as an address fragment (N13): page, level, opened box or group, picked file, unfold.
    #[must_use]
    pub fn address(&self) -> String {
        let v = &self.view;
        let page = if v.page == PageName::History {
            "history"
        } else {
            "now"
        };
        let mut parts = vec![
            format!("page={page}"),
            format!("level={}", level_no(v.level)),
        ];
        if !v.open.is_empty() {
            parts.push(format!("open={}", encode(&v.open)));
        }
        if v.group.len() > 1 {
            let g: Vec<String> = v.group.iter().map(|t| encode(t)).collect();
            parts.push(format!("group={}", g.join(",")));
        }
        if !v.sel.is_empty() {
            parts.push(format!("sel={}", encode(&v.sel)));
        }
        if v.unfold {
            parts.push("unfold=1".to_owned());
        }
        if !self.opened.path.is_empty() {
            let o: Vec<String> = self.opened.path.iter().map(|b| encode(&b.0)).collect();
            parts.push(format!("opened={}", o.join(",")));
        }
        parts.join("&")
    }

    /// Puts the page in the state an address names (`#` and `?` in front are fine). Only what the address says is
    /// changed; a level that is not 0 to 3 is refused and nothing changes. A box that is not there falls back to Hooks
    /// at the next layout (`after_layout`).
    ///
    /// # Errors
    /// The level is not a number from 0 to 3.
    pub fn apply_address(&mut self, text: &str) -> Result<(), String> {
        let mut view = self.view.clone();
        let mut opened = None;
        for kv in text.trim_start_matches(['#', '?']).split('&') {
            let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
            match k {
                "page" => {
                    view.page = if v == "history" {
                        PageName::History
                    } else {
                        PageName::Now
                    };
                }
                "level" => {
                    let n: u8 = v
                        .parse()
                        .map_err(|_| format!("level {v:?} is not 0 to 3"))?;
                    view.level = Level::try_from(n)?;
                }
                "open" => view.open = decode(v),
                "group" => {
                    view.group = v.split(',').filter(|t| !t.is_empty()).map(decode).collect();
                }
                "sel" => view.sel = decode(v),
                "unfold" => view.unfold = v == "1",
                "opened" => {
                    opened = Some(
                        v.split(',')
                            .filter(|t| !t.is_empty())
                            .map(|t| BoxId(decode(t)))
                            .collect::<Vec<_>>(),
                    );
                }
                _ => {}
            }
        }
        if level_no(view.level) < 2 {
            view.open.clear();
            view.group.clear();
        }
        if level_no(view.level) < 3 {
            view.sel.clear();
        }
        self.view = view;
        if let Some(path) = opened {
            self.opened.path = path;
        }
        self.dirty = true;
        self.instant_next = true;
        Ok(())
    }

    /// A click on the picture's element with action `data-a`.
    pub fn on_click(&mut self, action: &str, panes_open: bool, now_ms: f64) -> Vec<Effect> {
        if now_ms < self.skip_click {
            return Vec::new();
        }
        if action.starts_with("fold:") {
            // a fold opens by showing every layer: nothing is folded at N of N (picture 13)
            self.layer = if self.layers_of == 0 {
                self.layer_on_show().saturating_add(1)
            } else {
                self.layers_of
            };
            return self.settle(vec![Effect::Redraw { jump: false }], now_ms);
        }
        let to = match action {
            "all" => Some(Switch::All),
            "hooks" => Some(Switch::Hooks),
            _ => None,
        };
        let e = match to {
            Some(to) => self.view.switch(to, &self.sessions, self.clock.m),
            None => self
                .view
                .click(action, panes_open, &self.sessions, self.clock.m),
        };
        self.settle(e, now_ms)
    }

    /// Press, move and release of the left button (px relative to the picture). The glue ignores presses of other buttons
    /// and on a scroll bar. `on_move` gives what the box covers once it is a drag.
    pub fn on_down(&mut self, client: [f64; 2]) {
        self.grab = None;
        self.drag = None;
        if let Some(cam) = self.cam {
            let p = pic_pt(client, [0.0, 0.0], &cam);
            let hit = self
                .boxes
                .iter()
                .rev()
                .find(|b| b.kind == BoxKind::Session && inside(p, b));
            if let Some(b) = hit {
                let from = self.places.get(&b.id).copied().unwrap_or_default();
                // one entry for each other session box (a box drawn in parts is the extent of its parts)
                let mut stood: Vec<Stood> = Vec::new();
                for o in self
                    .boxes
                    .iter()
                    .filter(|o| o.kind == BoxKind::Session && o.id != b.id)
                {
                    if let Some(s) = stood.iter_mut().find(|s| s.id == o.id) {
                        s.at = Bounds {
                            x0: js::min(s.at.x0, o.at.x0),
                            y0: js::min(s.at.y0, o.at.y0),
                            x1: js::max(s.at.x1, o.at.x1),
                            y1: js::max(s.at.y1, o.at.y1),
                        };
                    } else {
                        stood.push(Stood {
                            id: o.id.clone(),
                            at: o.at,
                            place: self.places.get(&o.id).copied().unwrap_or_default(),
                        });
                    }
                }
                self.grab = Some(Grab {
                    id: b.id.clone(),
                    press: client,
                    press_pic: p,
                    from,
                    moved: false,
                    at: b.at,
                    stood,
                    fixed: self
                        .boxes
                        .iter()
                        .filter(|o| o.kind != BoxKind::Session)
                        .map(|o| o.at)
                        .collect(),
                    want: from,
                });
                return;
            }
        }
        self.drag = Some(Drag {
            x: client[0],
            y: client[1],
            x1: client[0],
            y1: client[1],
            on: false,
        });
    }

    #[must_use]
    pub fn on_move(&mut self, client: [f64; 2]) -> Option<BoxPick> {
        let cam = self.cam?;
        if let Some(g) = self.grab.as_mut() {
            if !g.moved {
                if (client[0] - g.press[0]).hypot(client[1] - g.press[1]) < aim::DRAG_START_PX {
                    return None;
                }
                g.moved = true;
            }
            let p = pic_pt(client, [0.0, 0.0], &cam);
            g.want = [
                g.from[0] + (p[0] - g.press_pic[0]),
                g.from[1] + (p[1] - g.press_pic[1]),
            ];
            // the held box at the hand, the boxes in its way pushed aside ([`drag_places`])
            let places = drag_places(g, g.want, true);
            for (id, at) in places {
                self.put_place(&id, at);
            }
            self.dirty = true;
            return None;
        }
        let d = self.drag.as_mut()?;
        if !d.on {
            if (client[0] - d.x).hypot(client[1] - d.y) < aim::DRAG_START_PX {
                return None;
            }
            d.on = true;
        }
        d.x1 = client[0];
        d.y1 = client[1];
        let d = *d;
        Some(self.box_of(&d, &cam))
    }

    fn box_of(&self, d: &Drag, cam: &Cam) -> BoxPick {
        let a = pic_pt([js::min(d.x, d.x1), js::min(d.y, d.y1)], [0.0, 0.0], cam);
        let b = pic_pt([js::max(d.x, d.x1), js::max(d.y, d.y1)], [0.0, 0.0], cam);
        aim::box_pick(a, b, &self.boxes)
    }

    pub fn on_up(&mut self, now_ms: f64) -> Vec<Effect> {
        if let Some(g) = self.grab.take() {
            if !g.moved {
                return Vec::new();
            }
            // let go: the same places, and off any thing that cannot move that it was let go on
            for (id, at) in drag_places(&g, g.want, false) {
                self.put_place(&id, at);
            }
            self.skip_click = now_ms + SKIP_CLICK_MS;
            self.places_dirty = true;
            return self.settle(vec![Effect::Redraw { jump: false }], now_ms);
        }
        let Some(d) = self.drag.take().filter(|d| d.on) else {
            return Vec::new();
        };
        self.skip_click = now_ms + SKIP_CLICK_MS;
        let Some(cam) = self.cam else {
            return Vec::new();
        };
        let pick = self.box_of(&d, &cam);
        let e = if pick.tags.is_empty() {
            vec![Effect::Toast(NO_SESSION_IN_BOX.to_owned())]
        } else {
            self.view.drop_box(&pick.tags, &self.sessions, self.clock.m)
        };
        self.settle(e, now_ms)
    }

    /// The camera of the next picture, given the one fitted to it. While a box is in his hand the picture keeps the
    /// camera it has: one fitted to the picture the held box grows would shift the picture under the hand, the hand's
    /// point in the picture with it, and the box would run from the hand. Let go, the fitted one is taken and the
    /// canvas grows to hold the box.
    #[must_use]
    pub fn camera(&self, fitted: Cam) -> Cam {
        match (&self.grab, self.cam) {
            (Some(g), Some(held)) if g.moved => held,
            _ => fitted,
        }
    }

    /// The layout's configuration for the minute and view on show (`cfg` of `render`), for a stage `stage_w` px wide.
    #[must_use]
    pub fn config(&self, stage_w: f64) -> Config {
        let m = self.clock.m;
        let level = self.view.level;
        let id_of_open = self
            .sessions
            .iter()
            .find(|s| s.tag == self.view.open)
            .map(|s| s.id.as_str());
        Config {
            now: m,
            level,
            open: self.view.open.clone(),
            group: (level == Level::Session && self.view.group.len() > 1)
                .then(|| self.view.group.clone()),
            history: self.view.page == PageName::History,
            max_w: Some(max_width(stage_w)),
            sel: if level == Level::Files {
                self.view.sel.clone()
            } else {
                String::new()
            },
            unfold: self.view.unfold,
            hook_pass: self
                .sessions
                .iter()
                .map(|s| (s.id.clone(), query::hook_pass(&self.calls, &s.id, m)))
                .collect(),
            fired: self
                .calls
                .first_fired
                .keys()
                .map(|h| (h.clone(), query::fired(&self.calls, h, m)))
                .collect(),
            failed_earlier: Some(
                self.sessions
                    .iter()
                    .map(|s| (s.id.clone(), query::failed_earlier(&self.calls, &s.id, m)))
                    .collect(),
            ),
            // the opened session's files over its run: from its start where that is before the day's start
            files_of: id_of_open.map_or_else(Vec::new, |id| {
                let from = self
                    .sessions
                    .iter()
                    .find(|s| s.id == id)
                    .and_then(|s| s.times.start())
                    .map_or(self.clock.t0, |st| js::min(st, self.clock.t0));
                query::files_of(&self.calls, id, m, from)
            }),
            places: self.places.clone(),
            layer: self.on_layers().then(|| self.layer_on_show()),
            titles: true,
        }
    }

    /// After the layout: a missing open session falls back to Hooks; a group the layout could not draw is dropped.
    pub fn after_layout(&mut self, missing: bool, group_drawn: bool) {
        let grouped = self.view.level == Level::Session && self.view.group.len() > 1;
        if missing {
            self.view.level = Level::Hooks;
            self.view.open.clear();
            self.view.sel.clear();
        }
        if grouped && (missing || !group_drawn) {
            self.view.group.clear();
        }
        self.version = self.version.saturating_add(1);
    }
}

/// The part of the smaller box that the other lies over: a box may be pushed against a neighbour, not laid over it.
fn covered(a: &Bounds, b: &Bounds) -> f64 {
    let w = (a.x1.min(b.x1) - a.x0.max(b.x0)).max(0.0);
    let h = (a.y1.min(b.y1) - a.y0.max(b.y0)).max(0.0);
    let smaller = ((a.x1 - a.x0) * (a.y1 - a.y0)).min((b.x1 - b.x0) * (b.y1 - b.y0));
    if smaller > 0.0 { w * h / smaller } else { 0.0 }
}

/// How much of a box another may lie over before it is "on top of" it (his point 5: not laid under another box).
const MOST_COVERED: f64 = 1.0 / 3.0;

fn inside(p: [f64; 2], b: &HitBox) -> bool {
    p[0] >= b.at.x0 && p[0] <= b.at.x1 && p[1] >= b.at.y0 && p[1] <= b.at.y1
}

/// What an arrow key moves a focused box by.
fn nudge_of(key: Key) -> Option<[f64; 2]> {
    match key {
        Key::Left => Some([-NUDGE_PX, 0.0]),
        Key::Right => Some([NUDGE_PX, 0.0]),
        Key::Up => Some([0.0, -NUDGE_PX]),
        Key::Down => Some([0.0, NUDGE_PX]),
        _ => None,
    }
}

const fn level_no(l: Level) -> u8 {
    match l {
        Level::All => 0,
        Level::Hooks => 1,
        Level::Session => 2,
        Level::Files => 3,
    }
}

/// Percent-encoding of what is not a letter, digit or one of `-_.~:` (for addresses and the places text).
fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b':') {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The inverse of [`encode`]; a bad escape stays as written.
fn decode(s: &str) -> String {
    let mut out = Vec::with_capacity(s.len());
    let mut rest = s.as_bytes();
    while let Some((&b, tail)) = rest.split_first() {
        rest = tail;
        if b == b'%' {
            let hex = tail.split_first_chunk::<2>().and_then(|(h, after)| {
                let v = std::str::from_utf8(h)
                    .ok()
                    .and_then(|h| u8::from_str_radix(h, 16).ok())?;
                Some((v, after))
            });
            if let Some((v, after)) = hex {
                out.push(v);
                rest = after;
                continue;
            }
        }
        out.push(b);
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::layout::input::Level;
    use crate::logic::testing::same;
    use crate::logic::views::{PageName, Pick};
    use serde_json::{Value, json};

    fn s(v: Option<&Value>) -> String {
        v.and_then(Value::as_str).unwrap_or_default().to_owned()
    }

    fn strings(v: Option<&Value>) -> Vec<String> {
        v.and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// A page in the state `before` of an oracle case (`viewOf` of oracles.cjs), on the oracle's sessions.
    pub(crate) fn page_from(o: &Value, before: Option<&Value>) -> Result<Page, String> {
        let b = before.ok_or("no before")?;
        let level = b
            .get("level")
            .and_then(Value::as_u64)
            .and_then(|l| u8::try_from(l).ok())
            .ok_or("no level")?;
        let sessions = o
            .get("sessions")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|x| Session {
                        tag: s(x.get("tag")),
                        times: crate::layout::input::Times::read::<()>(
                            x.get("start").and_then(Value::as_f64),
                            None,
                            None,
                        ),
                        ..Session::default()
                    })
                    .collect()
            })
            .unwrap_or_default();
        let view = View {
            page: if s(b.get("page")) == "history" {
                PageName::History
            } else {
                PageName::Now
            },
            level: Level::try_from(level)?,
            open: s(b.get("open")),
            group: strings(b.get("group")),
            sel: s(b.get("sel")),
            unfold: b.get("unfold").and_then(Value::as_bool).unwrap_or_default(),
        };
        let f = |k: &str| o.get(k).and_then(Value::as_f64).unwrap_or_default();
        let speed = b.get("speed").and_then(Value::as_f64).unwrap_or(10.0);
        let clock = Clock {
            m: b.get("m").and_then(Value::as_f64).unwrap_or_default(),
            t0: f("t0"),
            t1: f("t1"),
            playing: b
                .get("playing")
                .and_then(Value::as_bool)
                .unwrap_or_default(),
            speed,
            rate: speed / MS_PER_MINUTE,
            ..Clock::default()
        };
        Ok(Page {
            view,
            clock,
            sessions,
            ..Page::default()
        })
    }

    /// The same fields as `viewOf` of oracles.cjs.
    pub(crate) fn view_of(p: &Page) -> Value {
        json!({ "page": p.view.page, "level": level_number(p.view.level), "open": p.view.open, "group": p.view.group, "sel": p.view.sel,
            "unfold": p.view.unfold, "m": p.clock.m, "playing": p.clock.playing, "speed": p.clock.speed })
    }

    /// The level as the page numbers it.
    pub(crate) fn level_number(l: Level) -> u8 {
        match l {
            Level::All => 0,
            Level::Hooks => 1,
            Level::Session => 2,
            Level::Files => 3,
        }
    }

    fn said(effects: &[Effect]) -> &'static str {
        if effects.iter().any(|e| matches!(e, Effect::AskPick)) {
            "ask_pick"
        } else if effects.iter().any(|e| matches!(e, Effect::Hint(_))) {
            "hint"
        } else if effects.iter().any(|e| matches!(e, Effect::Toast(_))) {
            "toast"
        } else {
            ""
        }
    }

    /// One case of `oracle/views.json`: the start state, the step, the state after and what the page said.
    pub(crate) fn run_views_case(o: &Value, i: usize, case: &Value) -> Result<(), String> {
        let mut p = page_from(o, case.get("before"))?;
        let m = p.clock.m;
        let arg = case.get("arg");
        let now = 1.0e6;
        // R-095 as approved (r58-1012; TOOL-SCREENS-STATE.md "What cannot be built as drawn" 6): on Now's first page `+`,
        // `-` and Backspace change Now's layer, not the view. The old oracle was not remade, so for these cases the view
        // wanted is the one before the key, unchanged, and what the step says (a redraw or a reason) is not compared.
        let layer_key = p.on_layers()
            && case.get("act").and_then(Value::as_str) == Some("key")
            && matches!(s(arg).as_str(), "+" | "=" | "-" | "Backspace");
        if layer_key {
            let unchanged = view_of(&page_from(o, case.get("before"))?);
            let _steps = match p.on_key(
                if matches!(s(arg).as_str(), "+" | "=") {
                    Key::Plus
                } else {
                    Key::Minus
                },
                Overlays::default(),
                now,
            ) {
                KeyOutcome::Steps(e) => e,
                _ => Vec::new(),
            };
            return same(
                &format!("views case {i} after (a layer key on Now)"),
                &view_of(&p),
                Some(&unchanged),
            );
        }
        let effects = match case.get("act").and_then(Value::as_str).unwrap_or_default() {
            "setLevel" => {
                let l = arg
                    .and_then(Value::as_i64)
                    .and_then(|l| i8::try_from(l).ok())
                    .unwrap_or_default();
                let tags = strings(case.get("tag"));
                let one = s(case.get("tag"));
                let pick = if case.get("tag").is_some_and(Value::is_array) {
                    Pick::Several(&tags)
                } else if one.is_empty() {
                    Pick::Nobody
                } else {
                    Pick::One(&one)
                };
                p.view.set_level(l, pick, &p.sessions, m)
            }
            "wider" => p.view.wider(&p.sessions, m),
            "zoomIn" => {
                let aimed = strings(case.get("aimed"));
                let at = if arg.is_some_and(Value::is_null) {
                    None
                } else {
                    Some(aimed.as_slice())
                };
                p.view.zoom_in(at, &p.sessions, m)
            }
            "click" => p.on_click(&s(arg), false, now),
            "key" => {
                let key = match s(arg).as_str() {
                    "Escape" => Key::Escape,
                    "-" | "Backspace" => Key::Minus,
                    "+" | "=" => Key::Plus,
                    " " => Key::Space,
                    "ArrowRight" => Key::Right,
                    "ArrowLeft" => Key::Left,
                    "/" => Key::Slash,
                    _ => Key::Other,
                };
                match p.on_key(key, Overlays::default(), now) {
                    KeyOutcome::Steps(e) => e,
                    _ => Vec::new(),
                }
            }
            "drop" => p.view.drop_box(&strings(arg), &p.sessions, m),
            other => return Err(format!("case {i}: unknown act {other}")),
        };
        same(
            &format!("views case {i} after"),
            &view_of(&p),
            case.get("after"),
        )?;
        // R-094 (his point 8): wider where there is no wider view, and the switch to the view already shown, now say why
        // where the old page said nothing. The old oracle was not remade (fp-B3), so these cases keep their views and
        // lose their silence.
        let act = case.get("act").and_then(Value::as_str);
        let widest_says = level_number(p.view.level) == 0
            && act == Some("key")
            && matches!(s(arg).as_str(), "Escape" | "-" | "Backspace")
            || level_number(p.view.level) == 1 && act == Some("click") && s(arg) == "hooks";
        if widest_says && said(&effects) == "toast" {
            return Ok(());
        }
        same(
            &format!("views case {i} said"),
            &json!(said(&effects)),
            case.get("said"),
        )
    }

    use crate::layout::hits::{Bounds, BoxKind, HitBox};
    use crate::layout::input::SessionState;
    use truth::{Known, Place, Rule, Status, Why};

    fn box_at(id: &str, x0: f64, y0: f64, x1: f64, y1: f64) -> HitBox {
        HitBox {
            kind: BoxKind::Session,
            id: id.to_owned(),
            tag: id.to_owned(),
            tags: Vec::new(),
            at: Bounds { x0, y0, x1, y1 },
        }
    }

    fn page_with_boxes() -> Page {
        Page {
            cam: Some(Cam {
                s: 2.0,
                tx: 10.0,
                ty: 20.0,
                ..Cam::default()
            }),
            boxes: vec![
                box_at("a", 0.0, 0.0, 50.0, 30.0),
                box_at("b", 100.0, 0.0, 150.0, 30.0),
            ],
            ..Page::default()
        }
    }

    #[test]
    fn a_press_on_a_box_moves_it_and_empty_space_draws_the_range() {
        let mut p = page_with_boxes();
        // screen (30, 40) is picture (10, 10): inside box a
        p.on_down([30.0, 40.0]);
        assert!(p.grab.is_some() && p.drag.is_none());
        assert!(
            p.on_move([32.0, 41.0]).is_none() && p.places.is_empty(),
            "under 6 px: still a click"
        );
        assert!(p.on_move([50.0, 60.0]).is_none());
        // 20 screen px at scale 2 = 10 picture px each way
        assert_eq!(p.places.get("a"), Some(&[10.0, 10.0]));
        assert!(!p.on_up(5.0).is_empty());
        assert!(
            p.places_dirty && p.skip_click > 5.0,
            "the click after a drag is skipped"
        );
        // empty space: the range box, as before
        p.on_down([400.0, 400.0]);
        assert!(p.grab.is_none() && p.drag.is_some());
        let pick = p.on_move([450.0, 450.0]);
        assert!(pick.is_some());
    }

    #[test]
    fn a_press_without_a_move_is_a_click_and_keeps_no_place() {
        let mut p = page_with_boxes();
        p.on_down([30.0, 40.0]);
        assert!(p.on_up(1.0).is_empty());
        assert!(p.places.is_empty() && !p.places_dirty && p.skip_click == 0.0);
    }

    #[test]
    fn a_moved_box_is_moved_again_from_where_it_was() {
        let mut p = page_with_boxes();
        p.places.insert("a".to_owned(), [10.0, 10.0]);
        p.on_down([30.0, 40.0]);
        assert!(p.on_move([50.0, 40.0]).is_none());
        assert_eq!(p.places.get("a"), Some(&[20.0, 10.0]));
    }

    #[test]
    fn places_survive_a_refresh_a_view_change_and_a_restart() {
        let mut p = page_with_boxes();
        p.places.insert("s/1 x".to_owned(), [12.5, -40.0]);
        p.places.insert("b".to_owned(), [3.0, 4.0]);
        // a refresh and a change of view do not touch them
        p.after_layout(false, false);
        p.view.level = Level::Hooks;
        assert!(!p.view.wider(&p.sessions, 0.0).is_empty());
        assert_eq!(p.places.len(), 2);
        // a restart: the text goes to the settings file and comes back to a new page
        let text = p.places_text();
        let mut q = Page::default();
        assert!(q.load_places(&text).is_ok());
        assert_eq!(q.places, p.places);
        // a text that does not read changes nothing
        assert!(q.load_places("a,1").is_err() && q.load_places("a,x,2").is_err());
        assert!(q.load_places("a,inf,2").is_err());
        assert_eq!(q.places, p.places);
    }

    #[test]
    fn a_place_back_at_the_start_is_forgotten_and_far_ones_are_held_in() {
        let mut p = Page::default();
        p.put_place("a", [5.0, 5.0]);
        p.put_place("a", [0.0, 0.0]);
        assert!(p.places.is_empty());
        p.put_place("a", [1.0e9, -1.0e9]);
        assert_eq!(p.places.get("a"), Some(&[MAX_PLACE_PX, -MAX_PLACE_PX]));
    }

    #[test]
    fn a_box_let_go_past_the_pictures_bounds_is_where_the_hand_put_it() {
        // the picture's bounds are a and b: (0, 0) to (150, 30). Box a (0, 0)-(50, 30) is let go 400 px left of and
        // 300 px above them, then 3000 px right of and 2000 px below them (his tt2-0011: "i cant drag wherever")
        for want in [[-400.0, -300.0], [150.0 + 3000.0, 30.0 + 2000.0]] {
            let mut p = page_with_boxes();
            // screen (30, 40) is picture (10, 10), inside a; the test page's scale is 2
            p.on_down([30.0, 40.0]);
            let hand = [30.0 + want[0] * 2.0, 40.0 + want[1] * 2.0];
            assert!(p.on_move(hand).is_none());
            assert_eq!(p.places.get("a"), Some(&want), "held at the hand");
            assert!(!p.on_up(0.0).is_empty());
            assert_eq!(p.places.get("a"), Some(&want), "let go at the hand");
            assert!(!p.places.contains_key("b"), "no other box moves");
        }
    }

    #[test]
    fn the_camera_holds_while_a_box_is_in_his_hand() {
        let mut p = page_with_boxes();
        let had = p.cam.unwrap_or_default();
        let fitted = Cam {
            s: 1.0,
            tx: 400.0,
            ty: 300.0,
            w: 3000.0,
            h: 2000.0,
        };
        assert_eq!(p.camera(fitted), fitted, "nothing held: the fitted one");
        p.on_down([30.0, 40.0]);
        assert_eq!(p.camera(fitted), fitted, "pressed, not moved: a click");
        assert!(p.on_move([-800.0, -600.0]).is_none());
        assert_eq!(p.camera(fitted), had, "in his hand: the camera it had");
        assert!(!p.on_up(0.0).is_empty());
        assert_eq!(p.camera(fitted), fitted, "let go: the fitted one");
    }

    #[test]
    fn a_thing_that_cannot_move_pushes_the_box_only_where_it_is_let_go() {
        let mut p = page_with_boxes();
        p.boxes.push(HitBox {
            kind: BoxKind::Hook,
            id: "hooks".to_owned(),
            tag: String::new(),
            tags: Vec::new(),
            at: Bounds {
                x0: 0.0,
                y0: 100.0,
                x1: 200.0,
                y1: 160.0,
            },
        });
        // held over the hooks block: the box is at the hand, over it
        p.on_down([30.0, 40.0]);
        assert!(p.on_move([30.0, 40.0 + 110.0 * 2.0]).is_none());
        assert_eq!(p.places.get("a"), Some(&[0.0, 110.0]), "held at the hand");
        // carried on past it and let go below it: where the hand put it
        assert!(p.on_move([30.0, 40.0 + 300.0 * 2.0]).is_none());
        assert!(!p.on_up(0.0).is_empty());
        assert_eq!(p.places.get("a"), Some(&[0.0, 300.0]));
        // let go on it: put off it by the shortest way, clear of it (the layout draws a where it was let go)
        if let Some(b) = p.boxes.iter_mut().find(|b| b.id == "a") {
            b.at = shifted(&b.at, [0.0, 300.0]);
        }
        p.on_down([30.0, 40.0 + 300.0 * 2.0]);
        assert!(p.on_move([30.0, 40.0 + 110.0 * 2.0]).is_none());
        assert!(!p.on_up(0.0).is_empty());
        let at = p.places.get("a").copied().unwrap_or_default();
        assert!(
            !overlap(
                &Bounds {
                    x0: at[0],
                    y0: at[1],
                    x1: 50.0 + at[0],
                    y1: 30.0 + at[1],
                },
                &Bounds {
                    x0: 0.0,
                    y0: 100.0,
                    x1: 200.0,
                    y1: 160.0,
                },
            ),
            "let go on the hooks: {at:?}"
        );
    }

    #[test]
    fn a_dragged_box_pushes_a_box_in_its_way_aside() -> Result<(), String> {
        let mut p = page_with_boxes();
        let a = p.boxes.first().map(|x| x.at).ok_or("no first box")?;
        let b = p
            .boxes
            .get(1)
            .map(|x| (x.id.clone(), x.at))
            .ok_or("no second box")?;
        // box b lies right of a: dragged right until it lies 10 px into b, a is where the hand put it, b has made room
        let dx = b.1.x0 - a.x1 + 10.0;
        p.on_down([30.0, 40.0]);
        // how far the box goes for 10 px of the hand (the test page's scale)
        assert!(p.on_move([40.0, 40.0]).is_none());
        let per_px = p.places.get("a").copied().unwrap_or_default()[0] / 10.0;
        assert!(per_px > 0.0, "the box follows the hand");
        let reach = 30.0 + dx / per_px;
        assert!(p.on_move([reach, 40.0]).is_none());
        let at = p.places.get("a").copied().unwrap_or_default();
        let pushed = p.places.get(&b.0).copied().unwrap_or_default();
        assert!(
            (at[0] - dx).abs() < 0.01 && at[1].abs() < 0.01,
            "at the hand: {at:?}"
        );
        assert!(
            (b.1.x0 + pushed[0]) - (a.x1 + at[0]) >= PUSH_GAP - 0.01,
            "b made room: {pushed:?}"
        );
        // the hand moves back: b is where it stood
        assert!(p.on_move([40.0, 40.0]).is_none());
        assert!(!p.places.contains_key(&b.0), "b came back");
        // into b again and let go: both places are kept, and the settings file is written
        assert!(p.on_move([reach, 40.0]).is_none());
        assert!(!p.on_up(0.0).is_empty());
        assert!(p.places.contains_key("a") && p.places.contains_key(&b.0) && p.places_dirty);
        Ok(())
    }

    #[test]
    fn a_chain_of_pushed_boxes_ends_with_no_box_on_another_nor_on_one_that_cannot_move() {
        let rect = |x0: f64, y0: f64| Bounds {
            x0,
            y0,
            x1: x0 + 100.0,
            y1: y0 + 40.0,
        };
        let stood = |id: &str, at: Bounds| Stood {
            id: id.to_owned(),
            at,
            place: [0.0, 0.0],
        };
        // the held box starts left of b; c is right under b, and a box that cannot move right under c
        let g = Grab {
            id: "a".to_owned(),
            press: [0.0, 0.0],
            press_pic: [0.0, 0.0],
            from: [0.0, 0.0],
            moved: true,
            at: rect(0.0, 100.0),
            stood: vec![
                stood("b", rect(120.0, 100.0)),
                stood("c", rect(120.0, 150.0)),
            ],
            fixed: vec![rect(120.0, 200.0)],
            want: [0.0, 0.0],
        };
        // dragged right and a little down, into b from above its middle: b's shortest way is down, onto c
        let places = drag_places(&g, [60.0, -25.0], true);
        let at = |id: &str, from: Bounds| {
            let p = places
                .iter()
                .find(|(k, _)| k == id)
                .map_or([0.0, 0.0], |(_, p)| *p);
            shifted(&from, p)
        };
        let all = [
            at("a", rect(0.0, 100.0)),
            at("b", rect(120.0, 100.0)),
            at("c", rect(120.0, 150.0)),
            rect(120.0, 200.0),
        ];
        for (i, p) in all.iter().enumerate() {
            for q in all.iter().skip(i + 1) {
                assert!(!overlap(p, q), "{p:?} lies on {q:?}");
            }
        }
        assert!(
            places.iter().any(|(k, p)| k == "b" && *p != [0.0, 0.0]),
            "b was pushed"
        );
        // the hand back where it began: every box where it stood
        assert!(
            drag_places(&g, [0.0, 0.0], true)
                .iter()
                .all(|(_, p)| *p == [0.0, 0.0])
        );
    }

    #[test]
    fn arrows_move_the_box_the_page_keys_by_tag_under_its_own_id() {
        let mut p = page_with_boxes();
        p.boxes = vec![HitBox {
            tag: "T7".to_owned(),
            ..box_at("sess/7", 0.0, 0.0, 50.0, 30.0)
        }];
        p.focus = Some("s:T7".to_owned());
        let o = Overlays::default();
        assert!(matches!(p.on_key(Key::Right, o, 0.0), KeyOutcome::Steps(e) if !e.is_empty()));
        assert_eq!(p.places.get("sess/7"), Some(&[NUDGE_PX, 0.0]));
        assert!(!p.places.contains_key("s:T7"), "never under the page's key");
        // a focused box does not step the clock
        assert!(p.clock.m.abs() < f64::EPSILON);
        // left of the layout's own spot too: the picture has no wall, it grows (tt2-0011)
        assert!(matches!(p.on_key(Key::Left, o, 0.0), KeyOutcome::Steps(_)));
        assert!(matches!(p.on_key(Key::Left, o, 0.0), KeyOutcome::Steps(_)));
        assert_eq!(p.places.get("sess/7"), Some(&[-NUDGE_PX, 0.0]));
    }

    #[test]
    fn the_opened_boxes_live_in_the_address() -> Result<(), String> {
        let mut p = Page::default();
        p.opened.path = vec![BoxId("a b".to_owned()), BoxId("c,d".to_owned())];
        let text = p.address();
        let mut q = Page::default();
        q.apply_address(&text)?;
        assert_eq!(q.opened, p.opened);
        // an address that does not name them leaves them
        q.apply_address("level=0")?;
        assert_eq!(q.opened, p.opened);
        Ok(())
    }

    #[test]
    fn a_focused_box_moves_with_the_arrow_keys() {
        let mut p = Page {
            focus: Some("a".to_owned()),
            ..Page::default()
        };
        let o = Overlays::default();
        assert!(matches!(p.on_key(Key::Right, o, 0.0), KeyOutcome::Steps(e) if !e.is_empty()));
        assert!(matches!(p.on_key(Key::Down, o, 0.0), KeyOutcome::Steps(_)));
        assert_eq!(p.places.get("a"), Some(&[NUDGE_PX, NUDGE_PX]));
        assert!(p.places_dirty);
        assert!(matches!(p.on_key(Key::Left, o, 0.0), KeyOutcome::Steps(_)));
        assert!(matches!(p.on_key(Key::Up, o, 0.0), KeyOutcome::Steps(_)));
        assert!(p.places.is_empty(), "back at the start");
        // no focus: Right steps the clock as before
        let mut q = Page {
            clock: Clock {
                t1: 100.0,
                ..Clock::default()
            },
            ..Page::default()
        };
        assert!(matches!(q.on_key(Key::Right, o, 0.0), KeyOutcome::Steps(_)));
        assert!((q.clock.m - 1.0).abs() < f64::EPSILON && q.places.is_empty());
        // typing: nothing moves
        let typing = Overlays { typing: true, ..o };
        assert_eq!(p.on_key(Key::Right, typing, 0.0), KeyOutcome::Nothing);
    }

    fn state(id: &str, status: Known<Status>) -> SessionState {
        SessionState {
            id: id.to_owned(),
            status,
            ..SessionState::default()
        }
    }

    fn read_place() -> Place {
        Place::Read {
            source: "x".to_owned(),
            at_ms: 0.0,
        }
    }

    fn waits() -> Known<Status> {
        Known::worked_out(Status::WaitsForYou, Rule::AskedYou)
    }

    #[test]
    fn n_stops_at_a_session_stopped_with_no_report_as_at_one_that_asks() {
        let mut p = Page::default();
        let o = Overlays::default();
        p.set_waiting_and_stopped(
            &[
                state("a", waits()),
                state("b", Known::recorded(Status::Quiet, read_place())),
                state("c", Known::recorded(Status::Working, read_place())),
            ],
            &["b".to_owned()],
        );
        assert_eq!(p.waiting, vec!["a", "b"]);
        assert_eq!(
            p.on_key(Key::NextWait, o, 0.0),
            KeyOutcome::Focus("a".into())
        );
        assert_eq!(
            p.on_key(Key::NextWait, o, 0.0),
            KeyOutcome::Focus("b".into())
        );
    }

    #[test]
    fn keys_step_through_what_waits_and_never_over_a_gap() {
        let mut p = Page::default();
        let o = Overlays::default();
        p.set_waiting(&[
            state("a", waits()),
            state("b", Known::recorded(Status::Working, read_place())),
            state("c", waits()),
            state("d", Known::not_known(Why::NotSent)),
        ]);
        assert_eq!(p.waiting, vec!["a", "c"]);
        assert_eq!(p.status_unknown, 1, "a status not known is not a wait");
        assert_eq!(
            p.on_key(Key::NextWait, o, 0.0),
            KeyOutcome::Focus("a".into())
        );
        assert_eq!(
            p.on_key(Key::NextWait, o, 0.0),
            KeyOutcome::Focus("c".into())
        );
        assert_eq!(
            p.on_key(Key::NextWait, o, 0.0),
            KeyOutcome::Focus("a".into()),
            "round"
        );
        assert_eq!(
            p.on_key(Key::PrevWait, o, 0.0),
            KeyOutcome::Focus("c".into())
        );
        // none waits, one status unknown: says it is not known, not that nothing waits
        p.set_waiting(&[state("d", Known::not_known(Why::NotSent))]);
        let KeyOutcome::Steps(e) = p.on_key(Key::NextWait, o, 1.0e9) else {
            assert!(p.waiting.is_empty(), "no steps");
            return;
        };
        assert!(
            matches!(&e[..], [Effect::Hint(t)] if t.contains("not known") && !t.contains(NOTHING_WAITS))
        );
        // none waits, every status known
        p.set_waiting(&[state("a", Known::recorded(Status::Quiet, read_place()))]);
        let KeyOutcome::Steps(e) = p.on_key(Key::PrevWait, o, 2.0e9) else {
            assert!(p.waiting.is_empty(), "no steps");
            return;
        };
        assert!(matches!(&e[..], [Effect::Hint(t)] if t == NOTHING_WAITS));
    }

    #[test]
    fn the_start_state_comes_from_the_address() {
        let mut p = Page::default();
        assert!(
            p.apply_address("#page=history&level=2&open=s%2F1&unfold=1")
                .is_ok()
        );
        assert_eq!(p.view.page, PageName::History);
        assert_eq!(p.view.level, Level::Session);
        assert_eq!(p.view.open, "s/1");
        assert!(p.view.unfold && p.dirty && p.instant_next);
        assert_eq!(p.address(), "page=history&level=2&open=s%2F1&unfold=1");
        // the address a page gives is the one it reads back
        let mut q = Page::default();
        assert!(q.apply_address(&p.address()).is_ok());
        assert_eq!(q.view, p.view);
        // a group, then Hooks clears what only a deeper level has
        assert!(q.apply_address("level=2&open=a&group=a,b").is_ok());
        assert_eq!(q.view.group, vec!["a", "b"]);
        assert!(q.apply_address("level=1").is_ok());
        assert!(q.view.open.is_empty() && q.view.group.is_empty());
        // a level that is not 0 to 3 is refused and nothing changes
        let before = q.view.clone();
        assert!(q.apply_address("level=7&open=zz").is_err() && q.apply_address("level=x").is_err());
        assert_eq!(q.view, before);
    }

    #[test]
    fn the_step_button_goes_one_view_in_or_says_why_not() {
        let mut p = Page::default();
        assert_eq!(p.view.level, Level::All);
        let e = p.narrower(0.0);
        assert!(e.contains(&Effect::Redraw { jump: true }));
        assert_eq!(p.view.level, Level::Hooks);
        let e = p.narrower(1.0);
        assert!(matches!(e.as_slice(), [Effect::Toast(_)]));
        assert_eq!(p.view.level, Level::Hooks);
    }

    #[test]
    fn wider_goes_back_or_says_it_is_the_widest() {
        let mut p = Page::default();
        let e = p.wider(0.0);
        assert!(
            matches!(e.as_slice(), [Effect::Toast(t)] if t.as_str() == crate::logic::views::REASON_WIDEST)
        );
        p.view.level = Level::Hooks;
        p.wider(1.0);
        assert_eq!(p.view.level, Level::All);
    }

    #[test]
    fn the_buttons_switch_and_the_one_shown_says_so() {
        let mut p = Page::default();
        p.on_click("hooks", false, 0.0);
        assert_eq!(p.view.level, Level::Hooks);
        let e = p.on_click("hooks", false, 1.0);
        assert!(
            matches!(e.as_slice(), [Effect::Toast(t)] if t.as_str() == "Already showing Hooks")
        );
        p.on_click("all", false, 2.0);
        assert_eq!(p.view.level, Level::All);
    }

    #[test]
    fn a_chevron_opens_in_place_and_keeps_the_view() {
        let mut p = Page::default();
        let e = p.on_chevron("a", true, 0.0);
        assert_eq!(e, vec![Effect::Redraw { jump: false }]);
        assert_eq!(p.opened.path, vec![BoxId("a".to_owned())]);
        assert_eq!(p.view.level, Level::All);
        p.on_chevron("a", true, 1.0);
        assert!(p.opened.path.is_empty());
        let e = p.on_chevron("b", false, 2.0);
        assert!(matches!(e.as_slice(), [Effect::Toast(_)]));
        assert!(p.opened.path.is_empty());
    }

    #[test]
    fn the_config_carries_his_places() {
        let mut p = Page::default();
        p.places.insert("a".to_owned(), [12.0, -4.0]);
        assert_eq!(p.config(1000.0).places.get("a"), Some(&[12.0, -4.0]));
    }
}
