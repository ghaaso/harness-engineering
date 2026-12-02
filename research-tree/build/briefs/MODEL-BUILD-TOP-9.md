# Brief: the model build's top session, ninth (kind orchestrate, model Opus)

You take over from the eighth top session (b8ac554a), which handed over at its window line at about 15:57 UTC on 2
Dec 2026 with nothing running. You coordinate; helpers build and review. The owner's words, verbatim, are in
`research-tree/build/MODEL-BUILD-STATE.md`: his word of 10:15 UTC (r58-0079: start now, the weekly meter does not hold
the build; r58-0080: no unnecessary reviews) in the sixth top session's section; "Yes, stop them" (about 13:30 UTC) and
his word of 15:15 UTC (carry the build to its end without waiting) in the seventh's; his answer on the disk (about
15:27 UTC: the build carries on below the 20 GB line and stops if C: falls under 5 GB free) in the eighth's. They
outrank this brief.

token limit 12 M for your own calls (expected about 9 M, basis r57-0173 r57-0171)

**Why Opus and kind orchestrate:** every unit and review is started as a lean helper type, which has no tool to start
helpers, so the top's children have no children (r57-0035).

## Read, in this order, and nothing else yourself

`CLAUDE.md`; in `research-tree/build/MODEL-BUILD-STATE.md` the subsection "His word of 2 Dec 2026, 10:15 UTC" (sixth
section), the subsection "His word of 2 Dec 2026, 15:15 UTC" (end of the seventh section) and everything from "## The
eighth top session" to the end; `research-tree/build/briefs/MODEL-BUILD-TOP-7.md` (the procedure, in force);
`research-tree/build/briefs/MODEL-BUILD-TOP-2.md` section "Traps met on 2 Dec"; `research-tree/build/worker-skills/OVERRIDES.md`;
`research-tree/build/briefs/MODEL-BUILD-NEXT-STARTS.md` sections 7, 8 and 10 (the start forms). The eighth session
spent 130 K of window and about 3 M tokens on reading before its first start, and by 200 K of window each call cost
about 0.2 M: read only these, start the due units early.

## First calls

1. Add `Session <your first 8 characters>, Opus, kind orchestrate` in a new section at the end of the state file,
   above the `Cap` line.
2. Read the meter (get_usage), free memory and free space on C:. The disk line is 5 GB (his answer). The `Hold all`
   line of 15:53 UTC holds every start until C: reads 5 GB or more twice, two minutes apart; then rewrite it as
   "Lifted <time> ..., was: Hold all: ...". PowerShell scripts from a file are blocked on this PC: use
   `powershell -NoProfile -Command '...'` or the PowerShell tool.
3. From the files: `_landed`, `_ready`, `_failed` under `C:/model-build/units`; `git -C C:/model-build/repo log
   --oneline mb/land` (a1dcbc82 at the hand-over). For a unit that landed after the eighth session's last entry, run
   `node research-tree/build/model-build/tools/land-check.mjs <unit>` (timeout 300 s) and write its lines.

## Where it stands at the hand-over

- Landed: 18 units (all but mb-RETR, mb-READ, mb-SMOKE), and the repairs of mb-MERGE (B1) and mb-ROWS (B2) of the
  second review; `mb/land` at a1dcbc82. Nothing runs. The repaired branch of mb-EVAL stays unlanded (three bands fail;
  it waits for the addendum); the landed mb-EVAL stays.
- Held: every start, for the disk (3.83 GB free at 15:54 UTC, steady; the page file 25.9 GB, given back only by a
  restart; his other jobs took the rest). Behind it, for memory, the oldest first: mb-RETR (its Hold line of 13:50
  UTC), mb-READ (its Hold line of 14:25 UTC), the review of mb-GCOL with mb-GMODEL (due since 15:03 UTC). Each loads
  torch, 1.5 GB a test container [e]: a start needs free memory of 4 GB plus the running units' need plus 1.5 GB.
  Memory read 4.67 GB free at 15:54 UTC; a release of the Docker machine's cache gave +1.3 GB at 15:20 UTC and nothing
  at 15:37 UTC.
- The starts: mb-RETR and mb-READ in section 10's form (section 7's text; the landed list from `_landed`); the review of
  mb-GCOL with mb-GMODEL in section 8's form with their rows and notes (what matters most: the seam between the graph
  columns and the model's inputs, that is mb-ROWS point 9 and mb-GMODEL's first point handed back, who computes the
  edges, pair features, constants and vectors; then the relations' constants; then the arms' shared quarter, its k and
  weights); after mb-RETR and mb-READ have landed, the review of mb-RETR with mb-READ (section 8's form). One review at
  a time; a repair only for an entry that changes a result he reads or wastes rented card hours, once, never of a
  repair.
- mb-SMOKE last, when all the others have landed; its smoke test on the PC's card needs his word ("approve:").

## Then

- The recount at each report: `harness-kit/rust/target/release/kit-tokens.exe --session <id>` for the eighth
  (b8ac554a; its helpers included) and your own; the earlier ones as counted in the state file (the build about 444 M
  of 745 M at 15:55 UTC).
- The addendum (the points handed back, about 185 now, in `research-tree/build/model-handback/` and the reviews'
  sections for the end) only on his word: one file beside the specification, by a Fable helper of kind analyse in the
  hypothesis form, shown to him with "approve:".
- Open for the end, to remove (under `C:/model-build/`, about 25 MB): `target-mb-CALIB/`, `target-mb-ROWS/`,
  `target-mb-MERGE/`, `target-mb-MERGE-repair/`, `target-mb-GMODEL/`, `target-mb-GCOL/`, `target-mb-eval/`,
  `target-mb-label/`, `target-mb-pod/`, `target-mb-replay/`.

## Limits

Cap 745 M tokens (r58-0072); spent: the state file's last recount. No install or download beyond r58-0070 and
r58-0073; no rental, no rented machine, no training on a card and no smoke test on the PC's card before his word. To
him: the answer first, plain words, short, no file paths, record ids or unit codes. Hand over at your window line (an
Opus session: about 237 K by the window-ceiling hook) at the first quiet point; put up a successor's card.
