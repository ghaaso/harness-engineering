# How each field's mechanisms can be carried into the kit's architecture (stage 2 of the redo round)

Written by session 02f44ff5 (Fable, effort xhigh), 8 December 2026, on the brief
`research-tree/build/briefs/KIT-REDO-USE.md`. His words for the round are in `research-tree/build/KIT-REDO-STATE.md`
("His words for this round") and in `docs/program/KIT-V2-DIAGNOSIS-2026-12-07.md` section 0; they outrank this file.

**Standing. Nothing here was run, built, simulated, fetched or tried.** It is a reading and a set of derivations.
Every size given for the kit is a derivation from a field's law and is marked so; none is a result. **This file
decides nothing for the new design and draws no architecture**: that is stage 4. It says what the design would have
to stand on.

**How each statement is known.** A mark follows each statement or group of statements:
- [opened] I opened the text at the place named, in this session.
- [account] taken from the round's field account (`FIELD-*.md`), whose reader read the text; I did not open the place.
  A choice of stage 4 that leans on such a statement needs the place opened first.
- [record] a file of this repository (the shipped architecture, the logs, the audits), opened by me unless said.
- [mine] my own step: an inference or arithmetic that no text states.

Contents: 0 the short version (written last) · 1 the method and its sources · 2 the kit's side: the quantities
everything turns on · 3 the mechanisms, put together across fields (ten groups) · 4 field by field, in the brief's
order · 5 mechanisms that compete for one place · 6 platform facts to be tried · 7 the shipped architecture, part by
part · 8 what was not read, and the limits of this file

---

## 0. The short version

1. **The earlier transfer rule was used as a test of fit. At its source it does not have to be** (section 1.2).
   The source treats a target that is found; a design's target is made. A feature the mechanism needs and the kit
   lacks is a requirement on the kit unless nobody can give it. The one time this was done before is in the record
   as the diagnosis says. Every entry below asks first what the kit's side would have to be, and only then what
   still fails and whose limit that is.
2. **On this platform "many workers" is a rate of tokens, not a number of sessions** (section 2.2, R3). A reading
   session of the kind measured in this round spends about six times what a five-hour window sustains; every
   token it takes in is paid for 13 to 39 times. For the fields' many, cheap, independent workers to exist here, a
   worker has to be one request on a shared, cached prefix, smaller by one to two orders. That is a choice of the
   kit. **One unknown, how each kind of token weighs on the meter (Q3), decides the size of five of the ten
   groups, and four small runs measure it.**
3. **What carries at strength once the kit's side is changed** (each a derivation, none a result):
   - Independence made before the work (group 1): a cut by a program's rule into more pieces than slots; the items
     that span borders gathered into one piece done first; the neighbour's side given as fixed text; no step that
     every piece passes one at a time. In its own field this took processor use from 30 % to 92 % on one job.
   - Accuracy from counted looks (group 3): the accuracy a place needs follows from the job's size (5 in 10,000 at
     100 places); the number of independent looks follows from what one look misses (three at 1 in 10); each look
     is made independent and is tested with planted faults; a place gets few tries and is then discarded.
   - Excess as the routine (group 4): where a variant is one request, several cost no more tokens than one
     many-request worker does today; how many follows from the pass share (9, 4, 2 at 0.3, 0.6, 0.9); passing
     losers are kept as spares.
   - A target per job before it runs (group 6): least fresh tokens, least strong-model tokens, least time.
   - A reserve that fires by itself, preparation closed during a round, the stretch without a reserve named as the
     fragile one (group 2). The size of a piece from a measured order and the end of a pass from a law (group 7).
     A record that must be sufficient, with the direction its failure takes and a test for it (group 8).
4. **What does not need carrying, because the limit it relieves does not bind here**: the absence of a centre (a
   program decides thousands of starts a second and the kit needs fewer than ten); the repertoire's extreme width
   (it answers a chance per try of 1 in 100,000; a place's is large); the sparse form of the fly's tag; the grid
   code's error correction.
5. **What stays the problem's**: a change in code can need to read anything; a fault that belongs to two places; a
   job of a handful of places; work whose worth is judgment; understanding that is not in the record; the least
   time in which one place can be written.
6. **Measured on model sessions by others** (group 10): every remedy that works acts before the write; talk
   between running workers does not carry.
7. Eleven places where two mechanisms want the same place are set side by side in section 5. What to try and
   measure first is section 6. The gaps are section 8: most statements about the tree's and the kit's fields rest
   on the round's accounts, not on a text I opened, and the field on the structure of code has no account.

---

## 1. The method, and where each part of it comes from

### 1.1 What was read for the method

Read by this session itself, before any field account was used:
- The designers' learning bank: `docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md` section 1 (every
  source with its level), section 2.2 (rules A1 to A26, P64, P71, P72) and section 3 (the method M0 to M9), whole.
  Section 2.1 (the pipeline rules P1 to P70) was not read; where a P rule is named below it is by its number only.
- The source of the transfer rule A23: Bartha, "Analogy and Analogical Reasoning"
  (`research-runs\kit-arch-2026-12-01\D\text\sep-analogy.txt`), sections 3.3.2 and 3.3.3 (lines 920 to 997), 3.5.2
  and 3.6.1 (lines 1230 to 1339), 4.1 (lines 1432 to 1518). The rest of the article was not opened.
- The practitioners' pages on carrying a mechanism out of biology: "Biologize" and "Abstract", whole
  (`...\D\text\biomimicry-biologize.txt`, `biomimicry-abstract.txt`).
- The study of fixation in design: Crilly and Cardoso 2017
  (`research-runs\kit-redo-2026-12-07\kit\D-learning\D9-crilly-cardoso-fixation\crilly-cardoso-2017.txt`), sections
  2 to 2.6 as far as line 932 and section 2.9 with the final remarks (lines 1296 to 1436). Not read: its sections
  1, 2.7 and 2.8 (how the workshop ran; experimental and other research methods).
- How an optimum moves with a constraint: Boyd and Vandenberghe, section 5.6 whole
  (`...\D10-boyd-convex-optimization\bv_cvxbook.txt` lines 14382 to 14635).
- What a design can and cannot change about a limit: Åström and Murray, chapter 14, the opening and the first part
  of 14.1 (`...\D15-astrom-murray-fbs\fbs-limits_24Jul2020.txt` lines 1 to 135); the rest of the chapter by the
  account only.
- The round's account of the bank's additions, `FIELD-KIT-learning.md`, whole.

### 1.2 The earlier transfer rule, checked at its own source (the brief's section 3)

**The rule as the kit's designers held it** (notes, A23): write out, in the source field, the connection between
the likenesses and the result; name the features that connection depends on; "check whether any critical feature is
known to be missing in the target"; if none, "the idea is worth investigating, no more". Method M2 turned the third
step into a column of the chart: "which of those are known to be absent or opposed in a coding session". [record]

**What the source says** [opened]. (a) Begin inside the source field: "There must be a clear connection, in the
source domain, between the known similarities ... and the further similarity that is projected"; this "determines
which features of the source are critical" (3.5.2, lines 1253 to 1258). (b) "there must be no critical disanalogy
between the domains"; one assesses "whether ... those critical features are known to lack analogues in the target
domain" (lines 1259 to 1262, 1284 to 1286). (c) "What counts as essential should vary with the analogical argument"
(3.3.3, lines 982 to 985). (d) The strongest form is deductive: if the outcome Q is known to be a function of
factors P1 to Pm and source and target "agree on all of the values", then Q of the target equals Q of the source
(4.1, lines 1469 to 1479); the difficulty is having such a rule at all (lines 1499 to 1518).

**What the source is about** [mine]. Every case in the sections read is an inference about a target that is found
and is what it is: lightning, the moon, boxes, a second car. The question is whether something is true of it. A
design's target is made. Some of its features are facts (the code to be changed, what the platform does) and some
are choices (what a unit of work is, what a worker holds, what is settled before work starts). For a made target
step (b) has two outcomes, not one: a critical feature the target lacks refutes the transfer only where nobody can
give the target that feature; otherwise it is a requirement on the target. Read so, the determination rule of (d) is
constructive: give the target the source's values of the factors and the source's law gives the outcome, to the
degree the law is known. The article does not say this; it does not treat design.

**What the bank's design texts say from their side.** The control text: a designer "can be faced with a process with
given sensors and actuators" and "then has limited freedom", or "the location and characteristics of sensors,
actuators, and controller are designed simultaneously" and the designer "then has significant freedom";
"co-design of the process and the controller" is how limits are met early (14.1, lines 53 to 68) [opened]. In the
same chapter, by the account: a limit that comes from where one measures is removed by measuring elsewhere (the
steering example), a limit that is the plant's own mode is moved only by feedback or by rebuilding the process, and
a delay only "by proper design of the system's computing and communications architecture"
(`FIELD-KIT-learning.md`, D15 (a), mechanism 1) [account]. The design text lists "the problem was framed so that
good designs are excluded" among four defects of a design effort (notes, A24) [record].

**The one reversal, checked** [opened]. `arch/audit/AUDIT-E.md` section 2 (lines 66 to 110): the field file had
written of a session that "its clamp is its context"; the text says the hold is a part of the work site (H1) and
that "nothing passes from the old worker to the new one" (H8); "a session keeps what it has read in itself, so by
default it is the one case where the grip leaves with the worker". The second design then changed the kit's side:
"The state of the work is kept with the work ... It holds nothing afterwards" (`harness-kit-v2/ARCHITECTURE.md`
section 1, sentence 1; decision D92). That is a critical feature given to the target, not tested against it.

**Result of the check.** The diagnosis's cause 4 holds as a description of how the rule was applied: the session was
treated as a found target. The rule's source does not require that for a design. The single time the target was
changed is in the record as the diagnosis says. I use the rule in the constructive reading and keep its last
clause: a transfer that passes is worth testing and nothing more.

### 1.3 The working method, each part with its place

