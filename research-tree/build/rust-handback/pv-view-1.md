# pv-view-1: hand-back

Done: `crates/picture/src/planview/` (data, shape, screen, levels, tests) gives the five screens as plain data. The oracle is `oracle/gen.mjs`, which runs poc.html's own script on data.json for 106 places; input.json and expected.json are frozen. Commit 4cd4c403 in the copy; ready file written.

Tests: `cargo test -p picture --lib planview::` 6 of 6 passed. Two planted faults gave 28 differences, so the oracle catches them. There was no skeleton, so no run on empty bodies.

Not done: clippy found 2 small faults in my files, both fixed. Clippy was not re-run after the fix because the gate refused, word for word: "migration gate (FM-06): FM-06: the last cargo runs left 0, 0, 4 errors, two runs in a row without fewer; stop and report, a restart from the brief with the error added beats more repair." (The 0s were clean runs.) I added `pub mod planview;` to lib.rs, which my row does not name. pv-view-2 adds `pub mod draw;`.

Tokens: 7.64 M (limit 7.2 M), 57 calls.
