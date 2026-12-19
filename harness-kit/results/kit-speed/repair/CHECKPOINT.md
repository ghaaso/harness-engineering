# Kit speed repair: checkpoint at the window line (repair helper of 470516f5, 1 December 2026)

Brief: `research-tree/build/briefs/KIT-SPEED-REPAIR.md`. Stopped at the window hook (248 K past the 233 K line) before any
deliverable file was edited. A successor continues from here; nothing below needs re-reading except what it names.

## Done

- Read in full: the brief; KIT-SPEED.md sections 1 and 7; KIT-SPEED-MEASURE.md section 1; KIT-SPEED-STATE.md; the
  hypothesis; PART-A.md; check-speed.mjs; per-job.mjs; MEASUREMENTS.md; the page; MECHANISMS-NEURAL.md and
  MECHANISMS-DATA.md (the gate's reads: a successor must read both again itself); 07 heartbeat (whole, .sq.txt);
  03 Karger online (whole).
- **The pass criterion is fixed** and written in `research-tree/build/KIT-SPEED-STATE.md`, section "The repair's pass
  criterion". It must be copied unchanged into the hypothesis. Nothing of the repaired model has been run.
- Old checker backed up to the session scratchpad (not needed: the old functions stay inside the new check as "before").

## Facts counted from count 7 (no run, design-independent)

- Of the 203 jobs the old rule splits (line above 1), 171 have s <= W/P (line reachable at 208 s, no redo) and 170 meet
  the criterion's bound s + q(c + 0.52a) <= W/P; 33 cannot reach their line by any schedule at the measured start. By
  size (split / reachable): under 7 min 21/1; 7-20 55/48; 20-40 48/43; 40-98 46/46; 98-240 24/24; over 240 9/9.
- A part's time a = (W - F)/p: median 98 s; geometric spread factor 4.2 across jobs; rank correlation with F 0.16, with
  p 0.24: a session cannot know a at the split from what it holds then. Only 29 % of jobs have a > 208 s.
- Count 5's start over 1,955 writing helpers: median 208, mean 311, p10 37, p25 104, p75 400, p90 661 s
  (`measure/out/count5-start.json` rows, field `t`, `wrote` true).

## The design reached (to be written as D68 to D70; D60's width sentence replaced by D68)

**D68, when to split and how wide (replaces P = min(p, floor(W/S))).** Online, per moment, not once at the split:
start one more helper when the predicted expected finish with it is earlier than without. The prediction: a list
schedule of the unstarted parts on the sessions (the lead free at its part's estimated end, a starting helper at
spawn + s, then its reserved part), plus one check c, plus expected redo of the last landings
(sum over landings sorted latest first of q(1-q)^(k-1)·max(0, L_k + c + 0.52·â - T_det)); the lead alone has no c and
no redo (stock). The part time â: before any part has finished, the time the lead has spent on its current part (a
lower bound when the parts of one list are alike), its remaining taken as 0; after, the mean of finished parts. A new
helper reserves the farthest unstarted part (heartbeat's oldest frame, 07 p6/p8). The lead never waits; a free session
with nothing unstarted takes back a part whose helper is still in its start (first to land kept; the helper stops),
so no part lands later than in the serial run and the start's long tail is cut. Cap 20 sessions at once (count 8).
Needs at the split: F, p, c, s, q, rho (history counts, any person's); not W. Derivation: one more session pays iff the
work left R > n·s (n working); then paid <= W + n·s < 2W, so the token line follows from the time rule while â is a
lower bound. Sources: 03 ski rental (pay a fixed cost only when the evidence equals it; ratio 2 - 1/T); 07 p2, p12
(lazy splitting; irrevocable sequentialization harms span; oracle-guided scheduling fails when sizes cannot be
predicted, which is our case per the facts above); 07 p3 work bound (1 + tau/N). Alternatives ruled out: (a) the old
rule (ignores the start; caps 4-hour jobs at two rounds on P* = 8); (b) the best width chosen once from an estimate of
W (a spreads by 4.2, irrevocable); (c) pure heartbeat with N = s (sessions roughly double every two starts; last 4-hour
helpers about 15 min in). Assumption named: parts of one list alike in time (the whole time model's assumption; their
spread within a job not counted). A p = 2 job never splits under the lower bound (the current part may end any
moment); its line is 1.0 in nearly all cases.

**D69, the overhead at its causes.** Start: field = thread creation cost (07's tau); answer taken whole: amortize
(D68) and let the lead work while the helper starts (07 p8). Anticipatory start before the parts are named: the
assumption that fails is a generic start (a thread's stack is the same for every task); a session's start is mostly
its part's reading: the fork holding the lead's whole context wrote first no sooner (99 against 94 s, MEASUREMENTS
section 6). Only the generic share (app start, the repository's rules) could run during F; not counted; costs a
fresh helper's first window (58 K, count 6) per helper even when the job never splits; no pass rests on it; the count
that decides it: share of a helper's reads before its first write that the lead had also read (held transcripts, no
run). Start tail (p90 661 s): cut by the take-back. Tail and rounds: loop scheduling hands out shrinking blocks
because each hand-out costs; here a hand-out costs a landing and the cost is the session's start, paid once, so one
part per take (D60), longest first (A2), and the number of rounds set by D68 (at 4 hours, 15 parts on 15 sessions in
one round rather than 8 in two). Redo in the last round: weighed in D68's prediction; D67 unchanged. Also note in the
model: the measured start (time to first write) includes the part's own reading, which a also holds, so charging 208 s
on top of a double counts; not counted how much; no pass rests on it (the predictions are pessimistic by it).

**D70, the acceptance per job.** Alternatives: class medians (pass at the median job only); a share threshold (a
preference); every job against its own line with the proven reachability bound (chosen). Refuted if a schedule is
found that reaches a line the bound calls out of reach.

## What remains (in this order)

1. Rewrite `research-tree/build/units/kit-speed/check-speed.mjs`: keep lcg/queueRun/at as "before"; add the event
   simulation of D68 (deterministic pre-pass with decision instants every 2 s while parts remain, no redo, start 208 s,
   recording spawn times; then N stochastic runs replaying those spawn times with redo q on every part of a split run,
   redo released at landing + c, holder first or another session after a start, take-back of parts whose helper is in
   its start, T = last landing + c if a helper landed a part else W, paid = lead F + its work + helpers' starts/work or
   time until stopped + c). Per job (count 7 rows, N = 2,000): before and after gain, paid/W, reachable flag; bins under
   7, 7-20, 20-40, 40-98, 98-240, over 240 min; variants printed with no pass: true a (clairvoyant), start drawn from
   count 5's rows. Write `per-job-repair.json` (keep `per-job.json` as the before record). Criterion lines 1-3 as
   PASS/FAIL; class rows (old and new) and hard-task rows kept; the machine checker and tools/check-hypothesis.mjs kept;
   check that the state file holds "## The repair's pass criterion". Exit 1 if the criterion fails.
2. Revise the hypothesis in place (D68 to D70; D60's width sentence pointing at D68; the per-job result; the criterion
   copied; Consistency; Limits; reading ledger adds 03 and 07 read by the repair helper). Watch the gate's reference
   regex: never write a capital N or D, a space, then digits.
3. Page: same look, picture first: share of jobs reaching their line by size, before and after; no paths.
4. Run check-speed once in the background; read its output; record in the state file; hand back under twelve lines.

Tokens of this helper: not visible to it; the window reached 248 K.

LIMIT
