//! Oracle test of unit l2-layout-group: its part of draw.js's output on the frozen fixture (`oracle/group.mjs` says which).
//! Run `node crates/picture/oracle/group.mjs` first.

mod common;

#[test]
fn group_matches_draw_js_on_every_layout() -> Result<(), String> {
    common::check_group("group")
}
