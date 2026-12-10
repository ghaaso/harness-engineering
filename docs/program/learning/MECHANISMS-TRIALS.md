# What a comparative test can and cannot do: bias, who is counted, what is measured, how many, "the same", one unit under several conditions, output against the length of a window

Compiled 2026-12-11 by session ccfa6728 (Fable, kind analyse) for the design of the session tree's tester
(`docs/program/hypotheses/CONTEXT-TREE-TESTER-HYPOTHESIS-2026-12-11.md`), from teaching material it read itself, in
full. The lens is the owner's (rule 9 of `CLAUDE.md`): only what a mechanism can and cannot do, with the
counterexample that shows the limit. No scoreboard figures; no published gain is a reason here. This file holds no
choice for our designs. Cited as `T x.y`. What a resampled interval can and cannot do, clusters, paired differences
and repeated looks are in `MECHANISMS-INTERVALS.md` (cited as `I x.y`) and are not repeated here.

## Sources

| short | source | where | size | read | why its scope fits |
|---|---|---|---|---|---|
| PSU | Penn State, STAT 509, "Design and Analysis of Clinical Trials", the online course notes (twelve lessons) | https://online.stat.psu.edu/stat509/ (`Lesson01.html` to `Lesson12.html`) | 17 pages, 2,257,744 bytes of HTML | lessons 4, 5, 6, 8, 9 and 12 in full (37,009; 10,478; 55,464; 43,329; 37,317; 59,101 characters of text). Lessons 1, 2, 3, 7, 10 and 11 were fetched and not read: nothing below rests on them | a whole course on designing and reading a comparison of treatments on units that differ a lot: the biases and what removes each, allocation, who is analysed, what is measured, how many, showing "no worse", and one unit under several treatments. The tester's design decides exactly these parts |
| EV | Course notes of an LLM evaluation course, "P6: Context Rot" (an annotated talk by a researcher of the lab that ran the experiments) | https://hamel.dev/notes/llm/rag/p6-context_rot.html | 103,737 bytes of HTML; 12,359 characters of text | in full | how output changes with the length of what a model reads, and how that is measured. One session of a course about one lab's experiments on question answering and text replication. The lab's own report was not read; no figure is carried |
| CMU | Carnegie Mellon 10-423/10-623 Generative AI, lecture 19, "Long Context in LLMs" (slides, 5 November 2025) | https://www.cs.cmu.edu/~mgormley/courses/10423-f25//slides/lecture19-long.pdf | 3,115,063 bytes; 26,734 characters of text | in full, the text layer only (the figures did not come through) | used for one entry (7.1). The rest of the lecture is how long windows are built and computed, which no design here decides |

Fetched with `curl -sL --ssl-no-revoke -A "Mozilla/5.0" -o <file> <url>`; the copies were kept only in the session's
scratch folder.

**Standing of the transfer.** PSU is about medicine. What is taken is the method of a fair comparison, which that
field teaches because its units (patients) differ from each other by more than the treatments differ, as two runs of
one job by a model do. Nothing medical is taken. Each entry says what the mechanism rests on; whether that holds for
sessions is argued in the hypothesis, not here.

---

## 1. Bias: what a design can remove and more runs cannot

**1.1 Bias is not cured by size.** "Investigators seldom know the direction and magnitude of bias, so adjustments to
the estimators are not possible." Many statistical biases can be corrected in the analysis, "whereas design flaws lead
to biases that cannot be corrected". (PSU 4.1, 4.2) The theme of a sample size is precision: "Validity and
unbiasedness do not necessarily relate to sample size." (PSU 8, overview)
- Cannot: a biased comparison repeated more often gives a more exact wrong answer.

**1.2 The named biases, and the design feature against each.** Selection (the sample is not the population);
procedure selection (somebody chooses who gets which treatment); post-entry exclusion (the criteria are changed after
some data were seen); selective loss of data (some units' data are left out of the analysis); assessment (the outcome
is judged by someone who knows, or by a soft judgment). Against them: randomization; masking; concurrent controls;
objective assessments; active follow-up of the endpoint; no exclusions after the fact. (PSU 4.1)
- The last two "can be extreme", which is why the main analysis includes everybody (2.1).

