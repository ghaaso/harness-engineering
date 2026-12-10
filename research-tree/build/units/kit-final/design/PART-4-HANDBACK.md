# Hand-back of part 4 (control, pace, the reserve, enforcement: D144 to D148)

Session P4, 10 December 2026. Files: `PART-4.md` (five decisions in the frame's form, then the stage's takes and
gives, its table of faults and its weakest points), `PART-4-BLOCKS.jsonl` (111 lines), this file. **Nothing was
built, run, simulated or tried.** Two short programs were run on the text itself (section 8).

## 1. The frame's assumptions this part could not keep as worded

1. **L17, "the optional spendings go first, in D144's order" (and D125's "a fixed order").** D144 gives no one list
   for all jobs. The order is computed before the width from each part's formulas (gain in seconds per unit of the
   resource whose rule is active), stands fixed for one generation, and is sorted again at the generation's border
   from the job's own counts. Inside a generation it is a fixed list.
2. **L17, "a late place gets a second start by D147".** Only where the reserve pays for the kind: by D147's law it
   pays at a spread of times of about one or more and gains nothing at a half; there it is switched off.
3. **L15** names a price in tokens and a gain in time for each optional spending. D144 also needs a price in
   check-slot seconds, because a check-slot rule can be the active limit.
4. **L16, "areas in work at once number 1 to 40".** D144's rule 5 opens no area the allowed total cannot feed once
   per T_L: about p T_L / T_r areas (13 at p = 4 and 90 s, 20 at p = 4 and 60 s). Forty are reachable only from a
   width of about eight to twelve.
5. **L20.** No other part's hand-back existed when this was written. D148 gives the rule that assigns a carrier and a
   direction of failure to a rule (section 3), not a table of the other parts' rules. The join applies it.
6. **D133.** D146 assumes the worker is a single request sent by a program inside a session (the frame's Q14 and
   D126, mechanism 5). If D133 chose another form, the port's first duty changes and the rest of D146 stands.
No decision id was taken from the reserve (D170 to D174 are unused).

## 2. Words and symbols added (L2)

selector: the least of the limits' rules, which sets the starts allowed. active limit: the limit whose rule gives
that least. total in flight: requests sent and not yet answered. look buffer, b: answers waiting for a check slot.
declared point: the end of a wave or the border of a generation (L18). host session: the one session that hosts the
kit's code and takes no turns. port: that code; it sends requests, spools answers, reads the plan, carries gates.
spool: the folder where the port writes every answer before telling the controller. T_r, T_c: the time of one
request, of one check. g, G: the multiples of a kind's median at which a second start fires and at which an attempt
is closed as lost. phi: the share of a kind in a wave that must have answered before the lap acts. sigma: the spread
of the logarithm of a kind's times. k_B: the budget's factor on the needed part. SP: a line's set point. rho_o: the
outside draw on a meter, points a minute. a: the age of the plan's reading in hand. T_stop: the time limit of the
longest request in flight. W, S, K: the work of a job's places, its longest chain, the slowest place over the mean.

## 3. What this part hands over

**L17 (to P1, P2, P3).**
- A start is made as soon as its inputs are ready and the selector allows it; the controller waits by event (under a
  second is the aim; measurements 17 and 33).
- Starts allowed = the least of: the budget rule, the three line rules, the count rule, the look rule (b = twice the
  check slots, 8 at four), the hand rule, the ready rule. The name of the active limit is kept at every change.
- Inside the allowed total: remakes and looks by a model first; then fresh places (islands first, then the longest
  first by a count from the map); then second starts; then early starts. Fresh starts may fall to nothing.
- Giving up: as in 1.1; one switch per declared point; areas not yet opened first; a spending whose gain rests on a
  share not yet counted in the job goes before one whose gain is counted; after the last, width. At L3's values, as
  an illustration only: a second variant goes first, an early start next, a second start last.
- Stepped settings (variants, tries, places per request, tier) change by one step, only at a declared point, and rise
  only at a generation's border.
- Areas: opened in the generation's order; an open area with places left gets a start at least once per T_L less
  15 s; no new area while a token rule is the active limit; an area's share never rises because its places pass more.
