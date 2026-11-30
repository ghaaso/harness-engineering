//! Oracle test of unit l2-layout-hooks: its part of draw.js's output on the frozen fixture (`oracle/hooks.mjs` says which).
//! Run `node crates/picture/oracle/hooks.mjs` first.

mod common;

#[test]
fn hooks_matches_draw_js_on_every_layout() -> Result<(), String> {
    common::check_group("hooks")
}
