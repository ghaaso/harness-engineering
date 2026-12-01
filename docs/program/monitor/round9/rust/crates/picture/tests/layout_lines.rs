//! Unit l2-layout-lines. The approved design draws a line only from a starter on show (solid when recorded, dashed when
//! worked out, none when not known), which no JavaScript draws, so its parity case with draw.js is retired
//! (tests/RETIRED.md) and replaced by property checks from the SRS lines, their expected values taken from the input
//! facts (`common::TreeLine`). Run `node crates/picture/oracle/whole.mjs` and `node crates/picture/oracle/fp.mjs` first.

mod common;

use common::{TreeLine, tree_line};

#[test]
fn lines_keeps_draw_js_where_the_design_is_unchanged_and_its_srs_lines_hold() -> Result<(), String>
{
    common::check_group("lines")
}

#[test]
fn a_line_into_a_box_only_from_a_starter_on_show_solid_or_dashed_by_how_it_is_known()
-> Result<(), String> {
    tree_line(TreeLine::StarterLines)
}

#[test]
fn no_more_lines_than_today() -> Result<(), String> {
    tree_line(TreeLine::FewerLines)
}
