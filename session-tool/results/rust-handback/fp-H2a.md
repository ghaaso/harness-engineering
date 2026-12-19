# fp-H2a hand-back

Done: `logic/query.rs` (commit b37e64ec, build merged in at 274927e8, ready file written). The overlay now goes by `Known<Status>` and writes no "quiet" or "ended": only his answer (when the session is known to be waiting) and his stop. New `StatusChange` (the reader's JSON), `status_at` (the latest change dated by then; nothing by then gives `NoRecordByThen`), and `statuses_at` (no history gives `not_sent`).

Tests: `cargo test -p picture --lib logic::query`: 15 of 15 pass after fp-B2 and fp-B3 landed. Clippy `-D warnings` is clean. No banned words.

Not done: fp-B3 did not remake `query.json`. The overlay oracle test uses its existing replay case. Nothing calls `statuses_at` yet; the page or the glue has to call it. Today's `state` word is left as it is.

Refusals: none.

Tokens: 3.45 M, 45 calls.
