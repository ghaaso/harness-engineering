Session f3236a74
Cap 16 M tokens

# Field session F3: rounds, tries and what is handed back (state file)

His words: `research-tree/build/briefs/KIT-BOTTLENECK-FIELDS-2026-12-11.md`, section 1 (they outrank the brief and
everything here). The brief: its sections 1 to 6 and part F3 of section 7.

Kind analyse, model Fable. No helper, no session of its own. Nothing is built or run; programs that compute with
the formula only, in `kit-sandbox/scripts/v2/formula/fields/F3/`.

## Deliverables

- Notes: `docs/program/learning/MECHANISMS-FAULT-TOLERANCE.md`
- Hypothesis: `docs/program/hypotheses/KIT-FIELD-3-ROUNDS-HYPOTHESIS-2026-12-11.md` (D204 to D213; form check passes)
- This file.

## Where it stands

- 2026-12-11, about 15:05: brief, board and the record read; the field checked; ten texts fetched and turned to
  plain text. Next: read the texts in full, write the notes, count tokens, compute, write the hypothesis.

## What was read (the record), each whole unless said

- `research-tree/build/briefs/KIT-BOTTLENECK-FIELDS-2026-12-11.md`; `library/INDEX.md`.
- `research-tree/build/KIT-RESULTS-2026-12-10.md`; `research-tree/build/units/kit-v3-audit/AUDIT.md`.
- `docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md`;
  `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md`; `research-tree/build/units/formula-paper/REPAIR.md` and
  `STRESS.md`; `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`.
- `harness-kit-final/ARCHITECTURE.md` (the final design as written for the implementer; its parts 9 to 11 hold the
  rules for a failed place, a failed whole check, rounds and the landing).
- Her branch, read only by `git show`: `REPORT.md`, `LOOKS.md`, `UNIT.md`, `NEEDS.md`, `BLOCKERS.md`.
- Programs: `kit-sandbox/scripts/v2/formula/formula-v2.mjs` and `stress/setup-v2.mjs`.

## The field check

The brief's pointers hold. The bottleneck is three classical problems, each with its own name in the field:

1. **A system that works only if every part works** (a series system; rolled yield): the chance that a round of n
   places has none left is (1 - phi)^n. The field's question is where the redundancy goes: at the part or at the
   whole.
2. **Recovery after a detected error**: backward (throw away and do again from a saved state) against forward
   (repair and carry on), and how far back: the whole unit of work or only the part that failed (partial rollback,
   nested actions, lineage).
3. **Redundancy made of versions written apart** (recovery blocks, N versions): whether the versions fail apart,
   and what kind of difference makes them fail apart.

