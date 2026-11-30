# Reading round: one general model for issue, error and change text to files (state)

Session d8cadfaa (Opus; coordinates one Opus designer). Started 2026-11-30, after the owner's "Yes, start it" to
"Start the reading round on one general model, capped at 12 M tokens?".

Cap 36.1 M tokens for the session as the fan-out gate counts it: 24.1 M spent by this session before the round
(the prior-work check, the counts and the trees test, as the gate read it at the first start) plus the owner's 12 M
for this round (his yes of 2026-11-30 to a 12 M cap). The first start was refused with the cap written as 12 M,
because the gate counts the whole session's spend. Expected for the round about 8 M: the designer about 6 M, this
session the rest. Meter at the reading before the start: 2 % all models, 2 % Fable, reset 2026-12-07 12:00 UTC. This
session's window stood at 261 K (65 %), which is why the reading and the design go to one fresh designer that reads
every source itself (CLAUDE.md rule 9: the session that designs reads the material in full) and not to this session.

Deliverable: docs/program/hypotheses/one-model/ONE-MODEL-HYPOTHESIS-2026-11-30.md

Brief: docs/program/hypotheses/one-model/BRIEF.md. The designer writes its reading notes to
docs/program/hypotheses/one-model/notes/.

| helper | job | limit (expected), basis |
|---|---|---|
| D1 (Opus, analyse) | read the teaching material and the sources in full; write the notes and the design hypothesis | 9 M (6 M), r58-0102 scaled: about 45 K a message at a small window, a reader's window here grows to about 250 K, about 50 messages |

| D2 (Opus, analyse) | from D1's checkpoint and its four notes (written from full reads): read the remaining six sources in full and write the design | 6 M (3 M), count-session.mjs at its start: session 28.6 M, four helpers 3.6 M in all with D1 among them |

D1 stopped at its window ceiling after four of ten sources (Tonellotto's lecture notes, BEIR in part, SweRank,
SweRank+), 26 calls, checkpoint in the scratchpad (`CHECKPOINT.md`). Reading at D2's start: 3 % all models, 2 %
Fable; session 28.6 M of the 36.1 M line.

## Checkpoint at the round's end (window 301 K; for whoever carries on)

- Done: the deliverable is written (decisions O1 to O8; two trained parts plus fixed channels; model B dropped; the
  graph kept as a one-hop expansion and as fact lines for the reader). Notes for eight sources; BLAZE and the co-change
  ranking paper (2411.19099) not read. D2's checkpoint: scratchpad `CHECKPOINT-2.md`.
- Spend: session 34.6 M by count-session.mjs at the end (24.1 M before the round), so the round took about 10.5 M of
  the owner's 12 M.
- Shown to the owner 2026-11-30 in chat; offered next: the design's counts 1 and 2 on data already held (union recall
  at 50 of the untrained channels; the rank under word search of the diff of right files without joint history, which
  T2's DIFF_BM25 columns under `card-run-2026-11/improve/T2/diff/` already hold). Not started; needs his word.
- Nothing committed. Uncommitted from this session: `docs/program/hypotheses/hybrid-counts/`,
  `docs/program/hypotheses/one-model/`, `GRAPH-TRANSFORMER-HYBRID-2026-11-30.md`, `PRIOR-WORK-2026-11-30.md`,
  `prior-work/`, `research-tree/build/improve/code/P1/`, this file, `PRIOR-WORK-STATE.md`; journal record r58-0300.

## Open at the hand-over (2026-11-30, window past its line)

The owner rejected the first pipeline drawing as too wordy ("full of words", wants the bigger picture). Redraw, few
words: a funnel, Question -> Shortlist (all files to 50; teal) -> Reader (50 to 10; purple) -> Top 10 to the agent;
below it a small grid of filled and empty dots: rows Trees, Graph models, LLM agent, This pipeline; columns Reads
text, Uses history, Cheap (trees: no/yes/yes; graph: no/yes/yes; agent: yes/no/no; pipeline: yes/yes/yes). The
redraw was refused by the window ceiling before it showed. Then the open offer: the design's counts 1 and 2.

## The owner's target, his words of 2026-11-30 (they outrank the design; the design does not meet them yet)

> Why specifically 10? Does the agent even need 10 files? Won't that just give it so much extra context that becomes
> extremely token inefficient? Isn't that an issue as well? What if it needs more than 10? How are we judging that? I
> mean, this is a very shallow way of looking at this problem, bro, in my opinion.

