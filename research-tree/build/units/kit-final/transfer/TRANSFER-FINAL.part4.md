
## 6. What changed against `TRANSFER.md`

From the thirteen lists (c) (237 rows) and the hand-backs. Line numbers are those of
`research-tree/build/units/kit-redo/TRANSFER.md`, which is not edited. Rows that touch the same lines are joined.
Table 6.1 holds the contradictions and what stands beside them: statements that no longer hold, and figures or
wordings that the sources do not bear out. Table 6.2 holds the sharpenings and the confirmations, in the order of
the record's lines. The cell "the session's word" in 6.1 keeps what the carrying session itself called the change.
Both tables rest on the lists, read whole; the blocks hold the places.

### 6.1 Contradictions, statements that no longer hold, figures and wordings the sources do not bear out

| # | lines | what the record says | what the sources say | blocks | the session's word | from |
|---|---|---|---|---|---|---|
| 1 | 1031 to 1033 | with any k of n pieces enough, all are recovered "in an expected H(n) - H(n - k) reads" | the count is n(H_n - H_(n-k)); opened in two texts, of which the one the older account read prints it without the n; the sum of the waits gives the n | S6a-11 | contradicted in the factor | c:S6a#1 |
| 2 | 889 to 893 | one walk serves every body of a cell; "about a factor of two faster" at fixed accuracy | the guide says shared lists "must be somewhat longer for a given accuracy" and that the factor of two needed "tighter coding" as well; the later form: 20 % more far uses, a few times the near ones, at most about two at equal accuracy, slower for flat systems at large angles | S7-6 | contradicted as to cause | c:S7#1 |
| 3 | 1230 to 1233 | "a parent waits by events, not polling"; a lost worker's task queued again after two missed heartbeats; doubling waits, then a pause | the code waits by event and by a poll every 60 s as a fail-safe; the two missed heartbeats are the broker's rule (the code sets 600 s; 2 s and 6 s in its second broker); 20 s x 2^(N - 1), 5 attempts, 300 s to the pause. Beside it: three times faster than polling on 400 chains; the same system polled in 2015; under polling one internal step moves per interval; the platform's own events are named (a subagent's end, a session going idle, a script's output line, a message; none for the meter) | S3b-26, S3b-19, S3b-23, S2-27, S5b-15, S4a-32, S4b-25 | contradicted in part; sharpened | c:S3b#7, c:S2#8, c:S5b#13, c:S4a#15, c:S4b#14 |
| 4 | 1142 to 1143 | one agent choosing batches over rounds, with a critic (the old account: "A second model, the critic") | the critic is called with the proposer's own model and is off by default; results cross a round and replies do not | S3b-35, S3b-32 | contradicted | c:S3b#9 |
| 5 | 206, 385, 724 (Q4) | the cache "lapses after 5 minutes without a hit for helpers, forks and workflow agents, after an hour for a main conversation; one machine, one directory" | five minutes after its last use; an hour for workers only by a user's setting; a main conversation has the hour only on a subscription inside the plan's included usage and drops to five minutes past it; four breakpoints a request; a minimum length below which nothing is cached and no error returns; one cache per model; "one machine, one directory" is an effect of what the program puts in the prompt | S4a-3, S4b-8 | sharpened and in part contradicted | c:S4a#1, c:S4b#4 |
| 6 | 715 to 729, 759 to 760 | text already paid for, and model strength, each have the pinch's structure; two cascades give two floors | a cached prefix is not used up when read, so for text nothing cascades and only a floor (a count) carries; for model strength the cascade needs a separate supply per tier, and on one meter with weights there is no pinch; the two cascades cross, because each model has its own cache and text shared across k models is written k times | S6b-1, S6b-2, S4b-8, S4b-16, S4a-5 | sharpened (the state file of the round lists it among what does not hold) | c:S6b#1, c:S6b#2, c:S4b#11, c:S4a#8 |
| 7 | 273 to 275 | pieces outnumber workers: "1,552 and 1,261 tasks for 59 or 64 workers" | 1,261 is what a rule left in comments gives by the amount of data (50 x 1.68 x 15 = 1,260); the live rule is 1.845 pieces per slot with a floor of 26 (108 at 59 slots); the first phase's count is the number of 60 MB files | S3b-1, S3b-8 | sharpened; the figure is not the live rule's | c:S3b#1 |
| 8 | 639 to 642 | one scheduler about 10 jobs a second; nested ones "23.5 and 48 times more" | the 10 a second is on a real ensemble, where nesting gains "an order of magnitude"; the 23.5 and 48 are from another test with jobs that exit at once (370 and 760 a second over a base of about 16) | S2-19 | the figure is set against the wrong base | c:S2#1 |
| 9 | 658 to 660, 1226 to 1228 | a manager is hungry "while waiting tasks are fewer than the larger of 10 and twice the workers"; outliers "cut off and retried" | the source gives two tuning values and not how they combine; the cut-off is a multiplier of the average task time, 2 in the example, and it is off by default | S2-23, S2-11 | the wording is the old account's reading | c:S2#2 |
| 10 | 983 | conflicts "fall from 67% to 18% of runs" | the source disagrees with itself: its body prints 67 % to 18 %, its appendix 65 % to 15 % | S3a-10 | figure differs inside the source | c:S3a#4 |
| 11 | 992 to 994, 1002 to 1003 | "Every remedy that was measured to work acts before the write ... None acts after"; two to eight writers | three remedies at or after the write have measured, smaller effects (the version check at the write; sync points over a queue, 16 to 32 at 2.23 times the tokens; a reconciler, 9 to 19); the largest effects remain before the write. Accounts from practice at 16 and at hundreds of writers, not measured in the papers' sense; one of them accepts a steady low error rate inside the run, against lines 464 to 465 | S3a-1, S3a-8, S3a-12, S5b-34, S5b-35 | sharpened; "None" does not stand | c:S3a#6, c:S5b#15 |
| 12 | 999 to 1000 | "a model that resolves the merge passed 16 %"; the merger session as the weak path | the resolver of that study is a model of half a billion parameters; the 16 % does not measure a join made by a session of the working model. Beside it: the field's alternative (regenerate from the present base) with a table for when; the platform's copy per writer is checked by path and command text | S3a-12, S1-47, S1-44, S4b-22 | sharpened | c:S3a#7, c:S1#13, c:S4b#18 |
| 13 | 935 | a border shifts the odds of contact "two- to three-fold" | "around 2-4-fold" in the 2019 review; the two-to-three wording was not found at the lines opened | S8a-19 | wording not found | c:S8a#4 |
| 14 | 1199 to 1200 | references within about 5 seconds count as one; history kept about 200 seconds | the 200 s is twice a ratio of prices that moved five-fold in eight years; the 5 s was not found at the places opened and is not carried | S7-20, S7-21 | figure not found | c:S7#10 |
| 15 | 1245 to 1248 | Parsl: "use up 23.6 % for a 9.9 % longer run" | opened: 68.15 % to 84.28 %, and 301 s (the 331 s is on the account); the guide's inequality signs are lost in the copy; the cache key differs between the paper and the current guide | S2-22, S2-5, S2-28 | figure differs from the account's | c:S2#7 |
| 16 | 903 to 905 | "five levels, about 40 summaries" for 10,000 symbols at fan-out 8; the prefix "grows as the logarithm of the code's size" | the depth agrees (5.2); by the tree code's list per level it is 150 to 780; by the tree of scales 35 at a fan-out of 8 and 25 at 3; the logarithm is the case of equal text at every level, one of three (a power where parents are larger than children, bounded where they are smaller) | S7-3, S8b-8, S8a-3 | sharpened, three ways | c:S7#4, c:S8b#2, c:S8a#8 |
| 17 | 840 to 844, 1294 | row 3 of section 5 lists the cell alone on the side of "held for the next round" | the agent system with the shared world model proposes tasks only between cycles: it stands on that side too | S5a-29 | changes what the row can be taken to say | c:S5a#8 |
| 18 | 63 to 64, 1216 to 1219, 1376 to 1377; 1212; 1200 to 1201, 1211; 1110 to 1111; 1194 | the structure of code has no account and blood vessels have none ("Nothing is carried"); part 2 of the database account is owed and the tree-code account partial; from K10 nothing is carried; none of the tree's fields was opened at its source | no longer so: 340 entries on the structure of code, 322 carried; two vessel accounts, 116 of 144 entries carried; both accounts written since; the deck's two-stage evaluation carried with the order of design; the sources of all five old tree accounts opened at the places the blocks name | S1-1 to S1-50, S8a-1 to S8a-16, S7-19 to S7-30, S6b-5 | no longer so | c:S1#1, c:S8a#1, c:S7#12, c:S6b#16, c:S8b#14 |
| 19 | 942 to 947 and 55 to 56; 939 to 940 | grid cells: "the limit does not bind and nothing is carried"; the fold: "No law carries" | the first holds for the capacity of keys a program makes; four laws of the same field lie outside it and are carried (drift of a state kept up by increments, the tree of scales, the price of reading a code back, what splits and what needs the whole). For the fold three laws are in the accounts with their sizes; each still needs the kit's own measurement | S8b-1, S8b-3, S8b-4, S8b-7, S8b-8, S8b-10, S8a-17, S8a-20, S8a-24 | sharpened, not contradicted | c:S8b#1, c:S8a#2 |
| 20 | 1221 to 1255, 1257 to 1258, 1210 | the field entries of laboratory software, agent systems, the learning bank and the immune repertoire | incomplete: by the map 19 of the 50 laboratory mechanisms were absent or a pointer only; 14 mechanisms of the agents account and 29 of the learning bank had not reached the record; the immune field's law of count and local rule were pointers. All carried now | S2-1 to S2-42, S3a-2 to S3a-8, S3a-38, S3a-43 to S3a-56, S8b-30, S8b-32, S8b-39 | carried now | c:S2#17, c:S3a#14, c:S8b#13 |
| 21 | 782 to 783 | the returning item "cannot wait in the queue for itself" (Zukerman, lines 15054 to 15056) | the words were not found in that copy by the session's search (a line break may hide them); the load law itself was opened at lines 15066 and 15236 | S3a-43 | not found; not contradicted | c:S3a#15 |

