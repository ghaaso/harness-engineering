//! Unit l2-layout-cards. The approved design draws box cards that grow with their name, say one of five words and hold
//! what came of a session, which no JavaScript draws, so its parity case with draw.js is retired (tests/RETIRED.md) and
//! replaced by property checks from the SRS lines, their expected values taken from the input facts
//! (`common::TreeLine`). Run `node crates/picture/oracle/whole.mjs` and `node crates/picture/oracle/fp.mjs` first.

mod common;

use common::{TreeLine, tree_line};

#[test]
fn cards_keeps_draw_js_where_the_design_is_unchanged_and_its_srs_lines_hold() -> Result<(), String>
{
    common::check_group("cards")
}

#[test]
fn a_box_shows_its_name_whole() -> Result<(), String> {
    tree_line(TreeLine::NameWhole)
}

#[test]
fn a_box_says_one_of_the_five_words_of_a_session_inside_it() -> Result<(), String> {
    tree_line(TreeLine::FiveWords)
}

#[test]
fn a_session_with_sub_sessions_is_one_box_on_the_first_page() -> Result<(), String> {
    tree_line(TreeLine::OneNodePerBox)
}

#[test]
fn the_sessions_that_wait_for_him_are_those_whose_status_says_so() -> Result<(), String> {
    tree_line(TreeLine::Waits)
}
