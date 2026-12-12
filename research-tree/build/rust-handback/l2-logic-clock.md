# l2-logic-clock

Done: `logic/clock.rs` built (Clock::new, step, set_playing, set_speed, play_button, toggle, nudge, scrub, set_page, play_from, perf) from app.js; committed 06a4f45c in C:/rust-work/units/l2-logic-clock; ready file written (empty, Rust unit).
Tests: `cargo test -p picture --lib logic::clock::tests` 2 passed (both failed on the skeleton's stub bodies, as expected before the code). `cargo clippy -p picture --all-targets -D warnings` clean; rustfmt clean for clock.rs.
Notes: `last_idx` is now `Option<usize>` (JS starts at -1); the hook-count search is a private `upper_bound` in clock.rs, because `query::ub` is still a stub (l2-logic-query not landed). Live paths (follow, live History) are written from app.js but the oracle covers the replay only.
Not done: nothing. No hook refusal.
Tokens: 0.98 M, 22 calls.
