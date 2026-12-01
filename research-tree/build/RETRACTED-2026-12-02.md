# Retracted statements, taken out on 2 December 2026

**Every statement in this file is withdrawn: wrong or superseded. It is kept only as the record of what was said. Do
not use any of it as true.** What is true now is in `research-tree/build/KIT-ARCH-CURRENT.md`; section 3 there lists
the withdrawn items by number, and each entry below names its item.

The statements were taken out of `research-tree/build/KIT-SPEED-STATE.md` (the log) and
`research-tree/build/briefs/KIT-ARCH-DESIGN.md` (brief D). In both files a line in square brackets stands where each
one was. Each entry gives the heading of the section it stood in, then the text as it stood.

## From KIT-SPEED-STATE.md

### The pass line per class (written before any design choice; computed, not chosen)

Items 4 and 11 (a pass rule of the speed rounds, built on the earlier picture of a job):

> Form (Brent 1974 as quoted in 07 p11; Graham 1966 chain argument, 05 pp. 1568-1571): a greedy schedule of work W and
> span S on P sessions finishes within W/P + S, and no schedule beats max(W/P, S). Stock Claude Code as shipped is one
> session: its time on a job is W. The line for a class is the speed-up a greedy schedule guarantees on that class's
> measured median job: L = W / (W/P + S), with S = F + (W - F)/P + c (front before the first write, the largest of P
> equal parts, one check), and P the largest width with W/S >= P (Brent's slack: at P <= W/S a greedy schedule keeps
> efficiency at 1/2 or more). Where L < 1 the line is 1.0: not slower than stock. The numbers are printed by
> check-speed.mjs into this file's section "Check outputs".

### Check outputs

Items 3, 4 and 11 (simulation figures called a pass "on measured terms"):

> exit 0, ALL PASS. Seven measure lines present; the pass line is written here; the list classes meet their lines on
> measured terms (small 1.00/1.00; 40-minute 1.56 against 1.52 with tests, 1.62 against 1.57 without; 4-hour 6.42
> against 5.12, 7.10 against 5.55); the six hard-task rows are named as not reaching their lines on measured terms
> (their split is a count);

### Hand-back

Items 3, 4 and 11:

> One redo on the path puts both list classes under their lines (1.07, 3.85).

### Build order (verified pieces first; each with its pass test)

