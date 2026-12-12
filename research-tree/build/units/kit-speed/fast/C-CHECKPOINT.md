# Helper C checkpoint (kit speed-first round, 1 December 2026; designer session 470516f5)

Written at the window line (the ceiling hook reported the hard line reached). Brief `research-tree/build/briefs/KIT-SPEED-FAST-C.md`.

## Done
- Read in full: both briefs, A-TAIL.md, B-PATH.md, the criterion, MEASUREMENTS counts 11 and 12, check-speed.mjs (old),
  hypothesis lines 1-152 and 292-471, MECHANISMS-NEURAL.md and MECHANISMS-DATA.md (the hypothesis gate needs them read
  in full by the session that writes it: a successor must read both itself before editing the hypothesis).
- `research-tree/build/units/kit-speed/check-speed.mjs` rewritten for the speed-first design. Smoke run passed
  (`KIT_SPEED_SMOKE=1`, 15 jobs, 3.6 s): no crash, no stall. The full run has NOT been run.
- Decisions built (its header comments say the same; write them as D71 to D76 in the hypothesis, D77 the acceptance):
  - D71 naming gate (C's, from B's own principle): B's eager naming at F with the counted g = 1.0 s a piece makes every job
    that never commits end at W + (p - 1) g, which criterion 1 forbids. So the lead names only once its a-hat (lower bound,
    then mean of finished) reaches A*(U): the smallest part time at which naming now beats stock's U a by two standard
    errors over 400 replays of the design itself (thr() in the script; ski rental; B1's "irrevocable only after evidence").
    "Naming at F, as B wrote it" is printed as a method-off row.
  - D72 eager start + late binding: at naming one helper per named piece (min(U, 19)); no piece bound until a session is
    ready (A2 over B's reservation: A's ground is counted, the take-back by true ready time is invisible); helpers take the
    far end, the lead front to back. A2's residual rule (m(t) from count 5) starts top-up sessions after the commit only
    (before it a spawn would cost g on the fallback path); each costs the lead g.
  - D73 B1's commit gate as specified (T_up with sessions past their start, lane wait, c_run, R_up at 2 c_run over 1 - q;
    monotonicity while a-hat is the lower bound); never committed: T = the lead's own finish.
  - D74 B3's lane (K = 4, Zuul prefix runs of c_run, count 12c; redo at run end + c_run if the run covered more than one).
    C's addition: one lane slot reserved for the lead until commit, so B's in-piece test stretch never lengthens the
    fallback path (B's own spec set T = W there, ignoring the stretch).
  - D75 idle order (B4) with A1: no copies in the pass run (copies of one piece take the same time and redo together, the
    criterion's least favourable value: a copy never lands first); A4's first-landing rule.
  - Starts: count 5's marginal with one shared factor per job at count 11's ICC 0.935 (Gaussian copula), the same draws
    for every design (common random numbers); "before" = D68 + D69 as built under those draws (take-back by true ready);
    take-back by elapsed start printed beside.
  - Pieces alike in the pass run (the criterion fixes a = (W - F)/p); count 11's work spread (lognormal fit, sigma 0.148)
    only beside, with and without copies (A iii).
- Smoke figures (15 jobs, 60 replays; not results): nothing slower than stock in the pass design; "naming at F" made 2 of
  15 slower and eager-off 6 of 15; the start-all-reading variant made 7 slower.

## Remains (in order)
1. Run once in the background: `node research-tree/build/units/kit-speed/check-speed.mjs > research-tree/build/units/kit-speed/check-output-fast.txt 2>&1`
   (writes per-job-fast.json; the thresholds memo is in it). Expect several minutes; it prints progress every 25 jobs.
   The form checks at its end need step 2 done first, or rerun with `KIT_SPEED_REUSE=1` after step 2 (seconds).
2. Hypothesis (`docs/program/hypotheses/KIT-SPEED-HYPOTHESIS-2026-12-01.md`): read both learning files in full first
   (gate). Add "## The speed-first pass criterion (...)" copied from the state file (the script's form check needs that
   heading in both files); D71 to D77 in the gate's form (labels Depends on, Alternatives, Ruled out, Choice, Why, Rests
   on, Refuted if) placed before "## Consistency across the decisions"; in D68 mark the token line set aside for this
   round (the owner's words); a result section; ledger rows (A: MapReduce, LATE, Mantri, Dolly in full; B: 07, 09,
   Ekstazi in full; C: the learning files in full); Limits (20 sessions and K = 4 hold here only; ICC is an upper bound;
   the threshold table assumes no in-piece stretch; spread fitted to two quantiles). Never write capital N or D, a
   space, then digits.
3. Append the result to `research-tree/build/KIT-SPEED-STATE.md`.
4. Page `docs/program/hypotheses/kit-speed-page.html`: speed-up over stock by job length, before and after, and what
   each method buys (the method-off rows); plain words, no paths.
5. Hand back under twelve lines to the designer.

## Successor of helper C (1 December 2026, 18:05 local)
- Step 2 done: both learning files read in full by the successor; the hypothesis now has the status note, "## The
  speed-first pass criterion (...)" copied unchanged from the state file (after the repair's criterion), a speed-first
  paragraph in the time model, the graph of decisions extended, D68's token line marked set aside, D71 to D77 before
  "## Consistency across the decisions", a consistency bullet, three ledger rows and a Limits bullet.
  `node tools/check-hypothesis.mjs` on it: ok.
- Not done: the result section and the state-file append. At the one look (18:05) the full run was at 350 of 558 jobs
  (340 s) and per-job-fast.json did not exist yet. When it does and check-output-fast.txt ends with the criterion lines:
  `KIT_SPEED_REUSE=1 node research-tree/build/units/kit-speed/check-speed.mjs > research-tree/build/units/kit-speed/check-output-fast.txt 2>&1`,
  then a section "## Every held job against the speed-first criterion (the round's result, D77)" placed after "## Every
  held job, against its own line (the repair's result, D70)", a short paragraph at the top of "## 0. The answer first",
  and the result appended to `research-tree/build/KIT-SPEED-STATE.md`. Step 4 (the page) is unchanged.
