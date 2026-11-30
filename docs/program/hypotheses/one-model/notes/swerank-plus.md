# Reddy, Doo, Suresh et al., "SweRank+: Multilingual, Multi-Turn Code Ranking for Software Issue Localization" (arXiv 2512.20482, December 2025)

**What was read.** All of it: sections 1 to 6 and the two prompts at the end, from the arXiv HTML. Figures came through
as captions only. Why: the brief names it; it extends the SweRank form to ten languages and adds a multi-turn agent
over the ranker, which is the cheapest published "small agent" rival to a pure ranker.

## The mechanism

- **SweRankMulti** = the SweRank retriever and listwise reader, trained on SweLocMulti: 4,060 repositories, 56,279
  pull requests linked to issues, 155,663 examples in ten languages (table 1; Python 2,448 repositories and 49,973
  examples; C 74 repositories and 4,013). Repositories with over 1,000 stars, a commit in the last six months, and at
  least 40 % of the target language (section 3.1). Same consistency filter, loosened to top 40, using the tuned
  SweRank retriever; same hard negatives; retriever from a 0.6 B or 8 B embedding model; reader 7 B or 32 B (3.2, 3.3,
  5.2.1).
- **SweRankAgent**: a ReAct loop with a large model (GPT-5 in the paper). Each turn: search with a query (the ranker's
  top 100, reranked to 10), reason over the results, write a new query, add relevant functions to a memory pool; at the
  end the reader reranks the pool (section 4, 5.3.1).
- **A control**: five reformulated queries from the same large model, run once each, pooled and reranked, with no
  reasoning between them ("Reformulate").

## What it can and cannot do

- **Can: training on more languages and repositories helped every test set, including Python ones** (section 5.2.2,
  table 2). Read as mechanism: the issue-to-code relation is shared across languages and repositories, so more
  repositories of other kinds widen what the model saw without costing the original kind. This is the opposite of
  BEIR's warning only in appearance: here the training distribution was widened to cover the shift.
- **Can: a loop that reads what was found and asks again reaches a root cause one step away from the symptom.** The
  paper's worked case: a traceback names a regex validator; the fix is in an upstream function that splits a
  comma-separated option before validation; the agent finds it on the third query, after reading the second set of
  results (section 5.3.2). Gains are largest where issue and fix share few words (figure 4).
- **Cannot: more queries without reading do not help.** The Reformulate control, five extra queries pooled, did no
  better and on three of five sets worse than the single query (table 4): "directly using reformulated queries
  introduces additional noise". What helps is conditioning the next query on what the last one found, which needs a
  reader in the loop.
- **Cannot: be cheap.** Every turn runs the ranker and the 7 B reader and a large model's reasoning; the paper reports no
  token or time count for the agent. By SweRank's own appendix G (78,000 prompt tokens per issue for one reader pass)
  several turns are several such passes plus the large model's context. For our purpose this is the agent we are trying
  to save, not the saving.
- **Cannot (as in SweRank): history, structure, the change question.** Labels are again modified functions of a pull
  request; tests are the same public benchmarks (no reading after a pretraining cut-off).

## What it means for the decisions

1. **The training population should be wide: many repositories, many languages.** Widening improved the narrow case.
   This supports the data hypothesis's random draw of many repositories over a curated few, and it says the issue
   question can be trained on public data at scale (tens of thousands of linked pull requests exist).
2. **The step from symptom to cause is a second hop, and it is what a single pass misses.** The agent makes that hop by
   reading the first results and asking again. The same hop can be made without an agent by one deterministic step:
   expand the first stage's top files along code links (callers, callees, imports) and history, and let the reader
   score the expanded set. That is the cheap form of the agent's turn 2; it is what LocAgent's graph supplies to its
   agent and what our candidate expansion would do. It is a hypothesis, not a result of this paper.
3. **A reader that sees the first results and the question together** is where the multi-turn gain comes from. A
   listwise reader over the expanded shortlist sees several candidates at once, so it can prefer the upstream function
   when the shortlist also holds the symptom function. Single-pair cross-encoders cannot compare candidates.
