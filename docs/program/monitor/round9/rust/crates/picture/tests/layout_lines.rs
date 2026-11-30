//! Oracle test of unit l2-layout-lines: its part of draw.js's output on the frozen fixture (`oracle/lines.mjs` says which).
//! Run `node crates/picture/oracle/lines.mjs` first.

mod common;

#[test]
fn lines_matches_draw_js_on_every_layout() -> Result<(), String> {
    common::check_group("lines")
}
