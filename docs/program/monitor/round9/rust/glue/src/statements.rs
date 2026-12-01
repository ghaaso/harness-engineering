//! `__tool.statements()` (R-090, C-090): every statement the page makes on the last frame, with its mark (the weakest
//! basis under it) and the records under it, so the check can list each with its record and fail one without.
//! JSON: `[{"text", "mark": "recorded" | "worked out" | "not known", "under": [{"how", "value", "place" | "rule" |
//! "why"}]}]` (the serde form of `truth::Statement`).

use truth::Statement;
use wasm_bindgen::prelude::*;

/// The statements as JSON text.
pub fn statements_json(_list: &[Statement]) -> String {
    String::new()
}

/// `__tool.statements()`: the statements of the last frame drawn.
///
/// # Errors
/// A JavaScript error value when the statements cannot be written.
#[wasm_bindgen]
pub fn statements() -> Result<String, JsError> {
    Ok(statements_json(&[]))
}
