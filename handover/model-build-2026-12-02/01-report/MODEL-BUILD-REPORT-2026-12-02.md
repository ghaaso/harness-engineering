# The model build: the report to the owner (2 Dec 2026, 20:28 UTC)

Written by the eleventh top session (98c249c2) when the last part landed. Plain words, as he reads it; the page shown
to him is built from this file. The facts behind each line: `research-tree/build/MODEL-BUILD-STATE.md`, the sections
of the ninth to the eleventh top sessions.

## The answer

The model build is finished. All 21 parts are built, tested and joined on one line, and the last check, a short
training run on his graphics card, worked: training stops and resumes exactly, and the retriever learns. Nothing runs
now. The build used about 607 M of the 745 M tokens.

Before the rented cards, three design decisions need his word. Until they are made, the parts they touch give no
reading; everything else is ready.

## What was built

- The data side: the test repository, the replay of its history without leaks, the labels, the questions, the stores,
  the channels and the rows the models read.
- The two model families: the graph family (the main model, the larger form and six comparison arms) and the pipeline
  (a retriever that shortlists files, then a reader that judges them).
- The trainer, the plan for the run on the rented machine, calibration and evaluation.
- The smoke test that ran the whole path on his card.

Every part has its own tests, and each important rule was shown to fail on a deliberately broken copy before it was
trusted.

## What the run on his card showed

- **Stop and resume works.** The retriever was stopped halfway and resumed; its weights ended exactly equal to an
  unbroken run.
- **The retriever learns.** On the small test set it put the right file first 75 % of the time, against 17 % before
  training. Trained on shuffled answers it fell to 40 %, the level that guessing from past answers gives, which is what
  a model learning the real signal should do.
- **The graph models run** (at most 1.2 GB of card memory each) but on stand-in questions, so they show the machinery
  works, not how well they find files. Two runs of the same graph job are not identical on the card unless a
  deterministic setting is on (about 10 % slower); the rented run should use it or allow a small tolerance.
- **Not run on the card:** the reader (its weights are not on this PC) and the two-pass reading (held by decision 2).
  The retriever ran on a smaller model of the same architecture, because the intended one (about 548 MB) is not on
  this PC.

## Three decisions waiting for his word

1. **One graph comparison is empty as built.** The arm "without the sampling correction" comes out identical to the
   plain model, because the sampling step takes every file; its "refuted" verdict would fire by construction. The rule
   for which files are sampled needs a decision. Until then that arm reads nothing.
2. **The pipeline's two-pass reading leaks the answer.** In the second pass, the description of a right file can reveal
   that it is right: on the test set, 9 of 16 right items carry a cue that none of 90 wrong items carries. There are
   four possible remedies, each a design choice. Until then the two-pass reading reads nothing; the single-pass pipeline
   and the graph family are not affected.
3. **Two points that go with 2.** With one anchor, nearly every candidate counts as changed, so the budget alone
   decides what the second pass reads; and nothing is trained for the second pass (anchors come from the true answers in
   training but from the first pass in use).

## Smaller open points

About 230: the reviews' points for the end and the settings the builders left as required values instead of guessing
(for example the gradient divisor, the reading budgets, which chance level the shuffle test holds). They are settled
together in one design addendum, on his word.

## What needs his word next

- The design addendum: one document that settles the three decisions and the open settings, shown to him to approve.
- Downloading the intended retriever model (about 548 MB) and the reader models' weights, with source and size named
  first.
- Renting the RTX 6000 cards, with the hourly cost stated before anything is created.

## Tokens

The build: about 607 M of the 745 M cap. The smoke test alone used 22 M against a limit of 8 M; that limit came from
simpler parts, and its real cost is now measured.
