# l2-logic-jump hand-back
Done: `jump_items`, `session_using`, `jump_go` in `logic/jump.rs` (commit bd3857f0 in C:/rust-work/units/l2-logic-jump). The skeleton's empty bodies failed the oracle test first (jumpItems "" at 8645: got [], want T7). Ready file written (empty).
Tests: `cargo test -p picture --lib logic::jump::tests` passes (1 of 1, against oracle/jump.json). `cargo clippy -p picture --all-targets`: no errors or warnings in jump.rs, crate clean.
Not done: `cargo fmt --check` still flags jump.rs, as it does the skeleton's test code (not reformatted). `jump_go` returns effects (Redraw/Flash/Toast); the oracle's go cases (level, open, sel, flash, toast) are not compared by the Rust test.
Hook refusals: none.
Tokens: 0.85 M, 21 calls.
