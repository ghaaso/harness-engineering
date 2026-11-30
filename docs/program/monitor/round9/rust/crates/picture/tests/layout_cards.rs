//! Oracle test of unit l2-layout-cards: its part of draw.js's output on the frozen fixture (`oracle/cards.mjs` says which).
//! Run `node crates/picture/oracle/cards.mjs` first.

mod common;

#[test]
fn cards_matches_draw_js_on_every_layout() -> Result<(), String> {
    common::check_group("cards")
}
