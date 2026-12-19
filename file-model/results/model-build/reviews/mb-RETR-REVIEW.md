# Review of mb-RETR with mb-READ (refute, Opus; the group's one review)

Read on `mb/land` at 170246bf (mb-READ's C26 landing included), in the scratch copy `C:/model-build/reviews/mb-RETR`
(`git status` clean before every break and after every restore). Limits applied (his word of 2 Dec, 10:15 UTC, as the
start message carries it): only faults that would pass silently or that sit between the two units; the builders' own
broken copies are not repeated; breaking only if it would change a result he reads or waste card hours; the rest one
line each under "For the end". Read first: OVERRIDES.md, the two reference skills, the unit skill
(train-sentence-transformers SKILL.md); then both rows, spec blocks M4, M5, M6, M8, M10, M13, M14 in full, plan rows
C19, C21 to C26, C44, C64 (inventory), the last section of MECHANISMS-NEURAL.md; all code and tests of both units, and
the mb-ROWS, mb-CHAN, mb-TRAIN functions they call. Of the builders' notes, only the broken-copy sections were
read before the breaks, so as not to repeat them (his word); the rest of the notes was read last.

Baseline, as landed (`MB_COPY=C:/model-build/reviews/mb-RETR`, each row command as written, `d2-embed-gpu:4`, network
off): retriever `4 passed`, `1 passed`, `4 passed`; reader `4`, `4`, `3`, `1`, `1`, `3 passed`; C26's
`test_two_pass.py` `9 passed`.

Entries are written in the order they were reached.

## Breaking

### B1. The anchor-form line tells a right span its own label; the judged span's exclusion does not reach the text

- Row check (mb-READ): "anchors at training never include the span being judged". The test's own reason
  (`tests/reader/test_anchors_exclude_judged_span.py` lines 3-4): "a right span among its own anchors would read its
  own label in its facts line".
- Code: `filefind/reader/facts.py` lines 148-158. `anchors_of` drops the judged span's id, but `refs_of` renders the
  anchors as their files, once each. When another right span of the same file is an anchor, the judged span's
  references are exactly what they would be if it were its own anchor ("anchor <its own path>: ..."). The test allows
  this on purpose (lines 30-31 and 65-66: the own file is checked only when no other anchor shares it).
- Why it is a leak and not a fact the reader may use: M13 point 1 never lets a span of a right file be a negative
  (`rows/guard.py` line 81, `rows/draw.py` line 123), so at training "my own path is an anchor" occurs only on right items. At use in pass 2 (C26, `passes.py` line 161) the
  anchors are pass 1's spans above the cut, and every other span of an anchor's file gets the same cue, the many spans
  of right files that do not overlap the fix included. Those are wrong units for the per-span set measures (M8 point
  2), and they never appeared as negatives in training. M12 point 1 fits the map on the final logits, which are pass
  2's where pass 2 reads, so the pipeline's delivered set at 7:30 moves with this cue. The graph family's "start"
  form has no such cue, so it acts on one side of the comparison only.
- A second form of the same leak: when a question has a single right span, that item's line holds no anchor and every
  wrong item's line holds one. More generally, right items' lines lack one reference that the wrong items of the same
  question carry.
- Run on the reader's own fixture (mb-ROWS' pass over the stand-in, the pipeline list, anchors drawn from the truth;
  probes `test_zz_probe_anchor_leak.py` and `test_zz_probe_anchor_same_text.py` in the scratch copy only, row command
  form):
  ```
  ITEMS {'right': 16, 'wrong': 90} ZERO_REFS {'right': 1} OWN_FILE_IN_REFS {'right': 8}
  Q gh-0/C2/2 right items refs [0] wrong items refs [1]
  Q gh-0/E1/1 right items refs [1] wrong items refs [2]
  Q gh-0/I2/1 right items refs [2, 3] wrong items refs [3]
  Q gh-0/I3/1 right items refs [1, 2] wrong items refs [2]
  RIGHT ITEMS THAT ARE ANCHORS: references identical with and without the exclusion 8 different 6
  ```
  So 9 of 16 right items carry a cue that none of the 90 wrong items carries. For 8 of the 14 right items that are
  anchors, the exclusion changes nothing in the text. No row test fails: the check holds on span ids, not on what the
  reader reads.
