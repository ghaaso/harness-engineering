# mb-ROWS notes (the rows written once; plan rows C64, C19, C60; spec M1, M4, M5, M8, M9, M11, M13)

Kept in this unit's own folder (not the copy's root). Written as the work went; the last line is written last.
Copy `C:/model-build/units/mb-ROWS`, branch `mb/u/mb-ROWS`, cut from `mb/land` at 3f57d33c. Scratch:
`C:/model-build/target-mb-ROWS/`. Tests through the lane, network off, `d2-embed-gpu:4`, one container at a time.

## Read before code (2 Dec 2026)

OVERRIDES.md; the four skills (reference text only; property-based-testing with references/generating.md);
MODEL-BUILD-UNIT.md; the row; the owner's words (MODEL-BUILD-STATE.md head, his word of 10:15 UTC, the seventh top
session's entry; DATA-CONTRACT-STATE.md); LANDING-NOTES.md; MECHANISMS-DATA.md in full (its last section, 9.4: for a
label at time t only rows dated before t are read, "temporal sampling directly during data loading"); spec "Names used
here", M13, M5, M9, M4, M11, M1, M8 (choice and units), "Changes to the unit list", "What stays to be measured";
INVENTORY A rows C19, C60, C64 and part B; CP 263-290; MH 590-614, 726-737, 812-816; DC section 4 and checks;
PD 433-442, 564-570; F1.r1 lines 20-34; the handed-back sections of mb-CHAN, mb-GCOL, mb-LABEL (with "What mb-ROWS
must pass"); the landed code this builds on (labels, first_stage/stage.py, stores, replay, channels H, L, S and
common, train/shards.py and its notes, the stand-in's history).

## Progress (as the work went)
- test_time_cut_stored_rows.py: 4 passed in 2.61s. Left: the other four test files, broken copies, notes.
- test_no_negative_from_named_files.py: 8 passed in 4.72s. Left: probabilities, shards, orders, broken copies.
- test_sampled_rows_probability.py: 6 passed in 2.95s. Left: shards, orders, broken copies.
- test_shard_roundtrip.py: 6 passed in 3.23s (the edge rule was changed once on the way to the empirical quantile:
  interpolated edges gave 87 codes to a flag column). Left: orders, broken copies, notes.
- test_example_orders_weights.py: 4 passed in 1.41s. Left: broken copies, the row's five commands, notes, marker.

## What was built (`research-tree/build/model2/filefind/rows/`)

| file | what |
|---|---|
| `guard.py` | M13 points 1 and 6. `guard(question, labels, group, later=, gap_days=)`: right files (mb-LABEL `right`, path at base), the patch's files (both sides of each `diff --git`), incidental files (`masked`), and on `train` only the files changed in one later event with a right file within `[asked_at, asked_at + gap_days]`; any other group handed later history or a gap raises. `later_history(head_replay, base_replay)`: the non-merge commits reachable from the repository's head and not from the base |
| `draw.py` | `draw_uniform` (k of n without replacement, each with k/n; a pool of k or fewer whole, p 1); `retriever_pool` (top 50 BM25, top 50 encoder, best span of the top 20 change partners, each once, then no span of a guarded file); `retriever_examples` (one per right span, 7 drawn, each with its p); `positive_counts`; `reader_items` (all right spans of the list, then 12 drawn from the list's spans after the guard, p 12/size or 1); `linear_rows` (mb-GCOL's `select_rows` with the guard's files; an index column rides through it so every row keeps its file); `best_spans` (M5 point 1's order inside a file) |
| `timecut.py` | `cut_replay` (only commits dated before `asked_at`, by committer time; the shas cut are returned and stored); `commit_tokens` (M11 point 1: up to 99 events touching two or more start or listed files, by the sum of the canonical weight over them, ties by sha); `leak_check` (stored commit facts against git: reachable from the base, dated before the moment, the stored date git's) |
| `content.py` | M5 point 2: `cut_content` (question 200, path then facts 70, code 430 tokens, by the 150 M tokenizer's offsets, a required argument); `item_draws` (`with_anchors` per question with 1/2, `facts_dropped` per item with 0.15, PD 439-441) |
| `order.py` | M5 point 3 and M9 point 3: `weighted_order` (successive draw proportional to the weight, by Efraimidis-Spirakis keys), `example_orders` (two passes from one seed), `train_orders(questions, counts, repos, group, seed)` (mb-LABEL's call as its notes give it: the group's questions, `training_questions`, `training_weights`), `write_orders` / `read_orders` (pass, position, question, kind, weight, kind total, loss weight; the seed in the file) |
| `codes.py` | M1 "Forms": 8-bit codes, 0 for a missing value, 1..255 bins; `fit_edges` on the training group's rows (empirical quantiles at k/255), `encode` |
| `store.py` | `write_rows` / `read_rows`: `questions`, `retriever`, `reader`, `linear`, `tokens` (Parquet, zstd) and two shard sets in mb-TRAIN's format (`retriever/`: question, positive and drawn spans' token ids padded to the caller's fixed lengths, each drawn span's log probability; `linear/`: the codes, offset, label, pi, question index). Written once: a non-empty directory raises |
| `prepare.py` | the pass: `prepare_repository` (questions in time order: replay at the base, the cut, the store from the cut replay, mb-LABEL's carry, the right spans, the guard; the head replayed once for the training group) and `question_rows(prep, RowInputs, rng)`; what other units own is a required field of `RowInputs` (encoder vectors, H's starts, the reader's list, the facts line, the 150 M offsets, mb-GCOL's question table, the linear order, the start sets). A question with no pair writes no training rows (M8 point 1) |

Tests in `research-tree/build/model2/tests/rows/` (conftest: the stand-in passed once through `prepare_repository`,
`question_rows` and `write_rows`, with stand-ins for what later units own, named in its docstring).

## The row's five commands, as written (MB_COPY=C:/model-build/units/mb-ROWS, through the lane), commit 88e2f296

```
== test_time_cut_stored_rows          4 passed in 2.69s   exit 0
== test_no_negative_from_named_files  8 passed in 5.08s   exit 0
== test_sampled_rows_probability      6 passed in 2.62s   exit 0
== test_shard_roundtrip               6 passed in 3.37s   exit 0
== test_example_orders_weights        4 passed in 1.30s   exit 0
```
After the last change (no training rows for a question with no pair) the folder ran again: `28 passed in 7.73s`;
the final run of the five commands on the committed tree is below, at the end.

## Broken copies (scratch `C:/model-build/target-mb-ROWS/broken`, one mutation at a time, shown by diff, then restored)

```
time cut        cut_replay keeps every commit                          1 failed, 3 passed   (0, []) != (2, [...])
guard           Guard.files without the later-history set              3 failed, 5 passed   README.md, calc/fmt.py
probability     a drawn row stored with 1/n in place of k/n            5 failed, 1 passed
probability     the first k taken in place of a uniform draw           3 failed, 3 passed   (inclusion rates)
shard           codes with searchsorted side="left" (one bin off)      2 failed, 4 passed
shard           the negatives' tokens written in reverse order         1 failed, 5 passed
orders          a uniform order (weights ignored)                      1 failed, 3 passed   0.159 off 2/3
orders          the first order written as the second                  1 failed, 3 passed
```
The guard's stored-row test first passed on the broken copy (it read only the stored guard, which the break also
changed); it now reads the hand-worked sets as well and fails there too.

## Handed back (open in the designs and the specification; each built as the text literally reads, or as a required
argument, and named here)