**1.3 Concurrent controls.** A control group measured at the same time "minimizes treatment-time confounding". (PSU
4.1) **Counterexample (the course's figure 4.2, as its text describes it):** treatment and control both improved over
the period; only the difference between them at the same time is the treatment's part.
- Cannot: a control run at another time stand in for it, since whatever changed in between is in the difference.

**1.4 What a difference saves from a biased sample.** With a convenient sample the levels are biased, but "selection
bias should affect all randomized groups equally, so in taking differences between treatment groups, the bias is
removed via subtraction".
- Cannot: "provide external validity for absolute treatment effects". A difference found on an unrepresentative
  sample is a difference on that sample. (PSU 4.1)

**1.5 Randomization: three things it does.** It reduces bias (nobody can steer better cases to one arm), balances
the arms on factors known and unknown ("it is always best ... to prevent a problem rather than adjust for it later"),
and lets the errors due to chance be quantified. Blocks keep the arms balanced as time passes; strata keep them
balanced on a known factor, and too many strata leave them sparse. The assignment must not be discoverable in
advance. (PSU 4.3)
- Cannot: give external validity, or remove assessment bias: "treatment masking and other design features" do that.

**1.6 Unequal allocation.** Equal numbers per arm give the most power when the arms vary alike. When one arm varies
more, or one costs far more, unequal numbers are right; for unequal spread the ratio is that of the standard
deviations. (PSU 4.3.8)

## 2. Who is counted

**2.1 Assigned, then analysed.** Every unit is analysed in the arm it was assigned to, whatever happened to it
afterwards: "If randomized, then analyzed." A trial "is a test of treatment policy, not a test of treatment
received". Failure to complete the assigned treatment "is partially a trial outcome. Patients cannot be eliminated
from analysis for such reasons without introducing bias." (PSU 5.2; 4.1)
- Its usual direction: in a trial that looks for a difference it is conservative, since it blurs the arms. (PSU 9.3)

**2.2 The analysis of those who "really got it" looks fairer and is biased.** Counting only the units judged
evaluable gives a higher success share, and "evaluability criteria define inclusion retroactively", after the outcome
is partly known: post-entry exclusion again. "Participant data should not be selected for inclusion in data analysis
based on an outcome variable." (PSU 5.1) It may be shown beside the main analysis, never in its place. (PSU 9.3)

**2.3 The only exclusions that do not bias.** A unit may be left out only by a criterion measured before the
assignment, objectively determined, looked for with the same scrutiny in every arm, and applied to every unit that
meets it. (PSU 5.2)

**2.4 What went missing.** Losses that have nothing to do with the outcome only cost precision; but one "cannot
assume that all losses ... are random events". Filling a gap with a guessed value is reasonable only when gaps are
few, and simple filling "can yield a very biased result" and understates the spread. Where the rule of 2.1 would
mislead, the remedy is an endpoint that still counts everybody, not an exclusion. (PSU 5.1, 5.2)

## 3. What is measured

**3.1 One primary endpoint, fixed first.** The objectives are stated in specific terms, and reaching them "should not
depend on observing a particular outcome". The endpoints "must correspond to the scientific objectives". There is a
primary endpoint; "the sample size calculation is based on the primary endpoint", and every other reading has only
the power that size happens to give it. (PSU 6, overview; 6.1)

**3.2 Hard and soft endpoints.** A hard endpoint is defined in the protocol, definitive for what the trial is about,
and needs no judgment. A soft one relates weakly to it or rests on somebody's assessment. (PSU 6, overview)

**3.3 A stand-in endpoint.** A surrogate is measured in place of the real endpoint when that one is too dear, slow or
hard to measure. It is useful only if it lies on the causal path to the real endpoint and "yields the same
statistical inference"; "if ... the surrogate is imprecisely associated with definitive endpoints, the use of the
surrogate can lead to misleading results". (PSU 6.3)
- Cannot: prove its own validity. That needs the real endpoint measured beside it at least once.

**3.4 A unit that leaves before its event.** When follow-up ends before the event is seen, the unit is censored. The
methods that keep such units assume that leaving has nothing to do with the event; where units tend to leave just
before it, "the event rate will be underestimated". (PSU 6.2)

**3.5 A dose, and a trend over doses.** A study over doses either tests a set of doses fixed in advance or moves the
dose step by step toward an optimum; "care in defining the conditions for optimality is critical". Such studies are
often run in stages, the number of units being itself an outcome. Over ordered doses a test for trend "can be
sensitive and reveal a mild trend where pair-wise comparisons would not"; the hypothesis is one-sided when the
direction is expected; a test that uses the actual dose values "can yield unusual results if there is unequal
spacing". (PSU 6.4, 6.7; 8.1)

**3.6 A unit as its own control.** For two measurements on one unit with the same spread and correlation rho, the
variance of their difference is `2 sigma^2 (1 - rho)`: smaller than that of one measurement whenever rho is above one
half, "which often is the case for repeated measurements". "Using the patient as their own control is a good thing."
(PSU 6.9)

**3.7 What is reported, and what is only a lead.** A p-value does "not convey the magnitude" of an effect; an
interval does. Analyses not fixed beforehand are leads for later work: "the same data should not be used both to
generate a new hypothesis and to test that hypothesis". Comparisons inside subsets, unless planned, are of that kind.
(PSU 6.10, 6.11)

## 4. How many

**4.1 Two means.** For two arms of equal size, per arm: `n = 2 (z_a + z_b)^2 sigma^2 / Delta^2`, with `z_a` the
normal percentile of the test's level (one-sided: `z_(1-alpha)`, 1.65 at 5 %) and `z_b` that of the power (0.84 at
80 %). The size "is a quadratic function of the effect size": half the effect, four times the units. Sigma comes from
"a small pilot study or a report"; the result is an approximation, and its assumptions are stated with it. (PSU 8.4)

