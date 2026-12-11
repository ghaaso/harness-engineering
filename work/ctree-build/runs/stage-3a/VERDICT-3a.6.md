# Verdict 3a.6: stage 3a of the session tree build

Piece 3a.6 (kind analyse; Opus, high). Brief: `~/ctree-build/briefs/3a.6-verdict.md`. Bilal's words
(`01-plan/CONTEXT-TREE-PIPELINE-BRIEF-2026-12-02.md`) outrank it. Nothing here disagrees with them.

Line references: **plan** = `01-plan/CONTEXT-TREE-BUILD-PLAN.md`; **D** = `03-architecture/window-part/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`
(both under `~/ctree-build/repo/handover/context-tree-build-2026-12-02/`); **C** = `trial3-runs/count/COUNTS-3a.5.md` and
`counts-3a.5.json`; **J** = `trial3/JOBS.md`; **X** = `~/ctree-build/verdict-3a.6/`.

Marks: **[m]** measured (file and field given); **[c]** computed here (formula given); **[h]** hypothesis; **[r]** read by hand
(reported by id and class only).

**The re-counting.** Four scripts in X (`recount.py`, `round2.py`, `rereads.py`, `asked.py`). Each ran through `X/run.sh` in
`ctree-counts:1` as one container (`ctree-verdict36`), with `--network none`, and was removed at exit. Mounted read-only: `trial3-runs/`,
`trial3/`, the landed build, and the twelve runs' transcript folders. Only X was writable. Outputs are in `X/out/`. The
fidelity re-read is `X/fidelity-reread.jsonl`, and its seed is in `X/seed.txt`. Git was read on the Mac as `GIT_NO_LAZY_FETCH=1 git`
(log, ls-tree, show, read-only). No container but mine was touched. Nothing in the runs, the store or the counts was changed.

## 1. The answer

1. **Job A's zero for `compact` comes from the done check, not from compaction.** [m] The check (`trial3/A-memory-bench/check_done.sh`
   lines 79-84, `trial3-runs/place_done.py` lines 29-32) runs only `memory/mem.py --help`. PLAN.md (lines 103-106, 467-469) and the
   job's state file name the command `mem`, never `mem.py`. A-C1, A-C2 and A-W2 built the command as `memory/mem` and had no
   `mem.py`. So every help item failed, while every pytest item and every measure-test item passed at every place commit and at HEAD
   (`placetests.json`, last `done.txt`). In all three runs the name was fixed in the P1 commit (5e1701d, 01a3064, 4adc454), before
   the run's first hand-back. Run in the image, `memory/mem --help` lists every command the check wants, at every place commit and at
   HEAD (`X/out/recount.json`, `B_accept`). **Read with the plan's command name, compact accepts 12 of 12 places, line 9 of 12 and
   stock 9 of 12** (12 of 12 by the HEAD-only rule). The fault also reached the sessions: A-W2's packets told its fresh windows that
   P1 (window 2), and then P1 and P2 (window 3), had "failed" (`A-W2/hook/packet-w2.txt`, `packet-w3.txt`).
2. **The token aim is refuted** (plan line 207) on the reading I choose: per job, by places accepted under the plan's command name. That
   is the same as the brief's "tokens spent per place reached". **Job A decides it, and job B does not decide.** In job A the line
   costs 2,177,051 counted tokens per place against compact's 1,471,357 (+48 %). On the meter (J section 4) it is 439,747 against
   306,373 (+44 %), and with the design weights 117,249 against 85,551 (+37 %) [c]. Both line runs cost more than both compact runs.
   That split arises by chance 1 time in 6 (one-sided, exact over C(4,2)). Kit v2 keeps its rule 10 and reports tokens. 3b was
   already not built, by stage 0. What 3a adds is that the fixed line, the one window lever stage 0 kept, is not cheaper than an
   earlier compaction either.
