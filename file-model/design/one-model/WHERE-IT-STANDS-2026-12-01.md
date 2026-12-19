# The file-finding model: where it stands (1 Dec 2026)

Compiled from the record, not from memory. Nothing here is built or trained. Nothing is passed by the owner. A choice in the record is an argument, not evidence.

## In short

- **The goal (his words, 30 Nov):** give the agent the exact files (and parts of files) it needs, nothing extra.
  Files that look unrelated still count. No agent tokens spent finding them. Works on any repository.
- **The latest design (1 Dec)** is a pipeline. It is a candidate, not the answer:
  1. **Index:** every file cut into definitions; built once, refreshed on each commit.
  2. **Find candidates six ways:** exact names, word search, a trained meaning search, files that change together,
     code links, similar past changes.
  3. **Merge:** a small learned ranker.
  4. **Reader:** a trained model reads the question beside each candidate. Twice: the second pass pulls in partners of
     what the first pass kept.
  5. **Cut by cost:** send a part only if sending it is cheaper than the agent finding it alone.
  6. **Deliver:** Claude Code hooks put the result in before the agent starts searching. A re-ask tool if it was wrong.
- **Trained parts:** the meaning search, the merge, the reader, the calibration.
- **Set aside, not disproved:** model B, the graph network (30 Nov), by argument and one cheap test on old data.
  The pipeline has no trained result either. **Both are designs; neither has evidence of being better.**

## How we got here

| date | what | status |
|---|---|---|
| 25 Nov | the old data: three repos, history kept as file lists | judged unfit |
| 25–26 Nov | runs on the 12 GB card: tree rankers led; graph, time and embedding models ended near plain counting; tuned retrievers and a 4-bit 7 B reranker stayed below the trees | tuning data only; held-out never scored |
| 26 Nov | the data plan and the two-model plan (your two PDFs) | not passed |
| 30 Nov | a graph-transformer hybrid; its key mechanism (right files lifting each other) showed nothing in a cheap test on old data | set aside by argument; not disproved |
| 30 Nov | one model for all three questions (change, issue, error) | built on the next day |
| 30 Nov | your target: the exact set, not a top 10 | the requirement |
| 1 Dec | the full pipeline above, with five measurements (none a trained result) | not passed; unproven |

## What was measured (old data, three repos, tuning data)

- An untrained candidate list of 64 files holds **62–88 %** of the right files; 200 files hold 87–99 %.
  **Finding candidates is the bottleneck**, more than reading them.
- Similar past changes adds 2–11 points. Kept.
- The agent finding a file by itself costs a median of **about 1,900 tokens** and 4 turns.
- Reader speed on the 12 GB card: the 150 M model is 3.1× faster than the 0.6 B one. Speed only; quality not measured.

## What "no compromise on the 12 GB card" reopens

The design was sized for your 12 GB card in four places:

1. **The reader** was picked by speed on the 12 GB card (150 M over 0.6 B). Now: pick by quality on unseen repos.
   Big form first, shrink after (your rule of 25 Nov).
2. **The candidate list** was cut at "2 seconds of reading on the 12 GB card". Reopened with it.
3. **No teacher model**, because it did not fit 24 card-hours (three cards × eight hours). Reopened: hours
   can be added if the results justify them.
4. **The earlier runs** used 4-bit and adapter training on the 12 GB card. Their nulls are weak evidence against the
   larger forms.

The data contract does not depend on any of these. It is the same whichever models win.

## Where it fits in the kit

The kit design works with no model. The file-finder is an adviser: which files a helper reads first, which tasks
overlap, which failures share a cause. A wrong guess costs speed, never safety. The code facts it indexes
(definitions, references, imports) are the same layer as the kit's code map.

## The split of work

- **Partner:** the data, as in the contract: repos drawn at random, clones, host records, questions, answers, groups,
  dates, checks, the first counts.
- **You:** the pipeline and the models: the index, the six channels, the merge, the reader, the cut, the hooks, the
  training and evaluation package.
- **The boundary:** whatever the pipeline computes at use, it computes in training too. So parsing and indexing are
  yours, not the partner's. This changed from the 26 Nov data plan.

## What follows

1. **Nothing is dropped by argument.** The pipeline and the graph models, each in its best form, are both candidates.
   The plain baselines (counting, word search) are the floor.
2. **They are compared on the same new data:** same questions, same unseen repositories, same measures.
3. **The cards: three RTX PRO 6000s for eight hours.** One card per candidate family, one for the baselines and the
   arms that remove one part at a time (the 26 Nov plan already split the cards this way).
4. **More hours only if the first block shows they pay:** if a model's score on validation repos is still rising when
   its time ends, more hours buy quality; if it has flattened, they do not.
5. Before any of it: the partner's first counts and the 30-repo pilot (they set the data's size and the group sizes).
