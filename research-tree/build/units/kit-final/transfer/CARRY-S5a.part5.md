
---

## Part 5. The five lists

## (a) Entries not carried

Forty entries, in two groups. Every other entry of the accounts stands in the "From" line of one mechanism.

**1. Notes of what had not been read, or was not on disk (37 rows of the old account).** They say what a reader
left out; none is a mechanism. Where the reading has since been made, the place is given.
- Parts of texts that the old account's readers left unread: A4-067 (the first research system's other sections),
  A4-068 (the second system's seven case studies), A4-069 and A4-070 (laboratory results and tables of results,
  passed over), A4-071 (the planner's algorithm section and appendices: read since by `ACC-O4`, S5a-33 to S5a-35),
  A4-082 (supplementary figures not on disk), A4-083 (the screening platform's later Methods: read since, the old
  account's "C3, added", S5a-8 and S5a-27), A4-084 (laboratory results, passed over on purpose), A5-091, A5-092,
  A5-093, A5-094, A5-095, A5-096 (reference lists, appendices, supplementary notes, figures, and the sections on
  conditions and outcomes left out on purpose), A6-049 (four parts of the dissertation), A6-073, A6-085, A6-094,
  A6-101 (the parts of the four archives not opened; session S3b carries the new readings of the archives).
- Texts on disk that the old account did not read: A4-072 and A4-078, A4-080, A4-081 (four texts read since for
  session S5b's accounts), A4-073 (read since: the old account's B3, S5a-36), A4-074 and A4-075 (two texts whose
  readers in this round were stopped by the platform's safety check before an entry was written: still unread),
  A4-076 (read since by `ACC-P07`: S5a-31, S5a-41, S5a-45, S5a-46, S5a-52, S5a-53), A4-077 (read since by
  `ACC-P05` and `ACC-P06`: S5a-37 to S5a-44, S5a-52), A4-079 (read since by `ACC-P11`: S5a-47 to S5a-51, S5a-54),
  A6-020 (a second copy of the accelerator study).
- Texts sought and not on disk when the first reader closed: A4-085, A4-086, A4-088, A4-089 (had since: the old
  account's C8, C4, C5 and C6), A4-090 (two workflow systems: one is C12, S5a-16 to S5a-18; the other is among
  the texts of sessions S2 and S5b), A4-087 (the joint-calling paper: not had), A4-091 (a table of repositories
  with sizes: in no account).

**2. The course of one project, not a mechanism for doing one job (3 rows; not opened).** A6-043 (the author's own
judgment of what went wrong: the scope was widened before the first parts were hardened, "the biggest barrier to
adoption ... was that we failed to deliver concrete wins that users could deploy early on"), A6-045 (over 90,000
lines from more than 75 contributors, 3 to 5 at any time), A6-047 (a planned hardware library, "a 2-10x
performance improvement", stated with no conditions).

Inside carried entries, what was left where it stands: the chemistry in three entries of `ACC-P06` beyond the size
of a check or a spread; the version numbers in one entry of `ACC-P05`; the tables that `ACC-P05` says are
extracted out of line; the closing notes of `ACC-P07` and `ACC-P11` that are not entries (the withheld code; the
production servers).

## (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| ceiling of one database node handing out jobs | 5 to 6.5 a second (300 to 400 a minute); packing adds about 20 % | fireworks-2015 lines 685 to 687 [opened] |
| typical use of that system | jobs of 600 to 360,000 s, 50 to about 2,000 at once | fireworks-2015 lines 696 to 700 [opened] |
| heartbeat; a run is lost after | 3,600 s; 4 x 3,600 s | `fw_config.py` lines 52, 53 [opened by search] |
| a reserved job not started is released after | 14 days | `fw_config.py` line 57 [opened by search] |
| wait for a workflow's lock; a worker's sleep when nothing is ready | 300 s; 60 s | `fw_config.py` lines 60, 63 [opened by search] |
| failure rate of the codes that system runs with standard settings | about 10 % | A6-054 [account] |
| screening platform: wait before taking the list; a loser's sleep; a silent holder is dead after | 3 to 10 s; 10 to 30 s; 300 s | `all.ctrl` lines 134, 136; `prepare-todolists.sh` lines 331 to 362 [opened by search] |
| screening platform: the list's pieces; items a queue; items a refilling step | 10,000 collections; 100,000; 10,000 | `all.ctrl` lines 97, 105, 110 [opened by search] |
| screening platform: wall time; steps a job; queues a step; no new collection under | 7 days; 1; 8; 10 minutes left | `all.ctrl` lines 19, 27, 39, 127 [opened by search] |
| screening platform: time an item; one processor for a billion items; 10,000 processors | about 5 s at the fastest setting, 15 s on average; 475 years; about two weeks | virtualflow-2020 lines 24, 69 [opened] |
| volunteer client: pause between receivers; wait after the n-th failure; limits | 5 s; 2^min(9, n) s; under 10, none while asking for work, 50 for handing in | `Unit.cpp` lines 78, 1036 to 1038 [opened by search] |
| volunteer client: a unit is stalled after | ten reporting intervals, at least 10 minutes, at most 1 hour | A6-098 [account] |
| volunteer project, February 2009 | about 400,000 machines, 70 work servers, over 350 terabytes | A5-052 [account] |
| the volunteer unit of work | about 100 K of transfer, hours to days of computing | foldingathome-genomeathome lines 151 to 153 [opened] |
| workflow engine: tries; first wait and factor; wait to see a result; missing checks | 2; 2 s and 3; 30 s; the third | A6-077, A6-079, A6-080 [account; defaults not opened] |
| workflow engine, the large run | 32,000 cores, 90 hours, 368,000 jobs, $1.30 a sample, over 2,000 terminations | toil-2017 lines 283 to 285, 323 to 325 [opened] |
| balanced regions: margin; processor use | 3 kilobases; 92 % against 46 % and 30 % | churchill-2015 lines 72, 25 [opened] |
| map, sort, reduce: piece sizes; preparation of the input | about 60 MB and 2.5 million letters; about 1.5 hours | halvade-2015 lines 70, 88 [opened] |
| cluster engine: splits of one genome's file at 128 MB; most tasks of one input | 500 to 1,500; 935 | nothaft-thesis-2017 lines 1155 to 1156, 3076 [opened] |
| cluster engine: differing bases against the standard tool | 5,000 of 180 billion | nothaft-sigmod-2015 lines 388 to 389 [opened] |
| short runs: what 100 graphics processors give | 10 microseconds a day in total, a millisecond in three months | msm-schwantes-2014 lines 297 to 300 [opened] |
| hypothesis system: rating of a new item | 1200 | ai-co-scientist line 949 [opened] |
| world-model system: tasks a cycle; cycles; hours; data | up to 10; up to 20; up to 12; about 5 GB | ai-kosmos lines 15, 24, 88, 1005 [opened] |
| judged ranking: comparisons above 25 items; the judge repeats itself; people | 300; 88 %; 61 % | A4-014, A4-015 [account; not opened] |
| tree search: the set that counts as available; an example plan | 423,731 items; six steps in 5.4 s | plan-segler-mcts lines 283, 290 [opened] |
| best-first planner: budget; a call; ways returned per call | 500 calls; about 0.3 s; 50 | plan-retro-star lines 358, 393; O4-1 [opened; account] |
| planning suite: nodes a search; plans returned | 5,000; 200 | plan-askcos lines 497, 432 [opened] |
| agent tree: depth; one session's tokens, time and price; the model's window | 6; 3,250,167, 2,878 s, 9.805 USD; 200 K | ai-el-agente lines 473, 2409, 479 [opened] |
| agent tree: cores a job on a 48-core machine | 16 asked; 4 to 24 advised | P06-5 [account] |
| literature agent: a text chunk; its summary; chunks ranked; summaries in the answer | 2,250 tokens; 200 to 400; 30 (25); 15 (5) | ai-paperqa2 lines 724 to 725 [opened]; P11-3, P11-4 [account] |
| literature agent: candidates a search; link step: score, fraction, cap | 12; 8, one third, 12 | P11-2, P11-6 [account; lines 795 to 822 opened] |
| literature agent: price a question; an article | $1 to $3; $4.48 and 491.5 s | P11-1, P11-9 [account] |
| literature agent: tokens a paper by two parsers | 16,040 and 8,903 | P11-10 [account] |
| laboratory planner: commands; turns in the game | 4 (a fifth in one study); 20 | P07-1, P07-10 [account] |

## (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

Nothing here contradicts the record outright. Rows 6, 7, 8 and 17 change what a statement of it can be taken to
say; the others confirm a line by opening its place, or add a size.

| # | lines of `TRANSFER.md` | what the record says | what these accounts give | block |
|---|---|---|---|---|
| 1 | 263 to 264, 311 to 320 | 13-fold from 8 to 192; s is the designer's to cut (30 % to 92 %) | opened. By the paper's two ratios s was about 0.5 % against about 6 % [mine]. At p = 4 that is 3.9 against 3.4: the price of s is small at the width a window sustains and large in a burst | S5a-1 |
| 2 | 273 to 279 | more pieces than workers; too few pieces balance badly | opened. Pieces per worker in the field's runs: 21 to 26 at 92 %, 7 to 15 at 90 %, 3.5 to 7 at 70 % [mine]. The 75 % of a two-minute job spent being scheduled, [account] in the record, is opened | S5a-5 |
| 3 | 279 to 281, 639 to 640 | the rule of thumb on concurrency; 5 to 6.5 a second | opened. The rule keeps the centre at about a sixth of its ceiling [mine] | S5a-16 |
| 4 | 645 to 651 | one dispatcher program holds; the centre that binds is one made of model turns | the field's own rule gives the same, with the size at which a model's turn in the hand-out binds: about one start in five minutes [mine] | S5a-16 |
| 5 | 282 to 284 | the list read once per job: 48,384,000 times fewer accesses | opened; the arithmetic checks. The kit's thing with the list's latency is the cache entry, not the ledger | S5a-7 |
| 6 | 522 to 529, 583 to 584 | the law of waiting; racing does not give M-fold speed | in tries: the gain is (1 - (1 - q)^M)/q, near M only while M q is small, never above 1/q [mine]. That is the statement of the record for a large q; for a small q the gain in rounds is near M | S5a-24 |
| 7 | 542 to 545, 568 to 570, 601 | first choice right 33 to 53 %, one of ten 56 to 85 %; dependence "Not known: Q9" | the two figures together say ten candidates of one proposer were worth about 2 to 2.5 independent tries [mine]: a size for dependence, from another field | S5a-36 |
| 8 | 840 to 844, 1294 | the world model; row 3 lists the cell alone on the side of "held for the next round" | opened. That agent system proposes tasks only between cycles: it stands on the cell's side of row 3 | S5a-29 |
| 9 | 833 to 839, 853 to 859 | too coarse a record errs one way; finest at the transitions | opened. A second error pulls the other way (too fine for the data is noisy), so fineness has an optimum; merging fine records afterwards is "discourage[d]"; the next wave starts evenly over the known states | S5a-26 |
| 10 | 845 to 847, 866 to 867 | any worker may be lost; 2.5-fold | opened. The terminations were about 0.5 % of the jobs; the run's own demand moved the price | S5a-20 |
| 11 | 1163 to 1167 | shared facts belong once in the shared prefix | the same system also does the reverse for a large shared text (the needed part put in each record so the whole is not sent to all): one law with two sides | S5a-13 |
| 12 | 1158 to 1160 | in the code: rename; 3 to 10 s; 300 s | confirmed by search in the archive | S5a-7 |
| 13 | 1170 to 1172 | two tries; 2 s times 3; memory doubled | the multiplying wait and the doubling are in the code by search; the default values are still on the account | S5a-19 |
| 14 | 1175 to 1176 | stalled after ten intervals | still on the account. Added from the code: the count of retries is cleared after two minutes of running | S5a-18, S5a-19 |
| 15 | 506 to 507, 1139 to 1141 | the judge repeats itself 88 % of the time [account] | still [account]: the text is the one the safety check stopped a reader on, and it was not opened | S5a-30 |
| 16 | 457 to 458 | the recurring fault is written into every later review | opened. The same lines add that the generator takes this feedback "selectively to avoid over-fitting" | S5a-28 |
| 17 | 818 to 821 | a model also does wrong work that passes a weak check; whether it can tell what to hand back is not known | two measured cases from other tasks: a repair that passed by dropping what was asked; and, with the right to refuse, 66 % right, 21.9 % handed back, 11.6 % wrong [mine] | S5a-42, S5a-50 |
| 18 | 472 to 476 | independence is listed pair by pair | two like passes over five files caught none of five faults of a kind neither looked for; agreement with a model was about 10 points higher when its reasoning was shown | S5a-41, S5a-54 |
| 19 | 208, 220 to 223 | Q6: 13 to 39 on reading sessions; for a worker that writes code not known | another maker's agent tree that writes and runs code: 15.9 tokens spent per token held at the end [mine, from opened figures]. Not this platform's meter | S5a-37 |
| 20 | 1178 to 1180 | a few fixed ways of reaching the code | opened. The later critique carries too: stock tools run side by side gain speed and leave the overhead | S5a-11 |
| 21 | 1184 to 1187 | slow pieces flagged by a cheap count | opened in part. Added [mine]: the tail rules only when p > N/k; below that, order alone is enough | S5a-10 |
| 22 | 1168 to 1169 | unwritten rules of order found only by rebuilding [account] | opened: 5,000 of 180 billion, with the cause in the paper's words | S5a-15 |
| 23 | 1153 to 1155 | many small instances, 2.5-fold [account] | opened (48 hours against 120) | S5a-6 |

## (d) New places where two mechanisms compete

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | what stands between two steps on one place | a record after every step, so that any worker can redo or go on from it (S5a-20, S5a-22; the record's group 8) | the steps chained on one cached prefix with nothing written between (S5a-8, S5a-21) | the tokens of writing and reading the record again per step, against the chance of loss per step times the cost of starting over; Q3 |
| 2 | the slow place | found before the round by a count, cut finer and started first (S5a-10) | a second start that fires on it during the round (the record's group 2) | whether a count from the map ranks places by time (the share of the slowest caught), and the tokens of a second start against those of a finer cut |
| 3 | how what a place needs is found | a few fixed patterns made by programs (S5a-11) | the worker's own order of search, with a status and a stop rule (S5a-47) | reads of what was not given per place under the fixed patterns, against the tokens a searching worker spends per place |
| 4 | a plan changed while it runs (the record's row 3, further) | at once, by a closed list of actions, allowed only before a dependent has started (S5a-17) | only between cycles (S5a-29) | the record's measure for row 3, and the share of inserts that arrive after a dependent started |
| 5 | where a fact needed by many places sits | once in the shared prefix (S5a-13) | the needed part in each place's own text (S5a-13, S5a-2's margin) | the fact's size, the number of places, and r (Q3) |
| 6 | a batch of like items that failed alike | one repaired as the template, the repair copied to the rest (S5a-42) | each discarded and made again by itself (the record's group 3, point 4) | whether the items of one request fail for one cause (the record's row 7), and faults found later after a copied repair |
| 7 | the last step over all places | one model reports on all (S5a-40) | a program collects a record per place (S5a-3) | items missing from the report against the number of places |
| 8 | the strength of the look that makes summaries and scores | the cheaper model, as for locating and extracting | the strongest, as the field found for that step (S5a-48) | accuracy of the opening decision with summaries made by each model, on the kit's own texts |
| 9 | choosing among several that pass (the record's row 1, further) | the first to pass | grouped, measured cheaply, then dearly on request (S5a-36); or judged in pairs at M (M - 1)/2 looks (S5a-30) | the record's measure for row 1, and the looks each form spends |
| 10 | a check before the batch is sent | each layer reads the inputs again (S5a-41) | the first item is run for real before the rest (S5a-41) | faults caught per token by each |

## (e) What would have to be measured, cheapest first

1. From transcripts already on disk, no run: tokens spent per token held at the end, and hand-over events per
   acting event, for this repository's own helper sessions that write code; to set beside 15.9 and 1.6 (S5a-37).
2. The share of single requests whose output fails a fixed form, per model: a few dozen requests each (S5a-45).
3. How a token read from the cache and one written to it weigh on the meter (Q3; the record's first). S5a-7,
   S5a-8, S5a-13 and S5a-27 each end on it.
4. Whether a program can see a request's progress before it ends: read on the platform's pages (S5a-18).
5. One reduced job at widths 1, 2, 4 and 8, each width repeated: time, tokens, the share of time in the steps all
   places pass one at a time, and the share of places whose check outcome changes with width beyond its change
   between two runs at one width (S5a-1, S5a-4, S5a-9).
6. The spread of times per kind of place, and whether a count from the map catches the slowest twentieth (S5a-10).
7. Dependence by the field's own two figures: the pass share of a first attempt, and the share of places where at
   least one of M attempts passes; from them the number of independent tries that M are worth (S5a-36, S5a-24).
8. With the right to hand a place back named: the shares done right, handed back and done wrong (S5a-50).
9. Items missing from a hand-back written by one model, against the number of places (S5a-40).
10. The same look with and without the writer's reasoning in view: the change in how often it agrees (S5a-54).
11. Summaries made by each model tier: how often the decision to open a node on the summary is right (S5a-48).
12. Reads of what was not given, per place, under two fixed patterns (S5a-11); the record's measurement 14.
13. The size of any comparison of designs, which is arithmetic and not a measurement: to tell two designs apart by
    10 points near a pass share of 0.8 takes about 120 jobs for each [mine] (S5a-52).

## Limits of this file

- **Opened by me:** the places named in each "Opened" line; for the old account, the lines behind every law and
  size that is carried into a "Law carried" or "Size carried" line, with the exceptions that follow.
- **Carried from the old account without opening:** S5a-12 and S5a-14 whole (the dissertation's and the report's
  lines on the schema, on projection and on storage); S5a-30 whole (the text on which the safety check stopped a
  reader; not opened on purpose); in other blocks, each statement marked [account], among them the engine's
  default values (S5a-18, S5a-19), the counts of flagged blocks and the run times of S5a-10, the 165 minutes of
  S5a-9 and the accuracy figures of S5a-36. No size for the kit is computed from an unopened figure except in
  S5a-36, where the two accuracy ranges are [account] and the block says so.
- **The four archives** were searched for the constants named, not read; session S3b carries their new readings.
- **The three partial accounts** hold one text each of two (P07, P11) or of three (O4). Nothing of the texts they
  did not reach was opened: two agent systems for chemistry and biology, the rest of one research system, and the
  tree-search planner's unread parts.
- **Every size for the kit is my arithmetic** on a field's law; none is a result. Where it uses a field's figure
  as if it were the kit's, the line says "for illustration".
- One head, of the same model as the readers of the accounts. Nothing here has been checked by a run.
