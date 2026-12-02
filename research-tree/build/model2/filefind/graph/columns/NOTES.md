# mb-GCOL notes (plan rows C30, C31, C32, C34; spec M1, M2, M7, M13)

Kept in this unit's own folder, not the copy's root. **Status: checkpoint, not done.** The builder's window reached its
checkpoint line (274 K of a 319 K hard line) at the end of the reading below, before any code. Nothing is built, no test
has run, nothing is marked ready. A fresh builder continues from this file; it need not re-read what section 2 records,
only the files section 5 names as not yet read.

## 1. Where things are

- Copy `C:/model-build/units/mb-GCOL`, branch `mb/u/mb-GCOL`, cut from `mb/land` at 8563b843 (`kit-unit start`, exit 0).
- Paths owned: `research-tree/build/model2/filefind/graph/columns/`, `.../filefind/graph/first_stage/`,
  `.../tests/graph_columns/`. Scratch: `C:/model-build/target-mb-GCOL/` (the unit gate allows only this beside the copy).
- Own test runs (lane, network off, one container at a time):
  `MSYS_NO_PATHCONV=1 <MAIN>/harness-kit/rust/target/release/kit-queue.exe --dir C:/model-build/repo/.harness/lane --capacity 4 --timeout-s 600 -- docker run --rm --network none -v C:/model-build/units/mb-GCOL:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/graph_columns/<file>`
- The six landing tests (row `mb-GCOL.json`): `test_columns_bruteforce_asof.py`, `test_manifest_count.py`,
  `test_zero_learned_part_offset_order.py`, `test_first_stage_arms.py`, `test_recall_report.py`, `test_weights_used.py`.
  Each invariant also shown failing once on a broken copy (scratch), then passing. Mark ready: empty file
  `C:/model-build/units/_ready/mb-GCOL`.

## 2. Read in full before code (2 Dec 2026), and what it fixes for the build

OVERRIDES.md; the five skills (reference only); MODEL-BUILD-UNIT.md; the row; the owner's words (MODEL-BUILD-STATE.md
head and his word of 10:15 UTC; DATA-CONTRACT-STATE.md); LANDING-NOTES.md; spec "Names used here", "Shortfalls", M1,
M2, M7, M13 in full, M8, M9, M10, M11, M15, "Consistency", "Changes to the unit list", "What stays to be measured";
INVENTORY part A C30-C34 and the MH/CP/GTH lines they cite; MECHANISMS-RANKING.md and MECHANISMS-NEURAL.md in full;
thoughts A1.c.1, A3.c.1, A4.c.1, A5.c.1, A5.c.3, A6.c.1, A7.c.1, C3.r1, F1.r1; `d4lib.py` (INV365, `arm_ppr`,
`structural_graph`); `u4lib.py` lines 1-160 (`is_test`, `core`, `folder_dist_rows`); mb-STORES and mb-LABEL notes; the
landed code of `stores/` (build, changes, links, text, words, vectors), `replay/`, `question/`, `labels/carry.py` and
`weights.py`, `contract/standin*.py`, `parse/spans.py` head.

What the build takes from them (the spec rules where designs differ):
- **Rows:** one per question and candidate; candidate = every file of the replay's tree (base commit + patch). Inputs
  only from git at base plus patch and the question text, as of `asked_at` (stores of mb-STORES; `changes.py` views
  raise without `asked_at`). Event = non-merge commit (`changes.events`); n = touch rows (rename once); age in days
  clamped at 0; pace = events per day before `asked_at`; age in events = number of later events.