- The lap: phi = 0.9 (a kind with fewer than ten in the wave uses its table time), g = 3 with a floor, a free slot
  behind remakes and fresh places; one second start per unit per wave; the head, an island of one request and a look
  by a model are armed too; the first to pass is kept and the other is a spare. The time limit is G = 10 medians;
  then the place is fired again with its attempt number raised.
- A place is fired once per generation; attempts carry job, generation, place and attempt number; an answer of an
  older generation, or for an attempt the ledger does not list as open, is a spare or is refused by its tag.
- The budget: k_B times the needed part plus the optional part, k_B = 2 until five jobs have run; reserved against
  the free room of the five-hour window, the weekly window and each model family; a job whose needed part does not
  fit is not started wide. SP = line - bias - rho_o (a + T_stop). At a line the job waits with its state and goes on
  at the reset; the wait costs the open areas' prefixes written again.

**L19 (to P1).** The carrier of "no worker writes the person's files": for a worker of one request, the form of the
request (no tools); for the kit's own programs, the lander's hold (it writes only on the ledger's entry "the whole
check passed" for the hash of the result in hand, with the person's tree still at the base's hash); for a session
in a lane, a copy made by the kit, deny rules outside the copy, and a scan of the person's tree against the base's
hash before anything of the lane is taken. What it does not see: a fault in the kit's own programs (met by the proof
at every job's start); a shell write that escapes a lane's copy is found by the scan and not undone; the scan cannot
tell such a write from the person's own edit and refuses the landing for both (then D131's rule for a stale base).

**L20, the rule of assignment.** A rule about what a worker may do: by construction (direction of failure: none).
A rule about what a proposal holds (the fixed form, names from closed lists, nothing outside its own text, the
template kept): a program's check on the proposal before any look by a model; an answer that fails is not a proposal
(closed). A rule about an act of the kit's programs (landing, sending, opening an area): a hold lifted only by a
ledger entry (closed). A rule about a session with tools: copy, rules and scan; the platform's hooks set to refuse on
failure where the event allows (open at the finishing events, where it cannot be set). A rule about how well a thing
is done, not about what may happen: it stays text in the prefix and is P3's looks' to catch.

**L21 (to P5): the facts these decisions need kept.** Per attempt: its id, kind, area, class (first start, remake,
second start, early start, look), model, effort, output cap, time limit, the times sent and answered, the four
counts, the outcome (answered; a passing failure and its class; refused for the plan's limit; another error; lost at
its time limit; late). Per change: the active limit and every rule's output. Per declared point: the switches per
area and the lists of D144's rule 7 with the values used. Per reading: the plan's reading with its age, the kit's
count over the same span, the trim; the version of the weights. Per job: the plan (needed and optional parts), k_B,
the reservations, the actual; every wait at a line with its length and the prefixes written again; the proofs at the
start; the preconditions; the raised states; the claim on the ledger and every restart; answers taken late from the
spool. Forms between the two programs: the order, the answer in the spool, the reading; and the status file.

**Asked of others.** P1: the declared points include each wave's end; the generation's order of areas; a count per
place that stands for its time. P2: P per area; whether keeping a prefix warm across the whole check is optional
spending; D137 to take the signal "a family's rule is the active limit". P3: for each optional spending a price in
tokens, a price in slot-seconds and a gain in seconds; which looks take a slot, and T_c.

## 4. Blocks of other parts' files (for the join)

Used: S4b-8 (D144); S4a-7, S4b-38, S4b-2, S2-35 (D145); S2-36, S5b-35, S5a-10, S3a-45, S3b-20, S4b-21, S5b-38, S4b-2
(D146); S2-34, S5a-18, S5a-10 (D147); S4a-18, S4a-28, S4b-22, S6a-9, S3b-55, S5a-43, S4a-16, S6b-29, S4a-37 (D148).
Read whole and not used: S3a-43 (its load law reaches D144 through L15); S6b-11 (D143's matter); S7-14 (dealing
places by estimated load with a correction of 0.75: not taken, places are pulled one by one; its end was not read);
S5a-20 and S5a-22 (capacity that can be taken away, a checkpoint inside a unit: D152's matter for the lanes);
S6b-30. One block of this part's files rests on a partial account and is used: S5a-45 (D148; the rule also rests on
S3b-30). S6a-12, also from a partial account, is weighed for P3.

## 5. What this part did not open

