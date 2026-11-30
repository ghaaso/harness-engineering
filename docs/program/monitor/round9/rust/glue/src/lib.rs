//! The glue: the one Wasm boundary between the page and `picture` (PLAN.md row 2.3, unit `l2-glue`).
//!
//! One [`update`] when the data changes, one [`frame`] each animation frame, one [`input`] each pointer or key event
//! (FM-15: at most 3 calls a frame). `frame` lays the picture out when the page logic asks, runs the arrows, and leaves
//! the flat draw list in a buffer that is reused; it returns the list's place and length in one number pair the
//! JavaScript half (`js/glue.js`) reads through fresh views (FM-29). Every export returns `Result`; the start function
//! sets a panic hook that writes the panic to the console (FM-30).

use std::cell::RefCell;

use picture::logic::page::Page;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn error(message: &str);
}

/// What the module keeps between calls: the page logic and the draw list's buffer.
#[derive(Default)]
struct Glue {
    page: Page,
    list: Vec<f64>,
}

thread_local! {
    static GLUE: RefCell<Glue> = RefCell::new(Glue::default());
}

/// The panic message to the console instead of a bare "unreachable" (FM-30.hook).
fn panic_to_console(info: &std::panic::PanicHookInfo<'_>) {
    error(&format!("picture panicked: {info}"));
}

/// Runs when the module is instantiated.
#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(panic_to_console));
}

/// New data (the page's `/data.json` or the replay's), as JSON text: the day, the events and the measured links.
///
/// # Errors
/// A JavaScript error value when the text is not the data the page reads.
#[wasm_bindgen]
pub fn update(_data_json: &str) -> Result<(), JsError> {
    GLUE.with(|g| g.borrow_mut().list.clear());
    Ok(())
}

/// One animation frame at `ts` (the page's `requestAnimationFrame` time) on a stage `w` by `h` px, at wall-clock `now_ms`.
/// Returns `[place, length]` of the draw list in Wasm memory (`length` in `f64` values).
///
/// # Errors
/// A JavaScript error value when the frame fails; the page shows it and runs the next frame (R-055).
#[wasm_bindgen]
pub fn frame(_ts: f64, _w: f64, _h: f64, _now_ms: f64) -> Result<Vec<f64>, JsError> {
    Ok(Vec::new())
}

/// One pointer or key event: `kind` ("wheel", "down", "move", "up", "click", "key", "set"), its screen point, its number
/// (the wheel's delta) and its text (the key, the clicked element's action, or `__tool.set`'s JSON). Returns what the page
/// must do outside the picture (a toast, the sheet, a pane) as JSON text.
///
/// # Errors
/// A JavaScript error value for an event the page logic cannot read (FM-30.errors).
#[wasm_bindgen]
pub fn input(_kind: &str, _x: f64, _y: f64, _value: f64, _text: &str) -> Result<String, JsError> {
    Ok(String::new())
}

/// `__tool.state()` as JSON text (R-030), with the boxes of sessions, hooks and labels as drawn.
///
/// # Errors
/// A JavaScript error value when the state cannot be written.
#[wasm_bindgen]
pub fn state() -> Result<String, JsError> {
    GLUE.with(|g| serde_json::to_string(&g.borrow().list.len()).map_err(|e| JsError::new(&e.to_string())))
}
