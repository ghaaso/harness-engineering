# Count 1: do clean anchors pick out right files?

Rule, fixed before the run: `RULES-2026-12-01.md`, "Count 1". Script `count1.mjs`, numbers in `count1.json`. Tuning split only
(the round's tuning tables, blocks, T2's B2 scores); held-out data not opened. Processor only, a few seconds per run.
The task set is the one of `COUNTS-2026-11-30.md` part (a): tasks with at least one right file (186 / 180 / 609 tasks).

## Reproduced figures

| | FixFlow | clinic | zulip |
|---|---|---|---|
| files outside the top 10 tied to any top-10 file, per task (earlier file: 140 / 142 / 965) | 139.8 | 141.8 | 964.9 |
| share of them right (earlier: 1.9 / 2.6 / 0.24 %) | 1.92 % | 2.58 % | 0.238 % |

They match in all three. "Tied" = import link (either direction) or at least one earlier joint change (commit of 2 to 50 files
before the block's history end), as in the earlier script.

## Main table (per repository)

| | FixFlow | clinic | zulip |
|---|---|---|---|
| 1. Tasks with no clean anchor (no right file in the top 10) | 7.0 % (13 of 186) | 21.1 % (38 of 180) | 16.3 % (99 of 609) |
| 2. Files outside top 10 tied to a clean anchor, per task (all tasks / tasks with an anchor) | 71.2 / 76.6 | 51.0 / 64.7 | 306 / 365 |
| share of them right | 3.07 % | 4.06 % | 0.484 % |
| tied to any top-10 file: share right | 1.92 % | 2.58 % | 0.238 % |
| ratio (clean-anchor share / any-top-10 share) | 1.60 | 1.57 | 2.04 |
| base rate: right share of all files outside the top 10 | 1.15 % (579 of 50,230) | 1.15 % (1,010 of 87,627) | 0.088 % (1,440 of 1,628,831) |
| (files outside the top 10 per task) | 270 | 487 | 2,675 |

The equal base rates of FixFlow and clinic are a coincidence of two different counts (shown in brackets), not a fault.

## 3. By strength of the tie to clean anchors

Joint changes = distinct earlier commits holding the file and at least one clean anchor tied to it (bucket 0 = import link only).
"Share of tied right files" = the bucket's right files over all right files tied to clean anchors.

| bucket | FixFlow files/task | share right | share of tied right files | clinic files/task | share right | share of tied right files | zulip files/task | share right | share of tied right files |
|---|---|---|---|---|---|---|---|---|---|
| 0 joint changes | 0.92 | 0.59 % | 0.2 % | 13.35 | 1.62 % | 10.5 % | 5.45 | 0.24 % | 0.9 % |
| 1 | 53.6 | 1.32 % | 32.3 % | 29.8 | 3.47 % | 49.9 % | 136.5 | 0.105 % | 9.6 % |
| 2 to 4 | 15.2 | 7.37 % | 51.2 % | 7.35 | 9.45 % | 33.5 % | 92.1 | 0.31 % | 19.1 % |
| 5 or more | 1.54 | 23.0 % | 16.3 % | 0.48 | 26.4 % | 6.2 % | 72.0 | 1.45 % | 70.4 % |

| distinct clean anchors tied to | FixFlow files/task | share right | clinic files/task | share right | zulip files/task | share right |
|---|---|---|---|---|---|---|
| 1 | 39.5 | 1.43 % | 30.6 | 3.66 % | 229.8 | 0.26 % |
| 2 | 15.1 | 4.03 % | 10.6 | 3.51 % | 49.0 | 0.88 % |
| 3 or more | 16.7 | 6.07 % | 9.85 | 5.92 % | 27.2 | 1.67 % |

Files per task are over all tasks (tasks with no clean anchor count as zero).

## 4. Not an oracle: anchors = top 1, 2, 3 by the trees' score

| anchors | FixFlow: anchor precision / tied per task / share right | clinic | zulip |
|---|---|---|---|
| top 1 | 58.1 % / 49 / 3.47 % | 43.9 % / 44.7 / 3.46 % | 52.7 % / 291 / 0.548 % |
| top 2 | 51.1 % / 68.2 / 3.03 % | 36.9 % / 62.5 / 3.27 % | 36.5 % / 441 / 0.436 % |
| top 3 | 46.8 % / 76.1 / 2.86 % | 31.1 % / 76.1 / 3.07 % | 29.9 % / 539 / 0.387 % |

Anchor precision is the share of the anchors that are right files. The top-m anchors tie to the same order of files as the
clean anchors but the share right falls as more (less precise) anchors are added.

## Verdict by the fixed rule

- Room for the second pass needs the clean-anchor share at least 2 times the any-top-10 share in at least two repositories:
  only zulip (2.04); FixFlow 1.60 and clinic 1.57 do not. Or a strength bucket holding at least a fifth (20 %) of the tied
  right files reaching 10 % right: no bucket does. The two big buckets are FixFlow 2 to 4 (51 % of the right files, 7.4 % right)
  and clinic 2 to 4 (34 %, 9.4 % right); the buckets above 10 % right (5 or more: 23 % and 26 %) hold only 16 % and 6 % of the
  tied right files; in zulip the 5-or-more bucket holds 70 % of them but is 1.45 % right.
- No room needs the ratio under 1.2 in all three: it is 1.57 to 2.04 in all three, so that does not hold either.
- **Verdict: cannot tell** (between the two lines). Facts that bear on the next step, not part of the rule: clean anchors lift
  the share right by 1.6 to 2.0 times in every repository; strong ties (5 or more joint changes, or three or more
  anchors) are 6 to 26 % right in FixFlow and clinic but cover few files and few of the right ones.

## Not computed / limits

- Nothing on the list was left uncomputed.
- Clean anchors are an oracle (the right files inside the top 10 of the trees' B2 scores); part 4 shows the non-oracle form.
- One form of tie (import links plus joint changes before the block's history end) on tuning blocks of three repositories;
  no held-out data, no other forms of tie tested.
- "Joint changes" counts only commits of 2 to 50 files, as the card's transactions do.
