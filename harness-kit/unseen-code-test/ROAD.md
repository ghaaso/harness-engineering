# Your road: the anchor, then stages 2 to 4 on your own code

This is the plan's stages 2 to 4 turned to your side, with the anchor in front. Each step says what you do, what
it gives, when you stop, what it costs in tokens on your account, and whether it has ever run on the owner's PC.
Marks: [m] measured, [c] counted or computed by a program, [assumed]. "Here" means the owner's Windows PC.

The point of the whole road: on one machine (yours), how fast a plain Claude Code session is on well-known code
beside code the models have not seen; and whether, on code the models have not seen, a job splits and is slow
enough for the design to pay. Nothing on this road builds the pipeline: stage 4 runs its route by hand.

## The unit everything is measured in

- **Counted places**: the parts of a definition a change touches outside tests, counted by `tools/count/` between
  the job's base and end commits. A plan's own count of places is a count of definitions; counted places are about
  2.7 times as many (2.0 to 3.6, three jobs) [c]. Never mix the two.
- **The pace b** of a plain session on a job: b = (T - 150) / n seconds a counted place, T the run's wall time from
  the request to its last answer less any wait for you, n the counted places. Beside it b1 = (T - first edit) / n.
  `tools/run/numbers.mjs` computes both from the run's own record and transcript.
- **The comparison like with like**: R = b(your job) / b(the anchor), both on your machine, the same model id, the
  same runner and settings, the same protocol (`PROTOCOL.md`). Here b(the anchor) = 1.34 s [m]. Between your machine
  and this PC only R is compared, never b alone: R takes the machine, the account and the day's provider speed out.

## Step 0. The anchor (well-known code, once)

- **What**: one plain session on the Hono job in `anchor/hono-w1-3/` (Hono from its 94th commit to version 1.x, 646
  counted places), by `PROTOCOL.md`.
- **Gives**: b(anchor) on your machine, and with it the factor between your machine and this PC.
- **Has run here**: yes, once [m]: 1,012 s, judge FINISHED, b = 1.34 s, 8.60 M tokens, 85 turns, 488 s to the first
  edit (Opus 5.5 at the default effort, 11 December 2026). The same session wrote whole files within about 8 minutes:
  this is a pace of recall, which is why it is the anchor and not a test job.
- **Why this job and one run**: of the three well-known jobs timed here it is the one that finished at the least
  cost. Black is not usable (its session declined to reproduce well-known code: a safety stop). Vue core finished
  too, at 18.54 M tokens and with a 1,256 s suite. One run is enough: the anchor carries the machine across, and the
  largest gap seen between two plain runs of one job is 1.83 times [m, kit v3's logs].
- **Stop or go 0**: if the judge prints FINISHED, go on. If not, first check the image: `reference.mjs` on the
  anchor must give the same known-failing list as `anchor/hono-w1-3/known-failing.txt` (six JWT tests). Fix the image
  if it does not, and run the anchor once more. If it still does not finish, go on, record the anchor as unfinished
  (its b is then a lower bound) and mark every R as resting on it.
- **Price**: about 8.6 M tokens [m here]; set your cap at about 15 M.

## Step 1 (stage 2). Your test jobs

- **What**: four to six jobs in your own repositories, chosen by how they are built, never by how long they look.
  At least two that can pay (many counted places, most of them standing alone), one that should not (one tied piece,
  or a single change a plain session does fast), from at least two repositories if you can. Each job is a stretch
  of merged changes: base commit, end commit, the request in the authors' own words (the merged changes' texts in
  order, word for word), the judge, the image, the list of tests that fail anyway, its counted places. How to make
  one: `jobs/TEMPLATE/README.md`.
- **Languages**: the counting programs read TypeScript and JavaScript, and Python, one language a run; Go, Rust,
  Java and every other language are not read (`tools/count/README.md`, with the three packages the count needs, which
  you provide). For a job in another language the counted places need a parser of yours that gives the same unit
  (parts of a definition outside tests); how is yours to settle, and say in the job's file how it was counted.
- **The judge must be proved by a run**: the end state's tests that fail on the base and pass at the end, run both
  ways in the image with the network off (`tools/run/reference.mjs` and one base run). A job without a proved judge
  is not a job.
