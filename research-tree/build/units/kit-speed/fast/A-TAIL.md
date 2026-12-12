# Kit speed-first round, helper A: stragglers, backup copies and the start's tail (1 December 2026)

Helper A of designer session 470516f5 (kind analyse, Opus), on `research-tree/build/briefs/KIT-SPEED-FAST-A.md` and
`-COMMON.md`. The owner's words in COMMON section 1 outrank this file; the pass criterion (`KIT-SPEED-STATE.md`, "The
speed-first pass criterion") is not changed here. Written at the window line (checkpoint 156 K, about 240 K used): the
decisions are complete; count 11 is specified, not run (section 5). Nothing committed, nothing else edited.

## 0. The answer first

- **No backup copies of a piece in the pass design.** Under the criterion's rule for an uncounted term, two copies of one
  piece take the same time (no two copies ever ran in held jobs), so a copy never lands first and only takes a seat.
  Copies stay as a variant printed beside, on idle seats only, carrying no pass.
- **The start's tail: late binding replaces D69's take-back.** A piece is bound to a session only when that session is
  ready (first ready, first served; redo first). The slowest start is then the one left without work, which is what the
  take-back tries to pick; but check-speed's take-back picks the helper with the latest *true* ready time, which no
  session can see (the criterion: nothing a session cannot see is used). Late binding needs nothing seen.
- **D68's prediction reads a starting session's ready time from the start's measured residual**, not from its true draw
  and not as spawn + 208 s: a start that has run t seconds has a mean remaining m(t) that grows with t (293 s at 104 s,
  311 at 208, 347 at 400, 437 at 661; count 5, computed here). A long start therefore raises the predicted finish and the
  online rule starts one more session. This is LATE's "farthest finish first" with the measured residual in place of a
  progress score our sessions do not have, and Mantri's "duplicate on spare slots when the gain exceeds the start".
- **Copies do not shorten the redo path**; count 2's own categories bound even the favourable value: of the 9.6 %
  strict redo, only 0.4 points (not completed 0.3 %, the same task given again 0.1 %) are the session's own failure; the
  rest is later work by other threads on the piece's files, which a copy shares. No count 11 for redo.
