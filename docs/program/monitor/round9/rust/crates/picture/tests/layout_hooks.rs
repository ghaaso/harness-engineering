//! Oracle test of unit l2-layout-hooks: its part of draw.js's output on the frozen fixture (`oracle/hooks.mjs` says which)
//! for every layout but the first page's. On the first page the hooks are one block, which no JavaScript draws, so each
//! SRS line he approved for it is a test of its own (fp-B7; `common::BlockLine`).
//! Run `node crates/picture/oracle/hooks.mjs` and `node crates/picture/oracle/fp.mjs` first.

mod common;

use common::{BlockLine, hooks_block};

#[test]
fn hooks_matches_draw_js_on_every_layout() -> Result<(), String> {
    common::check_group("hooks")
}

#[test]
fn the_first_page_draws_the_hooks_as_one_block() -> Result<(), String> {
    hooks_block(BlockLine::OneBlock)
}

#[test]
fn a_click_on_the_block_opens_the_hooks_view() -> Result<(), String> {
    hooks_block(BlockLine::OpensHooks)
}

#[test]
fn every_hook_anchor_of_the_first_page_lies_on_the_block() -> Result<(), String> {
    hooks_block(BlockLine::ArrowsLand)
}

#[test]
fn every_hook_of_the_first_page_is_drawn_one_opening_away() -> Result<(), String> {
    hooks_block(BlockLine::OneOpeningAway)
}

#[test]
fn the_block_counts_the_refused_and_failed_marks_and_names_who_failed() -> Result<(), String> {
    hooks_block(BlockLine::ResultsCounted)
}

#[test]
fn the_block_draws_each_count_with_the_mark_of_the_facts_under_it() -> Result<(), String> {
    hooks_block(BlockLine::CountsMarked)
}

#[test]
fn the_block_says_a_read_time_nobody_gave_as_not_known() -> Result<(), String> {
    hooks_block(BlockLine::ReadTimeNotKnown)
}
