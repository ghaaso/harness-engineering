# Second design session: checkpoint (2 December 2026, Fable)

Written at the window ceiling hook's notice (context 543 K of a hard line of 653 K). Brief:
`research-tree/build/briefs/KIT-ARCH-DESIGN-B.md`.

## Done (all on disk, uncommitted, branch `bilal/build`)

- The hypothesis: `docs/program/hypotheses/KIT-ARCHITECTURE-B-HYPOTHESIS-2026-12-02.md`, complete, sections 0 to 15,
  decisions D92 to D103. The hypothesis gate accepted the write (its form check ran inside the hook).
- The notes: `docs/program/hypotheses/KIT-ARCHITECTURE-B-2026-12-02.notes.md`, parts B0 to B10 (frame, the rules on
  the way of looking, the inventory of everything declined, the passages opened, the functions, the candidates, the
  transfer tests, the system review, the attack, the narrowings).
- The diagram's generator and its README: `docs/program/hypotheses/kit-architecture-b/` (written in the same step as
  this file).

## Closed after this checkpoint (same session)

All three steps below were done: the diagram was built and its picture rendered and looked at whole (two faults of
overflowing text repaired in the generator, rebuilt, looked at again); the form check was run once and said `ok`;
the hand-back was given. No successor is needed.

## Remaining when the checkpoint was written (three calls; now done)

1. `node docs/program/hypotheses/kit-architecture-b/build-diagram-b.mjs` (writes the SVG and the draw.io file), then
   `bash docs/program/pipeline-diagram/build/shoot.sh docs/program/hypotheses/kit-architecture-b/kit-pipeline-b.svg docs/program/hypotheses/kit-architecture-b/kit-pipeline-b.png`.
2. `node tools/check-hypothesis.mjs docs/program/hypotheses/KIT-ARCHITECTURE-B-HYPOTHESIS-2026-12-02.md`, once.
3. Look at the PNG whole; then the hand-back (under twelve lines, the files first).

## Pending writes

None in text. If the picture shows a fault (text outside a box, an overlap), the repair is in the generator's
`boxes` list (shorter lines) and one more run of step 1.

## Whether a successor is needed

Not if the three calls above pass. If this session stops before them, a successor needs only this file: nothing of
the design is held in a window.

## Not done, and not this session's to do

No commit. No journal record. No page published. The owner has not seen or passed anything. This session's tokens
were not counted from its transcript.
