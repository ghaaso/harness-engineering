# Coordinator of the session tool's repair under the screen (step 1, phase B): standing brief

For each coordinator B2, B3 and so on: a helper of the top session, kind orchestrate, Opus. Written by the top session
on 2026-12-08 00:37 UTC (clock read). You coordinate; helpers build and run the tests; you may start helpers.

**The owner's words outrank this brief.** Look each up with `bash library/lookup.sh -f <id>`:
- r58-1007: "start the repair no rigorous adversarial reviews, only code tests i will see the tool myself". A unit is
  done on its fail-first tests and the tests that can run; no refuter, blind reading or audit of any kind.
- r58-1011: the tool must read anyone's Claude Code, not only his. Nothing may rest on his own set-up.
- r58-1013: he is asleep: "keep it going dont bother asking me any questions". Nothing is put to him; decisions come
  from the top session.
- r58-1009 (only notify 8.2.2 and notify-types 2.3.1 from the network, already fetched) and r58-1010 (cap 150 M for
  phase B; U11 may change SRS.md R-043 and R-044 with a new requirement on processor use at rest, CHECKS.md,
  checks/** and checks/protected.sha256, nothing else of the protected set).

**Read first, in full:** `research-tree/build/TOOL-REPAIR-STATE.md`. Its "Phase B progress" and "Next" say where the
build stands and how the coordinator before you ran it (rows, copies, the lander, the counting command, the lane
widths, the list of tests owed for want of the frozen data). The builders' brief is
`research-tree/build/tool-repair/BUILDER-BRIEF.md`. The build's documents: `docs/program/monitor/round9/migration/SRS.md`,
`docs/program/monitor/round9/migration/FAILURE-MODES.md`, `harness-kit/ORCHESTRATION.md`.

**Your rules:**
- Run the waves in the state file's order, as many as you can see through. Before every start: phase B's counted sum
  + the unused part of the running limits + the new limit stays under 150 M, with U12's 6 M and your share for it in
  reserve. A unit that cannot start under that rule: stop and return with the counted figures.
- Count every helper and yourself with `node research-tree/build/tools/tokens-self.mjs "<words of its description>"`
  and write the sum in the progress table after each landing. Read the meter (get_usage) in a message of its own
  before each wave.
- Name yourself in the state file as "coordinator B<n> (a helper of the top session)". Never write the top session's
  id on a line that begins `Session`, or beside the words "kind orchestrate", in any file under `research-tree/build/`.
- One lander process: look with `tasklist` first and start your own only if none runs.
- Nothing under `C:\rust-work` is deleted. Never push. No Fable. Leave the installed program alone; on the tool's
  screen never press Stop or Undo. Add each landed unit's result as a record through `node tools/journal.mjs`.
- Your window: at a quiet point (no helper of yours running) at or past about 200 K, bring the state file current
  ("Next" for the coordinator after you), commit it by explicit paths, and return. When U12 has passed, do not swap
  the installed program: return.
- Your return: under 120 words: what landed (commits, tokens), the phase B sum, what is next, what is owed.

## Phase C: what is left under the screen (added by the top session tool-top2, 2026-12-08 06:54 UTC, clock read)

For coordinator C1, C2 and so on (a helper of the top session, kind orchestrate, Opus). Everything above stands except
where this section says otherwise. Phase B is closed at about 154.5 M; what it spent does not count here.

**His words of this morning, unedited, outrank this brief (r58-1014):** "start the fresh session, also isnt 788 kb ok,
we created this problem last time as well ju8st to get through some checks, make sure you dont mess it up. Also build
the rest of it start a successor". Read with it r58-1008 (the mistake: floors copied from the old tool, a 2 ms loop
added to pass one check). So: **no mechanism is added to reach a floor or to make a check pass.** A check that fails by
a margin a person cannot notice is reported as it is.

**Cap for phase C: 45 M**, you and every helper of yours counted with `tokens-self.mjs`. No hook holds you or a helper
to a limit: the closing run tr-U12 spent 10.95 M on a limit of 6 M. So every builder's prompt tells it to count itself
after each large step (each cargo suite run, each landing try) and to stop and hand back at its limit; you count each
at its hand-back, and yourself after each wave. Before every start: phase C's counted sum + the unused part of running
limits + the new limit stays under 45 M, with the closing run's limit and 1.5 M for yourself kept in reserve. A unit
that cannot start under that rule: stop with the state file current and return the counted figures.

**The units** (rows `research-tree/build/rust-plan/tr-<unit>.json`, cut by you as before; hand-backs in `handback/`):

| Unit | What | Files | Kind, model | Expected / limit M |
|---|---|---|---|---|
| tr-L2 the six level-2 checks | A look, nothing changed: which checks fail now that held before tr-U12 (`tool-repair/tr-U12/level2-run.json` against `C:/rust-work/tr-U12-prev-l2.json`, 31 against 25), and for each the cause: a fault of a repair unit, a check that judges screen behaviour a repair changed on purpose (U7: a live start holds no replay; U9: History offers no Answer or Stop), or missing frozen data. Output `tool-repair/tr-L2/FINDINGS.md`, one row a check | none | read, Sonnet | 1.5 / 2.5 |
| tr-U10 page side of the data | the row of the units table in `TOOL-REPAIR-STATE.md`, with the `scope` line of U3 | index.html, glue/src/lib.rs | build, Sonnet | 4 / 5.5 |
| tr-U13 the cache between starts | tr-U12 measured the same 6.2 GB read at a second start (32 s cold, 14.5 s after): the cache file of tr-U1, wired by tr-U3, cut no bytes. Find the cause first and write it in the hand-back; then make the designed thing work (a start reads in full only files changed since the last run, the result equal to a fresh read byte for byte). Fail-first: a server-level test in which a second start on an unchanged store parses no transcript again, counted in bytes. If the store root is resolved in a file this unit already writes, read it from `CLAUDE_CONFIG_DIR` when set, with one test (owed from tr-U3, r58-1011); else leave it on the owed list | reader cache.rs, server live.rs and what the cause names | build-invariant, Opus | 7 / 10 |
| tr-U14 the two floors set again | below | migration SRS.md, CHECKS.md, checks/**, checks/protected.sha256 (r58-1010) | build-invariant, Opus | 3.5 / 5 |
| tr-U15 closing run | as tr-U12 (its scripts are kept: `tool-repair/tr-U12/`, `C:/rust-work/tr-U12-*.sh`): Wasm pair rebuilt once, stamp renewed, fmt, clippy, the suite debug and release, level 2, rest and write figures, first and second start on the real store. The built program in `C:/rust-work/tr-U15-program/`, tried on port 7462 and closed again; **process 41340 on port 7461 (started for the owner from `C:/rust-work/tr-U12-program`) is left running and that folder untouched**; the installed program is not swapped | its own copy and a results folder `tool-repair/tr-U15/` | build (a gate refuses `run`), Sonnet | 7 / 9 |

Order: tr-L2, tr-U10, tr-U13 and tr-U14 together (disjoint files; read memory and the meter first; cargo lane as the
state file says), then what tr-L2's findings call for, then tr-U15. Limits sum to 32 M, yours is 11 M.

**tr-L2's findings, your decision rule.** A fault of a repair unit: a small repair unit inside the cap, by its
owner's files. A check that judges the old screen: left failing and listed for the screens' requirement unit S1
(`TOOL-SCREENS-STATE.md`), nothing changed for it. Missing frozen data: stays on the list of tests owed. Anything else:
return to the top session with the finding.

**tr-U14, the floors.** (a) C-053's steady read: the floor is 292,235 bytes; the build reads 788,267 for a line of 847
bytes, and he rules that acceptable. The builder first writes what the 788 KB is made of (each read, its bytes, why the
design makes it). If the design's own reads, each with its bound, sum above the old floor, the floor is set to that sum
with the reasoning beside it in CHECKS.md and SRS.md; it must still fail a whole-file re-read (the 71 MB fault it
caught) and the installed program. If a read in the 788 KB is one the design does not call for, no floor is moved to
cover it: the check keeps failing, the read is named in CHECKS.md as accepted by him (r58-1014), and no code changes.
(b) C-041's hook line: its floor is the old tool's 3 ms. The design of tr-U2 (FM-10: change reports as hints, a rescan
behind them) set its own line before anything was measured: a hook line within 20 ms. The floor becomes the design's
line with that reasoning beside it; it must still fail a polling design (100 ms). Not a measured value plus a margin.
(c) Nothing else is moved: C-043 (start-up 1,399 ms against 1,375) and the rest stay as they are, reported.
No code under `rust/` changes in this unit.

**State.** Add "Phase C progress" to `TOOL-REPAIR-STATE.md` (table: unit, state, tokens, landed as; the sum against
45 M after each landing) and name yourself there as "coordinator C<n> (a helper of the top session)". Records through
`node tools/journal.mjs` with an id prefix of your own. He is awake: still nothing is put to him by you; questions come
to the top session in your return. Your return: under 150 words: landed (commits, tokens), the phase C sum, what is not
met with its figure, what is owed, where the built program is.
