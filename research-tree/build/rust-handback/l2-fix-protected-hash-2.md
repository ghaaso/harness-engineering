# l2-fix-protected-hash-2: hand-back

Done, commit 3e64b422 in the copy; ready file written. Result in GATE-5-ONLY-RESULT.md.
- protected.sha256: 12 lines renewed (config.toml, item o; the three units' files) and allow-list.txt added, 41 lines. certutil agrees on all 41. Floors unchanged: Cargo.toml and the toolchain file (1.100.0) are the bytes already checked. targets.json measureCmd now takes {repo} {home}. hookBin is newer than crates/hooks: no rebuild.
- Level 1: 2 of 2 hold.
- Level 2: 12 of 18 hold. Failing: FM-01.picture "the 36 behaviour checks fail" (C-004), FM-06.loop "a6d405707b3156e11 ran cargo after its refusal", FM-09.grep "git.rs:481", FM-09.nonode "the reader exits 0 without node on the PATH", FM-27.count "91 cargo build runs", C-047 "e: 1 identifiers".
- Level 3: 10 of 15 hold. Failing: FM-01.hooks "97 runs changed files", FM-06.loop, FM-09.grep, FM-27.count, and FM-02.hash "budgets.json" (written by the level-2 FM-26.size: a checks fault).
- No refusals. About 0.6 M tokens, 30 calls.