- **Landing of copies or late duplicates**: each session works in its own tree; the first landing of a piece id that
  passes its check commits at the one commit point; any later landing of that id is discarded unread and its session
  stopped (MapReduce's atomic commit and "ignores the message").

## 1. What the four papers give (read in full; mechanisms only, with what each cannot do)

- **MapReduce (Dean, Ghemawat 2004), section 3.6, 3.3, 4.9, 7.** Backup tasks: "When a MapReduce operation is close to
  completion, the master schedules backup executions of the remaining in-progress tasks"; a task counts done when either
  copy completes. Safety: each in-progress task writes private temporary files; a completion message for an already
  completed task is ignored; reduce output by atomic rename, so the final state holds one execution's output; with
  non-deterministic operators each output equals some sequential execution, two outputs possibly different ones.
  Counters drop duplicate executions. Eager scheduling's flaw (its section 7): a task that fails repeatedly stalls the job.
  Cannot: say which task is slow or why; it copies all remaining ones and relies on cheap idle machines.
- **LATE (Zaharia et al. 2008), sections 2.2, 4, 5.4, 6.** Copy the running task with the longest estimated time left,
  (1 - progress)/rate; at most one copy per task ("more than one ... wastes resources needlessly"); a cap on copies at
  once (10 % of slots in use, 20 % best in its sensitivity run); a task only after 1 minute; copies only on fast nodes.
  Lesson 1: decide early. Its named assumptions that fail: launching a copy costs nothing (3), tasks of one kind need
  alike work (6, not addressed). Cannot: work without a progress score that orders finish times; it says the estimate
  backfires when a task slows down late.
- **Mantri (Ananthanarayanan et al. 2010), sections 2-5.** Act by cause: a task long because it has more work is not
  copied ("Duplicating tasks that run for long because they have a lot of work to do is counter-productive"); a task
  slowed by its place is restarted or copied. Kill and restart if t_rem > E(t_new) + delta, at most 3 times; with tasks
  waiting, duplicate only if P(t_rem > t_new (c+1)/c) > 0.25 (total resource falls); with spare slots, duplicate when
  E(t_new - t_rem) > 3 delta; kill copies slower than the second fastest; never more than 3 copies; schedule the
  largest-input tasks first (within 4/3 - 1/(3s) of optimal); outliers cluster in time. Early action without cost
  awareness (LATE + early) was worse. Cannot: tell cause without a model of work (input bytes) and of the place.
- **Dolly (Ananthanarayanan et al. 2013), sections 2-4, 6.** Clone every task of small jobs from the start, the first
  clone to finish kept; task-level clones straggle with probability 1 - (1 - p^c)^n against (1 - (1 - p)^n)^c for whole
  jobs, which assumes clones straggle independently; the same number of clones for every task ("tasks with fewer clones
  are more likely to lag behind"); a budget (5 %) and admission only if all tasks can be cloned. Its section 6 on
  Google's backup requests: "they cancel the backup copies once one of the copies starts", aimed at scheduling delay,
  not run time. Cannot: help when clones fail together; its cheapness rests on small jobs being a small share of the
  cluster (heavy-tailed job sizes), which has no analogue in one job's 20 seats.
- Library line a1-0348 gives Dolly's gains as "34 % against LATE and 46 % against Mantri"; the paper gives small jobs
  46 % and 37 % against LATE, 44 % and 34 % against Mantri (Facebook, Bing). Noted only; no ruling rests on it.

## 2. The facts used (counted) and the one computed here

- Start (count 5, 1,955 writing helpers): median 208, mean 311, p10 37, p25 104, p75 400, p90 663, p95 901, p99 1,345 s.
- **Computed here from the same rows: the mean remaining start given t seconds already spent, m(t)**: t = 0: 311 s;
  60: 299; 104: 293; 150: 297; 208: 311; 300: 328; 400: 347; 500: 373; 661: 437; 900: 525; 1,200: 1,122 (P(s > t) 0.015).
  The median remaining stays near 180-240 s up to 900 s. So past about 150 s a start that has not ended is expected to
  run longer than a fresh one (decreasing hazard): the longer a session has been starting, the more a second session
  is worth. Below 150 s the opposite holds weakly.
- Redo (count 2, strict 9.6 % of 914 helpers): re-edited later by another thread 8.8 %, a later helper wrote the same
  file 7.5 %, not completed 0.3 %, the same task given again (exact) 0.1 %. Size 0.52 of a piece (count 2b).
- No piece ran twice: a search of the cache for helpers spawned with an identical prompt (first 400 characters,
  length, type, model) found one group of two, neither writing (probe in the session scratchpad, `a-tail/probe.mjs`).
  The fork run (MEASUREMENTS section 6) is the only same-piece data: first writes A 51/132/99 s, B 49/66/47, C 149/94/126
  (past helper, fresh session, fork session); three pieces, different arms: no pass rests on it.

## 3. Decisions

### A1. Backup copies of a piece: none in the pass design; copies on idle seats as a variant

**Field.** Speculative execution in cluster schedulers (MapReduce, LATE, Mantri, Dolly); the assumption that fails for
model sessions: a copy is slow or fast independently of the original. A piece's time is mostly what the piece asks
(reading, edits); two sessions given one brief share that, and nothing held measures how much they share.
**Alternatives.** (a) Dolly: copies of every piece from the start. Strength: no waiting, no estimate. Weakness: halves
the pieces 20 seats can run at once; gains only if copies straggle independently; its budget argument (small jobs are
a small share of a cluster) has no analogue inside one job. (b) MapReduce: copies of all pieces still running near the
end. Strength: no estimate. Weakness: copies everything, slow or not; seats are not cheap at 20. (c) LATE: one copy of
the piece estimated to land last. Strength: one copy, the right one, a cap. Weakness: needs a progress score; our
sessions have none, only elapsed time and whether they have written. (d) Mantri: copy only when the cause is the
session, not the work. Strength: never copies a piece long because it is big. Weakness: needs a cause model; ours is
uncounted. (e) No copies of a piece; the start's tail handled by late binding (A2); copies only on seats nothing else
needs, as a variant.
**Choice.** (e). In the pass run a copy of a piece takes the same time as the original (criterion: an uncounted term at
its least favourable value), so a copy started with the original lands with it and one started later lands later: a
copy never shortens T and can only take a seat. Copies on idle seats never delay anything (tokens are free), so they are
kept as a variant: when no unstarted piece and no released redo waits and fewer than 20 sessions run, an idle ready
session copies the working piece with the latest expected landing (LATE's choice), at most one copy per piece (LATE;
Mantri's three counts the original and a restart), the first landing through the check kept, the other stopped (A4). A
copy yields its seat at once when a redo or piece needs it.
**Why.** Mantri's cause rule is the whole reason: a copy helps only where the slowness belongs to the session. With
alike piece times (the time model) a warm copy of a working piece lands at now + a, after the original's ws + a, so in
the model copies help only against slowness of the session, which is the start (A2) or an uncounted work spread.
**Rests on.** Count 5; count 2; the criterion's rule for uncounted terms; MapReduce 3.6, LATE 4, Mantri 4.1, Dolly 3.
**Refuted if.** A measured run of two concurrent copies of k held pieces shows their times far apart (rank correlation
of copy times near 0 with a spread like count 5's): then copies earn a pass term and (c) with a cap becomes the choice.

### A2. The start's tail: late binding with the residual-based width rule; D69's take-back replaced

**Field.** Thread creation cost and task assignment with unknown durations: a queue served by whichever worker is free
(pull) against a queue per worker; Google's backup requests cancelled "once one of the copies starts" (Dolly section 6)
are its special case for one task. The assumption that fails: a worker's start is generic. A session's start is partly
its piece's reading (D69); the criterion's frame charges each session a drawn start and each piece a, so within the
frame the start belongs to the session.
**Alternatives.** (a) D69's take-back: a free session takes a piece whose helper is still starting; that helper stops.
Strength: no piece waits on a start longer than serially. Weakness: as built it picks the helper with the latest true
ready time, invisible to a session; picked by what is visible, it must guess which start runs longest, and it throws
away a session that is about to be ready. (b) Copies of a starting piece on new sessions (Dolly, Google's backup
requests). Weakness: under the uncounted correlation at its least favourable value the copy's start equals the
original's: no gain. (c) Late binding: a new session reserves nothing; when it is ready (or a warm session is free) it
takes the head of the queue (a released redo first, D67; then the next piece in the order helper B sets). Strength:
the session left without work is always the slowest start, chosen by events, not by an estimate; no session is thrown
away before it is ready; nothing invisible is used. Weakness: a piece's own reading cannot start before binding, so if
the tail of a start is the piece's reading, binding late saves nothing (D69's fork finding).
(d) D68's width rule with a starting session predicted at spawn + 208 s. Weakness: a start already past 208 s is
predicted ready in the past; with the drawn start in the pass run the rule never reacts to a long start.
**Choice.** (c) with D68's online rule, its prediction amended: a starting session is predicted ready at now + m(now -
spawn) (section 2's residual, from count 5's rows); a new session at now + 311 s (m(0), the mean, not the median:
the predicted finish is an expectation). Decisions are taken inside every simulated run (online), not in a pre-pass
replayed with drawn starts, because the rule must react to the start actually drawn. A session ready with nothing to
take stays on its seat for redo until the job's last piece lands, then stops; it is stopped earlier only when its seat
is needed (cap 20).
**Why.** With heavy-tailed starts a pooled queue never leaves a piece behind one long start while another session is
ready; the take-back reaches the same end only by guessing. m(t) rising past 150 s is LATE's "farthest finish first" in
the one variable a session sees, and Mantri's "with spare slots duplicate when the gain exceeds the start": the online
rule starts a session exactly when a long start pushes the predicted finish past what one more start costs.
**Rests on.** Count 5 (rows, residual computed above); D68; the criterion's drawn start per session; Dolly section 6.
Uncounted: how much of a start is the piece's own reading (after binding) rather than the session's (before binding).
Least favourable: all of it; then late binding and D69's take-back both lose their gain (a warm taker also pays the
piece's reading). This bears on both alike, so it changes no choice between them; it is printed beside as a variant.
The count that settles it (D69's own "count first"): the share of a helper's time to first write spent on reads of files
its brief named against everything else (held transcripts, no run).
**Refuted if.** In replays a piece lands later under late binding than under the take-back with the same draws, or that
count finds the start almost all piece reading (then neither mechanism cuts the tail and only more sessions, D68, do).

### A3. Redo and copies: copies do not shorten the redo path

**Alternatives.** (a) The losing copy kept running as a standby for its piece's redo. (b) Redo as D67 (holder first,
released at landing + c), copies irrelevant to it.
**Choice.** (b). A redo in the counted sense is mostly a later edit of the piece's files by another thread (8.8 of 9.6
points) or a later helper writing the same file (7.5): later work of the job, which a copy's output meets the same way.
Only "not completed" (0.3 %) and "the same task again" (0.1 %) are the session's own failure, at most 0.4 / 9.6 = 4 %
of redo. In the pass run copies fail together (criterion), so the gain is zero; even favourably it is at most 4 % of the
expected redo on the path, q (c + 0.52 a) per last landing. No count narrows the unfavourable side (no piece ran twice);
a count splitting re-edits into corrections and later work needs edit texts the cache does not hold and could not
change this choice, so it is not run.
**Refuted if.** A raw-transcript reading finds most re-edits correct the first session's own output (then a standby
copy is worth a variant; the pass stays at together).