- Read last, in the notes: mb-READ point 4 keeps the own-file anchor ("An anchor in the judged span's own file
  (another span) stays: at use pass 2 has it too"). What it does not say is that at training this cue falls only on
  right items (M13 point 1), while at use it falls on wrong spans of right files as well. The count form is not in the
  notes. The remedy is a reading of the design and is not chosen here.
- Class: **breaking**. The answer leaks into the training input, and the leak acts on the pipeline's final logits
  only.

### B2. The retriever's query prompt is quoted in the recipe and applied nowhere; the write path cannot apply it

- The recipe (`filefind/retriever/recipe.py` lines 16 and 47) quotes "Represent this query for searching relevant
  code: " for queries and none for spans, from U2. U2 did both: at training `enc([prompt + e['query'] ...])` through
  the model's own `m.tokenize` (`research-tree/build/improve/code/U2/trainlib.py` lines 109, 126), and at use
  `m.encode(..., prompt=PROMPTS[tag])` (`runbig/card/d2/dense.py` line 56).
- On `mb/land` nothing reads `query_prompt` (`grep -rn query_prompt --include=*.py`: only `recipe.py` lines 37 and 47).
  Training feeds the shard's ids as stored (`data.py` line 105, `retriever/train.py` lines 53-55). mb-ROWS writes those ids
  with one callable for the question and for every span (`rows/store.py` lines 115-117, `encode_tokens(r.text)`, then
  `encode_tokens(span_text...)`), and `r.text` is the bare question (`rows/prepare.py` line 166). A glue that passes
  the model's tokenizer as `encode_tokens`, the natural reading, trains on unprompted questions. It cannot add the
  prompt there without also prompting every span, which `reencode.py` (line 22) does not do at use. The same unchecked
  seam carries the special tokens and the cut: the trainer never compares the shard's ids with what `model.tokenize`
  gives for the same text at use.
- Run (probe `test_zz_probe_prompt.py`, scratch copy only, the retriever's fixture):
  ```
  SHARD QUESTION: 'Add mul The splitting helper stays in calc/util.py.'
  QUESTION TEXT : 'Add mul The splitting helper stays in calc/util.py.'
  STARTS WITH THE RECIPE'S PROMPT: False
  1 passed in 1.81s
  ```
  `test_loss_falls.py` trains on these ids and passes.
- Effect: the tuned retriever is trained on one input form and asked in another at use (the question vector of channel
  S, which a later unit writes). M13's refutation reads "the tuned retriever's share of right files inside the budget
  is below the untuned one's on validation", and when it fires the queue runs the publisher's loss as the retriever's
  next pass. A prompt mismatch can fire it with the corrected loss blameless: a wrong conclusion about the loss, and a
  card slot spent on it.
- The builder handed this back as open (mb-RETR notes, point 6): "the shard's question ids hold a prompt only if its
  caller's tokenizer adds one ... Who adds it is open". Who adds it stays open and is not decided here. What is new:
  the route that point names is not available, because the caller's tokenizer in `write_rows` is the same callable for
  the spans. So a reading of point 6 as written silently prompts every training span. A reading that skips it silently
  trains without the prompt.
- Class: **breaking** (silent; it would change the tuned shortlist the pipeline's readers read at 7:30, and M13's
  verdict on the corrected loss).

## For the end (one line each)

- E1. The collator's N is unguarded. Broken in the scratch copy: `data.py` line 181, `self.n_order` to
  `len(self.data)` (N read as the number of distinct examples). It shifts every in-batch correction by log(passes) on
  the spec's two-pass order, and passes all three row commands (`4 passed`, `1 passed`, `4 passed`). The only test of
  the collator's values (`test_no_false_negative_in_batch.py` line 64) uses a one-pass order, where both readings give
  the same number. The landed code is right; a hand-worked two-pass order would pin it. (The row-count reading,
  `logcount[i]` for `logcount[j]` at line 145, is caught: `2 failed, 2 passed`.)
- E2. mb-RETR's open point 5 is not free: the reading "the order drawn with M9's weights" breaks M13 point 2's
  correction. mb-ROWS' `weighted_order` with weights of one over the repository's question count puts a small
  repository's examples together, so a batch is not a uniform draw. Probe `test_zz_probe_weighted_order.py` (unit's
  functions, sizes 32, 256 and 2,048, b 64, 200 orders):
  `{'uniform': (0.021, 0.014), 'weighted': (0.099, 0.191)} uniform share expected 0.013`. The probe's batch is 19 %
  from its own repository against 1.4 %, and the mean corrected gradient's error is 0.099 against 0.021. The landed
  test draws batches uniformly, so it cannot see this.
- E3. The guard's converse is unguarded. Broken in the scratch copy: `data.py` line 99, the guard of the column's
  question (`b`) in place of the row's (`a`). This drops every same-repository in-batch span of another question from
  the softmax, and passes all three row commands (`4 passed`, `1 passed`, `4 passed`). No test asserts that such a span,
  outside the row's guard, stays in. The landed code is right.
- E4. "Half the examples with anchor facts" is mb-READ's open point 2 (the facts are cut before mb-ROWS draws `with_anchors`). New: every reader test, the C26 test included, reads rows with
  the anchor form for 100 % of the pipeline's questions (`tests/reader/conftest.py` lines 78-85). With such rows the
  "none" line that pass 1 reads at use was trained only on right items (B1: 1 right, 0 wrong with no reference).
- E5. The reader's step is exact but unguarded. Probe `test_zz_probe_accumulation.py` (SGD, rate 1, one step at global
  batch 4, the pipeline's 150 M shards): 2x2 and 4x1 micro-batches move the weights as 1x4 does, to a relative 1e-7,
  for both weight divisors. Broken in the scratch copy: `reader/train.py` line 75, the divisor from the first
  micro-batch only. All six row commands still pass (`4`, `4`, `3`, `1`, `1`, `3 passed`), while the probe then gives
  relative errors of 1.0 to 3.0. The "k micro-batches give the one global batch" of the docstring has no row test
  (mb-TRAIN's covers its own runtime only).
- E6. Neither trainer writes a checkpoint the library can open. The transformers Trainer saves a model that is not a
  `PreTrainedModel` as a raw state dict (transformers 5.24.0 `trainer.py` lines 4154-4165). Probe
  `test_zz_probe_checkpoint.py`: `FILES ['model.safetensors', 'optimizer.pt', 'rng_state.pth', 'scheduler.pt',
  'trainer_state.json', 'training_args.bin']`, keys `0.model.embeddings...`, and opening it as a model fails with
  `ValueError Unrecognized model ... Should have a model_type key in its config.json`. Nothing on `mb/land` loads one,
  yet the card plan runs C22 as its own job (`c1_reencode`, minutes 220-260) and M5 point 5 reads both readers at
  checkpoints. The failure is loud; the smoke test should open a checkpoint so it is not found on the pod.
- E7. C22 encodes per question store and ignores `content_hash` (`reencode.py` line 31). Every question's store holds
  its repository's spans, so the cost is spans x questions per repository, while MH 729-731 embeds "once per content".
  The 3:40-4:20 slot holds about 0.8 M encodings at CP's planning speed (84 a second x 4). `encode_spans` lets a caller
  encode by content; `reencode_store` as named does not.
- E8. The rest of "what the retriever hands the reader". At training the reader's S rank (facts line) and the order of
  spans inside a file (M5 point 1) come from the base encoder. At 7:30 they come from whatever vectors the caller
  passes, and neither unit says whether C22's tuned vectors feed them. Also `channel_ranks` drops scores of 0 or less,
  so where a tuned encoder gives negative cosines inside its top 200 the line reads "S none" (unmeasured).

## Checked and held (no entry)

- The reader's step at accumulation is exact as landed (E5's probe, 1e-7). `loss_is_scaled_for_ga`, which the reader's
  trainer sets, is a real attribute of transformers 5.24.0 (`trainer.py` lines 375 and 2111), so no second division
  by the accumulation steps happens.
- The retriever's recipe matches U2's record: rate 1e-5 (`swerank.frozen.json` cfg), batch 8, scale 20
  (`trainlib.py` lines 10 and 74).
- C22 re-encodes the same text the training spans were cut from (the store's `content`), with no prompt and at unit
  length.
- The 70-token cut of the facts line removed no ranks or votes on the fixture (0 of 91 pipeline items, 0 of 89 graph
  items). mb-READ point 19 already says real paths and more anchors will bite.
- The row-count reading of the in-batch correction is caught (E1).

## Counts

Statements broken: 4. Caught: 1 (the row-count correction). Not caught: 3 (E1 the collator's N, E3 the guard of the
column's question, E5 the reader's divisor from one micro-batch); in all three the landed code is right and the test
is missing. Probes with no statement changed: 7 (B1 two, B2, E2, E5, E6, and the cut). Breaking entries: 2 (B1, B2).
Every probe file and break lived in the scratch copy only; the scratch copy is removed below.

## Not checked

Nothing ran on a card, so bf16 with gradient caching on a GPU is not seen (the builder's processor probe only). The
real tokenizers and weights are not in the image: special tokens, the real pooling, the 76-token frame, and the
70-token cut on real paths are unchecked. Not run: resume from a checkpoint for either trainer's own data loader;
mb-RETR point 3 (a span reached by both samplers), numerically; the 0.6 B's template joins against the publisher's
whole-string tokenization; C44's `graph_family_order` beyond reading; C26 beyond its builder's tests and B1; the
weighted order's prefix and double weighting for the readers (mb-ROWS point 7, handed back).
DONE
