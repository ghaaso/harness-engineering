# Brief: the build specification (stage P, item P4; kind analyse, model Fable)

Deliverable: `docs/program/hypotheses/one-model/BUILD-SPEC-HYPOTHESIS-2026-12-02.md`

The owner's words outrank this brief. They are verbatim in `research-tree/build/MODEL-BUILD-STATE.md` (three blocks)
and `research-tree/build/DATA-CONTRACT-STATE.md` (among them: nothing is dropped by argument, both designs are
unproven; "we need to get our part of the work done very right, so that this money doesn't go wasted").

## What it is

The five design files leave 15 points open or in contradiction (`research-tree/build/model-build/facts/INVENTORY.md`
part B, each with line numbers). A builder who met one would close it by itself; none may. You write one specification,
in the hypothesis gate's form, that closes each of the 15, so that every build unit of
`research-tree/build/MODEL-BUILD-ORCH.md` section 3 can be built from the designs plus this file with nothing left to
choose. The owner has to see and pass it before any build (CLAUDE.md rule 9).

This is the designer's own work under rule 9: you read the material yourself, in full. No helper's summary is the basis
of any decision; a helper may only locate lines.

## Read in full, yourself, before writing a line

Read in few calls, several files per call, so the window is re-read as seldom as possible.

1. `CLAUDE.md` rules 7 and 9; `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`.
2. Every file in `docs/program/learning/`: the five of November and the three written today by the learning sprints
   (`MECHANISMS-RANKING.md`, `MECHANISMS-CALIBRATION.md`, `MECHANISMS-INTERVALS.md`; each ends with what the units it
   serves must get right, and says where the teaching material leaves a choice of ours open).
3. The five design files: `docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md` (the card design,
   the latest), `docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md`,
   `docs/program/hypotheses/one-model/DATA-CONTRACT.md`, `docs/program/hypotheses/GRAPH-TRANSFORMER-HYBRID-2026-11-30.md`,
   `docs/program/hypotheses/MODEL-HYPOTHESIS-2026-11-26.md` (its blocks M1 to M12 and its head; the search ledger between
   them only where a block cites it).
4. `research-tree/build/improve/units/T3/report.md` (the graph family's column table that point 1 lacks).
5. `research-tree/build/model-build/facts/INVENTORY.md` (part B is your list; part A's rows give the lines per
   component), `CUTOFFS.md` and `IMAGE-LIST.md` beside it (written today: the models' cut-off dates for `test_from`,
   and what the training image really holds), `FRAMEWORKS.md`, and `MODEL-BUILD-ORCH.md` sections 3, 4 and 6.
6. The card design's two state files, `docs/program/hypotheses/one-model/GPU-TRAINING-STATE.md` and
   `COMPARISON-PLAN-STATE.md`, for his words on the card design.

## What to write

- One decision block per open point, 15 in all, in the form the gate checks (run `node tools/check-hypothesis.mjs
  <file>`; its rules are in `.claude/hooks/hypothesis-gate.mjs`, function checkHypothesis: read that function, not the
  whole hook; the card design passes the check and shows the form). Each block: what is open, with the lines; the
  alternatives; the strengths and weaknesses of each for our use case; the decision and why it follows; what would
  refute it; which units of ORCH section 3 it binds and how each would test it.
- Every decision comes from the record or from the learning notes, never from preference:
  the later design rules the earlier where the later one says so (the card design of 2 Dec is the latest), his words
  rule all of them, a mechanism in a learning entry decides between forms, and a number is computed from a measurement
  that exists (name it). Where none of these decides, do not pick and do not put a design question to him (rule 7):
  write what measurement decides it and where in the plan it is taken (the build's tests on the PC, the smoke test, the
  first 20 minutes on the cards), with the value the build uses until then and why that value is safe.
- No published gain as a reason, no "X beat Y", no sweeps to find a design.
- A section "Changes to the unit list": every row of ORCH section 3 that a decision changes (a unit added, removed,
  split, or its landing test changed), or "none".
- A last section "For the owner", in plain words, no file paths, record ids or unit codes: the 15 points, each in two
  or three lines (what was open; what is decided; from what), and the list of what stays to be measured.

Traps when writing a file named `*-HYPOTHESIS-*.md`: the text `record:` anywhere is read as a path and refused unless
the next word is an existing file; a standalone capital N or D followed by a space and a number is read as a learning
entry and checked; a refused Write writes nothing, so write the file in parts of a few blocks each and check each part.

## Limits

Nothing is installed, downloaded, trained or run on a card. Nothing is written under the gated model root (ORCH
section 3 names it; do not put its path in a shell command or a helper's prompt). You write the deliverable and nothing
else in the repository. Keep each shell call under 240 s. If a gate refuses a call, do not work round it: note it in the
deliverable's last section and go on.

Done: the check prints ok on the deliverable; the last line of the file, written last, is `DONE`. Return under 400
words: the 15 decisions in one line each, the changes to the unit list, what stays to be measured, the check's output.

## Added on 2 Dec after the learning sprints returned

- The three new learning files are complete. `MECHANISMS-RANKING.md` leaves three choices open (the unit of the
  splits, the merge's training target relative to the cut, the loss of the graph family's reader).
  `MECHANISMS-CALIBRATION.md` section 8 shows two faults in the designs' cost rule and states what the conformal
  library can and cannot carry. `MECHANISMS-INTERVALS.md` leaves open the resampling scheme for the two-phase draw,
  the handling of several looks, and the interval form. Each is yours to decide in the block it belongs to, from the
  mechanisms, or to tie to a named measurement; where a learning file shows a fault in a design, the block says so
  and gives the corrected form with its reason.
- The training image holds Python 3.11.2; the exact install list is in `IMAGE-LIST.md`. No model card states a
  training cut-off (`CUTOFFS.md`, with what it did not check).
- Write your decisions into the deliverable as you close them, in parts of a few blocks, so that a second session
  could finish from the file if your window reaches its line.
