# Kit speed revision, part A: what scheduling theory changes (1 December 2026)

Helper of designer session 470516f5 (kind analyse, Opus 5.5), brief `research-tree/build/briefs/KIT-SPEED-REVISE-A.md`.
The owner's words in `briefs/KIT-SPEED.md` sections 1 and 7 outrank this file. I read 01, 02, 03, 04 and 06 in full
myself. Part B folds these blocks into the hypothesis and `check-speed.mjs`. I edited neither.

**In short.** The pass line stays as it is. The prediction does not. D60's "P groups at once" needs the part sizes,
which are not known at the split. Replace it with a queue: whenever a session is free, it takes the next part. That
holds the line's own guarantee with no sizes known. It also changes redo. With the queue, a redo is a part released
later and taken by whichever session is free, not a whole group added to the end. Under 9.6 % redo the 40-minute class
then sits on its line at a fresh start (1.50 against 1.52) and meets it with any start up to 195 s. The 4-hour class
meets its line only if a redo costs about half a part or less and the start is about 100 s. The figures come from a
list-schedule simulation, described under A3.

## A1. Unknown part sizes: split into a queue, not into P fixed groups (revises D60)

**Alternatives.** (a) D60 as written: at the first write, cut the parts into P groups, one per session. Strength: one
hand-out, and each session knows its whole job. Weakness: a balanced cut needs each part's time. In the one-by-one
model a job's time is known when it is placed (04 p3), and we do not have it. With unknown sizes one group can collect
the long parts, and no bound protects it. (b) A queue, which is List Scheduling: the lead names the parts, and every
session takes the next part when it becomes free. Strength: it uses no sizes. Weakness: a session that takes a second
part carries a longer window, so each call costs more tokens (count 6: a call costs about the window). (c) The on-line
methods that beat List Scheduling keep some machines lightly loaded (04 pp. 9-10). They need each job's time when it is
placed, so they are not open to us. (d) Restarts with a doubling time guess (04 p21). They help only when machines run
at different speeds, and here every part runs on the same model.

**Choice.** (b). The bound that applies is List Scheduling's 2 - 1/P. It holds with unknown running times, release
times and precedence (04 pp. 7-8, Theorem 1; 03 "Graham's Rule"; 02 pp. 7-9). It is tight: no deterministic method
without the sizes does better (04 p20, Theorem 5). Its additive form is T <= W'/P + (1 - 1/P)·t_max, where W' is the
work after the split (from the proof on 04 p8). The worst case is the longest part started last.

**What it does to `check-speed.mjs`.**
- The line `L = W/(W/P + S)` is this same non-clairvoyant guarantee (Brent/Graham), so it stays. Strictly, S should hold
  the largest part, not the mean: S = F + t_max + c. t_max is not counted. The mean (W - F)/p is a floor for it, so the
  line as computed is the strictest it can be. Keep it.
- The prediction `tKit = F + START + (W - F)/P + c` is wrong in two ways:
  - It assumes P exactly equal groups. With p equal parts the finish is ceil(p/P)·(W - F)/p. At 40 minutes that is
    7 parts on 3 sessions: 454 s, not 353 s. Read that way, static groups give 1.39 against the 1.52 line, not the
    1.56 the hypothesis prints.
  - It charges the full start to the path, but the lead begins its parts at F while the helpers start.
- Replace it with the queue's finish: the lead takes parts from F, the helpers from F + start, and each free session
  takes the next part. On the hypothesis's basis, with tests, the gain becomes 1.66 at 40 minutes (line 1.52) and 5.31
  at 4 hours (5.12). Without tests: 1.72 (1.57) and 5.48 (5.55). On count 7's basis, with tests, 1.66 (1.57) and
  5.56 (5.23); without tests, 1.69 (1.60) and 5.74 (5.66). The 4-hour no-tests row of the hypothesis basis misses by
  grain alone: 15 parts on 11 sessions take two rounds, which fits under the line only with a start of 193 s or less.
- Width: keep P = min(p, floor(W/S)), then use P* = ceil(p / ceil(p/P)), the fewest sessions with the same number of
  rounds. At 4 hours that is 8 sessions, not 10, with the same finish and higher efficiency. This is round arithmetic,
  not a quoted result. Under a queue the width rule costs little when it is wrong: a session with nothing left to take
  ends, so over-width costs tail time and no extra tokens.

**Refuted if.** Replays of held list jobs, with each part's own time counted, finish later than W'/P + t_max + c. Or a
session that takes a second part pays a re-read the size of a start; then the start is per part, and the queue loses
its edge over static groups. The second can be counted from transcripts where one helper did two parts, with no run.