**4.2 Two shares.** The same form with `p(1 - p)` for `sigma^2`. The normal approximation needs about five expected
events in every cell; below that, exact methods. (PSU 8.4) **Counterexample (what "none seen" rules out):** no
success in 5 units leaves a one-sided 95 % upper limit of 45 % for the success rate; it takes 14 units without one to
rule out 20 %. (PSU 8.2)

**4.3 More than one main comparison.** With K main comparisons each is tested at `alpha / K`. Two endpoints of which
either may carry the claim need the adjustment; two that must both hold do not; a composite analysed once does not.
(PSU 8.7)

**4.4 Units expected to drop out.** The size is raised by `1 / (1 - W)` for a share W expected to leave, more if
their leaving dilutes the effect. (PSU 8.7)

## 5. "The same" is a claim with its own test

**5.1 Three different aims.** To show a difference (superiority); to show two treatments differ by less than a margin
either way (equivalence); to show one is not worse by more than a margin (non-inferiority, one-sided). The margin is
fixed before the trial; its choice is a judgment and "can be controversial". (PSU 9.3, 9.4)

**5.2 The hypotheses are turned round.** The null is "worse by the margin or more"; it is rejected when the interval
of the difference lies wholly inside the margin (for non-inferiority, when its lower end does). **Counterexample
(the course's example 9.2):** a difference of -3.2 whose interval runs from -6.0 to 0.0, with a margin of 4: the
difference is "not significant", and neither equivalence nor non-inferiority can be claimed. A comparison that fails
to show a difference has not shown sameness. (PSU 9.5, 9.6)

**5.3 It has no built-in check.** Two arms found alike may both have failed: such a trial "does not provide a natural
check for internal validity". The control must be known to work, at its proper strength, in a trial run well; a
sloppy trial makes arms look alike. (PSU 9.3)

**5.4 It needs more units.** Per arm, `n = 2 (z_a + z_b)^2 sigma^2 / (Psi - |Delta|)^2`, with Psi the margin and
Delta the true difference; assuming Delta is zero "is an optimistic assumption". Margins are small, so such trials
"will require larger sample sizes" than trials that look for a difference. (PSU 9.7, 9.8)

**5.5 From "not worse" to "better", and back.** A non-inferiority trial whose interval also excludes zero may claim
the difference with no penalty. The reverse step is allowed only if non-inferiority and its margin were written down
beforehand. (PSU 9.6)

## 6. One unit under several conditions in turn

**6.1 What it buys.** When each unit gets every treatment, the comparison is made inside units and the spread between
units drops out. **Worked case (PSU 12.7):** with the spread inside a unit a quarter of the spread between units, the
same power needs 190 units in parallel groups and 21 crossed over.

**6.2 Its price: what a treatment leaves behind.** The effect of the earlier treatment on the later period
(carryover) "may be aliased (confounded) with direct treatment effects". Only carryover that differs between
treatments does harm. A pause between periods (washout) helps, but a treatment "may have altered the patient in some
manner so that the patient will react differently ... from that time onward": tests of learning are the course's
example. Its advice: deal with it "a priori by using a proper design rather than a posteriori" by an analysis; the
two-step analysis that first tests for carryover and then drops half the data keeps neither its error rate nor its
data. (PSU 12.2)
- Cannot: be used where a treatment changes the unit for good. The condition must be "chronic and stable". (PSU 12,
  overview)

**6.3 Order by itself has an effect.** Effects of the period "are common": the unit grows used to the procedure and
knows more later, whatever it is given. "At a minimum", every treatment appears equally often in every period. (PSU
12.6)

**6.4 Squares that balance.** A design is uniform within periods when each treatment appears equally often in each
period, and uniform within sequences likewise. Then period effects, and sequence effects, are not mixed into the
treatment differences. A Latin square (ABC, BCA, CAB) is uniform both ways with as many sequences as treatments. It
is not balanced for carryover: for that each treatment must follow every other equally often, which for an odd number
of treatments takes two squares (six sequences). (PSU 12.3 to 12.5)

**6.5 Yes-or-no outcomes.** With two treatments on one unit, only the units that did well on one and badly on the
other say anything about the difference. (PSU 12.9)

## 7. Output against the length of what a model reads (as two courses teach it; one lab's experiments)

**7.1 The planted-fact test, and why it flatters.** A long document, one fact placed at some depth, a question whose
answer is that fact: "an extremely simple, bare minimum test" of finding information in a long window. (CMU slide 14)
It "primarily assesses direct lexical matching": question and fact share their words. Models now do it nearly
perfectly at every length, which gives "a potentially misleading picture". (EV, the benchmark)
- Cannot: say anything about a need that does not share its words with what answers it.

**7.2 What was seen to fall with length.** A need that must be met by meaning and not by shared words; an answer that
sits beside similar and wrong ones (the more of them and the longer the input, the worse); a question about one part
of a long history padded with unrelated history (short and to the point did better than the same content inside 120
thousand tokens); even copying a simple text. When a model fails beside similar wrong items, it mostly answers with
confidence from a wrong one and does not say it cannot tell. (EV, experiments 1, 2, 4, 5 and the failure analysis)

**7.3 What did not hold.** No place in the window was reliably better (the often-quoted advantage of the start and
the end did not appear). An orderly document was no easier than a shuffled one. Results were "all over the place" and
depended on the task; no model was best throughout. (EV, experiment 3 and the questions)
- So a result for one kind of task or one model says little about another.

**7.4 The comparison the course recommends.** Run the same examples twice, once with short context that holds only
what bears on them and once with the long, bloated one, and look at what the model missed in the long one. For a
coding agent it names the cause (every tool call and output appended to one history) and one remedy (sub-tasks in
clean windows that return only what matters). (EV, the questions; the example)
- Standing of section 7: course notes of one talk on one lab's experiments, on question answering and copying, with
  the models of 2025; nothing on long coding sessions. It gives the shape of a fair measurement and the kinds of need
  that suffer; it gives no number that carries over.
