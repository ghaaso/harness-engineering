//! Oracle test of unit l2-layout-tracks: its part of draw.js's output on the frozen fixture (`oracle/tracks.mjs` says which).
//! Run `node crates/picture/oracle/tracks.mjs` first.

mod common;

#[test]
fn tracks_matches_draw_js_on_every_layout() -> Result<(), String> {
    common::check_group("tracks")
}
