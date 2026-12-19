# l2-logic-calls repair (commit e96f4129 on u/l2-logic-calls)

Done: the 5 clippy errors in logic/calls.rs fixed, no allow/expect, same computation. schedule(): `get_mut` in a let chain with `saturating_add` replaces indexing and `+= 1`. busiest_minute(): the minute key is `(floor + 0.0).to_bits()` (u64) instead of an `as i64` cast; only the count of keys is used, so the result is the same.
Tests: `cargo clippy -p picture --all-targets --locked -- -D warnings` clean; `cargo test -p picture --lib logic::calls::tests` 3 of 3 pass (oracle included). Ready file written (empty).
Not done: nothing. Note: `cargo fmt -p picture` also reformatted five other logic files; I restored them, so only calls.rs is committed.
Hook refusals: none.
Tokens: tokens-self found no transcript for the description; not measured (about 12 tool calls).
