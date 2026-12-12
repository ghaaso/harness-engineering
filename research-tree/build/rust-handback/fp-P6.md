# fp-P6 hand-back (Sonnet)
NOT ready, no ready file. Committed in C:/rust-work/units/fp-P6 (7b437b1a); clippy -D warnings clean, fmt done.

Done: every box is a card (whole name, status word), also at levels 2 and 3 (`tree/mod.rs`, `cards.rs`, `lines.rs`). NameWhole, FewerLines, layout_lines, tree, hooks, group, helpers, files, tracks, core pass. A parent's stem is the first leg of its recorded child's branch (one path): Hooks 32 to 26, One session 26 to 19; no starter line dropped.

Two tests are wrong, not the code, and I did not change them:
1. `picture/tests/common/mod.rs` `first_page_inputs` gives facts only to sessions already in each layout's state; finished ones are absent, so FiveWords (and layout_cards, layout_whole) wants a word for 164 boxes whose root has no state. They are drawn "not known", which is true. The loader must add state entries for the facts' sessions.
2. Inline lib test in `lines.rs` (`the_drawn_tree_has_one_solid...`) expects 5 paths; now 4 (stem merged). Change 5 to 4: needs your word.

Tokens: 3.03 M of 3.9 M, 43 calls.
