# An emulator of the pipeline, checked against the real runs: the brief (11 December 2026)

Written by the positions session (098f62e2, Fable) on the owner's word. One orchestrating session works from this
file. Facts about the kit come from `research-tree/build/KIT-CURRENT-FACTS.md`; where this brief and that file
differ, that file is the later one. The owner's words in section 1 outrank everything else here.

## 1. His words (verbatim, 11 December 2026)

> okay this table of bottlenecks cant you run these in parallel like we did the architecture one and then once they're all done we'd test them emulate them?

> we dont have her machine\

Asked "cap: start the redo of the failed-rounds fix and the emulator here, in parallel, under 50 M tokens?", he
answered:

> Yes, 50 M

## 2. What it is for

To try every repair and both architectures, alone and together, without building the pipeline and without the
teammate's machine. A program replays the pipeline event by event (each request, check, look, wave, round, plan
request and start), fed by what was measured in the four logged runs of kit v3. It must first reproduce those runs.
Its figures are estimates, not tests; its worth is that it is checked against real runs first and that it takes
measured inputs as they come in.

The speed-up formula cannot do this job: with the true inputs its error stays near a factor 1.8, because its
structure is off on how many waves a round has and on why a round fails
(`research-tree/build/units/formula-paper/C1-LOGS.md`, "What this says").

## 3. What exists

