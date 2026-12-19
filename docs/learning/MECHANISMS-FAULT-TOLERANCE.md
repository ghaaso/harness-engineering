# What the mechanisms of fault tolerance can and cannot do: parts that fail, tries, recovery, what is handed up

Compiled 2026-12-11 by session f3236a74 (field session F3 of the kit's bottleneck round), from teaching material it
read itself. The lens is the owner's (CLAUDE.md rule 9): what a mechanism can and cannot do, the law it obeys with
its conditions, and the counterexample, with the place in the source. No leaderboard figures; a published gain is
never a reason here. This file holds no choice about the kit; the hypothesis
`docs/program/hypotheses/KIT-FIELD-3-ROUNDS-HYPOTHESIS-2026-12-11.md` does. The sources are paraphrased, not
quoted; line numbers are those of the plain copies named in `research-tree/build/KIT-FIELD-3-STATE.md` (section
"Teaching material"), which gives each source's address, size and why its scope fits. Entries marked "derived
here" are short arguments of this session that rest on the entries beside them; they are not in the sources.

## Sources

| short | source | read |
|---|---|---|
| **SK** | Saltzer and Kaashoek, "Principles of Computer System Design", chapter 8, "Fault Tolerance: Reliable Systems from Unreliable Components" | the text, lines 1 to 3350 (to the end of the war stories); exercises, glossary and index not read |
| **TP** | Torres-Pomales, "Software Fault Tolerance: A Tutorial", NASA/TM-2000-210616 | the text, lines 1 to 2383; the bibliography skimmed |
| **KL** | Knight and Leveson, "An Experimental Evaluation of the Assumption of Independence in Multi-Version Programming" | whole |
| **GR** | Gray, "Why Do Computers Stop and What Can Be Done About It?", Tandem TR 85.7 | whole |
| **SG** | Garcia-Molina and Salem, "Sagas" | whole |
| **MR** | Dean and Ghemawat, "MapReduce: Simplified Data Processing on Large Clusters" | whole; the evaluation's figures are not used |
| **L1** | MIT 6.5840 lecture note 1 (the course's own account of MapReduce) | whole |
| **RD** | Zaharia and others, "Resilient Distributed Datasets" | sections 1 to 5 (lines 1 to 503); the evaluation, the discussion and related work not read |
| **GE** | Gershwin, MIT 2.852, "Quality and Quantity" (slides) | whole, the middle included |

---

## 1. The words, and what a part may do with its own error

**1.1 Fault, error, failure.** A fault is a defect that may or may not ever act; when it acts it produces an error
(a wrong value or signal); an error that is not detected and masked becomes the failure of the module: it does not
give the intended result at its interface. The failure of a part is a fault for the larger part that holds it. (SK
lines 165 to 239)
- Can: put every event at one level. The same event is a failure below and a fault above; which it is depends on
  where the boundary is drawn.
- Cannot: be told apart by the symptom alone. A wrong output may come from the part's own fault or from a part it
  depends on not meeting its own specification. (SK lines 213 to 221)

**1.2 Four things a part can do with an error, seen from above.** Mask it; detect and report it at its interface
(fail-fast); stop dead (fail-stop), which leaves the level above to notice by a timer; or do nothing, and let wrong
values out (a crash). A fail-fast part that reports its trouble has met its specification. (SK lines 241 to 271,
861 to 903)
- Two further answers: fail-safe (turn a wrong value into one known to be acceptable, as a traffic light that goes
  to blinking red) and fail-soft (go on correctly for a stated smaller part of the specification, as a file system
  on five small disks that still serves four fifths of its data). (SK lines 882 to 897)
- Cannot: a fail-stop part cannot be told from a slow one without a timer (SK lines 261 to 267). A crash, the fourth
  answer, breaks containment: its wrong values travel.
- **Counterexample (the wrong party is blamed).** Where a memory error cannot be told from a program error the
  vendor of the memory is not blamed, and vendors leave the check out; where blame is easy to place (disks) the
  masking gets built. Who is charged for a failure decides what gets repaired. (SK lines 2175 to 2182, 3099 to 3110)

**1.3 The boundary.** Containment is drawn at the smallest part inside which the error arose; an error counts as
detectable only if it is found before its effects have passed that boundary, and masking must rebuild everything
inside the boundary from information the error has not touched. Detection and containment have to be done where the
error happens; masking is a choice: do it there, or report and let the level above decide. (SK lines 241 to 249, 941
to 965, 2763 to 2777)
- A part should check what it is handed (self-protection) and what it produces (self-checking); an exception is one
  of three kinds: a bad request (the caller's), an internal error (the part's own to handle), or a failure the part
  could not handle, which tells the caller to find another way. (TP lines 826 to 836, 943 to 954)
- Where the boundaries hold, diagnosis is only naming the parts inside; where they leak, diagnosis has to find how
  far the error went. (TP lines 1944 to 1952)

**1.4 Transient and persistent.** A transient fault goes away; its error can usually be masked by doing the
operation again (a soft error). A persistent fault produces the error however often one tries again (a hard
error). (SK lines 273 to 283)
- The rule the careful disk layer follows: try again a fixed number of times; if the error persists, call it hard
  and report it upward; where a spare exists, move the data to the spare. (SK lines 2386 to 2395, 2419 to 2427)
- For software in service most faults behave as transient ones: a study of one fail-fast subsystem found one fault
  in 132 that struck the retry too. (GR lines 291 to 310, 323 to 339)
- Cannot: carry over to work that fails for a reason held in its input. Gray's count is of production software
  after long testing, where the faults that always strike have been removed; a pair of processes that run the same
  instructions on the same input meets the same bug twice. (GR lines 329 to 344)
- **Counterexample.** A map or reduce function that crashes deterministically on one record: running the task again
  fails each time and the whole job cannot finish. The remedy in the source is not more tries: after more than one
  failure on the same record the master has that record skipped, where the user accepts the loss of a few records.
  (MR lines 383 to 396, 346 to 351, 610 to 616)

---

## 2. A whole that needs every part

**2.1 The law.** If all N parts must work and each fails with chance p independently of the others, the whole works
with chance (1 - p)^N. However small p is, there is an N beyond which the whole is useless: making each part better
(fault avoidance) is defeated by the count. (SK lines 313 to 321)
- Condition: independence between parts. Where failures share a cause the whole fails less often than the law says
  and each failure holds more failed parts (section 6).

**2.2 Redundancy needs modules.** Von Neumann's model needed a redundancy of some twenty thousand because any broken
wire anywhere was a failure of the whole; with parts that are the unit of failure and of replacement, each
fail-fast, a redundancy of two is enough. A spare that takes over quickly turns a failure into a delay. (GR lines 70
to 117)
- Replication with voting can be applied at any grain, from a gate to a whole computer. (SK lines 1371 to 1376, 2695
  to 2696)

**2.3 The spare at the part against the spare of the whole (derived here from 2.1).** Give every part one more
independent try: the whole works with chance (1 - p^2)^N. Run the whole twice instead: 1 - (1 - (1 - p)^N)^2, which
is at most twice (1 - p)^N. At p = 0.33 % and N = 1,000: one run 3.7 %; two whole runs 7.2 %; one more try at each
failed part 98.9 %. The cost is as far apart: a second whole run does N part-works again, the spare tries about N p.
- Condition: the second try at a part is independent of the first. Where it is not (section 4) the figure is the
  share of parts whose second try can pass at all.

**2.4 Repair changes the arithmetic.** Three replicas that need two working have a shorter mean life than one; add
repair that is quick beside the time to the next failure and the mean life grows by the ratio of the two. The
chance of failing while a repair is under way is about twice the repair time over the mean time to failure. (SK
lines 1457 to 1476, 1610 to 1689)
- Conditions, each named as optimistic by the source: failures independent, memoryless, repair done right. (SK lines
  1714 to 1748)
- So the time a failed part stays unrepaired is a lever of the same weight as its failure rate. (SK lines 491 to
  493)

**2.5 One long action against many checkpointed ones.** With one saved state at the start, an action hit by random
faults has an expected time that grows exponentially with its length; with saved states along the way the expected
time grows in proportion to its length. Checkpoints placed at the end of each sub-module, right after that
sub-module's own error checks, give the proportional law when the sub-modules are alike in length. (TP lines 1137 to
1198)
- Cannot: help if errors are detected later than the next checkpoint; a checkpoint taken after an undetected error
  is not a valid state. (TP lines 1131 to 1135)

---

## 3. Redundancy in time and in kind

**3.1 Two kinds of redundancy.** In time: the same component does the operation again. In space: a different
component does it. The first is for errors thought to be transient, the second for errors likely to persist. (SK
lines 339 to 343, 1064 to 1074)

**3.2 The order of alternates (derived here; an exchange argument).** Alternates are tried one after another until
one passes a test. Let alternate i cost c_i and pass with chance p_i, given that those before it failed. Putting i
before j costs c_i + (1 - p_i) c_j and the reverse c_j + (1 - p_j) c_i, so i goes first exactly when c_i / p_i is
not above c_j / p_j: the order is by cost over pass chance, lowest first.
- With dependent outcomes p_j is the chance given that the earlier ones failed. An alternate that fails for the
  same cause as its predecessor has a conditional chance near zero and a ratio without bound: it has no place in
  the order at any cost above nothing.
- Cannot: be applied from the pass shares of single tries; it needs the joint table (4.4).

---

## 4. Versions written apart

**4.1 Recovery blocks.** A primary, an acceptance test, and alternates. The state is saved before the primary runs;
if the test fails the state is put back and the next alternate runs; alternates may give a lesser service; if all
fail the block raises a failure exception to the level above, which does not mean the block can never work on
other input. The versions can run one after another or side by side. (TP lines 1214 to 1230)

**4.2 N versions.** All versions run on every input and a general voter picks the output. The difference from 4.1 is
the judge: recovery blocks need a test made for the application, N versions a comparison that needs none. (TP lines
1250 to 1274)
- Cost: every version on every input, against an alternate only when the one before failed.
- Cannot: decide when correct outputs may differ; a voter then reports a failure where there is none. (TP lines 1335
  to 1345)
- An acceptance test "cannot test for a specific correct answer" (TP line 1488); it tests for acceptable ones, and is
  itself hard to write and prone to faults. (TP lines 1335 to 1339, 1485 to 1490)

**4.3 The experiment on independence.** Twenty-seven versions of one program were written apart from one
specification at two universities and run on a million inputs. Each was very reliable alone. Under independence the
count of inputs on which two or more failed has a known distribution; the count observed lay about a hundred
standard deviations above it, and independence was rejected. (KL lines 12 to 24, 399 to 457)
- Where the common faults came from: not from one university (every common fault involved versions of both), and,
  as the authors read them, not from the specification, which had been used and repaired before. They came from
  parts of the problem that are hard in themselves: a comparison of angles through their cosines at limited
  precision, a case left out when three points lie on a line. The programmers' own lists of the hard parts were
  alike. (KL lines 68 to 73, 309 to 315, 536 to 563, 653 to 670)
- What it does not say: that versions never help. It says the gain is less than independence promises and must be
  computed with the dependence in. (KL lines 641 to 651)
- The authors' lesson for design: chance does not make versions differ where it matters; hardware designers find
  the common modes and change the design against them on purpose. (KL lines 672 to 681)
- The textbook agrees: people trained alike make the same mistakes, one language invites the same errors, an
  unclear specification is misread alike and may itself be wrong. (SK lines 1920 to 1936)

**4.4 Why versions fail together (derived here; the form of the model KL cite as their reference 7, which was not
read).** Let t(x) be the share of versions that fail on input x. Two versions drawn independently both fail on x
with chance t(x)^2, so over the inputs they fail together with the mean of t^2, which is the square of the mean
plus the variance of t. Independence between versions holds only if every input is equally hard. The tutorial puts
the finding of the experiments the same way: failures are not spread evenly over the inputs. (TP lines 1463 to 1467)
- Can: say what a second version is worth from the joint table alone. If the hard inputs are hard for every
  version, the second version's pass chance on the inputs the first failed is near zero whatever its pass chance
  overall.
- Cannot: say which change of method moves t(x). That takes knowing the cause of the difficulty.

**4.5 Diversity on purpose.** Diversity can be left to chance or forced by rule (different specifications,
algorithms, tools, teams kept apart). (TP lines 1438 to 1449) Data diversity changes the other side: the same
program is run again on the input expressed another way, or cut into parts and put together again, on the ground
that faults are tied to particular inputs. (TP lines 1057 to 1083)
- Can: reach faults a like retry cannot, at the cost of one more run and no second program.
- Cannot: be measured for its worth in advance; the tutorial calls the assessment of diversity mostly qualitative.
  (TP lines 1424 to 1429, 1459 to 1467)

**4.6 Redundancy has a price in faults.** Redundancy by itself guarantees only more faults arriving, since there are
more components; whether the whole is better depends on how the redundancy is managed. (TP lines 2104 to 2122) A
mechanism that masks failures can fail, and can cause a larger failure than the one it was to mask. (SK lines 3263
to 3286)

---

## 5. Recovery: how far back, and whether backward at all

**5.1 Backward and forward.** Backward recovery puts back a saved state and runs again; it does not depend on what
the damage was and so covers faults nobody foresaw. With states saved during the run, forward progress is possible
without throwing away all the work done so far. (TP lines 963 to 1005) Forward recovery repairs or completes from
where things stand; it needs to know what remains to be done and the means to do it. (SG lines 361 to 368, 391 to
402)

**5.2 Run again only what failed.** In a large parallel job the master runs again the tasks of a failed worker and
nothing else; work whose output is already in durable storage is kept. Each task's output becomes visible in one
atomic step (a rename), so a task run twice leaves one result. (MR lines 210 to 227, 262 to 280; L1 lines 264 to
269) The condition is that tasks are deterministic functions of their input and do not interact. (MR lines 256 to
260; L1 lines 271 to 278)
- Cannot: cover the master itself; the implementation described aborts the whole job if the master dies. (MR lines
  245 to 252)
- A task worked many times smaller than a worker's whole load makes recovery quick: the lost pieces spread over all
  the others. (MR lines 268 to 277)

**5.3 Lineage.** If each data set records how it was derived, a lost piece is rebuilt from its parents by running
its derivation again: only that piece, and several lost pieces side by side, with no roll-back of the program. (RD
lines 45 to 57, 151 to 161)
- The law of how far a loss reaches: where each piece of a parent feeds at most one piece of the child (a narrow
  dependence) only the lost parent pieces are recomputed; where one parent piece feeds many children (a wide
  dependence) one loss can reach some piece of every ancestor and force a complete run again. (RD lines 338 to 360)
- Saved copies are worth their cost where the chain of derivations is long and holds wide dependences, and may never
  be worth it where dependences are narrow. (RD lines 471 to 487)
- Condition: derivations are deterministic and the data is not changed in place. (RD lines 112 to 117)

**5.4 Long work committed in steps.** A long transaction held as one atomic action keeps its resources to the end
and is more likely to meet a failure, the longer it runs. If it can be cut into steps that each leave a consistent
state, each step commits by itself; the system then promises either all steps, or the steps done plus a
compensating step for each, in reverse order. (SG lines 12 to 26, 52 to 65, 76 to 129)
- Forward recovery alone (save a point after every step, run the missing steps) needs no compensation, on the
  condition that every step succeeds if tried often enough. (SG lines 420 to 434)
- **Counterexample in the source.** A step that fails for a fault in itself fails again when run again: the work is
  stuck, it can neither be finished nor undone. Two remedies are given: an alternate for the step (a recovery
  block), or a person repairs the step while the work waits holding nothing. The third course, to run the work as
  one atomic action, loses everything at that point and still needs the repair. (SG lines 422 to 433, 436 to 499)
- Where steps are independent, one step's failure leaves the others to go on. (SG lines 403 to 410)
- Run side by side, steps that read each other's results bring cascading roll-backs: putting one back forces back
  those that used it. (SG lines 521 to 560)

**5.5 What must wait for the end.** An action that cannot be undone has to be held back until every check on it is
complete, or be given a compensation. (TP lines 1007 to 1019) A transaction either commits whole or leaves nothing;
abort puts everything back. (GR lines 366 to 401)

---

## 6. Failures with one cause

**6.1 Common cause and special cause.** Under a common cause each part fails with the same chance whatever came
before. Under a special cause something has changed, and from then on parts are bad until a repair. (GE slides 9 and
10, lines 110 to 131)
- The two differ in what helps: against the first, a try again or a rework of the part; against the second, only
  finding the change and repairing the cause.

**6.2 The delay to detection is paid in bad parts.** If the fault arises at one station and is seen at a later one,
everything made in between is bad. A larger buffer between the two raises the total rate and can lower the rate of
good parts. (GE lines 459 to 473, 578 to 606)
- A few inspections placed well do as well as many placed badly; adding inspection without thought can lower
  quality. (GE lines 634 to 703)
- Yield is a property of the whole line and its policy, not a product of the stations' figures taken alone. (GE
  lines 761 to 772)

