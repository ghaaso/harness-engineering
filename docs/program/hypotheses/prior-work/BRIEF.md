# Brief: has this work already been published? (2026-11-30)

Deliverable: docs/program/hypotheses/PRIOR-WORK-2026-11-30.md (the coordinator joins your files into it).

## The owner's words (they outrank this brief)

> "I also want to see that whether someone else has already done and tried and published this, so we don't end up
> repeating someone else's work. That's It's not about like copying them and just checking whether we're doing
> repetitive work or not. I need you to like spawn Sonnet helpers that get it done quick and fast, no token wastage.
> This isn't that big of a job. So yeah, we need to look at if this is done. If this is done, then we'll look at
> something else and work on the bottlenecks, etc."
>
> "I was also considering using graph transformers in this somehow, that they may help because they like use the
> pros of the graph of the transformers and the graphs together, a hybrid model or something."

## What "this" is, in plain technical terms

A learned ranker that, given a question about a software repository at a moment in time, ranks every file of that
repository by how likely the answer needs it. Three kinds of question, one model:

1. **A change in progress**: one changed file (with its diff), or the first commit of a pull request, asks for the
   other files the same change will touch (co-change prediction, change propagation, "files you forgot to change").
2. **A task text**: an issue as first written asks for the files its fix touches (issue or bug localization at file
   level).
3. **An error text** (a message or stack trace) asks for the files of its fix.

Data side: trained across hundreds to a thousand-plus public repositories drawn at random (stratified, with known
inclusion probabilities) from a list of all active public repositories; whole repositories held out for the test;
a strict time cut so no input contains a fact from after the question's moment, and a test period after the
training cut-off of any pretrained part (against memorisation); results read per repository and for cold start
(repositories with little history).

Model side, two designs: (A) exact features per (question, file) pair (decayed and size-weighted counts of earlier
joint changes, typed code links such as imports, references and tests over one and two steps, random-walk reach,
name and text matches, embedding similarity), ranked by gradient-boosted trees, then a fine-tuned cross-encoder
re-reads the question with each of the top files. (B) a small graph network rooted at the question: propagation
from the question's own files along typed, directed links, with past commits as nodes and a gate per commit that
reads what the commit was about (in the family of the labeling trick, SEAL and NBFNet), then a cross-encoder on the
top sixteen. The owner also asks about a graph transformer hybrid (local message passing plus global attention,
as in GraphGPS, Graphormer or Exphormer) for this.

## Your job

Find whether published work (papers, preprints, theses, tools or benchmarks, roughly 2004 to 2026) already does
your area, and how close it comes. For each close work, answer in one or two lines each:

- Which question it answers (of the three above, or another).
- Whether it trains across repositories and tests on whole repositories it never saw.
- Whether it controls time (no later facts in inputs; test after a pretrained model's cut-off).
- Which mechanism it uses (counts, trees, graph network, graph transformer, language model, agent).
- What it does NOT do that we plan to do.

Then one verdict line: **done before / partly done / not found**, and the one or two works closest to ours.

Do not copy result tables or rank works by their reported scores; one short line on what each was tested on is
enough. Quote at most one short sentence per work, in quotation marks, with its link.

## Rules

- **Privacy:** search with generic technical words only. Never put a project name, a repository name, a file path,
  a person's name or anything from this repository into a search or a request.
- **Quick and cheap:** WebSearch in "standard" mode; at most about 15 searches and 8 page fetches; prefer abstract
  pages (arxiv.org/abs, ACM or IEEE abstract pages, Semantic Scholar). Stop once the verdict is clear. Do not
  download PDFs. Keep every tool call short.
- The web fetch tool returns a short summary of a page, not the page: say "from the abstract" or "from a summary"
  for what you report, and never invent a title, author, year or link. If unsure a work exists, leave it out.
- Write only your one output file, at most about 80 lines, then reply with its verdict line only.
