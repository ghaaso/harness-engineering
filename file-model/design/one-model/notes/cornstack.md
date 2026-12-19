# Suresh, Reddy, Xu et al., "CoRNStack: High-Quality Contrastive Data for Better Code Retrieval and Reranking" (arXiv 2412.01007, version 3 of March 2025)

**What was read.** All of it: sections 1 to 5, the limitations, appendices A.1 to A.7, from the arXiv HTML. Several
tables lost their numbers in the extraction (7, 8, 10, 11, 12); their text was read. The reference list was not read.
Why: it is "the code-ranking data work behind recent code retrievers" named in the brief: the data and training recipe
of the retriever SweRank starts from (CodeRankEmbed) and of its first listwise code reader. The question it answers for
us: what makes a small code retriever transfer, the data or the model.

## The mechanism

- **Pairs from code itself.** From the de-duplicated Stack v2: (docstring, function) pairs, English text, code that
  parses; long texts kept on purpose, because issues are long (section 2.1). Six languages, Python made half the data;
  21 M examples after filtering (table 1, footnote 3).
- **Dual consistency filter.** A pretrained embedder ranks every function against each docstring; a pair is kept only
  if its own function is in the top k = 2 and the similarity is above 0.7 (section 2.2, footnote 5). A model judging
  10 K sampled pairs found 77.1 % correct after filtering against 52.9 % for the raw Stack v2 (table 2).
- **Hard negatives, sampled not picked.** Offline: drop any candidate negative whose similarity to the query is above
  0.95 of the positive's (taken as a likely false negative). Online: sample negatives with a softmax over their
  similarities, with the temperature lowered during training so that negatives get harder (a curriculum) (sections
  2.3, 3.1, footnote 6).
- **Retriever.** A bi-encoder with shared weights, 137 M parameters, started from a text-retrieval encoder with an
  8,192-token context; InfoNCE over in-batch positives and 15 hard negatives each; three epochs (sections 3.1, 4.1.1).
- **Reader.** A 7 B code model trained as a listwise reranker (emit candidate numbers in order) on 250 K windows of 3 to
  10 candidates, shuffled, ordered by a 32 B teacher model (sections 3.2, 4.2.1, appendix A.7).

## What it can do

- **Data quality moves a small model further than size does.** The ablation on a tenth of the data (table 4): no filter
  56.7 on CodeSearchNet, filter alone 63.3, filter plus hard negatives 71.4 to 72.3, plus the curriculum 72.7. Each
  step is a data or sampling step, not an architecture step.
- **A text-retrieval starting point helps a code retriever.** Started from text encoders, the gain from tuning was far
  larger than from a code encoder, and the text-started models ended higher (appendix A.3, table 9). Read as
  mechanism: ranking skill learned on web query-document pairs carries to code; the code-specific part is learned
  from the pairs.
- **Retrieve functions for issue text zero-shot**, though trained only on docstring pairs: on SWE-Bench-Lite the
  137 M retriever's function-level top-10 is higher than every other embedder's in table 6, and the 7 B reader on its
  top 100 lifts file and function levels further (section 4.3.2). The reader's gain comes from reading candidates
  together; the paper's two examples are files the path-based method chose by name ("fields" because the issue said
  "formfield") where the content said otherwise (figure 2).

## What it cannot do, with the counterexample

1. **Learn mappings that its filter removes.** As in SweRank, only pairs a pretrained embedder already ranked in its
   top 2 are kept. A docstring that describes what a function is for rather than what its words say ("retry flaky
   uploads" over a function that sleeps and loops) is the kind of pair the filter drops, and those are the pairs an
   issue-to-cause mapping needs.
2. **Know the docstring-to-function task is the issue-to-file task.** A docstring describes its own function in the
   function's own vocabulary; an issue describes a symptom elsewhere. The training pairs contain no symptom-to-cause
   step; the zero-shot issue result shows the skill carries partly, not that it covers the hop.
3. **Separate recall from skill on popular repositories.** The authors themselves suggest that a large model's file
   choice on SWE-Bench-Lite may come from "having been exposed to the codebases during training" and that a retrieval
   model could do relatively better on private repositories, and leave that untested (section 4.3.2). The Stack v2 is
   the same public code; their own limitation says only exact matches with evaluation sets were removed, "additional
   semantic filtering is needed" (limitations).
4. **Be cheap in its reader.** A 7 B listwise reader over the top 100 in windows of 10 with stride 5 is about 19
   passes of a 16,800-token context per query (section 4.2.1; my count from window and stride). On our 12 GB card
   that is a quantised model and seconds to tens of seconds per question.
5. **Use anything but text.** No paths as a channel, no history, no links.

## What it means for the decisions

- **Start the first-stage encoder from a retrieval-trained encoder (text or code), then tune on our task pairs.** The
  base model should already rank; our data supplies the code and question kinds.
- **The negatives are a decision of their own**: hard, from the same repository, sampled with a curriculum, with a
  guard against false negatives. For our task a false negative is common (a file that had to change and did not in
  this pull request, or that changed in the next one), so the guard matters more than for docstrings.
- **Filter labels, not questions.** The consistency filter cleans noisy positives by dropping the hard cases. Our data
  has a different noise (incidental files of a fix: tests, lock files, formatting) that can be removed by rules on the
  label side, keeping every question.
- **A listwise reader is a distillation target, not a requirement**: CoRNStack trains its reader from a 32 B teacher's
  orderings. The same recipe can teach a small cross-encoder from a large reader's scores, which is how the reading
  skill could be brought within our use budget.