**6.3 Replicas that are not independent.** A backup that shares a cause with the primary fails with it: two links
laid in one conduit were cut by one drill. What looks redundant at one level may be one thing at the level below.
(SK lines 3156 to 3214)

---

## 7. Keeping the recovery path sound

**7.1 Count what is masked.** A system that masks errors must report how often it does. Systems built to tolerate
faults fail mostly because masked failures piled up unseen until the tolerance was used up. (SK lines 402 to 409,
837 to 845, 3050 to 3063)

**7.2 Paths used only in trouble.** A component used only when something else has failed is likely to be broken
when it is needed; better that every component sees daily use. (SK lines 2713 to 2726, 3112 to 3154)

**7.3 Test the tolerance itself.** Fault-tolerance features are harder to test than they look: in one machine a
quarter of the memory had neither detection nor correction for two years. Faults put in on purpose measure what a
mechanism covers and how late it notices. (SK lines 3080 to 3097; TP lines 1694 to 1734)

---

## 8. What the material read does not cover

Chapter 9 of SK (atomicity, logs, nested and multi-site commit) was fetched and not read, to stay inside the
session's token cap; what is said here on commitment rests on GR, SG and TP's short account of atomic actions. The
models of coincident failure that KL cite (their reference 7) and later work on forced diversity; Randell's own
paper on recovery blocks (taken through TP); the optimal spacing of checkpoints as a formula; importance measures
for parts of unequal weight; any text on how a language model's failures depend on what it is shown, which is a
measurement, not a text. RD's evaluation and discussion sections.
