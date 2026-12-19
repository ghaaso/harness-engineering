# tr-U7 hand-back

Done: a live window (http, no `?replay`) empties the replay's sessions, events, waits and owner messages before the first draw and toasts "Reading your sessions"; `?replay` and file:// are unchanged (data lines 241-323 untouched). Commit aac827d4 on u/tr-U7; ready file made.

Tests: new `a_live_start_never_draws_the_bundled_replay` in crates/server/tests/serve.rs (serves the real page; guard before every first use). Fails on the old page (no guard), passes now; `serve` 2 of 2 pass; fmt clean. The emptying was also run in node on the real data: 20 sessions to 0, parts 79 kept. No browser run.

Not green, not mine: `cargo clippy --workspace` stops on reader `convert.rs:38` dead field `open_wait`. `cargo test --workspace --no-fail-fast`: failures only in reader (fp_app_records, fp_convert, fp_oracle, fp_starter, fp_status) and glue `fp_waits_counts`. None touch my files. Not run on the base.

Not done: replay `replayStart/End`, MEASURED links from the replay and the `bar()` text stay (U8). A page check that reads `window.TOOL_DATA` in a live start now sees it empty.

Refusals: none. Own set-up: none. Tokens: tokens-self found no transcript for this label.
