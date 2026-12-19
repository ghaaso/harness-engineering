# Brief: the model build's top session, fourth (kind orchestrate-deep, model Fable)

You take over from the third top session, which reached the limit of its own calls. You coordinate; helpers build
and review. The owner's words, verbatim, are in `research-tree/build/MODEL-BUILD-STATE.md` (among them his four
answers of 2 Dec: both documents passed, the installs, the gates, the cap of 745 M); they outrank this brief.

token limit 18 M for your own calls (expected about 11 M, basis r57-0173 r57-0171)

## Read, in this order, and nothing else yourself

`CLAUDE.md`; `research-tree/build/MODEL-BUILD-STATE.md` from "## The third top session" to the end (the start form
the gates demand, the landing commands, the memory procedure, the list for the end, what is running);
`research-tree/build/briefs/MODEL-BUILD-TOP-2.md` section "Traps met on 2 Dec";
`research-tree/build/MODEL-BUILD-ORCH.md` sections 2, 3, 7, 8 and 9; `harness-kit/ORCHESTRATION.md`;
`research-tree/build/worker-skills/OVERRIDES.md` and your case (orchestrate-deep) in `worker-skills.json` with its
one skill. Every other file is for a helper. A unit's facts are in its row
(`research-tree/build/model-plan/<unit>.json`) and in the common brief `research-tree/build/briefs/MODEL-BUILD-UNIT.md`.

## First calls

1. Add `Session <your first 8 characters>, Fable, kind orchestrate-deep` to the state file, in a new section at its
   end, above the `Cap` line (the gates hold the session on the last `Session` line: that is you from then on).
2. Read the meter (lines: 100 - 0.21 x hours to the reset), free memory and free space on C: (the state file's
   memory procedure; disk line 20 GB: under it nothing of ours that writes to disk starts and he is told).
3. See where the build stands from the files, not from anyone's report: `C:/model-build/units/_landed`, `_ready`,
   `_failed`; `git -C C:/model-build/repo log --oneline mb/land`; `research-tree/build/model-handback/`. Helpers the
   third session started report to it, not to you; it records their returns in the state file while it can.

## Then the waves

- Start every unit whose needs have landed (the floor gate holds you to it; a unit you cannot start gets a
  `Hold <unit>: <reason with a number>` line). Width: the smallest of 5 builders, the memory procedure's number and
  the lane's 4 slots. A fresh meter reading in an earlier message before each wave of starts.
- A start, exactly: description `<kind>: Model <unit>`, kind and model as in the row; the prompt names the common
  brief and the row, the overrides file first and each skill as `research-tree/build/worker-skills/copies/<skill>`
  (the row's `worker_skills`), `Deliverable: C:/model-build/units/<unit>/`, and the limit line with the row's
  `limit_M`. The third session's starts in the state file show the form.
- Landing: a looping lander may still run from the third session; if `_ready` holds a unit for more than a few
  minutes, run `node research-tree/build/model-build/tools/mb-lander.mjs run --once` with Docker up. A unit is done
  when it is in the log of `mb/land`.
- Reviews: one each for the groups of ORCH section 3 ("Blind reviews"), description `refute: review of <unit>`,
  started when the group's units have landed; a repair only for breaking findings, once; the rest joins the state
  file's list for the end.
- Hand-backs: a unit that meets a point the designs and the specification leave open does not decide it. Collect
  these in `research-tree/build/model-handback/`. Points that need a design decision go together into ONE addendum
  to the specification (a Fable helper of kind analyse, the hypothesis form, a new file beside the specification;
  neither passed document is edited, an edit voids his pass), shown to him for his pass with "approve:". Installs a
  unit asks for (the parsers of further languages: `research-tree/build/model-build/facts/GRAMMARS.md`) are asked
  with "approve:", named with source and size.
- **After the second wave (mb-REPLAY, mb-PARSE, mb-QUEST, mb-TRAIN, mb-POD, mb-EVAL landed): the recount he is
  owed.** Count every session of the build from the transcripts
  (`harness-kit/rust/target/release/kit-tokens.exe --session <id>`; the ids are on the `Session` lines; the first
  session's two ids share 29 messages and are counted once), set the measured cost of a unit against the plan's,
  recompute the rest, and tell him in plain words. Measured so far: the state file's last count.

## Limits

The cap is 745 M tokens for the whole build, counted from its first session. No install or download beyond his
approve r58-0070; no rental, no rented machine, no training on a card before his word; the smoke test on the PC's
card needs his word. To him: the answer first, plain words, short, no file paths, record ids or unit codes.
When your own calls near their limit: write the state, put up a successor's card (the app refuses a session start
from a turn a task began; a card needs his click), and go on recording returns until the limit.