> The actual good gain and good architecture or pipeline would be a pipeline or architecture that gives the agent the
> exact files it needs, nothing outside of that, so that we can be sure that any context entered inside of the agent's
> context window was necessary context that we needed to put into it and was unavoidable. So we're not wasting tokens
> and we're pushing the limits of the agent itself in terms of context and cost efficiency. That's the point. Just
> giving it 10 files where it reads every file and sees which one did I actually need or something. And this is a very
> complicated problem if you look at it. The agent has to, even if the file and the actual error don't make sense with
> each other, it should still be getting that file so that it figures it out later. We have to design a pipeline that
> figures it out without token costs and shit. It is developed in that way, and the agent just gets what it needs.
> That's it. That's the whole point.

What it changes (told to him in chat, not yet written into the design): the target is the exact set, not a ranking
with a fixed cut; the reader decides needed or not per file with a trained confidence, read as a set; labels are the
files the fix really changed, with the textually distant cases kept (SweRank's filter drops them; ours must not); the
delivery goes below the file to the needed part of it; judged by the delivered set (share exactly right, wasted tokens,
missed files) and by the agent's whole-task tokens with and without it. A fresh session adds this as a decision.

Nothing is installed, trained or run in this round; only the text of courses and papers is fetched to be read.

## The pipeline in detail (added 2026-11-30 by the designer session 948d4481)

Produced, after the two rejected drawings (`units/one-model/FINAL-PIPELINE.svg`, `FINAL-PIPELINE-TECHNICAL.svg`):

- The record: `docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md`, decisions P1 to P12 in the
  hypothesis form. It takes the owner's target as the requirement: the unit is the span (one definition), the reader
  reads twice with anchors, the cut is a cost rule on a calibrated probability (body, pointer or nothing), the agent's
  side is hooks plus one re-query tool, and training is planned inside the 24 card-hours with no large teacher.
- The owner's page: https://claude.ai/artifact/PSse1wDBZezAw9HwHx7Xa7 (source and output in
  `docs/program/hypotheses/one-model/page/`). Looked at as a full-page screenshot at 1870 px before it was shown.
- Facts read from the model cards, library pages and the agent's documentation by five Sonnet helpers:
  `docs/program/hypotheses/one-model/facts/` (five files). The owner asked for helpers during the task ("go faster
  spawn subagents"); the design choices are the designer's own.
- Named: CodeRankEmbed (137 M, MIT) for the retriever, Qwen3-Reranker-0.6B (Apache-2.0) for the reader, LightGBM
  lambdarank for the merge, tree-sitter, SQLite FTS5, exact dot product in PyTorch, Claude Code hooks and an MCP tool.
  The SweRank and jina weights are non-commercial and are ruled out by licence.

Open:

- Nothing is built or measured. Three numbers a first measurement fixes: the reader's seconds on the 12 GB card, the
  share of right files the budgeted shortlist holds, and C (the tokens an agent spends finding a file alone).
- Five counts listed at the end of the record; the first four use data already held. None was run.
- The second reader pass keeps a mechanism whose cheap form was null (r58-0300); its count comes first.
- Changed from O1 to O8, for the owner to see: the shortlist is not 50; binary cross-entropy for the softmax; no
  teacher; a sixth channel (similar past changes), marked as an assumption.
- Nothing committed. New and uncommitted from this session: the record, `page/`, `facts/`,
  `research-tree/build/PIPELINE-DETAIL-STATE.md`, and this section.

Added the same day, after the owner's "Run the counts": counts 1 to 4 were run (rules fixed first, tuning split
only, processor only): `docs/program/hypotheses/one-model/counts/`; journal r58-0301; the record's section "After the
four counts"; the page's section of the same name (version 3). In short: the untrained shortlist of 64 files holds 62
to 88 % of right files (stage 1 is the bottleneck); similar past changes adds 2 to 11 points and stays; finding a
file alone costs the agent a median of 1,900 tokens and 4 turns; the second reader pass is not settled.

Added 2026-12-01, after the owner's "Measure it": count 5 run on the 12 GB card (journal r58-0302; the record's
section "After the speed measurement"; page version 4). The 150 M reader (gte-reranker-modernbert-base) reads 3.1
times as fast as Qwen3-Reranker-0.6B (107,943 against 34,628 tokens a second), so by the rule fixed beforehand it is
now the reader and the shortlist grows to about 200 files. Speed only; reading quality is not measured. Open: the
owner's pass of the design before any build; nothing committed.