1. **The time cut against M1's clamp.** Built: commits with committer time at or after `asked_at` are cut from the
   replay before the question's store and rows are made (CP 286-287, MH M10: the cut where rows are written; C60: no
   stored fact dated at or after the moment), and the shas cut are stored. M1 says an event's age is "never below
   zero", which keeps such commits at age 0; mb-STORES and mb-GCOL clamp. So in rows the clamp never applies, and at
   use a skewed commit enters unless the pipeline calls the same `cut_replay`. A commit's date is its committer time;
   the contract's visibility is `landed_at` (DC section 4), which git does not hold. Under check 2 nothing is cut but
   clock skew (the stand-in cuts nothing; I3/1 moved back cuts r1x and r2x).
2. **The guard's later history.** Built: non-merge commits reachable from `repos.head_commit` and not from the base;
   window closed at both ends; date by committer time; paths as the later event touches them (no rename tracking from
   the base to that event); "right file" is M8's rankable right file, so partners of added or created-between files are
   not guarded; commits only on unmerged branches (the stand-in's s1, s2) are not read.
3. **The retriever's pool.** "After point 1" built on the pool as formed (tops from the full rankings, then guarded
   spans out, so the pool can shrink); the other reading takes the tops among unguarded spans. A pool of 7 or fewer is
   taken whole with p 1 (7/size is above 1 there); an empty pool gives an example with no drawn span. The best span
   of a change partner: M5 point 1's order inside a file (its exact-name step is not wired: the question's named
   symbols are not passed). H's starts are the caller's (mb-CHAN point 1); partners top 20 by H's weight, ties by path.
