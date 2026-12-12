# l1-fix-measure hand-back
Done, committed f5d27e3e in the copy, ready file empty. `reader measure --repo --home` (new measure.rs, main.rs, lib.rs) ports links.mjs and rw.mjs; targets.json measureCmd set (uses target-reader/release/reader.exe, which needs a rebuild to carry the command). Reader clippy -D warnings clean, cargo test -p reader passes (64 + 4).
Port is exact: on the current tree its links (684) and rw equal a fresh run of the JavaScript, byte for byte after key sort.
NOT done: `run.mjs --level 1 --only C-033` still FAILS, 201 facts missing. Cause is drift, not the port: stored tool/data/links.json (617 links, 2026-11-25) and rw.json predate the tree (684 links, line numbers shifted, one rw write count 58 vs 57). Snapshot of the generating commit gives 603, not 617, so it cannot be reproduced. Needs an owner record to regenerate tool/data (I may not edit baselines/oracle).
Tokens 2.20 M, 27 calls. No hook refusal beyond one FM-02 on `.skip(` (rewritten).