### A4. Copies or duplicates landing on the same files: the rule that keeps the result safe

**Field.** Atomic commit of idempotent task outputs (MapReduce 3.3); serialisability by reads (D63).
**Choice.** Every session (copy, late-bound duplicate, take-back) works in its own tree and never in the shared
checkout. A landing carries its piece id. At the one commit point (D66's machine) the first landing of a piece id whose
prefix run passes (D64) commits; a later landing of the same id is discarded unread, never merged, and its session
stopped. A failed first landing does not block the second: the second is checked as any landing. A kept landing later
redone goes to its holder (D67); the discarded copy's work is never published, so nothing read it (cascadeless).
Two copies' outputs may differ; keeping exactly one per piece makes the result equal to a serial run with that output
(MapReduce's weaker semantics for non-deterministic operators). Token and time records count one execution per piece.
**Refuted if.** A replay finds a piece id committed twice or a discarded copy's file in the published tree.

## 4. Simulation spec (for the builder; check-speed.mjs is not edited here)

Terms: the criterion's (start drawn per session from count 5's 1,955 rows; q = 0.096; rho 0.52; c; at most 20 sessions);
m(t) computed from the same rows at run time (mean of s - t over rows with s > t; above the largest row, the last value).
Events, per simulated run (online, no pre-pass):
1. The lead is ready at F and takes the head of the queue. Pieces are p alike pieces of a = (W - F)/p (the time model's).
2. Every 2 s while a piece is unstarted and fewer than 20 sessions are starting or working: start one more session
   while predict(with) < predict(without) - EPS. predict as D68, except a starting session's ready = now + m(now - spawn)
   and the extra session's ready = now + m(0). The lead alone (no helper landed) is stock: T = W.
3. A session becomes ready at spawn + its drawn s. A ready or free session takes, in order: its own released redo; a
   released redo that it finishes before its holder would (D67, warm sessions pay no start); the next unstarted piece.
   Nothing is reserved at spawn. A session with nothing to take waits on its seat; it stops when the last piece has
   landed and no redo is pending, or when its seat is needed.
4. Landing as now: each landing redone with q (size rho a, released at landing + c). T = last landing + c if a helper
   landed, else W. Paid time: every session's start (or time until stopped), work, waiting on a seat, plus c.
Pass run: steps 1 to 4. Printed beside, no pass: (i) before = D68 + D69 under the same drawn starts, with the take-back
choosing the helper with the longest elapsed start (visible) and, separately, as built (true ready time); (ii) the
least favourable split of the start: a piece bound to a session still pays the rest of that session's drawn start after
binding (late binding and take-back gain nothing from it); (iii) copies on idle seats (A1) with each copy's work drawn
independently from a within-job spread, only once count 11 gives that spread; (iv) each method's share: late binding
off (bind at spawn, take-back by elapsed), residual predictor off (spawn + 208 s).
Reported: the criterion's lines; per size, how many sessions were started and how long the last ready session waited.

## 5. Count 11 (specified; not run: this helper reached its window line)

`measure/count11-concurrent.mjs`, output `measure/out/count11-concurrent.json`. From the cache, siblings = writing
helpers of one job whose descriptions match once digits are removed (count 2's `nd`), same agent type and model.
(1) Concurrent siblings (spawned within 60 s of each other): the intraclass correlation of log start (one-way random
effects, k0 for unequal groups), with a 90 % interval by resampling groups. It bounds from above the correlation of the
starts of sessions started together that share no piece (late binding's case, A2): if it is near 0, the criterion's
independent draws hold for them; if not, the pass run draws one shared factor per job at that correlation (a counted
term, then not a variant). It does not bound copies of one piece, which share the piece as well.
(2) Within each sibling group of at least 3: each helper's active time after its first write over the group median; the
p10, p90 and largest-to-median ratio. It counts the spread of alike pieces' work, which the time model takes as zero
(favourable to any split), and supplies variant (iii).

## 6. Not counted, and what each takes in the pass run

Copy correlation for one piece: together (no count possible from held data: no piece ran twice at once). Start split
into the session's share and the piece's reading: the criterion's frame (start per session), with the least favourable
split printed beside. Correlation of concurrent sessions' starts: independent as the criterion draws them, until count
11 (1). Work spread of alike pieces: zero as the time model has it, until count 11 (2). What holds only here: the 20
sessions at once (count 8), the starts of one person's sessions on one machine.