4. **The in-batch correction's count.** `positive_count` is per span id within the set written (one pass). The count
   over the whole example order, the batch size, and a key that includes the repository (span ids are paths and can
   repeat across repositories and base commits) are mb-RETR's to fix.
5. **Readers' draws and content.** The list is an input (mb-MERGE's frozen list; for the graph family the 16 files'
   two best spans, M4). "Half the examples with anchor facts" built as a draw per question with 1/2, not an exact
   half; "the facts line dropped in 15 %" as a draw per item; what an anchor is and the one wrong anchor in ten are
   mb-READ's facts line, not built. "About 70" built as 70, path first, the facts line in what is left; the cut is a
   prefix by the tokenizer's character offsets; the 150 M tokenizer is not in the image (an input).
6. **Codes.** The edge rule is not given: built as equal-frequency edges, the empirical quantile at k/255 (every edge a
   training value); code 0 for a value that does not exist; beyond the training range the end bin. What value a code
   stands for when a stage reads it, and which rows fit the edges (the rows as written after sampling, as the fixture
   does, or every candidate row of the training questions) are open.
7. **The order's weights.** "Drawn with M9's weights" built as successive drawing proportional to the question's
   training weight (`tw.weight`), not the loss weight (weight over its kind's total; the two differ when kind totals
   differ). Both are written. The 0.6 B reads a prefix: a prefix of such an order has inclusion probabilities with no
   closed form, and with a weighted loss the weights act twice on it; whether and how a prefix is weighted back is open.
8. **Fixed lengths and tokenizers of the retriever shard** (mb-TRAIN point 1): required arguments; a longer sequence
   raises (no truncation). The retriever's tokenizer is an input.
9. **The hybrid's token inputs (M11), in part.** Built: the question token row, the file tokens (the linear order's
   top 200 with the start weight per kind) and the commit tokens (score = number of start or listed files touched x
   the canonical kernel; start weights not in the sum, "the canonical weight" read literally). Not built: the 19
   relations among tokens, the attention bias's pair features (link kinds both ways, joint-change sums in M1's forms,
   distance up to 3 links with its flag, start kinds and offset), the per-repository relation constants, the vectors.
   CP 245 builds the bias on the card; whether the card computes these from the stores or mb-ROWS writes them is open.
   Left for the window, not decided.
10. **Rows of the other groups.** `question_rows` draws for any group; M13 draws for trained stages, and the lists of
    `valid`, `calib`, `test` are read whole (mb-EVAL). Which rows mb-ROWS writes for those groups and for `merge_fit`
    is not stated.
11. **"Every example is marked by" the pretrained cut-off** (MH 595-597; INVENTORY C60): not built; the models'
    cut-offs are not stated (`test_from` waits for them).
