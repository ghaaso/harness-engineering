# mb-GMODEL notes (plan rows C35 to C43; spec M3, M6, M7, M11, M14; learning N, RK section 7)

Kept in this unit's own folder, not the copy's root. Copy `C:/model-build/units/mb-GMODEL`, branch `mb/u/mb-GMODEL`,
cut from `mb/land` at 8a938f8a (`kit-unit start`, exit 0). Paths owned: `research-tree/build/model2/filefind/graph/model/`,
`research-tree/build/model2/tests/graph_model/`. Scratch: `C:/model-build/target-mb-GMODEL/`.

## Read before code (2 Dec 2026)

OVERRIDES.md; the five skills (reference only); MODEL-BUILD-UNIT.md; the row; MECHANISMS-NEURAL.md and
MECHANISMS-RANKING.md in full; LANDING-NOTES.md; the owner's words (MODEL-BUILD-STATE.md, his word of 10:15 UTC;
DATA-CONTRACT-STATE.md); spec M3, M6, M7, M11, M14, and the lines of M1 (link kinds, forms, offset) and M9 (weights)
that M11 points at; INVENTORY C33 to C43; GTH 8-47; MH M7; A7.c.1 (the loss); the "Handed back" sections of mb-GCOL,
mb-ROWS (point 9) and mb-TRAIN. Image d2-embed-gpu:4: torch 2.15.0+cu132, torch_geometric 2.8.1, hypothesis 6.170.27,
pytest 9.2.0, numpy 2.4.6.

## Progress (as the work went)

- Built `config.py`, `batch.py`, `layers.py`, `hybrid.py`, `loss.py`, `jobs.py`; `test_correction_zero_baseline.py`
  passes through the lane (23 passed). Left: the other six row tests, the loss test, broken copies, notes.
- `test_gate_rest_exact_count.py` passes (5 passed); its fixture is integer-valued because a matrix product gives rows
  of identical real inputs that differ in the last bit. Left: five row tests, the loss test, broken copies.
- `test_permutation_padding_invariance.py` passes (10 passed; Hypothesis permutations and paddings, three forms).
  Left: arms, masked hybrid = model B, sum not mean, quarter jobs, the loss test, broken copies.
