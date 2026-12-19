# fp-F8d: hand-back
Commits 898956d1 (Wasm pair, built once into target-l2-gate-3; protected.sha256 re-hashed, no line changed), 61e516b6 (results, shots). targets.json repointed to the copy, uncommitted.
Level 2, 21 ids: 15 hold, 6 fail (runs/fp-F8d-level2.json, .log).
HELD: C-001 C-002 C-003 C-004 C-005 C-006 C-023 C-024 C-027 C-030 C-090 FM-01.data FM-01.breakit FM-base.fmt FM-base.test.
FAILED: C-007 (waiting 0 to 0, working null), C-011 (slowest 22.2 ms vs today 16.8), C-012 (d1/d2 "2|HAP", wanted "1|"), C-021 (204 things of today not on show), C-041 (median 10 ms vs today 3), C-094 (800x600 and 600x800: first waiting box not on page, "0 sessions wait").
Held in fp-F8c, fall now: C-011 only (frame time, possibly machine load). C-023, FM-01.breakit, FM-base.fmt now hold (failed in fp-F8c). C-007/012/021/041/094 are the known open ones.
Page suite: 29 of 29 pass, exit 0 (runs/fp-F8d-pages-test.log).
Shots (shots/, READY.txt): Rust page confirmed (window.__glue loaded, served pair 1604455 bytes). Two looks 60 s apart: same text, same boxes.
- first-page-1870x1050.png: 5 top boxes, 0 "not known" (legend only), started sessions do not hang under starters (two carry a "started by ..., not on show" tab), "finished" shows (2); header 14 waiting (expected ~13); boxes are titles, not MMSA/HERW/..., so the expected list is not matched by name.
- first-page-600x900.png: same, two columns, tree with connectors.
- history-1870x1050.png: one column timeline, gaps, same 5 boxes.
Tokens 2.4 M, 51 calls.