1. **The unit is the mechanism with its law.** Each is written as: under these conditions, this arrangement gives
   this outcome of this size. Not the system it was seen in, and not a theme. (Notes A16 to A18, from the realist
   synthesis training text [record]; the practitioners' page: restate "without using biological terms but staying
   true to the science", and a fuller statement "might talk about the length of the fibers or the number of fibers
   per square centimeter ... if that information is important", `biomimicry-abstract.txt` lines 61 to 78 [opened].)
2. **The connection inside the field is written as a rule of what the outcome is a function of**, wherever the
   field has a law. The factors are the critical features; which they are depends on which outcome is carried.
   (Bartha 3.5.2, 3.3.3, 4.1 [opened].)
3. **Each critical feature becomes a requirement on the kit's side, and is sorted by who holds it**: the problem
   (the code and the request: what truly depends on what), the platform (a number the provider or the machine
   sets), or a choice of the kit (the unit of work, what a worker holds, how many run, what is settled first).
   Only a feature held by the problem refutes. A feature held by the platform is a number to be found: read,
   measured here, or not known. (Section 1.2 [mine]; Åström and Murray 14.1 [opened]; the shipped document's own
   failure mode C3, "before accepting a limit, ask whose it is" [record].)
4. **The size is derived from the field's law with our numbers, and marked as a derivation.** A derived size that
   needs several untried facts is no surer than the least sure of them: three conditions at 70 % each give 34 %
   (`FIELD-KIT-learning.md` D7, mechanism 2, from Heuer chapter 12) [account]. A missing number is named with the
   measurement that gives it.
5. **Each limit is asked for its price.** How much does the derived size move if the limit is loosened a little?
   The optimal multiplier of a constraint is that price; a constraint that does not bind has price zero and can be
   "tightened or loosened a small amount without affecting the optimal value" (Boyd 5.6.3, lines 14574 to 14594)
   [opened]. Used here as a question, not as a theorem: the text's results need strong duality, hold for small
   changes, and for a large multiplier give "a lower bound ... but no upper bound" (lines 14495 to 14507); none of
   that is shown for a job run by sessions. Its use: it tells which platform fact is worth trying first, and it
   says plainly when a field's strength is not needed because the limit it relieves does not bind here.
6. **Mechanisms that are one idea are put together across fields before any is weighed.** (The brief; notes A16 and
   A22; the shipped document's failure mode C4: "one mechanism offered under four headings was weighed as four small
   rows and lost four times" [record].)
7. **A check against the settled way of seeing, made by structure and not by intention.** Fixation is "a restricted
   exploration of the design space due to an unconscious bias resulting from prior experiences, knowledge or
   assumptions" (lines 280 to 282); its sources are prior solutions, "prior interpretations of the problem and prior
   methods" (lines 295 to 297); it can sit at "the problem ... the goal ... the process ... the solution", at
   "component-level" or "system-level" (lines 797 to 801); it is found in practice "as the repetition of features
   from a prior solution" (lines 675 to 677) [opened]. In the founding experiment designers repeated the shown
   features "even when participants received instructions to avoid" them (`FIELD-KIT-learning.md` D9) [account]: so
   an intention to be bold does nothing. The device used here: the kit's-side requirement of each group is written
   from the field's law before the shipped design is looked at; then the result is set against three named prior
   solutions (the lead-and-helpers skeleton, kit v2's eleven parts, "a session as it is") and asked the
   practitioners' question: "Does it give you new insights or simply validate existing design approaches?"
   (`biomimicry-abstract.txt` line 71) [opened]. Repetition is not always a fault: reuse carries "knowledge ...
   embedded in prior examples" and persistence "might be mistaken for fixation" (lines 683 to 698, 733 to 743)
   [opened]; where a mechanism lands on a part v2 already has, the entry says "strengthens" and what the law adds.
8. **Where a mechanism does not hold is stated with the case and with whose limit it is.** (The brief's point 6;
   notes A17: a finding is "in this context, this mechanism gives this outcome".)
9. **Two mechanisms that want one place are set side by side with what would decide between them**, each kept in
   the context where it holds. (Notes A7 and A22: "this mechanism in context A, that one in context B" [record].)

### 1.4 The form of the entries

The brief's six points are kept. One change of order follows from part 6 of the method: the weighing (points 3 to
6: what the kit's side would have to be, the size, what it changes, where it stops) is done once per group of
mechanisms, in section 3; the fields' own entries (points 1 and 2, with what is particular to each mechanism) are
in section 4 in the brief's order and point to their group. Section 5 holds the competitions.

---

## 2. The kit's side: the quantities everything turns on, and how each is known

### 2.1 The quantities

| # | quantity | value | how it is known | what would have to be tried to know it |
|---|---|---|---|---|
| Q1 | sessions and helpers at once | 20 helpers per session by default, settable; 16 workflow agents by default, settable 1 to 256 | read in the documentation by an earlier session, not exercised (`ARCHITECTURE.md` section 12) [record]. Seen: the desktop app refused a sixth working session started by a session (same place); five reader helpers ran at once under one coordinating session on 8 December (`KIT-REDO-STATE.md`, log of 17:31 UTC) [record] | start n one-request workers from an outside process and count refusals |
| Q2 | the plan's token meter (a five-hour window and a week) | not a published size. In this round: 17:15 to 17:29 UTC the five-hour meter rose 27 points while the round's sessions spent 15.10 M tokens (three Opus readers and their coordinator) and the owner's own repair round ran uncounted beside them; 17:05 to 17:15 it rose 43 points for 21.35 M (three Fable readers 14.6 M, the top session 6.75 M) and the same uncounted round | measured here, with an unknown share from other work (`KIT-REDO-STATE.md`, log of 8 December) [record] | read the meter before and after one known workload running alone |
| Q3 | how each kind of token weighs on the meter: fresh input, written to the cache, read from the cache, output; per model | not known. The state file quotes 2.7 to 5.6 for Fable against Opus per fresh token (`harness-kit/ORCHESTRATION.md` section 1, not opened by me) | [record], quoted | four small runs, each of one kind of token, the meter read before and after |
| Q4 | the cache: by exact prefix; lapses after 5 minutes without a hit for helpers, forks and workflow agents, after an hour for a main conversation; one machine, one directory | as given | read, not exercised (`ARCHITECTURE.md` section 12) [record] | v2's test step 1 |
| Q5 | whether a request can read a cached prefix that another request wrote | assumed yes | read, not exercised (same place: "the switch hangs on it") [record] | v2's test step 1 |
| Q6 | tokens spent per token taken into the window, for a session of many requests | about 13 on Fable (one window from about 90 K to 435 K); 32 to 39 on Opus (windows from about 100 K to 242 K and 274 K) | measured here on reading sessions (`KIT-REDO-STATE.md`, log entry on the wave of 7 December) [record]; for a worker that writes code: not known. On other repositories 97 % of tokens re-read a window (board, t1-0108; record not opened) | count per message id on coding workers (v2's test step 2) |
| Q7 | requests per landed place; tokens per landed place by kind | not known | | v2's test step 2 |
| Q8 | the share of first attempts at a place that pass its checks (q), per model and kind of place; the share of passing places that are still wrong (e0) | not known | | paired attempts on real places; faults found later per landed place |
| Q9 | how alike two attempts at one place fail (their dependence) | not known. The notes list it among what "needs measurement, not reading" (section 1.4, last bullet) [record] | | M attempts per place, the table of joint outcomes |
| Q10 | what each check misses, by kind of fault (m), and what two checks miss together | not known | | planted faults of each kind, counted per check |
| Q11 | the machine | Ryzen 9 7900X, 31 GB, one RTX 5070 (CLAUDE.md); four heavy runs at once ran at 3.67 of a perfect 4 (`ARCHITECTURE.md` section 12, kit v1) [record] | | |
| Q12 | the share of a job's work on its longest chain of dependent decisions (s) | "nobody has measured s for any real job" (`ARCHITECTURE.md` section 10) [record] | | v2's test step 3 |
| Q13 | the shortest time in which one correct place can be made (writing speed times length, plus one check) | not known | | timed single requests |
| Q14 | whether work can be sent as single requests with no session around them, at what rate; whether the plan has a slower, cheaper class of request | not known here. Nothing was looked up in this stage: nothing is fetched | | read the product's pages (needs his word), then try |

### 2.2 Three relations used throughout [mine]

**R1. What a worker costs.** A worker that makes n requests with windows w1 to wn spends about w1 + ... + wn tokens
of input (most of it re-read) plus its output. A worker of one request spends its prefix, its place and its output,
once. Q6 is the ratio between the two for the sessions measured here: every token taken in was paid for 13 to 39
times.

**R2. Throughput follows tokens per job.** Work done per window is the window's tokens over the tokens per job. The
shipped document says the same: across jobs throughput "is bounded by the plan's token windows: more jobs a week
come only if tokens per job fall" (section 10, measure 2) [record]. So the measure he put beside speed on
2 December is governed by Q6 and Q7, not by width.

**R3. The platform's width is a rate of tokens, not a count of sessions.** From Q2: at most 1.8 points of the
five-hour meter per million tokens of the Opus mix and at most 2.0 for the Fable mix (other work shared the rise),
so the window held at least about 50 M tokens of such a mix. One reader spent 6.23 M in 346 seconds, about 1.1 M a
minute (`KIT-REDO-STATE.md`, log of 17:29 UTC) [record]. A full window spread over its five hours is about 0.17 M a
minute. One reader of that kind therefore runs at about six times the rate the window sustains, and the count of
sessions (Q1) never binds first. Width in workers is the window's rate divided by what one worker spends a minute.
**For "many workers" to hold on this platform a worker has to be small in tokens per minute, by one to two orders
against the sessions measured here.** That is a requirement on the kit's side (a choice), with Q3 the unknown that
sizes it.

---

## 3. The mechanisms, put together across fields

Ten groups. Each: the members (their entries are in section 4); the law and sizes in the fields; what it depends on
there; what the kit's side would have to be for it to hold at its strength; the size it would then reach, as a
derivation; what it would change in the shipped architecture (`harness-kit-v2/ARCHITECTURE.md`, "v2"); where it
still does not hold and whose limit that is; and the check against the settled way of seeing (method, part 7).

### Group 1. Width from independence that is made before the work starts

**Members.** Published systems C1, C2, C3, C4, C8, C9, C11, C6 (its unit of work); chemistry K2; genetics B1 (no
planner divides the work); laboratory job software A5, A7, A8, A13; learning bank D17 (the law of rate of a
pipeline).

**Law and sizes in the fields.**
- With no communication between running pieces, output is linear in the number of workers: measured linear on 18,000
  mixed processors, on up to 30,000 and on up to 160,000; "there is no direct communication between the processes
  running in parallel, which is key to perfect scaling behaviour without bounds" (C3, `virtualflow-2020`
  line 36) [opened].
- What stays shared is what bounds it. The usual remedy for a shared list, a master process or direct communication,
  "results in sub-linear scaling behaviour, which normally worsens as more and more parallel running processes become
  involved" (C3, line 59) [opened]. C1: scaling "only limited by the need for a few synchronization points and the
  inherently serial steps"; more than 13-fold from 8 to 192 processors, as Amdahl's law predicts; processor use 92 %
  against 46 % and 30 % for the two designs that keep their merge steps [account].
- **Independence is made, not found.** "Nearly all inter-process dependencies in the workflow have been removed,
  including elimination of two major merge points" (C1, `churchill-2015` line 48) [opened]. Three devices: (i) an
  item that spans a border is taken out and housed in a region of its own, processed as one more region with both
  ends together (line 49) [opened]; (ii) every region carries a read-only margin of its neighbour, 3 kilobases, "to
  ensure appropriate detection ... near or spanning region boundaries" (line 72) [opened], and a finding made twice
  in a margin is assigned by position alone [account]; (iii) a figure that needs the whole sample is gathered per
  region as a small table, the tables merged, and the correction "applied in parallel to each subregion, producing
  identical results" (line 50) [opened].
- The cut is by a fixed rule into equal pieces with fixed borders, in more pieces than workers: "twice the number
  of cores available ... leads to improved load balancing" (C1, line 72) [opened]; 1,552 and 1,261 tasks for 59 or
  64 workers (C2) [account]. Piece size has an optimum: "Very few, large chunks will lead to a high per-task runtime
  but an unevenly balanced workload, whereas many little files will result in a large task scheduling and tool
  initialization overhead" (C2, `halvade-2015` line 70) [opened]. A job with too few pieces balances badly:
  efficiency about 90 % on 8 machines "drops to ~70% when using 16" (C2, line 100) [opened]; a job of two minutes
  spent about 75 % of its time being scheduled on 128 machines (C4) [account]; a rule of thumb from a workflow
  system: utilisation stays high "when the level of concurrency is kept at or below the number of seconds per task"
  (C12, `fireworks-2015` lines 692 to 695) [opened].
- The one shared thing is read rarely and in bulk: the central list "contains collections ... as elementary
  components (rather than individual" items) and is read once per job: 10 accesses a week feed 24,000 queues,
  48,384,000 times fewer than one access per item (C3, line 59) [opened].
- The same result at any width is set as a requirement: without it "different results could occur based on the
  available resources at the time" (C1, line 70) [opened].
- Equal treatment of many identical channels is put into the shape of the distributor: "control by design", "without
  incorporating a large number of sensors and actuators" (K2, `frontiers-numbering-up` lines 282 to 291) [opened].

**Depends on.** Pieces that need nothing another running piece produces; a rule that cuts without reading the
content; spanning items that a program can find; a whole-sample figure that can be built in parts; tools that give
on a part what they give on the whole (C2 reaches 99 %, C1 exactly) [account].

**What the kit's side would have to be** [mine].
1. The unit: a piece all of whose inputs are fixed before it starts: the base text, and for each border the
   neighbour's side as fixed, read-only text (the margin). Nothing made during the round by another piece.
2. The cut is made by a program from the map, by fixed borders (a symbol, a file, a region), into more pieces than
   slots, with no model turn. A model plans only what the cut cannot give: the items that span borders (a new or
   changed signature, a shared name, a schema). A program collects these into **one piece of their own**, done first
   and as one unit with both sides together. This is C1's region of spanning pairs. v2 has the idea as "joins written
   first", but with the default on the other side: its planner names all boxes and borders and a program lists
   places "wherever a rule can list them". At strength the program's cut is the default and the planner's work is
   the spanning piece only.
3. No step through which every piece passes one at a time. Pieces whose reach does not meet are landed in any
   order (C4: "table plus table", merged in a reduce) [account]; only the spanning piece and the whole check are
   shared.
4. A worker reads the list of work once for a collection of pieces, not once per piece.
5. The checks pass alike at any width: a piece's result may not depend on which other pieces ran, or in what order.
   This follows from 1.

**The size it would reach** [mine, a derivation]. Speed against one line of the same work is 1/(s + (1 - s)/p), p
the workers at once and s the share of elapsed time in shared steps. v2 has this bound with s read as a property of
the job. C1 shows s is the designer's to cut: its three devices took processor use from 30 % to 92 % on the same
job. In a kit built this way s is (the spanning piece + one whole check + the hand-back) over the whole: not known
for any job; v2's test step 3 and a timing of those three steps give it. p comes from R3. With sessions as measured
here p is below one, sustained. With a worker of one request reading a cached prefix of 20 K and writing 2 K in
half a minute (about 45 K a minute), a window's sustained rate of 0.17 M a minute carries about four such workers
if a cached token weighs like a fresh one, and several times four if it weighs a small fraction; in a burst, a
window of at least 50 M tokens holds at least 2,000 such requests. These figures rest on Q3, Q5, Q13 and Q14, none
of them measured; by method part 4 they are no surer than the least sure of the four.

**What it would change in v2.** Replaces, as the default path: part 4 (planners by levels; they remain for a
spanning piece too large for one write) and rules 3 to 5. Makes unnecessary for pieces that do not meet: part 8's
batches and the split of a failed batch (they remain inside a set of coupled pieces). Changes part 5 (work handed
out per collection) and part 6 (the unit). Strengthens D94's "a program makes the places" and D98: a registered read
across a border is the measure of whether the margin was wide enough.

**Where it still does not hold, and whose limit.**
- A change in code can need to read anything; a genome's coordinate has no counterpart that fixes what is near.
  The problem's. The field has the same trouble in small: "pathological regions" with orders of magnitude more
  material broke the balance and forced two rewrites (C4, the 2017 dissertation) [account].
- A job of a handful of places has nothing to balance (C2's small job; C4's two-minute job). The problem's.
- Measured on model sessions, by the papers' own counts [account]: two sessions unaware of each other, on two
  requirements that touch the same code, passed 16 % against 62 % for one session holding both (B5); more writers
  stop helping "once the manager can no longer partition the repository into disjoint units" (B1); with landing one
  at a time through tests "wall-clock time is not substantially reduced" (B2). The cut and the shared landing bound
  sessions exactly as they bounded the genome pipelines before C1, and none of the measured systems has C1's three
  devices.
- The margin is known to work for sessions in one constructed setting: a description of the neighbour's finished
  change, "averaging about 130 tokens", cut the failures that appear only when two patches meet from 2.50 to 0.04,
  98 % (B4, `passes-alone` line 161) [opened]. Its condition is in the same line: "a complete and accurate
  description of the change". The neighbour's side must be fixed first: that is device (i), not a message.
- p: the platform's (the meter), sized by Q3; and a choice (tokens per worker, R3).
- An identical result at any width cannot be had: a model's output differs from run to run. The platform's. What
  can be had is that the same checks pass.

**Against the settled way of seeing.** "Interface-first decomposition" is the software name for device (i) alone.
What the law adds, and v2 lacks: the cut by rule as the default with more pieces than slots; one spanning piece;
margins as fixed text; no serial landing for pieces that do not meet; the list read per collection; and s as a
thing that is engineered, with its size in the field (30 % to 92 %).

### Group 2. Starts prepared ahead and in excess; a reserve that fires by itself

**Members.** Genetics B1, B6, B9 and the earlier E1; published systems C3 (the prepared library), C6; laboratory
job software A1, A2, A3, A4, A5, A7, A8; chemistry K16; the tree's database field DB-G.

**Law and sizes in the fields.**
- "About 100,000 potential replication origins form ... but only 20-30% of them are active"; copying "takes about
  10 h and involves the activation of roughly 30,000"; "at any given time ... about 10% of replicons are activated
  and replicate simultaneously" (B1, `courtot2018-dormant-origins` lines 15 to 35) [opened]. The unwinding engines
  are loaded "in a large excess"; removing part of the excess leaves normal copying intact and gives
  "hypersensitivity to replication inhibitors due to the lack of dormant origins" (lines 237 to 242) [opened].
- **The law of the reserve:** "the density of origin firing depends on fork speed": slowed forks, more starts;
  faster forks, fewer; the cell "starts compensating ... within half an hour"; the regulation is "at the level of
  individual clusters" (lines 251 to 268) [opened]. One proposed mechanism has no controller in it: a dormant start
  has "a precise lap of time to fire before being passively replicated then inactivated by forks from adjacent
  origins"; when the neighbouring fork is slow it has "an increased probability to fire" (lines 296 to 301)
  [opened]. The review gives this as one of two hypotheses.
- Where there is no reserve the work breaks: the regions that fail under mild stress show "a paucity of replication
  origins" and "an incapacity to activate additional origins"; most are very long genes (lines 280 to 286) [opened].
- Preparation is closed while copying runs, so that nothing is copied twice; an unused prepared start is cleared by
  the fork that passes over it and costs nothing further (B1, items 1 and 7) [account].
- A switch that is fully armed and held by a brake, released at once when every condition is met (B6) [account].
- State set up once in a worker that stays, so that the cost "doesn't have to be paid for every invocation, but
  instead is paid once and shared many times" (A1, TaskVine manual, "Stateful Serverless Computing") [opened];
  meant for calls of ten seconds or less with substantial start-up [account]. "A small buffer of already setup
  simulations" lets freed capacity be used at once (A8) [account].

**Depends on.** Preparation finished before work starts and forbidden during it; an unused prepared start that
costs nothing more; a neighbour that can always finish a stretch whose own start never fires.

**What the kit's side would have to be** [mine].
1. Two kinds of preparation, with unlike costs. (a) Made by a program: the exact text of a place, its margins, its
   checks. No tokens. (b) Read by a model: a prefix written to the cache. It costs its tokens once per life of the
   cache entry (Q3 says how much) and lapses five minutes after its last hit (Q4).
2. For (a) the cell's ratio holds as it stands: every place the map can name is prepared before the round, three
   to five times more than will be used; an unused one is dropped at no cost.
3. For (b) "costs nothing further" is false unless the prefix is shared: one prefix for all places of an area, and
   a root shared by all areas (group 6). The excess is then in places per prefix, not in prefixes.
4. **The reserve as a rule with no decision in it.** Every place in work has a second start armed. It fires when
   the first has not delivered within the place's lap of time; whichever proposal passes first is kept and the
   other is cleared. The lap is a multiple of the measured time of that kind of place (Q13). What the law then
   predicts: second starts rise by themselves where workers are slow and fall where they are fast, area by area,
   with no rule about idle slots.
5. Preparation is closed during a round: the set of places is fixed when the round starts, and a place found
   during it waits for the next round. In the cell this is what gives "once and only once" without a lock.
6. No stretch without a reserve. A chain kept in one hand is the long gene. Either it is cut where its state can
   be put down so that a second worker can start there (group 8), or it is named as the job's fragile part.

**The size it would reach** [mine, a derivation]. For (a): the field's 3 to 5 at no token cost. For (b): per
start, the prefix over the number of starts it serves before it lapses, plus one cached read. For the reserve: the
number of second starts is the share of places whose first worker runs past the lap, a tail share that needs the
measured spread of times per kind of place; what it buys is the tail of the job's time. No figure can be derived
before that spread is measured.

**What it would change in v2.** Strengthens part 3 (the loader) and D93. Replaces rule 11's order for idle slots, as
far as second attempts go, by the lap rule. Splits rule 2 ("load every named area ahead") into (a), which holds in
excess, and (b), which is governed by group 9's allocation law. Competes with section 6's "found work ... is added
by the dispatcher" (section 5 below).

**Where it still does not hold, and whose limit.**
- "Costs nothing further" for a prefix a model has read: the platform's (Q3, Q4).
- The neighbour "can always finish" only if the place's state is on the work: a choice, made in v2 (D92). Inside a
  chain it fails: the problem's where the chain is true dependence, a choice where it is habit.
- Closing preparation costs found work one round of delay: a choice, decided by how often places are found during
  a round (v2's test step 3 counts them).

**Against the settled way of seeing.** "A warm pool" and "speculative execution" are the names v2's forms carry.
What the law adds: the split by cost, with the excess put where it is free; the lap rule in place of a priority
list; closure during a round; and the statement that the places without a second start are where a job breaks.

### Group 3. Accuracy from independent looks, with a reset between them

**Members.** Genetics B5, B11, B10, B2, B6 and the earlier E4; chemistry K5, K13, "K5, added"; published systems
A1, A2, A3, B1; the tree's immune field IR-C; agent systems B4; learning bank D7.

**Law and sizes in the fields.**
- One use of the difference D between right and wrong gives an error of exp(-D); a driven, nearly irreversible
  step between two points of leaving gives "an error rate as low as" exp(-2D) (B11,
  `arxiv-2111.01189-proofreading-energy-error` lines 207 to 210) [opened]; n such steps give the single error to the
  power n + 1 (the earlier E4, from the course text) [record].
- Only if the first look has time to act. With the driven step much faster than the first leaving, "although the
  system is far from equilibrium, we do not obtain any improvement over the error rate near equilibrium" (B11,
  lines 278 to 281) [opened]: the fuel is spent and no accuracy is bought.
- The accuracy needed follows the length of the product: the chance of an error-free product of length L at error
  e per unit is e^(-eL) (the earlier E4) [record].
- **Layers multiply only if independent.** A layer is "independent of the initiating event or the action of any
  other layer", and its "effectiveness and independence ... must be auditable" (K13, `pslg-fuel-storage-lopa` lines
  3494 to 3497) [opened]. A second alarm on the same gauge counts for nothing; a person acting on an alarm may be
  claimed at 1 in 10, at best 1 in 100; the ordinary control system counts as part of the hazard, not as a layer
  (K13, "K5, added") [account].
- **A layer is worth what its testing makes it.** Failure on demand is about (failure rate x test interval)/2; "the
  test frequency ... should be at least 2 and preferably [at least] 5 times the demand frequency"; frequent demands
  "effectively proof-test the function": one function is level 1 against a hazard every two weeks and level 3
  (4 in 10,000) against one every ten years (K5, `icheme-xviii-23-pfd` lines 93 to 119) [opened]. A layer that is
  rarely called "may develop unrevealed faults" (K13) [account].
- **Few tries select; many tries erase the selection.** "Any mechanism that limits the total number of encounters
  will ... favour higher affinity clones because they have a higher chance of binding successfully in an early
  attempt"; a wait of half an hour between tries is enough, four hours gives 60 to 70 % good output; making every
  try harder is the weaker lever because it "also strongly reduces the selection probability for high affinity
  clones" (B10, `arxiv-qbio-0611046-gc-selection` lines 431 to 458) [opened]. A model's result.
- **A scarce second judge.** Selection is strongest "when only about 0.5-1% of all" cells can rescue a given cell,
  and "only slightly enhanced" at 5 to 10 % (B10, lines 576 to 585) [opened]. It is robust because access to the
  target is not what is competed for (lines 587 to 589) [opened].
- The record of the last test is destroyed before the next test, so that each round tests "for their ability to
  still bind", not for a gain on the old result (B2) [account].
- A fault that single reviews catch only 90 % of the time is written into every later review: "the meta-review
  ensures that all future reviews ... definitively address this" (A1, `ai-co-scientist` lines 996 to 1001) [opened].

**Depends on.** Looks that are independent chances to reject; a reset between them; a difference between right and
wrong that the look can see at all.

**What the kit's side would have to be** [mine].
1. The accuracy needed per place is computed from the job. With N places and a share eps of jobs allowed back with
   a fault, e is at most eps/N (from e^(-eN)). N = 100 and eps = 5 %: 5 in 10,000 per place.
2. The number of looks follows: n is at least ln(e/e0) / ln(m), e0 the fault share of raw attempts (Q8) and m the
   share one independent look misses (Q10). For illustration only, with e0 = 0.2 and eps = 5 %: m = 0.1 gives 2, 3
   and 4 looks for jobs of 10, 100 and 1,000 places; m = 0.3 gives 5 looks at 100 places. Until m is measured the
   field's ceilings say what may be claimed: a look by a model no better than the operator's 1 in 10; a check by a
   program misses nothing of the kinds of fault it tests and everything else, so its m is its cover of the kinds.
   This is the law that sizes; v2 has "cheap checks in order" and three gates, without a count.
3. Independence is listed pair by pair, as the protection analysis lists it: a shared window (a look that sees the
   writer's reasoning), a shared model, a shared check (a test the writer saw and fitted), a shared reading of the
   request. A look by a model counts as a layer only if it sees the product and the request and not the writer's
   history (the destroyed record); if it looks for another kind of fault than the layer before; and if a product
   that fails is discarded and made again from the work, not mended in the same window (the reset).
4. **Few tries.** A place gets one or two tries at its check inside a fixed time; then it is discarded and made
   again from a fresh start or from a near variant (group 4). The law: among attempts that pass within n tries the
   share made on a right understanding is g(1 - (1 - a)^n) / [g(1 - (1 - a)^n) + (1 - g)(1 - (1 - b)^n)], g that
   share before any test, a and b the pass shares per try of right-minded and wrong-minded attempts. Many tries
   return g. For illustration, g = 0.7, a = 0.8, b = 0.2: 0.90 after one try, 0.78 after five, 0.70 after many.
   Whether a and b differ so for a place is Q8 counted by tries: faults found later, per landed place, by how many
   tries it took.
5. Pace: a writer may not build on its own output faster than the first look can reject it (B11). Group 5 and
   section 5 take this up against early starts.
6. Every layer is proof-tested with planted faults, at twice to five times the rate of real faults of its kind. A
   layer that has not fired is taken as dead until tested.
7. A kind of fault seen once in a job is written into every later look of that job and into the planted set.
8. The gate is held at each place (B6: the check in the middle of division sits at each unit); the job's gate opens
   when every place's has.

**The size it would reach** [mine, a derivation]. The count of looks per kind of place, by 1 and 2, once e0 and m
are measured; and by 4 a gain in the share of right work among passing work that needs no further check, only a
limit on tries. No fault rate of the kit can be stated before Q8 and Q10.

**What it would change in v2.** Strengthens part 7 (the sorter) and the gate table of section 8, and gives both a
count. Changes part 10: v2 holds that a lens "is never a gate"; by this law a look by a model that is made
independent and proof-tested is a layer with a claimable m. Whether it then gates is stage 4's. Replaces rule 9's
"after the computed passes" by few tries and discard (section 5).

**Where it still does not hold, and whose limit.**
- A fault that no look can see passes every layer. The problem's where the request does not say what right is; a
  choice where a check could be written.
- A fault that belongs to two places: each "passes alone" (B4). No look at one place sees it; only a look that sees
  both does: the spanning piece or the whole check. The problem's.
- Independence between looks by one model is Q9, not known. A model judge is not even repeatable: given the same
  pair again it chose the same item in 88 % of comparisons (A3) [account]. The 1 in 10 is a figure for people.
- Discard-and-remake costs a whole place each time; in the cell it costs one unit of a chain. It is cheap only if
  the place is small: a choice (group 7).

**Against the settled way of seeing.** "Staged checks" and "release gates" are v2's forms. The law adds the
required accuracy from the job's size, the count of looks, the table of independence, the proof test, and the
limit on tries, which is the reverse of the usual retry loop.

### Group 4. Many variants, a target held on display, the winners expanded

**Members.** Genetics B2, B3, B10 and the earlier E10, E11; the tree's immune field IR-B to IR-H; published systems
A1, A2, A4, B1, B2, B3, C3 (stages, replicas), C6 (the law of many short runs), C11; chemistry K10 and the earlier
F8; learning bank D4, D8, D17.

**Law and sizes in the fields.**
- **The law of waiting.** For an event that is waited for, M independent runs see the first one M times sooner:
  P_M(t) = M k exp(-M k t); "what would normally take 30 years on a single CPU could be simulated in 10 days using
  1000" (C6, `foldingathome-genomeathome` lines 230 to 245) [opened]. Its limit: "no single ... simulation can fold
  a protein faster than the time it takes to transit the folding barrier"; where adding workers stops helping
  measures that time (lines 304 to 318) [opened]. The coupled form: when the first run crosses, "we restart all of
  the simulations from that intermediate state", which makes "a chain of single barrier crossing problems, each
  characterized by a linear speed-up"; it rests on detecting the crossing, "the most difficult scientific issue"
  (lines 246 to 252, 319 to 327) [opened].
- The standing repertoire: 10^7 or more distinct clones; a random pair matches at about 1 in 100,000 (B3, the
  tree's IM1) [account]. The width answers a very small chance per try.
- The funnel: 1.3 billion scored cheaply, about 3 million scored again more dearly, 590 chosen, 69 confirmed;
  several cheap tries "can be more efficient" than one thorough one; the quality of the best 50 rises with the
  number screened (C3) [account].
- The selection cycle: 50 to 200 founders, 1 to 6 divisions a cycle, separate islands with little exchange, a low
  threshold kept on purpose, weak binders not lost (B2) [account]; in the model 0.8 of the selected go round again
  and 0.2 leave (B10) [account]. Help buys more than survival: it sets "the number of divisions that they will go
  through during their next" cycle (B2, `ora-germinal-centre-A` lines 137 to 145) [opened].
- New variants are added; winners are never written over: the step "generates new hypotheses; it doesn't modify or
  replace existing ones. This strategy protects the quality of top-ranked hypotheses from flawed improvements" (A1,
  lines 987 to 991) [opened].
- A search is made small by a proposer that ranks, a filter behind it, and a cheap look ahead; a sub-problem solved
  once serves every plan that contains it; proposers of unlike kinds have "distinct strengths and failure modes",
  and agreement between them is a sign of confidence; the first choice of one proposer is right 33 to 53 % of the
  time, one of its first ten 56 to 85 % (B1, B2, B3) [account].
- A fixed budget spread over kinds of need: equal marginal saving over the kinds that get any; the share as the
  frequency to the power 1/(1 + alpha), the square root at alpha = 1; for harm that saturates, rare kinds get
  nothing; growth on a hit that falls with what is already held, since growth by a constant factor lets the
  recurrent take over (IR-F, IR-H) [account]. Models.
- Dominance: clones double every 6 to 8 hours, so a day's lead is 8 to 16 times; the winner starves the rest
  through the shared target; the order of meeting fixes what is answered later (IR-D, IR-E) [account].

**Depends on.** A target held and not used up; variants cheap to make; variants independent of each other; a way
out for the unselected; rounds.

**What the kit's side would have to be** [mine].
1. A variant is one request over a shared prefix (R1). M variants of a place then cost M x (one cached read of the
   prefix + one output), against the sum of the re-read windows of one worker that makes many requests. **At the
   token count of one such worker, about (the sum of its windows) / (prefix + output) variants can be had; for the
   sessions measured here that ratio (Q6) is 13 to 39.** This is the condition under which excess as the routine
   costs no more tokens than a single attempt does today. It is a choice of the kit (the worker is one request),
   resting on Q5 and Q3.
2. The number of variants comes from the law: the chance that at least one of M passes is 1 - (1 - q)^M, so
   M = ln(1 - P) / ln(1 - q). For a place a model can usually write q is large, not 1 in 100,000. For illustration,
   for P = 0.95: q = 0.3 needs 9, q = 0.6 needs 4, q = 0.9 needs 2. **The field's extreme width is the answer to a
   very small q and is not what the kit needs**: the law gives a small M, different for each kind of place, and
   M = 1 where q is near 1. (Method part 5: the limit that the width relieves does not bind here.)
3. Independence of the variants is the real requirement (Q9). The fields have it free, from thermal noise and from
   randomly made receptors. The kit has to make it: other models, other prefixes (islands), another stated
   approach, and no sight of each other's attempt within a round.
4. The target is held and not used up: a check that exists before the variants and that they cannot fit themselves
   to (group 3, point 3). Where a place has no check there is no selection, only agreement among variants made
   differently, and that counts only where the request fixes one right answer.
5. Rounds on islands for a hard place: M variants; the check; near variants of the best few, with new ones added
   and winners never written over; most winners go round again; stop at a pass or at a budget.
6. **Passing variants that did not win are kept, tagged.** When the whole check later fails at that place, the
   next-best kept variant is put in by a program before anything is written again. With M kept at each of n
   independent places the kit holds M^n whole results for n x M writes (the earlier F8: operations add, results
   multiply) and uses them one swap at a time; the tag is the ledger's entry. v2 stops the losers and drops them.
7. Excess is spread by the allocation law: attempts m_i per place that make the weighted chance of failure, the sum
   of w_i (1 - q_i)^(m_i), least within a budget; equal marginal saving over the places that get more than one;
   w_i is what a failure there holds up.
8. Racing does not give the waiting law's M-fold speed: a place's time is mostly the writing of it, the transit,
   and the law's own limit applies at once. Racing buys the chance P and the tail.
9. What is remembered across jobs grows less the more of its kind is already held, and is discounted with time
   (IR-H). Without that the remembered answer holds back the fresh one after the code has changed (IR-E); measured
   on sessions: given the other's edit history, overwriting rose from 15 % to 30 % of hand-offs (B5) [account].

**The size it would reach** [mine, a derivation]. By 2, for a kind of place with q = 0.6 the chance of a pass in
one round goes from 0.60 to 0.94 with three variants and 0.99 with five, if the variants are independent. By 1 the
token cost of three to five such variants is below that of one many-request worker wherever Q6's ratio for coding
workers is above 5. Neither q, nor the dependence, nor that ratio is measured.

**What it would change in v2.** Replaces D96's restriction to idle slots, rule 11, and the first and third of rule
12's three conditions (kept: a check that runs is the selector; attempts made different on purpose; never two
writers on one text). Lane 3 becomes the ordinary treatment of any place with a small q, not a lane. Part 7's "keeps
the first attempt that passes" meets a rival (section 5). Part 1 (memory) gains a law.

**Where it still does not hold, and whose limit.**
- No check, no selection. The problem's, unless a check can be written from the request.
- If attempts by one model fail alike, M buys little (v2's own failure mode A7). Not known: Q9.
- The M-fold gain in time is not available (point 8): the problem's and the platform's (Q13).
- Work whose worth is judgment has no selector: statements made by combining were right 57.9 % of the time and
  "there exists no automated method to reliably evaluate if a claim is accurate, novel, and significant" (A2)
  [account]. The problem's; v2's lane 1.

**Against the settled way of seeing.** "Racing attempts against tests" is the name. What the law adds: the condition
under which excess costs nothing extra; M from q; independence as the thing to engineer; kept losers as spares;
the allocation law; and the finding that the extreme width is not needed here, with the reason.

### Group 5. Control: layers of simple loops, the rate set at the bottleneck, no centre

**Members.** Chemistry K11, K12, K15, K4, K14, K2 and the earlier F13; genetics B7, B9, B6, B1 and the earlier E9,
E14; learning bank D5, D6, D15, D17, D1 and D2; laboratory job software A2, A3, A5, A8, A13; published systems
C12; the tree's database field DB-F, DB-G.

**Law and sizes in the fields.**
- A hierarchy of simple loops, not one optimising controller: "One fundamental reason is the cost of modeling and
  tuning this controller", against a hierarchy that "without much need for models, is used effectively to control
  most chemical plants" (K11, `c3-skogestad-cce2004-complete-plants` lines 162 to 173) [opened]. Layers are apart in
  time scale; an inner loop at least four times faster than the outer (K15) [account].
- **The rate is set at the bottleneck.** "Identify the main bottleneck in the plant ... Set the production rate at
  this location" (K11, lines 377 to 380) [opened]. Otherwise: back off from the limit, "economic loss"; or use the
  feed to take over, "a very 'slow' loop dynamically because of long physical distance"; or add a surge tank; or
  re-assign every level loop upstream (lines 354 to 375) [opened]. In the course's worked plant the two structures
  give 136 and 147.3 against a nominal 174 (K11) [account; which is which is not legible].
- What to hold constant: the active limits first; then variables for which a constant set point gives an
  acceptable loss with no re-optimising; never the cost itself; where such variables exist the optimising layer
  "gives little benefit and should not be used" (K11) [account].
- A set point is set back from a hard limit by the measurement bias plus the largest dynamic error (K11) [account].
- A loop with recycle fed at a fixed rate snowballs: beyond a point there are "no feasible steady states"; a flow
  inside the loop is fixed instead (K11) [account].
- A list of what is given up in order when a limit is reached, and inputs that may saturate paired with what may
  be given up (K12) [account].
- Under overload a cell first halts new production, then raises its helpers through a sensor those helpers
  themselves hold down, then clears what cannot be mended; recovery is a step of its own (B9) [account].
- Of over 16,000 three-part circuits several hundred return to their base level after answering a change; most are
  a negative feedback loop or a feed-forward with a lagging brake (B7) [account].
- A central decision-maker has a ceiling in decisions per second: one scheduler about 10 jobs a second (A8)
  [account]; one database node "between 5-6.5 workflows per second" (C12, lines 685 to 687) [opened]; schedulers
  nested two and three deep 23.5 and 48 times more (A8) [account]; scheduling locally first, over 1.8 million tasks
  a second (A13) [account].

**What the kit's side would have to be** [mine].
1. First the price (method part 5). The kit decides the starts of places that each take tens of seconds, at a width
   the meter sets (R3): well under ten decisions a second. A program makes thousands a second. **The limit that the
   cell's lack of a controller and the laboratories' nested schedulers relieve does not bind in the kit.** One
   dispatcher program holds at any width the meter allows. The diagnosis lists "the absence of a centre" among what
   did not come across; by this law nothing is lost there.
2. The centre that does bind is one made of model turns: the planner, whose service time is minutes. Taking it off
   the default path is group 1, point 2.
3. The rate is set at the bottleneck, found per job as "the last constraint to be reached as we increase
   throughput" (K12) [account]: the meter, the check slots, or the spanning piece. Starts are pulled by its free
   capacity. v2 has this as rule 17, from the earlier F13.
4. Back-off: the token window is a hard limit read with delay. The set point is the limit less the reading error
   and less the largest rise between two readings. This round's log holds such a rise: 43 points in ten minutes.
5. Variables held constant, in place of sizes recomputed from rates on every job (v2 section 6). Candidates, each
   a hypothesis: ready places per free slot (a manager counts as hungry while waiting tasks are fewer than the
   larger of 10 and twice the workers, A1) [account]; the number of places in the redo loop; the wait at the check
   as a multiple of one check's time. K11's four requirements are the test of each.
6. A list of what is given up, in order, when a limit is reached: first excess variants, then second starts, then
   lenses, then loading ahead, then throughput; never the window and never the rule that no worker writes the
   user's files.
7. Under overload, stop starting first (B9). v2 adds capacity first (section 5 below).
8. A raised setting returns to its base by itself.
9. A map of control measured per kind of job: each stage's share of the critical path, and per resource its use,
   its queue and its errors (D17) [account].

**The size it would reach** [mine]. The back-off: from the meter's own log. A loss from setting the rate in the
wrong place is known in its field only (about 15 % and 22 % below nominal in K11's case); for the kit it cannot be
derived.

**What it would change in v2.** Keeps part 5 as one program and says nested dispatchers are not needed.
Strengthens rule 17 with the back-off, the held variables and the give-up list. Changes part 9's order under
overload.

**Where it still does not hold, and whose limit.** The rules are for steady running; a job starts empty and ends
empty, so they describe the long middle of a large job (the earlier E14 says the same of its own law) [record].
The problem's. Finding self-optimising variables needs a model good enough to find the active limits. Not had.

**Against the settled way of seeing.** "Backpressure" is the name. The additions are listed above; so is one thing
taken away, the cell's lack of a centre, with the reason it is not needed.

### Group 6. A target computed before any design; the order of design by layers; what can be recovered

**Members.** Chemistry K1, "K1, added", K10, K9, K3 and the earlier F1 to F4, F10; published systems B1 to B3;
the tree's database field DB-A, DB-B; laboratory job software A15, A1 (names made from content), C12 (duplicates);
learning bank D4, D6, D10.

**Law and sizes in the fields.**
- The least outside heating and cooling that any design could reach is computed before a design exists. Cut the
  temperature scale into intervals; take each interval's surplus or deficit; pass the surpluses downward; where the
  running total would go negative heat would be "moving from a lower temperature to a higher temperature", so the
  most negative value is added at the top. That amount is the least heating, what leaves at the bottom the least
  cooling, and the place where the flow is zero is the pinch (K1, `c8-dtu-pinch-tech-1` lines 208 to 248) [opened].
  In the worked case: 1,710 kW and 280 kW (line 246) [opened], against 14,570 and 13,140 with no recovery [account].
- "The pinch point divides the process into two separate systems which ... should be designed separately"; no
  exchange across it (lines 273 to 283) [opened]. Design starts at the pinch, the most constrained place, and works
  outward; for the network itself "there is not any clear method" (K1) [account].
- It depends on one conserved quantity with one scale of quality along which it flows one way only, and on every
  stream's duty being known before design (K1) [account]. The same targeting has been carried to water, hydrogen
  and carbon: a quality, a flow, a load, a high-quality resource and a low-quality one ("K1, added") [account].
- Design proceeds from the core outward, reactor, separators, heat recovery, outside supply, and "targets ... can be
  set prior to the design" ("K1, added") [account].
- Steps run without isolating what is between them are one design: "all reaction steps have to be designed to be
  compatible with the whole sequence". Joined they can do better than apart (what decayed while waiting is passed
  straight on) and worse (something that used to happen while the material waited no longer happens; the cure was
  an added element, which "increased the number of steps ... [but] was advantageous in context of the whole
  process") (K9, `lovei-multistep-flow-design` lines 117 to 134) [opened].
- An estimate built on estimates passes its error upward: ten-fold in one filter reaches every join above it;
  estimates are "usually underestimates", off "by several orders of magnitude" with many joins (DB-B) [account].
- A finished job is reused when its exact command and inputs come again (A15) [account].

**What the kit's side would have to be** [mine].
1. Two quantities of the kit have the pinch's structure: one amount, and one scale along which it moves one way.
   (a) **Text already paid for.** A cached prefix serves any later request that begins with exactly that text and
   no other request: the order of prefixes is one-way. What each worker must have read is listed before the round
   (group 1's cut gives places and margins). So the least fresh input that any arrangement could need is known
   before design: the size of the union of the distinct text all workers must see, each token fresh once. The
   arrangement that approaches it is a tree of prefixes: what all need at the root, what an area needs below it,
   the place last. "Start at the most constrained point" reads: order every request from the most shared text to
   the least shared. The counterpart of the least temperature difference is two-fold: the match must be exact (one
   changed token ends the shared part; v2 appends its joins after the prefix for this reason) and it lapses in
   five minutes.
   (b) **Model strength.** A stronger model can do a weaker one's work and not the reverse. Each place has a least
   strength that passes it (Q8 per model); each strength has its supply of tokens in a window, weighing unlike
   amounts (Q3). The cascade from the strongest downward gives the least strong-model tokens any assignment could
   use, and the level at which they run out. Above that level no strong-model token goes to work a weaker model
   passes.
2. **The target is stated per job before it runs:** least fresh tokens, least strong-model tokens, least elapsed
   time (the longest chain of true dependence at Q13 per place, plus one whole check). The run is reported against
   them. This gives the measure "efficiency" a denominator that belongs to the job and not to the last run.
3. Order of design, from the core outward: how a place is written (the unit and its one request); the checks behind
   it; recovery (the tree of prefixes); the outside supply last (fresh tokens, the meter). The outer layers may send
   a change back to the core.
4. The whole line is one design (K9). A case of "worse when joined" in our terms: what a long session did while it
   waited (it re-read its own earlier output, it saw its neighbour's change) no longer happens when a place is one
   request. The field's cure was an element added to the line, not a return to the flask.
5. Plans built on stacked estimates err upward by orders (DB-B). A cut that needs no estimate (group 1's rule) is
   preferred to a plan many levels deep on estimated sizes and pass shares.
6. A place whose prefix, text and joins equal those of a place already done, in this job or an earlier one, is not
   run; its result is copied (A15). Needs keys made from content.

**The size it would reach** [mine, a derivation]. For 1(a): today each token taken in is paid for 13 to 39 times
(Q6, on reading sessions). The floor is once, fresh, plus what the cached re-reads weigh. If a cached read weighs
nothing on the meter, tokens per job fall by about Q6's factor; if it weighs like a fresh token, a one-request
worker still pays its whole prefix at every request and sharing saves time only. **Q3 alone decides the size of this
group, and four small runs measure it.** For 1(b): if a share a of a job's tokens needs the strongest model, the
least is a times the job; a is not measured. The field's own figure (heating down by 88 % in the worked case)
belongs to that case's streams and is not carried.

**What it would change in v2.** Adds a part v2 does not have: a target computed per job before it runs; v2's "no
gain figure is given, because none can be derived" (section 10) stays true of the gain and stops being true of the
floor. Strengthens part 3 (the prefix becomes a tree ordered by sharing), D100 (a model per part, now with a
computed least) and measure 3.

**Where it still does not hold, and whose limit.** Duties are known before design only after group 1's cut; work
found while working lies outside the target: the problem's. The exact match and the lapse: the platform's. The
method gives the target and not the arrangement; the tree of prefixes is itself a design to be tried. That a
stronger model is at least as good at every kind of place is assumed, not shown.

**Against the settled way of seeing.** "Prompt caching" and "model routing" are in v2 and in CLAUDE.md rule 5.
What the law adds: floors computed per job; the two cascades; the order of text by sharing; a denominator for
efficiency.

### Group 7. Conversion per pass as a design variable: the loop, the size of a piece, the end of a pass

**Members.** Chemistry K3, K14, K8, K11 (recycle) and the earlier F7, F11, F12; learning bank D1 and D2, D4, D5,
D6; genetics B8, B9; laboratory job software A9; published systems C5 and C6 (the code).

**Law and sizes in the fields.**
- A reactor converting 10 % a pass, with a separator and a recycle, reaches 95.7 % overall; every unit in the loop
  then carries about ten times the fresh feed (the earlier F11, from the course slides) [record].
- The target is the rate of production, not conversion per pass; at infinite flow the product in the outlet
  "is vanishingly small", so the separator sets the practical best point (K3) [account].
- Selectivity: with a wanted reaction of order a1 and an unwanted one of order a2 from the same feed, the ratio of
  their rates goes as concentration to the power a1 - a2. Higher a1: keep concentration high (the tube). Higher a2:
  keep it low (the stirred tank). Equal: no preference (K3) [account]. A wanted product that reacts on rises and
  then falls with time: there is a best time (K3) [account].
- A batch's rate is X C V / (t + t_down); the reaction time that makes it greatest satisfies (t + t_down) dX/dt = X;
  "there may be no optimum" (K14) [account].
- Work that returns with probability p multiplies a station's load by 1/(1 - p) (D1, D2) [account]; the returning
  item "cannot wait in the queue for itself" (Zukerman, `1307.2968.txt` lines 15054 to 15056) [opened].
- When activity has fallen: restore, use elsewhere, reclaim or discard, by whether the loss is reversible (K8)
  [account].
- A helper that holds must bind "strong enough to prevent aggregation ... yet weak enough to allow ... timely
  release"; a stuck product is unfolded and let go for another chance (B8) [account].

**What the kit's side would have to be** [mine].
1. A worker is not asked to finish. It is asked to do only what it does right and to hand the rest back untouched
   and named. The check sorts; the rest goes round. Completion belongs to the loop.
2. **The size of a piece is set by a measured order, not by "one straightforward write".** Measure, per kind of
   place and per model, how the share of faults per decision changes with the number of decisions asked in one
   request. Rising: small pieces, many passes. Flat: the size is free and group 1's law of piece size sets it.
   Falling: larger pieces. No text read says which holds for a model.
3. A pass ends at the batch's best point: when the progress added per token falls to the average per token with the
   start counted. With a window that grows at every request that point comes early. This round's reading sessions
   were sized so, once, by hand: "the lot-sizing point for a start-up of about 1.2 M and about 20 K a call is about
   370 K" (`KIT-REDO-STATE.md`, log of 8 December) [record].
4. With a share f of places failing their check at each pass, the check carries 1/(1 - f) times the places. Its
   slots are sized for that.
5. One flow in the loop is fixed: the number of places in redo at once. Fresh starts take up the variation.
6. A best number of passes exists (the product that reacts on); past it a mended place loses more than it gains.
   With group 3's few tries this is the way out: discard.
7. A failed place is held with its state by a program, so that half-done work touches nothing, until a stronger
   worker is free (B8's holder). v2 has this as the return to the ready set.

**The size it would reach** [mine, a derivation]. The loop's load: 1.43 times at f = 0.3, twice at f = 0.5. The
earlier F11's figure read for the kit: a worker that completes a tenth per pass still completes nearly all in the
loop, at about ten passes of its prefix per place; that is cheap only where a pass is one request on a cached
prefix (R1, Q3). The size of a piece cannot be derived before the order is measured.

**What it would change in v2.** Strengthens part 7 (the way back and the way out) with the load and the fixed loop
flow. Gives D100's "size by dependence" a second determinant. Replaces part 4's "cutting stops where a piece ... is
one straightforward write" by a measured rule, and gives "a chain ... up to a computed length" its law.

**Where it still does not hold, and whose limit.** Unreacted feed comes back unchanged; a failed attempt leaves
half-made edits (the earlier field file's own caveat) [record]. With proposals applied by a program in a copy, as
in v2, the undoing is exact: a choice, and it holds. "Selective but incomplete" assumes the worker's errors are
omissions; a model also does wrong work that passes a weak check: group 3. Whether a model can tell what it will
do right from what it should hand back is not known.

**Against the settled way of seeing.** "A retry loop with escalation" is the name. The additions: conversion per
pass as a setting; the piece's size from a measured order; the pass's end from a law; the loop's load; a fixed flow
in the loop.

### Group 8. State outside the worker: short runs composed through a kept record

**Members.** Published systems C7, C6, C5, C12, A2, A1 (the stored state); laboratory job software A9, A13, A14,
A3, A6; chemistry K7, "K7, added", K6, K16; genetics: the audit's H1 to H8 and the earlier E3; learning bank D17.

**Law and sizes in the fields.**
- A table of step-to-step probabilities built from short runs gives the long-run behaviour, "even if the short
  trajectories ... were not initiated from equilibrium"; over 2 milliseconds were covered by tens of thousands of
  runs of about 10 nanoseconds, none of which went the whole way (C7) [account]. Condition: the dynamics forget
  their past within the step once the state is known.
- The two errors: too coarse a division of states, or too short a step, "always underestimates" the slow time
  scales, and the error falls only as one over the step; fineness is needed where the slow modes change fast, at
  the barriers, which are the worst sampled; merging fine states afterwards degrades the result (C7) [account].
- A structured shared model carries everything between agents and between cycles: "the use of a structured world
  model to manage the output of a large number of agents running in parallel", which let the system "run for eight
  times as many iterations than existing systems" (A2, `ai-kosmos` lines 85 to 92) [opened]. Statements made by
  combining across agents were right 57.9 % of the time, against 85.5 % and 82.1 % for statements from one kind of
  task (A2) [account].
- Any worker may be lost at any time and the work goes on: this is what was exchanged for price, 2.5-fold, despite
  over 2,000 terminations (C5) [account]. A checkpoint inside the unit bounds the loss "to several minutes" (C6);
  with checkpoints 500 method calls were re-run against 10,000 without (A13) [account].
- The risk at a hand-over is two pictures of one state; the structural cure: "plan maintenance work to be completed
  within one shift, thereby eliminating the risk" (K7) [account]. Start-ups are a small share of running time and
  hold most incidents, "five times more often" (K6, as its digests cite) [account].

**What the kit's side would have to be** [mine].
1. v2 has the first requirement (D92): the worker holds nothing. The law says what the record must then be:
   **sufficient**. What a successor does may depend on the recorded state only, not on how that state was reached.
   And it says how a failure shows: a record that is too coarse errs in one direction. The slow things are lost.
   In a job the slow things are what holds across many places: a naming, a convention, an approach once taken. v2
   lists this as its failure mode A2 ("many small silent decisions ... the result stops being coherent") [record];
   the law gives it a cause and a place: the record must be finest at the transitions, which are the borders
   between places and the decisions later places inherit, and those are the least sampled.
2. The field's test carries: compose short and compare with long. The same work is done by short workers through
   the record and by one long worker. If faults per place fall as the worker is made longer, the record is too
   coarse. This is v2's test step 2 with a prediction attached: the direction, and a fall as one over the length.
3. The unit is sized so that no hand-over falls inside it (K7; the audit's H4).
4. Every start is a start-up. What many small workers multiply is the incident share per start. A program checks
   every precondition before a start (B6: one missing condition holds the gate); the worker does not find them out.
5. Since any worker may be lost, capacity that may be taken away or delayed can be used (C5). Whether the plan has
   such a class is Q14.
6. What a model derives from several workers' outputs is the weakest kind of statement (A2). The record's facts
   come from programs; v2 has this.

**The size it would reach** [mine]. None can be derived. C5's 2.5-fold is its field's and hangs on Q14 here.

**What it would change in v2.** Strengthens D92, D99 and section 6 with the requirement of sufficiency, the place
where detail is needed, and a test with a predicted shape.

**Where it still does not hold, and whose limit.** v2 says "no field read gives a way to move understanding from
one worker to another". This field agrees in its own terms: what is not in the state is lost, and choosing the
states "is not a solved problem" (C7) [account]. The problem's.

**Against the settled way of seeing.** "Stateless workers over shared state" is the name. The additions:
sufficiency as the law, the direction of the error, the transitions as where the record must be fine, the test.

### Group 9. What a worker is given to see (the session tree's fields)

These eight fields were read for the session tree, whose purpose is to keep every session's window in its best
range. They meet the kit at one place: what goes into a prefix and into the record. Six sub-groups, short; none
carries a derived size except (a).

**(a) A summary stands for a far group, opened by a rule (the tree code: BT-A to BT-G; with C4's "read only what
the computation needs").** One walk of the tree serves every body in a cell, because "neighboring bodies have
similar interaction lists"; such lists "must be somewhat longer for a given accuracy"; the code is "about a factor
of two faster" at fixed accuracy and "significantly more robust" on perverse distributions (Barnes's guide,
`text-treeguide.txt` lines 51 to 85) [opened]. A node is used unopened if its estimated error is below a share of
the whole answer, and the node that contains the body is always opened (a box 20 % larger); summaries are updated,
not rebuilt, where steps differ widely; the far part is refreshed on a long step; a correction with another law of
distance gets its own walk (BT-C, BT-E, BT-F, BT-G) [account].
*Kit's side* [mine]: a tree over the code with a summary at every node made by a program (what the node offers
outward); a rule that opens a node to full text when the chance that the worker needs its inside passes a set
share; one walk per area gives the prefix that all places of the area share. v2's site prefix is this without the
rule. The rule's error can be measured: a registered read of something not given is a miss. The node holding the
place is always open. Summaries of changed nodes only are remade. What touches everything (conventions) has
another law of distance and gets its own pass (v2: "a last level, in one hand").
*Size* [mine, a derivation]: the prefix is the near text plus (levels x siblings) summaries: it grows as the
logarithm of the code's size, where reading whole grows with the size. For 10,000 symbols at a fan-out of 8: five
levels, about 40 summaries. The share of misses at a given openness is not known.
*Limit*: gravity adds up, and far pulls are small and smooth by its law. Code has no such law: one far line can
matter wholly. The problem's. Distance has to be counted along the map's edges (who uses what), not along the
file tree.

**(b) A fixed store, allocated (the repertoire IR-F to IR-H; the database field DB-E, DB-F, DB-G; replay HP-E).**
The best spread of a fixed budget follows the frequency of need to the power 1/(1 + alpha), with nothing for rare
needs when the harm of a miss saturates, and kept items about one match-width apart (IR-F) [account]. A cache that
moves its split between recent and frequent by what its ghost entries see: 20.00 % hits against 9.19 % on one trace
(DB-F) [account]. "A program will not be run unless there is space in memory for its working set" (Denning,
`denning1968-working-set\text.txt` line 520) [opened]. Replay is a fixed amount: cueing "did not increase the
overall number of reactivations, suggesting a capacity-limiting mechanism" (Rasch and Born, `text.txt` line 657)
[opened].
*Kit's side* [mine]: which prefixes are kept loaded and which entries a record keeps is the spending of a fixed
budget (cache writes on the meter). Since a cold start's harm is bounded, rare areas get none: this is against v2's
"load every named area ahead" (section 5). A near-copy of a kept entry is not kept. A worker is not started unless
what it needs fits its window's good range. Review in idle time is a fixed amount moved by cues, not added to.

**(c) Tags that keep likeness, and a read-out of novelty (the fly's circuit MB-A to MB-E; DC-A to DC-F).** A random
widening followed by keeping the strongest few gives tags that keep distances in expectation (Lemma 1 of the 2017
supplement, `dasgupta-2017-supp-caltech\text.txt` line 124) [opened]; its edge is per active unit, and at equal
arithmetic dense projections retrieve better on all four data sets tested; the novelty read-out reached 0.741 and
0.560 (MB-A, MB-E) [account].
*Kit's side* [mine]: a tag per place and per earlier job, made by a program, to find like cases and to say whether
a join is of a known kind. The price: the circuit saves active units; a program's arithmetic is not scarce in the
kit, and the texts show the dense form retrieves better. So the sparse form is not needed and the function is. The
novelty figures are too weak to rest a gate on. This repository's one embeddings test gave a null for one form
(CLAUDE.md) [record]; by his ruling one null is not a verdict.

**(d) The fold (chromatin CR-A to CR-G).** What is near along the chain is near in space at every scale; a border
shifts the odds of contact two- to three-fold and is not a wall; a domain is "not a loop" but the trace of many
passing loops; a motor that scans from a fixed point lets one place meet many candidates in turn, and is needed
for answering the new, not for steady running (CR-B, CR-E) [account].
*Kit's side* [mine]: a box's border is odds, not a wall. The ratio of reads inside to reads across is a thing to
measure (v2's registered reads are the contact map), not to assume. No law carries; both reviews call the fold's
use largely open [account].

**(e) A few modules that address a large range (grid cells GC-A to GC-F).** Range grows exponentially with the
number of modules, and errors are corrected up to half the distance between valid codes, at the price of a
read-out (GC-A, GC-B, GC-E) [account].
*Kit's side* [mine]: v2's four guards on every commit are a code of four independent parts. The field's law sizes
the number of parts for a given noise; the kit's parts are written and read by programs without noise, so the
limit does not bind and nothing is carried. Its use for the session tree's own addressing is outside this file.

**(f) Replay and the two learners (HP-A to HP-M).** Replay is strongest in the first 20 to 40 minutes, and is
biased by newness, reward and expected use; a planner acts early and a habit later, by which is trusted more:
after 100 rewarded presses behaviour still answers a change of worth, after 500 hardly (HP-C, HP-D, HP-K)
[account].
*Kit's side* [mine]: what a codebase's memory turns into a rule applied by a program (a habit) and what stays
planned is set by measured confidence per kind of place. A habit is blind to a change of what is wanted; a check
that fails where memory predicted a pass is the signal that sends the kind back to planning. No selection rule in
numbers is in the texts [account].

**What group 9 would change in v2.** Strengthens part 1 (the map gains a tree of summaries and a likeness index),
part 3 (what is loaded: an opening rule, an allocation with a cut-off, admission) and section 6 (entries: no
near-copies, a discount with time). **Against the settled way of seeing:** "retrieval and summarisation" is the
name; the additions are an opening rule with a measurable error and a guard, an allocation with a cut-off, and
borders as odds.

### Group 10. Several writers on text that is not independent: what was measured on model sessions

**Members.** Agent systems B1 to B5; the tree's database field DB-C; published systems C12 and C3 (the code: how
one item is taken by one worker); laboratory job software A14.

**Law and sizes** (each on model sessions, each the paper's own count on its own benchmark).
- Writes checked against the versions read, in one shared workspace, four writers: 82.5 against 63.8 for separate
  copies merged afterwards and 66.4 for one session (B1) [account]. More writers: accepted writes fall from 81.2 %
  to 67.1 % from four to eight; cost rises about in line with the writers; elapsed time stays about constant (B1)
  [account]. The limit: "once the manager can no longer partition the repository into disjoint units, additional
  engineers create contention faster than useful parallel work"; the cure seen in one paired run: the manager
  "packs utils.py and async_utils.py into a single assignment and explicitly sequences downstream consumers against
  it" (B1, `storm\2605.20563.txt` lines 569 to 570) [opened].
- Separate copies with merging through tests: scores rise; "wall-clock runtime is not substantially reduced despite
  parallel execution" and cost is higher in every run, because "integration remains sequential and test-gated" (B2,
  `caid\2603.21489.txt` line 461) [opened].
- Two sessions with two requirements and no one above them: unaware of each other 16 % and 57 % (contradictory and
  complementary tasks) against 62 % and 86 % for one session holding both (B5) [account]. Talking does not close
  it: "about 1/3 of messages are never read, and only 21-23% are read before the recipient's first edit"; where an
  owner of the contested code is named, conflicts "fall from 67% to 18% of runs" and such runs pass 61 % against
  29 % (B5, `parallact\2611.00314.txt` line 334) [opened]; "61% of runs with a concrete agreement still produce a
  merge conflict" (line 2790) [opened].
- A short description of the neighbour's finished change removes 98 % of the failures that appear only when two
  patches meet (B4, line 161) [opened]; on changes taken from a real project 82 % (B4) [account].
- Declaring every intended change before writing, admitted by a program: with all planned scope committed, 6 of 6
  pairs passed and 6 of 6 were made serial (B3; six pairs, "not a publication-grade effect estimate") [account].

**What it says for the kit's side** [mine].
1. Every remedy that was measured to work acts before the write: coupled text packed into one assignment, the
   neighbour's side fixed, an owner named. None acts after: not the merge, not the message, not the agreement.
2. Talk between running workers does not carry. For sessions "no communication" (group 1) is not only the law of
   scaling; it is what the measurements leave standing.
3. So an owner exists for every piece of text before any worker starts: group 1's spanning piece. Version checks
   and admission are the guard that shows the cut was wrong (something read has changed), not the way of working.

**What it would change in v2.** Supports "never two writers on one text" and D98. Marks part 8's merger session as
the weak path: a model that resolves the merge passed 16 % on the contradictory tasks (B5) [account].

**Where it does not hold.** Preprints; benchmarks built to need coordination, "diagnostic rather than a prevalence
estimate" (B5) [account]; two to eight writers; no repeated runs in B1.

---

## 4. Field by field, in the brief's order

Each entry: the mechanism with its law and sizes in its own field and the place (short: the account has the
detail); what it depends on where the group does not already say; its group in section 3, where the kit's side,
the size, the change to v2 and the limits are worked out; and what is particular to this mechanism beyond its
group. An arrow reads "is weighed in".

### 4.1 Genetics and the cell (`FIELD-GENETICS.md`; the earlier `arch/LANE-E.md` for E1 to E16)

- **B1. Start places prepared in excess, a minority used, the rest a reserve.** 100,000 prepared, 20 to 30 % used,
  about 10 % of units active at a time; starts grow denser as forks slow, cluster by cluster, within half an hour;
  where there is no reserve the work breaks (`courtot2018-dormant-origins` lines 15 to 35, 237 to 301) [opened].
  -> group 2 (the whole of it); group 1 (no planner divides: forks stop where they meet); group 5 (no controller:
  price zero in the kit). Not read by anyone: lines 300 to 601 of the review (the active mechanism).
- **B2. The germinal centre: mutate in one zone, select in the other, the winners divide more.** 50 to 200
  founders; 1 to 6 divisions a cycle; separate islands; a low threshold on purpose; the last test's record
  destroyed before the next [account]; help sets the number of divisions in the next round (lines 137 to 145)
  [opened]. -> group 4 (rounds on islands, kept losers); group 3 (the destroyed record). Particular [mine]: the
  reward is graded, not pass or fail: a variant that passes more of the checks gets more near variants in the next
  round. In the field, why one clone bursts and its twin does not is unknown [account].
- **B3. The repertoire, the second response, the target held.** 10^7 clones; two independent signals before a cell
  starts; the target held on a surface and not used up; a first response peaks in 5 to 10 days, a second in 1 to 3
  [account]. -> group 4; group 3 (two signals). In the field memory fails where the event is over before the
  stored cells can expand [account].
- **B4. Many copies read at random.** With any k of n pieces enough, all are recovered in an expected
  H(n) - H(n - k) reads, and "no coding scheme can achieve a lower expectation"
  (`arxiv-2501.12274-dna-storage-random-access` lines 62 to 66) [opened]; the code best for recovering all is not
  the best for recovering one named item; at mean coverage c a share e^(-c) is left uncovered [account; the last is
  the reader's own, from the Poisson law]. -> group 4; group 9 (b). Particular [mine]: this is the law of working
  with no hand-out at all. Workers that pick work at random leave e^(-c) undone at c picks per item: 5 % at three
  picks. A list handed out by a program (C3's collections) leaves none. So the kit hands out by list; the law
  says what the alternative costs.
- **B5, B11. Proofreading as a driven cycle.** One use of the difference, then two; a basin: driven too hard, the
  error returns to the single-look value; the lowest error goes with small, finite work (lines 207 to 210 and 242
  to 281 of B11's text [opened]; the rest [account]). -> group 3. Particular: the two differ "through unbinding
  rather than binding" [account]: the right item simply stays longer. For a look in the kit [mine]: a product is
  not passed by a harder entry test but by surviving a set of independent occasions to be thrown out.
- **B6. Checkpoints.** A phase starts only when every condition holds, and one missing condition holds the gate;
  the switch is armed in advance and held by a brake; the hold on damage is always ready; the check in the middle
  of division is local to each unit; copying happens once and only once [account]. -> group 3 (gates; point 8);
  group 2 (armed starts); group 8 (preconditions before a start). The gates stand before the step that cannot be
  undone, where "any preexisting errors ... become permanent" [account]: the same placing as v2's three gates. A
  checkpoint sees only damage it can detect [account].
- **B7. Response curves and circuits that return to their base.** -> group 5 (point 8). An adapted loop reports a
  change and no longer the level [account].
- **B8. Help with folding.** Holders and folders; a cage with its own clock that serves about 10 % of new chains;
  binding neither too tight nor too loose; release built in as the client finishes [account]. -> group 7 (the held
  place; unfold and let go); group 3. Particular [mine]: tiers sized by what the cheaper tier leaves: the share
  that needs the specialist is a measured share (the cell's is about a tenth), and the specialist loses its hold
  when the check passes.
- **B9. The response to overload.** The trigger is the damaged product whatever caused it; new production halts
  first; the sensor is held down by the helpers it raises; helpers are there before the stress (one family is 1
  to 2 % of the cell's protein); recovery is a step of its own; it buys time only [account]. -> group 5 (points 7
  and 8); group 2.
- **B10. What makes selection select.** Five mechanisms compared in a model; a limit on tries and a scarce second
  judge are the strong and robust ones (lines 431 to 458, 567 to 589) [opened]; competition for the target itself
  presses too late [account]. -> group 3 (points 4 and the judge); group 4; section 5.
- **The earlier E1 to E16** [record]. I read E3, E4 and E12 to E15 whole and the others by their headings; the
  audits call their parts in the field's terms sound. E1 -> group 2 (B1 gives its sizes). E2 (a start and a join
  for every fragment, paid locally) -> group 1 (margins). E3 (a worker kept on the track: about 1,000 units a
  second, over 150,000 without falling off) -> groups 7 and 8. The field file drew from it "its clamp is its
  context" and the audit reversed that. At strength [mine]: the hold belongs to the work; in the kit the
  counterpart of the clamp is the cached prefix of the site, and a worker stays on a stretch as long as its next
  request starts from that prefix; how long is group 7, point 3. E4 -> group 3. E5 -> B6. E6, E7 (repair behind
  the line; one generic destroyer) -> groups 3 and 7 (discard). E8 (accuracy where it is inherited) -> group 3,
  point 1. E9, E14 -> group 5. E10, E11 -> groups 4 and 3. E12 (pieces made with overlap carry their join; a
  repeat longer than a piece makes the join ambiguous whatever the method; the honest assembler leaves it open)
  -> group 1 (margins); the look-alike place is v2's failure mode A12. E13 (labels with distance) -> group 4,
  point 6, and group 10. E15 (the next round started before this one ends; coupled stages only at matched rates;
  "a stage pushed faster than the next can absorb makes errors") -> section 5. E16 -> B8, B9.

### 4.2 Chemistry and chemical engineering (`FIELD-CHEMISTRY.md`; the earlier `arch/LANE-F.md` for F1 to F16)

- **K1 and "K1, added". The pinch; the order of design by layers.** -> group 6 (the whole of it).
- **K2 and "K2, added". Many small reactors side by side; the blocked one found with two sensors.** Equal flow is
  put into the distributor's shape (lines 282 to 291) [opened]; five reactors within 2 % of each other, within
  5 % when running; the blocked one is named from the direction of the pressure change at two points [account].
  -> group 1; group 5. Particular [mine]: a faulty worker among many alike can be named from a few shared measures
  chosen so that each worker's fault moves them in its own direction, in place of a monitor on every worker. In the
  field: one blockage at a time, five reactors.
- **K3, K14. The reactor course.** -> group 7 (the whole of it). Particular: tanks in series approach the tube
  fast: conversion 0.75, 0.93, 0.948, 0.95 for 1, 10, 100 and infinitely many [account]; so, by the same law
  [mine], cutting one pass into about ten smaller ones reaches 98 % of what any finer cut can. Productivity peaks
  close to the point beyond which no steady state exists, and "we would not want to run too close" [account]:
  group 5's back-off. A delay "can dramatically destabilize feedback loops" [account].
- **K4. Debottlenecking a batch plant.** The unit in use all the time is the limit; it differs by product;
  improvements go in order of ease: remove slack, upgrade and re-plan, change policy, new equipment; each sized to
  equalise and no more [account]. -> group 5. Particular [mine]: the first class is waits written into the control
  logic itself. Before any new part, the waits the harness imposes are removed (v2's own list has them: a message
  that waits for a turn to end, B4; a command moved to the background, B7).
- **K5, K13, "K5, added". Layers of protection.** -> group 3 (points 2, 3, 6). Particular: margins are sized from
  response time, spacing = filling rate x time to respond [account]; for the token window [mine] the back-off is
  the spend rate times the time it takes to stop the workers (group 5, point 4). Whether a layer is still alive is
  counted by what it depends on being done, reported by exception [account].
- **K6. Start-up and shut-down.** -> group 8, point 4. The cases: leftovers of an aborted attempt; "standby" that
  was not isolated; belief held against the instrument; a checklist signed at each step [account].
- **K7 and "K7, added". Hand-over; a transfer between two parties.** -> group 8, point 3. Particular: "the
  receiving site must have ultimate control" of the flow [account]: in the kit [mine] the landing side, not the
  worker, holds the stop on what lands (v2 has it: workers propose). A first check 15 to 20 minutes into a
  transfer that the movement is the expected one [account]: an early look at a round's first results before the
  width is spent.
- **K8. A catalyst that loses activity.** -> group 7, point 6.
- **K9. Steps run without isolating what is between them.** -> group 6, point 4.
- **K10. Systematic process design.** Not recovered: the book was not found, the deck gives its outline only
  [account]. -> group 6. Nothing is carried from the outline alone.
- **K11, K12, K15. The control of a complete plant; switching when a limit becomes active; feedback, feed-forward
  and cascade.** -> group 5 (the whole of it). Particular to K15: feed-forward "cannot compensate for any
  disturbances that occur within the system" and needs an exact model; a cascade "is not to be confused with a
  fail-safe system" [account].
- **K16. Batch control by the standard.** The recipe knows the process and the equipment knows itself; a master
  recipe is tested and released; each batch runs once from its own instance; parameters are fixed at three levels
  [account]. -> group 2 (released before use); group 8. A vendor's paper with no sizes.
- **The earlier F1 to F16** [record]. I read F3, F7, F8 and F11 to F13 whole and the others by their headings. F1,
  F2, F4 (plan backwards as a tree; cut where the join will remake it; the risky step early) -> group 6 and, in
  their engineered form (B1 to B3 of the published systems), group 4. F3 (convergent synthesis: eight parts at
  80 % a step give 21 % in a line and 51 % in three levels of pairs) -> section 5. F5, F6 -> group 6, point 4.
  F7 (on a support every step is driven to completion by excess and cleaned by one generic wash; 0.95 to the
  power 100 is about 0.006) -> group 3, point 1, and group 4; particular [mine]: where nothing can be checked
  between the steps of a chain, the accuracy has to be bought inside each step by excess. F8 (split and pool: k^n
  products for n x k operations; identity by a tag) -> group 4, point 6. F9, F15 -> group 5. F10 -> group 6. F11,
  F12 -> group 7. F13, F14 -> group 5. F16 (separations in order: easy and plentiful first, hard last on the least
  material) -> group 3, point 2 (the order of looks).

### 4.3 The published, engineered systems (`FIELD-PUBLISHED-SYSTEMS.md`)

*AI research systems for biology and chemistry.*
- **A1. A hypothesis system with a tournament.** Generate, review in tiers of rising cost, rank by pairwise
  comparison, evolve; the low-ranked get the cheap comparison because the tournament "is computationally
  intensive" [account]; evolution adds and never overwrites, and a recurring fault is written into every later
  review (lines 987 to 1004) [opened]. -> groups 4 and 3. Its measure of quality is its own judge [account].
- **A2. Cycles of parallel agents sharing a world model.** Up to ten tasks a cycle, up to 20 cycles, about 200
  agent runs a run (lines 85 to 92 [opened]; the counts [account]). -> group 8.
- **A3. A fixed workflow ranked by a judged tournament.** The judge repeats its own choice 88 % of the time, people
  61 %; the agent "almost always called tools in the same order" and was replaced by a fixed notebook [account].
  -> group 3. Particular [mine]: where a model's steps come out the same every time they are a program.
- **A4. One agent choosing batches over rounds.** "Most performance benefits are observed in the early stages"
  [account]. -> group 4.

*Programs that plan a synthesis by search.*
- **B1, B2, B3.** A proposer that ranks, a filter, a cheap look ahead; an AND-OR tree in which a solved sub-problem
  serves every plan; the set of things that count as done fixed before the search; the budget counted in the
  costly call (500 calls; 5,000 nodes); several proposers of unlike kinds; after the search, too many answers to
  rank by hand [account]. -> groups 4 and 6.

*Systems that do genome analysis and molecular computing at large width.*
- **C1. Balanced regions.** -> group 1 (the whole of it) (lines 48 to 50, 66 to 72) [opened].
- **C2. Map, sort, reduce.** -> group 1 (piece size; pieces far more than workers) (lines 70, 100) [opened].
  Particular: many small single instances beat one large multithreaded one, 2.5-fold on one machine [account];
  for the kit [mine]: many one-request workers against one session doing several things in one window.
- **C3 with its additions. A billion independent tasks.** -> groups 1 and 4 (lines 36, 59) [opened]. Particular:
  the time law T = P N / C with P a fixed set-up per item plus thoroughness times its unit time [account]: the
  set-up term is what a prefix read is in the kit. In the code: a rename is the only exclusion; arrivals are
  spread by a random 3 to 10 seconds; a holder silent for 300 seconds is taken as dead; every item is marked in
  work, done or failed with its reason [account].
- **C4 with its addition. The stages rebuilt on a cluster engine.** The stages "cannot be performed in parallel,
  but the operations inside each stage are data parallel"; chaining them in memory removed "three long writes ...
  and ... three long reads" (`adam-2013` lines 199 to 205) [opened]; the file's shared header was spread over every
  record, at "negligible cost" on disk (lines 329 to 338) [opened]; four years on that choice was reversed, since
  200 GB on disk became over 5 TB in memory [account]. -> groups 1, 6 and 9. Particular [mine]: the reversal is the
  warning for "state on every place". A shared fact copied into every record is free where repeats are stored once
  and ruinous where every copy is paid. In the kit: shared facts belong once in the shared prefix, not in every
  place's text. Also: rules of order that tools rely on and nobody writes down caused errors found only by
  rebuilding [account]; the cut removes the context that carried such rules, so they have to be written.
- **C5 with its code. A workflow engine on machines that can be taken away.** -> group 8. In the code: two tries by
  default; a wait of 2 seconds times 3 per retry; memory doubled after that kind of failure; a worker runs its
  successor itself only if there is exactly one and it needs no more [account].
- **C6 with its code. Volunteer computing.** -> group 4 (the law of waiting, lines 230 to 327 [opened]); group 8.
  Particular: "scaling to more clients is now limited by the backend" that takes in and works up the results
  [account]; in the kit [mine] the back end is the check and the landing. The client calls a unit stalled after
  ten times its reporting interval, between 10 minutes and an hour; a unit past its deadline is deleted [account].
- **C7. Many short runs combined into one model.** -> group 8 (the whole of it).
- **C8. A framework that fixes the access patterns.** A small set of traversals made once by the core team; the
  analysis supplies only a map and a reduce [account]. -> group 1. Particular [mine]: few fixed ways of reaching
  the code (by place; by a join with all its users), made once by programs; the worker supplies only the change.
- **C9, C10.** What stays central grows with the samples; adding machines was costlier than a larger machine at
  that size; width paid for some methods and not for others, several ran fastest on 4 of 8, and the authors' rule
  is to "benchmark ... with a reduced dataset ... before scaling up" [account]. -> group 1 (its limits).
- **C11. Cutting the slow pieces finer and running them first.** The slowest 5 % of pieces take 16.9 % of the
  time; a cheap count flags about 15 % of pieces and catches 96 to 100 % of the slow ones; a wrong flag costs
  little [account]. -> groups 1 and 2. Particular [mine]: slow places are predicted by a count from the map, cut
  finer, and started first.
- **C12 with its code. A workflow system for millions of medium jobs.** One store, workers that pull, an atomic
  take, a heartbeat, jobs that change the graph while it runs (lines 685 to 695 [opened]; the rest [account]).
  -> groups 5, 8, 10; its "detour" is against closure during a round (section 5).

### 4.4 The session tree's fields (`FIELD-TREE-*.md`)

All are weighed in group 9 unless said. None was opened at its source beyond the four places named in group 9.
- **Database engines** (DB-A to DB-G). DB-A, DB-B (choosing a plan under estimated cost; the error grows with
  every level) -> group 6, point 5. DB-C (several versions in place of waiting; write skew) -> group 10. DB-D
  (changes held in inner nodes and moved down in batches: inserts 16 times cheaper for at most twice the reads)
  -> group 9 (a) [mine]: updates to summaries are held and applied when a reader passes, not at every change.
  DB-E (frequency told from recency; references within about 5 seconds count as one; history kept about 200
  seconds for what has left) -> 9 (b). DB-F -> 9 (b). DB-G (the working set; admission; thrashing) -> 9 (b) and
  group 5. Part 2 of the account (the round-2 set's sizes) is owed and not written [account].
- **Grid cells** (GC-A to GC-F) -> 9 (e).
- **Hippocampus and cortex** (HP-A to HP-M) -> 9 (f), 9 (b).
- **Dentate gyrus and CA3** (DC-A to DC-F) -> 9 (c). Particular: separation compounds over stages (90 % overlap to
  50 %, 8 %, 0.45 %) and completion does not; the separating stage is used when storing, not when recalling
  [account]. In the kit [mine]: a record is written under a key a program makes distinct, and found from a partial
  cue by another path.
- **The fly's mushroom body** (MB-A to MB-E) -> 9 (c).
- **Chromatin** (CR-A to CR-G) -> 9 (d). One mechanism has two regimes, switched by one setting [account].
- **The immune repertoire** (IR-A to IR-H) -> 9 (b); IR-C -> group 3; IR-B, IR-D, IR-E, IR-H -> group 4.
- **The Barnes-Hut tree code** (BT-A to BT-G) -> 9 (a). The account is partial [account].
- **Blood-vessel branching.** No account was written in this round. Nothing is carried.

### 4.5 The kit's other fields

**The structure of code and of work** (`FIELD-KIT-codestruct.md`). The account holds no entry, and I did not read
the earlier `LANE-C.md`. Nothing is carried. This is the field that would say how the map's edges are made and
how sure "stays inside its body or escapes" is. Group 1 (the cut by rule, the collecting of spanning items) and
group 9 (a) (distance along the map's edges) lean on it. A named gap.

**The job-running software of laboratories, with scheduling** (`FIELD-KIT-labsched.md`). All [account] unless said.
- **A15. Reuse of a finished job keyed on its exact command and inputs.** -> group 6, point 6. It cannot tell that
  an earlier output was changed afterwards.
- **A1. TaskVine.** Workers keep data between tasks, named from content, and work goes to the worker that already
  holds the inputs -> groups 2 and 6. State set up once in a library that stays ("paid once and shared many times"
  [opened]) -> group 2. Packing by declared or learned needs; a manager "hungry" below the larger of 10 and twice
  the workers; statistical outliers cut off and retried -> group 5; the cut-off is a lap rule (group 2). The
  factory: as many workers as tasks ready, between 5 and 100, looked at once a minute -> group 5.
- **A2. Work Queue.** The manager's own load and capacity as measured quantities -> group 5, point 9.
- **A9. AiiDA.** State saved at every step; a parent waits by events, not polling; a lost worker's task is queued
  again after two missed heartbeats; retries with doubling waits, then a pause for a person, "never a cascade";
  one connection shared by many jobs -> groups 8, 7, 5. Particular [mine]: polling "lead[s] to unnecessary loads";
  a waiting session re-reads its window at each wake (board, r57-0414): waiting is by event.
- **A5. RADICAL-Pilot.** A placeholder holds the resources and tasks are bound late -> group 2. Each component is
  measured alone under load and then together; the one with the lowest upper bound sets the rate -> group 5,
  point 9. The one scheduler stops keeping a large pilot full; for equal tasks a partition made at the first task
  gives hand-out in constant time -> group 1 (equal pieces make the hand-out trivial).
- **A6. Middleware as building blocks.** Named entities, each with its states, events and errors -> group 8.
- **A13. Ray.** Stateless tasks and stateful actors with their stated trade; all control state in one store, every
  other part stateless; local scheduling first; lost results rebuilt by replay -> groups 8, 5, 1. Particular: a
  task placed without regard to where its data is pays one to two orders in delay at 10 to 100 MB; in the kit
  [mine] a place sent to a worker without the prefix pays the read.
- **A14. Dask futures and actors.** Work exists only while someone holds its future; a task that waits on tasks
  must leave the pool or the system locks; an actor is "high-performing, but not resilient" -> groups 8, 10.
- **A7, A4. Parsl.** Pure functions joined by futures; three executors, each for a range of task length and
  machine size; pools that grow and shrink in blocks (use up 23.6 % for a 9.9 % longer run) -> groups 1, 2, 5.
  Particular [mine]: the kind of worker is matched to the length of the piece: one-request workers for short
  places, a held session for a chain only.
- **A8. Flux.** Schedulers nested inside schedulers; at 100 jobs a second "the scheduler is no longer on the
  critical path" (`flux\text.txt` line 145) [opened] -> group 5, point 1. Particular: each instance sets its own
  policy; a queue looked at one job deep is "inappropriate for a center-wide scheduler" and faster for one owner's
  jobs. The kit schedules one owner's job [mine]: fairness between its own places may be given up.
- **A3. HyperQueue.** Volatile workers; a task is not started on a worker whose remaining life is shorter than the
  task asks; a crash limit of 5; workers asked for by backlog -> groups 8, 5. Particular [mine]: a place is not
  started in a slice of the token window too short for it.

**AI agent systems as built** (`FIELD-KIT-agents.md`): B1 (STORM), B2 (CAID), B3 (Claim Plane), B4 ("passes alone,
fails together"), B5 (ParallACT) -> group 10 (the whole of it); B4 also group 3.

**The designers' learning bank** (`FIELD-KIT-learning.md`). All [account] unless said.
- **D1, D2. Networks of queues with feedback.** -> group 7, point 4. A route that depends on how often an item
  has passed (a fixed number of tries) is outside the model.
- **D4. Line optimisation.** Search with a limited number of evaluations, coarse early and exact later; a hard
  limit exchanged for an easy one; room goes where the level varies most -> groups 6, 5.
- **D5. The hedging point.** Produce at full rate below a surplus Z and at the rate of demand at Z -> group 5; in
  the kit [mine] Z is a stock of ready places and prepared starts held ahead of free slots.
- **D6. A rate target turned into a price.** -> method part 5; group 5.
- **D10. Sensitivity of an optimum.** -> method part 5 [opened].
- **D9. Fixation.** -> method part 7 [opened].
- **D7. Biases in cause, in probabilities, in hindsight.** -> method part 4. Particular [mine]: knowing the outcome
  about doubles the judged chance of it; a look that knows the check has passed is not an independent look
  (group 3, point 3).
- **D8. Variety and the core of design.** "Design spaces are rugged ... Better solutions are likely to be found in
  territory distant from the starting point"; variety set against scale has an optimum (near five variants in the
  book's illustration) -> the method; group 4.
- **D15 (a), (b). Limits of feedback; robust performance.** -> method part 3; group 5. Particular to (b): whether
  two models are close is judged with the loop closed, not open. In the kit [mine]: a change is judged on whole
  jobs, not on a part's own figures; v2's order of tests agrees.
- **D17. Small pages.** The design spiral -> the method. Pipes and filters ("the filter, pipe, or shared resource
  with the lowest capacity limits that rate"; every filter idempotent) -> groups 1, 8. Bulkheads (partition so
  that one failure cannot use up the rest) -> group 5. The three-stage recommender -> group 4. The USE method
  (for every resource: use, queue, errors) -> group 5, point 9.

---

## 5. Mechanisms that compete for one place

Each: the place; the two (or three) mechanisms with where each holds; what would decide. Nothing is decided here.

| # | the place | one mechanism | the other | what would decide between them |
|---|---|---|---|---|
| 1 | which passing attempt is kept | the first to pass (v2 part 7; the field's own name for it is dominance: the earliest wins and starves the rest, IR-D) | the best of those present at a deadline, chosen by a scarce second judge (B10) or a tournament (A1) | whether passing attempts differ in faults found later: faults per landed place for first-passing against judged-best; and what the deadline's wait costs |
| 2 | how much is prepared ahead | every place and area, three to five times over (B1; v2 D93) | a share by the square root of the need, nothing for the rare (IR-F; group 9 b) | what an unused preparation costs. Nothing: excess. A share of a fixed budget: the cut-off. In the kit the first holds for what a program prepares and the second for prefixes a model reads; Q3 and Q4 size the second |
| 3 | work found while working | added at once by the dispatcher (v2 section 6; C12's detours; A13, A7: graphs that grow) | held for the next round, the set of places closed while a round runs (B1) | the share of places found during a round (v2's test step 3) times one round's delay, against what "once and only once" costs to guard without closure (leases and generations, which v2 already has) |
| 4 | a place that fails its check | back to its worker for a computed number of passes (v2 rule 9; the recycle loop, F11) | one or two tries, then discard and make again (B10; K8) | whether faults found later rise with the number of tries a place took (Q8 counted by tries); and the cost of a remake against a mend, which falls with the size of the place |
| 5 | starting on what is not yet checked | the next round started before this one ends (E15; v2 D95) | do not outrun the first look (B11; E15's own "pushed faster ... makes errors") | the check's time against the next write's time for that kind of place: an early start only where the look returns before the next write builds on it; v2's measured discard share is the switch |
| 6 | how passed places are joined | in batches, a failed batch split (v2 part 8; pooled testing) | a tree of pairwise joins, each level at once (F3) | a third: in any order, for pieces that do not meet (group 1). Decided by the share of faults that belong to two places and by free check slots: near zero outside coupled sets, order-free; inside a coupled set, pairs name the pair at fault; batches where a check is dear and such faults rare |
| 7 | what one request carries | one place (v2 rule 7; selection and discard per place) | a collection of independent places of one area (C3; group 1, point 4) | how a prefix read weighs against a place's output (Q3), and whether the places of one request fail together |
| 8 | the first move under overload | more capacity at the loaded stage (v2 part 9) | stop starting (B9) | whether capacity is free at that moment: on a machine at its limit only stopping acts at once; where slots stand idle, capacity |
| 9 | the dispatcher's sizes | recomputed from rates measured on the job (v2 section 6) | a few variables held at constant set points (K11) | the loss of the constant set point against the recomputed best, measured; the field's rule is to prefer constants where that loss is acceptable |
| 10 | a look by a model | never a gate (v2 part 10) | a layer, if it is made independent and proof-tested (K13) | its measured miss share on planted faults of a kind no program covers |
| 11 | who draws the borders | a planner names all boxes and borders (v2 D94) | a program cuts by rule and gathers what spans into one piece (C1) | the share of a job's changes that span borders, and whether a program can find them; the field that would say (the structure of code) has no account in this round |

---

## 6. Platform facts and measurements, in the order their price suggests

None was tried. Each needs the owner's word before it is tried. The order follows method part 5: first what the
most derived sizes hang on.

**Platform facts.**
1. **How each kind of token weighs on the plan's meter** (Q3): fresh input, written to the cache, read from the
   cache, output; per model. How: four small runs, each made of one kind as nearly as can be, with the meter read
   before and after and nothing else running. Sizes groups 1, 2, 4, 6 and 7. This is the first to try.
2. **Whether a request reads a prefix another request wrote, and when the entry lapses** (Q5, Q4). How: v2's test
   step 1. The switch of v2 hangs on it, and so does every "one request" in this file.
3. **Whether work can be sent as single requests with no session around them, at what rate, and whether a slower,
   cheaper class exists on the plan** (Q14). How: read the product's pages first, then try a few. Sizes R3's width
   and group 8, point 5.
4. **How many one-request workers the platform starts at once from an outside process** (Q1). How: start n and
   count refusals. By R3 it is unlikely to bind before the meter.
5. **The shortest time for one correct place** (Q13). How: timed single requests on real places. Sizes group 2's
   lap, group 4's point 8 and group 6's least time.
6. **How late the meter's reading is and whether a program can read it.** Sizes group 5's back-off.

**Measurements on real places** (they are v2's test steps 1 to 3 with more counted).
7. Requests and tokens per landed place, by kind of token, for a worker of many requests and for a worker of one
   (Q6, Q7): R1, group 4's point 1.
8. The pass share of first attempts per kind of place and per model, and faults found later by the number of tries
   (Q8): groups 3, 4 and 6 (b).
9. How alike attempts fail: M attempts at one place, the joint table (Q9): groups 3 and 4.
10. What each check misses, by planted faults of each kind (Q10): group 3.
11. Faults per decision against the number of decisions asked in one request (the order): group 7, point 2.
12. The spread of times per kind of place: group 2's reserve.
13. Short workers through the record against one long worker, at several lengths: group 8, point 2.
14. Reads inside a border against reads across it; reads of what was not given: groups 9 (a), 9 (d) and 1.
15. The share of a job's elapsed time in steps every piece passes one at a time (s), and the share of its changes
    that span borders: group 1; section 5, row 11.

---

## 7. The shipped architecture, part by part

What each group would do to each part of v2 if the next stage takes it up. "Stays" means no group speaks against
it. This is a reading aid for stage 4, not a design.

| v2 | stays | strengthened by | changed or replaced by | made unnecessary by |
|---|---|---|---|---|
| 1 Map and memory | the map from syntax, over-reporting | group 9 (a): a tree of summaries with an opening rule; 9 (c): a likeness index; group 6, point 6: keys from content | group 4, point 9: memory that grows less the more is held and is discounted | |
| 2 Gate and lanes | lane 1 for small jobs and jobs of judgment (group 1's and group 4's limits) | | lane 3 becomes the treatment of any place with a small pass share (group 4) | |
| 3 Loader | a start from a prepared read | group 2: the split into program-made and model-read; group 6: a tree of prefixes ordered by sharing | "load every named area": by an allocation with a cut-off for model-read prefixes (group 9 b; section 5, row 2) | the keep-alive clock for areas below the cut-off |
| 4 Planners by levels | a planner for the spanning piece when it is large | | as the default path: by a program's cut with one spanning piece (group 1; section 5, row 11); "one straightforward write": by a measured order (group 7) | planning of pieces the rule can cut |
| 5 Ledger and dispatcher | one program; claims, leases, generations | group 5: back-off, held variables, the give-up list; group 8: the record must be sufficient, finest at the borders | hand-out per collection (group 1); closure during a round (section 5, row 3) | nesting of dispatchers (group 5, point 1) |
| 6 Workers | proposals, never writes; a chain in one hand | group 8: preconditions checked before every start | the unit: one request on a shared prefix where the place allows (R1; groups 1, 4, 6); its length by group 7, point 3 | |
| 7 Sorter and selector | programs check, cheapest first | group 3: the accuracy needed from the job's size, a count of looks, proof tests; group 7: the loop's load | "a failure goes back for the computed passes": few tries and discard (section 5, row 4); "the first that passes": section 5, row 1; losers kept as spares (group 4, point 6) | |
| 8 Landing line | checks sized to reach; classification of landed changes | group 10: every measured remedy acts before the write | batches: order-free for pieces that do not meet (group 1; section 5, row 6) | the merger session, as far as the spanning piece gives every text an owner |
| 9 Whole-check runners | beside the work; a baseline ahead | group 7: slots sized for 1/(1 - f) | the order under overload (section 5, row 8) | |
| 10 Lenses | a clean window | group 3, point 3: what makes a look independent | "never a gate": section 5, row 10 | |
| 11 Hand-back gate | all of it | group 6, point 2: the run reported against the job's computed target | | |
| Rule 11 (idle slots), rule 12 (excess) | "a check that runs is its selector"; "made different on purpose"; "never two writers on one text" | | the lap rule (group 2); excess as the routine where a variant is one request, its number from the pass share, spread by the allocation law (group 4) | the ordering of idle slots |
| Section 10 (expectations) | no gain figure before a real run | | "none can be derived": true of the gain; a floor per job can be computed (group 6) | |
| Section 12 (the platform) | every line | | adds Q3 and Q14 as the first to try | |

---

## 8. What was not read, and the limits of this file

- **Most statements about the tree's fields and the kit's fields are [account].** I opened the source at about
  forty places; they are the ones marked [opened]. The accounts were written by readers of two models over two
  days; the round's own index check found rows not settled (`KIT-REDO-STATE.md`, log of 17:41 UTC). A choice of
  stage 4 that leans on an [account] statement needs the place opened first (CLAUDE.md rule 9).
- **Not read at all:** the about 150 texts on disk that no reader of the round read (their index lines are in
  `SOURCES-INDEX*.md`, which I did not open); the earlier field files of lanes A, B and C and of the session tree
  (`context-tree-2/FIELD-*.md`); the two decision records; section 2.1 of the notes (the pipeline rules P1 to P70);
  the library's records behind the board's table.
- **Two fields have no account:** the structure of code and of work, and blood-vessel branching. The first is the
  one groups 1 and 9 (a) lean on most. A design that takes up the cut by rule needs it read.
- **The illustrations are illustrations.** Every figure introduced with "for illustration" uses numbers chosen to
  show a law's shape. None is an estimate of the kit.
- **R3 rests on two intervals of one evening** in which other work shared the meter, and on token counts made by
  another session. It gives a bound and a direction, not a size.
- **The groups are mine.** Another head would cut them differently; method part 6 says why they were made, not
  that these ten are the right ten.
- **One head, and of the same model as the sessions that wrote the diagnosis, the brief and both designs.** No one
  outside that model has checked any of this. The real runs are the check.
- No laboratory procedure was read for or written. The platform's safety check stopped nothing in this session.

---

## 9. Added 8 December on the owner's word: the structure of code, to be read by the design stage itself

His words, after being told this field has no account and that the cut by rule leans on it: "this means reading
through structure of code is essential?" and then: "Then work out some way for like to make up for that, for the
like that round that needs it, reads the structure of code thing and actually makes a proper correct architecture,
man." They outrank this section.

**Why the design stage reads it and not another reader.** By CLAUDE.md rule 9 the session that designs reads what
its choices lean on, in full, itself; a second reader would add a hand-over and the designer would still have to
open the texts. This session could not: its window was at its line when he asked.

**What is on disk** (nothing of it was read by any session of this round; I read none of it).
- The earlier round's field file, `research-tree/build/units/kit-speed/arch/LANE-C.md` (57,530 bytes): section A,
  the principles in the field's terms (from line 42); section 0 lists the texts under
  `research-runs\kit-arch-2026-12-01\C\` that it says the designer must read itself. Its audit,
  `arch/audit/AUDIT-C.md` (43,272 bytes): section 3, "What the field teaches that would change the design if it
  were used properly" (from line 116).
- Fetched in this round in place of three lectures lane C could not get, under
  `research-runs\kit-redo-2026-12-07\kit\C-codestruct\`: `C8-tip-slicing-survey\tip94.txt` (Tip, a survey of
  program slicing, 193,979 bytes); `C9-reps-graph-reachability\` (Reps, program analysis via graph reachability:
  `program-analysis-graph-umich.txt`, 80,886 bytes, and the longer report `reps-tr1386-iisc.txt`, 153,192 bytes);
  `C10-dependence-analysis-cmu15411\20-dep.txt` (a course deck on data dependence, 27,826 bytes).
- What was lost for this field and what is still owed: `LOST-INVENTORY-KIT.md` section C (rows C1 to C12).

**What the reading has to settle before a design takes up group 1's cut by rule** [mine; questions, not answers].
1. Can a program, from the code alone, find every change that spans a border: for a place and a kind of change,
   the other places that must agree? How complete is it, and which links stay invisible (links made at run time,
   names built from strings, configuration)? An over-report is safe and a miss is not.
2. How large is the over-report? If what a program must count as "may be affected" is commonly a large share of
   the code, the one spanning piece swallows the job and the margins grow to the whole: the cut by rule then gives
   little. This decides section 5, row 11.
3. How sure is "stays inside its body or escapes" (v2's D98) on typed code and on dynamic code? v2 lists it as an
   assumption that is not shown.
4. Along which edges is distance counted for group 9 (a)'s opening rule (who calls, who reads what another writes,
   what changed together), and what does the reachability over them cost?
5. Which units cannot be cut at all (parts that depend on each other in a ring)? They are one piece by nature.

What no reading gives: how often changes span borders on real jobs. That is measurement 15 of section 6.
