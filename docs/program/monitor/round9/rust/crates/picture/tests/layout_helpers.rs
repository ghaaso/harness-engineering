//! Oracle test of unit l2-layout-helpers: its part of draw.js's output on the frozen fixture (`oracle/helpers.mjs` says which).
//! Run `node crates/picture/oracle/helpers.mjs` first.

mod common;

#[test]
fn helpers_matches_draw_js_on_every_layout() -> Result<(), String> {
    common::check_group("helpers")
}
