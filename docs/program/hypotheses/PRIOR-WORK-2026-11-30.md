# Has our file-prediction work been published already? (2026-11-30)

The owner's question (his words in `prior-work/BRIEF.md`): has someone already done and published what the data
and model hypotheses plan, so that we do not repeat it; and would a graph transformer hybrid help.

Method: three Sonnet search helpers, about 20 web searches and 9 abstract fetches in all (their files:
`prior-work/in/H1.md`, `H2.md`, `H3.md`, all from abstracts or summaries). The one work that could change the
verdict, GREPO, was then read in its own full text (arXiv HTML) by the coordinating session.

## Verdict

**Partly done, not repeated.** Each question has published neighbours, and one of them (GREPO) does the issue
question with graph networks trained across repositories and tested on repositories left out. The whole was not
found: one ranker for a change, an issue text and an error text; trained on a random sample of many repositories
with known inclusion probabilities; whole repositories held out with a strict time cut and a reading after the
cut-off of any pretrained part; exact history counts and typed code links read by trees and a tuned reader;
propagation from the question over past commits as nodes, each gated by what the commit was about; cold-start and
per-repository readings.

## The closest work, read in full: GREPO (arXiv 2602.13921, February 2026)

From its own text:
- Question: issue to code locations (our question 2 only). 86 Python repositories, 47,294 bug-fixing tasks.
- Graph: directories, files, classes and functions; contain, call, inherit and version links; one snapshot per
  commit along the main line.
- Input text: the issue's title and first post only; later comments and pull-request text are excluded as leaks.
- Split: issues split in time inside each repository (80 % train, 20 % test); trained on all 86 together; a
  zero-shot reading on 9 repositories left out of training; more training repositories helped the zero-shot score.
- Query-relative marks: "anchor" nodes from a text retriever and from past commits (recently and jointly edited
  code), with an ablation that removes the anchor labels. This is the labeling-trick idea of our model B.
- Models: GCN, GIN, GraphSAGE, GAT, GATv2 and the graph transformer GPS, against an agent and two retrieval
  baselines. By the paper's average rank, GATv2 and GAT (attention along edges) come first and second; **GPS, the
  graph transformer, is mid-table (average rank 6.0)**.
- A right node outside the extracted subgraph cannot be recovered: the same limit as our frozen shortlist.
- Not in it: the change question, the error question, exact counts read by trees, a tuned reader, a random sample
  of repositories, cold start; a reading after the pretrained parts' cut-off was not checked.

## Other neighbours (from abstracts or summaries)

- **A change, the other files it will touch:** association rules over history (Ying, Murphy et al.; Zimmermann et
  al., 2004), per repository; a learning-to-rank co-change ranker at pull-request level over 150 Java projects
  (arXiv 2411.19099; split not stated); cross-project build co-change prediction, build files only (SANER 2015);
  incomplete-change detection by similarity (arXiv 2609.37045) and a dataset of real incomplete changes (arXiv
  2609.34317). No graph network or graph transformer for this question was found.
- **An issue text, the files of the fix:** trained retriever plus reranker across many repositories (SWERank,
  arXiv 2505.07849; SWERank+, 2512.20482); cross-project bug localization (arXiv 2610.17578, 13 projects; BLAZE,
  2407.17631); older learning-to-rank with version history, within one project (Ye et al.; DNNLOC, 2017); graph
  plus language-model agents with no training across repositories (LocAgent 2503.09089, CoSIL 2503.22424,
  RepoGraph 2410.14684, GraphLocator 2512.22469).
- **An error text, the files of the fix:** a learned crash-trace to file model on one company's code base
  (Scaffle, ISSTA 2020); crash-report file ranking (arXiv 2403.10753).
- **Fresh test sets against memorisation:** Loc-Bench (inside LocAgent), SWE-bench-Live (2505.23419), SWE-rebench
  (2505.20411); probes showing models name fix files from issue text alone (2512.10218, 2506.12286).

## What follows for the two hypotheses

1. **GREPO is the reference for the issue question.** The cross-repository graph network with query-relative marks
   is published for issues; our model B is not new in kind there. What is ours: the gate reading each past commit,
   commits as nodes with exact counts, the trees-plus-reader model A, the change and error questions, the sampling
   and time design. GREPO's benchmark and its best form (an attention network along edges with anchor marks) belong
   in the comparison as an outside reading and a baseline for the issue question.
2. **The graph transformer.** What it can do (learning notes, `docs/program/learning/MECHANISMS-NEURAL.md` 10 to
   12): attention gives any two nodes a direct path, so far files are reached without stacked layers and without
   over-squashing; edge kinds enter the attention score. What it cannot do: run over a whole repository (cost grows
   with the square of the nodes; fine for a few hundred), use Laplacian position codes that carry to a new graph
   (sign and basis ambiguity), or add information the input lacks, which is where our models stalled. Its one
   published test on this task (GREPO) put it mid-table behind attention along edges. So it fits as one arm of
   model B: a GPS-style layer (local message passing plus global attention) over the question's shortlist subgraph,
   positions from the question's marks and random-walk return probabilities (both already in the design), read
   against model B as it stands. Not a third model.

## Limits

About 20 searches across three helpers; everything except GREPO is from abstracts or summaries; terms such as
"logical coupling", industrial change recommenders and recent theses were not searched. Absence here is absence in
what the searches returned, not proof that nothing exists.
