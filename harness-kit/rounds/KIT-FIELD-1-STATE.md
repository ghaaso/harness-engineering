Session e292148f
Cap 16 M tokens

# Field session F1: the test run for every place (state)

His words: `research-tree/build/briefs/KIT-BOTTLENECK-FIELDS-2026-12-11.md`, section 1 (verbatim there; they outrank
the brief and this file). Brief: the same file, sections 2 to 6 and part F1 of section 7.

Kind analyse, model Fable, no helper, no session of its own. Nothing is built or run; programs compute with the
formula only. Nothing is committed.

## The field, checked (step 2 of the brief)

- The bottleneck: every written place gets a build or type check and the tests that reach it, in a slot; a whole
  check ends each round; a copy is made for each round; a scan comes before the plan.
- The classical problem: **incremental rebuilding with the least work (minimality)**, with regression test selection
  as its special case for tests, and the two-stage check of continuous integration for when a verdict is taken.
  The per-place check as built is the field's own counterexample, the build with no memory.
- Said here as the brief asks: **the scan does not belong to this field.** Its 145 s are waves of small model
  requests (the build's decision record: up to 150 candidates, 32 at once, the first alone, three passes at most);
  what a program makes before the plan (the map, the reach of tests, the base's verdicts) does belong here and is
  treated as set-up prepared ahead. The scan's waves are F4's and F5's.

## Deliverables

- `docs/program/learning/MECHANISMS-BUILD-AND-TEST-SELECTION.md`: written
- programs `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/fields/F1/f1-checks.mjs`, outputs
  `kit-sandbox/runs2/formula/fields/F1/f1-checks.md` and `.json`: written, see "Done" below
- `docs/program/hypotheses/KIT-FIELD-1-CHECKS-HYPOTHESIS-2026-12-11.md` (D184 to D193): see "Done" below

## Read, of the record (all in full unless said)

The brief; the library board; `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`; `units/formula-paper/REPAIR.md`,
`STRESS.md`, `COUNT-LARGE.md`; `FORMULA-PAPER-PLAN.md`; the formula hypothesis (D174 to D183);
`MECHANISMS-PERFORMANCE-MODELS.md`; `KIT-RESULTS-2026-12-10.md`; `units/kit-v3-audit/AUDIT.md`;
`harness-kit-final/ARCHITECTURE.md` and sections 8 to 11 of the final design's hypothesis; `REACH.md`; the c1 records
c1-0300, 0301, 0310 to 0312, 0314 to 0317, 0324, 0329, 0330, 0400 to 0408; her `REPORT.md` and the check lines of her
`config.json` (read only, by `git show`); the programs `formula-v2.mjs`, `stress/setup-v2.mjs`, `large/apply.mjs`.
Not read: the rest of the final design's hypothesis (492 KB; its architecture file was read in its place), her
`NOTES.md`, the positions hypotheses (taken as given, as the brief says for F4).

## Teaching material (fetched 2026-12-11 with `curl --ssl-no-revoke`; public, no sign-in; nothing of ours in a request)

Folder: `C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/F1/`, each text in its own folder.
Why the scope fits, taken together: the task has to decide how a change is checked (build, type check, tests), which
tests, when, in what state, on how many slots, and how a state is copied. The Google book's two chapters cover build
systems and continuous integration end to end and wider than the task (distributed builds, release, production);
"Build Systems a la Carte" covers every way of deciding what to rebuild and in what order; the survey's section and
the lecture deck cover selection in all its families; the rest are the founding paper and the tool facts of the
mechanisms adopted.

| folder | source | bytes fetched | read |
|---|---|---|---|
| `build-systems-a-la-carte` | microsoft.com/en-us/research/wp-content/uploads/2018/03/build-systems.pdf | 728,559 | whole (text 108,834 bytes) |
| `swe-google-ch18` | abseil.io/resources/swe-book/html/ch18.html | 102,864 | whole |
| `swe-google-ch23` | abseil.io/resources/swe-book/html/ch23.html | 80,267 | whole |
| `swe-google-ch22` | abseil.io/resources/swe-book/html/ch22.html | 70,383 | not read (kept for the window) |
| `yoo-harman-survey` | coinse.github.io/publications/pdfs/Yoo2010fk.pdf | 674,165 | lines 137 to 268 and 689 to 1259 of the text (background; test case selection) |
| `pezze-young-ch22-slides` | ix.cs.uoregon.edu/~michal/book/slides/pdf/PezzeYoung-Ch22-System.pdf | 116,862 | whole |
| (the record) | `docs/program/evidence/round3-2026-11-18/papers/check/ekstazi/paper.txt` | 95,953 | lines 1 to 696 of 895 |
| `rustc-incremental` | raw.githubusercontent.com/rust-lang/rustc-dev-guide/master/src/queries/incremental-compilation.md | 7,529 | whole |
| `bazel-persistent-workers`, `bazel-remote-caching` | bazel.build/remote/persistent, bazel.build/remote/caching | pages with site text; 78,376 and 83,631 as text | the pages' own text less the server recipes |
| `bazel-hermeticity` | bazel.build/basics/hermeticity | 41,940 as text | not read |
| `go-cmd-docs` | raw.githubusercontent.com/golang/go/master/src/cmd/go/alldocs.go | 161,667 | lines 205 to 232 and 2371 to 2420 |
| `vitest-cli`, `pytest-testmon` | raw.githubusercontent.com (vitest docs/guide/cli.md; pytest-testmon README.md) | 14,506; 958 | lines 55 to 80; whole |
| `mit-cow-lab`, `linux-ficlone`, `ms-block-cloning` | pdos.csail.mit.edu/6.1810/2023/labs/cow.html; man7.org ioctl_ficlonerange(2); MicrosoftDocs block-cloning.md | 8,137; 10,307; 5,548 | problem and solution; description and errors; whole |
| `pezze-young` | the book's index page only (the chapter itself is not free) | 11,970 | to find the deck |

First fetches that failed and were replaced: the paper from ndmitchell.com (an error page), Bazel's pages from
GitHub's raw address (not found).

## Tokens

`sum-session.mjs e292148f`: 2.20 M after the record (13 messages); 4.17 M after the reading (19 messages, largest
window 412 K). Counted again before the hypothesis: see "Done".

Counted again after the hypothesis and its form check: 6.23 M (23 messages, largest window 542 K); the session
ends near 8 M of its 16 M.

## Done (11 December 2026, 10:15 UTC)

- The notes, the program, the hypothesis (D184 to D193): written. `node tools/check-hypothesis.mjs
  docs/program/hypotheses/KIT-FIELD-1-CHECKS-HYPOTHESIS-2026-12-11.md` prints `ok`.
- The program was run once (under 60 s): `kit-sandbox/runs2/formula/fields/F1/f1-checks.md` and `.json`. With the
  change off it gives formula-v2's figures (4.4e-16; the brief's eight cells exactly).
- Both gate learning files (`MECHANISMS-NEURAL.md`, `MECHANISMS-DATA.md`) were read in full before the hypothesis
  was written, as the gate asks.
- A hand-over note for the joining session is in the shared notes folder of the round (`F1-HANDOVER.md`).
- Nothing was committed; no file of another session was touched; nothing was built, installed or run but the
  formula program.

## The result in four lines (the formula's arithmetic, not a test)

- Field: build systems and incremental computation; the classical problem is rebuilding with the least work.
- Mechanism: a fast check of each place alone in a worker that stays up; every test once, when all the changed
  places it reaches are in; the whole check once, on what is handed back.
- At 3,000 places four slots then do what sixteen did: 0.25, 0.58, 2.47, 0.82 becomes 0.59, 1.54, 2.45, 2.40 at 50
  lanes; where sixteen slots were assumed, 0.54, 1.35, 2.49, 2.00 becomes 0.59, 1.55, 2.48, 2.43.
- Open: the fast check's seconds (assumed 0.3 to 3 s), how many tests reach more than one changed place, whether
  late verdicts raise the share of places left.

## Left

Nothing of this session's task. Follow-ups that are not this session's: the two counts of the hypothesis's section 9
(rows 1 and 2), which need his word.
