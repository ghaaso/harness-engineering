# mb-READ notes (the readers; plan rows C23, C24, C25, C26, C44; spec M4, M5, M6, M8, M10, M13, M14)

Kept in this unit's own folder (not the copy's root). Written as the work went; the last line is written last.
Copy `C:/model-build/units/mb-READ`, branch `mb/u/mb-READ`, cut from `mb/land` at 5a7d4f9d. Scratch:
`C:/model-build/target-mb-READ/`. Tests through the lane, network off, `d2-embed-gpu:4`, one container at a time.

## Read before code (2 Dec 2026)

OVERRIDES.md; the five skills (reference text; property-based-testing with references/generating.md;
train-sentence-transformers SKILL.md, its scripts not run); MODEL-BUILD-UNIT.md; the row; the owner's words
(MODEL-BUILD-STATE.md head, 10:15, 15:15, about 15:27 UTC and the words after it to 16:48 UTC; DATA-CONTRACT-STATE.md);
LANDING-NOTES.md; MECHANISMS-NEURAL.md in full; spec "Names used here", M4, M5, M6, M8, M10, M13, M14, "What stays to be
measured", M9 point 3, M12 point 4; INVENTORY C23 to C26, C44; PD 24-27, 88, 118-119, 144, 255-256, 270-310, 407,
425-452, 545-577; facts/reader-cards.md; counts/count5.py; ORCH sections 4 and 11; the handed-back sections of mb-MERGE,
mb-TRAIN, mb-RETR and mb-ROWS (point 5 and its repair); the landed rows (content, draw, prepare, store, order),
retriever (train), train (shards), channels (common, e, g), stores (changes, links, build); from the image:
transformers 5.24.0's Trainer.training_step and get_batch_samples, sentence-transformers 6.3.0's CrossEncoder (its
causal-LM branch and LogitScore) and Transformer.forward.

## Progress (as the work went)
- test_facts_line_both_forms.py: 4 passed in 4.34s (the ties, the channel facts and both forms worked by hand; the
  pass stores each form cut). Left: the anchors, loss, decode, weights and loss-falls tests, broken copies, notes.