### 6.2 Sharpenings and confirmations, by the record's lines

| # | lines | what the record says | what the sources add | blocks | from |
|---|---|---|---|---|---|
| 1 | 53 to 56, 564 to 567 | the field's extreme width is not what the kit needs | the improving stage is narrow in the field too (50 to 200 founders a pool); the width belongs to the standing set | S6a-19, S6a-27 | c:S6a#11 |
| 2 | 203 (Q1) | 20 helpers per session; 16 workflow agents, settable 1 to 256 | confirmed as read; at the limit the spawn fails and the error says not to retry; resumes and forks pass the limit; depth 3 layers; 4,096 items a call and 1,000 agents a run; S4a's pages change nothing in it | S4b-7, S5b-38, S4a-9 | c:S4b#1, c:S5b#5, c:S4a#20 |
| 3 | 204 (Q2) | the meter is not a published size | still not published; two windows (rolling five-hour, weekly) shared by all models and the chat products, model-family limits beside them; at the limit the default is to wait | S4b-7 | c:S4b#2 |
| 4 | 205, 746 to 748 (Q3) | not known; "If a cached read weighs nothing ... if it weighs like a fresh token" | both ends are excluded by the pages' wording (a cached read draws usage, below the input rate); the ratio is still not given; the one-hour life has a dearer write; a weighting in use elsewhere is 1, 1, 0.1, 5 | S4b-1, S4b-8, S3a-28 | c:S4b#3, c:S3a#2 |
| 5 | 207, 1315 to 1316 (Q5) | "assumed yes" | read, with conditions: yes for a mod's own requests, for a fork against its parent, for parallel sessions in one directory; no for a fresh subagent against its parent; four ways it fails without an error; workflow helpers are held until the first response begins, at most 5,000 ms. Not exercised | S4a-2, S4a-3, S4b-3, S4b-4, S4b-8, S5b-38 | c:S4a#2, c:S4b#5, c:S5b#4 |
| 6 | 208 to 209 (Q6, Q7) | 13 and 32 to 39 on reading sessions; for a worker that writes code not known | others' counts on coding runs: 11 to 35 tokens re-read per token taken in; 15.9 spent per token held in another maker's agent tree; 18.4 in the page's own example. The platform hands a program the four counts of every request; the Agent tool's `totalTokens` is not a total across the run | S3a-8, S3a-28, S5a-37, S4b-1, S4a-7 | c:S3a#1, c:S5a#19, c:S4b#6, c:S4a#5 |
| 7 | 211, 437 to 441 (Q9) | how alike attempts fail is not known | a cause and a split: the part of the error that belongs to the cut falls as M^(-1/2) under cuts drawn anew; the rest does not | S7-16 | c:S7#15 |
| 8 | 216, 1317 to 1319 (Q14) | "not known here" | answered in part: a single request with no conversation around it exists, sent by a program inside a session on the session's credentials, with no tools; no slower, cheaper class is named; a bare headless run does not use the subscription login. The pilot pattern says what Q14 decides | S4a-1, S4b-2, S4b-5, S2-12 | c:S4a#3, c:S4b#7, c:S2#11 |
| 9 | 220 to 223 (R1) | a worker of n requests pays the sum of its windows | the form n x w0 + a x n(n - 1)/2; the published loops bound n alone; a meeting's input grows with the square of its turns; the single request's prefix holds nothing the kit did not put there, a worker of the session kind carries its always-loaded set on every request | S3b-29, S3b-56, S4a-1, S4a-4 | c:S3b#11, c:S4a#6 |
| 10 | 230 to 238, 316 to 319 (R3) | width is a rate of tokens | agrees with the platform's page (ten agents in parallel use quota roughly ten times as fast); a vendor's figures: a system of helpers at about 15 times a chat's tokens against 4 for one agent | S4b-7, S5b-36 | c:S4b#8, c:S5b#16 |
| 11 | 263 to 264, 311 to 320 | 13-fold from 8 to 192; s is the designer's to cut | opened: s about 0.5 % against about 6 %, which at p = 4 is 3.9 against 3.4; a floor under s (precise locating does not parallelise); W/S at most 4.8 as jobs were then cut; a wider run is not guaranteed faster; the overhead in four parts, each with a law | S5a-1, S1-14, S1-39, S1-40, S7-15 | c:S5a#1, c:S1#7, c:S7#13 |
| 12 | 266 to 272 | three devices for items at a border | two more forms in code: duplicate to every piece touched and keep the highest score; flank, then trim each output to its own stretch | S3b-6 | c:S3b#3 |
| 13 | 273 to 281, 639 to 640, 1298 | a fixed rule into equal pieces; more pieces than workers; a best piece size; the rule of thumb on concurrency | three cuts in one code and a hand-out heaviest first; pieces per worker 21 to 26 at 92 %, 7 to 15 at 90 %, 3.5 to 7 at 70 %; a second measured case of a short stage that slows; two further rules (the outermost independent level; a split after k start costs); a law on the other side (every overhead falls as the grain grows); the rule of thumb keeps the centre at about a sixth of its ceiling | S3b-2, S3b-3, S3b-4, S5a-5, S5b-1, S1-7, S1-41, S7-15, S5a-16 | c:S3b#2, c:S5a#2, c:S5b#1, c:S1#8, c:S7#14, c:S5a#3 |
| 14 | 282 to 284 | the list read once per job | opened; the arithmetic checks; the kit's thing with the list's latency is the cache entry, not the ledger | S5a-7 | c:S5a#5 |
| 15 | 295 to 296, 325 to 326 | the margin as fixed, read-only text; a registered read across a border measures the margin | valid only for reads whose last writer in the round is no one; the platform registers reads made with its read and search tools only, so a count of misses is a lower bound; reads across a border of the field's kind are expected | S1-8, S4a-16, S8a-19 | c:S1#2, c:S4a#17, c:S8a#6 |
| 16 | 297 to 303, 1302, 1414 to 1427 | the cut by a program; the five questions of section 9 | answered in kind: a superset where names resolve statically; the invisible links named; the size of the over-report in no text, with three numbers that give it computable from the code; D98 a rule with a named condition; the edges and their costs; rings one piece. A third way for row 11: a model writes the rule that cuts and a program applies it | S1-9, S1-10, S1-14, S1-15, S1-24, S1-29, S1-32, S2-9 | c:S1#4, c:S2#13 |
| 17 | 304 to 306, 1297 | pieces whose reach does not meet are landed in any order | clean as text is not clean (about 8 % of such merges failed build or tests in one record of teams); what "do not meet" can mean and prove; a test for it without a run | S1-43, S1-17, S1-6, S1-18 | c:S1#3 |
| 18 | 316 to 317 | a worker writing 2 K in half a minute | output includes thinking, by default up to "tens of thousands of tokens per request", set by effort | S4b-17 | c:S4b#9 |
| 19 | 336 to 338 | none of the measured systems has C1's three devices | two have the first in small (stubs committed before any delegation; coupled files packed into one assignment); B4's description of the finished neighbour is the second device's margin | S3a-2, S3a-4, S3a-7 | c:S3a#8 |
| 20 | 358 to 377, 386 to 389, 557 to 562, 1224 to 1226 | the law of the reserve; an armed switch; state set up once; three to five times over; excess free where the prefix is shared | confirmed at the source; a unit's spares held once its start has fired; starts of unequal weight; what is held armed must stay valid; 32 GB to 6 GB per task with a lock and a check before reuse; in the vessel field the excess exists because placing is random and comes with a test for removal; sharing has conditions the record does not list (one model, one speed, one set of tool definitions, one directory) | S6a-2, S6a-4, S6a-8, S3b-11, S8a-13, S8a-14, S4b-3, S4b-8 | c:S6a#12, c:S6a#14, c:S3b#4, c:S8a#12, c:S4b#10 |
| 21 | 390 to 404 | the lap as a multiple of the measured time; "No figure can be derived" | one system's rule in full (3 times the median, after 0.9 of the kind, with a floor); four things done to the first attempt at its limit; the field's hypothesis is a chance per unit of time, one of two, the other unread | S2-11, S3b-47, S6a-2 | c:S2#3, c:S3b#12, c:S6a#13 |
| 22 | 395 to 396, 1294 | preparation closed during a round | the class for which closure loses nothing; a built system that extends its plan after every edit; a third form (declared points, an explicit close) and a size for what a barrier costs (up to 1.8 times); supported by code (two builders race), with a third way to "once and only once" | S1-32, S1-25, S1-20, S2-42, S2-8, S3b-31, S3b-20 | c:S1#6, c:S2#4, c:S3b#14 |
| 23 | 428 to 434 | exp(-D) and exp(-2D); driven too fast, no accuracy is bought | confirmed with conditions: where the items differ by speed it needs two cycles; every cycle adds time and spend; the floor is reached only at vanishing speed; the control is a rate, not a structure | S6a-28, S6a-29 | c:S6a#3, c:S6a#4 |
| 24 | 439 to 446 | a person at 1 in 10; failure on demand from rate and test interval | confirmed at the source; the claim falls with the time given (0.1 at 10 minutes, 0.01 at 40); two persons not fully independent gave 6 in 100,000 against 1 in 100,000; tests more frequent than demands; a guard's worth differs by kind of fault | S6b-30, S6b-29 | c:S6b#4, c:S6b#5 |
| 25 | 447 to 454, 425 | few tries select; a scarce second judge | confirmed; the numbers of tries behind the waits (about 20, and 2 to 3, against about 100); a model with one critical assumption; the deadline matters as much as the scarcity; with fewer helpers the narrow response does not form at all | S6a-22, S6a-23, S8b-34 | c:S6a#7, c:S6a#8, c:S8b#10 |
| 26 | 457 to 458 | the recurring fault written into every later review | opened; the generator takes this feedback "selectively to avoid over-fitting" | S5a-28 | c:S5a#16 |
| 27 | 463 to 471, 497 to 498 | n at least ln(e/e0)/ln(m); a program's m is its cover | a sum over causes; m^n is a floor, not the value at a real pace; a gate's cover on this platform can be written down before it is measured; a saturating law for overlapping looks and a law with a term for harm | S6b-28, S6a-28, S4a-24, S8b-31, S8b-39 | c:S6b#3, c:S6a#5, c:S4a#12, c:S8b#11 |
| 28 | 472 to 476 | what makes a look independent | in three published codes the critic is the same model on the same record; two like passes caught none of five faults of a kind neither looked for; agreement was about 10 points higher when the reasoning was shown; two ways of telling at one exit count as the stronger alone | S3b-35, S5a-41, S5a-54, S6a-30 | c:S3b#10, c:S5a#18, c:S6a#6 |
| 29 | 477 to 483, 1295 | one or two tries, then discard; the formula | supported (redo whole; regenerate) and opposed under another condition (10 to 15 rounds against a sound critic); built systems allow 3 to 5 tries; one and the same change scored 0.47 to 0.53 over three rounds; the codes keep separate counters (form, passing failure, restarts); the platform bounds only refusals with no tool call between; the tries that can be afforded follow from the gap between the two pass shares; the count sits on the item | S1-37, S1-47, S1-48, S3a-16, S3a-39, S3a-40, S3b-30, S3b-23, S3b-27, S4a-30, S6a-22, S8a-25 | c:S1#10, c:S3a#9, c:S3b#13, c:S4a#10, c:S6a#9, c:S8a#15 |
| 30 | 486 to 490 | a layer that has not fired is taken as dead; the gate is held at each place | by default a gate that fails to decide lets the action through, on several routes without a report; the hold is safe only if it is put on a place when the place is made | S4a-25, S6a-7 | c:S4a#11, c:S6a#15 |
| 31 | 496 to 499, 1301 | a look by a model as a claimable layer | one field denies such a look soundness; a model-written check was right for 44 %; model judges against people (kappa 0.77 and recall 0.77 over failure kinds); the platform has the gate form built in, in two kinds, failing open | S1-48, S1-49, S3a-15, S4a-29 | c:S1#9, c:S3a#12, c:S4a#9 |
| 32 | 506 to 507, 1139 to 1141 | the judge repeats itself 88 % of the time; steps that come out the same are a program | the 88 % is still on the account (its text is one a stopped reader left, and it was not opened); a second system ships the fixed order as one of its kinds of agent | S5a-30, S3b-31 | c:S5a#15, c:S3b#15 |
| 33 | 522 to 529, 583 to 584 | the law of waiting; racing does not give M-fold speed | in tries the gain is (1 - (1 - q)^M)/q, near M only while M q is small, never above 1/q | S5a-24 | c:S5a#6 |
| 34 | 535 to 538 | 0.8 go round again; help sets the divisions | the exit does not depend on quality (a setting of the model); the graded reward is 1 to 6 doublings, the weak not removed | S6a-18, S6a-19 | c:S6a#10 |
| 35 | 542 to 545, 568 to 570, 601 | first choice right 33 to 53 %, one of ten 56 to 85 %; dependence not known | ten candidates of one proposer were worth about 2 to 2.5 independent tries; two unlike tools together solve 70 of 100 against 55 and 62 alone | S5a-36, S5b-33 | c:S5a#7, c:S5b#19 |
| 36 | 546 to 551, 580 to 582, 1292 | the allocation laws; dominance | confirmed at the source; the formula of growth on a hit, the discount time, the local rule; the winners were neither commoner nor faster, so the start time decides; a third allocation (attempts in proportion to one less the pass share); the same form in the vessel field, with its cure (a signal of unmet need) | S8b-32, S8b-33, S8b-35, S5b-24, S8a-12, S8a-13 | c:S8b#8, c:S8b#9, c:S5b#9, c:S8a#14 |
| 37 | 563 to 573 | M from the pass share; agreement where there is no check | a bound from the selector; a cost side (only distinct branches add to the chance and all are paid); 0.30 a try and five tries gave 0.53, not 0.83; a vote's sizes (about 20 points, a ceiling of 0.89 to 0.90) | S1-49, S3a-33, S5b-26, S5b-33, S5b-20 | c:S1#12, c:S3a#10, c:S5b#7, c:S5b#8 |
| 38 | 576 to 579 | passing losers kept and put in one swap at a time | a swap changes what consumers read unless the interface part is equal; a third treatment of a loser: its material moves into the one that stays | S2-16, S8a-15 | c:S2#14, c:S8a#13 |
| 39 | 585 to 587 | the remembered answer holds back the fresh one | three patterns, in one of which memory is what makes any answer possible; how memory holds back the fresh "is not known" | S8b-36 | c:S8b#12 |
| 40 | 603 to 605 | work whose worth is judgment has no selector | a second case: a loop with four people rating did not settle | S5b-30 | c:S5b#17 |
| 41 | 620 to 634, 669 to 671 | an inner loop four times faster; 136 and 147.3 against 174; the back-off; the give-up list | opened: the outer loop's response period at least four times the inner's; the three figures stand on one slide and which structure has which is not legible; where only the average matters the back-off is the bias alone; four of fifteen combinations unhandled | S6b-17, S6b-25, S6b-21, S6b-20, S6b-24 | c:S6b#6, c:S6b#7, c:S6b#8, c:S6b#9 |
| 42 | 635 to 638 | the overload response; circuits that return to base | opened; the text's own words are weaker (the halt "possibly", the loop what findings "suggest"); the feedback form returns only near saturation; an adapted circuit reports a change, not a level | S6a-35, S6a-38 | c:S6a#16, c:S6a#17 |
| 43 | 645 to 651, 673 | one dispatcher program holds; the centre that binds is made of model turns; nesting is not needed | supported in the platform's terms (a script decides what runs next; a timer runs at no tokens; after a person's stop a program's starts are refused and not queued); a model's turn in the hand-out binds at about one start in five minutes; one event-driven engine ends about ten processes a second; when one stage is made faster the order of release becomes a control; a level of N_k units may hold a place N_k / T; the margin shrinks to one order for a ledger written as a database row | S4a-9, S4a-32, S4a-33, S5a-16, S5b-15, S3a-36, S8a-1, S2-19, S2-36 | c:S4a#13, c:S5a#4, c:S5b#14, c:S3a#13, c:S8a#9, c:S2#16 |
| 44 | 652 to 656 | the rate set at the bottleneck; the back-off as a limit read with delay | a second mechanism for the same place (one head at the source, local rates, the valve by share of resistance); a correction of fixed size or in proportion leaves a residue and the level is held by a slower loop that integrates; the platform's caps are in turns and money, and the plan's limit is signalled after it is crossed; the stored reading's delay has a documented bound of 60 minutes; a program inside a session can read the plan's limits | S8a-8, S8a-9, S8a-10, S4a-6, S4b-38, S4b-26 | c:S8a#10, c:S8a#11, c:S4a#14, c:S4b#12 |
| 45 | 661 to 663 | never given up: no worker writes the user's files | a gate on the edit tools does not see shell writes; the permission rules and the sandbox do not cover the kit's own programs; a project-level gate stands inside every installed mod | S4a-24, S4a-39, S4a-26 | c:S4a#19 |
| 46 | 667 to 668, 677 to 678 | a map of control per kind of job; the rules are for steady running | the field's forms (each component alone and then together; overhead as idle time; the observer's own cost); the vessel field's rule of growth is "steady state only" too | S2-26, S8a-12 | c:S2#12, c:S8a#16 |
| 47 | 712, 741 to 743, 1222 to 1223 | reuse keyed on the exact command and inputs | the key has to hold the instruction's version and the hash of every text read; the key's contents for a model step, its three-part condition, equal calls made together all run, a replay is not a reproduction; what is left out of the key and which finished work may serve; the premise fails for a model, so reuse stands for passed results only; a key from content finds exact repeats only | S1-35, S2-28, S3b-28, S5b-13, S5b-27, S7-30 | c:S1#5, c:S2#5, c:S3b#8, c:S5b#12, c:S7#17 |
| 48 | 716 to 724 | every request ordered from the most shared text to the least | the system text comes before the prompt; at most four cached levels; what restarts the cache; a counter-example in code (persona first) and a condition (results in the order of the calls keep the text equal); which summaries stand at which level, and the linear total; two organisers overlap on the same scales and a cache by exact prefix admits them only nested | S4a-3, S3b-37, S3b-26, S3b-43, S7-10, S7-27, S8a-22 | c:S4a#7, c:S3b#19, c:S7#16, c:S8a#17 |
| 49 | 725 to 729, 760 | a stronger model can do a weaker one's work and not the reverse (assumed) | narrowed: with selection a weaker, trained model did the stronger one's single-attempt work on one kind of task at about a hundredth of the price and could not on another; a dearer resource pays only above its price ratio | S5b-22, S5b-31 | c:S5b#6 |
| 50 | 780 to 787, 803 to 804, 1052 to 1056 | a batch's best time; restore, reclaim or discard by reversibility; holders and the cage | confirmed, with the first-order form for three sizes of start-up; the source's deciding quantity is the rate of decline; 61 new entries add thresholds, grades and schemes; now opened, with the sizes of the grip and the tenth | S6b-12, S6b-42, S6b-43, S6b-44, S6a-26, S6a-32 | c:S6b#10, c:S6b#11, c:S6a#18 |
| 51 | 790 to 791, 818 to 821 | a worker hands back what it does not do right; whether a model can tell is not known | one code has the harness do the sorting; a stated worth for "unsure" puts the line at a 0.55 chance of being right, learned there by training; two measured cases (a repair that passed by dropping what was asked; 66 % right, 21.9 % handed back, 11.6 % wrong) | S3b-34, S3b-53, S5b-19, S5a-42, S5a-50 | c:S3b#16, c:S5b#10, c:S5a#17 |
| 52 | 833 to 859, 868 to 869 | the record has to be sufficient; too coarse a record errs one way | a second error pulls the other way, so fineness has an optimum; sufficiency by the order of writing; makers kept apart from orchestrators; the platform's own compaction is a hand-over through a model-written summary that "can lose important details", and each of its stores has a stated end | S5a-26, S5b-10, S5b-11, S4a-13, S4a-11, S4b-14 | c:S5a#9, c:S5b#11, c:S4a#16, c:S4b#20 |
| 53 | 845 to 850, 863, 866 to 867 | any worker may be lost, 2.5-fold; start-ups hold most incidents; no hand-over inside a unit | the figure with its place and its condition (the cost per sample rose at the largest size); the terminations were about 0.5 % of the jobs; the platform's own table of what a hand-over carries, restarts and loses; the start-up figure is a citation of an industry study | S2-35, S5a-20, S4b-20, S6b-37 | c:S2#6, c:S5a#10, c:S4b#17, c:S6b#18 |
| 54 | 889 to 902, 906 to 908 | read only what is needed; the opening rule; one far line can matter wholly | sizes (leaving out 60 % of the bytes gave 1.7); the rule's law and scale and two later forms; distance to the nearest member and three guards; updating pays when under about 1 % is due; from the structure of code three forms and no threshold, with one measured case of summaries first; two forms in code; the field's own fixed rule fails without bound too | S5b-9, S7-4, S7-2, S7-5, S7-14, S7-11, S7-1, S1-12, S1-23, S1-28, S3b-45, S3b-41 | c:S5b#20, c:S7#2, c:S7#3, c:S7#6, c:S7#5, c:S1#11, c:S3b#17 |
| 55 | 910 to 921 | a fixed store, allocated; "20.00 % hits against 9.19 %"; replay is a fixed amount | the interval a thing must be used within is a ratio of costs; the count of prefixes real work can keep alive; where the queue is known the bound itself applies; on the same row a tuned fixed policy reaches 17.88 %; confirmed at the source, and an item's turn falls with each pass | S7-20, S7-21, S7-22, S7-23, S8b-25 | c:S7#7, c:S7#8, c:S8b#7 |
| 56 | 924 to 932 | the tags keep distances; the sparse form is not needed | the lemma has a second term that vanishes only when every input has the same total; the lead "is per active cell, not per operation"; a bound on what any such tags can tell apart | S8b-11, S8b-12 | c:S8b#3, c:S8b#4 |
| 57 | 934 to 940, 1209, 1336 | near along the chain is near in space; the ratio of reads inside to reads across; one mechanism, two regimes | below about 10 Mb, as a power near 1 to 1.2; a raw ratio carries each place's own visibility: the field balances the table first, judges against a base, and a summed table does not say how often within one run; the two regimes with their sizes and the cost of the switch | S8a-17, S8a-19, S8a-24, S8a-21, S8a-22, S8a-23 | c:S8a#3, c:S8a#5, c:S8a#7 |
| 58 | 949 to 956 | "No selection rule in numbers is in the texts" | still no rule; a measured predictor (the count of waking re-runs explains 0.554 of later replay); counter-cases; the arbitration between planner and habit and the surprise signal with its law | S8b-21, S8b-22, S8b-27, S8b-29 | c:S8b#6 |
| 59 | 970 to 972, 981 to 985, 994 to 995 | 82.5 against 63.8 and 66.4; talk does not carry | means per repository (by tests passed 46.2, 24.6, 20.7); part of the gain belongs to one-line intent comments; the cause is timing (21 to 23 % of messages read before the first edit); on the platform a message is "delivered" when queued and the sender's name is not verified; it is read between tool calls, and an idle receiver pays a whole turn for it | S3a-1, S3a-10, S4a-19, S4b-24 | c:S3a#3, c:S3a#5, c:S4a#18, c:S4b#13 |
| 60 | 1019 to 1020, 1034 to 1043, 1067 to 1070 | lines 300 to 601 of the review not read; e^(-c) left uncovered; a product passes by surviving occasions to be thrown out; the copying enzyme | still unread; N H_N picks cover all (519 for 100), the last tenth costs 56 % of them, an index gains a factor k; agrees with a second text; now opened at the course page | S6a-11, S6a-15, S6a-16, S6a-22, S6a-40 | c:S6a#21, c:S6a#2, c:S6a#19, c:S6a#20 |
| 61 | 1084 to 1090 | a faulty worker named from a few shared measures; ten smaller passes reach 98 % | per-request measures cost nothing in the kit, so the limit that few sensors relieve does not bind, and the criterion for choosing measures carries; confirmed at the source (0.9275 against 0.950) | S6b-8, S6b-9 | c:S6b#12, c:S6b#13 |
| 62 | 1094 to 1107, 1116 to 1118 | the waits the harness imposes; the window's back-off; a first check 15 to 20 minutes into a transfer; released before use | confirmed, with guaranteed against theoretical changes and the roll-back; more such waits on the platform (a scheduled prompt fires between turns, shifts of up to 30 minutes, about 10 seconds to move a session); three levels, each gap its own rate times response; 2 to 3 % of a transfer of about 12 hours, with a written agreement and a stop on a missing confirmation; K16 carried whole | S6b-27, S4b-9, S4b-25, S6b-20, S6b-39, S6b-41 | c:S6b#19, c:S4b#15, c:S6b#14, c:S6b#15, c:S6b#17 |
| 63 | 1153 to 1169 | many small instances; a rename as the only exclusion and 300 s; stages data-parallel inside; the shared header; unwritten rules of order | opened (48 hours against 120); at the tail of a phase the same code turns the other way; a second code builds a whole queue on the rename, with 6 s to notice a lost holder, and the platform's figure is about a minute; sending a table of gigabytes to every node is a serial step; the condition of "negligible" is named in the 2015 thesis, and the same system also does the reverse; 5,000 of 180 billion, with the cause | S5a-6, S3b-15, S3b-19, S5a-7, S4b-19, S4b-21, S3b-17, S5b-5, S5a-13, S5a-15, S5b-4 | c:S5a#23, c:S3b#6, c:S3b#18, c:S5a#12, c:S4b#19, c:S3b#5, c:S5b#2, c:S5a#11, c:S5a#22, c:S5b#3 |
| 64 | 1170 to 1187 | two tries, 2 s times 3; stalled after ten intervals; a few fixed ways of reaching the code; best width by program; slow pieces flagged | the multiplying wait and the doubling are in the code, the default values still on the account; the count of retries is cleared after two minutes of running; the later critique carries too; the table whole (the best width runs from 2 to 8 by program); the tail rules only when p > N/k | S5a-19, S5a-18, S5a-11, S5b-31, S5a-10 | c:S5a#13, c:S5a#14, c:S5a#20, c:S5b#18, c:S5a#21 |
| 65 | 1195 to 1198, 1204 to 1207 | plan choice; versions; held changes 16 times cheaper; the dentate gyrus | orderings that need no estimate; write skew and the test for it; the general law with its five conditions, and a read before each write removes the gain; separation by degrees, the two paths, spread and not mean, the switch at half the features, the capacity of recall | S7-24, S7-25, S7-19, S8b-13 to S8b-17 | c:S7#11, c:S7#9, c:S8b#5 |
| 66 | 1241 to 1242, 1253 to 1255, 1261 to 1262 | a place sent without the prefix pays the read; not started in too short a slice; a fixed number of tries is outside the model | the "node" is an exact text that no worker owns, so what remains is the first write and the lapse; the field's rule has two numbers (10 and 35 minutes in its case); the queue forms also need Poisson arrivals and exponential service, the load law needs none of it | S2-29, S2-35, S3a-43 | c:S2#15, c:S2#9, c:S3a#16 |
| 67 | 1293 to 1298 | section 5, rows 2, 3, 5 and 7 | row 2: a break-even interval and a count; row 3: a round as an era with a length; row 5: a law (hits per step q/(1 + q)); row 7: the amortised law with its conditions, and the field's rule that overhead is at most a tenth of the work | S7-20, S7-23, S7-12, S7-19, S3a-33, S2-4 | c:S7#18, c:S3a#11, c:S2#10 |
| 68 | 1317 to 1324 | section 6, items 3, 4 and 6 | item 3's reading is done for these pages; item 4: the outside process's commands are named; item 6: a call returns the context window's use and the plan's limits | S4b-5, S4b-27, S4b-38, S4a-7 | c:S4b#16, c:S4a#4 |