12. **Cost.** Each question is replayed and stored from git; the head once per training repository. Not measured on a
    large repository (M13's count first: rows per question, the disk).

No gate refused a call. No install, no download; every container `--rm`, network off, one at a time.

## Final run: the row's five commands as written, on commit 73880445 (nothing uncommitted), through the lane

```
== test_time_cut_stored_rows          4 passed in 2.81s   exit 0
== test_no_negative_from_named_files  8 passed in 4.66s   exit 0
== test_sampled_rows_probability      6 passed in 2.55s   exit 0
== test_shard_roundtrip               6 passed in 3.20s   exit 0
== test_example_orders_weights        4 passed in 1.46s   exit 0
docker ps -a --filter ancestor=d2-embed-gpu:4: 0 left
```
Left on disk for the end: `C:/model-build/target-mb-ROWS/` (the lane script and the broken copy, about 2 MB): remove.
Marked ready after this commit: `C:/model-build/units/_ready/mb-ROWS` (empty).

DONE

## Repair of 2 Dec (review entry B2: the graph family's reader items took their positives only among the spans read)

The one repair round for B2 of `research-tree/build/model-build/reviews/mb-ROWS-REVIEW.md`. Copy
`C:/model-build/units/mb-ROWS`, branch `mb/u/mb-ROWS`: `mb/land` (f2b043ff) merged in first (a fast-forward: this
unit's commits were already on it), then the repair and its tests (2f97afa6). Nothing else of the review is repaired.

What B2 found: `reader_items` took both the positives and the wrong spans from one list. For the graph family that
list is the 16 files' two best spans, so a right span that is not among its file's two best was never a positive (the
review's run: a#3, a.py's third span, gave `[('b#1', 0), ('b#2', 0)]`).

What M4 settles, and what is built from it: the training items are "all right spans of the 16 files and 12 wrong
spans drawn from the spans read, each with its probability kept and weighted back (M13)". The right spans are
mb-LABEL's (the question's `right_spans`, of its rankable right files); "of the 16 files" is a right span whose file is
one of them, read or not, each with p 1; the spans read are each file's two best (M5's cut, the caller's); the wrong
pool is the spans read that are not right and not of a guarded file (M13 point 1), 12 drawn with p 12 / its size (all,
p 1, if 12 or fewer). Nothing in it was left open, so nothing about it is handed back.
- `draw.py`: `graph_reader_items(question_id, files, spans_read, span_file, right_spans, banned_files, rng)` is the
  graph family's draw; a span read of a file outside `files` raises (the two inputs are not one list's). `reader_items`
  is the pipeline's (M5 point 3) and keeps its rule, its order and its use of the rng; both share `_reader_draw`.
- `prepare.py`: `RowInputs.reader_files`, required like every field: None for the pipeline's list; for the graph
  family the 16 files of its frozen list, with `reader_list` the spans read. `question_rows` calls the one or the other.
