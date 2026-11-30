//! The plan view through the one Wasm boundary (unit pv-view-2; owner: r58-0039).
//!
//! Three calls, none of them a frame call (FM-15): [`plan_update`] when the plan data comes (the reader's
//! `reader::plan` output, the same JSON as `C:/planview-poc/v2/data.json`); [`plan_open`] when he goes somewhere (a
//! click, a crumb, Up, or the page's `window.__tool.plan(path)`), which lays the screen out with `picture::planview`
//! and draws it into one flat list; [`plan_state`] for the state the checks read and the strings of the list.
//!
//! What `plan_open` returns (all `f64`): `[nodes length, lines length, over length]` and then the three buffers of
//! `picture::layout::draw` one after the other. The JavaScript half (`js/planview.js`) walks them with the walker of
//! `js/glue.js`. Every export returns `Result` (FM-30); the inner functions return `String` errors so the host tests
//! (`glue/tests/planview.rs`) run them.

use std::cell::RefCell;

use picture::layout::draw::DrawList;
use picture::planview::draw::{self, Facts, LevelState};
use picture::planview::{Plan, Screen, Target, View, levels};
use serde_json::{Value, json};
use wasm_bindgen::prelude::*;

/// What the plan view holds between calls.
#[derive(Default)]
pub struct PlanView {
    plan: Option<Plan>,
    facts: Facts,
    screen: Option<Screen>,
    list: DrawList,
    state: Option<LevelState>,
    /// The reader's `Date.getTimezoneOffset()`.
    tz: f64,
}

thread_local! {
    static VIEW: RefCell<PlanView> = RefCell::new(PlanView::default());
}

impl PlanView {
    /// Takes new plan data; the view stays where it was when that place is still in the data.
    ///
    /// # Errors
    /// The text is not the plan data.
    pub fn update(&mut self, text: &str) -> Result<(), String> {
        let plan: Plan = serde_json::from_str(text).map_err(|e| format!("plan data: {e}"))?;
        let facts: Facts = serde_json::from_str(text).map_err(|e| format!("plan facts: {e}"))?;
        if plan.sessions.is_empty() {
            return Err("plan data: no session".to_owned());
        }
        self.plan = Some(plan);
        self.facts = facts;
        if let Some(at) = self.screen.as_ref().map(|s| s.at.clone())
            && self.go(&at).is_err()
        {
            self.go(&Target::new(View::Group, "", 0, 0, false))?;
        }
        Ok(())
    }

    /// Opens the place `path` names: a JSON array of keys from the group down, `"all"` (everything at once from
    /// here) or `"one"` (one level at a time from here), `"up"` (one level up).
    ///
    /// # Errors
    /// No data yet, the path is not JSON, or it names what the data does not have.
    pub fn open(&mut self, path: &str, tz: f64) -> Result<Vec<f64>, String> {
        if tz.is_finite() && tz.abs() <= 1440.0 {
            self.tz = tz;
        }
        let plan = self.plan.as_ref().ok_or("no plan data yet")?;
        let v: Value = serde_json::from_str(path).map_err(|e| format!("path {path}: {e}"))?;
        let here = self.screen.as_ref().map(|s| s.at.clone());
        let at = match v {
            Value::String(w) if w == "all" => {
                let mut t = here.unwrap_or_else(|| Target::new(View::Group, "", 0, 0, false));
                t.whole = true;
                t
            }
            Value::String(w) if w == "one" => {
                let mut t = here.unwrap_or_else(|| Target::new(View::Group, "", 0, 0, false));
                t.whole = false;
                t
            }
            Value::String(w) if w == "up" => self
                .screen
                .as_ref()
                .and_then(|s| s.up.clone())
                .unwrap_or_else(|| Target::new(View::Group, "", 0, 0, false)),
            Value::Array(keys) => {
                let keys: Vec<String> = keys
                    .iter()
                    .map(|k| {
                        k.as_str()
                            .map(str::to_owned)
                            .ok_or("a path key is not a string")
                    })
                    .collect::<Result<_, _>>()?;
                draw::target_of(plan, &self.facts, &keys).map_err(|e| e.to_string())?
            }
            other => {
                return Err(format!(
                    "path {other}: not a list of keys, \"all\", \"one\" or \"up\""
                ));
            }
        };
        self.go(&at)?;
        Ok(self.flat())
    }