## A2. Order: longest part first by an estimate; critical chain first; no gain counted (revises D62's hand-out)

**Alternatives.** (a) Plan order. (b) LPT: whenever a session is free, it takes the longest remaining part (06 p99).
Bound 4/3 - 1/(3m) (06 pp. 99-101; Graham 1969, 02 p14; 04 p31 §7.2 gives the same against 2 - 1/m for List
Scheduling). (c) SPT: shortest first. It is optimal for total completion time (06 pp. 121-122), so parts would land
early for the check. But it puts the longest part last, which is List Scheduling's worst case (02 pp. 10-11).
(d) LRPT with preemption is optimal (06 pp. 112-117), but it moves a part between sessions mid-way, which costs a
re-read.

**Choice.** (b), ordered by an estimate. With chains between parts, use the critical-path rule: the head of the longest
remaining chain first (06 p104). List Scheduling keeps 2 - 1/P under precedence (04 p8). A redo goes ahead of both
(A3).

**What LPT needs, and what a session can know.** LPT needs only the ranking of parts, not their times. The proof works
because the last part to start is the shortest (06 p100). At the split a session knows:
- the files in each group and their lines;
- whether a part runs builds or long commands (shell time is 62 % of a 4-hour job);
- the plan's own estimate.

It does not know the times. How well such proxies rank parts is not counted. It can be counted from held transcripts
(a helper's active time against its brief's files and lines), with no run.

**Why it is safe.** List Scheduling's bound holds for any list (04 p7). A wrong ranking falls back to 2 - 1/P, never
below it. The counterexample is Graham's anomalies (04 p8): a reordering can make one particular job up to nearly twice
as long. That is still within the same bound, so LPT promises nothing per job.

**What it moves.** Nothing in the prediction. The predictions use equal parts, where order does nothing. Count 3 has
group counts, not group times. It is a gain in the tail that no pass rests on, and it shortens redo's tail (A3).

**Refuted if.** On held jobs, the size proxies rank parts no better than chance (the rank correlation of proxy and
active time is near zero). Then plan order is as good.

## A3. Redo: the part is the unit, the redo goes first, and a bound on the finish (revises the redo row and the risk)

**Alternatives.** (a) The hypothesis's form: one redo puts a whole group, (W - F)/P + c, on the path, with probability
1 - (1 - q)^P. That gives 1.39 and 4.51, under both lines. It is the cost of static groups: the unit of redo is a
session's whole group, and nothing absorbs it. (b) Wider than W/S as a reserve. Paying extra machines to close an
on-line gap is called resource augmentation (04 §7.1 p31). It buys back the redo round but breaks Brent's
efficiency-1/2 condition, and we pay for it in tokens. (c) Each part lands on its own and is checked on arrival (D64),
so a failure shows at landing + c. The redo enters the queue as a new part with that release time.

**Choice.** (c), with three rules:
1. A redo goes to the head of the queue, because it is now on the critical chain (06 p104).
2. It goes to the session that will finish it earliest (the earliest-finish form of List Scheduling, 04 p16). That is
   its own session if that session is free first, since it holds the context.
3. A new session is started for a redo only if no session will be free within one start time. This is the ski-rental
   rule: pay the purchase only once waiting would have cost as much (03 §1, ratio 2 - 1/T).

**The bound.** A redo is a part released later and chained after its failed run. Graham's chain argument with release
times and precedence (04 p8) gives, for any pattern of failures, with no knowledge of which part fails:
T <= F + (W - F + R)/P + S_r. Here R is the redo work, and S_r is the longest chain after the split, with a failed part
counted twice (S_r <= 2(t_max + c) for one redo).

The cost depends on when the failure lands:
- A redo of an early part is absorbed by sessions that would otherwise sit idle in the last round, at no cost to the
  finish.
- Only a redo of a last-round part lengthens the job.
- With LPT order the last round holds the smallest parts, so that extension is smallest.

**Numbers.** The simulation behind them:
- p equal parts and the class's P;
- the lead free at F and helpers at F + start;
- each part fails with q = 0.096 (count 2), and a redo can fail again;
- a redo is released at landing + c and goes first;
- 60,000 jobs per row; the gain is W over the expected time, as in count 2.

| row (line) | gain at start 210 s | largest start that meets the line | hypothesis's form |
|---|---|---|---|
| 40-minute, tests (1.52) | 1.50 | 195 s | 1.39 |
| 40-minute, no tests (1.57) | 1.57 | 208 s | 1.45 |
| count 7, 40-minute, tests (1.57) | 1.56 | 201 s | 1.60 (on its older form) |
| 4-hour, tests (5.12) | 4.42 | none, if a redo costs a whole part | 4.51 |
| count 7, 4-hour, tests (5.23) | 4.60 | none, if a redo costs a whole part | 4.70 |

