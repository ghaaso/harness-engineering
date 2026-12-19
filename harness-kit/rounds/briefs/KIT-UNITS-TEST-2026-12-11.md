# The units design run by hand against a plain session, on two real jobs: the brief (11 December 2026)

Written by the positions session (098f62e2, Fable) on the owner's word. One orchestrating session works from this
file. It is the first real run of anything from the new design. The owner's words in section 1 outrank the rest.

## 1. His words (verbatim, 11 December 2026)

> so any bottlenecks crushed yet?

The answer he was given: no; nothing that runs is faster than this morning; the first step that can crush something
is to run the new design by hand on two real jobs against a plain session on the same jobs, staged. Asked "approve:
test the new design by hand against a plain session on two real jobs, under 90 M?", he answered:

> Yes, staged

Earlier the same day: "Only big time gains actually matter. If a job is going to run, or a development process is
going to run for about an hour or more, and we finish it in half an hour, that's 30 minutes gained."; and on how
flaws are fixed: `research-tree/build/briefs/KIT-ARCHITECTURE-FLAWS-2026-12-11.md`, section 1.

## 2. What is tested

The design: `docs/program/hypotheses/KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md` (D234 to D249; a fresh
session is bringing its figures in line with measured logs while you work: read the file as it is when you start
and note its state). In short: a head cuts the job into units, each one connected piece of tens to hundreds of
places, and fixes first only what two units share (the seams); each unit is done by one plain session with tools
in its own copy, which writes, runs and mends its own piece; the units' results are joined; one whole check ends
the job; one session mends what the join breaks. Read its section 6 (the pipeline, stage by stage), D242 to D247
and D249 in full before anything: D249's rows 2, 3 and 4 are this test.