- `test_masked_hybrid_equals_model_b.py` passes (3 passed: both masks against literal matrices; forced hybrid equals
  model B; model B's weights zero exactly on candidate pairs). Left: arms, sum not mean, quarter jobs, loss, broken copies.
- `test_sum_not_mean.py` passes (4 passed). Left: arms, quarter jobs, the loss test, broken copies, final notes.
- `test_arms_switch_off.py` passes (15 passed: four removal arms three ways each, kinds merged three ways, the big
  form). Left: the quarter jobs test, the loss test, broken copies, final notes.
- `test_quarter_reference_job.py` passes (14 passed). All seven row tests now exist. Left: the loss test (RK 7 points
  1 and 3), broken copies, the final run of the row's seven commands, notes.
- `test_loss_right_files_and_weights.py` (not a row test; RK 7 points 1 and 3) passes (5 passed). Left: broken copies,
  the final run of the row's seven commands, notes.

## What was built (`research-tree/build/model2/filefind/graph/model/`)

| file | what |
|---|---|
| `config.py` | the 19 relations of M11 point 2 by name (code-link names are mb-STORES' `links.DIRECTED`), which tokens each joins; the sizes (200 files, 99 commits, 300 tokens, heads of width 64, 8 shared matrices, gate rank 8, 3 x 256 and 6 x 512); `Switches` (the hybrid is all defaults; each arm or model B turns one); `Dims` (every value the text leaves open, required, no default); `HybridConfig` |
| `batch.py` | `QuestionInput` (one question's token inputs, every field required) and `collate`: whole questions padded to fixed file and commit slots (300 tokens at 200 and 99), edges moved to the padded layout, a dict of tensors for the shared runtime. Raises on a missing or non-finite value, an edge joining the wrong kinds of token, a relation with edges and no positive constant |
| `layers.py` | `TypedSum` (PyG `MessagePassing`, `aggr="sum"` set explicitly; per relation a mix of 8 shared matrices; each edge's message times 1/c of its relation; summed per relation, then the matrices; 32 bits or wider also under 16-bit autocast); `Gate` (2 sigmoid(b + q'UV'v), rank 8, per commit token, starts at rest); `PairAttention` (heads of width 64, content term plus a small network of the pair features with one output per head; `PairSoftmax` gives a disallowed pair weight 0 exactly); `attention_allowed` (padding never a key; model B: no pair of two different file tokens); `HybridLayer` (typed sum, signlog, small network, residual; layer norm, attention, residual) |
| `hybrid.py` | `Hybrid`: the tokens of M11 point 1 (no identity, no slot embedding), the layers, score = offset + a linear read-out of the file's last vector, zero at the start, in 32 bits or wider; padded slots -inf. Every switch of M7 and M3 is a branch of this one class |
| `loss.py` | M11 point 4: per right file a softmax over it and the wrong files of the list (other right files and M13's never-negatives out of every denominator); the question's loss the mean over its right files (A7.c.1), times its loss weight (M9: weight over its kind's total); no right file in the list: 0, counted; `loss_sum` and `batch_weight` for mb-TRAIN's runtime; `no_right_count` |
| `jobs.py` | ten jobs under mb-POD's plan names: `hybrid`, `model_b` on all the data; `reference` (the hybrid, 3 x 256, on the quarter) and the seven card arms on the same quarter, each differing from the reference in what M7's table names; `draw_quarter` (one uniform draw of k clusters, probability k/n, k = n/4 rounded either way, from its seed); `clusters_of` |

Tests in `research-tree/build/model2/tests/graph_model/` (`toy.py`: the hand-written toy and helpers): the row's seven
files and `test_loss_right_files_and_weights.py`.

For the units that feed it (stated in RK 7, not chosen here): on training questions the file list (the linear stage's
top 200) and any input that is a fitted stage's output must be out-of-fold (mb-GMODEL point 4; mb-GCOL `cross_fit`);
the score ranks, it is not a probability (point 5).

## Handed back (open in the designs and the specification; each built as the text literally reads, or as a required
argument)

1. **The token inputs (mb-ROWS point 9).** Required inputs of `QuestionInput`: the 19 relations as edges (sender,
   receiver, relation) in the question's layout; the bias's pair features as a dense [n, n, pair_dim] array (row =
   query, column = key); one constant per relation; the vectors. Who computes them (the card from the stores, or
   mb-ROWS) and the pair features' layout (which link kinds each way; "their joint-change sum in M1's three forms", the
   percentile among which pairs; distance up to 3 links with its flag; start kinds and offset) are open.
2. **Constants of relations whose receiver is not a file.** "Divided by that relation's mean in-degree over all files
   alive in the repository at that moment": files receive nothing in file-to-question (3) and file-to-commit (1), so
   that mean is 0; for question-to-file of a start kind it depends on the question's start set, not only on the
   repository and moment. Built: an input per question and relation; an edge whose relation has no positive constant
   raises.
3. **The gate.** Built on the commit-to-file messages only (the file-to-commit message on the same link is not gated),
   with its own parameters in each layer, one value per commit token, started at rest (V = 0, b = 0, U at the library
   default): the text gives the rest point, not the start.
4. **The arm without marks.** Built literally: the mark term (mark vectors times start weights) is removed. The six
   question-file relations by start kind and the bias's start-kind features still tell the model which files are start
   files; M7's prediction for the arm (two questions of one moment correlate toward 1) would need them gone too, which
   the table does not name.
5. **The arm with the link kinds merged.** Built: the ten code-link relations and folder sibling (M1 counts it among the
   link kinds; joint change is no relation of the 19) become one relation; each link edge carries its kind as a one-hot
   feature, summed with the edge's multiplier and mapped into the sum by a learned matrix (N 13.1); the merged constant
   is the sum of the merged kinds' constants (every link stays its own edge). The bias's link-kind features are not
   touched. Each is a reading.
6. **Sizes and forms not stated**, required in `Dims`: the base encoder's width; a file's row of exact columns as the
   hybrid reads it (mb-ROWS point 6: what an 8-bit code stands for; a missing value must arrive as a number with its
   flag, NaN raises); how many numbers a commit's "size and ages in M1's forms" are; the two small networks' hidden
   widths and nonlinearity. M11's record sizes cover only the 8 matrices, rank 8 and heads of 64.
7. **Initialisation is not stated.** The libraries' defaults (PyTorch `Linear`, `Embedding`; PyG's glorot for the shared
   matrices and mixes), the read-out at zero and the gate at rest as stated. The maps into the tokens are linear with
   no constant ("a linear map"); the attention projections carry the usual biases.
8. **The bias network**: one per layer, each head's weight one row of its last layer. One network shared by all layers
   (its input does not change between layers) is the other reading.
9. **"Gives no loss and is counted."** Built: such a question adds 0 to the loss sum, its loss weight stays in
   `batch_weight` (the runtime's divisor), and `no_right_count` counts it. Counted only in the report is the other
   reading; it changes the step size of a batch holding such questions.
10. **Precision under 16-bit autocast.** The typed sums and the read-out run in 32 bits (bfloat16 holds whole numbers
    exactly only to 256); CP 152-153 does not say which parts may be 16-bit.
11. **The quarter.** k is the caller's, n/4 rounded down or up (else it raises); a uniform draw without replacement,
    probability k/n. Whether the quarter's training weights are computed over its own questions (mb-LABEL's cap from
    its median) or taken from all the data is not said.
12. **As mb-TRAIN left them:** the hybrid's global batch (its point 8; `collate` takes any list of whole questions, one
    repository per batch is the caller's order), optimiser and clipping (point 7), the warm-up; the rate is M6 point
    4's three short runs (mb-SMOKE).

## Broken copies (scratch `C:/model-build/target-mb-GMODEL/broken`, one mutation at a time, shown by diff, the one row
test run there through the lane, then restored; script `C:/model-build/target-mb-GMODEL/broken.sh`, log `broken.log`)

| row test | mutation | result on the broken copy |
|---|---|---|
| test_correction_zero_baseline | the read-out's zero start removed (`hybrid.py`) | 21 failed, 2 passed |
| test_gate_rest_exact_count | gate `2 sigmoid` -> `sigmoid` (rest 0.5, `layers.py`) | 4 failed, 1 passed |
| test_permutation_padding_invariance | padded slots allowed as attention keys (`layers.py`) | 6 failed, 4 passed |
| test_arms_switch_off | the no-marks switch also drops the column map (`hybrid.py`) | 1 failed, 14 passed |
| test_masked_hybrid_equals_model_b | model B also masks a file's own token (`layers.py`) | 3 failed |
| test_sum_not_mean | `aggr="sum"` -> `aggr="mean"` (`layers.py`) | 4 failed |
| test_quarter_reference_job | the reference on all the data (`jobs.py`) | 2 failed, 12 passed |

After the seventh, `diff -r` of the model folder against the unit's copy shows no code difference (only NOTES.md,
written in the copy after the scratch copy was taken).

## Final run: the row's seven commands as written (MB_COPY=C:/model-build/units/mb-GMODEL, through the lane, network off), on commit 67b220d3, nothing uncommitted

```
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/graph_model/test_correction_zero_baseline.py
23 passed, 1 warning in 13.07s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/graph_model/test_gate_rest_exact_count.py
5 passed, 1 warning in 6.94s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/graph_model/test_permutation_padding_invariance.py
10 passed, 1 warning in 8.60s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/graph_model/test_arms_switch_off.py
15 passed, 1 warning in 8.98s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/graph_model/test_masked_hybrid_equals_model_b.py
3 passed, 1 warning in 6.91s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/graph_model/test_sum_not_mean.py
4 passed, 2 warnings in 6.49s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/graph_model/test_quarter_reference_job.py
14 passed, 1 warning in 8.80s
exit 0
$ (extra) test_loss_right_files_and_weights.py
5 passed, 1 warning in 4.57s
```

One warning in each is PyTorch's notice, at PyTorch Geometric's import, that `torch.jit.script` is deprecated; the second
of test_sum_not_mean is PyTorch's notice on reading a number from a tensor that needs a gradient (its line 67). Hypothesis keeps its
example database in `.hypothesis/` at the copy's root (ignored by git; nothing else is written outside the unit's paths).
No gate refused a call. No install, no download; every container `--rm`, network off, one at a time, nothing on the card.

