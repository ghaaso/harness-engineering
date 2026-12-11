# What the mechanisms of verification can and cannot do: checks, inspection, sampling, evidence

Compiled 2026-12-11 by session a18e877c (field session F2 of the kit's bottleneck round; kind analyse, Fable) from
teaching material it read itself. The lens is the owner's (CLAUDE.md rule 9): what a mechanism can and cannot do,
the law it obeys with its conditions and sizes, and the counterexample. No leaderboard figures. This file holds no
choice about the kit; the hypothesis `docs/program/hypotheses/KIT-FIELD-2-LOOK-HYPOTHESIS-2026-12-11.md` does.
Entries marked "derived here" are short arguments of this session's own. The texts, with address, size and why
their scope fits, are listed in `research-tree/build/KIT-FIELD-2-STATE.md`; they lie under
`C:/Users/User/Documents/projects/research-runs/kit-bottlenecks-2026-12-11/F2/`.

## Sources

| short | source | read |
|---|---|---|
| **PY1, PY2** | Pezzè and Young, "Software Testing and Analysis", chapters 1 and 2 (the two chapters the authors post openly) | whole |
| **PY3, PY16, PY17, PY20** | the same authors' lecture decks for chapters 3 (principles), 16 (fault-based testing), 17 (test execution, oracles), 20 (planning and monitoring) | whole as text; pictures did not come through |
| **E2E** | Saltzer, Reed, Clark, "End-to-End Arguments in System Design" (1984) | whole |
| **CA** | McConnell, Mehlhorn, Näher, Schweitzer, "Certifying Algorithms" (survey, preprint) | sections 1, 5, 6 and 7 |
| **NH** | NIST/SEMATECH e-Handbook of Statistical Methods, section 6.2, pages 6.2.1 to 6.2.7 (lot acceptance sampling) | whole; some formulas came through broken and were read from their plain-text copies on the page |
| **OR** | Beasley, OR-Notes, "Quality control" | whole |
| **SG9, SG20, SG23** | "Software Engineering at Google", chapters 9 (code review), 20 (static analysis), 23 (continuous integration) | whole |

---

## 1. What a check is, and what any check can be

**1.1 Two questions.** Verification is "checking the consistency of an implementation with a specification", where
both are roles: a design is the implementation of the requirements and the specification of the code. Validation
compares a description "against actual needs" and "necessarily involves human judgment and the potential for
ambiguity, misunderstanding, and disagreement". (PY2 section 2.1)
- Can: be chained. Each level is verified against the one above; only the top is validated.
- Cannot: make a result right by verification alone. "A system that meets its actual goals is useful, while a system
  that is consistent with its specification is dependable"; a specification "may or may not achieve its goals".

**1.2 Every technique errs one way, or checks something else.** No program decides an interesting property of
program behaviour for every program (the halting problem embeds in it). So a technique is optimistic (it may accept
a faulty program: testing, "the classic optimistic technique"), or pessimistic (it may refuse a sound one: many
analyses), or it checks a simpler property in place of the wanted one. (PY2 section 2.2, figure 2.2)
- Size: exhaustive test of a sum of two 32-bit numbers is 2^64 cases, about 30,000 years at a nanosecond a case.
- Cannot: be had without one of the three. A conservative analysis "will often produce a very large number of
  spurious error reports"; a person "cannot cope effectively with a long list of purported faults of which most are
  false alarms".

**1.3 Substitution: split the judgment from the mechanical check.** A property that needs judgment is replaced by
two: a judgment put in a form that is easy to inspect, and a check a program does exactly. **Worked case:** "each
significant domain term shall appear in the glossary" becomes (a) each significant term is set in a marked style
(judgment, now visible) and (b) every marked term has a glossary entry (a program, "completely precise"). A second
case: serialisability replaced by the two-phase locking rule, which is sufficient, simpler, and checkable.
(PY2 section 2.2)
- Cannot: remove the judgment: "the task of determining whether definitions appearing in the glossary are clear and
  correct must also be left to humans". Costs generality: programs that break the simple rule may still be right.
- The decision to impose the checkable rule "is not a post-hoc decision that can be made in a testing phase"; it is
  part of design.

**1.4 The six principles.** Sensitivity ("better to fail every time than sometimes"); redundancy ("making intentions
explicit": a static type check is redundant with the run-time one and finds mismatches "earlier and more
efficiently"); restriction (1.3); partition; visibility; feedback (checklists built from past errors). (PY3)

**1.5 No one technique.** Techniques are combined because they differ in the classes of fault they find, in where
they can be applied, in purpose, and in cost against assurance: "one may use a relatively expensive technique to
establish a few key properties of core components ... when those techniques would be too expensive for use
throughout a project". (PY1 sidebar "Why combine techniques?")

**1.6 Goods made in series need less checking of each item.** "Repetition and high levels of automation in
production lines reduce the need for verification of individual products ... only a few key components ... are
verified individually. The final products are tested statistically. Full test of each individual product may not be
economical, depending on the costs of testing, the reliability of the production process, and the costs of field
failures." A unique product needs tests designed for it. (PY1 section 1.1)

**1.7 Late is dear.** "The cost of detecting and repairing a fault increases as a function of time between
committing an error and detecting the resultant faults", so a plan holds "matched sets of intermediate validation
and verification activities that detect most faults within a short time of their introduction". (PY20) The same in
continuous integration: later feedback costs more because someone unfamiliar must find the change. (SG23)
- Cannot: be read as "check everything early". The same chapter: running every test before a change is accepted is
  "too expensive" (2.5).

**1.8 Different activities find different classes of fault.** A fault record classified by the activity that found
it shows whether each activity finds what it is meant to (algorithmic faults by unit tests; design conformance by
review); "20% of the code is responsible for 80% of the faults"; root-cause analysis asks how the class could have
been prevented, "not perfection, but cost-effective improvement". (PY20)

---

## 2. Where in a system a check belongs

**2.1 The end-to-end argument.** "The function in question can completely and correctly be implemented only with the
knowledge and help of the application standing at the end points ... Therefore, providing that questioned function
as a feature of the [lower level] itself is not possible. (Sometimes an incomplete version of the function provided
by the [lower level] may be useful as a performance enhancement.)" **Worked case:** a file moved between two
machines can be damaged at the disk, in copying, in memory, in the network, by a crash. Making each step reliable
does not remove the need for a check of the stored copy against the original at the end; once that check and a
retry exist, a reliable network "is only reducing the frequency of retries"; it "has no effect on inevitability or
correctness of the outcome". (E2E)
- **Counterexample (a check per hop taken for the end check).** A network checked every packet between gateways;
  programmers assumed reliable transmission; one gateway swapped a byte pair about once in a million bytes while
  copying inside itself, where nothing was checked; source files were corrupted for a long time.

**2.2 The lower check is a question of performance, and sometimes a large one.** With an unreliable lower level "the
probability that all packets of a file arrive correctly decreases exponentially with the file length, and thus the
expected time to transmit the file grows exponentially". So some effort below pays, but "the lower levels need not
provide perfect reliability"; the amount "is seen to be an engineering tradeoff based on performance, rather than a
requirement for correctness". The lower check has its own cost: "delay added by waiting for internal consistency
checks to complete before delivering the data". (E2E, "Performance aspects")
- Two reasons a low placement can cost more: every user of the level pays, needed or not; and the level "may not
  have as much information as the higher levels, so it cannot do the job as efficiently".
- Cannot: say where an early check should sit; "a great deal of information about system implementation is needed
  to make this choice intelligently".

**2.3 The ends must be named with care.** For live speech a late correct packet is worse than a damaged one; for a
stored voice message the opposite. The argument "is not an absolute rule". (E2E, "Identifying the ends")

**2.4 Before the path and after it.** In a large build service a change is checked before it is accepted by "only
fast, reliable" tests; slower and less certain ones run after, "and accept some number of rollbacks". "Empirically,
a change that passes the presubmit has a very high likelihood (95%+) of passing the rest of the tests, and we
optimistically allow it to be integrated so that other engineers can then begin to use it." The later tests run
"asynchronously"; a failure is undone by a rollback, "often the fastest and safest route"; "tests give us
confidence to change, rollbacks give us confidence to undo". Changes are tested in batches, and a failing batch is
split or searched to find the culprit. (SG23)
- Can: take a slow check off everyone's path at the price of the undo.
- Cannot: work where an undo is dear or others have built on the change in ways that must be redone; "developers
  start to depend on new code very quickly after it is submitted, and rollbacks sometimes break these developers".
  (SG9)
- A check that blocks must not cry wolf: unreliable tests are kept off the blocking path because "the cost of having
  many engineers affected by them ... is too high". (SG23)

---

## 3. Inspection by a reader

**3.1 What it is for.** A second engineer's reading checks correctness and comprehension. But "checking for code
correctness is not the primary benefit" of review in that organisation, and "as tooling becomes stronger, many
correctness checks are performed automatically through techniques such as static analysis and automated testing",
which "has definitely lessened the need to rely on human-based code reviews for checking code correctness". Review
is one layer of "defense-in-depth" and "does not need to be perfect". (SG9)

**3.2 Small, and once.** A change for review "should generally be limited to about 200 lines"; a larger one may be
refused. One reader: "the most important LGTM is the first one, and subsequent ones don't add as much as you might
think ... The cost of additional reviewers quickly outweighs their value"; where several read, they "should focus on
different aspects". (SG9)
- Cannot: be scaled by reading more at once. The texts give the size as practice, with no law for how the reader's
  catch share falls with length (section 9).

**3.3 By kind of change.** New code gets the heaviest reading; changes of behaviour need changed tests; and for
changes made by a program across many places "the overall process generating these changes has already been
reviewed", low-risk ones go to a few standing reviewers, and local readers "limit comments ... to concerns that are
specific to their code". (SG9)

**3.4 What a program can check, a program checks.** "If there are components of the code process that can be
automated, try to do so"; automated checks run before the reader sees the change, so readers "focus on more
important concerns". The conditions for a check that is shown to people: understandable, actionable, "less than 10%
effective false positives", real effect on quality; for one that blocks (in the compiler): "no effective false
positives". "Developers ignore compiler warnings": a check is an error or it is not shown. A false alarm is counted
by what the reader does: a right report nobody acts on is an "effective false positive". (SG9, SG20)

**3.5 Inspection as a queue.** Listed among the schedule risks of a quality plan: "difficulty of scheduling meetings
makes inspection a bottleneck in development"; the control is "distributed and asynchronous inspection". (PY20)

---

## 4. Inspection of items made in series

**4.1 Between none and all.** Sampling is used when testing destroys the item, or "the cost of 100% inspection is
very high", or it "takes too long". Its purpose "is to decide whether or not the lot is likely to be acceptable, not
to estimate the quality of the lot". Dodge's principle: "varying the quantity and severity of acceptance inspections
in direct relation to the importance of the characteristics inspected, and in the inverse relation to the goodness
of the quality level as indicated by those inspections". (NH 6.2.1)

**4.2 Looking at every item is not catching every fault.** If the inspector misses one faulty item in 100, the
chance of catching all of 100 faulty items is 0.99^100 = 0.37. (OR) Every formula below assumes a perfect inspector
unless said.

**4.3 One sample.** Take n items; accept the lot if at most c are faulty. The plan is fixed by two points: the
chance alpha of refusing a lot at the acceptable level p1 and the chance beta of accepting one at the level p2 that
must be refused. **Worked case:** alpha 0.05 at 8 % and beta 0.10 at 16 %, lots of 500: n = 137, c = 16. (OR; NH
6.2.2, 6.2.3)
- Cannot: tell good lots from bad with a small sample. (Derived here: with c = 0 a lot with faulty share p is
  accepted with chance (1 - p)^n; n = 3 accepts a lot that is 30 % faulty 34 times in 100.)

**4.4 Rectifying inspection: a bound that holds whatever comes in.** A refused lot is inspected in full and its
faulty items replaced. Then the long-run faulty share going out is AOQ = p_a p (N - n)/N, with p_a the chance the
plan accepts a lot of faulty share p. Against p it starts at 0, rises to a maximum and falls again; the maximum, the
AOQL, "is the worst possible long term AOQ". The inspection done is ATI = n + (1 - p_a)(N - n). (NH 6.2.2; OR)
- Can: bound what goes out without knowing what comes in. Cannot: do so with an inspector that misses (4.2), or for
  one lot: it is a long-run average over lots from one process.

**4.5 Two samples, many, one at a time.** A second sample is taken only when the first is undecided; taken to the
limit, items are inspected one by one against two parallel lines (accept below, refuse above) whose slope and
offsets follow from p1, alpha, p2, beta. They save inspection on clearly good and clearly bad lots (the average
sample number); a sequential plan is cut off at three times the single plan's sample. (NH 6.2.4 to 6.2.6; OR)

**4.6 The skip plan.** Inspect every lot until i in a row are accepted; then inspect a share f chosen at random; a
refusal returns to every lot. With P the chance a lot passes the reference plan, the plan accepts with chance
(f P + (1 - f) P^i)/(f + (1 - f) P^i), and the share of lots inspected is F = f/(f + (1 - f) P^i). "Skip-lot sampling
should only be used when it has been demonstrated that the quality of the submitted product is very good" and "the
supplier can demonstrate a proven track record". (NH 6.2.7)
- Derived here: the expected number of lots to the first clearance is (1 - P^i)/((1 - P) P^i) (the wait for i
  successes in a row).

**4.7 All or none (derived here; the rule is known in quality control as Deming's all-or-none rule, whose source
was not opened).** Let inspecting one item cost k1 and a faulty item that passes cost k2. Inspecting a share f of a
stream with faulty share p costs f k1 + (1 - f) p k2 an item: a straight line in f. Its least value is at f = 0 when
p < k1/k2 and at f = 1 when p > k1/k2. With an inspector that catches a share e, the break-even is k1/(e k2).
- Can: say that for a stream whose p is known, a fixed share between none and all is never the cheapest; sampling
  earns its place only by finding out which side of the break-even a stream is on (4.1, 4.6).
- Cannot: be applied to a mixture as one stream. If strata differ in p the rule holds stratum by stratum; with one
  limit on the faults let through, at most one stratum is inspected in part (a linear programme with one
  constraint).
- Cannot: set k2. Where a passing fault is a loss of another kind than the inspection's cost (time against a fault
  handed to a person), the price is a decision, not a measurement.

**4.8 Product and process.** An acceptance plan disposes of product; a control chart watches the process and acts
when a point leaves its limits; "an individual sampling plan has much the effect of a lone sniper". (NH 6.2.1; OR)

---

## 5. Planted faults

**5.1 Marbles.** Mix 100 black marbles into a bowl, draw 100, find 20 black: the bowl held about 400 others. Plant
100 faults in copies of a program; the tests reveal 20: the tests find about a fifth of faults like the planted
ones. A planted change (a mutant) is "killed" if a test fails on it. (PY16)
- Derived here: with the catch share e known from plants and R real faults caught in M inspections, the real faulty
  share is about R/(e M).

**5.2 What must be believed.** The planted faults must be like real ones in whatever decides being caught: "if I mix
metal ball bearings into the marbles, and pull them out with a magnet, I don't learn anything". Two hypotheses carry
mutation testing: programs are nearly right, so real faults are small changes; and tests that find simple faults
find complex ones too. (PY16)
- Cannot: tell a missed plant from a harmless one: "a mutant may be equivalent to the original program ... in the
  worst case it is undecidable". So a miss share from plants is an upper bound.
- "Mutation testing rests on some troubling assumptions about seeded faults, which may not be statistically
  representative of real faults." **Counterexample (this session's, by 1.1):** a place that does the wrong thing
  well is not a small change of the right text; no flipped comparison stands for it.

**5.3 A sample is enough.** "Just create a random sample of mutants. May be just as good for assessing a test
suite", provided tests are not then written to kill those plants. (PY16)

---

## 6. Results that carry their own evidence

**6.1 The certifying program.** It returns with its output y a witness w; a checker decides from the input x, y and
w whether w proves y right. The user "is no longer on the mercy of the program"; it "sidesteps completely the issue
of whether the [program] is correctly implemented ... by showing only that a particular output is correct, which is
often easy". **Worked case:** is a graph two-colourable? Yes with the colouring, or no with an odd cycle. (CA
section 1)
- Can: confine an error to the piece that made it ("errors are caught by the failing module and do not spread");
  let work of unknown origin be trusted; be tested "on every input".
