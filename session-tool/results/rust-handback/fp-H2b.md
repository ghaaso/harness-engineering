# fp-H2b hand-back (clock.rs, point 9 playback)

Built, committed in C:/rust-work/units/fp-H2b (fed49681). NOT landed-ready: no `_ready/fp-H2b` file yet.
Waiting on: fp-F1b's units (fp-B2, fp-B3: remade oracle files), not in `_landed` after about 4 min (brief allows 40).
Done: `Clock` holds `origin_ms`, `tracks` (per session `StatusStep` list) and `shown`; `statuses_at(m)` and
`status_in_force` pick the change in force at the minute; `set_page` and `play_from` fill `shown`. No change in force by
then gives `Known::NotKnown` (`NoRecordByThen`, or `NoRecord` with no changes), never a word.
Tests: `cargo test -p picture --lib logic::clock` 4 of 4 pass (2 old oracle tests, 2 new with hand-made data); clippy
`-D warnings` clean. The remade clock.json oracle is not yet tested; the new status cases are not in it.
Tokens: calls 26, 1.46 M (limit 3.03 M).

## Finish
Merged build at eb638977 (clean, no conflict). Tests `logic::clock` 4 of 4 pass; clippy `-D warnings` clean on picture. Ready file written (empty). Open for other units: the remade clock.json oracle has no status cases; `origin_ms` and tracks filled from the reader are later wiring. Tokens: 5 calls, 0.13 M (limit 3.03 M).
