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
