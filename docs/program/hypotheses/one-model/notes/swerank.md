# Reddy, Suresh, Doo et al., "SweRank: Software Issue Localization with Code Ranking" (arXiv 2505.07849, version 2 of April 2026)

**What was read.** All of it: sections 1 to 6 and appendices A to I, from the arXiv HTML. The figures came through only
as captions; several appendix tables lost their numbers in the extraction (B, C's table 8, F's table 11, G's table 12),
their text was read. The reference list was not read. Why: the closest published form of the coordinating session's
proposal (one trained retriever plus one trained reader, text in, code locations out, across many repositories).

## The mechanism

- **The question:** an issue's text as first posted (bug report or feature request), mean 383 tokens (section 3,
  figure 3). Nothing else: no history, no diff, no error text as a separate input (an issue may contain a trace).
- **The unit ranked is the function.** A file's score is the best score of any function in it (section 5.1, "maximum
  score of any function contained within that file"): the MaxP pooling of the lecture notes (T 2.6).
- **Data (SweLoc).** Repositories of the top 11,000 Python packages, at least 80 % Python, the test benchmarks'
  repositories removed, near-duplicates removed: 3,387 repositories. Pull requests that close a linked issue and touch
  tests: 67,341 (issue, snapshot at the pull request's base commit) pairs. Every function the pull request modified is
  a positive, one training example each (section 3.1, 3.2).
- **Consistency filtering.** A pretrained code embedder (CodeRankEmbed) ranks all functions of the repository against
  the issue; an example is kept only if its positive is in that embedder's top 20 (K = 20). Without filtering,
  fine-tuning made the model worse than before tuning; with K = 20 best among the values tried (section 3.3, 5.3.1,
  figure 5a).
- **Hard negatives.** The 15 functions most similar to the issue by the same embedder, not modified by the pull request
  (section 3.3); a second round of mining with the once-tuned model helps further and random negatives help least
  (appendix E).
- **Retriever:** a bi-encoder (137 M parameters, from an encoder with an 8,192-token context; or 7 B), InfoNCE loss with
  in-batch positives of other queries and the hard negatives as the denominator (section 4.1, eq. 1); an instruction
  prefix on the query (appendix A.1). Trained two epochs on 8 cards (small), one epoch (large).
- **Reranker:** a listwise language model (7 B or 32 B). Input: the issue and 10 candidate functions with numbers;
  output: the numbers in order. Only the positive's number as the first output is trained (eq. 2), because the order
  among negatives is unknown. Pre-tuned on text listwise reranking first so it can emit a list; candidates shuffled
  against position bias; candidates cut at 1,024 tokens each, 16,348 in all, the issue truncated if too long
  (section 4.2, appendix A.2). 16 cards.

## What it can do (the paper's own measurements, read as mechanism)

- **Rank across repositories it was not trained on.** The test repositories were removed from training (section 3.1).
  So the question-to-code mapping learned from 3,387 repositories carries to other repositories in the same language
  and ecosystem. This is the strongest published evidence that a text-in, code-out ranker transfers between
  repositories. It does not test transfer away from popular Python packages (appendix F reads nine other languages on
  234 tasks and reports that the tuned models gain there too).
- **Be cheap in its first stage.** Function vectors are computed once per snapshot; at use only the issue is encoded
  (section 5.3.3). A 137 M model after tuning reached the region of a 7 B untuned one (table 1; read as: task data
  moved a small model further than size did).
- **Gain from task data at every size tried**; a weaker starting model gained more (table 3); even 5 % of the data gave
  a large part of the gain (figure 5b).
- **Need dimension, not depth.** Shrinking the vector from 1,024 to 64 numbers cost about 15 points of Acc@10 after
  tuning (appendix D, table 10); depth beyond 28 layers gave little (table 9).
- **The reranker adds most where words do not match**: the paper reports its gains are largest in the low lexical
  overlap and low semantic similarity buckets (section 5.3.6) and on issues touching two or three functions (5.3.5).
  Mechanism: joint reading of issue and code (T 2.3) sees relations a single vector compressed away.

## What it cannot do, with the counterexample

1. **It learns only what text similarity could already find.** The consistency filter keeps an example only if a
   pretrained embedder already ranked its positive in the top 20 of the repository. Every training example is therefore
   one where the fix's location is textually close to the issue. Counterexample: an issue "the export button does
   nothing on large reports" whose fix is in a timeout constant of a job runner: the embedder ranks it far down, the
   example is dropped, and the model is never trained on that kind of mapping. The paper's own breakdown agrees: accuracy
   falls with lexical and semantic overlap (5.3.6, figures 7, 8). The filter's necessity (no filter made the model
   worse) is itself a fact about the labels: about a pull request's modified functions, many are not what the issue is
   about (tests, refactors, incidental edits), so the raw labels are noisy.
2. **One vector per function, fixed before the question.** The retriever has the limit of every bi-encoder (T 3.1,
   BEIR item 3): a function's vector cannot depend on the question. The reranker repairs this only inside its window.
3. **No history, no structure.** Nothing about which files change together, what the issue's neighbours were, or code
   links. A file that must change because another changed (a caller, a test, a registry) is found only if its own text
   resembles the issue. Counterexample: the second and third files of a multi-file fix; the paper reports accuracy
   "degrades as the number of modified functions increases" and is single-digit above five (5.3.5).
4. **The reader is not cheap at our scale.** The 7 B reranker: 12.5 s per issue on an 80 GB card and about 78,000 prompt
   tokens per issue (appendix G, tables 12, 13). That is about a third of the agent it is compared with; for our purpose
   (save a coding agent its search tokens and time) a reader of that size on every question is near the cost it is
   meant to save. On our 12 GB card a 7 B reader runs only quantised, slower.
5. **The test set is public and old.** SWE-Bench-Lite and LocBench issues are from popular repositories whose code and
   fixes are likely in every pretrained model's corpus; no reading after a pretraining cut-off is reported. What part of
   the result is recall of public fixes is not separable in the paper.
6. **Labels are "all modified functions of a pull request"** and the metric is "all of them in the top k" (section 5.1).
   Files added by the fix cannot be positives (they did not exist at the base commit); the paper drops examples whose
   patch modified no existing function.

## What it means for the decisions

- **The issue question has a published, transferable form: tuned bi-encoder plus tuned joint reader.** Our record's
  earlier null (a tuned SweRank-Small and a 7 B reader did not beat our trees) was on commit messages that name a right
  file a third of the time and on three repositories; it does not refute this form on real issue text.
- **Data is the decision that moved results most in this paper**: task-specific pairs, filtered, with hard negatives
  from the same repository, mined twice. For us: our training data for the issue question should be (first-posted
  issue, files of the linked fix) across many repositories, with hard negatives from the same snapshot. The filter
  should not be copied as it is (point 1): it trades the hard cases for clean labels. A filter on the label side (drop
  test files, generated files, formatting-only edits from the positives; keep the example) removes noise without
  removing the cases text cannot find.
- **The reader's cost is a design constraint, not a footnote.** A 7 B listwise reader is a third of an agent's tokens.
  Our reader must be small (a cross-encoder of a few hundred million parameters reading question and file chunk
  pairs), or must run only when the first stage is unsure.
- **History and structure are absent, not refuted.** SweRank shows the text part transfers; it says nothing on whether
  history adds on top, because it never had it.