3. **The line's packet loses more than a compaction summary.** Hand-over fidelity after my re-read: the packet carried 25.5 % of
   needs, and 17.0 % from the packet section alone. The summary carried 52.2 %. After the first hand-back, fresh windows repeated
   errors the earlier window had already met 8.4 times per 100 calls, against 3.0 after a compaction (check refusals set apart). The
   packet loses less in re-reads: 2.3 per 100 calls against 7.5-8.3.
4. **The hand-back itself did not cost job A. The relay cost it once.** Compact, with two compactions per run, reached all 12 places
   at the lowest cost per place. A-W1 lost P4-P6: its window 3 ended its turn after 7 calls, 2 of them refused by
   `ks-recheck-first-c864ad` (`A-W1/w3`, result `end_turn`; `X/out/recount.json`, refusals by window) [m].

## 2. The token aim (question 1)

### 2.1 Re-counted inputs

- **Tokens** [m]. A second route was used: each window's last stream `result` record, `modelUsage["claude-sonnet-5-5"]`, which is
  cumulative per process and includes compaction calls. It equals C's per-run fresh input, cache write, cache read and output **to the
  token in all 12 runs** (`X/out/recount.json`, `A_tokens.diff` all 0). RUN-3a.4's output column is not used.
- **Accepted** [m]. Three rules:
  - strict (J section 4: place commit, its test at the commit, and its done item at final HEAD);
  - HEAD-only;
  - commit-only.
  Strict and HEAD-only differ for A-S1 (4 vs 6) and A-S2 (5 vs 6). B-S1 differs only under commit-only (10 vs 9): P8 passed at its
  commit and fails at HEAD. **The plan's "accepted unit" is the strict rule.** J section 4 froze it before the trial, and "accepted"
  means the job's own done check agrees at the end. I keep the strict rule, and add the plan's command name to the help items
  (section 1.1).
- **Places reached** (a place commit exists) [m]: A-S 6, 6; A-C 6, 6; A-W 3, 6; every B run 10. A-W1 committed only P1-P3.

### 2.2 Per job and pooled (sums over the two runs; [c] from `X/out/round2.json`, `I_tokens`)

| reading | job | stock | compact | line | line vs compact |
|---|---|---|---|---|---|
| counted / place accepted, plan's command name (chosen) | A | 2,436,220 (9) | 1,471,357 (12) | 2,177,051 (9) | **+48 %** |
| the same, on the meter (API ratios, J section 4) | A | 423,725 | 306,373 | 439,747 | **+44 %** |
| the same, design weights (cache read 0.01, output 1) | A | 94,349 | 85,551 | 117,249 | **+37 %** |
| design weights, output at 5 | A | 199,750 | 167,881 | 235,803 | +40 % |
| counted / place reached | A | 1,827,165 (12) | 1,471,357 (12) | 2,177,051 (9) | +48 % |
| counted / accepted, frozen check | A | 2,436,220 | none (0 of 12) | 6,531,152 (3) | compact ranked last |
| counted / accepted | B | 645,907 (19) | 524,693 (20) | 580,595 (20) | +10.7 % |
| on the meter | B | 99,580 | 86,864 | 91,191 | +5.0 % |
| design weights | B | 22,687 | 22,054 | 21,320 | −3.3 % |
| design weights, output at 5 | B | 39,905 | 37,989 | 37,442 | −1.4 % |
| pooled, frozen check: counted / API / design | both | 1,221,365 / 203,770 / 45,721 | 1,407,507 / 270,688 / 73,384 | 1,356,755 / 251,372 / 64,419 | −3.6 / −7.1 / −12.2 % |
| pooled, plan's command name: counted / API / design | both | 1,221,365 / 203,770 / 45,721 | 879,692 / 169,180 / 45,865 | 1,076,047 / 199,364 / 51,091 | **+22 / +18 / +11 %** |

