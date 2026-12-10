# mb-CALIB: temperature map, cost rule, conformal shift (notes, written as the work went)

Row: `research-tree/build/model-plan/mb-CALIB.json` (plan rows C27, C28, C29; spec blocks M4, M8, M9, M12). Copy:
`C:/model-build/units/mb-CALIB`, branch `mb/u/mb-CALIB`, cut from `mb/land` at 8563b843. Build folder (scratch, the
unit gate's U3 allows it): `C:/model-build/target-mb-CALIB/`. Never write the copy's root NOTES.md or BUILD-LOG.txt.

## Read before code (2 Dec 2026, first builder)

- OVERRIDES.md; the four skills of build-invariant (verification-before-completion, writing-good-tests,
  diagnosing-bugs, property-based-testing with its four references), as reference text.
- MODEL-BUILD-UNIT.md; the row; LANDING-NOTES.md; the owner's words (MODEL-BUILD-STATE.md section 1 and his word of
  10:15 UTC; DATA-CONTRACT-STATE.md).
- Spec: "Names used here", answer in short, shortfalls, M4, M8, M9, M12, consistency, unit-list changes, "What stays
  to be measured". INVENTORY part A rows C27, C28, C29, C49 and part B point 12; PD 20-50, 310-345, 425-450, 515-535;
  CP 225-240, 350-365; DC 90-110, 210-260.