DONE

## Repair of 2 Dec (review `mb-GCOL-REVIEW.md`, entries B1 and B2 only)

The landing line `mb/land` (5a7d4f9d) was brought into the copy with git's merge: e6f416f1 (no reset, rebase or
amend). Read: OVERRIDES.md, the five skills, the brief, the row, the review's header and B1, B2; these notes; mb-TRAIN's
notes (points 5 and 8) and `train/runtime.py` (`micro_step`, `finish_gradients`, the step loop); spec M2 point 3, M6,
M7, M9, M11; mb-MERGE's `merge/folds.py` (the form of a file written once); mb-ROWS' `rows/order.py` (a loss weight is
the weight over its kind's total) and `rows/draw.py`. Scratch: `C:/model-build/target-mb-GMODEL-repair/` (the logs).

### B1: the repository weights no longer cancel

- Cause: the runtime divides a step's summed gradient by the sum of `weight_fn` over its micro-batches, and
  `batch_weight` gave the micro-batch's loss-weight sum, so a step was the weighted mean of its questions; with one
  repository a step their weights are equal and divide out.
- Built: `loss.BatchWeight(per_micro_batch=v)` in place of `batch_weight`: the runtime's `weight_fn`, `v` for every
  micro-batch, never read from its questions (required: missing gives TypeError; not positive and finite gives
  ModelError). The runtime holds a fixed number m of micro-batches a step, so every step is divided by m v and a
  question's share of the run's summed gradient is its loss weight over all of them (M9 point 3), whatever a step's
  weight sum. `batch_weight` is gone (nothing outside this folder imported it, review E4), so a stale call raises.
- Point 9 above changes: the divisor no longer reads the questions, so a question with no right file adds 0 to the loss
  sum and nothing to the divisor; `no_right_count` still counts it. The loss test's line asserting the old divisor
  (`batch_weight(b) == 1.0`) is removed; nothing else of that test changed.

### B2: one quarter, whatever the order and the process

- M7 says "one draw with known probability, shared by all" and is silent on order and on a file; built as the brief
  reads there: a draw from a canonical order written once to a file the arms read (M2 point 3's fold file as the form).
- `draw_quarter` draws from the training clusters sorted by id (the contract's non-empty strings; a cluster listed
  twice raises); `Quarter` also carries its `pool`, sorted. `write_quarter(path, q)` writes once (an existing file
  raises): JSON with seed, k, n, probability, pool, clusters, the draw's description and numpy's version.
  `read_quarter(path)` checks every field. `clusters_of(job, training_clusters, quarter_file)`: an all-data job gets
  the clusters sorted; a quarter job reads the file (none given: raises), the clusters handed in must be its pool in any
  order (else raises), and it returns the file's clusters: it never draws. k and the weights stay as handed back
  (point 11).

### Tests added

- B1: `tests/graph_model/test_repository_shares_follow_m9.py` (new): five copies of the toy question, repository A four
  at loss weight 1/4, B one at 1, through the runtime's own `micro_step` and `finish_gradients`; four arrangements (one
  question a step, two a step, one repository a step, two micro-batches a step), A's share 1/2 and each step's
  coefficient worked by hand in its docstring; and the setting's check. Not one of the row's seven commands.
- B2: five tests added to the row file `test_quarter_reference_job.py` (so a landing runs them): the list reversed,
  shuffled, sorted another way; a set drawn in three processes (hash seeds 1, 2, 3); written once and read back whole;
  every quarter job in a process of its own (hash seeds 1, 2), handed the clusters as a set, returns the file's quarter
  (one that is not its seed's draw, so a job that draws again fails); other clusters, no file, a cluster twice raise.
  Its two tests that handed a `Quarter` object to `clusters_of` now go through the file.

### Failing on the landed code, then passing

Red: the copy at e6f416f1 with the tests added and the code unchanged. For B1 the test's one line naming the divisor
read `return loss.batch_weight` (the landed API) in place of `return loss.BatchWeight(per_micro_batch=D)`; nothing else
differed.
```
test_repository_shares_follow_m9.py (red-b1.log): 4 failed, 1 warning in 7.97s
  [one question a step]       AssertionError: A's share 0.8
  [two questions a step]      AssertionError: A's share 0.6666666666666665
  [two micro-batches a step]  AssertionError: A's share 0.6
  [one repository a step]     share 0.5; assert [1.0, 1.0] == approx([2.0, 2.0]) (no fixed divisor)
both files (red.log): 11 failed, 12 passed, 1 warning in 29.37s
  test_the_draw_does_not_follow_the_order_the_clusters_come_in: assert {'cluster11',...} == {'cluster01',...}
  test_a_pool_built_as_a_set_gives_one_quarter_in_every_process: assert [['cluster00'...]] == [['cluster01'...]]
  the other three new B2 tests and the two moved ones: AttributeError, no `write_quarter` (no file route existed)
```
The one property whose red was a missing function, shown on a broken scratch copy (diff against the unit's copy, the
quarter file run through the lane, copy removed after):
```
168c168
<     return q.clusters
---
>     return draw_quarter(pool, q.k, q.seed).clusters
test_quarter_reference_job.py: 1 failed, 18 passed, 1 warning in 46.82s
FAILED ...::test_every_quarter_job_in_a_process_of_its_own_trains_on_the_written_quarter
```
Green: the row's seven commands as written and the other two changed files, through the lane, network off, on commit
f628ae0d with nothing uncommitted (MB_COPY=C:/model-build/units/mb-GMODEL):
```
test_correction_zero_baseline.py         23 passed, 1 warning in 15.20s    exit 0
test_gate_rest_exact_count.py             5 passed, 1 warning in 9.42s     exit 0
test_permutation_padding_invariance.py   10 passed, 1 warning in 13.83s    exit 0
test_arms_switch_off.py                  15 passed, 1 warning in 12.22s    exit 0
test_masked_hybrid_equals_model_b.py      3 passed, 1 warning in 7.94s     exit 0
test_sum_not_mean.py                      4 passed, 2 warnings in 8.77s    exit 0
test_quarter_reference_job.py            19 passed, 1 warning in 55.03s    exit 0
(extra) test_repository_shares_follow_m9.py  5 passed, 1 warning in 8.47s  exit 0
(extra) test_loss_right_files_and_weights.py 5 passed, 1 warning in 4.25s  exit 0
```

### Handed back

1. **The divisor's value, `per_micro_batch` (v).** It sets the gradient's size, not any share; neither the designs nor
   the specification give it. Facts: a step's gradient is (the sum over its questions of loss weight times gradient)
   / (m v); M9's loss weights sum to 1 a kind over the job's training questions, so at v = 1 a step's gradient is about
   (its questions / the kind's questions) times a mean gradient. Under plain gradient descent v sets the effective rate
   (between the quarter jobs and the all-data jobs too, if the quarter's weights are computed over its own questions,
   point 11); under Adam it cancels except against epsilon. A v in proportion to a micro-batch's question capacity (for
   example that capacity times the mean loss weight of the job's training questions) keeps the gradient at a weighted
   mean's size and keeps "k small batches give the large one's gradient" (M6 point 2) when the micro-batch is re-split;
   v = 1 is the other plain reading. The runtime does not record v: a resumed run must get the same v, and M6 point 4's
   three short runs must be made at the v the jobs then use.
2. **Who writes the quarter file, and where**: once, before the reference and the arms start, its path handed to every
   quarter job (the pod's plan; not this unit's).
3. Not repaired now, as the brief says: B3; E1 to E7.

No gate refused a call. No install, no download; every container `--rm`, network off, one at a time, nothing on the
card. Unit marked ready after the commit of these notes: `C:/model-build/units/_ready/mb-GMODEL`.

DONE
