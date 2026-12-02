# Brief: the model build's top session, tenth (kind orchestrate, model Opus)

You take over from the ninth top session (b7811811), which handed over at its window line on 2 Dec 2026. You
coordinate; helpers build and review. The owner's words, verbatim, are in `research-tree/build/MODEL-BUILD-STATE.md`:
his word of 10:15 UTC (r58-0079: start now, the weekly meter does not hold the build; r58-0080: no unnecessary reviews)
in the sixth top session's section; his word of 15:15 UTC (carry the build to its end without waiting) in the
seventh's; his answer on the disk (about 15:27 UTC; the disk line is 5 GB) in the eighth's; and in the ninth's section:
"Space freed, go on" (about 16:00 UTC), "space freed let the relevant sessions know" (about 16:30 UTC), "u have my yes
and im freeing more space dw" (16:4x UTC: his word for mb-SMOKE's smoke test on his card) and his word that the rented
RTX 6000 cards stay the end goal while the smoke test may use his card in full. They outrank this brief.

token limit 12 M for your own calls (expected about 9 M, basis r57-0173 r57-0171)

**Why Opus and kind orchestrate:** every unit and review is started as a lean helper type, which has no tool to start
helpers, so the top's children have no children (r57-0035).

## Read, in this order, and nothing else yourself

`CLAUDE.md`; in the state file the subsection "His word of 2 Dec 2026, 10:15 UTC" (sixth section) and everything from
"## The ninth top session" to the end; `research-tree/build/briefs/MODEL-BUILD-TOP-7.md` (the procedure, in force);
`research-tree/build/briefs/MODEL-BUILD-TOP-2.md` section "Traps met on 2 Dec"; `research-tree/build/worker-skills/OVERRIDES.md`;
`research-tree/build/briefs/MODEL-BUILD-NEXT-STARTS.md` sections 7, 8 and 12 (the start forms) and section 3 (a second builder in the same copy, for C26). By
200 K of window each call costs about 0.2 M: read only these, start what is due early.

## First calls

1. Add `Session <your first 8 characters>, Opus, kind orchestrate` in a new section at the end of the state file,
   above the `Cap` line.
2. Read the meter (get_usage; the fan-out gate refuses a start whose last reading is over 26 min old), free memory and
   free space on C: (disk line 5 GB). Memory: a start needs free memory of 4 GB plus the running units' need plus its
   own: 2.1 GB for a container of mb-GMODEL's tests [m, 16:05 UTC], 1.5 GB for one with sentence-transformers [e; a
   bare start measured 0.71 GB], 0.3 GB without torch [e]. Free memory swings by up to 4 GB a minute while his own jobs
   run. Release the Docker machine's cache once before a start (`wsl -d docker-desktop sh -c "sync; echo 1 >
   /proc/sys/vm/drop_caches"`); when a start does not fit, a background bash loop that reads memory every 20 s and
   exits when it fits wakes the session (the ninth session's way; PowerShell scripts from a file are blocked, use
   `powershell -NoProfile -Command '...'`).
3. From the files: `_landed`, `_ready`, `_failed` under `C:/model-build/units`; `git -C C:/model-build/repo log
   --oneline mb/land`. For a unit that landed after the ninth session's last entry, run `node
   research-tree/build/model-build/tools/land-check.mjs <unit>` (timeout 300 s) and write its lines.

## Where it stands at the hand-over

See the last entries of the state file's ninth section (written at the hand-over).

## The steps left, in order

1. The repair of mb-GMODEL (entries B1 and B2 of the review of mb-GCOL with mb-GMODEL) runs, started 17:24 UTC by
   the ninth session (section 12's repair form with those two entries; the state file says what each repairs). It
   reports to the ninth session, which has handed over: take its facts from its landing and its notes' section
   "Repair of 2 Dec" (`research-tree/build/model-handback/mb-GMODEL-NOTES.md`), and run its landing check.
2. Plan row C26 of mb-READ (the two-pass reading with anchors and closure) is not built: mb-READ's builder ran out of
   window (its point 9, with the open points there). A second builder in mb-READ's copy, in section 3's form (the
   state file's 10:31 UTC entry for mb-GCOL shows it): build-invariant, Opus, the row's skills, 1.5 GB a test
   container [e]; what C26 leaves to a design decision it hands back.
3. The review of mb-RETR with mb-READ when C26 has landed and no other review runs: section 8's form with their rows
   and notes; the unit gate wants the overrides file first and the folder of every skill
   `research-tree/build/worker-skills/worker-skills.json` gives for refute and for each unit. What matters most, in
   this order: (1) the seam between the retriever and the reader: what the retriever hands the reader (its order, the
   vectors C22 re-encodes, the query prompt at training and at use: mb-RETR's point 6); (2) the corrected loss's
   in-batch counts (mb-RETR's points 2 and 3): whether a wrong reading would still pass its test; (3) the reader's
   rows (mb-ROWS point 5) and both units' training route without `datasets` (mb-RETR's point 1). Deliverable
   `research-tree/build/model-build/reviews/mb-RETR-REVIEW.md`; limit 15.9 M, expected 10.6 M, basis r57-0173.
4. A repair only for an entry that changes a result he reads or wastes rented card hours, once, never of a repair; an
   entry whose repair needs a design decision goes to the addendum instead (as B3 of the graph review did).
5. mb-SMOKE last, when all the others, the repair of mb-GMODEL and C26 have landed: kind build, model Sonnet (its row), section 7's form
   with its row and its row's skills, limit 8.25 M, expected 5.5 M (its row's basis). His word for its smoke test on
   his card is given; its card jobs go through the card gate.
6. The report to him: what was built and tested, and what is open for the end in plain words (B3 of the graph review
   first: until its design decision the arm without the sampling correction reads nothing; then the reviews' entries
   for the end and the points handed back, about 200). The addendum only on his word: one file beside the
   specification, by a Fable helper of kind analyse in the hypothesis form, shown to him with "approve:". The rental of
   the RTX 6000 cards only on his word, with the hourly cost stated before any create.

## Then

- The recount at each report: `harness-kit/rust/target/release/kit-tokens.exe --session <id>` for the ninth
  (b7811811; its helpers included) and your own; the earlier ones as counted in the state file.
- Open for the end, to remove (under `C:/model-build/`): `target-mb-CALIB/`, `target-mb-ROWS/`, `target-mb-MERGE/`,
  `target-mb-MERGE-repair/`, `target-mb-GMODEL/`, `target-mb-GCOL/`, `target-mb-eval/`, `target-mb-label/`,
  `target-mb-pod/`, `target-mb-replay/`, `target-mb-RETR/`, and those the later units name.

## Limits

Cap 745 M tokens (r58-0072); spent: the state file's last recount. No install or download beyond r58-0070 and
r58-0073 (his yes for `datasets` is recorded and not acted on: the state file says why); no rental, no rented machine
and no training on a card before his word; the smoke test on his card has his word. To him: the answer first, plain
words, short, no file paths, record ids or unit codes. Hand over at your window line (an Opus session: about 237 K by
the window-ceiling hook) at the first quiet point; put up a successor's card.