- Point 5 changed: it took "the 16 files' two best spans" as the graph family's one list, for its positives and its
  wrong spans alike. Now the graph family hands two inputs: the 16 files (`reader_files`, whose right spans are the
  positives) and the spans read (`reader_list`, the wrong spans' pool). The rest of point 5 stands.

The tests added, in `tests/rows/test_sampled_rows_probability.py` (a file of the row's commands, so the landing runs
them; the row file is not one of this unit's paths); the conftest's pipeline inputs say `reader_files=None`:
- `test_graph_reader_items_take_every_right_span_of_the_16_files`: the review's case and a 16-file case, worked by hand
  in its docstring (a#3 the right file's third span: items a#3 p 1, b#1 and b#2 p 1; with 16 files, 32 spans read and a
  right file z.py outside them: a#3 alone positive, 12 of 30 wrong ones each p 0.4, never an unread span).
- `test_graph_reader_rows_through_the_pass`: a stand-in question through `question_rows` with its right files and the
  next files of the linear order, up to 16, none of its right spans among the spans read: every right span of the files is
  a positive with p 1; the wrong ones come from the spans read.

Failing on the landed code, then passing (`d2-embed-gpu:4`, network off, through the lane, one container at a time):
```
(the landed draw.py and prepare.py, the new tests in)
E   ImportError: cannot import name 'graph_reader_items' from 'filefind.rows.draw'
1 error in 1.07s                                       (the graph family had no draw of its own)

(scratch copy of the repair, the landed rule put back in graph_reader_items, one line, shown by diff:
 positives = [s for s in read if s in set(right)])
E         At index 0 diff: ('b#1', 'b.py', 0, 1.0) != ('a#3', 'a.py', 1, 1.0)
E         Right contains one more item: ('b#2', 'b.py', 0, 1.0)
E       AssertionError: assert [] == [('calc/cli.p...1-8', 1, 1.0)]
FAILED ...::test_graph_reader_items_take_every_right_span_of_the_16_files
FAILED ...::test_graph_reader_rows_through_the_pass
2 failed, 6 passed in 4.09s

(scratch copy of the repair, question_rows ignoring reader_files: `elif True:`, shown by diff)
FAILED ...::test_graph_reader_rows_through_the_pass
1 failed, 7 passed in 4.45s

(the repair) the rows folder: 30 passed in 12.92s

(the row's five commands as written, MB_COPY=C:/model-build/units/mb-ROWS, on 2f97afa6, nothing uncommitted)
== test_time_cut_stored_rows          4 passed in 5.81s   exit 0
== test_no_negative_from_named_files  8 passed in 7.98s   exit 0
== test_sampled_rows_probability      8 passed in 5.64s   exit 0
== test_shard_roundtrip               6 passed in 4.25s   exit 0
== test_example_orders_weights        4 passed in 2.26s   exit 0
docker ps -a --filter ancestor=d2-embed-gpu:4: 0 left
```
The commit after 2f97afa6 adds only this section.

Seen, not changed, handed back (not in B2): the pipeline's call keeps the landed reading of M5 point 3, "all right
spans of the list" as the right spans among the list's spans. M5 point 1 makes that list files, each with its two best
spans, the same shape as M4's, where M4 says "all right spans of the 16 files"; read the same way, a pipeline question
whose right span is not among its file's two best would gain that positive. Which reading M5 means is not chosen here.

No gate refused a call. No install, no download. Scratch `C:/model-build/target-mb-ROWS/` (the lane script, the five
commands, the broken copy, about 2 MB): remove at the end. Window and tokens of this round were not counted by it.

DONE

## Second repair of 2 Dec (entry B2 of the review of mb-RETR)

The one repair round for B2 of `research-tree/build/model-build/reviews/mb-RETR-REVIEW.md` (the review of mb-RETR with
mb-READ). Copy `C:/model-build/units/mb-ROWS`, branch `mb/u/mb-ROWS`: `mb/land` (170246bf) merged in first (a
fast-forward), then the repair and its tests (24ad68c3). Nothing else of the review is repaired.

What B2 found: the retriever's recipe quotes U2's query prompt for questions and none for spans. U2 joined the prompt
before the question and tokenized the whole with the model's tokenizer at training, and gave the same prompt to the
model's encode at use; spans never had one. `write_rows` encoded the question and every span with one callable
(`encode_tokens`, `store.py` lines 115 to 117 as landed), so no caller could prompt the question without prompting
every span.

What is built:
- `store.py`: `write_rows(..., encode_question, encode_tokens, ...)`, two required keyword arguments, no default. The
  question's ids are `encode_question(question text)`; each span's (the positive and every drawn one) are
  `encode_tokens(span text)`. A write without `encode_question` raises (TypeError, before anything is written). Every
  other row is the same: the five tables, the spans' ids, lengths and draws, the linear shard.
- `tests/rows/conftest.py`: `run_pass` gives `tok.encode` to both, the question unprompted as before, so its rows and
  those of `tests/retriever` (which takes its shard from `run_pass`) are unchanged.
- Point 8 changed: the retriever's tokenizer is now two inputs, the question's and the spans'. The rest of it stands.

What a caller must pass (which unit's code is that caller stays open, mb-RETR's point 6; not decided here):
- `encode_question`: the question in the form the model is asked in at use. For U2's recipe: the recipe's prompt
  ("Represent this query for searching relevant code: ") joined before the question text, then the same model's own
  tokenizer; channel S's question vector at use must get the same prompt.
- `encode_tokens`: that tokenizer, plain, for every span (U2's spans had no prompt; `reencode.py` gives none at use).
- A recipe with no query prompt passes the same plain tokenizer to both.
- Not repaired (not this unit's seam): B2's line that the trainer never compares the shard's ids with what the
  model's tokenize gives at use (special tokens, the cut). Both encoders stay the caller's.

The reader: its rows (`reader.parquet`: question, path, facts and code as text) go through neither encoder and are
unchanged. But mb-READ's test conftest (`tests/reader/conftest.py`, lines 96 to 98) calls `write_rows` without
`encode_question`, so once this lands its two fixtures raise. Run on the repair before its commit (the same files as
24ad68c3): `E   TypeError: write_rows() missing 1 required keyword-only argument: 'encode_question'` (8 times),
`17 passed, 8 errors in 10.21s`. That file is mb-READ's, not this unit's: handed back. The one change it needs is
`encode_question=tok.encode,` before `encode_tokens=tok.encode`, the same callable for both, so its rows stay byte for
byte what they were. Shown in a scratch copy of the repair with only that line changed (shown by diff):
`25 passed in 58.10s`, the review's baseline count (4, 4, 3, 1, 1, 3 and C26's 9).

The tests added, in `tests/rows/test_shard_roundtrip.py` (a file of the row's commands, so the landing runs them):
- `test_a_prompted_question_encoder_reaches_the_question_ids_and_no_span`: the pass's rows written again with the
  question's encoder the word tokenizer of U2's prompt joined before the question, and the spans' the plain one. The
  first example worked by hand: the review's question "Add mul The splitting helper stays in calc/util.py.", 7 prompt
  words then 8 question words, 15 ids decoding to the prompt then the question. Every example's question ids are that
  encoder's ids; no span (positive or drawn) begins with the prompt's ids; every other row (five tables, the spans'
  ids, lengths and draws, the linear shard) equals the unprompted pass's.
- `test_a_write_without_a_question_encoder_raises`: TypeError, and nothing written.

Failing on the landed code, then passing (`d2-embed-gpu:4`, network off, through the lane, one container at a time;
scratch copies under `C:/model-build/target-mb-ROWS/b2r/`):
```
(the landed store.py and conftest, the new test file in)
E   TypeError: write_rows() got an unexpected keyword argument 'encode_question'
E   Failed: DID NOT RAISE TypeError
FAILED ...::test_a_prompted_question_encoder_reaches_the_question_ids_and_no_span
FAILED ...::test_a_write_without_a_question_encoder_raises
FAILED ...::test_two_writes_of_one_pass_are_equal_and_a_second_write_is_refused   (its call now names encode_question)
3 failed, 5 passed in 2.72s

(scratch copy of the repair, the question encoded with the spans' encoder as landed, one line, shown by diff:
 rq.append(encode_tokens(r.text)))
E   assert 8 == 15
FAILED ...::test_a_prompted_question_encoder_reaches_the_question_ids_and_no_span
1 failed, 7 passed in 2.74s

(scratch copy of the repair, the positive encoded with the question's encoder, one line, shown by diff)
E   assert not True                                          (a span begins with the prompt's ids)
FAILED ...::test_a_prompted_question_encoder_reaches_the_question_ids_and_no_span
1 failed, 7 passed in 2.65s

(the repair) test_shard_roundtrip.py: 8 passed in 2.90s; tests/retriever (its shard from run_pass): 9 passed in 31.03s

(the row's five commands as written, MB_COPY=C:/model-build/units/mb-ROWS, on 24ad68c3, nothing uncommitted)
== test_time_cut_stored_rows          4 passed in 2.20s   exit 0
== test_no_negative_from_named_files  8 passed in 4.23s   exit 0
== test_sampled_rows_probability      8 passed in 2.24s   exit 0
== test_shard_roundtrip               8 passed in 2.69s   exit 0
== test_example_orders_weights        4 passed in 1.35s   exit 0
docker ps -a --filter ancestor=d2-embed-gpu:4: 0 left
```
The commit after 24ad68c3 adds only this section.

No gate refused a call. No install, no download. Scratch `C:/model-build/target-mb-ROWS/b2r/` (the landed, two broken
and one reader copies, about 7 MB), with the rest of `C:/model-build/target-mb-ROWS/`: remove at the end.

DONE