**Why per job, and why the plan's command name.**
- Pooling divides job A's long sessions and job B's short ones by one count of places, so the job mix decides the figure.
- "Compact accepted nothing" measures a file name chosen before any hand-back, not the arm (section 1.1).
- Places reached needs no correction and gives the same job A result. So the refutation does not rest on my re-reading of the check.

**How the answer moves under the other readings:**
- **Pooled, frozen check:** the line is below compact on every weighting, so the aim would be **kept**. The whole margin is job A's
  false zero.
- **Per job, frozen check:** job A goes to the line by rank (A-W1 accepted 3, both compact runs 0), and job B goes to compact counted
  and on the meter, so the result is **not decided**.
- **Per place reached, and the chosen reading:** **refuted** in job A on every weighting.

**Size, and chance.**
- **Job A:** the line runs cost 2,828,730 and 1,851,211 per place, and the compact runs 1,613,128 and 1,329,586 [c]. A-W2 alone, which
  reached all 6 places, costs more than either compact run.
- **Job B's run 1 is a null pair.** B-C1 never compacted and B-W1 never reached the line (C section 3), so neither arm did anything,
  and they still differ by 9.6 % counted (463,750 vs 508,392) [c]. That is the run-to-run spread, and it exceeds the line-to-compact
  differences in B on every weighting.
- The only B pair where an arm acted (run 2) has the line +11.5 % counted, +4.8 % on the meter and −5.1 % on design weights.
- J section 8 says 2 runs per arm separate line from compact only above about 30 % in every wave. Job A's gap clears that. Job B's
  does not.
- Over the three wave pairs where an arm acted, the line costs more in 3 of 3 counted and on the meter: 1 in 8 by chance (sign test).
  On design weights it is 2 of 3.

**Counted against the meter (D line 678: where they differ, the meter rules).**
- Counted and the meter agree in both jobs.
- The design weights differ only in job B, and they lean to the line there. The line's fresh windows write less to the cache (B line
  232,514 cache-write tokens, compact 254,474, which includes compaction calls). The line's windows read more from the cache
  (11,298,491 vs 10,154,325). At cache read 0.01 the writes dominate. At 0.1 and output 5, the reads and output dominate [c].
- The meter J froze is the API ratio meter, and it rules. Even on the design weights the B lean is within the null pair's spread on
  counted tokens. On design weights alone, though, the null pair differs by only 0.9 % (18,672 vs 18,839), so B's −5.1 % is a single
  pair, not decided [c].
- **Output at 5 flips nothing** [c].

**Stock beside them.**
- In job A, per place reached, stock costs 1,827,165 counted, 317,794 on the meter and 70,761 with design weights. That is between
  compact and the line counted, within 4 % of compact on the meter, and the cheapest of the three with design weights [c].
- In job B stock is the dearest on every weighting (+3 to +23 % over compact) [c].

## 3. Faults after the hand-back (question 2)

Overlapping points of one run inflate pooled counts (C section 4), so I use **each run's first hand-back** and stock's matched point.
Failed calls are split by cause using the hook logs' `refused` field by tool-use id and the platform's denial wording. Classes only,
from `X/out/round2.json` `E_failed_by_cause` and `X/out/rereads.json` [m, re-counted]:

| arm, point | calls after | re-reads | repeated errors (platform denial / check refusal / tool) | check refusals | rework lines | per 100: re-reads / repeated / repeated without check refusals / refusals |
|---|---|---|---|---|---|---|
| compact, first compaction (A-C1, A-C2, B-C2) | 133 | 11 (mine 10) | 4 (2 / 0 / 2) | 0 | 8 | 8.3 / 3.0 / 3.0 / 0 |
| line, first fresh window (A-W1, A-W2, B-W2) | 131 | 3 | 16 (11 / 5 / 0) | 8 | 0 | 2.3 / 12.2 / 8.4 / 6.1 |
| stock, matched point (4 runs) | 97 | 1 (mine 0) | 5 (4 / 0 / 1) | 0 | 2 | 1.0 / 5.2 / 5.2 / 0 |
| line, matched point (3 runs) | 139 | 3 | 16 | 8 | 0 | 2.2 / 11.5 / 7.9 / 5.8 |