- Cannot: say the program is right in general; only this output.

**6.2 Two conditions, both needed.** Checkability: deciding the witness predicate is trivial (ideally linear time, a
simple logical structure). Simplicity: that the witness implies the output is right has an elementary proof.
**Two counterexamples in the survey:** the record of the computation as witness is checkable and not simple (the
proof "is tantamount to proving the correctness" of the program); the bare claim "the output is right" as witness is
simple and not checkable: "deciding [it] amounts to a solution of the original problem". (CA 5.5)

**6.3 What checking costs.** In every example of the survey the checker runs in time linear in input, output and
witness. Checkers are short: 26 lines against 280 for matching; 35 and 95 against 900 for planarity. "A program
that only returns its answer and nothing else cannot be checked in sub-computing time or space". Certification can
cost the maker: for planarity "more than 2 and less than 10" times; for some problems no efficient certifying
method is known. (CA 5.4, 6, 7)

**6.4 The checker keeps its own input.** "In order to check the output of a sorting algorithm, it does not suffice
to verify that the output list is sorted. Rather, one also needs to check that the output list contains the same
elements as the input list." The witness is checked "against an unmanipulated input". (CA 6.2)

**6.5 Limits.** A checker "can only be written if the problem at hand is rigorously defined"; designing one exposed
"hidden assumptions" in the library's own specifications. Some behaviours with a condition on the input have no
certifying program at all (running an arbitrary machine known to halt). (CA 5.7, section 7)

