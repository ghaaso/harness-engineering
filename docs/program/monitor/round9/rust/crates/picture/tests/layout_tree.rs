//! Oracle test of unit l2-layout-tree: its part of draw.js's output on the frozen fixture (`oracle/tree.mjs` says which).
//! Run `node crates/picture/oracle/tree.mjs` first.

mod common;

#[test]
fn tree_matches_draw_js_on_every_layout() -> Result<(), String> {
    common::check_group("tree")
}
