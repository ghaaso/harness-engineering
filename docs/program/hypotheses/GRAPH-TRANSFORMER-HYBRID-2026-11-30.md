# Hypothesis: model B as a question-rooted graph transformer hybrid (2026-11-30)

Asked by the owner on 2026-11-30: aim for the graph transformer form that could give the best results and can be
used, hybrids included; adding GREPO as a baseline alone does not move the work. Derived from the learning notes
(`docs/program/learning/MECHANISMS-NEURAL.md` sections 9 to 12), the model hypothesis of 2026-11-26, its search
record (thought `A2.a.3`) and the prior-work check (`PRIOR-WORK-2026-11-30.md`). Nothing was built or run.

## The answer

Model B's three message-passing layers are replaced by a small hybrid transformer that works on one question at a
time. Its tokens are the question, the shortlist of candidate files (about 200) and the recent commits that touched
them. Each layer does two things: a sum along typed links (keeps counts exactly) and attention between all tokens,
whose score adds a learned term read from the exact relation between the two tokens (links, joint-change sums,
distance from the question). Positions come from the question: each token is marked by how it relates to the
question's own files, with random-walk reach from them. Each candidate's score is the untrained baseline plus a
learned correction. Model A (trees plus reader) is unchanged and stays the reference; the bridge arm compares them.

## Why this form, step by step

1. **The question must be inside the model, not paired at the end.** A model that builds one vector per file and
   pairs it with the question cannot prefer between two files with the same surroundings (notes 9.7, 9.8). Our
   knowledge-graph embeddings and graph network with a pair head failed exactly so. Marking tokens relative to the
   question is the remedy that carries to new repositories (9.10, "marking the root"). GREPO's ablation of its
   anchor marks tests the same idea.
2. **Counts must not pass only through softmax.** Softmax attention is a weighted mean, and a mean cannot count
   (9.5). Our strongest signal is a count. So the counts enter in three places that keep them: the token's own
   columns, the additive bias between two tokens, and a sum along typed links in every layer. This is what the
   earlier search held against thought `A2.a.3`; this form answers it.
3. **The graph enters through the attention bias.** A transformer has three places for a graph: tokens, positions
   and the attention score; edge kinds fit only in the score (12.7). The bias reads the typed, directed relation of
   each pair, so "A imports B" and "B imports A" stay different.
4. **Attention between all tokens adds the one thing neither model has: right files lifting each other.** A change
   touches a set of files that belong together (a source file and its test, a model and its migration). Trees score
   each file alone. Message passing reaches another candidate only along a short chain of links. Attention gives one
   step between any two candidates, with or without a link, scored by content and by their relation (11.3).
5. **Attention over a shortlist is cheap; over a repository it is not.** Cost grows with the square of the tokens
   (12.1, 12.3): about 200 to 300 tokens per question is small, a repository of thousands of files plus commits is
   not. The shortlist is already in the design (both models), so the cost problem that most graph transformer
   variants were built to solve does not arise here.
6. **Positions must carry to unseen repositories.** Laplacian eigenvectors are ambiguous in sign and basis and tied
   to one graph (10.3, 10.6). Random-walk reach has no such ambiguity (10.4) and, started from the question's files,
   is relative to the question. Both are already computed in the exact record (M1, M6).
7. **Each past commit weighed by what it was about** (M3) becomes attention from the question token to commit
   tokens that carry the commit's text, size and age relative to the question; the exact decayed sums stay in the
   bias, so nothing is lost when attention is spread thin.
8. **It cannot fall below counting.** The score is the baseline plus a correction (M7); with the correction at zero
   it is counting itself.

## The graph transformer forms weighed

| Form | What it does well for us | Why it is not the choice |
|---|---|---|
| Message passing only (model B as it stood) | Cheap; sums keep counts | Two candidates relate only along a short chain of links; depth is limited (8.4, 11) |
| Hybrid of message passing and global attention with generic positions (GPS as usually set up; GREPO) | Long reach in one step | Positions not relative to the question; mid-table in GREPO's own test, behind attention along edges |
| Global attention made cheap for whole graphs (sparse, expander, linear kernels) | Scales to the whole repository | Solves a size problem the shortlist removes; whole-graph attention over-loads (11.1) and loses the question |
| Hierarchical or patch transformers (12.4) | Short routes on huge graphs | The partition is a heuristic choice; not needed at a few hundred tokens |
| A language model reading the graph as text or soft tokens | Deep reading of content | Slow per question; amounts in words are not exact (thought `A2.c.3`); the tuned reader on the top sixteen keeps its useful part |
| Temporal graph transformers over event streams | Order of events | In our record they ranked by how often a file changes at all; here events are tokens beside exact sums |
| **Question-rooted hybrid with relational attention bias (chosen)** | Question inside the model, exact counts kept, right files lift each other, cheap on a shortlist, positions that transfer | Sees nothing outside the shortlist; cannot add information the data lacks |

## What it predicts, and what would show it wrong

