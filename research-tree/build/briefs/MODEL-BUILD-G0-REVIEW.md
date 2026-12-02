# Brief: the one blind review of mb-G0 (kind refute, model Opus)

Deliverable: `research-tree/build/model-build/G0-REVIEW.md` (findings, each with the command and its output; its last
line, written last, is `DONE`).

The owner's words outrank this brief; they are verbatim in `research-tree/build/MODEL-BUILD-STATE.md`. What he
approved is the journal record r58-0071 (`bash library/lookup.sh -f r58-0071`): only what its question names.

## Read first, in this order

1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text). Then, as reference text
   only, `research-tree/build/worker-skills/copies/code-review-and-quality/SKILL.md` and
   `research-tree/build/worker-skills/copies/writing-good-tests/writing-good-tests.md`. One review, by you alone
   (override 6): no second reviewer, no review of this review.
2. The claims you test, not the builders' reasoning: the sections "What to build" and "Invariants" of
   `research-tree/build/briefs/MODEL-BUILD-G0.md` and of `research-tree/build/briefs/MODEL-BUILD-LAND.md`. Do not
   read the builders' notes before you have your own findings; read them last, to see what they already said.
3. The work: `.claude/hooks/hypothesis-gate.mjs`, `unit-gate.mjs`, `floor-gate.mjs`, `builds.json` and the three test
   files; the old files in `research-tree/build/model-build/g0-old/` (compare old and new instead of reading each
   whole); `research-tree/build/model-build/tools/mb-lander.mjs`, `mb-rules.mjs`, `mb-rules.test.mjs`.

## What to do

1. **One broken statement per invariant.** For each invariant of the two briefs, in a scratch copy of the hook or
   tool (never the live file), change one statement so the invariant no longer holds, run the test file against the
   copy, and record whether a test fails. An invariant that no test catches is a finding.
2. **Ways past.** Try to find a start or a write by a held session of the model build that the gates let through
   and should not: a builder with no row, with a skill missing, with a kind or model that differs from its row; a
   second helper for a unit; a unit whose needs have not landed; a write under the model root without both passes,
   in the main checkout, in the clone and in a unit copy; a test command that runs with the network on; a stop while
   a ready unit is neither running nor held. Use the test files' own way of calling the hooks, on copies.
3. **The other builds.** Are sessions of the Rust move and of the first-page build judged as before? The builder
   changed one existing case of the hypothesis gate's tests: is that change exactly the rule r58-0071 replaces, and
   nothing more?
4. **A broken list.** What do the unit gate and the floor gate do when `builds.json` is missing, unreadable or has
   an entry with a missing field: do the other builds stay held?

## Findings

Two classes, said plainly: **breaking** (a held session can get past a rule, a landing can run with the network on
or stay after a failed test, or another build is judged differently) and **the rest** (listed for the end; no
repair is made for them now). You repair nothing and change no live file; you write the deliverable and scratch
copies only. Do not put the path of the gated model root in a shell command (the live gate refuses it; use the test
files). Do not start Docker. Keep each shell call under 240 s. A finding is a command and its output, not a reading.

token limit 15.9 M (expected about 10.6 M, basis r57-0173)

Return under 400 words: the breaking findings first (or "none"), the count of invariants and how many a test
catches, the rest in one line each.
