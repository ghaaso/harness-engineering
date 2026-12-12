# l1-repair hand-back
Done (commit 937f278c in the copy, ready file empty). Causes: (1) "no live data": fixture folders are named for the main checkout, but targets watch dash(own repo); drive.mjs now gives each target the folders under its names (hard links; the build's reader skips junctions). Both sides then show 34 sessions. (2) The crash: feed() reads /live with node:http, not fetch. (3) build.logFile set; the driver logs each build start.
Test: `--level 1 --only C-024,C-027,C-029,C-041,C-044`: no crash, exit 1. C-029, C-041, C-044 PASS. C-024 FAIL: the 900 s page-run timeout. C-027 FAIL: baseline.json has no C-027; today measures 1004 px (separate file, his approve needed).
Learned: the build exe (target-inst) dates from 25 Nov, older than the server sources, so the gate tested a stale build. 16 fixture copies remain in %TEMP%; 14 GB free.
No hook refusal. Tokens: 7.65 M (limit 2.6 M), 78 calls.