---

## 7. Oracles

**7.1 Two kinds.** A comparison oracle needs the predicted output for each input: "fine for a small number of
hand-generated test cases". A self-check judges without a prediction: usable on large generated suites, "but often
only a partial check ... recognize many or most failures, but not all". "No use running 10,000 test cases
automatically if the results must be checked by hand." (PY17)

**7.2 Replay.** Where a person's observation cannot be avoided it is captured once and replayed with a comparison to
"previously accepted behavior"; it holds "only until a program change invalidates it". (PY17)

---

## 8. What follows from several entries together (derived here; no source states them)

**8.1 A reader that re-derives is the costly case of 6.2.** A second reader given the requirement and the result and
asked whether the result is right has no witness: its task is the original task's size.

**8.2 The per-item check and the end check answer for different faults (2.1 with 1.1).** A per-item check against
the item's specification cannot see a wrong specification; the end check against the need can. A per-item check of
what the end check would also catch is worth its saving in retries (2.2); one for what nothing at the end catches
is worth the faults it removes, and 4.7 cannot price it.

**8.3 Looking at fewer items lets through what the look would have caught.** With catch share e, faulty share q
among the items the look sees, and a share F looked at, the faults let through beyond a look at every item are
e q (1 - F) an item. A plan like 4.6 holds this down only where q is high (F rises); where q is low it lets nearly
all of e q through, and e q is then small.

---

## 9. What the material read does not cover

The textbook's chapter on inspection itself (chapter 18: the whole book is given only against a request form, which
was not filled in; its deck is not posted) and chapters 3 and 4 as text (the deck of chapter 4 could not be fetched
whole). A law for how a reader's catch share falls with the length read, or with the number of items read together.
The source of the all-or-none rule and the literature on where to place inspection stations along a line (one
survey was behind a refusal). How far a model's look behaves like a human reader in any of section 3: nothing read
measures it. How often a check written from a request is itself wrong.
