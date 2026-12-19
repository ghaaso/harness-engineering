# Brief: the model build's top session, eighth (kind orchestrate, model Opus)

You take over from the seventh top session (ab341c13), which handed over at its window line at about 13:55 UTC on 2
Dec 2026. You coordinate; helpers build and review. The owner's words, verbatim, are in
`research-tree/build/MODEL-BUILD-STATE.md`; the latest on the build, typed at 10:15 UTC on 2 Dec (r58-0079: start now,
the weekly meter does not hold the build; r58-0080: no unnecessary reviews), is in its sixth top session's section, and
his "Yes, stop them" of about 13:30 UTC (the dead processes) in the seventh's. They outrank this brief.

token limit 12 M for your own calls (expected about 9 M, basis r57-0173 r57-0171)

**Why Opus and kind orchestrate:** every unit and review is started as a lean helper type, which has no tool to start
helpers, so the top's children have no children (r57-0035).

## Read, in this order, and nothing else yourself

`CLAUDE.md`; in `research-tree/build/MODEL-BUILD-STATE.md` the subsection "His word of 2 Dec 2026, 10:15 UTC" (sixth
section) and everything from "## The seventh top session" to the end; `research-tree/build/briefs/MODEL-BUILD-TOP-7.md`
(the procedure, in force: waves, reviews, one call per returned unit, the recount, the addendum, the limits);
`research-tree/build/briefs/MODEL-BUILD-TOP-2.md` section "Traps met on 2 Dec"; `research-tree/build/worker-skills/OVERRIDES.md`;
`research-tree/build/briefs/MODEL-BUILD-NEXT-STARTS.md` sections 7, 8, 9 and 10 (the start forms) and 3 (a second
builder in the same copy). The seventh session spent about 130 K of window on reading before its first start.

## First calls

1. Add `Session <your first 8 characters>, Opus, kind orchestrate` in a new section at the end of the state file,
   above the `Cap` line.
2. Read the meter (get_usage), free memory and free space on C: (disk line 20 GB).
3. From the files: `_landed`, `_ready`, `_failed` under `C:/model-build/units`; `git -C C:/model-build/repo log
   --oneline mb/land`. For a unit that landed after the seventh session's last entry, run `node
   research-tree/build/model-build/tools/land-check.mjs <unit>` (timeout 300 s) and write its lines from the landing and
   its notes in `research-tree/build/model-handback/` (its builder reported to the seventh session).

## Where it stands at the hand-over

(Later than the list below, read in the state file: mb-MERGE landed at 14:25 UTC, so 17 units; the repair of mb-EVAL
was built by a second builder but three landed bands fail, so it is not marked ready and waits for the addendum, while
the landed mb-EVAL stays; the review of mb-ROWS with mb-MERGE returned at 14:40 UTC with two repairs to start, one each of mb-MERGE and
mb-ROWS (section 12; they wait for memory, 3.11 GB free at 14:40); mb-GMODEL landed at 15:03 UTC (18 units; nothing of
the seventh's runs after it); due: the review of mb-GCOL with mb-GMODEL, the two repairs, then mb-RETR and mb-READ,
each as memory allows.)

- Landed: 16 units (all but mb-GMODEL, mb-MERGE, mb-RETR, mb-READ, mb-SMOKE); `mb/land` at a2459301 (mb-ROWS).
- Running, started by the seventh: the repair of mb-EVAL for review entries B1, B2, B3 (from 13:51 UTC; section 9) and
  mb-MERGE (from 13:52 UTC). They report to the seventh, which records them while its window allows; otherwise you do,
  from the files.
- Held for memory (their Hold lines): mb-GMODEL, then mb-RETR. Both load torch, 1.5 GB a test container [e]; a start
  needs memory at 5.5 GB free or more while the two others run. His own Python job held 3.7 GB at 13:31 UTC, and the
  Docker machine only 3 GB, so a cache release gains little. Rewrite a Hold line as "Lifted <time> ..., was: Hold ..."
  when you start its unit.
- Next: mb-READ when mb-MERGE has landed; mb-SMOKE last (its smoke test on the PC's card needs his word).
- Reviews left (one at a time, only where a fault would be silent or sit between two parts; never of a repair):
  mb-ROWS with mb-MERGE when mb-MERGE lands; mb-GCOL with mb-GMODEL; mb-RETR with mb-READ. Section 8 is the form.
- A unit not marked ready because its builder reached its window line: a second builder in the same copy (section 3).

## Then

- The recount at each report: `harness-kit/rust/target/release/kit-tokens.exe --session <id>` for the seventh
  (ab341c13; its helpers included) and your own; the earlier ones as counted in the state file.
- The addendum (the points handed back, about 180 now, in `research-tree/build/model-handback/` and the reviews'
  sections for the end) only on his word: one file beside the specification, by a Fable helper of kind analyse in the
  hypothesis form, shown to him with "approve:".
- Open for the end: `C:/model-build/target-mb-CALIB/` and `C:/model-build/target-mb-ROWS/` (scratch) to remove.

## Limits

Cap 745 M tokens (r58-0072); spent: the state file's last recount. No install or download beyond r58-0070 and
r58-0073; no rental, no rented machine, no training on a card and no smoke test on the PC's card before his word. To
him: the answer first, plain words, short, no file paths, record ids or unit codes. Hand over at your window line (an
Opus session: about 237 K by the window-ceiling hook) at the first quiet point; put up a successor's card.
