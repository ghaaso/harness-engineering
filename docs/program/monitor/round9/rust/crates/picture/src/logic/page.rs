//! The page's state and its input rules (`app.js`: the closure's variables, the wheel listener with its 620 ms lock, the
//! drag that becomes a box after 6 px, the click on the picture, the keys and the order Esc closes things in, `render`'s
//! configuration for the layout and its fall-back when the open session is missing). One [`Page`] lives in the glue;
//! every pointer or key event is one call into it (FM-15).
//!
//! Part of unit `l2-logic-views`: these rules have no callable oracle of their own; the views oracle fires the page's own
//! listeners (`oracle/views.json`, the click and key cases), and the behaviour groups of `shoot.mjs` (FM-01.picture) run
//! through the glue.

use std::collections::BTreeMap;

use crate::layout::hits::HitBox;
use crate::layout::input::{Config, Level, Session};
use crate::layout::js;
use crate::logic::aim::{self, BoxPick};
use crate::logic::calls::Calls;
use crate::logic::camera::{Cam, max_width, pic_pt};
use crate::logic::clock::{Clock, Saved};
use crate::logic::query::{self, Answer};
use crate::logic::views::{Effect, HIDE_MS, HINT_EVERY_MS, NO_SESSION_IN_BOX, PageName, View};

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
    Steps(Vec<Effect>),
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
    pub skip_click: f64,
    pub mouse: Option<[f64; 2]>,
    /// A hook he jumped to and until when its ring shows (wall-clock ms).
    pub flash: Option<(String, f64)>,
    pub answered: BTreeMap<String, Answer>,
    pub stopped: BTreeMap<String, f64>,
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

    fn narrower(&mut self, now_ms: f64) -> Vec<Effect> {
        let e = self.view.wider(&self.sessions, self.clock.m);
        self.settle(e, now_ms)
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
        if delta_y < 0.0 {
            self.zoom(client, now_ms)
        } else {
            self.narrower(now_ms)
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
            return KeyOutcome::Steps(self.narrower(now_ms));
        }
        if open.typing {
            return KeyOutcome::Nothing;
        }
        match key {
            Key::Slash => KeyOutcome::OpenJump,
            Key::Plus => {
                let at = self.mouse.unwrap_or(OFF_PICTURE);
                KeyOutcome::Steps(self.zoom(at, now_ms))
            }
            Key::Minus => KeyOutcome::Steps(self.narrower(now_ms)),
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

    /// A click on the picture's element with action `data-a`.
    pub fn on_click(&mut self, action: &str, panes_open: bool, now_ms: f64) -> Vec<Effect> {
        if now_ms < self.skip_click {
            return Vec::new();
        }
        let e = self
            .view
            .click(action, panes_open, &self.sessions, self.clock.m);
        self.settle(e, now_ms)
    }

    /// Press, move and release of the left button (px relative to the picture). The glue ignores presses of other buttons
    /// and on a scroll bar. `on_move` gives what the box covers once it is a drag.
    pub fn on_down(&mut self, client: [f64; 2]) {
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
            files_of: id_of_open.map_or_else(Vec::new, |id| {
                query::files_of(&self.calls, id, m, self.clock.t0)
            }),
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
                        start: x.get("start").and_then(Value::as_f64).unwrap_or_default(),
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
        same(
            &format!("views case {i} said"),
            &json!(said(&effects)),
            case.get("said"),
        )
    }
}
