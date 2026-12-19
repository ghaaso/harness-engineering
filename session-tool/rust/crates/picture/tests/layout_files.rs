//! Oracle test of unit l2-layout-files: its part of draw.js's output on the frozen fixture (`oracle/files.mjs` says which).
//! Run `node crates/picture/oracle/files.mjs` first.

mod common;

#[test]
fn files_matches_draw_js_on_every_layout() -> Result<(), String> {
    common::check_group("files")
}