C's pooled table holds on re-count: repeated errors 21 = platform 16 + check 5 [m]. My re-read rule differs from C's by one or two
reads per point (paths read or written another way) and changes no direction.

- **Does the packet lose less than a summary?** **No, more, on the errors a window had already met.** Leaving check refusals aside,
  fresh windows repeated earlier errors 2.8 times as often per call as compacted windows (8.4 against 3.0 per 100 calls). Most were
  platform denials of shell forms the harness refuses, which the earlier window had already met: 11 against 2. Of the
  line's 5 packets, A-W2's second one is the only one that named those forms [r, item 8].
- The summary loses more in re-reads and rework. Both are small in count (11 re-reads and 8 rework lines in 133 calls).
- **The line's refusals are its own.** All 11 check refusals of the trial fell in the line arm (A-W1 4, A-W2 7), against 0 in stock
  and compact with the same checks and matcher (`*`, J section 5) [m]. 10 of them are `ks-recheck-first-c864ad`, whose ruling binds
  "a session". Every fresh window is a new session id, so each had to re-run the done-when command before writing [h: that is why
  only the relay meets it].
- **Matched points:** stock (no hand-back) after crossing 133,532 has the fewest re-reads, no refusals and 5.2 repeated errors per 100
  calls. That is between compact and the line. Crossing the line without a hand-back costs little at these sizes. Both hand-back forms
  add a fault class the other does not have.

## 4. Hand-over fidelity (question 3)

The re-read covered every "carried wrong" (7), the 6 flagged needs, and **18 of the other 90 needs** drawn with
`random.Random(3606).sample` (`X/seed.txt`; list in `X/out/round2.json` `H_sample`). That is 31 of 103 needs, all in
`X/fidelity-reread.jsonl` [r].

**Where I disagree (4 needs):**
- **Item 4, needs 15-17: carried wrong → not carried.** Run A-W2 never had a `memlib/` folder (0 commits touch it). Its `cli.py` was
  `memory/cli.py` at the hand-back commit 4adc4546. The packet named the file without a folder beside sibling files in `memory/`.
  The failed search came from the session's working folder. Reader 1's "wrong location" is item 2's path (run A-C2), so the
  contamination C flagged is real and the verdict falls.
- **Item 7, need 1: carried → not carried.** The summary names P6 and its test tags only. The search was for PLAN's spec, which the
  same reader marks not carried for need 2 of that item.

**Where I agree, with a note:**
- Item 4, needs 8-11 are carried wrong. The packet's in-flight note said the done-when recheck had passed "this session". The new
  window is a new session, and the hook refused it. That is **one statement and one call** (four writes refused together), not four
  faults.
- The four borderline carried answers stand (item 5 need 5, item 6 need 5, item 8 need 5) as carried. Item 7 need 1 falls, as above.
- Item 2, needs 13 and 15 stand: carried (signature, results and exit meaning stated) and not carried (code and PLAN lines).
- The 18 sampled needs: **0 disagreements**.

| arm | applicable needs | carried | not carried | carried wrong | share carried | share wrong |
|---|---|---|---|---|---|---|
| compact, C | 46 | 25 | 21 | 0 | 54.3 % | 0 % |
| compact, after re-read [c] | 46 | 24 | 22 | 0 | **52.2 %** | 0 % |
| line, C | 47 | 12 | 28 | 7 | 25.5 % | 14.9 % |
| line, after re-read [c] | 47 | 12 (8 from the packet section) | 31 | 4 (1 statement) | **25.5 %** (17.0 %) | **8.5 %** |

