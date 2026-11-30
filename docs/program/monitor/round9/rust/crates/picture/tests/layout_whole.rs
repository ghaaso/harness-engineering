//! Oracle test of unit l2-layout-whole: its part of draw.js's output on the frozen fixture (`oracle/whole.mjs` says which).
//! Run `node crates/picture/oracle/whole.mjs` first.

mod common;

#[test]
fn whole_matches_draw_js_on_every_layout() -> Result<(), String> {
    common::check_group("whole")
}
