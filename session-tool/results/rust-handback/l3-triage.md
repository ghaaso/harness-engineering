# l3-triage hand-back
Rows (rust-plan/l3-fix-*.json, Opus build-invariant, step 3.1, skills R M), ranked by C-051 runs fixed per M:
- clone, 1.7 M: 12 runs (tier-hook). Without --clone= the program looks for its clone beside itself: routes unreadable, logs beside the exe. With --clone= all 166 ported-hook runs are equal.
- hook-table, 1.7: got-reminder (1 run); creates the two files below.
- hypothesis-gate, 10.4: 30 runs.
- owner-guard, 15.0: 18 runs. **Beyond cap** (28.8 M in all).

Covered elsewhere: C-046 f (fences, landed), C-046 d (window-net), C-047 (relay, landed), FM-base.test and .release (picture-oracle; glue's tests read the same files), FM-base.fmt (base-lint, window-net, pv-view-4), FM-09.nonode (page-walk), C-033 (measure).

No row:
- C-050: check fault. On Node 24, `node --test <folder>` fails and no `# pass` line is printed. HOOK_BIN in the hook tests needs his approve:.
- Greps: non-code hits. FM-02/03/25: words.txt, fixtures, `.skip(1)`, CSP text. FM-09: `.mjs` in reasons and comments, plus one node call that runs the floor check. Needs an owner record.
- Rest as l1-triage.
- Settings name the main checkout, so in a copy C-051's Node side writes to the real logs.