- test_anchors_exclude_judged_span.py: 4 passed in 8.25s (the pass's every item, a Hypothesis property over 300 drawn
  questions, the draw's wrong share over 2,000 draws, the disjoint pools). Left: loss, decode, weights, loss falls.
- test_loss_item_independence.py: 3 passed in 8.97s (the hand case; a Hypothesis property over 300 cases; both
  readers' items scored in a mixed-length batch equal to alone). On the way: the shards' meta sits under mb-TRAIN's
  "extra" key (fixed in shards.py); the property's total is float32 (tolerance made relative). Left: decode, weights,
  loss falls, broken copies.
- test_inputs_decode_same_content.py: 1 passed in 5.08s (every item of both list sources, both readers, decoded with
  each reader's own tokenizer and parsed back against frames written from the card and count5). Left: weights, loss
  falls, broken copies, notes.
- test_weights_used.py: 3 passed in 8.07s (a stand-in question's drawn rows at p 1/2 equal to them written twice, in
  loss and every gradient, both readers, all three divisors, and not the rows once; a question of weight 2 equal to it
  written twice under the two weight divisors). Left: loss falls with one recipe and two list sources, broken copies.
- test_loss_falls.py: 1 passed in 76.17s (one recipe and code; pipeline and graph lists x 150 M and 0.6 B toys; 160
  steps each: loss 34.8/38.0/12.9/13.1 -> 0.024/0.012/0.008/0.015; right-wrong score gap 0 -> 15.2/16.8/15.4/14.5).
  First run at 24 steps: the loss fell 34.8 -> 8.5 by a constant shift only (gap 0.02): too few steps for a random
  toy, so the passes went from 6 to 40 and the gap check kept. Left: broken copies, two-pass reading, notes.

## Checkpoint (window line reached after the six tests; written before the broken copies and the final run)

## What was built (`research-tree/build/model2/filefind/reader/`)

| file | what |
|---|---|
| `facts.py` | C25, M4, M5 point 3: `span_facts` (E named/frames, L and S ranks by M1's rank rule, P votes), `ties` (joint events and age of the last from the store's touches, merges excluded; directed link kinds from `stores.neighbors`), `render` in PD 288-289's order, `FactsLine` (forms anchor / start / none; `anchors_of` never holds the judged span), `facts_line_for`, `draw_anchors` (the truth, each anchor wrong with p 1/10 from the reader's wrong pool) |
| `templates.py` | C23, C24, M5 point 2: one (query, document) per item; the 150 M pair as count5 built it; the 0.6 B in the card's frame with count5's instruction; nothing cut; left padding for the causal reader |
| `shards.py` | CP 269-272: each reader's items pre-tokenized in mb-TRAIN's shard format; `ReaderCollator` (a micro-batch of questions; weights = question weight / p) |
| `loss.py` | M4 (b), M13 point 3, M9 point 3: `item_terms`, `WeightedYesNoLoss` (a loss class over the library's CrossEncoder), `divisor_of` (three readings, one must be named) |
| `recipe.py` | M6 point 2: `ReaderRecipe`, every value required (no recipe on file) |
| `train.py` | M14: the transformers Trainer directly (the library's trainer needs `datasets`), the global batch by accumulation with its divisor per step (`get_batch_samples`, `loss_is_scaled_for_ga`), constant rate after a linear warm-up, mb-TRAIN's status |
| `read.py` | C44, M10, M8 point 3: `score_items`, `file_scores` (best span), `graph_family_order` (the 16 in the reader's order, then the rest of the list) |

Models: sentence-transformers 6.3.0's CrossEncoder for both (its sequence-classification path for the 150 M; its
causal-LM path with LogitScore = logit(yes) - logit(no) for the 0.6 B), checked by hand on a tiny Qwen3.

## Handed back (open in the designs and the specification; each built as the text reads or as a required argument)

1. **The recipe of both readers** (M6 point 2). Neither card states one (facts/reader-cards.md: gte "fine-tuning: not
   shown"; Qwen3-Reranker "not stated on the card"); the papers are not on the PC and fetching is outside the unit.
   Every value of `ReaderRecipe` is required; the tests use a toy's.
2. **The sequence of the anchors draw and the cut** (mb-ROWS point 5). `question_rows` cuts each item's content with
   the caller's `facts_line` before it draws `with_anchors` (prepare.py: contents, then `item_draws`), so a facts line
   cannot follow the draw; the stored flag and the stored line can disagree. Not changed (mb-ROWS's file). The caller
   must pass the anchor form or the none form per question; who draws "half the examples with anchor facts" is open.
3. **The facts line's wording and formats**: the designs name the facts, not their words; built as `render` writes
   them (PD's order, per anchor file, whole days, 3 significant digits, ranks as M1's rule gives them). "Named" and
   "trace frame" taken per file. The anchors' order is the caller's (at use: by pass-1 score, not stated).
4. **"One wrong anchor in ten"** read as each anchor replaced with probability 1/10 (not an exact share, not added).
   An anchor in the judged span's own file (another span) stays: at use pass 2 has it too.
5. **The graph family and the two draws**: whether its items take the 1/2 anchors draw and the 15 % drop (mb-ROWS
   applies the drop to every item); built: the start form always written, the drop as stored.
6. **The divisor of the loss** (mb-TRAIN point 5): "questions", "question_weight" or "item_weight", required; whether
   M9's weights enter the loss as well as the order (mb-RETR point 5): `question_weight` is required per question.
7. **The global batch's unit** (questions or items; mb-TRAIN point 8): built as questions per step, micro-batches of a
   whole number of questions.
8. **The kind tag and the joins** ("[kind] question"; path, facts, code one per line): a rendering, the same for both.
9. **Two-pass reading with anchors and closure (C26) is not built**: the window ran out first. Open in any case: the
   closure's order "by tie strength" (rule not given), how pass 2 is trained (CP silent), the cut is mb-CALIB's cost
   cut on pass 1 (M12 point 4).
10. **The shards' fixed length** is the caller's (mb-TRAIN point 1); a longer item raises.
11. The toy tokenizers and models are stand-ins; the real tokenizers' token counts (the 76-token frame) are not
    checked here (not in the image).

Added by the second builder (C26, `passes.py`; points 1 to 11 above stay as they were, none decided):

12. **The anchors' cut** (point 9; M12 points 1 and 4): a required argument, `above_cut(span, pass-1 logit) -> bool`.
    M12 fixes the anchors "at the cost cut on pass 1" with the map fitted on pass 1's logits; not stated: with three
    actions, whether an anchor is a span whose body is sent or one sent as body or pointer (mb-CALIB's `SENT` has
    both), and at which C (1,900 or 10,200, M12 point 3).
13. **The order in which pass 2's inputs fill its tokens** (point 9; PD 529 "in order of tie strength", no rule): a
    required key over each input, which carries its ties (joint changes, age, link kinds) with every anchor file.
    Count 1 measured joint changes by class (five or more, two to four), nothing that ranks a link against a joint
    change, several anchors, or the age. Equal keys keep the base order: changed candidates in the list's order, then
    the joined files by path, each file's spans as `spans_of` gives them.
14. **How the changed candidates and the joined spans share pass 2's tokens**: not stated. Built: one order over both,
    the caller's key (13).
15. **What "changed" is, with the facts line as built**: the line writes each anchor even at no tie ("0 joint changes,
    links none", point 3's wording), so once one anchor other than itself exists every candidate's content changes.
    In a list of about 300 spans pass 2's inputs are then about all of them plus the joined spans, and its tokens
    (about 68 inputs of 700) decide what is read. PD 118 (pass 2 a quarter of pass 1's tokens) reads as if "changed"
    meant "tied to an anchor"; whether a zero tie is written, and so whether it is a change, is open.
16. **Which spans of a joined file are read**: a required argument, `spans_of(file)`. The frozen list takes a file's
    two best spans (M5 point 1); the closure's text does not say.
17. **Pass 2's tokens**: as the text reads, 48,000 for the 150 M (PD 565) and 16,000 for the 0.6 B (PD 118, written
    when the 0.6 B was the reader; PD 555-577 does not restate it); counted as the frozen list's budget is (each
    content's tokens on the 150 M measure, template tokens not counted) and filled as the longest prefix (merge/cut.py).
18. **How pass 2 is trained** (point 9; CP silent): nothing is trained for it here. It is the same reader (PD 118) with
    the anchor form, which half the training examples carry (M5 point 3). Two gaps stay: at training the anchors are
    the truth with noise, at use they are pass-1 predictions (PD 447 says so); and the joined files lie outside the
    frozen list, so no training item is a span the closure pulls in.
19. **The anchors' order in the line**: built as the list's order (point 3 left it to the caller). With several
    anchors the line is cut to what the path leaves of 70 tokens (rows.content), and one anchor's part is 7 to 11
    words, so the anchors after the first few are cut away, and with them the votes and ranks that follow them in PD
    288-289's order. Which anchors survive depends on this order.
20. **Nothing calls `two_pass` yet**. mb-EVAL's readings take span scores as given; who runs the two passes at
    checkpoints (CP 355) and at 7:30 is not in the units. The row's `tests` list does not name `test_two_pass.py`,
    so the landing check does not run it unless the row (not this unit's path) adds it.
21. At use an anchor's `right` is None (unknown); facts.py's comment on the field speaks of training only.
    facts.py is not changed.

## Broken copies (scratch `C:/model-build/target-mb-READ/broken`, one mutation at a time from a fresh copy, shown by diff, through the lane; the passing runs are the final run below)

```
== broken facts.py:
<         return tuple(a for a in self.refs if a.span_id != span_id)
>         return tuple(self.refs)
1 failed in 5.13s
== broken facts.py:
<         age = min(age_days(asked_at, t) for t in joint) if joint else None
>         age = max(age_days(asked_at, t) for t in joint) if joint else None
1 failed in 1.42s
== broken loss.py:
<         return item_terms(self.scores(features), labels, weights).sum() / divisor
>         s = self.scores(features); return item_terms(s - torch.logsumexp(s, 0), labels, weights).sum() / divisor
1 failed in 3.43s
== broken shards.py:
<         w = qw / np.asarray(rows["p"], dtype=np.float64)
>         w = qw
1 failed in 8.48s
== broken templates.py:
<         return [tok.cls_token_id] + _ids(tok, query) + [tok.sep_token_id] + _ids(tok, document) + [tok.sep_token_id]
>         return [tok.cls_token_id] + _ids(tok, query) + [tok.sep_token_id] + _ids(tok, document)[:40] + [tok.sep_token_id]
<                 + _ids(tok, document) + _ids(tok, QWEN_SUFFIX))
>                 + _ids(tok, document)[:40] + _ids(tok, QWEN_SUFFIX))
1 failed in 5.20s
== broken loss.py:
<         return out.float()
>         return out.float().detach().requires_grad_()
1 failed in 11.92s
```

## Final run: the row's six commands as written, MB_COPY=C:/model-build/units/mb-READ, on commit f21f5ccb (only NOTES.md uncommitted), through the lane, one container at a time

```
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/reader/test_facts_line_both_forms.py
4 passed in 2.99s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/reader/test_anchors_exclude_judged_span.py
4 passed in 5.72s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/reader/test_loss_item_independence.py
3 passed in 10.75s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/reader/test_loss_falls.py
1 passed in 70.82s (0:01:10)
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/reader/test_inputs_decode_same_content.py
1 passed in 5.71s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/reader/test_weights_used.py
3 passed in 10.57s
exit 0
```

No gate refused a call. No install, no download; every container `--rm`, network off. Not run: anything on the card.

DONE

## C26, second builder (2 Dec 2026)

Plan row C26 only, in the same copy and branch: `mb/land` brought in first (`git merge mb/land`: a fast-forward,
1d1a0ba9 to e7f65bbf, the repair of mb-GMODEL). Scratch: `C:/model-build/target-mb-READ/c26/`. Read for it: OVERRIDES.md,
the five skills (reference text), MODEL-BUILD-UNIT.md, the row, the owner's words (MODEL-BUILD-STATE.md head and his
words of 2 Dec to 16:48 UTC), LANDING-NOTES.md, these notes; INVENTORY C26; PD 20-30, 112-122, 268-310, 425-452,
522-533, 555-577; spec "Names used here", M4, M5, M12 in full; N 9.5 to 9.10, 12.7; CP 103-112, 203-209, 393-399;
notes/swerank-plus.md points 1-3; the landed facts.py, read.py, templates.py, rows/content.py, rows/prepare.py,
merge/cut.py, stores (links, changes), channels/g.py, calib/costs.py (head).

### Progress (as the work went)
- test_two_pass.py: 9 passed in 3.51s (the hand-worked case: anchors, closure, lines, what pass 2 reads, the caller's
  order; the budget for both readers; a Hypothesis oracle over 300 stores; missing inputs). First run: 2 failed, the
  stand-in reader keyed on the uncut code (pass 2 reads the code as cut): the test's table fixed. Left: broken copies,
  the row's tests on the committed state, the rest of this section.
- Broken copies done (five, below); all failed on their invariant's test. Left: the row's six commands and
  test_two_pass.py on the committed state, the rest of this section.

### Broken copies (scratch `C:/model-build/target-mb-READ/c26/broken`, a fresh copy of model2 from HEAD 79fd18a8 for each, one mutation in passes.py shown by diff, test_two_pass.py through the lane; the passing run is the final run below)

```
== broken passes.py (1 anchors without the caller's cut):
<         up = above_cut(s, pass1[s])
>         up = bool(pass1[s] > 0)
FAILED ...::test_anchors_are_pass_ones_above_the_cut_and_pass_two_never_moves_them (and 5 more)
6 failed, 3 passed in 4.58s
== broken passes.py (2 the closure reads a link in one direction only):
<         for k in DIRECTED:
>         for k in DIRECTED[::2]:
FAILED ...::test_the_closure_joins_exactly_the_files_tied_to_an_anchor
FAILED ...::test_the_closure_is_the_files_whose_line_would_show_a_tie (and 4 more)
6 failed, 3 passed in 4.90s
== broken passes.py (3 the line written against the anchors' files, the judged span not taken out):
<     line = facts_line_for(con, {s: facts[s] for s in reading}, "anchor", anchors, asked_at)
>     line = facts_line_for(con, {s: facts[s] for s in reading}, "anchor", [Anchor("", a.file, None) for a in anchors], asked_at)
FAILED ...::test_pass_two_reads_lines_relative_to_the_anchors_never_its_own (and 6 more)
7 failed, 2 passed in 4.56s
== broken passes.py (4 pass 2 reads every candidate again):
<     base = [s for s in cands if c2[s] != c1[s]] + new
>     base = list(cands) + new
FAILED ...::test_pass_two_reads_what_is_new_or_changed_and_the_rest_keep_pass_one (and 4 more)
5 failed, 4 passed in 4.54s
== broken passes.py (5 a greedy fill past the first input that does not fit):
<             break
>             continue
FAILED ...::test_pass_two_fills_the_readers_tokens_as_the_longest_prefix[150m]
FAILED ...::test_pass_two_fills_the_readers_tokens_as_the_longest_prefix[0.6b]
2 failed, 7 passed in 4.12s
```
- The row's six commands and test_two_pass.py passed through the lane on 72092a20 (below). Left: this section's end.

### What was built (C26)

| file | what |
|---|---|
| `passes.py` | `two_pass`: pass 1 reads every candidate with the line without references; the anchors are the candidates above the caller's cut on their pass-1 logits, in the list's order, fixed (no third pass); `closure`: the store's files tied to an anchor's file by an event (merges excluded) or a directed link, either direction (facts.ties' own ties), less the candidates' files and paths not in the tree; every line, old and joined, rewritten in the anchor form (a span never its own anchor) and cut as mb-ROWS cuts it; pass 2 reads the new and the changed (cut content differs from pass 1's) as the longest prefix in the caller's order within `PASS2_TOKENS` (48,000 for "150m", PD 565; 16,000 for "0.6b", PD 118); a final logit is pass 2's where it read, else pass 1's; joined spans left out are listed. `TwoPass` returns pass 1's logits (mb-CALIB's map for the anchors), the anchors, the joined files, the inputs with their ties and tokens, what was read and left out, the unchanged, the tokens and the final logits. Required: the cut, `spans_of`, the order (points 12, 13, 16); a missing input raises `PassError`. |
| `tests/reader/test_two_pass.py` | one test per invariant on a hand-worked store (worked in its docstring): the anchors at the cut on pass 1 and unmoved by pass 2 (two reader calls); the closure exactly c.py and f.py (not the merge's e.py, not g.py tied to a non-anchor, not the candidate b.py); the lines read in pass 2, word for word; what pass 2 reads and the final logits; the caller's order; the budget for both readers on 110 partners and a small last file (104 inputs, 47,632 tokens; 34, 15,572; the small file never read past the first that does not fit); a Hypothesis oracle over 300 random stores (the closure equals the files with a non-zero `facts.ties` tie to an anchor file); missing inputs raise. |

Changes to the landed unit: none (no landed file changed; `__init__.py` already named `passes`).

### Final run: the row's six commands as written (MB_COPY=C:/model-build/units/mb-READ) and the C26 test, through the lane, one container at a time, on commit 72092a20 (after it only this file changed)

```
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/reader/test_facts_line_both_forms.py
4 passed in 2.47s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/reader/test_anchors_exclude_judged_span.py
4 passed in 3.77s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/reader/test_loss_item_independence.py
3 passed in 8.96s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/reader/test_loss_falls.py
1 passed in 42.29s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/reader/test_inputs_decode_same_content.py
1 passed in 3.07s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/reader/test_weights_used.py
3 passed in 6.01s
exit 0
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/reader/test_two_pass.py
9 passed in 3.32s
exit 0
```

No gate refused a call. No install, no download; every container `--rm`, network off. Not run: anything on the card;
the two passes with a trained reader or real tokenizers (toy stand-ins only, point 11).

DONE

## Follow-through of 2 Dec (mb-ROWS' second repair)

`tests/reader/conftest.py` line 97: `encode_question=tok.encode,` added before `encode_tokens=tok.encode` (mb-ROWS' repair for B2 of the review of mb-RETR made it a required argument; 8 of these tests stopped with a TypeError); one callable for both, so the reader's rows are as before; nothing else changed; `mb/land` brought in first (`git merge mb/land`, a fast-forward to b98e03eb), commit 715a1551.
On 715a1551 (nothing uncommitted), through the lane, one container at a time, network off: the row's six commands as written (MB_COPY=C:/model-build/units/mb-READ) then the C26 test printed 4 passed in 3.08s, 4 passed in 4.62s, 3 passed in 10.05s, 1 passed in 52.36s, 1 passed in 3.36s, 3 passed in 6.34s, 9 passed in 3.77s; each exit 0; no container left; no gate refused a call.

DONE