- The raw logs, read only: `C:/Users/User/Documents/projects/research-runs/teammate-raw-2026-12-11/kit3-final-fomi-raw/`
  (four runs; another project's code: nothing from it leaves this PC). The programs that already read them:
  `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/logs/` (`lib.mjs`, `session.mjs`, `kit.mjs`,
  `timeline.mjs`, `refit.mjs`), outputs under `runs2/formula/logs/`. Reuse them.
- The designs to be emulated: the kit as built and as designed (the formula hypothesis and
  `docs/program/hypotheses/KIT-FINAL-HYPOTHESIS-2026-12-10.md`); the five repairs
  (`docs/program/hypotheses/KIT-FIELD-1-…` to `KIT-FIELD-5-…-HYPOTHESIS-2026-12-11.md`: read each one's rule, not
  its figures, which rest on overturned inputs); the units design
  (`KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md`, section 6 and D242 to D247).
- Cuts: counted (`research-tree/build/units/kit-fields/PIECES-COUNT.md`, two readings) and, from the test by hand,
  measured on real jobs (`research-tree/build/KIT-UNITS-TEST-STATE.md`; its result will be
  `research-tree/build/units/kit-fields/UNITS-TEST.md`).
- A session is redoing the repair of failed rounds from its measured cause
  (`research-tree/build/briefs/KIT-ROUNDS-REDO-2026-12-11.md`); its design will be
  `docs/program/hypotheses/KIT-ROUNDS-FROM-CAUSE-HYPOTHESIS-2026-12-11.md`.

## 4. What the session does, in order

1. **State file first**: `research-tree/build/KIT-EMULATOR-STATE.md`, first lines `Session <first 8 characters of
   your session id>` and `Cap 30 M tokens`. Keep it current after every step.
2. **Learn the method**, from teaching material at least as wide as the task, read by you yourself in full
   (CLAUDE.md rule 9): how a system is simulated event by event from traces and from measured distributions; how
   such a simulator is verified and validated against the real system; how its results are analysed; which mistakes
   are common. Courses and textbook chapters first; public sources; source, bytes and why the scope fits in the
   state file; texts under `C:/Users/User/Documents/projects/research-runs/kit-emulator-2026-12-11/`
   (`research-tree/build/KIT-FORMULA-STATE.md` lists course material of this field already on this PC). Then
   `docs/program/learning/MECHANISMS-SIMULATION.md`: each technique with what it can and cannot show.
3. **The spec before any code**: `research-tree/build/units/kit-emulator/SPEC.md`: what an event is; what is drawn
   from which measured distribution and what is taken from a run's own record; what is not modelled and why; the
   kinds of emulator the method offers, with why the choice follows; the validation and its bar; the list of
   configurations.
4. **Build it** under `kit-sandbox/scripts/v2/emulator/`, outputs under `runs2/emulator/`, with tests of its own;
   import the existing programs and change none. JavaScript on Node, as the sandbox's programs, unless a measured
   split of its run time says another language (his word of 10 December on languages).
5. **Validate**, against a bar written into the spec before the first comparison:
   - fed each logged run's own counts, the build as it ran comes out within a factor 1.3 of that run's time, and
     each of its phases (front, writing, checks, looks, whole checks, rounds) within 1.5 (two runs of one job
     differed by a factor 1.3 in the real test);
   - with each job left out in turn and the other jobs' distributions fed in, the error on the left-out job is
     below the formula's 1.8 (root mean square of the factor);
   - what the formula got wrong comes out right without being told: the number of waves a round, the requests in
     flight (1 to 4 of 16 as built), rounds failing on one place left without an accepted change, never on a misfit between accepted places (`research-tree/build/KIT-ROUNDS-REDO-STATE.md`).
   If the bar is not met, say so, say which part misses, and mark every later figure that leans on that part.
6. **Emulate**, each figure a median with its 10th and 90th over repeated draws, at 350, 1,000 and 3,000 places for
   the kinds of job the logs support, and on the real jobs of the test by hand; all against the plain session as
   measured (its start and its seconds a place):
   - the kit as it ran; the kit as designed, at 16 requests and 4 check slots and at 50 and 16;
   - each of the five repairs alone, as its design states the rule; the repair of failed rounds from its measured
     cause if that design exists by then, else the measured failure left in;
   - all repairs joined;
   - the units design, with the cut the test by hand measured and with the counted cuts under both readings.
   Every assumed input is a band and is listed with what would measure it. Before you read any timed result of the
   test by hand, write the emulator's own prediction for its job, both arms, into
   `research-tree/build/units/kit-emulator/PREDICTION.md` and record the file's SHA-256 in the state file; then
   set the result beside it.
7. **Deliverable**: `research-tree/build/units/kit-emulator/EMULATION.md`, its last line `DONE`: the validation with
   its bar and its outcome; the table of configurations; which inputs carry each result; what an emulation cannot
   show. Then one page for the owner, published privately and looked at once as rendered: on the first screen,
   sparse, how well it matched the real runs, each fix alone, all together, both architectures, against a plain
   session, with everything marked as emulated and not run.
8. **Report.** Your last message is for the owner: the answer first (did the emulator match the real runs; which
   fixes move the time and by how much; which architecture comes out ahead and how sure that is), plain words, a
   handful of numbers, the page's link, no file paths and no record ids.

## 5. Limits

- Kind orchestrate, model Opus. Helpers by the tier routes (`.claude/hooks/tier-routes.json`,
  `harness-kit/ORCHESTRATION.md`), each with its limit line and no helpers of its own; you read the method
  yourself; read the usage meter before a wave and between steps. `token limit 30 M (expected about 22 M, basis
  r57-0173, an Opus builder unit with its helpers 32.3 M, and the logs session, 11.47 M)`. The cap holds you and
  your helpers: count after every step
  (`C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/tools/sum-session.mjs`). At the cap:
  stop, write what is done, ask him with "cap:".
- No model run, no pipeline run, no install, no download beyond teaching material. Shell calls under 240 s; long
  runs in the background with a log; no polling loop.
- No project name, path, identifier or code goes into a web search or an outside request.
- Shared checkout: touch only your own files; commit nothing; never stash, reset or switch branches.
- Every number carries how it is known; every figure of the emulator is an estimate and is called one. Four logged
  runs of one build on one codebase and one machine are its whole ground: say what it cannot show. Design questions
  are not put to him.