Items 4 and 11 (piece 3's pass test, against the withdrawn class line):

> Pass: on held-out list jobs, time at or under stock's time divided by the class line, efficiency at least 0.5.

### What the correction leaves for a successor (this session is past its window line)

Items 4 and 11:

> Done and standing: the pass line per class (above) and D60 to D66;

### The round's tokens after the fork-start run (starting session local_a7143a07, 2026-12-01 08:3x UTC)

Items 3, 4 and 11:

> redo, which puts both list classes under their lines (MEASUREMENTS.md count 2);

### The revision's result (2026-12-01)

Items 3, 4 and 11:

> check-speed: ALL PASS (machine checker 23 cases; check-hypothesis ok). Small class passes; the 40-minute classes clear
> their lines only if a redo costs about 0.38 of a part (not counted), so they are named as not met; the 4-hour classes
> miss by 4 to 7 % (two rounds of parts on 8 sessions; a redo in the second adds a third).
> - The one count that decides the 40-minute pass and the 4-hour gap:

### Count 2b and the update (the owner's "Yes, count it", 2026-12-01)

Items 3, 4 and 11:

> check-speed now reads rho from count 2b and counts every split class as on measured terms. Result: small and
> 40-minute pass (1.61 against 1.57, 1.66 against 1.60); 4-hour misses (4.85 against 5.23, 5.11 against 5.66).

> check-speed after the update: ALL PASS (machine checker 23 cases; check-hypothesis ok).

### The repair's pass criterion (fixed by the repair helper on 2026-12-01 before the repaired model was run; not to be changed after)

Item 11 (the designer's own pass rule, not the owner's words):

> Every one of count 7's 558 held writing jobs is judged with its own W, F, p and c against its own line, which is
> unchanged (S = F + (W - F)/p + c, P = min(p, floor(W/S)), L = max(1, W/(W/P + S))). T is the design's expected time in
> check-speed's simulation: the start 208 s (count 5's median), each part redone with q = 0.096 (count 2) at 0.52 of a
> part (count 2b), one check c on the span. a = (W - F)/p. The design passes only if all three hold:
> 1. Not slower than stock on any job: T <= W on all 558.
> 2. The token line on every job: paid session time at most 2 W (efficiency, W over paid session time, at least 0.5).
> 3. Every job whose line is within reach at the measured start reaches it: W/T >= L on every job with L > 1 and
>    s + q·(c + 0.52·a) <= W/P. Above that bound no schedule reaches the line (any split lands a helper's part no sooner
>    than F + s + a, and the last part to land carries its own expected redo); those jobs are counted by size and must
>    meet 1 and 2.
> Reported overall and by size (under 7, 7-20, 20-40, 40-98, 98-240, over 240 minutes), before (the old width rule) and
> after: the share reaching the line, the share faster than stock, the jobs slower than stock; the class rows as a
> summary. The pass rests on the rule as a session can run it (a part's time not known at the split). Printed beside it,
> carrying no pass: the same rule told each job's true part time; the start drawn from count 5's measured spread.

### The repair's result (2026-12-01, the second repair helper, from the first's checkpoint)

Items 3, 4 and 11:

> Class medians all meet their lines.

> Against the fixed criterion: **NOT PASSED** on all three lines.

### The repair's close (designer session 470516f5, 2026-12-01)

Items 3 and 11:

> check-speed: NOT
> PASSED on all three lines of the fixed criterion (1 job of 558 slower by 0.1 %; 40 jobs over 2 W; 74 of 170 jobs
> within reach short of their line). Gains: split jobs reaching their line 33 % to 47 %; slower than stock 14 to 1.
> The criterion was not changed.

### The speed-first round (the owner, 2026-12-01, 12:2x UTC; designer session 470516f5)

Item 11 (pass rules told to the owner as the session's understanding):

> tokens leave the pass rule (counted and shown, not judged); never
> slower than stock stays; the target rises to each job's own speed limit;

### The speed-first pass criterion (fixed by the designer session on 2026-12-01 before any design of this round; not to be changed after)

Item 11:

> Every one of count 7's 558 held writing jobs is judged with its own W, F, p and c; a = (W - F)/p. T is the design's
> expected time in check-speed's simulation, with every session's start drawn from count 5's measured spread (1,955
> writing helpers; `measure/out/count5-start.json`, field `t`, `wrote` true), redo q = 0.096 (count 2) at 0.52 of a piece
> (count 2b), and one final check c, unless a design decision replaces a term with a counted one. A term that is not
> counted takes its least favourable value in the pass run (for example: every piece named only at F; backup copies of
> one piece need redo together); its favourable value is printed beside, carrying no pass. The "before" figures are the
> repaired design (D68, D69) rerun under the same drawn start.
> 1. Never slower than stock: T <= W on all 558.
> 2. Every job whose old line is above 1 reaches it: W/T >= L, with L = max(1, W/(W/P + S)), S = F + a + c,
>    P = min(p, floor(W/S)), unchanged. Exempt only a job that no schedule reaches even with no start at all:
>    q·(c + 0.52·a) > W/P. Exempt jobs are counted by size and must meet 1.
> 3. The score the design is chosen to raise (reported, no threshold): the share of the job's speed limit reached,
>    T_lim/T with T_lim = min(W, F + ceil(p/20)·a + c) (the span with up to 20 sessions, no start, no redo): median and
>    p10, overall and by size; the speed-up W/T by size; each method's share (the design with that method off).
> Tokens are reported, not judged: paid session time over W and tokens per job where counted, by size. Sizes: under 7,
> 7-20, 20-40, 40-98, 98-240, over 240 minutes. The pass rests on the rule as a session can run it: a piece's time is not
> known before one has finished; nothing a session cannot see is used.

### The speed-first round's result (2026-12-01, designer session 470516f5)

Items 3 and 11:

> - Against the fixed criterion: **NOT PASSED**. Line 1 PASS: 0 of 558 slower than stock. Line 2 FAIL: 126 of 203 jobs
>   with a line above 1 reach it (before, the repaired design under the same drawn starts: 79), 0 exempt. Line 3:

Item 1 (the start as the cap):

> (2) the start itself (median 208 s, correlated within a job, only a tenth of it
> reading) is the cap: what a helper does before its first write is not counted;

### The start round: the verdict on "helper start-up is the limit" (2026-12-01, designer session 470516f5)

Items 3 and 4 (a ceiling of the earlier picture of a job given as what binds):

> - **What binds.** The ceiling of the approach itself: T_lim = F + ceil(p/20) a + c gives mean W/T_lim 2.71 (by size
>   1.30, 1.99, 3.50, 4.76, 7.15, 11.58); the design reaches 1.70 of it (median T 1.65 T_lim, 1.72 pieces past the limit;
>   43 % of replays never take helpers' work in). All simulated overheads off: 1.89. Redo off 1.80; the check free 1.76;
>   naming free 1.73; no limit on sessions 1.92 (over 4 hours 21 against 9.3).

Items 2 and 4 (look-up turns as the lever; raising the ceiling of the earlier picture):

> Direction for the design: raise the ceiling itself by
> cutting F and a (no look-up turns: context loaded before the work; one plan with the shared decisions; copies of the
> lead on one cached prefix each writing a piece; tests per piece), then a proof of concept on real jobs with his
> approve:.

### The start round: where a job's time goes, and what the ceiling is made of (2026-12-01, designer session 470516f5)

Item 4 (ceilings and speed figures):

> - `units/kit-speed/start/ceiling.mjs`, `ceiling.txt` (from the judged run's rows): weighted by time over all 322 hours
>   the design reaches 2.39 times stock (before 2.22), the ceiling T_lim 3.08; over 240 minutes (a third of all hours)
>   7.41 of 8.54; under 7 minutes (3 % of hours) 1.02 of 1.24. The front F is 12 % of W but 38 % of T_lim (63 % under
>   20 minutes). Ceiling with the front halved 3.80; no session cap 3.25; pieces twice as fine 4.11; no front, twice as
>   fine and no cap 10.3. So the ceiling is the job's shape: a serial front and one piece per written file.

Item 6 (no breakthrough in the repositories, from page summaries):

> Repositories: no download; none is judged to hold a breakthrough for this profile
> (the open ones attack look-ups, 11 % of time; the fast-edit ones are closed or server-side).

### The start round: count 15 and the ceiling of each lever (2026-12-01, designer session 470516f5)

Item 4 (the ladder of ceilings and the fast-output rows):

> - `units/kit-speed/start/ceiling.txt`, second table (calculated from counts, no run; weighted by time, all jobs): stock
>   with fast output only 1.59; the design 2.39; its ceiling 3.08; the front beside the pieces 3.64; pieces twice as
>   fine 4.11; no limit on sessions 3.25; front beside and twice as fine 4.83; with fast output 8.00; with no limit too
>   8.95. Fast output: 2.5 times output speed (the vendor's stated upper value) on the decode share 0.88 of model time
>   (count 14), model share of W by size from count 14.

Item 4 (fast output is out):

> (3) fast output fixed per session from its start (a switch
> that ships; a change inside a session loses the cache);

### The owner on the ceiling, the testing and the research (2026-12-01, after the page's version 5; verbatim)

Item 4 (the ladder; this was the session's note, not the owner's words):

> (the ladder without it: design 2.39,
> its ceiling 3.08, front beside the pieces 3.64, with pieces twice as fine 4.83, with no session limit 5.34)

> The 3.08
> ceiling belongs

Item 5 (the design of the same family as published systems):

> and of the same family (a lead handing pieces to helpers)

### Assumptions of the earlier rounds that are not facts (the designer's own list, 2026-12-01; none may be inherited)

Item 7 (lane A's software read as the field he named):

> both fields he named are to be read, the genetics (and chemistry) workflow engines and
> the AI agent systems,

### The design session on Fable, educated on pipeline engineering first (2026-12-01, about 15:15 UTC)

Item 8 (the working method the top session wrote into brief D):

> step 0 teaching material on engineering a production pipeline and the
> rules to design by; step 1 one ledger of every principle and node of the five fields, each ending used or not used;

### The design is delivered (2026-12-01, about 17:40 UTC; top session 470516f5)

Item 4 (the design's gain as arithmetic in the earlier picture of a job):

> - Its expected gain, as calculation from the earlier counts: the cap moves from 3.08 times stock to between 3.6 and
>   4.8 over all hours, with three effects outside that arithmetic; about 1.1 at most for jobs under 7 minutes and
>   one-file jobs.

Item 10 (a general independent attack as the check):

> Open: the attack by an independent checker that the method rules ask for before a
> hypothesis is put to him for a pass; his pass.

## From briefs/KIT-ARCH-DESIGN.md

### Added 1 December, on the owner's word about this session (it outranks everything above where they differ)

Item 8 (the working method the top session wrote from no material; withdrawn on the owner's word in the next section
of the brief):

> and works in this order:
>
> **Step 0. Learn pipeline engineering first, from teaching material, before any field file.** Read end to end a few
> teaching sources on how a production pipeline is engineered: how stages are chosen and ordered; where a cheap,
> broad stage is put before a precise, costly one and why the pair beats either alone; where checks and buffers go;
> how a bottleneck is found, and where it moves when it is relieved; how a failure is contained in its stage; what is
> decided before the run and what while it runs; how a pipeline is kept simple enough to operate. Sources of the
> teaching kind: a production-engineering text on line design and constraints; a site-reliability or data-engineering
> guide's chapters on processing pipelines; the pass-pipeline documentation of a compiler in real use; course notes on
> staged and cascade architectures; control and feedback basics. Find open copies, keep the texts under
> `research-runs/kit-arch-2026-12-01/D/` with a manifest. Then write, in your notes file, **the rules you will design
> by**, each with the place it comes from. The fields are read with these rules in hand. The owner also thinks of a
> design as a system with dynamics: describe the pipeline's stocks, flows and feedback loops, not only its boxes.
>
> **Step 1. One ledger of everything the fields offer.** As you read each field file and its kept teaching texts, add
> to one table in your notes file a row for every principle and every candidate node: its id, its field, what it
> changes in the shape of a job (where work starts, how small a piece is, where an error is caught, how pieces are
> joined, what waits on what), what it needs to know and when, what it is weak at, and which other row covers that
> weakness. Nothing a field offers is left out of the table. Order of reading: C (code structure), A, B, then E
> (genetics and the cell), then F (chemistry).

> Every ledger row ends with a
> verdict: used in the chosen design (where), or not used (why). "What each field gave" is read off that ledger.
