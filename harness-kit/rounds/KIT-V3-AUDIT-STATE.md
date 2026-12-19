# Kit v3 audit: state

Session d7c53955
Cap 13 M tokens
Kind refute. Started on Opus on 2026-12-10 (UTC evening) by session 048f2abc (positions design, at its cap); moved
to Fable by the owner on 2026-12-11 when the window-ceiling hook stopped it at 279 K ("ive switched u to fable so
context window shouldnt be a problem now").
Deliverable: `research-tree/build/units/kit-v3-audit/AUDIT.md`; a private page for the owner. Commit nothing.

## The owner's words (verbatim, they outrank the brief)

> go through eashahs branfches too thers a chance she fucked up somewhere maybe

## What was read (her branch `origin/work/kit-v3-build`, commit aba7737c; read only)

- Her folder extracted read-only by `git archive aba7737c harness-kit-v3` to the scratchpad
  (`C:\Users\User\AppData\Local\Temp\claude\s\271477404143\scratchpad\kit3-aba7737c`); line numbers there are
  the branch's. Nothing was checked out, built or run; nothing written into her paths.
- Her commit adds 66 files, 32,357 lines, all under `harness-kit-v3/build/` and `harness-kit-v3/rust/`;
  the design `harness-kit-v3/ARCHITECTURE.md` is unchanged from d4da5c21 (the owner's commit).
- The hand-over `handover/kit-v3-build-2026-12-10/` is not on her branch (committed on `bilal/build` after her
  branch point); her notes cite the design's section 11. The audit measures against the design.
- Read whole: `REPORT.md`, `MORNING_SUMMARY.md`, `NOTES.md`, `LOOKS.md`, `NEEDS.md`, `TEMPLATE.md`, the PDF's text,
  `config.json`'s decisions, the design's sections 4 to 11, the hand-over. In the code: `pipe3.rs` (set-up, scan,
  head, pipeline, round, model review, assembly, frozen copy, placeholders), `bench3.rs` (per-place check),
  `run3.rs` (pair runner, stock arm, judge), `step3.rs` (failure parser).
- Not read: the template check and the split in `pipe3.rs`, the map and unit-stage code, `UNIT.md`,
  `PLATFORM-FACTS.md`, `BLOCKERS.md`, the code-structure judgment.

## Progress

- [x] Results page, her report, notes, morning summary, config
- [x] The hand-over and the design
- [x] The code at the places the findings point to
- [x] AUDIT.md (last line DONE)
- [x] Owner's page written (`kit-v3-audit-page.html` in the scratchpad) and published privately; the link is in the
      session's report

## The answer, in short

The three unfinished runs are a fault of the build (placeholders in the frozen copy; a per-place check that charges
a neighbour's placeholder to the place). The loss on time and charge is mostly the design's own cost as built:
with every fault granted the kit stays about 5 to 9 times slower on the longest job and 6 to 8 times dearer
(estimates from her figures; nothing was run). The test is fair in its main lines; the machine load on f1, the
kit's clock and the "149 of 199 minutes" figure lean against the kit and cannot carry the gap.

## Requests used

About 39 of 70 when this was written. No helper was started.
