//! The page logic of `tool/src/app.js` that is not DOM wiring (PLAN.md row 2.2): the calls of the day and their
//! schedule, what a session did by a given minute, the camera, the wheel rule and the dragged box, the four views and the
//! steps between them, the jump list, the replay clock and the arrows of one frame. The glue (`rust/glue`, row 2.3) keeps
//! one [`page::Page`], calls `update` when data changes, `frame` once an animation frame and one input call a pointer
//! or key event (FM-15); nothing here touches the browser.
//!
//! Units of phase B, one a module group, each with its JavaScript oracle in `oracle/` (`node oracle/oracles.cjs <group>`
//! runs today's `app.js` on the frozen fixture through `oracle/harness.cjs` and writes `oracle/<group>.json`):
//!
//! | unit | modules | oracle |
//! |---|---|---|
//! | `l2-logic-calls` | [`calls`] | `calls.json` |
//! | `l2-logic-query` | [`query`] | `query.json` |
//! | `l2-logic-camera` | [`camera`] | `camera.json` |
//! | `l2-logic-aim` | [`aim`] | `aim.json` |
//! | `l2-logic-views` | [`views`], [`page`] (the input rules have no callable oracle of their own: they stay with the views, whose oracle fires the page's own listeners) | `views.json` |
//! | `l2-logic-jump` | [`jump`] | `jump.json` |
//! | `l2-logic-clock` | [`clock`] | `clock.json` |
//! | `l2-logic-arrows` | [`arrows`] | `arrows.json` |
//!
//! Numbers stay `f64` and go through `crate::layout::js` (FM-04): `Math.round`, `Math.max`, `Math.min`, `===` on numbers,
//! stable numeric sorts.

pub mod aim;
pub mod arrows;
pub mod calls;
pub mod camera;
pub mod clock;
pub mod find;
pub mod jump;
pub mod page;
pub mod query;
pub mod views;

use std::fmt;

/// An error of the page logic; the glue turns it into a JavaScript error value (FM-30: exports return `Result`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogicError {
    /// Input the page cannot use (a malformed update or event), with what was wrong.
    BadInput(String),
    /// A view or session named that the data does not hold.
    Unknown(String),
}

impl fmt::Display for LogicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadInput(why) => write!(f, "bad input: {why}"),
            Self::Unknown(what) => write!(f, "not in the data: {what}"),
        }
    }
}

impl std::error::Error for LogicError {}

/// Helpers of the oracle tests: numbers compared as `f64` (the JavaScript view, FM-01), so `8640` and `8640.0` are one.
#[cfg(test)]
pub(crate) mod testing {
    use serde_json::{Number, Value};

    /// Every number as an `f64`, recursively.
    pub fn norm(v: &Value) -> Value {
        match v {
            Value::Number(n) => n
                .as_f64()
                .and_then(Number::from_f64)
                .map_or(Value::Null, Value::Number),
            Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
            Value::Object(o) => {
                Value::Object(o.iter().map(|(k, x)| (k.clone(), norm(x))).collect())
            }
            other => other.clone(),
        }
    }

    /// `Ok` when `got` equals the oracle's `want`; otherwise both, shortened, in the error.
    pub fn same(what: &str, got: &Value, want: Option<&Value>) -> Result<(), String> {
        let want = want.ok_or_else(|| format!("{what}: the oracle has no such value"))?;
        if norm(got) == norm(want) {
            return Ok(());
        }
        let cut = |v: &Value| v.to_string().chars().take(400).collect::<String>();
        Err(format!("{what}: got {} want {}", cut(got), cut(want)))
    }

    /// The oracle file's text parsed.
    pub fn oracle(text: &str) -> Result<Value, String> {
        serde_json::from_str(text).map_err(|e| e.to_string())
    }
}
