# Brief: the first-page build, wave A (fp-F0, fp-F1a, fp-L), 2026-12-01 late evening

Skills table: fp1-0003
Design case: build

## His words outrank this brief and every file
Read first, in full: `research-tree/build/FIRST-PAGE-BUILD-STATE.md` section "His words" (follow the orchestration
document, enforced; no Opus where Opus and Sonnet operate the same; maximum parallelism, 2 to 3 hours; "without damaging
anything"); `docs/program/monitor/round9/first-page-poc/OWNER-WORDS-2026-12-01-EVENING.md`;
`research-tree/build/briefs/TOOL-REVIEW-2026-12-01.md` (his ten points; point 10, truth, outranks the rest).

## The orchestration document, and how this wave follows it
The build follows the flat tree of `research-tree/build/RUST-RUN.md`: units of at most about 6 M expected, cut by the
skeleton writer by function groups; up to 20 at once; each unit in its own copy; landed by the lander
(`research-tree/build/tools/lander.mjs`), never by hand. The plan's content is `research-tree/build/FIRST-PAGE-ORCH.md`
((a) the places in `rust/`, (b) the SRS lines he approved, (c) your unit's row). Its units F2 to F5 and F1b are larger
than 6 M: wave A cuts them.

Follow `research-tree/build/briefs/RUST-PHASE-A.md`, section "Common", for everything below not said here: reading only
what is yours, cargo through the lane (`kit-queue ... lane-cargo`, `CARGO_BUILD_JOBS=4`, offline), clippy after a clean
check (FM-06.loop), the bans in `.rs` (FM-02, FM-03), writes, no download, a hook refusal never worked round, the
hand-back. Your target folder is the one your row names (an existing, warm folder: no new target folder; the disk has
55 GB free). The migration's `docs/program/monitor/round9/migration/SRS.md` and `FAILURE-MODES.md` bind you: read the rows
your unit names.

Your copy: `C:/rust-work/units/<unit>`; if it does not exist, make it with
`harness-kit/rust/target/release/kit-unit.exe start <unit>` (it branches from the landing line `build`). You end with
your work committed in your copy, your own tests passing there, and the file `C:/rust-work/units/_ready/<unit>` (empty for
a Rust unit; the test files a line for a check unit). The lander lands it. Then write your hand-back
`research-tree/build/rust-handback/<unit>.md` (under 150 words, tokens from `node research-tree/build/tools/tokens-self.mjs
"<your description>"`) and return its text.

The cut (fp-F0 and fp-F1a): write one row file a unit into your copy, folder `_cut/` (you may not write
`research-tree/build/rust-plan/`; the coordinator copies them there and adds their PLAN.md steps). Format: RUST-PHASE-A.md
"Row files", with "unit" names `fp-<letter><n>`, phase B, level "fp", `limit_M` = 1.3 x `expected_M`, expected at most
about 6 M each, from a measured basis (median builder unit of the Rust move 17 min; r57-0173), files disjoint between
units that may run at once, `needs` only what a unit truly needs to start, and its `tests`. Kind and model by the routes
and the state file's "Decisions of step 0": Opus (build-invariant) only where the truth invariant or a check lives; plain
code is Sonnet (build), with clippy in its loop from the first compile. Add a `_cut/README.md`: the table of units, the
order, and the sum against the parent's figure.

## fp-F0 (build-invariant, Opus; plan step 4.0; Skills: R, M)
The skeleton: the new crate `crates/truth` whole (recorded, worked out, not known, so code that uses "not known" as a
value does not compile; a `compile_fail` doc test proves it), and types and signatures only in the reader, the picture
and the glue, as FIRST-PAGE-ORCH.md (a) and (c) F0 name. The workspace compiles; bodies return empty values and the
oracle tests fail on them. Then cut F2 (reader), F3 (tree and boxes), F4 (controls, place, drag) and F5 (History) into
units of at most about 6 M, with SKILLS-RUN.md's and IMPECCABLE-RUN.md's build items (first-page-poc folder) assigned to
the units that own their files.

## fp-F1a (build-invariant, Opus; plan step 4.1; Skills: none, Node check code)
The fixture copies the app's records (`checks/make-fixture.mjs`); `checks/first-page-oracle.mjs` runs the picture's
`measure.mjs` and `build.mjs` on the fixture with a fixed now; `checks/truth.mjs` (C-090) with its four planted cases
(parent not known, parent hidden, parent guessed, status not known) that fail if drawn as fact, and the list of every
statement with its record; `crates-allow.txt` gains `truth`. Made to fail on purpose first (FM-01.breakit). Do not edit
`checks/run.mjs` (fp-L owns it): if C-090 must be registered there, say so in your hand-back. Write the 16 SRS lines he
approved (FIRST-PAGE-ORCH.md (b)) into `SRS.md` in your copy, each with `owner: fp1-0011`. Then cut F1b (baselines and
page checks C-091 to C-095) into units of at most about 6 M.

## fp-L (build-invariant, Opus; plan step 5.0; Skills: none, Node check code)
Make the level runs use lanes 2 to 4 when the target is the build line, as they do for today's tool (a full run in 23 min
there; on the build every check stays on lane 1 today: `research-tree/build/units/first-page/DURATIONS.md`). Files:
`checks/run.mjs` and the lane code only. Proof, once: one level-2 run on the current build with lanes, whose ids that held
equal those of the last single-lane run (`runs/last-level2.json`), with its time. If lanes cannot be made safe, say why and
change nothing.
