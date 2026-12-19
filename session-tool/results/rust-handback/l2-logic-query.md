# l2-logic-query hand-back
Done: `logic/query.rs` (ub, hook_pass, files_of, fired, failed_earlier, overlay), committed ed696f47 on u/l2-logic-query; empty ready file written.
Tests: `cargo test -p picture --lib logic::query::tests` passes (2: oracle match against query.json for the four minutes, plus my own overlay test). The oracle test could not pass on the skeleton's empty bodies (they return empty/false); I did not run it separately before coding. Clippy `-D warnings` on picture (all targets) clean; rustfmt applied.
Not done: overlay is checked by a hand-built state, not against the oracle's overlay block (State has no full deserialisation of it).
Hook refusals: none.
Tokens: 0.39 M, 11 calls.
