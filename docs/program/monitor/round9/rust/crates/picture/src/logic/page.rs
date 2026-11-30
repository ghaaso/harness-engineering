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
use crate::layout::input::{Config, Session};
use crate::logic::aim::BoxPick;
use crate::logic::calls::Calls;
use crate::logic::camera::Cam;
use crate::logic::clock::Clock;
use crate::logic::query::Answer;
use crate::logic::views::{Effect, View};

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
    /// The wheel at a screen point. `scrollable`: the picture is larger than the stage, so the wheel scrolls (unless Ctrl).
    pub fn on_wheel(&mut self, _now_ms: f64, _delta_y: f64, _ctrl: bool, _client: [f64; 2], _scrollable: bool) -> Vec<Effect> {
        Vec::new()
    }

    /// A key; `+` follows the cursor as the wheel does (off the picture it is at nothing).
    pub fn on_key(&mut self, _key: Key, _open: Overlays, _now_ms: f64) -> KeyOutcome {
        KeyOutcome::Nothing
    }

    /// A click on the picture's element with action `data-a`.
    pub fn on_click(&mut self, _action: &str, _panes_open: bool, _now_ms: f64) -> Vec<Effect> {
        Vec::new()
    }

    /// Press, move and release of the left button (screen px). `on_move` gives what the box covers once it is a drag.
    pub fn on_down(&mut self, _client: [f64; 2]) {}

    #[must_use]
    pub fn on_move(&mut self, _client: [f64; 2]) -> Option<BoxPick> {
        None
    }

    pub fn on_up(&mut self, _now_ms: f64) -> Vec<Effect> {
        Vec::new()
    }

    /// The layout's configuration for the minute and view on show (`cfg` of `render`), for a stage `stage_w` px wide.
    #[must_use]
    pub fn config(&self, _stage_w: f64) -> Config {
        Config::default()
    }

    /// After the layout: a missing open session falls back to Hooks; a group the layout could not draw is dropped.
    pub fn after_layout(&mut self, _missing: bool, _group_drawn: bool) {}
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
        v.and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default()
    }

    /// A page in the state `before` of an oracle case (`viewOf` of oracles.cjs), on the oracle's sessions.
    pub(crate) fn page_from(o: &Value, before: Option<&Value>) -> Result<Page, String> {
        let b = before.ok_or("no before")?;
        let level = b.get("level").and_then(Value::as_u64).and_then(|l| u8::try_from(l).ok()).ok_or("no level")?;
        let sessions = o
            .get("sessions")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(|x| Session { tag: s(x.get("tag")), start: x.get("start").and_then(Value::as_f64).unwrap_or_default(), ..Session::default() }).collect())
            .unwrap_or_default();
        let view = View {
            page: if s(b.get("page")) == "history" { PageName::History } else { PageName::Now },
            level: Level::try_from(level)?,
            open: s(b.get("open")),
            group: strings(b.get("group")),
            sel: s(b.get("sel")),
            unfold: b.get("unfold").and_then(Value::as_bool).unwrap_or_default(),
        };
        let f = |k: &str| o.get(k).and_then(Value::as_f64).unwrap_or_default();
        let mut clock = Clock::new(f("t0"), f("t1"), b.get("speed").and_then(Value::as_f64).unwrap_or(10.0), b.get("playing").and_then(Value::as_bool).unwrap_or_default(), false);
        clock.m = b.get("m").and_then(Value::as_f64).unwrap_or_default();
        Ok(Page { view, clock, sessions, ..Page::default() })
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
                let l = arg.and_then(Value::as_i64).and_then(|l| i8::try_from(l).ok()).unwrap_or_default();
                let tags = strings(case.get("tag"));
                let one = s(case.get("tag"));
                let pick = if case.get("tag").is_some_and(Value::is_array) { Pick::Several(&tags) } else if one.is_empty() { Pick::Nobody } else { Pick::One(&one) };
                p.view.set_level(l, pick, &p.sessions, m)
            }
            "wider" => p.view.wider(&p.sessions, m),
            "zoomIn" => {
                let aimed = strings(case.get("aimed"));
                let at = if arg.is_some_and(Value::is_null) { None } else { Some(aimed.as_slice()) };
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
        same(&format!("views case {i} after"), &view_of(&p), case.get("after"))?;
        same(&format!("views case {i} said"), &json!(said(&effects)), case.get("said"))
    }
}
