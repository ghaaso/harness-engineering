//! Unit l2-layout-tree. The approved design redraws the tree (a normal tree at every level, no rails, rows that wrap),
//! which no JavaScript draws, so its parity case with draw.js is retired (tests/RETIRED.md) and replaced by property
//! checks from the SRS lines, their expected values taken from the input facts (`common::TreeLine`).
//! Run `node crates/picture/oracle/whole.mjs` and `node crates/picture/oracle/fp.mjs` first.

mod common;

use common::{TreeLine, tree_line};

#[test]
fn tree_keeps_draw_js_where_the_design_is_unchanged_and_its_srs_lines_hold() -> Result<(), String> {
    common::check_group("tree")
}

#[test]
fn a_box_sits_below_the_box_of_the_session_that_started_it() -> Result<(), String> {
    tree_line(TreeLine::ParentAbove)
}

#[test]
fn no_two_boxes_overlap() -> Result<(), String> {
    tree_line(TreeLine::NoOverlap)
}

#[test]
fn the_tree_is_drawn_without_rails() -> Result<(), String> {
    tree_line(TreeLine::NoRails)
}
