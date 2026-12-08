//! The session tool's picture in Rust (level 2 of the migration, `migration/PLAN.md` rows 2.1 and 2.2).
//!
//! `layout` is the port of `tool/src/draw.js`: one minute and one level of detail laid out as a flat draw list
//! (FM-15). `logic` is the port of the page logic of `tool/src/app.js` that is not DOM wiring (A-skel-logic).
//! Neither module touches the browser: the glue crate walks the draw list in JavaScript.

pub mod layout;
pub mod logic;
pub mod planview;
pub mod screens;