- **Right files lift each other:** removing only the bias between candidates (keeping the bias from the question)
  lowers the score on questions with three or more right files, most where right files are linked to each other.
  If no per-repository validation score moves, the set mechanism adds nothing and model B returns to message passing.
- **It leads model A where files belong together:** against trees on the same columns, the hybrid leads on changes
  with several right files and not on single-file ones. If it trails everywhere, the trees stay the model.
- **Counts must sit in the bias:** with content-only attention (bias removed), it falls toward or below counting on
  the change question. If it does not, the bias is not where its strength comes from.
- **It transfers:** the lead holds on unseen repositories after the cut-off, read per repository.

## Limits, said first

- It cannot see a right file the first stage left out. The share of right files inside the shortlist (count 6 of
  the model hypothesis) caps it, as it caps GREPO.
- It cannot add information. On the old data (three repositories, file lists only, commit messages as task words)
  it would meet the same ceiling as every model before it.
- The size of a few hundred tokens, three layers and a width of at most 256 follows the model hypothesis (M12),
  not a measurement of this form.

## Likelihood of a large gain, and what decides it before any card hour (added the same day)

The owner asked whether this is likely to give amazing results before card time is spent on it.

- **Against a large gain.** (1) Our record: four model families on the same information (knowledge-graph
  embeddings, a graph network in 22 settings, time-ordered graph models, trees) all ended within about 0.015 of
  counting; the one result past the line came from new information (the change's own diff text). (2) GREPO, read
  in full: six graph architectures trained the same way ended within about 2 points of each other at Hit@10
  (35.3 to 37.7 average), and the graph transformer GPS was the lowest of the six at Hit@10 and Hit@20; what
  separated them from an untrained language-model baseline (22.6) was training with question anchors, which models
  A and B both have. (3) In ranking from tabular features, sets of candidates read by attention have rarely moved far
  past well-tuned boosted trees (general experience, no figure quoted). (4) Right files with no history and no link
  (30, 66 and 21 % by repository) give structure nothing to pass along; only content reaches them, and the reader
  already reads content.
- **For a gain.** Letting right files lift each other is a mechanism the trees do not have. It can only act on
  changes with three or more files whose right files are tied to each other, not to the starting file alone.
- **Estimate (reasoned, not measured):** about 1 in 20 that the hybrid alone gives a large gain over model A; about
  1 in 3 a small, real gain on multi-file changes; otherwise no measurable gain.
- **What settles it without a card:** two counts on the repositories we already have, on processors: (a) the share
  of right files tied by a link or by earlier joint change to another right file other than the starting file,
  which bounds what the set mechanism can add; (b) the share of right files inside the first stage's top 200,
  which bounds what any second stage can add. If (a) is too small for the comparison's intervals to see, the hybrid
  takes no card slot and model B stays as message passing, or is dropped for model A.
- **Card hours, if it earns a slot:** it takes model B's slot, not a new one.

## The two counts, run the same day (measured; `hybrid-counts/COUNTS-2026-11-30.md`)

- **(a) is not small.** 86 to 95 % of right files are tied to another right file; 18 to 50 % to another right file but
  not to the starting file. If every right file outside the trees' top 10 that is tied to a right file inside it were
  lifted, P@10 would rise by at most +0.13, +0.08 and +0.05 (FixFlow, clinic, zulip): several times any gain recorded.
- **But the visible signal is weak.** A file tied to some top-10 file is right only 1.7 to 2.7 times as often as other
  files, among 140 to 965 tied files per question. Whether the strength of the tie and content pick out the 2 to 4
  right ones is not shown by the counts.
- **(b)** The trees' top 200 holds 99, 85 and 79 % of right files on the change question and 97 to 99 % on the
  issue question (old task words, which overstate it).
- **Next, on the processor before any card:** a second pass of the trees with columns read from the first pass's top
  files (pseudo-relevance feedback). If the trees gain, the mechanism is real and the hybrid is its learned form for
  model B's slot; if not, the hybrid's one advantage is unlikely to show. Needs the owner's word (training).

## How it is used

Trained on the rented cards with the rest of model B. In use: the first stage ranks every file, the hybrid re-scores
the shortlist in one pass (a few hundred tokens, three layers) on the 12 GB card, and the tuned reader reads the top
sixteen. No language model is needed for the main ranking.

## The trees test, run the same day (measured; `hybrid-counts/PRF-SCORING-2026-11-30.md`)

The trees were given a second pass with four columns read from their own top 10 (joint changes, imports and folders
shared with those files, and a weighted joint-change sum), first pass cross-fitted so nothing leaked. Pooled P@10 on
the 260 tuning commits fell from 0.1376 to 0.1352 (-0.0024, interval -0.0043 to -0.0005); right files with no joint
change with the starting file did not gain pooled (-0.006, interval holding 0), though zulip alone gained +0.033 there.
By the rule fixed before the run: no lift. The columns were checked to reproduce the counts exactly. **The hybrid gets
no card slot on this evidence.** Model B stays message passing or is dropped for model A; the card hours go to model A
on the new data. Not tested: the learned weighting itself, content similarity to the top files, new data.
