# l2-skel-fix hand-back
Done: both clippy errors fixed, no function body changed, no #[allow]. In `logic/jump.rs` the unused `Helper` import moved from the top `use` into the test module (only the tests use it; l2-logic-jump re-adds it at the top if its code needs it). In `logic/arrows.rs:152` `got.len() * 2` is now `got.len().saturating_mul(2)`.
Test: `cargo clippy -p picture --all-targets --locked -- -D warnings` exits 0 (it failed on both errors before). Committed in the copy (0f1e1d6d, branch u/l2-skel-fix); ready file written (empty).
Not done: no cargo fmt (it reformats the other logic files, which are other units'); no oracle test (none for this row).
Hook refusals: none.
Tokens: 0.35 M, 14 calls (tokens-self).
