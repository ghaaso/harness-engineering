# l3-loop-rule: hand-back

Done. The Rust gate's FM-06 now works like the fixed Node rule. Each cargo kind keeps its own series in `cargoErr`: a run with errors adds its count, a clean run empties the series, at most 5 are kept. The next run of a kind is refused when its last three counts a, b, c have a > 0, b >= a and c >= b. The shell oracle was regenerated from the fixed Node hook, with 20 FM-06 cases. Commit 4351a88c on u/l3-loop-rule; the ready file is empty.

Tests: `cargo test -p harness-hooks --locked migration_gate` 15/15, including the Node cases both ways. Clippy -D warnings is clean after one fix to my tests.

Not done: C-051. Its 45 recorded payloads hold no cargo PostToolUse, each runs with empty state, and hookBin points at l3-gate's build, so it gives no FM-06 cases.

Hook refusals: none.

Tokens: 2.56 M by tokens-self, 37 calls. That is over the 1.3 M limit.