    fn go(&mut self, at: &Target) -> Result<(), String> {
        let plan = self.plan.as_ref().ok_or("no plan data yet")?;
        let screen = levels::screen(plan, at).map_err(|e| e.to_string())?;
        draw::draw(plan, &self.facts, &screen, self.tz, &mut self.list)
            .map_err(|e| e.to_string())?;
        self.state =
            Some(draw::level_state(plan, &self.facts, &screen).map_err(|e| e.to_string())?);
        self.screen = Some(screen);
        Ok(())
    }

    /// The three lengths, then the three buffers.
    fn flat(&self) -> Vec<f64> {
        let l = &self.list;
        let len = |v: &Vec<f64>| f64::from(u32::try_from(v.len()).unwrap_or(u32::MAX));
        let mut out = Vec::with_capacity(
            l.nodes
                .len()
                .saturating_add(l.lines.len())
                .saturating_add(l.over.len())
                .saturating_add(3),
        );
        out.extend([len(&l.nodes), len(&l.lines), len(&l.over)]);
        out.extend_from_slice(&l.nodes);
        out.extend_from_slice(&l.lines);
        out.extend_from_slice(&l.over);
        out
    }

    /// The state on show: the checks' fields (CHECKS.md section 3.I) and, for the page, the breadcrumb, Up, the two
    /// zoom places and the strings of the draw list.
    ///
    /// # Errors
    /// Nothing is open yet.
    pub fn state(&self) -> Result<Value, String> {
        let (Some(plan), Some(screen), Some(st)) = (&self.plan, &self.screen, &self.state) else {
            return Err("the plan view is not open".to_owned());
        };
        let mut v = serde_json::to_value(st).map_err(|e| e.to_string())?;
        let path = |t: &Target| -> Value {
            if t.whole {
                json!("all")
            } else {
                json!(draw::path_of(plan, &self.facts, t))
            }
        };
        let crumbs: Vec<Value> = screen
            .crumbs
            .iter()
            .map(|c| json!({ "label": c.label, "path": path(&c.target) }))
            .collect();
        if let Some(o) = v.as_object_mut() {
            o.insert("crumbs".to_owned(), json!(crumbs));
            o.insert(
                "up".to_owned(),
                screen.up.as_ref().map_or(Value::Null, path),
            );
            o.insert("whole".to_owned(), json!(screen.at.whole));
            o.insert("group".to_owned(), json!(plan.group));
            o.insert("made".to_owned(), json!(plan.made));
            o.insert("strings".to_owned(), json!(self.list.strings));
        }
        Ok(v)
    }
}

fn js_err(e: &str) -> JsError {
    JsError::new(&format!("plan view: {e}"))
}

/// Takes the plan data (JSON text).
///
/// # Errors
/// The text is not the plan data.
#[wasm_bindgen]
pub fn plan_update(data_json: &str) -> Result<(), JsError> {
    VIEW.with(|v| v.borrow_mut().update(data_json))
        .map_err(|e| js_err(&e))
}

/// Opens a place and draws it; returns the three lengths and the three buffers.
///
/// # Errors
/// No data yet, or the path names what the data does not have.
#[wasm_bindgen]
pub fn plan_open(path_json: &str, tz: f64) -> Result<Vec<f64>, JsError> {
    VIEW.with(|v| v.borrow_mut().open(path_json, tz))
        .map_err(|e| js_err(&e))
}

/// The state on show, as JSON.
///
/// # Errors
/// Nothing is open yet.
#[wasm_bindgen]
pub fn plan_state() -> Result<String, JsError> {
    VIEW.with(|v| v.borrow().state().map(|s| s.to_string()))
        .map_err(|e| js_err(&e))
}