- **Start sets** (weighted): change = patch files (w 1); named = resolved paths (w 1), identifier defined in m files
  -> 1/m each (from mb-QUEST's `Named` symbol entries); trace = in-repo frame files (w 1) with depth.
- **Blocks** (M1 table, per start kind unless said): A bank 3x44 (w in {1, n^-1/2, 1/n, [n<=50]} x h in {none,7,30,90,
  180,365 days} and the five finite h on the event clock, h x pace); B 3x13; C lag curve 3x2; D typed paths at most
  468x3 (1 link: 12 kinds; 2 links: 144 pairs; count, middle file weighted 1/deg in the second kind, distinct starts;
  joint-change link = canonical kernel; a type zero on every training row dropped); E walk 3x12 (`arm_ppr`: restart
  0.15, 30 steps, X=(1-a)PX+aE from X=E, P column-stochastic of the degree-normalised symmetric adjacency; groups:
  code links both ways, joint change at canonical weights, folder tree with folder nodes as in `structural_graph`,
  all); F echo 2 (20 nearest earlier events vote sim x 1/n x 0.5^(age/365); BM25 and frozen-encoder cosine); G 9; H 27;
  R 5. Forms: log(1+x), percentile among the question's candidates, x over their largest; flags as they are; a value
  that does not exist sets its own flag, never 0. The manifest (name, block, form per column) is written by this unit
  and its count asserted. 8-bit codes are mb-ROWS'.
- **Canonical kernel** = `changes.kernel(n, age)` = (1/n) 0.5^(age/365) (INV365); block A's (1/n, 365 d) column.
- **Offset b** (keeps the baseline's order): change log(1 + baseline 1 = A's canonical column, own start kind); task
  words log(1 + baseline 5 = best span BM25), named files get the question's largest such value plus their named
  weight; error 1 + 1/depth for a trace file, else 0. Floor: eight baselines read from the same columns; ties by one
  pseudo-random key per question and file shared by every baseline and model.
- **Block C** (A5.c.3): per repository at `asked_at`, lags in events, buckets doubling (1, 2-3, 4-7, ... 1,024 and
  over); N_R(b), D_R(b); h_R(b) = (N_R + a h0)/(D_R + a); h0 pooled over the training group, a its maximum-likelihood
  value there: fitted state, input to the columns; columns: sum over joint events of h_R(lag) and h_R at the last
  joint lag.
- **Linear stage** (A7.c.1, M13 point 4): s = b + w.x; L(q) = -(1/|P|) sum_p log(e^{s_p}/(e^{s_p}+Z)),
  Z = sum over wrong rows taken whole e^{s_c} + sum over sampled e^{s_c}/pi_c. Taken whole: a non-zero column in
  blocks A-E or a name match; the rest kept independently with pi = min(1, 200/|rest|). Never a negative (M13 point 1):
  right files, own patch files, incidental (masked) rows, and on train only files changing with a right file within
  `gap_days` after `asked_at`. Question weights: mb-LABEL `training_weights(...)`, each kind's loss / `kind_total`.
- **Trees arm** (M13 point 4, M2 point 5): LightGBM ranker on the same rows, offset as `init_score`, weights as row
  weights, the library's pairwise (lambdarank) loss, the report states that it differs in loss; other settings from
  `research-tree/build/improve/code/U1/ltr.py` (not yet read); both stop on recall at 200.
- **Cross-fitting** (M2 point 3) is mb-MERGE's run; this unit supplies the fits and "recall at 200 and at 16 reported
  for every fit". Folds: 5, whole clusters, stratified by stratum (scikit-learn grouped and stratified splitter).
- **Arms held here** (M7): linear vs trees; trees without one block at a time; raw logarithms in place of relative
  forms; linear without the sampling correction; (merge without channel P: the merge is mb-MERGE's).
- **Weights used** (M13): on a fixture question, a sampled row of weight 1/pi = 2 must give the loss and gradient of
  that row doubled at weight 1 (exact for the linear loss); for the trees, LightGBM is understood to scale a row's
  lambda and hessian by its weight after the pair sums, so weight 2 is not duplication there: check on the fixture,
  do not assume.

## 3. Points to hand back (found while reading; each built as the text literally reads, or as a required argument)

1. Start weights in sums, counts and maxima over start files: the M1 table's formulas do not carry the weight; the
   start sets are defined as weighted. Planned reading: every sum and count over start files weighted, a maximum
   over weighted terms. Differs only for identifiers defined in several files.
2. Block E's 12 columns per kind: the text names "mass over stationary mass" and "hops", per group of 4; 12 = 4 x 3
   is read as raw mass, mass over stationary mass (stationary = weighted degree over volume), hops.
3. One-link path types: no middle file, so the middle-weighted column equals the count (468 x 3 kept literally).
4. Trace depth direction: Python and pytest list the innermost frame last, V8 first; mb-QUEST's frames do not record
   the format. Needed for G, the floor and the error offset.
5. An empty start kind: sums are 0, a maximum, an age or a walk from nothing is missing (flagged).
6. Block C: which moments of the training group pool h0, and the likelihood for a (beta-binomial is the plain reading).
7. Block F needs a BM25 over commit messages (the word index covers spans only) and the frozen encoder's vectors;
   G's cosine needs the question's vector: both taken as required inputs (the encoder is a later unit).
8. From mb-STORES: merges are not events (point 1), an old path's history does not join the new path (point 2), E4
   has no moment and raises (point 3).

## 4. Plan of files (not started)

`filefind/graph/columns/`: start sets and terms; blocks A-R; lag curve fit; walk; typed paths; forms and flags;
manifest; offset. `filefind/graph/first_stage/`: rows taken whole and sampled with pi; linear stage and loss (with and
without the correction); trees arm; recall at 200 and 16 per fit; arms. `tests/graph_columns/`: the six tests and a
brute-force recount written from the replay with plain loops (not from the stores' views).

## 5. Not yet read (read before the code that needs it)

`research-tree/build/improve/code/U1/ltr.py` (LightGBM settings); thought C1.r1 (model B's columns and marks);
`tests/stores/` and `tests/fixture/` helpers (how the stand-in is built in a test); `filefind/eval/measure.py` (an
existing recall function); the image's versions of lightgbm and scikit-learn (M14).

No gate refused a call. No install, no download, no container started.

## 6. Second builder: progress lines (2 Dec 2026)

- Built `columns/` (view, lagcurve, blocks, table) and `tests/graph_columns/` fixture; `test_columns_bruteforce_asof.py`
  passes through the lane (5 passed). Left: manifest, offset order, first stage (rows, linear, trees, arms, report).
- `test_manifest_count.py` (3 passed) and `test_zero_learned_part_offset_order.py` (2 passed) through the lane; the
  first stage (stage, trees, arms) is written, untested. Left: arms, recall report, weights-used tests; broken copies.
- `test_weights_used.py` (4 passed): linear exact; trees question weight 2 = written twice only with min_data_in_leaf 0
  (LightGBM estimates leaf counts from hessians; handed back). Left: arms and recall tests; broken copies; notes.
- `test_first_stage_arms.py` (4 passed) and `test_recall_report.py` (3 passed): all six landing tests exist and pass.
  Left: one broken-copy run per check, the full notes, the ready marker.
