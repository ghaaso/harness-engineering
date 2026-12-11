Session a18e877c
Cap 16 M tokens

# Field session F2: the second model's look at every place (state file)

Kind analyse, model Fable. No helper, no session of its own. Started 11 December 2026 by the positions session
(098f62e2). The owner's words are in `research-tree/build/briefs/KIT-BOTTLENECK-FIELDS-2026-12-11.md`, section 1,
verbatim; they outrank the brief and everything here.

**Finished.** Nothing was built, run on a model, installed or committed. Tokens, once per message id
(`sum-session.mjs`): 5.85 M after the reading and before the hypothesis; 7.87 M after the form check; about 9 M at
the end (two more messages), under the cap.

## Deliverables (all written)

- `docs/program/learning/MECHANISMS-VERIFICATION.md`: the notes (nine parts).
- `docs/program/hypotheses/KIT-FIELD-2-LOOK-HYPOTHESIS-2026-12-11.md`: D194 to D203;
  `node tools/check-hypothesis.mjs` answers "ok".
- Program `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/fields/F2/look.mjs`; outputs
  `runs2/formula/fields/F2/look.md` and `look.json`. It imports formula-v2 and changes nothing there; with its
  switch off it returns formula-v2's own cells exactly and the brief's baseline cells.
- This file. A hand-over note for the joining session is in the shared notes folder (`F2-look-handover.md`).

## The field, and the classical problem

The brief's pointer (software verification) held. One field was added from the reading: statistical quality
control, the inspection of goods made in series. The bottleneck is an instance of two classical problems joined:
the oracle problem (who says a result is right where no program can) and the economic allocation of inspection
along a production line (all, none or a sample; where the inspector stands).

## The answer in five lines

1. The look goes beside every place's path, with an undo, and must finish before the landing (D195): no fault let
   through; the chain loses the look.
2. Planted faults are a sample of about 57 a job, not three changes in ten (D199): no fault let through.
3. The look becomes the check of a witness the writer returns (D201): a look still on every place, at about one
   write's time [assumed; to be measured].
4. Fewer looks only by evidence, all or none by kind of place; a sampling plan is the meter and the guard, since it
   lets through what it does not look at (D196 to D198); programs are made to see more by one executable check an
   entry (D200); looks at the entries and at the assembled change are the floor (D202).
5. By the formula the gain shows only where lanes bind: places that need thought with quick checks (a six-hour job:
   253 to 158 min at 16 lanes and 4 slots; 135 to 104 min at 50 and 16), and every kind once the check slots are
   relieved (many like places, six hours, 50 lanes and 64 slots: 444 to 300 min).

## Teaching material (rule 9: source, bytes, what was read, why the scope fits)

All under `C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/F2/`, each in its own folder;
public addresses, no sign-in, fetched 11 December 2026 with `curl --ssl-no-revoke`. The task: where, how often and
in what form an inspection by a second reader belongs in a line that makes many checked pieces of code.

| folder | source | bytes | read | why the scope fits |
|---|---|---|---|---|
| `pezze-young/` | Pezzè and Young, "Software Testing and Analysis" (Wiley 2008): chapters 1 and 2, the two the authors post openly (ix.cs.uoregon.edu/~michal/book/SampleChapters/) | 175,351 and 219,759 | whole | the textbook of the whole field of software test and analysis; these chapters set its frame (verification against validation, what any check can be), wider than the look |
| `pezze-young/` | the same authors' lecture decks for chapters 3, 16, 17, 20 (…/book/slides/pdf/) | 898,472; 1,086,276; 933,747; 5,798,488 | whole as text | principles, planted faults, oracles, planning of quality work: each a part the task decides |
| `end-to-end/` | Saltzer, Reed, Clark, "End-to-End Arguments in System Design" (web.mit.edu/Saltzer/www/publications/endtoend/endtoend.pdf) | 37,816 | whole | the founding paper of the mechanism adopted for where a check belongs |
| `certifying/` | McConnell, Mehlhorn, Näher, Schweitzer, "Certifying Algorithms", preprint (people.mpi-inf.mpg.de/~mehlhorn/ftp/master-final.pdf) | 770,840 | sections 1, 5, 6, 7 (introduction, definitions and framework, checkers, advantages) | the survey of results that carry their own evidence; the general theory, not the catalogue of algorithms |
| `nist-handbook-6-2/` | NIST/SEMATECH e-Handbook of Statistical Methods, section 6.2, eight pages (itl.nist.gov/div898/handbook/pmc/section2/) | 93,538 in all | whole | lot acceptance sampling entire: single to sequential plans, outgoing quality, skip plans |
| `kp-rule/` | Beasley, OR-Notes, "Quality control" (people.brunel.ac.uk/~mastjjb/jeb/or/qcontrol.html) | 28,746 | whole | a course note on the same field, with the inspector that misses |
| `swe-google/` | "Software Engineering at Google", chapters 9, 20, 23 (abseil.io/resources/swe-book/html/) | 66,846; 43,258; 80,267 | whole | review, static analysis and continuous integration as practised at scale: what a reader is for, what a program checks, what runs before and after acceptance |

Fetched and not used: `pezze-young/slides-PezzeYoung-Ch04-Process.pdf` (1,327,871 bytes, cut short twice by the
server, unreadable); `pezze-young/samples-book.pdf` (damaged); `kp-rule/purdue-stat513-handout7.doc` (4,531,200
bytes, a Word file no tool here could read); `inspection-allocation/shetwan-2011.pdf` (an error page, two tries).
Not taken: the textbook's full copy, which its authors give against a request form (name, organisation, country);
the form was not filled in. Searches used the field's own words only.

## The record read

The brief (sections 1 to 6, F2 of 7); `CLAUDE.md`; the method rules; `KIT-RESULTS-2026-12-10.md`; the audit;
the formula hypothesis; `REPAIR.md`; `STRESS.md` sections 3 and 4; `FORMULA-PAPER-PLAN.md`; `harness-kit-final/
ARCHITECTURE.md` parts 7 to 11 and the final decision record's D139 and D140; her `LOOKS.md`, `REPORT.md`,
`NEEDS.md`, `TEMPLATE.md`, `UNIT.md`, `BLOCKERS.md` and the lines of `NOTES.md` on looks (by `git show`, read only);
`formula-v2.mjs` and `stress/setup-v2.mjs`; `MECHANISMS-PERFORMANCE-MODELS.md`; `MECHANISMS-CALIBRATION.md` section
8; `MECHANISMS-NEURAL.md` and `MECHANISMS-DATA.md` in full (the gate). Not read: `MECHANISMS-INTERVALS.md`; the
positions hypotheses; the final decision record beyond D139 and D140.

## Open points for the joining session

- t_r is shared with field F5: this file changes it only through the form of the look (D201) and marks the new value
  assumed. v_r and the look's place on the path are F2's alone.
- After this change the check slots are the largest demand on three kinds of four at 50 lanes and 16 slots, so
  F2's gain on those kinds appears only together with F1's. The 50/64 rows of section 8 show the size.
- D200 adds run time to the slots and D201 adds output to each write; neither is computed here.
- The share of accepted changes that carry a fault is the number everything turns on; it is measurement 3 of the
  hypothesis's section 10 and is not in the plan at the needed size.
