# fp-P7 hand-back (step 8.6)

Done, committed in my copy (9e43e9c5, over u/fp-T1; ready file empty). Only `tree/mod.rs` changed; cards.rs not needed.
Cause: the glue test's layouts 6 and 28 were both wide. Layout 6: a child card beside the opened session stood past the page. Layout 28 (level 0, history): wrapped rows nested deeper than the width.
Fix: `size_card_within(cap)` wraps the name whole inside the card (up to 40 lines, never cut, minimum 150 px wide). Side cards in the focus view are capped to the half-page; `narrow_cards_to_fit` narrows overflowing cards and lays out again.
Tests: glue 14+5, picture --tests, --lib 126, clippy -D warnings, fmt: pass. No test changed; the limit is right.
Not done: the two headless screenshots (no built page in my copy).
Tokens: 1.06 M of 3.0 M, 27 calls.