### 6.3 What opening showed in the accounts and the texts themselves

These are not statements of the record; they bear on blocks. From the hand-backs.

- The conflict study's sentence on 33 % of 399 merges does not agree with its own percentages, by which about 8 %
  of merges clean as text failed build or tests (S1-43). CodePlan's body says 437 matched blocks where its table
  says 337 (S1-26). Two of the three ratios given for Graham's bound were not seen in the source (S1-39, S1-40).
- In the archives: one system's wait at a time limit takes the clock's time for the time elapsed, so a program
  that has not exited when its output ends is destroyed and counted as a success (S3b-47); a stop "after two
  corrections" does not fire on the harness's own corrections (S3b-30); a counter in the cut by load is raised in
  one branch only (S3b-3, S3b-10).
- The platform's guide and its reference both list 34 events where an account gave 33; an agent hook's default
  timeout is stated two ways (S4a's hand-back). `ACC-O7d-agents.md` has a damaged head; its 94 entries are whole
  (S4b's hand-back).
- The words "caused by a sort order invariant" were not found by S5b in one copy and stand in another at lines 392
  to 393 (S5a-15, S5b-4). One text prints a saving as "almost two orders of magnitude" and as "a factor of 25"
  (S5b-12); a cost formula has max in the formula and "min" in the sentence after it (S5b-8). The two statements
  of the link-following step belong to two values of its fraction (S5a-49).
- The pinch text swaps its two targets at its line 611; the catalyst review calls poisoning usually reversible in
  its table and irreversible in its conclusions; the old account's "18 against 90" is a rejoining of damaged lines
  (S6b's hand-back).

---

## 7. What was never read, and what rests on an account only

### 7.1 What rests on an account only

Of the 558 blocks, 386 have at least one source place opened by the carrying session and 172 are "account only"
(the index's eighth column). The counts per group file are in the table of section 2.2. By session, from the
hand-backs: S1 19 of 50, S2 22 of 42, S3a 30 of 56, S3b 27 of 56, S4a 7 of 43, S4b 7 of 38, S5a 16 of 54, S5b 13
of 38, S6a 1 of 40, S6b none of 47, S7 8 of 30, S8a 9 of 25, S8b 13 of 39. The final groups with half or more of
their blocks on an account only: 13 (4 of 5), 14 (4 of 5), 17 (its one block), 20 (2 of 2) and 21 (3 of 3); of the
numbered groups, group 8 has the most (22 of 49), then group 1 (30 of 70).

Inside the "opened" blocks single statements still rest on an account. The hand-backs name them; the largest sets:
- S2: 26 of the 50 old mechanisms carried on the account alone (A7-002, A7-006 to A7-012, A7-016 to A7-018,
  A7-021 to A7-023, A7-025, A7-031, A7-037, A7-038, A7-041, A7-042, A7-045, A7-046, A7-049 to A7-052); the Work
  Queue manual, one system's wording of the time request, two figures of nesting and one table were searched for
  and not found.
- S3a: nine old rows (A8-003, A8-004, A8-005, A8-010, A8-017, A8-019, A8-029, A8-061, A8-064) and the equations of
  A8-001; rule 3 was met by sentence, not by section.
- S3b: every block that rests on `ACC-AR4` and `ACC-AR5` (S3b-37, S3b-39, S3b-42 to S3b-44, S3b-48 to S3b-54,
  S3b-56 wholly), whose archives the brief said not to open.
- S5a: S5a-12, S5a-14 and S5a-30 from the old account without their place opened, and the figures named in its
  hand-back, point 2 (among them the accuracy ranges behind S5a-36).
- S6b, S7, S8a, S8b: the statements each hand-back lists under "what could not be done"; S8a's round-2 figures and
  S7's "about 5 s" are not carried as sizes.
- Every size for the kit, in every block, is the session's own arithmetic on a field's law, marked [mine]; where
  it uses numbers for the platform's weights it is an illustration, since Q3 is not measured.

Not carried at all: 496 entries, each in `LISTS-a.md` with its reason (S1 18, S2 67, S3a 27, S3b 8, S4a 15, S4b
37, S5a 40, S5b 64, S6a 18, S6b 64, S7 34, S8a 38, S8b 66). Most are an old account's own notes of what was not
read, quantities of a field with no counterpart in the kit, and 55 leads of `ACC-P12` that are not readings.

### 7.2 What was never read

**Stopped by the platform's safety check** (nine readers of step 2; by the round's limit the parts stopped and
were not retried or reworded). Eight left a partial account, which was carried as written and no further:

| reader | texts | what exists |
|---|---|---|
| P01 | genetics and chemistry: X-016, X-005, X-037 | `ACC-P01-genetics.md`, partial (carried by S6a) |
| P07 | two AI systems for chemistry: X-066, X-065 | `ACC-P07-published.md`, partial (S5a) |
| P11 | two AI systems for biology: X-069, X-064 | `ACC-P11-published.md`, partial (S5a) |
| P32 | the immune repertoire: X-164, X-167, X-175, X-166, X-174 | `ACC-P32-immune.md`, one text of five (S8b) |
| P33 | the immune repertoire: X-171, X-173, X-176, X-172, X-170; the mushroom body: X-180 | `ACC-P33-immune.md`, one text of five (S8b) |
| AR4 | the archives X-098, X-099, X-103 | `ACC-AR4-published.md`, partial (S3b) |
| AR5 | the archives X-101, X-102, X-104 | `ACC-AR5-published.md`, partial (S3b) |
| O4 | X-058, X-061, X-060 | `ACC-O4-published.md`, partial (S5a) |
| O4b | X-059, X-062 | no account |

**Carried by nobody**, because no account holds them: the archives of aizynthfinder, chemcrow and robin; how the
virtual-lab system's meetings are composed into a run; eight of the ten immune texts; the later part of the
research-system text behind `ACC-O4` and the unread parts of the tree-search planner; two agent systems of S5a's
partial accounts that have no entry; the two texts of O4b; and one text the safety check had stopped a reader on,
which S5a did not open on purpose (the 88 % of S5a-30 rests on the old account).

**Archives read in part** (an archive was read where its architecture lives): adam (18 of 721 members), aiida-core
(24 members), Biomni (the members its account lists).

**Left at a window line in step 2 and read since**: X-273 lines 1895 to 2913 (read whole by S3a) and X-288 lines
3417 to 4452 (read whole by S4a, as fifteen items O7a-T1 to O7a-T15).

**Parts of texts that the sessions name as still unread by anyone**: `courtot2018-dormant-origins` lines 300 to
602, where the second hypothesis for the firing of the reserve is; lines 300 to 590 of the germinal-centre review;
the second assembly course page; about two thirds of `dekker-mirny-2024`; lines 4909 to 5303 of the Darwin Godel
Machine text; Claim Plane's section 9; how a tree is updated in place, GADGET-2's other sections and control by
page-fault frequency (S7); the composite curves and worked network of the pinch text and the other ranges S6b's
hand-back lists; the 1,451-line architecture file behind lead P12-55; the parts of partly read texts that step 2
classed as reference lists (17 texts) or as outside what the text was fetched for (12 texts, mostly four books).

**Pages of the platform that no account read**: on workflows (their width and limits), on agent teams, on prompt
caching outside its lines 60 to 344, the reference page for mods, the API's pages on the minimum cacheable length
and the rates, and the pages on headless runs and permission hosts, the precedence among rules, hooks and mods,
the built-in guard, the Agent SDK's callback hooks and the token and cost counters. S5b opened a few lines of
three of them for one block (S5b-38). Measurement 2 of section 5 is this reading.

**Could not be read as fetched, or not had**: X-277 (a PDF cut short); X-244 (a saved "page not found"); the 15
texts the price file leaves out (scans with no text, doubles, rows with no path); the 1980 working-set paper (a
scan without text); 28 leads of `ACC-P12` with no source on disk; supplements the texts point to; the 66 texts not
had, which were not fetched, among them by the hand-backs: the fidelity of copying with its sizes per layer, the
founding papers of proofreading and the graduate cell-biology texts (a sign-in notice and two bot checks: they
need the owner), the design textbook, a scanned chapter and one lecture of chemistry, the 1986 tree-code paper and
Salmon and Warren 1994, Murray's 1926 paper (a stub of 1,817 bytes; the law is carried through two later texts).
The sizes owed for the earlier round's F1 to F16 are in no text opened.

**Lost in the plain copies**: the displayed equations of two vessel papers are images (S8a-3's sum over the levels
is that session's reconstruction, which gives back the papers' stated cases); symbols of the grid-cell
supplement, of two immune papers, of several formulas of the Salmon thesis and of the pinch text; tables that no
reader could read (S1's hand-back lists four); no figure of any text came through.

**Listed as not read in the record's own section 8 and still so**: the earlier field files of lanes A and B and
of the session tree (`context-tree-2/FIELD-*.md`; S7 notes that the round-2 field files are not among its
accounts), the two decision records, section 2.1 of the designers' notes, the library's records behind the
board's table. Lane C's file was read for `ACC-C50`, whose 24 entries are second-hand.

### 7.3 Limits of this file

- One head, of the same model as the thirteen carrying sessions and the readers of the accounts. Nothing here has
  been checked by a run.
- Of the 558 blocks, 88 were opened here, and of those only three lines each, cut at 450, 280 and 220 characters.
  Every other statement about a block rests on the index's row or on its session's list. The paragraphs of section
  3 say where mechanisms meet; they are not a reading of the blocks, and a decision takes the group files.
- The joining of rows in sections 4, 5 and 6 (159 rows into 64 new places and eleven old ones; 159 rows and the
  record's 15 into 60 measurements; 237 rows into 89) is this head's. Another head would join differently; every
  joined row names its parts, so each can be read apart in the lists.
- The final groups 14, 16 and 24 set neighbours under one number. The group files are untouched, and the parts are
  named in the table of section 2.2.
- A program checked that every block id cited here exists in the index, that all 29 group files are in the table
  of section 2.2, and that every row of the three lists is named by at least one row here. Its counts are in
  `TRANSFER-FINAL-HANDBACK.md`.
