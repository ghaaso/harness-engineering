# Count 4: what share of the right files does an untrained shortlist hold? (run 2026-11-30, measured)

Script `count4.mjs` (node, processor only, about 6 s), output `count4.json`. Rules as fixed in `RULES-2026-12-01.md`.
Tuning split only; no held-out block, table or truth opened. Data: `card-run-2026-11/improve`.

## Reproduction of part (b) of `COUNTS-2026-11-30.md`: it matches

| | FixFlow | clinic | zulip |
|---|---|---|---|
| change, trees (B2) top 50: here / earlier | 84.8 / 85 % | 51.8 / 52 % | 59.8 / 60 % |
| issue, trees (A2) top 50: here / earlier | 89.6 / 90 % | 78.8 / 79 % | 89.7 / 90 % |

The trees' figures at 64 and 100 are read the same way (change: ties by the table's `tie` column; issue: rank_a2).

## What the tables hold, per channel

Change question (U4 tuning tables, T2 diff matrices):
- E: empty by the rule (the question gives only the starting file).
- L: T2's DIFF_BM25 (BM25 of the starting file's own diff against candidate content), `T2/diff/<repo>/<k>.npy`, row = the table's `task`, column = `cand`. Score 0 = not in the channel.
- H: the table's `PC` column (the counting arm used in the earlier counts), 0 = not in the channel.
- G: the table's `IMP_SC` + `IMP_CS` (import link from or to the starting file, one hop, 0/1). Ties share their mean rank.

Issue question (U1 cardfmt and tuning table):
- E: not held in any table. Computed here as a plain string match of the query text against the file list (full path or base name, as a whole token, case-blind), full path ranked above base name. It is not a retriever. It holds no right file for any of the 217 queries (see the notes).
- L: `rank_bm25.jsonl` (the card's BM25, full listing).
- H: `co_inv` in `U1/table/tune.csv.gz` (co-change from the top-3 files of the text arm, weight 1/|commit|). Its seeds are the text arm's top 3 (A7), not E-and-L's top files: the nearest the round holds.
- G: could not be had. No import graph for the issue question's file list is held (U4's import edges are for the change blocks). Left out, nothing rebuilt.

Fusion: RRF, 1 / (60 + rank), over the channels that hold the file; a channel gives no vote to a file with score 0; tied scores share their mean rank; a fused tie group that straddles the cut counts the fraction that fits; a right file no channel holds counts as not in the shortlist. The trees' row is the trees' own top k.

## Result: share of right files in the fused top k (percent)

Change question (channels L, H, G; E empty). Right files: 1,150 / 1,384 / 2,366.

| repository | | 50 | 64 | 100 | 200 |
|---|---|---|---|---|---|
| FixFlow | fused | 83.9 | 88.3 | 93.2 | 98.9 |
| | trees B2 | 84.8 | 89.4 | 94.6 | 98.5 |
| clinic | fused | 54.8 | 62.0 | 72.4 | 89.4 |
| | trees B2 | 51.8 | 55.9 | 66.8 | 85.3 |
| zulip | fused | 67.5 | 72.3 | 79.3 | 89.4 |
| | trees B2 | 59.8 | 62.6 | 68.3 | 79.0 |

Without G (L and H only): FixFlow 83.9 / 88.3 / 93.1 / 98.9; clinic 57.0 / 62.9 / 74.0 / 89.7; zulip 70.0 / 74.6 / 80.9 / 89.6. G does not help in clinic and zulip (it costs 1 to 2 points at 64 and 2 at 50). Single channels at 64: L 83.1 / 63.0 / 71.3; H 68.8 / 33.5 / 59.7; G 24.5 / 17.3 / 23.0.

Issue question (channels L, H; E is empty and G was not had). Right files: 163 / 137 / 369. Queries naming a right file: 0 of 217, so the whole result is the "names no right file" row.

| repository | | 50 | 64 | 100 | 200 |
|---|---|---|---|---|---|
| FixFlow, names no right file (34 queries) | fused | 76.7 | 81.0 | 89.6 | 98.8 |
| | trees A2 | 89.6 | 91.4 | 96.3 | 99.4 |
| clinic, names no right file (37) | fused | 59.1 | 67.9 | 75.2 | 86.9 |
| | trees A2 | 78.8 | 81.8 | 88.3 | 97.1 |
| zulip, names no right file (146) | fused | 79.4 | 83.2 | 87.8 | 94.0 |
| | trees A2 | 89.7 | 92.1 | 95.9 | 98.1 |
| any repository, names a right file | | 0 queries | | | |

## Verdict by the fixed rule (85 % at 64 files; under 70 % the reader cannot be built next)

| | FixFlow | clinic | zulip |
|---|---|---|---|
| change, fused at 64 | 88.3: holds the line | 62.0: stage 1 is the bottleneck; under 70, no reader next | 72.3: stage 1 is the bottleneck; over 70 |
| issue, fused at 64 | 81.0: bottleneck | 67.9: bottleneck; under 70, no reader next | 83.2: bottleneck |

The untrained fusion beats the trees' own first stage at 64 on the change question in clinic (+6.1) and zulip (+9.7) and is about 1 point under in FixFlow; on the issue question it is 9 to 14 points under the trees at 64 (A2 is trained on these queries' signals).

## Notes and limits

- The old issue queries are commit messages that the card cleaned: `clean_message` strips the full paths, base names and extensionless names of the files the commit edited. So by construction none of the 217 cleaned queries names a right file. The raw messages (kept in U1's history) do: by the same string match, 22 of 34, 24 of 37 and 94 of 146 raw messages name a right file by path, base name or stem (140 of 217, 65 %; the stem level is looser than the E channel's path and base-name match). The "about a third" in the rule's text was not reproduced from these data; it depends on how a name is matched. The E channel therefore had nothing to find here; its value on a real issue is not measured by this count.
- E held no right file in any query; its matches on other files (a base name in the cleaned text that is not a right file) move zulip's top 50 by 0.3 points and nothing else.
- Right files that no channel holds count as outside the shortlist, so a channel's own pool limit shows as a loss; tied scores and the 0-score rule can understate H and G.
- Change question: L reads the starting file's own diff, which the trees B2 column set did not use (B2 + DIFF is a separate arm). The comparison is therefore with B2, as the rule asks.
- Not tested: dense cosines (qwen3, swerank) and the other card arms as channels; weights; any trained merge; held-out. FixFlow and clinic have 34 to 37 queries or 180 to 186 tasks; one tuning split each.
