# fp-C1a hand-back
Done (commit 2cd93cc3 in C:/rust-work/units/fp-C1a, only `logic/views.rs`): `Switch` + `View::switch` (All/Hooks, says "Already showing"), `step_target`/`step_label` ("Narrower to Hooks", "Narrower to Its files")/`step` (a Toast reason where it cannot go), `wider_step` (reason at All), `open_box` (box body: One session, then Its files), `OpenedBoxes::chevron` (opens in place, Redraw jump:false), and `set_level` now returns AskPick plus a Toast reason (R-015, R-094).
Tests: `cargo test -p picture --lib` 85 pass (the old views oracle too, 6 new tests); clippy -D warnings clean.
Not done: no ready file. Waiting on fp-B2/fp-B3 (the remade oracle, not landed). Wiring for page.rs (C3): `narrower` should call `View::step`, `OpenedBoxes` needs a field on Page; the page's buttons call `switch`.
Refusals: none.
Tokens: 1.10 M, 22 calls.

## Finish
Merged build at cb64c592 (clean, no conflict). `cargo test -p picture --lib logic::views`: 7 pass; clippy -D warnings clean. Ready file written (empty). Open for fp-C3: page calls to View::step, wider_step, switch and Page.opened. Tokens 0.14 M, 6 calls.
