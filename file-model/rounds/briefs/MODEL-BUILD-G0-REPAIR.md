# Brief: the one repair of mb-G0, breaking findings only (kind build-invariant, model Opus)

Deliverable: the hook files and tools named below with their tests, and
`research-tree/build/model-build/G0-REPAIR-NOTES.md` (per item: the cause, the change, the test that fails on today's
file and passes on the new one, with output; written as you go; its last line, written last, is `DONE`).

The owner's words outrank this brief; they are verbatim in `research-tree/build/MODEL-BUILD-STATE.md`. What he
approved is the journal record r58-0071 (`bash library/lookup.sh -f r58-0071`). His rule for repairs (1 Dec): a
finding is repaired at its structural cause, never by one if-statement per case.

## Read first, in this order

1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text). Then, as reference text
   only, in `research-tree/build/worker-skills/copies/`: `verification-before-completion/SKILL.md`,
   `writing-good-tests/writing-good-tests.md`, `diagnosing-bugs/SKILL.md`, `property-based-testing/SKILL.md`.
2. `research-tree/build/model-build/G0-REVIEW.md` (the findings, each with its command; the reviewer's scratch cases
   are named at its end) and `research-tree/build/model-build/G0-NOTES.md`.
3. The parts of `.claude/hooks/unit-gate.mjs`, `floor-gate.mjs`, `builds.json` and their test files that the four
   items touch; `research-tree/build/model-build/tools/mb-lander.mjs`.

## Repair these four, and nothing else

1. **The list of builds can never release a held session.** Today a missing or unreadable `builds.json`, or an entry
   that lacks a field the gates need, lets the sessions of the first-page build and of the model build through both
   gates, and confuses the Rust move's own rules with another build's rows. A list that cannot be used must stop,
   loudly: neither gate lets a start or a stop through on that ground, and the refusal names the fault in the list.
2. **A held session of the model build starts only planned units.** (a) A description that names an `mb-` unit is
   judged against that unit's row whatever its other words; leaving out the entry's word is no way past the row, the
   kind, the model, the needs and the one-helper rule. (b) A start that is not a unit and whose prompt names a place
   where the build's code is written is refused; those places (the clone, the copies directory, the model root)
   belong to the build's entry in the list, not to the code. A start that only reads and names none of them still
   passes. The review's two cases of this finding must be refused.
3. **One name, one unit.** Unit names are compared in one normalised form everywhere they are compared, the
   second-helper check included, so a change of letter case is the same unit. This code is shared by all builds: the
   rule does not change, and every existing case passes unchanged.
4. **The landing check has a test.** A change that makes `mb-lander.mjs check` report success when a row's test
   fails must be caught by a test file. No Docker in the test: the docker call is replaced by a stand-in.

Everything else in the review is listed for the end of the build and is not touched now.

## How to work

The hooks are live for every session in this checkout the moment a file is saved; another build's sessions and the
model build's first unit are running under them now. Work on copies in your scratch directory; run the test files
there; replace a live file only when all of its tests pass, one file at a time; keep the files you replace in
`research-tree/build/model-build/g0-repair-old/`. No existing test case is edited or removed. Commit nothing.

When the four are in: run the reviewer's scratch cases for these findings again against the live hooks and put the
output in the notes (each must now be refused); run the three hook test files and the landing tools' test files and
copy the counts as printed.

Do not put the path of the gated model root in a shell command (the gate refuses it; use the test files). If a gate
refuses a call, do not work round it: note it and hand back. Keep each shell call under 240 s. A done claim is the
command's output read in the same step.

token limit 15.9 M (expected about 10.6 M, basis r58-0110)

Return under 400 words: per item one line (cause, change, test), the test counts as printed, the scratch cases'
outcome, anything left open.