- Texts behind laws that are used as accounts: the two queueing texts; Graham's paper and the scheduling course;
  the learned-scheduler paper (shares between jobs); the pilot system's papers; the event-engine papers and code
  (polling against events, the retry ladder, the heartbeat); the task library's two tuning values; the vessel
  slides and the physiology paper (only lines 134 to 147 of the shear paper were opened); the steady-state page;
  the manufacturing notes; the debottlenecking paper; the control-systems and start-up guidance on overrides and
  alarms; the reaction-engineering notes; the agent papers on starting early; the archives' code.
- Platform pages: the mods reference page (limits), the type declarations, the permissions and sandbox pages, the
  pages on scheduled tasks, subagents, workflows, prompt caching, cross-session messaging, the hooks guide.
- Of the record: `research-tree/build/ROUTER.md` (the weights are the frame's); `T/LISTS-b.md`; `T/INDEX.md`; the
  amended transfer record's section 6 except the rows a search found for this part's blocks, and its section 7;
  `TRANSFER.md` sections 0 to 2; v3's decisions other than D110, D115 and D120; `harness-kit-v2/ARCHITECTURE.md`;
  the learning bank; `docs/program/learning/` (no decision here designs or judges a trained model).
- Each place opened was opened at five to sixty lines; three sentences are marked as found by search.

## 6. Measurements this part's sizes wait on (numbers of the amended transfer record, section 5)

1 (can a sent request be stopped: D147, rule 4). 2 (the mods reference page: a hook's time limit, a process call's:
D146's other branch). 4 (the running version against the floors: D148, rule 5). 17 (timed appends of the ledger:
D146, rule 8). 19 (time by stage from a log: where waiting lies; b; the valve). 29 (how the gates end, their cover by
planted actions: D148, rules 3 and 4). 31 (the weights: D145's bias). 33 (single requests at once and in a minute;
bursts: the count rule; D146). 35 (how late the plan's reading is: D145's set point). 36 (T_r, T_c). 37 (the share
of answers that pass the form check: D148, rule 2). 39 (the spread of times per kind and whether a count from the
map catches the slowest: D147's reserve, D146's order). 41 (whether a second attempt's time and outcome follow the
first's). 42 (each guard and how often it goes dead unseen). 44 (the pass share against the number in flight; the
check's throughput against offered load: D144, rules 3 and 6). 58 (widths 1, 2, 4, 8: the width's ceiling W/S).
59 (two parallel areas under a binding window: place 36).

Platform facts with no number yet, each with how to try it (none tried; each needs the owner's word):
(a) how long a host session stands with no turn taken and whether its timers survive idleness and a sleep, in an
interactive, a background and a headless host: a timer that writes a line to a file each minute, left for an hour and
across one sleep; no model request. (b) whether a program's own requests count toward a run's caps on turns and
money: two short headless runs with a cap and a few small requests. (c) the usage call's unit, age and allowed rate:
read the type declarations, then call it once a minute for an hour beside the plan's page. (d) whether deny rules and
the sandbox confine a shell copy out of a lane's copy on Windows: one planted copy command in a scratch repository.
(e) whether a program can read a folder's trust: read the permissions page. (f) the time to hash a codebase at the
base and before landing: a program on a repository on disk, no model.

## 7. What would end each decision

Each decision's "Refuted if" paragraph lists it. In one line each: D144, the active limit flips faster than a wave,
or fresh starts stand at nothing on many generations, or f rises with the number in flight. D145, the kit's count
cannot be made to agree with the plan's reading, or the reading cannot be taken by a program. D146, the platform
accepts a program's requests below the selector's rate, or a host cannot stand without turns. D147, the slowest
answers stay within about twice the median, or second starts answer no sooner. D148, a planted shell write reaches
the person's tree unseen, or the proof at the start passes while the same fault mid-job is not refused.

## 8. Checks made on the text

A short program: the five group files hold 111 block ids, each is in `PART-4-BLOCKS.jsonl` exactly once; by state:
used 72, weighed 33, fails 2, waits 4, outside 0. The same program: five decision blocks, seven labels each in order,
no heading inside a block, every path after the reference word exists, none of the form check's two traps present.
`node tools/check-hypothesis.mjs` on a scratch copy of `PART-4.md` wrapped in the record's three required lines: ok.

DONE P4 decisions=5 blocks=111
