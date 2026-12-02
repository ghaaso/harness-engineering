# What is open (snapshot of 2 December 2026)

Written for the hand-over. Each point says which file it comes from. Links go from this folder. Bilal's word of
2 December (in [MODEL-BUILD-STATE.md](../../../research-tree/build/MODEL-BUILD-STATE.md), "His word of 2 Dec 2026, read
here at 20:42 UTC"): "We're going to tell you those decisions later." So the three decisions below are for him, and
no addendum has been written.

## A. Three design decisions that wait for his word

Source: the report's section "Three decisions waiting for his word"
([copy](../01-report/MODEL-BUILD-REPORT-2026-12-02.md), [original](../../../research-tree/build/MODEL-BUILD-REPORT-2026-12-02.md)).

1. **One graph comparison reads nothing as built.** The graph family is compared in arms, each switching one thing
   off. The arm "without the sampling correction" comes out identical to the plain model, because the sampling step
   takes every file. Its "refuted" verdict would then fire by construction. The rule for which files are sampled needs
   a decision. Until then that arm reads nothing. Where: the graph review's entry B3
   ([mb-GCOL-REVIEW.md](../../../research-tree/build/model-build/reviews/mb-GCOL-REVIEW.md), "B3"); the specification's block on sampling
   (M13) in [the copy](../02-design/BUILD-SPEC-HYPOTHESIS-2026-12-02.md).
2. **The pipeline's two-pass reading leaks the answer.** In the second pass the description of a right file can reveal
   that it is right. On the test set, 9 of 16 right items carry a cue that none of 90 wrong items carries. There are
   four possible remedies, each a design choice. Until one is chosen, the two-pass reading reads nothing. The
   single-pass pipeline and the graph family are not affected. Where: the retriever and reader review's entry B1
   ([mb-RETR-REVIEW.md](../../../research-tree/build/model-build/reviews/mb-RETR-REVIEW.md), "B1"); the smoke notes, "Handed back" point 2
   ([smoke/NOTES.md](../../../research-tree/build/model2/smoke/NOTES.md)).
3. **Two points that go with 2.** With one anchor nearly every candidate counts as "changed", so the budget alone
   decides what the second pass reads; and nothing is trained for the second pass (anchors come from the true answers
   in training but from the first pass in use). Where: points 15 and 18 of the reader's notes
   ([mb-READ-NOTES.md](../../../research-tree/build/model-handback/mb-READ-NOTES.md)).

## B. About 230 smaller points

The report says "about 230" ([report](../01-report/MODEL-BUILD-REPORT-2026-12-02.md)): the reviews' points marked for the
end, plus the settings the builders left as required values instead of guessing (examples the report gives: the
gradient divisor, the reading budgets, which chance level the shuffle test holds). They are meant to be settled together
in one design addendum, on Bilal's word. I did not count them; no file gives a count per file. Where they are:

- Each review's entries for the end of the work, in
  [research-tree/build/model-build/reviews/](../../../research-tree/build/model-build/reviews/):
  [mb-EVAL-REVIEW](../../../research-tree/build/model-build/reviews/mb-EVAL-REVIEW.md) (section "For the end"),
  [mb-FIX-REVIEW](../../../research-tree/build/model-build/reviews/mb-FIX-REVIEW.md) (entries "for the end", section 3),
  [mb-GCOL-REVIEW](../../../research-tree/build/model-build/reviews/mb-GCOL-REVIEW.md) ("For the end", one line each),
  [mb-RETR-REVIEW](../../../research-tree/build/model-build/reviews/mb-RETR-REVIEW.md) ("For the end", one line each),
  [mb-ROWS-REVIEW](../../../research-tree/build/model-build/reviews/mb-ROWS-REVIEW.md) ("For the end", one line each),
  [mb-TRAIN-REVIEW](../../../research-tree/build/model-build/reviews/mb-TRAIN-REVIEW.md) (section 3, "For the end").
- The section "Handed back" of each part's notes, in
  [research-tree/build/model-handback/](../../../research-tree/build/model-handback/): CALIB, CHAN, ENV, EVAL, FIX,
  FLOOR, GMODEL, GRAM, LABEL, MERGE, PARSE, POD, QUEST, READ, REPLAY, RETR, ROWS, SMOKE, STORES, TRAIN, one file
  each named `mb-<PART>-NOTES.md`. The graph columns' notes ([mb-GCOL-NOTES](../../../research-tree/build/model-handback/mb-GCOL-NOTES.md)) have no section by that name: read it whole.
- The smoke test's handed-back points (13 numbered) are in [smoke/NOTES.md](../../../research-tree/build/model2/smoke/NOTES.md). Among them: the
  noise floor measured on the stand-in is one question flipping, not the floor the evaluation rule needs, so the
  rule refuses to run until a real floor is measured on the real validation group; the shuffle test's pass depends on
  how many questions each repository has; the 30-minute checkpoint of trainer jobs was not exercised.
- One known gap in the parsers: the language `norg` (a note-taking grammar) does not load because the image's system
  library is too old; the other 370 of 371 load ([mb-GRAM-NOTES](../../../research-tree/build/model-handback/mb-GRAM-NOTES.md)).

## C. Downloads

**Measured on 2 Dec 2026, 21:00 UTC:** the intended retriever and both readers are already on Bilal's PC, each folder
holding exactly the bytes the build records for it. The report, the build's record and the smoke notes say they are not
on the PC; that is wrong, and no run has used them yet. None of them is in the repository.

1. **The intended retriever: `nomic-ai/CodeRankEmbed`**, from huggingface.co, MIT licence, 547,945,013 bytes, pinned
   to commit 3c4b60807d71f79b43f3c4363786d9493691f8b1. Bilal approved this download and 64 MB of libraries
   earlier in the build ("Yes, both", in the build's record). The environment part's notes
   ([mb-ENV-NOTES](../../../research-tree/build/model-handback/mb-ENV-NOTES.md), section "Weights") say it was fetched, that the weight file's hash equals the hub's, and that
   it sits in `C:/research-runs/model2/weights/CodeRankEmbed`. On Bilal's PC that folder holds 14 files of
   547,945,013 bytes in all, the size above (its weight file 546,938,168 bytes; not hashed again). The smoke notes
   ("Handed back" point 1) say it was not downloaded, and the card run used a smaller local model of the same
   architecture instead; so no run has used it yet. It is not in the repository. If you work on another machine, you
   fetch it (source and size above). The same notes record that the model's own code files are
   in the same repository and were not read beyond a search for other repositories; whoever loads it first must read
   them first, and run them only with the network off.
2. **The readers' weights.** Two readers: `Alibaba-NLP/gte-reranker-modernbert-base` (Apache-2.0, about 598 MB on the
   hub) and `Qwen/Qwen3-Reranker-0.6B` (Apache-2.0, about 1.19 GB). The build's facts file
   ([FRAMEWORKS.md](../../../research-tree/build/model-build/facts/FRAMEWORKS.md), the models table) and the build plan
   ([copy](../05-build-plan/MODEL-BUILD-ORCH.md), section 4) record copies on Bilal's PC in
   `C:/research-runs/2026-12-01-reader-speed/models/` (602,043,265 and 1,207,471,008 bytes); measured on 2 Dec 2026,
   both folders hold exactly those sizes (5 and 8 files). The report and the smoke notes say the readers' weights are
   not on the PC; no reader job ran on the card.
3. In any case the weights belong to the training machine, not to the repository. Per the rules of this build, any
   new download is named to Bilal with source and size first.

## D. Renting the RTX 6000 cards

Not done. Nothing was rented, no rented machine was reached, and the rental company's own skills were not read (pod
notes: [pod/NOTES.md](../../../research-tree/build/model2/pod/NOTES.md)). The plan is three cards for eight hours, more only if validation
scores are still rising when time ends ([comparison plan](../02-design/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md);
[the data contract's state](../03-data/DATA-CONTRACT-STATE.md)). The hourly cost goes to Bilal before anything is
created. The rule for the build: stop a pod, never delete it; the key is set by the session that rents, never written
down. Also not written: the pod's list of job commands and job facts ([pod/RUNBOOK.md](../../../research-tree/build/model2/pod/RUNBOOK.md)). The pod's own downloads (a base
image of 3,290,864,099 bytes, or the kit's environment on the volume) belong to the rental ([build plan](../05-build-plan/MODEL-BUILD-ORCH.md), section 4).

## E. Other gaps in the files

- How the base image `d2-embed-gpu:3` is made on a fresh machine: not in these files.
- Whether Player 1's fixture has the form the stand-in assumes: not known.
- What a graph run costs and how well either design finds files: not known. The only quality figures are the
  retriever's on the stand-in (75 % against 17 % untrained), which show the machinery works, not how well it finds files.