The 4-hour class fails because 15 parts on 10 sessions run in two rounds. A redo of a second-round part adds a third
round, and 1 - 0.904^5 = 40 % of jobs have one. Its time depends on the redo's size ρ relative to the part:

| ρ | start | 4-hour, tests (line 5.12) | count 7, 4-hour (line 5.23) |
|---|---|---|---|
| 0.5 | 100 s | 5.22 | 5.40 |
| 0.5 | 210 s | 4.87 | 5.09 |
| 0.25 | 210 s | 5.07 | 5.31 |

The 40-minute class meets its line with any start of 195 s or less. The fork's measured 99 s to first write is well
inside that.

**Count first.** ρ, the time of a redo against its first run. Count 2's redone helpers already hold it in transcripts,
so it needs no run. It decides the 4-hour row.

**Refuted if.** In replays, redos of early parts still lengthen the finish, because no session is free to absorb them.
Or the counted ρ is 1 or more while the start stays at 210 s.

## A4. Other terms of the time model

- **F (the front).** Release each part as soon as the plan names it, not after the whole plan. List Scheduling keeps
  2 - 1/m with release times (04 p20; Theorem 4, p19, for the general reduction). F on the path then shrinks to the
  time to name the first part whose D62 group is closed. How much of F comes before that is not counted. Counterexample:
  a part released before its group is complete may share a file with a later part, and that means a redo. So release
  only import-closed groups.
- **The start.** Under the queue the lead's work overlaps the helpers' starts, so the start is no longer added whole.
  This is already in A1.
- **Overlap (D63, part B's).** Seen from scheduling, it is a conflict graph: parts that must not run at once, scheduled
  one independent set at a time. Colouring the available parts gives 2 for the makespan (04 §6.4 p30). Under "running
  code reads the whole tree", 83 % of pairs meet (count 1). The graph is then nearly complete and the colouring makes
  the job serial. That rule cannot be the scheduling rule.
- **Width (D60's "never wider").** It has a second reason besides tokens. With precedence, adding a session or
  shortening a part can lengthen a greedy schedule (04 p8; worked example 06 pp. 18-21). D62's groups remove precedence
  between groups.
- **c.** SPT would feed the check sooner, but makespan is the objective, so keep LPT. The c term does not change.
- **A hung part.** Use a time box at about twice the part's estimate, then stop and restart (doubling with restarts,
  04 p21). Its guarantee is for machines of unequal speed: a stuck session acts as one. Luby (10) is part B's.
- **W and P.** Nothing in 01 to 06 changes them beyond A1.

## Reading ledger (mechanism; what it can and cannot do for us; counterexample)

| source | can | cannot | counterexample |
|---|---|---|---|
| 01 Wayne, greedy I | Proof methods for order rules: exchange, stay-ahead, structural bound (p33). Classrooms needed equal the depth of overlap (pp. 22-23). | Says nothing on parallel makespan or unknown sizes. | Cashier's greedy fails on postage stamps (p6): a greedy rule holds only for the problem it is proven on. |
| 02 Wayne, approximation | List Scheduling 2 with unknown sizes (pp. 6-9); LPT 3/2 and 4/3 when sizes are known (pp. 12-14); unrelated machines by LP (pp. 43-52). | Gives no LPT bound without sizes. | m(m - 1) unit jobs and then one of length m (p10). |
| 03 Karger, on-line | Ski rental (2 - 1/T), Graham's rule (2 - 1/m), adversary models: decisions under an unknown future. | Cannot rank policies on typical inputs. | "Competitive analysis doesn't distinguish LRU and FIFO" (§1.2). |
| 04 Sgall, survey | The three paradigms (p3); List Scheduling in all of them (pp. 7-8); anomalies (p8); the tight bound without sizes (p20); restarts (p21); malleable jobs (pp. 21-22); conflicts (p30); what extra knowledge buys (p31). | No method beats 2 - 1/m without sizes. | Theorem 5: the long job is the one met last. |
| 06 Schwiegelshohn (Pinedo) | LPT with proof and worst case (pp. 99-102); critical path and LNS (p104); LRPT (pp. 112-117); SPT for total completion (p121); static versus dynamic list policies (pp. 206-207). | The stochastic slides give definitions only, no makespan result for random times. | pp. 18-21: shorter jobs, or a third machine, lengthen the greedy schedule. |
