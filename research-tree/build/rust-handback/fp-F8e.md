# fp-F8e: hand-back
Commits in the copy: 15ac5743 (Wasm pair: picture_bg.wasm 1604455 to 1612616 bytes, picture.js unchanged; built once in target-l2-gate-3; server, reader, session-tool rebuilt; protected.sha256 lists no pair file, so unchanged), 4b34c602 (shots, logs). targets.json frontDir/pluginDir repointed to the copy, uncommitted.
Level 2, 21 ids: 14 hold, 7 fail (runs/fp-F8e-level2.log; no json written).
HELD: C-001 C-002 C-003 C-004 C-005 C-023 C-024 C-027 C-030 C-090 FM-01.data FM-01.breakit FM-base.fmt FM-base.test.
FAILED: C-006 (History 60x slowest 20.8 ms vs today 16.8; 0 over 34 ms, 0 missed refreshes; today's side varied 16.8 to 33.3 inside the run), C-007, C-011 (slowest 24.7 vs 16.8, same kind), C-012 (d1/d2 "2|HAP"), C-021 (204 not on show), C-041 (median 17 ms vs today 5), C-094 ("0 sessions wait" at 800x600 and 600x800).
Against fp-F8d: held there, falls now: C-006 only (frame time). Fell there, holds now: none. The rest are the known open ones.
Page suite: 29 of 29 pass, exit 0 (runs/fp-F8e-pages-test.log).
Shots (C:/rust-work/units/fp-F8e/shots/, READY.txt): Rust page (own server on port 7462 with --front <copy> and --repo; window.__glue present, served pair 1612616 bytes = the new one). Two looks 60 s apart: same boxes and header; no animation running at capture; 1870 shot looked at, nothing overlaps or fades.
- first-page-1870x1050.png: six top boxes (two tabbed "started by ..., not on show"), "finished" shows on 2. (a) His trunk and branches run only above his four boxes; the tabbed boxes stand at the left, clear of his lines. (b) Header 13 wait, 1 not on show; boxes: 1 + 2 + 4 + 5 (own "waits for you" = 1 plus N inside) = 12, plus 1 off show = 13. Adds up.
- first-page-600x900.png: two columns. (a) His trunk runs down the gap between the columns and ends at row 2; tabbed boxes in row 3, clear of it; no line under a box. (b) same header and box numbers.
- history-1870x1050.png: one-column timeline with gaps; the line drops along the boxes' right edge (known; fp-N5 left History unchanged).
Tokens 3.22 M, 58 calls.