- Learning: `docs/program/learning/MECHANISMS-CALIBRATION.md`, in full (its section 9 is the check list below).
- Landed code read: `filefind/eval/table730.py`, `design.py`, `lock.py` (mb-EVAL); `filefind/labels/weights.py`
  (mb-LABEL: `stratum_group_shares`, `repo_measure_weight`, `measure_weights`, `NotStated` style); contract
  `schema.py` (KINDS change/issue/error, GROUPS, TIERS); mb-EVAL notes "Handed back" (point 9: whether a pointer counts
  as sent is open; its table's `miss` counts only action "none").
- Image d2-embed-gpu:4 has numpy 2.4.6, scipy 1.17.1, hypothesis 6.170.27, pytest 9.2.0; no MAPIE (M12 point 7).

## Checkpoint (first builder stopped at its window line, 2 Dec 2026)

Built so far: `filefind/calib/costs.py` only (CostRule, thresholds, decide, expected costs; not yet run). Nothing
else is written, no test run, nothing committed before this checkpoint's commit. The design below is complete; the
next builder writes the remaining files from it.

### The design (files under `filefind/calib/`)

- `costs.py` (written): `CostRule(C=, actions=2|3, turn_cost=None|>=0)` kw-only, all required. `cut_logits(t, s)` ->
  (send, body) logits: two actions both log(t/C); three actions send = min(logit t/(t+C), logit s/(C - turn_cost)
  [+inf if C <= turn_cost]), body = max(logit t/(t+C), logit (t-s)/(t+turn_cost) [-inf if t <= s]); s >= 1 required.
  `thresholds(u, t, s, rule)` -> (lam_send, lam_body) = cut - u; `decide(u,t,s,lam,rule)`: BODY if lam >= lam_body,
  POINTER if lam >= lam_send, else NONE (codes 0/1/2, names none/pointer/body as mb-EVAL's table). Ties go to the
  action that sends more. `expected_cost_taken` at the calibrated p (not the shifted one). C_CARD 1900, C_MEAN 10200.
- `data.py`: `QuestionRead` (question_id, repo_id, cluster_id, kind, tier, n_in_unit, never_held, span_ids, logits
  final, logits_pass1 (None per span not read in pass 1; whole field None for the graph family, M4), tokens t,
  pointer_tokens s, needed). `CalibSet` columnar (per question arrays; per span: question index, z, z1 with NaN, t, s,
  y, optional span ids) with `from_questions(half, family, questions, assignment)` and an array constructor for the
  simulations. It checks every question's cluster is in the stored split with this half (halves disjoint, calib only).
  family "pipeline" needs pass-1 logits, "graph" forbids them.
- `tempmap.py`: `fit_pair(z, y, w)`: weighted log-loss of sigmoid(a z + c), T = 1/a, b = -c/a, scipy
  `minimize(method="trust-exact")` with analytic gradient and Hessian, objective divided by sum w, start a=0,
  c=logit(weighted mean y). Raises CalibError: all one label; separable (max z of not-needed <= min z of needed);
  reversed; fitted a <= 0; not converged. `fit_map(cs_A, stage="final"|"pass1", span_weight=array, min_questions=int)`:
  per kind its own pair if the kind has >= min_questions questions with a span read, else the pooled pair (fitted on
  all spans of half A); refuses half B; "pass1" refuses the graph family. `TempMap` with pairs for all three kinds,
  `source` own/pooled, `u(z, kind)`, `p`, to/from JSON.
- `split.py`: `split_halves(repos, seed=, odd_to=)`: calib clusters only, within each stratum ordered by
  sha256(seed + "\x1f" + cluster_id), first n//2 (+1 if odd and odd_to "A") to A, rest B. `write_split` exclusive
  create (split once) with sha256; `read_split`.
- `shift.py`: `Units(kind="repository"|"question", weight={unit: w}, within={question: a} | None)`; repository units
  are half B's clusters (M12 point 4 "summed over half B's clusters"). Per needed span read, lam_send by `thresholds`
  (sent rule required: "body" or "body_or_pointer"); first sent grid index g_j = searchsorted(grid, lam_send, "left").
  Unit loss L_u(g) = sum over its questions a_q * share_q(g) / sum a_q; questions with no needed span read are out of
  the loss (0/0), counted. Weighted sum S(g) by bincount of g_j with masses w_u a_q/A_u/n_q, reverse cumsum.
  Bound(g) = (S(g) + w' * 1)/(sum w + w'); lambda = smallest grid value with Bound <= alpha, else the grid's top with
  `none_qualified`. Grid required: grid[0] == 0, strictly increasing, +inf allowed last; `breakpoint_grid` (0, needed
  spans' positive lam_send, +inf) gives the exact infimum over lambda >= 0. `level(cs_A, ...)`: alpha = sum w L(0) /
  sum w on half A (the cost rule alone, fixed before half B). Result `Shift`: alpha, lam, index, at_top,
  none_qualified, bound, floor = w'/(sum w + w'), n_units, n_eff = (sum w)^2/sum w^2, per-unit loss at the grid top and
  whether all <= alpha (CAL 4.1), reports at 0 and at lam: miss, miss per kind, never-held share (separate, M12 point
  4), spans sent, body and pointer tokens, expected tokens (CAL point 10). Assert S non-increasing (CAL point 1).
- `units.py`: M9 helpers for the unambiguous case only: `m9_question_weights` via mb-LABEL's `measure_weights` with
  draw probability 1; `m9_cluster_weights`: 1/(p_incl x calib share) via `repo_measure_weight`, raising NotStated when
  a cluster's questions give more than one weight (host tiers with p_depth, or repositories that differ).
- `run.py`: `calibrate(half_a, half_b, map_weight=, min_questions=, rules=[CostRule...], sent=, units=[Units...],
  grid=array|"breakpoints", w_test={kind: float|"largest"})` -> `Calibration` (final map, pass-1 map for the
  pipeline, one Shift per rule x unit, `text()`), and `decide_question(tmap, kind, logits, t, s, rule, lam)` -> names.
- `simulate.py`: identity map worlds; repositories with an effect N(0, sd^2) on every span's logit; analytic true
  risk R(lam) = mean over t of Phi((cut(t) - lam - mu_needed)/sqrt(1 + sd^2)); replicate loops for the tests.

### The tests (`tests/calib/`, the row's seven, plus `test_halves.py` for the split and `calibrate`)

- recover: per kind (change T 2 b 1; issue T 0.5 b -0.5; error T 1.25 b 2), about 20,000 spans each, within 4
  standard errors from the Fisher information computed in the test; few questions -> pooled; weight 2 equals a
  duplicated row (Hypothesis); half B refused; not identifiable cases raise; p by hand (z 3, b 1, T 2 -> 0.7310585786).
- window: repository units, n = 30, alpha 0.1, R(0) about 0.35, breakpoint grid, about 2,000 replicates, analytic
  risk; mean inside [alpha - 2/(n+1), alpha]; set sizes and tokens printed through `capsys.disabled()`.
- repository effects: m about 12 clusters, 25 questions each, strong effects: question units' mean risk above alpha,
  repository units' at or below; plus a two-stratum weighted draw where 1/pi weights with w' hold and equal weights do
  not.
- cheapest action: property test against costs computed in the test; CAL 8.2's case (t 3000, C 1900, s 30, r = t, p
  0.7 -> pointer 2130 < body 3000 < nothing 3430).
- nested: property test over random spans and grids, both action counts and both sent readings; the loss curve equals
  a brute-force count of `decide` at every grid value.
- lambda moves with alpha: strictly smaller lambda at alpha 0.05, 0.1, 0.2 on simulated half B; non-increasing as a
  property; minimality (bound above alpha one grid step below).
- cost rule hand cases: t 3000, C 1900 cut 0.6122 (p 0.61 none, 0.62 body); C 10200 cut 0.2273; t 1 C 1 p 0.5 body
  (tie); small span t 60 s 30 r 60: body above p 0.5, pointer from 30/1900; turn cost 500 at p 0.7 pointer 2480, at
  0.9 body; shift: z 0.4 b 0.2 T 0.5, ln(3000/1900) = 0.456758 -> none at lambda 0.05, body at 0.06.
- Then one broken copy per invariant in the build folder (no B/(n+1) term; PD's direction; one T for all kinds; a
  sequential rule; a lambda-dependent cut; w' dropped), each shown failing once, the real copy passing; the row's
  seven commands as printed; commit; ready marker `C:/model-build/units/_ready/mb-CALIB`.

## Handed back (so far; each with its facts, none decided here)

1. The map's weights: "fitted by log-loss on half A with M9's weights" does not say which of M9's two sets (the
   measure's or the training weights, which are per kind and equalise repositories) nor how a question's weight goes
   to its spans (each span the question's weight, or shared). Built: a per-span weight array, required.
2. "Too few questions" for a kind: no number is stated. Built: `min_questions` required.
3. The split of calib into halves: the seed and where the odd cluster of a stratum goes are not stated. Required.
4. A cluster's weight w: M9 gives a repository weight per tier (p_depth for host tiers); M12 point 4 needs one weight
   per cluster; also whether the share is calib's or half B's (they differ in a stratum with an odd count). Built:
   unit weights required; the M9 helper raises NotStated where more than one value results.
5. "The mean over its questions": plain or with M9's question weight 1/n_in_unit. Built: within-unit weights required.
6. w' for a repository of another group (its own group's share, or the weight it would have in half B), and one
   lambda per configuration in mb-EVAL's table while w' varies by repository. Built: w' required, "largest" = half B's.
7. Whether a pointer counts as sent for the miss share (mb-EVAL point 9). Built: `sent` required.
8. The grid of lambda (range, resolution). Built: required; the exact breakpoint grid offered.
9. Ties in the table (built: toward the action that sends more, following the spec's ">=").
10. Which cut and which C fix the pass-1 anchors; the final logits then depend on that C. Not this unit's; noted.

### Checkpoint evidence (first builder, 2 Dec 2026)

`costs.py` imported and run once in d2-embed-gpu:4 with the network off (a plain `python -c`, not a test), as printed:
```
['pointer', 'none', 'pointer']      # C 1900, 3 actions, r = t, t 3000, s 30, p 0.7 / 0.005 / 0.02 (CAL 8.2)
['none', 'body']                    # 2 actions, t 3000, C 1900, p 0.61 / 0.62 (cut 0.6122)
['none'] ['body']                   # u 0.4, ln(3000/1900) = 0.4568: lambda 0.05 / 0.06
['body', 'pointer', 'none']         # t 60, s 30, r 60, p 0.9 / 0.4 / 0.01
```
Committed: 36a8d7ab (costs.py and these notes) on `mb/u/mb-CALIB`. Not marked ready. Next: `data.py`, `tempmap.py`,
`split.py`, `shift.py`, `units.py`, `run.py`, `simulate.py`, the tests, the broken copies, the row's seven commands
through the lane, the notes' end, the ready marker. No gate refused a call.

## Second builder (2 Dec 2026): progress, written as it went

- Written to the first builder's design: `data.py`, `tempmap.py`, `split.py`, `shift.py`, `units.py`, `run.py`,
  `simulate.py`, `__init__.py`; tests `tests/calib/calibkit.py` (test utilities), `test_cost_rule.py` (6 tests),
  `test_cheapest_action.py` (2 tests), through the lane, network off: "8 passed in 1.85s". Left: recover, window,
  repository effects, nested, lambda moves, halves; the broken copies; the row's seven commands; the end of these notes.
- `test_recover_temperature_bias.py`: "9 passed in 1.47s" (lane, network off). Left: window, repository effects,
  nested, lambda moves, halves; broken copies; the row's commands; the notes' end.
- `test_sets_nested.py` and `test_lambda_moves_with_alpha.py`: "6 passed in 2.56s" together (lane). Left: window,
  repository effects, halves; broken copies; the row's commands; the notes' end.
- `test_simulation_mean_window.py` and `test_repository_effects.py`: "4 passed in 13.66s" together (lane). Left:
  halves; broken copies; the row's commands; the notes' end.
- `test_halves.py`: "4 passed in 1.79s" (lane), after two faults of the test's own data, not of the code: question ids
  must begin with the repository id (mb-LABEL's `repo_of`; `units.py` now checks it), and pass-1 logits drawn without
  relation to the labels were rightly refused (slope <= 0). Left: broken copies; the row's commands; the notes' end.

## The unit's end (second builder, 2 Dec 2026)

### Built

- `filefind/calib/`: `costs.py` (the first builder's), `data.py`, `tempmap.py`, `split.py`, `shift.py`, `units.py`,
  `run.py`, `simulate.py`, `__init__.py`, all to the design above. Added beside it: `shift.report` (the reports at 0
  and at lambda), `shift.loss_curve` (the curve the tests set against a brute-force count), a self-check in `shift`
  that the decision and the curve agree at lambda (raises), and the M9 helpers' check that a question id begins with
  its repository id (mb-LABEL's `repo_of`).
- `tests/calib/`: the row's seven files, `test_halves.py` (split, both halves, M9 helpers) and `calibkit.py` (test
  utilities: builders and the brute-force miss share written with plain loops).

### The row's tests, as printed

Through the lane (kit-queue, `C:/model-build/repo/.harness/lane`, 4 slots), network off, d2-embed-gpu:4, each row
command as written with `MB_COPY=C:/model-build/units/mb-CALIB`, after the last code change:
```
test_recover_temperature_bias.py   9 passed in 1.57s   exit 0
test_simulation_mean_window.py     2 passed in 8.36s   exit 0
test_repository_effects.py         2 passed in 6.44s   exit 0
test_cheapest_action.py            2 passed in 1.36s   exit 0
test_sets_nested.py                2 passed in 2.47s   exit 0
test_lambda_moves_with_alpha.py    4 passed in 1.83s   exit 0
test_cost_rule.py                  6 passed in 1.17s   exit 0
test_halves.py (not a row test)    4 passed in 1.79s
```
Printed by the simulations: window [0.0355, 0.1] at n 30, alpha 0.1, 2,000 splits: mean miss share 0.0724 (se 0.0004)
with two actions and 0.0734 (se 0.0005) with three; per question of 7 spans, spans sent 2.04 at lambda 0 and 3.57 at
lambda (two actions), 4.09 and 6.32 (three); tokens sent 2,099 and 4,246, 123 and 190. Repository effects (sd 3,
12 repositories, 1,000 splits): question units 0.1164 (se 0.0021) above alpha 0.1, repository units 0.0480 (se
0.0014). Two strata (30 repositories, 1,000 splits): weights 1/pi with w' 4 give 0.0312 (se 0.0006) for the
population, equal weights 0.1351 (se 0.0012).

### Broken copies (one per invariant; `C:/model-build/target-mb-CALIB/<id>`, one file changed each)

Each made by an exact one-place replacement (refused unless the old text occurs once), run once through the lane:
- b1, no B/(n + 1) term (bound S/W): the hand case and both window runs fail (means 0.1035, 0.1046): 3 failed, 3 passed.
- b2, PD's direction (a larger lambda sends less): the cost rule's shift case fails: 1 failed, 5 passed.
- b3, one T for all kinds (the pooled pair always): recovery fails: 2 failed, 7 passed.
- b4, a sequential rule (the body whenever it beats nothing): CAL 8.2's case and the property fail: 2 failed.
- b5, a lambda-dependent cut (C x exp(-2 lambda) in `decide`): the nested property fails: 1 failed, 1 passed.
- b6, w' dropped (bound S/(W + w')): the hand case and both window runs fail (means 0.1068, 0.1078): 3 failed, 3 passed.
- b7, repository units counted as questions: repository units reach 0.1164 > 0.1: 2 failed.
The real copy passes every one of these tests (above).

### Handed back (the first builder's ten above stay as written; added here, none decided)

11. The never-held share (M12 point 4: reported apart): built as plain counts (never held, needed read, and
    never held / (never held + needed read)), not weighted by unit; how it is weighted is not stated.
12. A unit none of whose questions has a needed span read: out of the loss and of sum w, counted (`n_units_out`), as
    the first builder's 0/0 rule for questions; not stated.
13. A kind with enough questions whose own fit is not identifiable (one label, separated, slope <= 0) raises; whether
    it should take the pooled pair is not stated (the spec names the pooled pair for "too few questions" only).
14. A fact for point 6: with w' the largest weight the weighted bound is conservative; in the two-stratum simulation
    the population's miss share was 0.031 at alpha 0.1 (weights 4 to 1, 30 repositories).
15. CAL 4.1 (every unit's loss at the grid's top <= alpha) is reported (`top_max_loss`, `top_all_le_alpha`), not
    enforced; what follows when it fails is not stated. A finite grid top can leave nothing qualified
    (`none_qualified`, lambda at the top).

### Process

One smoke run at the start went to Docker directly, outside the lane (a plain `python` script, network off); every
other run went through the lane, one container at a time. Scratch scripts lived in the session's scratch folder; the
broken copies in the build folder. No gate refused a call. The ready marker `C:/model-build/units/_ready/mb-CALIB`
is written right after this commit.

DONE
