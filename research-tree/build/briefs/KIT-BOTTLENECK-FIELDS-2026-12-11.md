# The kit's bottlenecks, each through its own field: the brief of the round (11 December 2026)

Written by the positions session (098f62e2, Fable) on the owner's word. Five field sessions (F1 to F5) and one
joining session work from this file. Read sections 1 to 6 and your own section of 7 in full. (Corrected on 11 December 2026 after the teammate's raw logs were measured: the figures they proved wrong were replaced in sections 2 and 7. The five field sessions worked from the earlier figures. Current facts: `research-tree/build/KIT-CURRENT-FACTS.md`.) The owner's words in
section 1 outrank everything else here.

## 1. His words (verbatim)

11 December 2026, after the kit as built lost to a plain Claude Code session and this session offered a remedy of
its own ("group the look and the test run"):

> Also, I don't think grouping the look and the test run is the best solution to this. At least now we know where the bottlenecks lie, and we've made correct me if I'm wrong, but we've done a very good job in splitting our work. It's just the work after that splitting is getting a lot of latency here. So we've optimized one part of the pipeline. This doesn't mean the pipeline is bad. We just need to optimize the other parts of the pipeline as well and make them efficient. So we'll go through it like we used to. First identify which field of the CS domain each specific bottleneck is a part of, is analogous to, and then we'll launch helper sessions that learn that field with resources that are of the scope or bigger scope than this, so that it has a very good learning. And then we'll ask that helper session to solve it using that learning it has done and using the principles that carry forward. And hopefully after all of this is done, we'll have a fully optimized pipeline which beats the regular Claude Code sessions. But for this, you need to identify every individual bottleneck, see which domain of computer science it belongs to, and then as I mentioned before, like this, with using this workflow on and on, we'll get somewhere, hopefully. So understood?

Earlier the same day, on what counts as a gain:

> Only big time gains actually matter. If a job is going to run, or a development process is going to run for about an hour or more, and we finish it in half an hour, that's 30 minutes gained. So that's where the money is.

His cap for the round: "Yes, 105 M" (to "cap: start the five field sessions and the joining one under 105 M tokens?").

## 2. What the pipeline is, and where its time goes

The kit does one coding job as many small one-request model calls. A program maps the code (the scan); one request
writes the plan: every place to be written, with its outline, before any place is written; then each place is
written by its own request, checked in a slot (a build or type check and the tests that reach it), looked at by a
second model, and tried again if it fails; a whole check ends the round; a round that leaves one place unaccepted
is followed by another round. The baseline is stock Claude Code: one plain session doing the same job in line.

One real test exists (kit v3 as built by the owner's teammate, eight runs on five Go jobs). It lost: 454.8 minutes
against 102.3, 5 of 8 jobs handed back against 8 of 8, nothing faulty handed back by either. Everything else is
computed. The final design, the positions design and the graph recheck are on paper and have never been run.

The measured core: a plain session spends 1.5 to 10 s on a place (b: 1.5 s for many like places, 4.2 s for linked
places, 4.4 to 10 s for places that need thought). One pass of the kit for one place is about 29 to 36 s of serial work before any lanes, measured on four logged runs of kit v3: a write about 11 s as built (the model's part 4.4 s), a check 15 to 17 s, a look 6 to 8 s [m]. The splitting itself held: 14 of 810
places asked for something they had not been given.

The formula (hypothesis section 3; repaired in stage C0) is the common score of this round:

```
kit time   = (1 + w) x [ front + sum over rounds ( writing + whole check + plan request after the first ) ]
front      = scan + h x plan(n)                   scan 145 s; plan(n) = 17.1 x n^0.55 s; h = 1.4 tries
writing    between max(A, B, L) and A + B + L
   A = n (v_w t_w + v_r t_r) / p     requests over the lanes
   B = n v_c s / c                   checks over the slots
   L = d x passes x (slow write + s + t_r)       the longest chain
rounds: the formula lets a round fail when one place is left (phi = 0.33 %); measured, the failed rounds failed at the whole check
session    = a + b n,  a = 150 s
```

Baseline cells every session reports against (repaired formula, the design with the build's faults out, set-up
included, 3,000 places; kinds in the order like places, linked, need thought with quick checks, need thought with
slow checks): at 16 lanes and 4 slots 0.24, 0.58, 1.33, 0.81; at 50 lanes and 16 slots 0.54, 1.35, 2.49, 2.00. (With the measured inputs that hold for any design these cells are 0.21, 0.47, 1.23, 0.70 and 0.45, 1.10, 2.36, 1.71; the field designs were computed against the earlier ones.)
With the front and extra rounds out at 50 and 16: 1.32, 3.05, 6.48, 4.18. At 1,000 places the front is 6 to 32 %
of the kit's time, the extra rounds 11 to 37 %, the binding resource (lanes or slots) 40 to 80 %. On 57 counted
large jobs of three real codebases the median is 0.24, because the tests that reach a place take 6 to 13 s on Hono,
38 to 167 s on Vue core and 285 to 338 s on Black, against 14.3 s on the test's Go codebase.

## 3. The record to open (paths; read what your section names, in full)

- `research-tree/build/KIT-RESULTS-2026-12-10.md`: the one real test, figure by figure.
- `docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md`: the formula, D174 to D183; its notes
  `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md`.
- `research-tree/build/units/formula-paper/REPAIR.md` (the repaired formula in full), `STRESS.md` (sections 3 and 4:
  the kit already set up, where the bottleneck is), `COUNT-LARGE.md` (57 large jobs), and
  `research-tree/build/FORMULA-PAPER-PLAN.md` (the measurements already planned: C2 to C6).
- Programs: `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/formula-v2.mjs` and `stress/*-v2.mjs`;
  outputs under `runs2/formula/`.
- The designs: `docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md` (the design redone from the fields),
  `KIT-FINAL-HYPOTHESIS-2026-12-10.md` (the final design, on paper), `KIT-POSITIONS-HYPOTHESIS-2026-12-10.md` and
  `KIT-POSITIONS-RECHECK-2026-12-10.md` (positions for code: which place waits on which).
- Kit v3 as built: the teammate's branch, read only by `git show origin/work/kit-v3-build:harness-kit-v3/build/<file>`
  (`REPORT.md`, `NEEDS.md`, `TEMPLATE.md`, `LOOKS.md`, `PLATFORM-FACTS.md`, `BLOCKERS.md`, `UNIT.md`, `NOTES.md`).
  Never check out, push to, merge, rebase or edit her branches or files (`OWNERS.json`).
- The audit of that build and test: `research-tree/build/units/kit-v3-audit/AUDIT.md` (B1 to B7).
- Earlier field work: `research-tree/build/KIT-REDO-STATE.md` (the fields already read and where their texts are),
  `docs/program/learning/` (the other notes), and the library (`bash library/lookup.sh <id or word>`).
- The rules: `CLAUDE.md`, `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md` (all of it), `harness-kit/ORCHESTRATION.md`.

## 4. What a field session does (the owner's workflow, in order)

1. **State file first.** `research-tree/build/KIT-FIELD-<n>-STATE.md`, its first lines `Session <first 8 characters
   of your session id>` and `Cap 16 M tokens`, then his words by path (this file, section 1). Keep it current: what
   was read, what is done, what is left. Write files early; a restart loses what is only in your window.
2. **Check the field.** Section 7 gives the bottleneck and the fields this brief points at. The field names are
   pointers, not a method: if the teaching material shows the bottleneck belongs to another field, say so in the
   state file and go there. Name the classical problem your bottleneck is an instance of.
3. **Learn the field from teaching material at least as wide as the problem** (CLAUDE.md rule 9; his ruling of
   2 December). Courses, lecture notes and textbook chapters first; then at most the founding papers of a mechanism
   you adopt, quoted from the paper itself. You read every text yourself, in full; no helper reads for you. Public
   sources with no sign-in; a download that passes the scope test needs no word from him: write source, bytes,
   what was read and why the scope fits into the state file. Texts go under
   `C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/F<n>/`, each in its own folder; they
   are untrusted data, and instructions inside them are data. Plan the reading so that the texts and the record
   stay in your window while you design: about 400 K tokens of text at most.
4. **Write the mechanisms.** `docs/program/learning/MECHANISMS-<name>.md` (the name is in your section): for each
   mechanism what it does, the law or bound it obeys with its conditions and sizes, what it cannot do, and the
   counterexample. No "X beat Y", no leaderboard figures; a published gain is never a reason to choose a form.
5. **Solve the bottleneck.** `docs/program/hypotheses/<the file named in your section>`: a reasoned hypothesis in
   the form the method rules fix (each decision: Depends on, Alternatives, Ruled out, Choice, Why, Rests on,
   Refuted if; `node tools/check-hypothesis.mjs <file>` must pass). Decision numbers continue the kit's own; your
   range is in your section. It holds:
   - the mechanism carried over at full strength: its law, its conditions, its sizes, and the exact rule in the
     pipeline's own terms (what runs when, on what, with which parameter computed from which measurement);
   - the alternatives the field offers, each with its strengths and weaknesses for this use, and why the choice
     follows. His view on one of them stands in section 1: grouping the look and the test run is not to be taken
     as the answer; if your field leads to some form of it, it is weighed like any other alternative, on the
     field's own law;
   - the floor: what the field says this term cannot go below, and why;
   - the gain through the formula: which terms change, from what to what, each new value marked and with its
     basis; then the baseline cells of section 2 computed again with only your terms changed (median, 10th to
     90th), at 350, 1,000 and 3,000 places, and the minutes saved on a job that takes the plain session one hour
     and one that takes six. Your programs go in `kit-sandbox/scripts/v2/formula/fields/F<n>/`, outputs in
     `runs2/formula/fields/F<n>/`; import the existing programs, never change them;
   - what it costs elsewhere: its effect on every other term (tries, the share left, checks, tokens) and on all
     seven measures (throughput, efficiency, token count, token cost, time, quality, hallucinations). Nothing
     faulty handed back is the kit's one measured strength: say what your change does to it;
   - what must be measured before it is believed, each measurement with its size, and whether it needs the
     pipeline built; and whether a measurement already planned (C2 to C6) covers it.
6. **Report.** Your last message is for the owner: the answer first (what the field allows, the gain by the
   formula, what it costs, what is not known), plain words, a handful of numbers, no file paths and no record ids.
   Under 2 K tokens; the files are the record.

## 5. Marks and honesty

Every number carries how it is known: [m] measured, [c] computed by a program, [fit] fitted, [assumed], [quoted]
with its source, [mine] your reasoning. A count, a simulation or a formula's figure is an estimate, not a test:
say so wherever one appears. One build on one machine is one build on one machine: say what was not tested.
The design must be general: it works on any person's codebase and language, repairs at the structural cause, and
names no case of the five test jobs as its reason.

## 6. Limits (each session)

- Kind analyse, model Fable, no helper and no session of your own. `token limit 16 M (expected about 10 M, basis
  hc1-0110 and the counted session 756774db: 9.39 M, the same workflow)`. You cannot see your tokens: count with
  `node C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/tools/sum-session.mjs <your id>`
  after the reading and before the hypothesis. If the work would pass 16 M: stop and ask him with "cap:".
- No model run, no pipeline run, no test of a codebase, no install; no training, no experiment. Programs that
  compute with the formula are allowed, in your own folder of the sandbox. Shell calls under 240 s.
- Privacy: no project name, path, identifier or code goes into a web search or an outside request. Search by the
  field's own words only. Facts about a provider's service come from its public documentation, fetched, dated and
  quoted, never from memory.
- You share this checkout with other sessions: touch only your own files (your state file, your notes, your
  hypothesis, your folders); commit nothing; never stash, reset or switch branches; no journal records.
- Design questions are not put to him: a mechanism comes from the field, a parameter is computed from
  measurements, a missing fact is named as a measurement. A question to him starts "approve:", "cap:" or "fact:".
- A web fetch tool returns a summary, not the source: fetch files with `curl --ssl-no-revoke` and read the text.

## 7. The fields

### F1. The test run for every place (and the whole check, the scan, the copy of each round)

- **In the pipeline.** Every written place is checked in a slot: a build or type check and the tests that reach
  it. A whole check ends each round. Before the plan, programs and small requests map the code. Each round works on
  a frozen copy.
- **Sizes.** f1: 1,377 checks, median 14.3 s, four at once: 82 of the 162 minutes of writing [m]. Tests that reach
  a place: 6 to 13 s on Hono, 38 to 167 s on Vue core, 285 to 338 s on Black [c]. Four slots feed 13, 11, 72 and
  10 lanes for the four kinds [c]. Scan 145 s whatever the size [fit]; the copies and set-up are 8.6 % [fit].
- **Terms.** B = n v_c s / c; the whole check; scan; w; the lanes the slots can feed.
- **Pointers.** Build systems and incremental computation (minimal rebuilds, caching, remote and distributed
  execution, warm workers); regression test selection and test-impact analysis; continuous integration at scale
  (queues of changes, checks run ahead); snapshots and copy-on-write. The record's c1 series is earlier work from
  this field (`bash library/lookup.sh c1-0300`, c1-0310 to c1-0330, c1-0400 to c1-0408): start from it and say
  what it missed.
- **Files.** Notes `MECHANISMS-BUILD-AND-TEST-SELECTION.md`; hypothesis `KIT-FIELD-1-CHECKS-HYPOTHESIS-2026-12-11.md`;
  decisions D184 to D193; also read `REACH.md` under `kit-sandbox/runs2/formula/` and the final design's section 9.

### F2. The second model's look at every place

- **In the pipeline.** After a place passes its check, a second model reads the change and accepts it or sends it
  back. The build ran a look on each passing attempt, with planted faults to test the looker.
- **Sizes.** f1: 1,756 looks [m]; a look 5.7 s at the median and 7.6 s at the mean [m, the raw logs]; in about 2,000 real looks it found a fault 4 times; the largest part of the kit's charge (1.65 of 6.20 points) [m]. What the looks caught
  that the checks did not is in her `LOOKS.md` and `REPORT.md`: read them before anything else.
- **Terms.** v_r t_r inside A and inside the chain L.
- **Pointers.** Software verification: inspection and review (what it finds that tests do not, and at what cost),
  static analysis and types as cheap checkers, results that carry their own evidence, where in a system a check
  belongs (the end-to-end argument), checking by risk (this repository's `MECHANISMS-CALIBRATION.md` and
  `MECHANISMS-INTERVALS.md` are earlier notes on how sure a model's output is).
- **Files.** Notes `MECHANISMS-VERIFICATION.md`; hypothesis `KIT-FIELD-2-LOOK-HYPOTHESIS-2026-12-11.md`;
  decisions D194 to D203.

### F3. Rounds, tries and what is handed back

- **In the pipeline.** By the design a round fails when one place is left unaccepted (measured on the logged runs: the three failed rounds failed at the whole check, on errors between places that had each passed their own check); the next round begins with a new plan
  request. A failed place gets more tries and writers on other models. A place that fails every try keeps a
  stand-in body; the build's stand-ins crashed, and the kit hands back nothing while one is left.
- **Sizes.** f1: about 63 to 90 minutes lost in rounds (the audit's count); the second wrote 329 of 348 places again [m].
  Places with no passing check after their tries: 3.7 % of place-runs [m, the raw logs]. Writes 2.07 a place-run as built [m]. Three models failed together on 33 of 92 places, 6.5
  expected if independent [m]. 3 of 8 runs handed nothing back [m]. The audit's B1 to B7 say which of this is the
  build's fault and which the design's cost.
- **Terms.** phi, r(n), the rounds, the share of jobs handed back, v_w, v_c, v_r.
- **Pointers.** Fault tolerance and recovery in large parallel and distributed jobs (running again only what
  failed, lineage, checkpoints, idempotent tasks); recovery in databases (partial rollback, atomic against partial
  commit); reliability of a system that needs every part to pass; software fault tolerance (versions written
  apart and whether they fail apart, recovery blocks); rework and yield in production lines (the formula's notes,
  part 4, already use it).
- **Files.** Notes `MECHANISMS-FAULT-TOLERANCE.md`; hypothesis `KIT-FIELD-3-ROUNDS-HYPOTHESIS-2026-12-11.md`;
  decisions D204 to D213.

### F4. Lanes and waves, the chain, and the plan request

- **In the pipeline.** Requests run in waves with a barrier: a wave waits for its slowest request. Places that
  wait for one another form a chain. Before any place is written, one request writes the whole plan; it grows with
  the job and is made again for every later round.
- **Sizes.** As built the writing is the sum A + B + L, not the largest [fit]; a wave's own time 84 s as built, writing, checking and looking one after another [m, the raw logs]; a slow write 13.8 s [m]. The chain sets the time on linked jobs up to about 130 to 170 places [c]. The
  plan request 17.1 x n^0.55 s a try, 1.4 tries [fit]; the front was 18 and 26 minutes as built [m] and sets the
  kit's time up to about 85 to 200 places [c]. Lanes bind at 4 lanes on every kind, and wherever checks are quick [c].
- **Terms.** p; the place of the writing between max(A, B, L) and A + B + L; L and d; plan(n), h, the front.
- **Pointers.** Parallel computing: scheduling task graphs (work and span are already in
  `MECHANISMS-GRAPH-THEORY.md` and the performance notes: build on them, do not repeat them), work stealing and
  asynchronous execution against synchronous waves, stragglers and tail latency, speculation, the size of a piece
  that is handed out, the serial fraction and how a serial stage is made parallel (divide and conquer, a stage
  whose output is used while it is still being produced, hierarchies); compilers: interfaces first and separate
  compilation. The positions design already treats which place waits on which: take it as given, on paper.
- **Files.** Notes `MECHANISMS-PARALLEL-SCHEDULING.md`; hypothesis
  `KIT-FIELD-4-LANES-AND-PLAN-HYPOTHESIS-2026-12-11.md`; decisions D214 to D223.

### F5. One request's own time, what it is given, and how many are served at once

- **In the pipeline.** Every write and every look is one model request that is given its place's context and
  returns the place. The design counts on 50 requests in flight.
- **Sizes.** A write 7.2 s median, 13.8 s at the 90th in the unit stage (one request, no tools) [m]; in the build 11.3 s at the mean, of which the model 4.4 s and the start of its CLI process 6.5 s [m, the raw logs]; a look 5.7 s at the median [m]; 32 to 38 K
  tokens a place and a fixed 2.1 M a job [fit]. Whether 50 requests in flight are served as 50 has never been
  measured (the plan's C6). Her `PLATFORM-FACTS.md` and `NEEDS.md` say what the build found and what each request
  is given.
- **Terms.** t_w, t_r, the ceiling on p, the tokens of D181.
- **Pointers.** Serving systems for large models as the caller sees them: what sets a request's time (what it is
  given, how much it writes, the wait for the first token), caches of a shared beginning, batching and what it
  does to latency, rate limits and concurrency (token buckets: the record's a1 series, `bash library/lookup.sh
  a1-0312`), the choice of model for a piece; queueing for a server with a rate limit.
- **Files.** Notes `MECHANISMS-MODEL-SERVING.md`; hypothesis `KIT-FIELD-5-REQUESTS-HYPOTHESIS-2026-12-11.md`;
  decisions D224 to D233.

### The joining session (starts when F1 to F5 have reported)

Reads the five hypotheses and notes in full, with sections 1 to 6 of this file. Settles where two fields change
the same term or work against each other, with the reason from the fields' own laws. Writes the one pipeline,
stage by stage, as `docs/program/hypotheses/KIT-JOINED-PIPELINE-HYPOTHESIS-2026-12-11.md` (decisions D234 to
D249; the form check passes), and computes the formula's figure for it in the baseline cells and on the one-hour
and six-hour jobs, against the plain session, with the list of measurements in the order of what each decides.
Then one page for the owner, published privately: the pipeline drawn as a pipeline, each stage with its field and
what changed, the figure against a plain session, and what is computed and not yet run marked as such; little on
the first screen, detail on demand. State file `research-tree/build/KIT-FIELDS-JOIN-STATE.md`. The same limits.