**What of the design must be in the test.** The owner asked while this brief was written: "this wtesti will be with
the architectural fix and other stuff right ?" Yes, and the test is run so:
(a) the architectural fix itself, as above;
(b) the positions design's rule for the cut, as D243 says (a place depends on its neighbour's outline and not its
inside, applied between units): start from the pieces a program finds under that rule (the count's programs,
`kit-sandbox/scripts/v2/formula/fields/PIECES/pieces.mjs`, and its rows for the chosen jobs), pack them into units
of D242's size, and have the head fix the seams between those units;
(c) every part D239 keeps from the five field designs that can be done by hand on two jobs: D244's four places of
checking, each once and each timed, and D245's landing and mending with no stand-in.
A kept part that needs a program and cannot be done by hand (starting a unit while later seams are still being
written; choosing the landing's tests by a map of reach where the codebase has no map) is named in the result as not
run, with the way it would move the design's time. Nothing the design asks for is left out silently, so that the
design's clock is neither flattered nor loaded.

Not tested here, and to be said so in the result: the design as a program (you run its stages by hand), any job
but two, any codebase beyond theirs, a second run of a job unless the cap allows it.

What is already known and bears on it:
- `research-tree/build/units/kit-fields/PIECES-COUNT.md`: a count by programs. Trusting outlines fixed first, large
  jobs are hundreds of small independent pieces (largest share about a tenth); on the cautious reading one piece
  holds about two thirds. Stage 1 settles which is nearer on real jobs.
- `research-tree/build/units/formula-paper/C1-LOGS.md`: measured on the old kit: a plain session at 1.5 to 4 s a
  place beyond a start of about three minutes; its turns did not slow as its window filled to about 200 K; three rounds failed, each on one place left without an accepted change; accepted places always fitted.

## 3. The stages (stop rules are part of the test)

**Stage 0. The two jobs, no model calls.** Take them from the first packet,
`research-tree/build/units/formula-paper/c2-packet/` (`JOBS.md`, `PROTOCOL.md`, `LOGGING.md`, and for each job its
`REQUEST.md`, `prepare.sh`, `judge.sh`, `reference.sh`, `given.txt`, `removed.txt`): real past changes of public
codebases already on this PC (`C:/Users/User/Documents/projects/kit-sandbox-codebases/`), each with its request word
for word and its judge. Choose the two by a rule written down before you look at any cut: two different codebases;
among the jobs the count's per-job rows (`kit-sandbox/runs2/formula/fields/PIECES/rows.json`) give, the smallest
ones a plain session is expected to need 25 to 45 minutes for, so that both arms fit the cap. Write the rule, the
candidates and the choice into the state file. If no job of the packet fits, say so and stop: a new job needs its
request and judge built, which is not in this cap.

**Stage 1. The cut (D249 row 2).** The head, as the design describes it, on each job: the units, which places and
files each holds, and the seams fixed first. Log its time, tries and tokens, the number of units, their sizes, and
how many entries cross units. **Stop rule: a job that does not cut into four or more units is not run further**;
if neither cuts, the test ends there and that is its result. Before stage 2, write the design's own prediction for
each job (its time from the design's program with this job's cut, and what would refute it, from the hypothesis's
"Refuted if" lines) into `PREDICTIONS.md`, record the file's SHA-256 in the state file, and price stages 2 to 4
from what stage 1 showed. If the priced rest would pass the cap, do each unit once and one baseline run a job, and
say so; if even that would pass it, stop and ask the owner with "cap:".

**Stage 2. The plain session (the baseline).** One plain Claude Code session on each job, alone, as shipped: the
same request file, the same model and effort as the unit sessions, judged by the job's `judge.sh`. Time from its
start to its hand-back; its transcript kept.

**Stage 3. The units (D249 row 3).** Each unit as one plain session with tools in its own copy of the codebase at
the job's base, given the job's request, its own piece, and the seams; all units of a job started together, up to
the width the machine carries (compute it from cores, memory and what the checks need, and write the number down;
`harness-kit/ORCHESTRATION.md` section 2). For each unit: its start, its time, whether it finished its piece,
anything it wrote outside its piece, its tokens. Each unit twice only if the cap allows it.

**Stage 4. The join (D249 row 4).** The units' results put together by a program, the whole check run, and one
session mending if it fails. Log what failed at the join and why (a seam not kept, a write outside a piece,
something the seams did not cover), the mender's time and tokens, and the final judge result.

## 4. Like with like, and the clocks

- Same request text, same model and effort, same judge, same machine for both arms. Timed stages (2, 3, 4) run only
  on a quiet machine: before each, list running containers and heavy processes. Another session is running a long
  test count in containers on this PC; if it is running when you are ready for stage 2, send one short message to
  the positions session (the session that started you) and wait for its word: do not time anything beside it.
  Baseline and units of one job run one after the other, not at once.
- Two clocks for the design, both reported: the sum of the spans a program would run back to back (head, the
  slowest unit of the wave, join, whole check, mending), and the elapsed time as you ran it by hand. The speed-up
  is the plain session's time over the first; the second is shown beside it.
- Finished means the job's judge passes. A run that does not pass is reported as not finished, with its time; it
  is not left out.
- How sessions are run unattended here: do it the way this repository already does. Read how the session tree's
  tester runs its trial sessions (`research-tree/build/CTREE-TESTER-STATE.md` and the runner it names) and the
  first packet's `PROTOCOL.md`; use the app's own CLI, which is signed in to the owner's plan. Each session works
  only inside its own copy under `C:/Users/User/Documents/projects/research-runs/kit-units-test-2026-12-11/`.
  Tests and judges run in containers with the network off, with what is already on this PC. If anything is missing
  (an image, a package, a tool), stop and name it with its source and size: an install or a download needs his word.
- Tokens are counted from the transcripts: input, cache writes, cache reads and output, once per message id
  (`C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/tools/sum-session.mjs` shows how; the
  first packet's `tools/c2-tokens.mjs` too).

## 5. The result

`research-tree/build/units/kit-fields/UNITS-TEST.md`, its last line `DONE`: for each job, the cut (units, sizes,
seams), every span with its start and end, tokens by stage, the judge's result, what failed at the join and how it
was mended, the speed-up on both clocks, the prediction beside the result, and the seven measures (throughput,
efficiency, token count, token cost, time, quality, hallucinations) as far as two jobs can show them. Then, plainly:
what this is (two jobs, one run each or two, one machine, the stages run by hand) and what it does not show. Raw
logs and transcripts stay under the research-runs folder above. Then one page for the owner, published privately:
for each job one picture of the two arms on a time line, the cut, the result, with what was not tested said on the
page; little on the first screen. Look at the rendered page once before you report (project memory: "Local page
build and preview", "Readable without removing").

State file `research-tree/build/KIT-UNITS-TEST-STATE.md`, first lines `Session <first 8 characters of your session
id>` and `Cap 90 M tokens`; keep it current after every stage; write files early.

## 6. Limits

- Kind orchestrate, model Opus. Helpers by the tier routes (`.claude/hooks/tier-routes.json`), each with its limit
  line and no helpers of its own; read the usage meter before a wave and between stages; you only coordinate.
  `token limit 90 M (expected about 65 M, basis: a plain session took 9.2 M for 11 minutes and 29.9 M for 102
  minutes in the teammate's test; D249's own sizes for rows 2 to 4)`. The cap holds everything: you, your helpers
  and every measured session. Count after every stage. At the cap: stop, write what is done, ask with "cap:".
- No install, no download, no training. No project name, path, identifier or code goes into a web search or an
  outside request. The teammate's branches and files are read only.
- You share the checkout: touch only your own files; commit nothing; never stash, reset or switch branches.
- Shell calls under 240 s; long runs in the background with a log; no polling loop; close what you start (containers,
  hidden browsers by their profile folder).
- Every number carries how it is known. Two jobs are two jobs: no claim about the design beyond them.
- Design questions are not put to the owner. Where the design does not say how a stage is done by hand, do it the
  plainest way that keeps to its decisions, and write down what you chose and why.
- Your last message is for the owner: the answer first (did the new design finish the jobs, and how much faster or
  slower than the plain session), plain words, a handful of numbers, the page's link, no file paths or record ids.