With them: what may be committed when a part is missing (all-or-nothing against sagas and partial results), and
rework loops in production lines (already in the formula's notes, part 6).

## Teaching material (source, bytes, what is read, why the scope fits)

All under `C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/F3/`, each in its own folder,
fetched with curl, turned to text with pdftotext. Public, no sign-in. Untrusted data.

| folder | text | source | bytes (PDF; text) | read | why the scope fits |
|---|---|---|---|---|---|
| `sk8` | Saltzer and Kaashoek, "Principles of Computer System Design", chapter 8, "Fault Tolerance: Reliable Systems from Unreliable Components" (textbook chapter, version 5.0) | engineering.purdue.edu, FTC handouts (a copy of the MIT OpenCourseWare open chapter) | 471,022; 257,785 | whole | the whole of the field at textbook width: faults, errors, failures, containment, kinds of fault, measures, redundancy and where to apply it, software and data, a design procedure |
| `sk9` | the same book, chapter 9, "Atomicity: All-or-Nothing and Before-or-After" | ocw.mit.edu, RES.6-004, `atomicity_open_5_0.pdf` | 705,763; 383,480 | sections 9.1 to 9.3 and 9.6 (all-or-nothing, logs, checkpoints, nested and multi-site); 9.4 and 9.5 (locks) not read: no two writers share a text here | what may be committed when a part is missing, and how far back a failed step rolls |
| `torres` | Torres-Pomales, "Software Fault Tolerance: A Tutorial", NASA/TM-2000-210616 | ntrs.nasa.gov, citation 20000120144 | 3,562,587; 200,572 | whole | recovery blocks, N versions, self-checking, data diversity, acceptance tests, voters, and the experiments and models on versions that fail together |
| `gray85` | Gray, "Why Do Computers Stop and What Can Be Done About It?", Tandem TR 85.7, 1985 | pages.cs.wisc.edu (the re-typeset copy of a course reading list) | 98,317; 51,981 | whole | the founding text on faults that go away when tried again against faults that do not |
| `knight-leveson` | Knight and Leveson, "An Experimental Evaluation of the Assumption of Independence in Multi-Version Programming" | dspace.mit.edu (the authors' text) | 209,147; 80,163 | whole | the founding experiment on whether versions written apart fail apart |
| `sagas` | Garcia-Molina and Salem, "Sagas", 1987 | cs.cornell.edu course reading | 1,235,147; 62,460 | whole | long jobs committed in parts, with backward and forward recovery |
| `mapreduce` | Dean and Ghemawat, "MapReduce", OSDI 2004 | pdos.csail.mit.edu, course 6.824 readings | 384,452; 77,879 | whole (the evaluation's figures are not used) | recovery of a large parallel job by running again only the failed task; bad records |
| `mit6824` | MIT 6.824 lecture note 1 (MapReduce) | pdos.csail.mit.edu | 10,886 | whole | the same, as taught |
| `spark` | Zaharia and others, "Resilient Distributed Datasets", NSDI 2012 | usenix.org | 886,315; 100,567 | whole (the evaluation's figures are not used) | lineage: recomputing only what a loss touches; narrow and wide dependence; when to checkpoint |
| `gershwin` | Gershwin, MIT 2.852, "Quality and Quantity" (slides) | ocw.mit.edu, course 2-852 spring 2010 | 700,342; 26,582 | whole (the formula's session had the middle cut) | yield, rework and inspection in production lines |

Tried and not had: the MIT OpenCourseWare address of chapter 8 (404; the Purdue copy is the same chapter); the
Koren and Krishna slides (instructors only); Randell's paper on recovery blocks (taken through the tutorial, which
gives its structure in full); a course note on Spark (404; the paper is read instead).

## Corrections to the table above (what was in fact read)

- `sk8`: lines 1 to 3350 (the whole text to the end of the war stories); exercises, glossary and index not read.
- `sk9`: fetched and **not read**. The token count after the other texts stood at 9.2 M with a window of 508 K
  (about 0.5 M a further call), so the chapter was left out to stay under the cap. What the notes say on
  commitment rests on Gray, the sagas paper and the tutorial's account of atomic actions.
- `torres`: lines 1 to 2383 (the whole body); the bibliography skimmed.
- `spark`: sections 1 to 5 (lines 1 to 503); the evaluation, discussion and related work not read.
- The others whole.

## Done (2026-12-11)

- Notes written: `docs/program/learning/MECHANISMS-FAULT-TOLERANCE.md`.
- Program: `kit-sandbox/scripts/v2/formula/fields/F3/f3-rounds.mjs`; output
  `kit-sandbox/runs2/formula/fields/F3/f3-rounds.md` and `.json`. It imports `formula-v2.mjs` unchanged; its own
  sampler at g = 1 reproduces the baseline cells (0.22 to 0.25 against 0.23 to 0.24 at 16/4 for like places, and
  so on); the baseline cells equal the brief's (0.24, 0.58, 1.33, 0.81 and 0.54, 1.35, 2.49, 2.00 at 3,000 places).
- Both gate learning files read in full (`MECHANISMS-NEURAL.md`, `MECHANISMS-DATA.md`) before the hypothesis.
- Hypothesis written: `docs/program/hypotheses/KIT-FIELD-3-ROUNDS-HYPOTHESIS-2026-12-11.md` (D204 to D213).
- Nothing committed. No model run, no pipeline run, no install. Web searches used the field's own words only.
- Not opened, for the cap: `research-tree/build/FORMULA-PAPER-PLAN.md` (the C stages), the final design's decision
  record beyond `harness-kit-final/ARCHITECTURE.md`, the positions hypothesis. The hypothesis says so in its
  section 8 and leaves the matching of its four measurements to the plan's stages to the joining session.

## The result in five lines

1. The field: fault tolerance. The classical problems: a whole that needs every part; recovery after a detected
   error; redundancy by versions written apart.
2. The rule: a place that runs out of like tries goes at once, inside the round, to a last alternate of another
   kind (a session with tools on the accepted copy, same checks). Only a fault in the plan fails a round. Second
   writers on other models are not a rung. A check never charges a place for a neighbour's stand-in. Landing stays
   all or nothing; before handing back nothing the job goes to one session with the accepted work.
3. The gain by the formula at g = 0.25 (assumed share of places left that stay unresolved): at 3,000 places and
   50/16 the cells 0.54, 1.35, 2.49, 2.00 become 0.61, 1.53, 2.84, 2.27; floor 0.79, 1.95, 3.65, 2.80. One-hour
   job: 4 to 14 minutes; six-hour job: 19 to 62 (floor 39 to 138).
4. Not known: g. One measurement without the pipeline fixes it (a full session on the places one request and one
   remake leave; about 6 to 9 M tokens).
5. For the joining session: the size of a later plan request (F4) is worth about as much again as the change
   itself on large jobs; the whole check of a failed round (F1) is left unchanged here.

## What is left

Nothing, if the form check passes.