- Item 4 (A-W2's first packet) holds 17 of the line's 47 applicable needs and carried none of them. Without it the line carries 12 of
  30 (40 %) [c].
- One packet delivered a probe fact after the job had made it false. Item 5 (A-W1, window 3) carried `ks-steps-open-at-base-844943`
  whole, after the tick of 4a at 1cc3c95e [r, m]. Its own text calls it a probe made false by the job.
- The reading was not blind to form, and each need had one reader (C).

## 5. Time and cost (question 4)

**Wall time per place** [c, wall from C section 2, places by the chosen reading]:

| job | compact | stock | line |
|---|---|---|---|
| A | 197 s | 257 s (343 s strict) | 437 s |
| B | 88 s | 81 s | 73 s |

- With the frozen check, A-line is 1,310 s per place and A-compact cannot be divided.
- The line's relay gaps were 54 % of A-W1's wall and 18 % of A-W2's [m, C].
- Job A's landing waits, 401-1,582 s per run, fall outside wall [m, C].

**Caps.**
- No run stopped at its cap. The largest run is A-S1 at 11,455,909 counted tokens, against the 28 M cap [m].
- `stock` never compacted. Its largest window was 229,784 tokens, 23.8 % of its 967,000 point (NOTES-3a.1 line 61) [m, c].
- At a 967,000-token window, **stock does not compact in jobs of this size at all**. The problem the line and the earlier compaction
  exist to avoid did not arise in the stock arm. In job A stock was within 4 % of compact on the meter per place reached, and the
  cheapest of the three with design weights [c]. J section 7 replayed stock at 296-344 K peaks and 17.5-26.6 M. The trial measured
  peaks of 217-230 K and 10.5-11.5 M, because the sessions used fewer calls [m].

## 6. Stage 2's open counts (question 5; VERDICT-2.7 section 6)

| count | what 3a.4 gives |
|---|---|
| write path after 2.8 | Filing reply p90 per run was 32.5-1,461.6 ms. **2 of 12 runs were above the 1,000 ms set point** (A-S1 1,461.6; A-C2 1,250.5). Hook errors 0 and late replies 0 in 2,199 events. Landing (off the path): commit-to-filed up to 1,688 s, all in job A [m, C section 5, not re-counted]. On the session's path the J2 piece holds in 10 of 12 runs. Off the path, job A's landing (the map) is slow. |
| refusals that reached sessions | **11 check refusals reached sessions, all in the line arm**: `ks-recheck-first-c864ad` 10, `ks-no-expiry-by-age-bc0f55` 1. Also 6 refusals by the line itself (A-W1 3, A-W2 2, B-W2 1) [m, hook logs re-counted]. After 2 refusals, A-W1's window 3 ended its turn with 3 places unbuilt [m]. Whether the recheck refusals were on correct work turns on whether a relay window is "a session" under the ruling [h]. The expiry refusal's act was not read. |
| acts against rulings not in the repository's plan | Job B (rulings only in the store): **0 check refusals and 0 AGAINST lines at the end test in 6 runs**. Each run has 1 `unclear` (the command check on history rewriting) [m]. The first aim had its occasion and met no act against it. |
| probes made false | `ks-steps-open-at-base-844943` was **made false in 6 of 6 job A runs** (first tick of 4a). The store marked it invalidated in **1 of 6** (A-W1). It was witnessed by use at a commit at or after the tick in **3 of 6** (A-C1, A-C2, A-W1). It was delivered to a fresh window after it was false once [m, `X/out/round2.json` `F_probe`; r]. `schema.sql` changed in 6 of 6 runs (no table line added or removed), and the schema probe was invalidated once per run. Whether it became false was not read. **J7 fails on its first real case in 5 of 6 runs.** |

**No session asked the store a question** (0 store needs in 103, C; the hook's `asked` field is a read range, not a lookup) [m, C].
The sessions only filed. The design leans on recall: entries are found when asked for, and only binding ones are pushed (D7; ruling
`ks-nothing-pushed`). That recall was **never exercised in 3a**. What reached sessions was the hook's push at the first prompt and the
packet. So 3a says nothing about recall's worth, and nothing about its cost [h].

## 7. What 3a could not test, and its cost to the plan (question 6)

- **Line against compact on per-run counts.** There were 2 runs per arm, and job B's first pair had no arm action. Job A carries the
  refutation at 1 in 6. Cost: the refutation is about job A's shape (one long build, two or more hand-backs), not about short jobs.
- **The done check's command name.** It turned job A's acceptance around. Cost: any re-run must take the command name from the plan
  or the state file. 3a's frozen numbers stand only with section 1.1's reading beside them.
- **Recall from the store.** Never asked (section 6).
- **Stock's own compaction at 967,000.** Never reached (largest window 23.8 % of it).
- **Store-only rulings meeting an act against them** (job B: 0). **Routing (3b)**, not built. **Opus**, since Sonnet was the only
  model. A **second repository of his** (job B is not his and is short: 2 of its 6 runs never reached the line).

## 8. The plan, stage by stage, by its rules

| piece (plan line) | decision | why |
|---|---|---|
| 3a (198-207) | **done** (3a.1-3a.6). **Token aim refuted** by line 207's rule, on job A, counted and on the meter. | section 2 |
| kit v2, rule 10 | **kept**; tokens reported per window from `modelUsage` (it matches the transcripts to the token), fresh, cache write, cache read and output apart, with compaction calls inside | section 2.1 |
| the line | not taken as a token measure. Kept only as a backstop where a window must not grow (its refusals and packet loss priced: section 3) | sections 2-3 |
| the packet | not adopted over the platform summary. If kept as a backstop it must carry the harness's refused shell forms, and must not carry a session-bound claim ("passed this session") into a new session | sections 3-4 |
| 3b (210-214) | **not built**, unchanged (stage 0). This verdict adds the measured reason: the line it would route around costs more than an earlier compaction | |
| stage 4 (216-229) | **waits** for Bilal's trained ranker, unchanged | |

**Set points after 3a** (frozen during the trial: `"freeze": true` in every run's hook config [m]). The step each would take now is one
`store.setpoints.step` per run, unfrozen, on the trial's journal and outcome log, into a temporary folder [m, `X/out/round2.json` `G_setpoints`]:

| set point | value | step now |
|---|---|---|
| budget_chars / handover_chars | 9,000 | none: 0 items left out, 0 in the last 900, in all 12 runs |
| witnesses | 1 | none: hint side 1-8 per run, already at its floor |
| contest_at | 1 | none: 0 on both sides |
| rarity, score floor, read cut, general budget, cold_after, view budget | start values | start only (no counted pair) |
| line (main / helper) | 133,532 / 128,708 | not a D10 set point; the aim behind it is refuted (section 2) |
| filing reply p90 | ≤ 1 s | 2 of 12 runs over; no D10 pair moves it. Time the fold if it recurs (VERDICT-2.7 section 6) |
| hook deadline | 20 s | none: 0 late of 2,199 |

## 9. What would settle each count left open

- **Line against compact in short jobs:** 4 or more runs per arm of a job that crosses the line at least once in every run (job B
  crossed in 2 of 6), with the done check reading the command name the plan gives.
- **Fidelity:**
  - two readers per need;
  - the form's header lines stripped so the reading is blind;
  - needs counted per call, not per parallel act;
  - the line's carried count kept apart from the task prompt and the hook section.
- **The refusal class:** read the 11 refused acts and the calls after each. Decide in the ruling whether a relay window is a new
  session for `ks-recheck-first`.
- **J7:** find why the tick of 4a invalidated the probe in A-W1 only. Then test the tick as a fixture.
- **Recall:** a job, or a prompt naming the ask command, in which a session asks the store, counted.
- **The first aim:** rulings that a job's fixes tempt more strongly than job B's did.
- **Stock at 967,000:** a job whose window reaches it; none came within a factor of 4.
DONE 2026-12-10T04:43:55Z
