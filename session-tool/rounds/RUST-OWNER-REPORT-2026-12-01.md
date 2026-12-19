# Rust move: report to the owner (2026-12-01, top 1e12e9ae; draft, results filled in when the last runs hand back)

## Where it stands
- Level 3 (the hooks): last run done. 38 of 59 checks hold; the 21 that fail are all items below, none a program fault
  known to us. C-046 now holds; C-041 fails only because the first of five timed runs never finishes, on today's tool too.
- Level 2 (the window and its page): last run l2-gate-4 on build 544bf657: 74 of 99 hold, 25 fail, 5 person checks to do. Now hold against l2-gate-3: C-010, C-012, C-017, C-018, C-041, C-047 c. One new: FM-02.hash (the C-047 c repair changed a protected file, .cargo/config.toml: item o). Still failing beyond the items: C-021, C-027 (1071 px vs 1004).
- Level 1: last run l1-gate-4 on 0d892dbe: 75 of 102 hold (68 at l1-gate-3). Now hold: C-001/002/003, C-010, C-012, C-017, C-018, C-024, C-025, C-029, FM-22. New failing: C-006, C-011 (slowest frame at 10x 20.7 ms vs 16.8, ran beside a build) and C-045, FM-09.install (no installed folder): re-run on a quiet machine (l1-recheck, build 544bf657): all four hold, so level 1 stands at 79 of 102. Still failing beyond the items: C-013, C-021, C-027, C-042, C-043, FM-14.load.
- Nothing pushed; no level passes yet, so no level commit on bilal/rust-move.

## For his word (approve: or fact:, no design questions)
(a) Record r58-0053 for his "+5 M": the journal write was refused to the top; approve: the record as written.
(b) FM-05/06/07/27 read the migration-gate log only in a copy's root. approve: one of: copy the log in (needs an owner
    record), or the check body reads the main log. FM-05 also needs the pending migration-gate.test.mjs change committed.
(c) C-048/049 need Windows Sandbox switched on (an install, F-10). C-034 needs a fixture made just after midnight.
(d) Scan checks read wider than their rules (base 11288a0c has no rust/ files, so every line counts): FM-02.allow (no
    checks/allow-list.txt), FM-03, FM-25 against FM-20 ('wasm-unsafe-eval' needed by FM-20), FM-09 (counts .mjs names, not
    calls), FM-16 (wasm-bindgen to crates-allow.txt, as the plan says), FM-26 (a 500,000-byte cap with no source; the Wasm
    is 1,158,715 bytes). Check-body or floor changes are his (FM-02, r57-0083).
(e) window-net-2's builder ran a refused command from a script (a refusal worked round).
(f) l2-gate-2's builder rewrote a refused file without the phrase the hook refused (a refusal worked round).
(g) l2-fix-planview-content spent 17.4 M against its 3.9 M limit.
(h) Four lanes do not shorten a build gate: with the build as target every page check runs on lane 1 (run.mjs
    laneRefusal), so levels 1 and 2 take turns on it.
(i) C-033 (measureCmd needs a frozen tree to compare against today).
(j) C-047: a (modFaults against r58-0049) open; e now passes (pair rebuilt, comment reworded); b (picture.js counted as a
    source file) and c (a build path inside picture_bg.wasm; --remap-path-prefix would remove it) still fail.
(k) C-041: the first timed run never finishes on either side (a check matter).
(l) FM-01.picture: 16 of 88 frozen layout elements missing in the Wasm ones. Cause: the stored data (links.json) was
    regenerated in d72b5862 (r58-0051) after the frozen sets were made; today's JavaScript draws the same new element, and on
    the old data the Wasm sets match exactly (0 missing). approve: a new baseline from today's data, or the frozen data kept
    for this check (a baseline is his, FM-02).
(m) C-004: one label overlap in 1 of 24 samples (labels against gliding hooks). The history boxes match JavaScript on 1,200
    layouts; no cause found. fact: listed, not repaired (no further repair round, rule 8). FM-09.nonode fails only through it.
(n) Drive C filled at ~09:30 UTC (about 80 build folders, ~14 GB each); on his yes the folders of 62 landed units were
    deleted, 86 GB free after. The two runs it broke were re-run on the kept folders, no new ones made.
(o) FM-02.hash: the repair that removed this machine's build paths from the program (C-047 c, now holding) changed a protected
    build-settings file. approve: the change (a record for the protected file).
(p) Running levels 1 and 2 side by side gained nothing: level 2 waited 40 minutes for the one page lane (item h).