- **Choosing by structure**: count first (`tools/count/`), then read the pass line for its counted places
  (`tools/formula/passline.mjs`, share 0.03, your suite's seconds). A paying candidate needs a pass line a plain
  session on unseen code can plausibly be slower than: about 600 counted places or more puts the line near 2.8 s a
  place or lower (300 s check) [c]. The pass line falls as places rise: 1.9 s at 1,000 and 0.9 s at 3,000 [c].
- **Has run here**: running now on the owner's own code (five jobs chosen, judges being proved); no result yet.
  The method's files here are the stage-2 prompt and its state; nothing of his jobs can be shown to you.
- **Stop or go 2**: fewer than three jobs with a proved judge: stop the road here and push what you found (which
  repositories had tests that could judge a change, which did not). A further source is yours to choose (changes in
  public repositories created after the models' training ends, or judges written for your jobs); price it before
  you start it.
- **Price**: machine time for the judges; no model is needed. If you have a session help you build the jobs, the
  owner's stage 2 set 25 M for five jobs (expected 20 M) [assumed from the preparation of three jobs on 11 December,
  about 10 M].

## Step 2 (stage 3a). The plain pace on each job

- **What**: one plain session a job, by `PROTOCOL.md`, one at a time, machine quiet; the cheap way to rule a job out.
  A second run only where the first does not decide.
- **Gives**: b and b1 for each job; R against your anchor.
- **Decides each job** (stop or go 3a): read the job's pass line at its counted places, its whole check's seconds
  and a share of 0.03 through one hand (the most favourable share real plans showed here, 0.5 to 1.5 % [m], so no job
  is ruled out wrongly before its split is measured). The job is **out** if 1.83 times b is still below that line.
  It **passes** if b is at or above the line. In between, run it once more and take the mean.
- **Run limit**: 150 s + 35 s a counted place (the first packet's limit); an unfinished run is recorded as such and
  its b is a lower bound.
- **Has run here**: on well-known code only [m]: Hono 1.34 s, Vue core 2.23 s a counted place, both out by this rule.
  Never on code the models have not seen.
- **Price**: about 0.60 M tokens a minute of plain session (0.51 to 0.71) [m, two runs here]. At 2 to 20 s a place on
  600 counted places a run takes about 22 to 202 minutes, so 13 to 121 M tokens. (2 s: above the recall paces; 20 s:
  about the middle of the owner's own long tasks read from his logs, 21 s, an upper bound [c].)

## Step 3 (stage 3b). The split on jobs whose pace passes

- **What**: three independent plans a job by the head's prompt (`tools/split/`), each in its own prepared folder,
  one at a time; then `tools/formula/count-plan.mjs` on each plan (the lower figure: the heaviest chain's share by the
  plan's own ties; groups at 45 and 149 places) and `count-authors.mjs` against the authors' change (the upper
  figure, with the authors' links the plan holds apart).
- **Gives**: the job's share through one hand at the lower and the upper figure, the middle of three plans.
- **Has run here**: on well-known code only [m]: nine plans on three jobs; lower figure 0.5 to 1.5 %, upper 28 to 43 %
  by places; 23 to 53 % of the new names in a plan were recalled from the finished code.
- **Price**: 0.84 to 2.91 M tokens a plan [m], so 2.5 to 8.7 M a job.

## Step 4. The seal

- **What**: for each job that passed step 2 and has its split, the formula's figure: `tools/formula/passline.mjs
  --places n --share <middle lower figure> --check <seconds> --pace <b>` and again at the middle upper figure.
  Write both into `numbers.md` of the job and commit and push them **before** step 5 starts. The commit is the seal.
- **Has run here**: figures sealed for three well-known jobs (each 1.00: the gate keeps the plain session).
- **Stop or go 3**: at least two jobs pay by their sealed figures (the gate leaves the plain session and the median
  speed-up is at least 1.5). Otherwise stop: the result is that on your code the design does not pay at the measured
  paces and splits. Push it; that is a result.
- **Price**: none (a program, under a second a call).

## Step 5 (stage 4). The route by hand

- **What**: on one job that pays and one that should not, two runs a side: two plain sessions, and two runs of the
  route the gate takes on large jobs, by hand: a head plans units (groups of at least 45 counted places, by
  `count-plan.mjs`); the units run as plain sessions side by side, each in its own copy, given its group, its
  borders and the plan's shared entries; each unit is landed on one accepted copy when it ends, with the tests that
  reach it; then one whole check (the job's judge); a mending session only if that fails. The clock is the sum of
  the spans a program would run back to back (head, units' slowest, last landing, whole check, mending), not your own
  waits between stages. A second paying job only if the first holds. The unit's prompt and the landing:
  `tools/route/README.md`.
- **Stop or go 4**: on the paying job the measured speed-up is at least 1.5, the judge passes on both sides, and the
  sealed figure lies within the spread of its two runs; the other job comes out as predicted. Speed missing: the
  design is wrong at a stage the runs name, and the road stops. Speed there but the figure off: the formula is
  wrong, and that is the result to push.
- **Has run here**: once, by hand, on one small well-known job (Hono, seven adapters to packages): plain session
  268 s, the route 721 s by the program's clock, both passing: 2.7 times slower; the program's gate would have kept
  that job as one plain session [m].
- **Price**: about 4.4 times the job's plain-run tokens (two plain runs, and two route runs at about 1.2 times a plain
  run [c, the formula's count]), plus whatever you spend coordinating. Here the coordinator of the one run by hand
  was given 30 M.

## Your caps

You set them; your account's allowance is not known here. On the owner's account one week moved about 1 billion
counted tokens or more at equal weight [m, one week]; for four jobs with plain runs of about 40 M the whole road to
stop or go 4 is about 0.4 to 0.6 billion tokens [c from the prices above]. Read your usage before each step; stop
at your cap and push what you have.

## What only you can settle

The isolation of the sessions (a container, a virtual machine or a separate user account), the hours at which runs
go, your repositories and jobs, your languages' images, the order of your set-up, the name of your branch, and
anything these pages do not list.

## Added after the seal (12 December 2026): prices, helpers, and step 2's first run here

- **The prices of steps 0, 2 and 5 can be about twice as high.** A plain session that starts helpers of its own
  spent 1.43 M tokens a minute here (30.7 M for a run of 21.5 minutes) [m, one run], against the 0.60 M a minute the
  prices above use. Set your caps for about 1.5 M a minute.
- **Helpers**: leave them as Claude Code ships them, the same in the anchor and in your jobs, and write in each run
  sheet how many helper sessions the timed session started (its transcript shows the calls). A run with helpers
  and one without are not compared with each other.
- **Step 2 has now run here once on code the models have not seen**: 1.50 s a counted place on a job of 758 places,
  finished, the judge passing (`FINDINGS.md`, its added section). The anchor's 1.34 s was measured on 11 December in a
  run whose tokens a minute were half as high.

DONE
