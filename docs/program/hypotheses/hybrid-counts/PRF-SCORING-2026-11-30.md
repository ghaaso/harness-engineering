# Trees with a second pass from their own top files: hypothesis and scoring, fixed before the run (2026-11-30)

Asked by the owner on 2026-11-30 ("Yes, run it"), after `COUNTS-2026-11-30.md`. Processor only, in the round's container
(`d2-embed-gpu:3`, network off, 4 CPUs, 8 GB). Tuning split only; held-out blocks, tables and truth are not opened.
Code: `research-tree/build/improve/code/P1/`; outputs: `card-run-2026-11/improve/P1/` (outside the repository).

## Hypothesis

Right files lift each other: a file tied to the files the first pass ranks highest is more likely right than its own
columns say (counts: 1.7 to 2.7 times as likely, and 18 to 50 % of right files are tied to another right file but not to
the starting file). If the trees are given columns read from their own first pass's top files, they place more right
files in the top 10. This is pseudo-relevance feedback (information retrieval: a second pass scored from what the first
pass ranked high), the cheap form of the hybrid's one mechanism.

## Decisions, the alternatives, and why

1. **First pass.** (i) The untrained counting arm: no leak, but weaker (its top 10 holds 20 to 43 % of right files
   against the trees' 27 to 50 %). (ii) The trees themselves, in-sample on the training blocks: their top files on
   training rows would be better than on new questions, so the second pass would learn to trust the columns too much.
   (iii) **The trees cross-fitted (chosen):** on the training blocks, scores from models fitted without the block's fold
   (four folds over each repository's training blocks, B2's frozen settings and tree counts, no tuning data); on the
   tuning blocks, B2's own scores (fitted on training only). The strongest first pass without a leak.
2. **How many top files: 10**, the cut the counts measured. Not swept.
3. **Columns** (for each candidate, over the first pass's top 10 other than itself): how many of them it changed with
   before the cut-off; how many it is linked to by an import either way; how many share its folder; and one weighted
   sum, the card's INV365 joint-change weight to each top file times 1/rank of that file. Counts are kept as sums
   (a mean or a max cannot count, learning notes 9.5). The alternative, learned attention over the top files, is the
   hybrid itself and needs a card.
4. **Trees: B2 as frozen per repository** (pooled training, its leaves, learning rate, span and query normalisation), the
   four columns appended, early-stopped on tuning exactly as B2 was. Like with like: B2 is the same refit without them
   (T2's saved `rank/B2`), with the same in-sample optimism.

## Measures

- P@10 per commit (mean over its seeds, ties by the table's `tie` column), per repository and pooled over the 260
  tuning commits; paired bootstrap over commits, 10,000 resamples, seed 1 (`d4lib.bootstrap`), 95 % interval.
- Main comparison: **B2+PRF minus B2**, pooled and per repository.
- Stratum where the mechanism should act: recall@10 of right files with no earlier joint change with the starting file
  (`PC` = 0), per seed, mean per commit.

## What counts

- **The mechanism is real:** pooled gain with its lower bound above 0, or the stratum's gain with its lower bound above
  0. A pooled gain of +0.01 or more is material. Then the hybrid, as the learned form of the same mechanism, earns
  model B's card slot, and the trees keep the columns.
- **No lift:** pooled interval inside [-0.01, +0.01] and the stratum's interval holding 0. Then the hybrid's one
  advantage did not show in its cheap form; it gets no card slot on this evidence (one form, three repositories, old
  data).
- Anything else: cannot tell, said as such. One repository's gain is a result about that repository.

## Added after the run (nothing above changed)

Run 2026-11-30, about ten minutes on the processor (first pass 6 min, columns 40 s, fit and score the rest). Outputs:
`card-run-2026-11/improve/P1/` (`oof/`, `prf/`, `rank/PRF/`, `score.json`, logs).

| P@10 on tuning | B2+PRF | B2 | difference [95 %] | commits |
|---|---|---|---|---|
| FixFlow | 0.2411 | 0.2439 | -0.0028 [-0.0081, +0.0022] | 34 |
| clinic | 0.1468 | 0.1520 | -0.0052 [-0.0128, +0.0029] | 34 |
| zulip | 0.1144 | 0.1163 | -0.0019 [-0.0039, +0.0002] | 192 |
| pooled | 0.1352 | 0.1376 | **-0.0024 [-0.0043, -0.0005]** | 260 |

- Stratum (right files with no earlier joint change with the starting file), recall@10 pooled: 0.0997 against 0.1058,
  -0.0061 [-0.0422, +0.0252], 88 commits. Per repository: FixFlow -0.017 [-0.049, +0.010], clinic -0.060 [-0.156,
  +0.017], zulip **+0.033 [+0.005, +0.069]** (42 commits).
- Recall@10 pooled: -0.0146 [-0.0265, -0.0033]. The second-pass trees early-stopped at 510, 130 and 80 trees (B2: 750,
  620, 50).
- **Verdict by the rule above: no lift.** The pooled interval lies inside [-0.01, +0.01] (and below 0), and the stratum's
  pooled interval holds 0. Zulip's gain on the stratum is a result about zulip only, and it is not seen in zulip's P@10.
- Check that the columns were built right (one, because a misaligned column would look exactly like this null): on the
  tuning tables, files outside the trees' top 10 that the columns mark as tied to a top-10 file are right 1.916 %,
  2.583 % and 0.238 % of the time, against 1.153 %, 1.153 % and 0.088 % for all such files, with 140, 142 and 965 tied
  files per task: the same figures as `counts.mjs` computed independently from the raw data.
- Reading: the trees were given the signal the counts found (a tie to their own top files) and could not turn it into
  more right files in the top 10; the 2 to 3 times enrichment is spread over too many tied files, and what it carries
  overlaps what the trees already read from the starting file. On this evidence the hybrid gets no card slot (rule
  above). Not tested: a learned weighting of ties across the top files (the hybrid itself), content similarity to the
  top files, other cuts than 10, new data. Three repositories, tuning split, old data.
