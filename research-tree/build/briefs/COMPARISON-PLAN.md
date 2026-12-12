# Brief: the comparison plan for the three rented cards (file-finding model)

The owner's words, verbatim, are in research-tree/build/DATA-CONTRACT-STATE.md (all three sections of his words).
They outrank this brief. He approved this plan on 2026-12-01.

Deliverable: docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-<date>.md in the hypothesis form (the
hypothesis gate checks it), and a page for him (picture first, plain words, few numbers).

The task: which version of each candidate design is trained: the 1 Dec pipeline (retriever, merge, reader, teacher or
not); the graph models in their strongest form (the question-rooted hybrid of 30 Nov, model B of 26 Nov); the plain
baselines as the floor. What each of the three RTX PRO 6000s runs, hour by hour, in eight hours, and how the machine's
RAM and processors are used beside the cards, so nothing idles. What must be finished before renting so no paid hour is
lost (precompute, a smoke test on the PC's card, checkpoints, watchdogs). The rule for buying more hours (scores on
validation repos still rising when the time ends).

Standing rules: nothing is dropped by argument; both designs are unproven (his words). Big form first; nothing sized by
the 12 GB card. Read docs/program/learning/ in full before deciding (CLAUDE.md rule 9). Read:
MODEL-HYPOTHESIS-2026-11-26.md (training plan, comparison, sizes), ONE-MODEL-HYPOTHESIS-2026-11-30.md,
PIPELINE-DETAIL-2026-12-01.md, GRAPH-TRANSFORMER-HYBRID-2026-11-30.md, one-model/WHERE-IT-STANDS-2026-12-01.md,
one-model/DATA-CONTRACT.md, one-model/facts/teacher-cards.md, the improvement round's results, and the RunPod plan of
25 Nov (C:/Users/User/Documents/projects/card-run-2026-11/rent/RUNBOOK.md, VERSIONS.md). The machine's real figures
(VRAM, RAM, processors, disk) come from RunPod's own pages, searched in generic words only (rule 4). Nothing installed,
downloaded, rented or run (rule 3). No design questions to him (rule 7); "fact:" questions are allowed. One review at
most (rule 8).

Limit: 12 M tokens, expected about 8 M (basis: the one-model round 10.5 M, the pipeline detail 11.3 M), on his cap.
