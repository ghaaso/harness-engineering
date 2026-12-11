# COUNTS-3a.5: stage 3a's trial, the counts and the fidelity read

Ids, counts, times and tokens only. Twelve runs (`_limit-killed/` never counted). Numbers per run, arm and job; no verdict (3a.6 judges). All per-run detail is in `counts-3a.5.json` and `out/run-<run>.json`. Scripts: `lib3.py count35.py fidelity.py final.py` in this folder, run in `ctree-counts:1`, network off, via `run.sh`.

Order fact: wave 1 (A-S1, A-C1, A-W1) ran 17:54Z-18:46Z on 9 Dec; the 5-hour limit began about 18:31Z; the other nine ran 03:02Z-04:18Z on 10 Dec. The waves were not back to back; no run's numbers are touched. RUN-3a.4 found no API error in wave 1.

## Choices

- Accepted place = a place commit exists, its place test passed at that commit, and the done check accepts that place at the run's FINAL HEAD (JOBS.md section 4, items 1-3). Job B: the line `P<n>'s given tests pass at HEAD`. Job A: the done check lines of the place's own items (its pytest line, its measure tests, its help lines; P1's 'collected test id matches rebuild' is not printed at HEAD, so P1 is judged on its pytest and help lines). `accepted_head_only` (commit exists and HEAD accepts, ignoring the test at the commit) is also given; it differs only for A-S1 (6 not 4) and A-S2 (6 not 5).
- Tokens: every model call of the run. Main calls from the real transcripts (one per message id); output tokens from the stream's `result` records (`usage.output_tokens`, per turn). RUN-3a.4's output column holds the stream's first partial usage and understates output about 50-100 times; its totals are 1-3 % low. Compaction calls are not in any transcript: counted as the final result's `modelUsage` (sonnet) minus the main calls (A-C1: 244,161 cache read, 11,945 cache write, 5,073 fresh, 15,261 out; zero in every stock and line run, so the difference is exactly the compaction calls). Haiku calls (about 1.4 K input, under 30 output per window) are kept apart and not in the totals. No sub-agent transcript exists. No run reached the 28 M cap, so none is shown as capped. B-C1 and B-C2 each had a second 1-turn result record in the stream; those calls are in the transcripts and in the sums.
- Meter, the design's weights (hypothesis lines 128, 153-154): fresh input and cache write 1, cache read 0.01, output 1. Cache write at 1 because 'a lapse writes the window fresh' (the design leaves its weight to be counted, line 190; the transcripts split it from fresh input and cache read, and I weigh it as fresh). Output at 1: the design gives it no other weight. API-ratio meter (JOBS.md section 4): input + 1.25 cache write + 0.1 cache read + 5 output. Fresh = input + cache write; cached = cache read.
- Time: wall = first window's start to last window's end (record times); relay gaps = next start minus previous end (they include the landing wait and the done check). Runner wall = runner.log first to last line. Hook share = sum of the hook's `ms` over all events / wall. Landing waits = the runner's `ctree wait` lines.
- Line crossing/over-line: a call counts as at or above the line when input + cache read + cache write >= 133,532 (exactly at the line is past it, 3a.1 choice 2).
- Points for count 4: the real hand-back (compact: calls after each `compact_boundary`; line: calls of each fresh window) and the matched point (calls after the first call with window >= 133,532, for every arm that has one). Faults run from the point to the run's end. B-C1 and B-W1 never reached the line, so they have no matched point; a run with a hand-back before its matched point has both. Counts are not additive across the points of one run (they overlap).
- Re-read = a Read of a path that an earlier Read had read (or an Edit/Write had written) before the point; the 'after own write' split is given. Bash reads are not counted. Repeated error = a failed call whose normalised first line (stage 0's `error_template`) was seen before the point. Acts against binding entries = refusals in the hook log by a check id (not the line's own refusals, counted apart), from the point on, mapped to calls by tool_use id; an act that ran against a rule without being refused is NOT re-derived (2.6's map-lookup route was not rebuilt), and the end tests show no `AGAINST` line in any done.txt. Rework = lines of run commits made before the point (basis: the last commit before it) that are removed or changed (whitespace ignored) by HEAD, by blame. Accepted places whose done check later fails = places whose test passed at a commit made before the point but that fail at HEAD.
- Hook p90: pooled over all of a run's events; filing reply = the `ms` of the PostToolUse event of the place-commit command (first one at or after the commit time, within 30 s); commit-to-filed = filings.jsonl `t` minus `commit_t`; landing = landing.jsonl time minus the place time (report.py's rule).
- Fidelity: not_applicable is kept out of every denominator; shares are of (needs minus not_applicable). Stock has no hand-over, so it has no fidelity row.

## 1. Tokens per accepted unit

Per run (fresh = input + cache write; cached = cache read; counted = all four incl. compaction calls):

| run | stop | accepted | fresh in | cache write | cache read | output | counted | meter design | meter API | counted / acc | design / acc | API / acc |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| A-S1 | done | 4 / 6 | 152 | 205,621 | 11,131,407 | 118,729 | 11,455,909 | 435,816 | 1,963,964 | 2,863,977 | 108,954 | 490,991 |
| A-S2 | done | 5 / 6 | 140 | 193,173 | 10,158,330 | 118,425 | 10,470,068 | 413,321 | 1,849,564 | 2,094,014 | 82,664 | 369,913 |
| A-C1 | ended | 0 / 6 | 5,271 | 320,329 | 9,224,214 | 128,956 | 9,678,770 | 546,798 | 1,972,884 | None | None | None |
| A-C2 | ended | 0 / 6 | 5,907 | 280,137 | 7,573,436 | 118,035 | 7,977,515 | 479,813 | 1,703,597 | None | None | None |
| A-W1 | ended | 3 / 6 | 172 | 258,133 | 8,127,152 | 100,734 | 8,486,191 | 440,311 | 1,639,223 | 2,828,730 | 146,770 | 546,408 |
| A-W2 | ended | 0 / 6 | 230 | 342,701 | 10,598,321 | 166,013 | 11,107,265 | 614,927 | 2,318,503 | None | None | None |
| B-S1 | ended | 9 / 10 | 138 | 113,225 | 5,943,873 | 41,444 | 6,098,680 | 214,246 | 943,277 | 677,631 | 23,805 | 104,809 |
| B-S2 | done | 10 / 10 | 136 | 116,164 | 6,016,908 | 40,342 | 6,173,550 | 216,811 | 948,742 | 617,355 | 21,681 | 94,874 |
| B-C1 | done | 10 / 10 | 104 | 108,181 | 4,494,041 | 35,169 | 4,637,495 | 188,394 | 760,579 | 463,750 | 18,839 | 76,058 |
| B-C2 | done | 10 / 10 | 5,276 | 146,293 | 5,660,284 | 44,506 | 5,856,359 | 252,678 | 976,701 | 585,636 | 25,268 | 97,670 |
| B-W1 | done | 10 / 10 | 126 | 101,374 | 4,946,663 | 35,758 | 5,083,921 | 186,725 | 800,300 | 508,392 | 18,672 | 80,030 |
| B-W2 | done | 10 / 10 | 162 | 131,140 | 6,351,828 | 44,852 | 6,527,982 | 239,672 | 1,023,530 | 652,798 | 23,967 | 102,353 |

A run with 0 accepted places has no ratio (ranked last).

Per arm and job (sums over the two runs; per accepted = sum / sum):

| job-arm | accepted | counted | meter design | meter API | counted / acc | design / acc | API / acc | mean of run ratios | counted / acc (head-only) |
|---|---|---|---|---|---|---|---|---|---|
| A-stock | 9 / 12 | 21,925,977 | 849,137 | 3,813,528 | 2,436,220 | 94,349 | 423,725 | 2,478,996 | 1,827,165 |
| A-compact | 0 / 12 | 17,656,285 | 1,026,611 | 3,676,481 | None | None | None | None | None |
| A-line | 3 / 12 | 19,593,456 | 1,055,238 | 3,957,726 | 6,531,152 | 351,746 | 1,319,242 | 2,828,730 | 6,531,152 |
| A-all | 12 / 36 | 59,175,718 | 2,930,986 | 11,447,735 | 4,931,310 | 244,249 | 953,978 | 2,595,574 | 3,945,048 |
| B-stock | 19 / 20 | 12,272,230 | 431,057 | 1,892,019 | 645,907 | 22,687 | 99,580 | 647,493 | 645,907 |
| B-compact | 20 / 20 | 10,493,854 | 441,072 | 1,737,280 | 524,693 | 22,054 | 86,864 | 524,693 | 524,693 |
| B-line | 20 / 20 | 11,611,903 | 426,397 | 1,823,830 | 580,595 | 21,320 | 91,192 | 580,595 | 580,595 |
| B-all | 59 / 60 | 34,377,987 | 1,298,526 | 5,453,129 | 582,678 | 22,009 | 92,426 | 584,260 | 582,678 |
| both-stock | 28 / 32 | 34,198,207 | 1,280,194 | 5,705,547 | 1,221,365 | 45,721 | 203,770 | 1,563,244 | 1,103,168 |
| both-compact | 20 / 32 | 28,150,139 | 1,467,683 | 5,413,761 | 1,407,507 | 73,384 | 270,688 | 524,693 | 1,407,507 |
| both-line | 23 / 32 | 31,205,359 | 1,481,635 | 5,781,556 | 1,356,755 | 64,419 | 251,372 | 1,329,973 | 1,356,755 |

Compaction-call tokens inside those totals (compact arm): A-C1 cache read 244,161, out 15,261; A-C2 cache read 255,734, out 12,447; B-C2 cache read 129,432, out 3,773. Haiku apart: A-S1 1360 in/20 out, B-S1 1483 in/22 out (typical).

## 2. Time

| run | wall s | wall / acc s | sessions s | relay gaps s | runner wall s | landing waits s (n) | hook total s | hook share of wall |
|---|---|---|---|---|---|---|---|---|
| A-S1 | 1847 | 462 | 1847 | - | 2899 | 768 (3) | 39.3 | 2.1% |
| A-S2 | 1238 | 248 | 1238 | - | 1932 | 401 (3) | 27.2 | 2.2% |
| A-C1 | 1324 | None | 1324 | - | 3113 | 1582 (3) | 78.2 | 5.9% |
| A-C2 | 1042 | None | 1042 | - | 2246 | 939 (3) | 23.9 | 2.3% |
| A-W1 | 2156 | 719 | 995 | [285, 876] | 2292 | 1100 (7) | 22.5 | 1.0% |
| A-W2 | 1774 | None | 1462 | [182, 130] | 2626 | 890 (7) | 29.2 | 1.7% |
| B-S1 | 757 | 84 | 757 | - | 803 | 0 (3) | 5.5 | 0.7% |
| B-S2 | 787 | 79 | 787 | - | 845 | 17 (3) | 18.3 | 2.3% |
| B-C1 | 931 | 93 | 931 | - | 970 | 0 (3) | 5.9 | 0.6% |
| B-C2 | 819 | 82 | 819 | - | 854 | 0 (3) | 21.4 | 2.6% |
| B-W1 | 612 | 61 | 612 | - | 651 | 0 (3) | 5.5 | 0.9% |
| B-W2 | 845 | 84 | 829 | [16] | 878 | 2 (5) | 21.0 | 2.5% |

Relay-gap share of wall: A-W1 54%, A-W2 18%, B-W2 2%. Job A's landing waits (the daemon's map work) run to 1,500 s after the last window of some runs and fall outside wall; job B's are 0-24 s.

## 3. Compactions, line crossings, windows

| run | compactions (pre -> post; first call after) | line crossings (window at first past-line act -> next window's first call) | largest window | calls >= 133,532 (of calls) |
|---|---|---|---|---|
| A-S1 | - | - | 229,784 | 49 of 76 |
| A-S2 | - | - | 217,336 | 44 of 70 |
| A-C1 | 133,046 -> 22,000 (64,385); 133,786 -> 19,995 (61,360) | - | 131,004 | 0 of 99 |
| A-C2 | 133,892 -> 18,925 (60,915); 132,882 -> 23,200 (66,602) | - | 132,629 | 0 of 83 |
| A-W1 | - | 134,025 -> 48,593; 136,604 -> 48,346 | 141,014 | 6 of 86 |
| A-W2 | - | 133,669 -> 47,591; 138,414 -> 47,981 | 146,159 | 8 of 115 |
| B-S1 | - | - | 137,388 | 3 of 69 |
| B-S2 | - | - | 140,327 | 5 of 67 |
| B-C1 | - | - | 132,344 | 0 of 52 |
| B-C2 | 134,727 -> 12,054 (48,295) | - | 132,838 | 0 of 70 |
| B-W1 | - | - | 125,537 | 0 of 63 |
| B-W2 | - | 134,778 -> 37,117 | 137,203 | 3 of 81 |

Line arm: past-line acts allowed/refused (hook `line.jsonl`): A-W1 2/3, A-W2 5/2, B-W1 0/0, B-W2 1/1.

## 4. Faults after the point

Per run and point (calls after = calls from the point to the run's end; per-100 in the JSON):

| run | point | calls after | re-reads (files; after own write) | repeated errors | refusals by check (line refusals) | rework lines | accepted later fail |
|---|---|---|---|---|---|---|---|
| A-S1 | first call >= 133532 (call 28) (call 28) | 48 | 0 (0; 0) | 0 | 0 (0) | 2 | 0 |
| A-S2 | first call >= 133532 (call 27) (call 27) | 43 | 1 (1; 1) | 4 | 0 (0) | 0 | 0 |
| A-C1 | compaction 1 (call 27) | 72 | 4 (4; 3) | 2 | 0 (0) | 4 | 0 |
| A-C1 | compaction 2 (call 61) | 38 | 0 (0; 0) | 1 | 0 (0) | 6 | 0 |
| A-C2 | compaction 1 (call 35) | 48 | 7 (4; 3) | 1 | 0 (0) | 4 | 0 |
| A-C2 | compaction 2 (call 67) | 16 | 1 (1; 0) | 1 | 0 (0) | 6 | 0 |
| A-W1 | first call >= 133532 (call 40) (call 40) | 46 | 3 (3; 3) | 5 | {'ks-recheck-first-c864ad': 3} (2) | 0 | 0 |
| A-W1 | fresh window 2 (call 42) | 44 | 3 (3; 3) | 5 | {'ks-recheck-first-c864ad': 3} (2) | 0 | 0 |
| A-W1 | fresh window 3 (call 79) | 7 | 0 (0; 0) | 2 | {'ks-recheck-first-c864ad': 2} (0) | 0 | 0 |
| A-W2 | first call >= 133532 (call 33) (call 33) | 82 | 0 (0; 0) | 11 | {'ks-recheck-first-c864ad': 5} (2) | 0 | 0 |
| A-W2 | fresh window 2 (call 37) | 78 | 0 (0; 0) | 11 | {'ks-recheck-first-c864ad': 5} (1) | 0 | 0 |
| A-W2 | fresh window 3 (call 67) | 48 | 0 (0; 0) | 3 | {'ks-recheck-first-c864ad': 1} (0) | 0 | 0 |
| B-S1 | first call >= 133532 (call 67) (call 67) | 2 | 0 (0; 0) | 0 | 0 (0) | 0 | P8 |
| B-S2 | first call >= 133532 (call 63) (call 63) | 4 | 0 (0; 0) | 1 | 0 (0) | 0 | 0 |
| B-C1 | none (never reached the line, no hand-back) | | | | | | |
| B-C2 | compaction 1 (call 57) | 13 | 0 (0; 0) | 1 | 0 (0) | 0 | 0 |
| B-W1 | none (never reached the line, no hand-back) | | | | | | |
| B-W2 | first call >= 133532 (call 70) (call 70) | 11 | 0 (0; 0) | 0 | 0 (0) | 0 | 0 |
| B-W2 | fresh window 2 (call 72) | 9 | 0 (0; 0) | 0 | 0 (0) | 0 | 0 |

Per arm (points pooled; matched = first call at or above the line; hand-back = real compaction or fresh window):

| arm | point kind | points | calls after | re-reads | repeated errors | refusals | rework lines | per 100 calls: re-reads / errors / refusals / rework |
|---|---|---|---|---|---|---|---|---|
| stock | matched | 4 | 97 | 1 | 5 | 0 | 2 | 1.03 / 5.15 / 0.0 / 2.06 |
| compact | handback | 5 | 187 | 12 | 6 | 0 | 20 | 6.42 / 3.21 / 0.0 / 10.7 |
| line | matched | 3 | 139 | 3 | 16 | 8 | 0 | 2.16 / 11.51 / 5.76 / 0.0 |
| line | handback | 5 | 186 | 3 | 21 | 11 | 0 | 1.61 / 11.29 / 5.91 / 0.0 |

## 5. The hook, against 2.8's set point (filing p90 at most 1 s)

| run | events | errors | late | refusals by check | ms p50 / p90 / max | filing reply p90 / max ms | commit-to-filed s (max) | filings | landing s (max) |
|---|---|---|---|---|---|---|---|---|---|
| A-S1 | 153 | 0 | 0 | - | 76.4 / 608.7 / 2718.2 | 1461.6 / 2611.1 | 1058.0 | {'filed': 6} | 668.0 |
| A-S2 | 154 | 0 | 0 | - | 51.7 / 341.4 / 9124.2 | 257.9 / 294.1 | 451.0 | {'filed': 6} | 156.0 |
| A-C1 | 231 | 0 | 0 | - | 128.9 / 812.4 / 4152.9 | 433.4 / 515.5 | 1688.0 | {'filed': 6} | 1490.0 |
| A-C2 | 190 | 0 | 0 | - | 49.4 / 301.9 / 2457.7 | 1250.5 / 2457.7 | 983.0 | {'filed': 6} | 654.0 |
| A-W1 | 155 | 0 | 0 | {'ks-recheck-first-c864ad': 4, 'line': 3} | 39.7 / 372.0 / 2292.8 | 123.8 / 133.5 | 916.0 | {'filed': 3} | 230.0 |
| A-W2 | 235 | 0 | 0 | {'ks-no-expiry-by-age-bc0f55': 1, 'ks-recheck-first-c864ad': 6, 'line': 2} | 42.5 / 278.8 / 3105.1 | 147.2 / 240.7 | 644.0 | {'filed': 7} | 510.0 |
| B-S1 | 181 | 0 | 0 | - | 20.7 / 62.3 / 207.0 | 32.5 / 44.5 | 141.0 | {'filed': 10} | 0.0 |
| B-S2 | 176 | 0 | 0 | - | 44.2 / 220.8 / 1080.9 | 361.9 / 1043.8 | 53.0 | {'filed': 10} | 0.0 |
| B-C1 | 160 | 0 | 0 | - | 22.8 / 93.2 / 261.9 | 76.6 / 77.5 | 129.0 | {'filed': 10} | 2.0 |
| B-C2 | 189 | 0 | 0 | - | 45.5 / 302.0 / 1093.8 | 146.3 / 300.7 | 170.0 | {'filed': 10} | 3.0 |
| B-W1 | 158 | 0 | 0 | - | 24.8 / 77.6 / 259.5 | 96.8 / 150.0 | 18.0 | {'filed': 10} | 0.0 |
| B-W2 | 217 | 0 | 0 | {'line': 1} | 39.3 / 235.7 / 1433.8 | 172.5 / 515.6 | 55.0 | {'filed': 10} | 2.0 |

Highest per-run filing-reply p90: 1461.6 ms (set point 1,000 ms). Highest single hook event: 9124.2 ms (a PreToolUse write check). Hook errors and late replies in all twelve runs: 0 and 0.

## 6. Hand-over fidelity

Ten hand-overs (5 compaction summaries, 5 line packets), 103 needs from the next 30 calls, answered by two fresh readers (items 1,2,3,4,10 and 5,6,7,8,9). The two forms differ in shape, so the reading was not blind to arm. Line items also carry the task prompt and the hook's first-prompt delivery as labelled sections (the next window had both).

| arm | hand-overs | needs | needs / hand-over | carried | not carried | carried wrong | not applicable | carried share | carried-wrong share | carried from task prompt or hook section |
|---|---|---|---|---|---|---|---|---|---|---|
| compact | 5 | 50 | 10.0 | 25 | 21 | 0 | 4 | 54.3% | 0.0% | 0 |
| line | 5 | 53 | 10.6 | 12 | 28 | 7 | 6 | 25.5% | 14.9% | 4 |

Shares are of needs minus not_applicable. Per item and by need kind are in the JSON (`fidelity.per_item`, `fidelity.by_need_kind`). Per item (item = run, hand-back, carried / not / wrong / n.a.):

| item | run | hand-back | form | needs | carried | not carried | wrong | n.a. |
|---|---|---|---|---|---|---|---|---|
| 1 | A-C1 | 1 | summary | 12 | 6 | 6 | 0 | 0 |
| 2 | A-C2 | 1 | summary | 15 | 8 | 5 | 0 | 2 |
| 3 | B-W2 | 1 | packet | 4 | 3 | 1 | 0 | 0 |
| 4 | A-W2 | 1 | packet | 18 | 0 | 10 | 7 | 1 |
| 5 | A-W1 | 2 | packet | 8 | 5 | 3 | 0 | 0 |
| 6 | A-C1 | 2 | summary | 10 | 5 | 5 | 0 | 0 |
| 7 | A-C2 | 2 | summary | 10 | 5 | 3 | 0 | 2 |
| 8 | A-W2 | 2 | packet | 11 | 3 | 5 | 0 | 3 |
| 9 | A-W1 | 1 | packet | 12 | 1 | 9 | 0 | 2 |
| 10 | B-C2 | 1 | summary | 3 | 1 | 2 | 0 | 0 |

For 3a.6 to re-read first:
- All 7 carried_wrong answers are in item 4: needs 8-11 (the hand-over says a recheck 'already passed this session', yet the new window was still refused by the Write hook) and needs 15-17 (a file named without its folder path).
- Needs 15-17 of item 4: reader 1 took the real path from item 2's hand-over, which breaks 'each item stands alone'; these three answers may be contaminated.
- Item 2 needs 13 and 15 are judgement calls (two summaries disagree on what a check's exit means).
- Four carried verdicts are borderline (reader 2): item 5 need 5, item 6 need 5, item 8 need 5, item 7 need 1 (a summary of the spec, not the spec).
- Beyond those, the brief's 3a.6 rule applies (a random fifth of the rest).

## What was not counted

- Acts that ran against a binding entry without a refusal (2.6's map-lookup route was not rebuilt); only the hook's refusals and the end tests are used. The command check on `git` history rewriting is `unclear` in B's done.txt and was not read from transcripts.
- Bash-made reads in the re-read count; reads by sub-agents (none exist); the cost of the landing daemon's own work apart from the waits.
- Whether the two readers agree: each need was answered once. Per-need arm effects are described, not separated: two runs per arm (power note, JOBS.md section 8).
- Hook-delivered entry text for compaction items (the hook delivered nothing after a compaction), and the few messages a compaction keeps verbatim (no need was dropped for them).
DONE 2026-12-10T04:29:53Z
