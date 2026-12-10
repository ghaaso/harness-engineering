# Part P3 of the kit's final design: accuracy, variants and the loop (D139 to D143)

Written 10 December 2026 by session P3 (Fable, effort max) on `research-tree/build/briefs/KIT-FINAL-STEP4-DESIGN.md`,
section 6, and on the frame (`research-tree/build/units/kit-final/design/FRAME.md`, sections 6 to 8). His words
outrank the brief, the frame and this file.

**Standing. Nothing here is built, run, simulated, tried or tested.** Nothing after kit v1 has run. Every size given
for the kit is a derivation from a law with numbers that are named, or an illustration with assumed inputs; none is a
result.

**How each statement is known.** [opened]: opened by this session at the place named (texts are under
`C:\Users\User\Documents\projects\research-runs\`). [search]: the sentence found by a search at the line named, with at
most two lines around it. [account]: taken from a block of the transfer directory, which this session read whole; the
source was not opened here. [frame]: opened by the frame's session, not by this one. [mine]: this session's own
inference or arithmetic.

**Read for this part.** His words at the three places the brief names. The frame, whole. The four group files of the
part, whole (123 blocks). Of `TRANSFER-FINAL.md`: section 3 for groups 3, 4 and 7, sections 4, 5 and 6 whole. Kit v3's
D116, D117, D119 and D120. Seven blocks of other parts' files whole and an eighth in part (the hand-back names them). The sources at the
places each decision's "Why" marks [opened] or [search].

**Words this part adds** (for the frame's line L2). *Kind of cause*: one of a closed list of reasons an attempt is
wrong. *Row*: the looks a place gets, in their order. *Cover table*: for every look and kind of cause, the share of
faults of that kind the look misses, and beside it the share of sound attempts the look refuses. *Void*: a look's
third outcome, when it did not run or could not decide. *Proof*: a planted fault put through a look to show it alive.
*Mark*: a rejection by a look that is not sound alone. *Class*: what a program says a failure was (carrier, resource,
form, rightness; and at the end worker-side or request-side). *Tier two*: what takes a place the first tries leave.
*Bin*: passing variants of one place that behave alike. *Draw*: one of several views a program can make for one place.

---

## The decisions of this part (their place in the graph of decisions is the frame's section 6)

### D139. The count of looks: a sum over kinds of cause, each look counted only where it is independent of the cause and proved alive

**Depends on.** D125 (the fault share per place that the job's target implies, never traded; every spending marked
needed or optional), D126 (properties 1, 5 and 6), D128 (a place, its kind, its reach), D131 (the whole check and the
naming of a place at fault). Lines assumed: L4, L8, L11, L14, L17. Places settled: 38, 39, 43, 44.

**Alternatives.** (a) Cheap checks in order and three gates, with no count (kit v2). (b) One raw fault share and one
miss share per look; looks bought until the product of the miss shares meets the target; each look tested with planted
faults (kit v3, D116). (c) The layers-of-protection sum of process safety: faults split by kind of cause, a layer
counted against a kind only if it is independent of that kind's cause, every claim listed with its conditions, each
layer worth what its proof tests make it. Strong: it says where accuracy is bound and what a further look has to
give. Weak: it needs shares by kind that nobody has measured, and its own field calls it a method of orders of
magnitude. (d) The proofreading ladder of the cell: like looks in a row, each behind a one-way step. Strong: every
further look multiplies. Weak: only for independent looks, at a pace going to nothing, and every look is paid by the
sound items too. (e) A broad standing layer of many weak looks (the immune field). (f) Each look weighed by its catch
against its harm at one price (the immune field's law of least damage). (g) A flag of risk set per place by a
planning model: two requests or four by the flag. (h) Looks that fall on places at random, with spares, against looks
dealt by a list. (i) A coarse score over all places and the exact method for the few that score high. (j) The
platform's own gates: several hooks on one event.

**Ruled out.** (a): no count, and no way to say what a job's row is worth. (b) as the law: it treats all faults as one
kind and every look as independent of every cause; the field it came from computes otherwise and leaves a layer out of
the term of the cause that layer stands on ("(IE3xIPL2)", the report, line 3387) [opened]; it stays as the special
case of one kind. (d) as the count: with one discrimination only the larger factor counts, "there is no way of
enhancing the discriminatory power of the model by combining the discrimination factors" (lines 357 to 359), and the
least error "is thus achieved in a quasistatic condition", where "the mean step time diverges" (346 to 348) [opened];
its conditions are kept as conditions of the row. (e) as the count: for looks that overlap the block's law saturates
[account: S8b-31, from a partial account]; it is taken as the rule for overlapping looks. (g): the flag is a model's
judgment and the source reports no outcome [account: S3a-18]. (h): where a program can list, a random hand-out costs
about 2.6 times the looks at the sizes worked [account: S6a-14; its text lies behind a partial account and was not
opened]; nothing has to fall at random here. (j): "When an event fires, its matching hooks run in parallel", so there
is no order among them, and "when a hook fails or times out, Claude Code still carries out the action" unless it is
set otherwise (the hooks page, lines 411 and 942) [opened]. (c), (f) and (i) are not ruled out: they are the choice.

**Choice.** (c) is the law of the count, (i) the way it is applied over many places, the second strength of (f) the
rule for stopping, the conditions of (d) the conditions under which a look counts. Fixed:
1. *Kinds of cause.* A closed list for every job. Form: the answer is not in form, does not parse, or writes outside
   its own text. Name: it uses a name that is in neither the map nor the given text. Template: it breaks an entry.
   Slip: the place's own logic breaks a rule that some test holds. Reading: the change does not do what the request
   asks, and breaks no rule. Border: right alone, wrong joined. View: wrong for want of text the worker was not
   given. A fault that fits none adds a kind for that job.
2. *The cover table.* One cell for every look and kind: the share of faults of that kind the look misses, with how the
   cell is known. By construction: a program's check misses nothing of what it tests and everything else. Measured:
   by proofs (point 6). Not known: counted as 1. A cell is struck out, whatever its number, when the look stands on
   that kind's cause: a look given the writer's view, against the kind view; a look that takes its notion of right
   from the writer's reading or from a text the writer wrote, against the kind reading; a check made from a template
   entry, against a wrong entry. A second column holds the share of sound attempts the look refuses.
3. *The count.* For a kind of place and a model, the fault share that lands is the sum, over the kinds, of the raw
   share of that kind times the product of its cells that are not struck out. It has to be at most the job's allowed
   share of faulty jobs over its number of places (D125). Looks are added to the largest term first; what a further
   look has to give is that term over its part of the target. A row that cannot meet the target with looks that may
   be claimed is reported before the width starts (to D137), with the kind that binds.
4. *The row, by position.* Before sending, a program tests the request itself (its texts exist at their versions, its
   names resolve, the form of its answer can be met): no tokens. At the answer, the checks of form (L8), in
   milliseconds and without a slot: they cover form, name and template in full, and the count of names caught here is
   the job's measure of made-up names. In a slot: the build or type check where the codebase has one, then the tests
   that reach the place. Then, where the count asks for it, a look by a model (D140). At the end of the generation the
   whole check, and for the job one look at the assembled change against the request (D140). Every look only
   rejects; what it rejects is thrown away whole (D141).
5. *Order.* By cost, and by what an early rejection saves. A look that costs tokens runs beside the slot checks only
   as optional spending (the switch "looks at once"): its price is the tokens of looks spent on attempts the slot
   checks then reject, its gain the shorter of the two times on that place's path.
6. *What a look is worth.* Its cell is its miss share while alive, plus half its rate of going dead times the
   interval between its proofs. A proof is a planted fault of a claimed kind put through the look. A program makes it
   from an accepted change (a dropped hunk, a changed constant, a call moved to another name, another place's change
   offered as this one's), and it carries a tag that the landing refuses. Proofs come at two to five times the rate
   at which real faults of the look's rarest claimed kind reach it; a real catch is a proof for its kind. A look with
   no proof inside its interval counts as absent for that kind. Proofs of program looks cost slots; proofs of a
   model's look cost requests and are needed spending wherever that look is counted.
7. *Three outcomes.* Pass, fail and void. A void is never read as either of the others. A place carries a hold from
   the moment the cut makes it; the hold is lifted only by a pass from every look of its row. The row is one program
   of the kit; no look is a hook of the platform.
8. *Hand-out.* A program deals every look of a row to every place by a list.
9. *Over many places.* Every place gets a coarse score from what a program reads off the map: its kind, how many
   places read its outward text, whether a test reaches it, new text or changed text. Low scorers get the programs of
   the row and the whole check; for high scorers the sum is computed with the looks by a model. A job of ten places
   or fewer gets the sum for every place. A place that would need three looks by a model goes back to D128 as a sign
   that the place itself is wrong: to be cut finer, or its border written into the template.
10. *Looks that overlap.* Two looks by one model on one view count as one; two criteria asked in one look count as the
    stronger alone. Each stays so until the joint table of measurement 42 says otherwise.
11. *What the whole check reads.* Not one bit. For every place: which tests reach it and, of those, which ran, passed
    and failed; the places no test reaches, for which the whole check's cell is 1; tests that fail without cause, set
    aside by a rule and counted. Its cells by kind are handed to D131 (L9).
Parameters that a measurement sets: the raw shares by kind, the cells, the refusal column, the proof interval, the
weights of the coarse score. Optional spending: "looks at once". A look beyond what the count needs is not bought.

**Why.** Mechanism 1, the sum over causes. Law: "Likelihood =
CM1xCM2xCM3xCM4x{(IE1xIPL1xIPL2)+(IE2xIPL1xIPL2)+(IE3xIPL2)}" (the report, line 3387): the third cause is the gauge's
own failure, so the layer built on that gauge is absent from its term. Two alarms "activated from the same ATG" have
"a common mode of failure" and count once (lines 3324 to 3325). A layer is "independent of the initiating event or the
action of any other layer", and its "effectiveness and independence ... must be auditable" (3494 to 3497). What a
further layer must give is "(Intermediate Event Likelihood)/(Mitigated Event Likelihood)", after the process is
"completed for all Initiating Events" (the paper, lines 327 to 334) [opened]. Condition: causes that can be told
apart, and layers whose independence can be shown. The first is the problem's (whether a failed attempt's kind can be
told at all); the second is a choice (the list, the striking-out). Size in its field: 5.1 in ten million a year for
the worked tank, from three causes and two layers (line 3389); "a simplified way of considering likelihood", which
near the criterion needs "a more rigorous assessment" (3382 to 3385) [opened]. Size in the kit [mine; an illustration
with assumed inputs, not a result]: 100 places and 5 % of jobs allowed a fault give 0.0005 a place. Take raw shares,
among attempts that are in form, of 0.08 for slip, 0.10 for reading and 0.02 for border. The tests that reach the
place miss 0.1 of the slips and, having been written before the request, all of the reading kind; the whole check
misses half of the slips left and 0.2 of the border faults. The sum is 0.08 × 0.1 × 0.5 + 0.10 + 0.02 × 0.2 = 0.108,
and 93 % of it is the reading kind. One look by a model that misses 0.3 of each kind brings it to 0.0012 + 0.03 +
0.0012 = 0.032: still 65 times the target, still 93 % reading. So the kind with no program behind it binds the whole
row; more looks of one sort do not move it (point 10); and the lever left is the raw share itself, which is what the
template settles once for all places and what a check made from the request tests (D140). Missing: the raw shares by
kind (measurement 40, split by kind); the cells and the refusal column (42); the share of places no test reaches (27).

Mechanism 2, a layer is worth its testing. Law: failure on demand is about the failure rate times the proof-test
interval over two, "provided the function can be proof-tested at a frequency that is greater than the demand rate";
"the test frequency, 1/T, should be at least 2 and preferably [at least] 5 times the demand frequency". A function
met 25 times a year is by those demands proved against a hazard met once in ten years: "The high demands effectively
proof-test the function against the low demand rate hazard", four in ten thousand; "So what is the SIL achieved by
the function? Clearly it is not unique" (the paper, lines 93 to 119) [opened]. Condition: proofs more frequent than
demands of the rare kind, and end to end; a choice. In the kit [mine]: a look's worth is stated per kind. A look that
catches faults of form in every wave is by that proved against form and against nothing else; against the reading
kind it is worth what planted reading faults show. Missing: how often each look goes dead unseen (42).

Mechanism 3, what a row of looks can reach. Copying gains fidelity "by inserting a strongly irreversible step in the
process" (lines 31 to 33); with one driven cycle "the minimum achievable error rate equals the square of that
obtained by" the plain scheme (492 to 494); and "when the number of cycles increases, both the mean step time and the
dissipation per step increase, for equal values of the discrimination constants and error rate" (543 to 545)
[opened]. Condition: a one-way step between looks (a choice: what is rejected is thrown away and never mended); looks
that act by throwing out (holds); looks independent of each other (not known between a model's looks). In the kit:
the product of point 3 is a floor. The faults found after landing say how far above it the kit runs, and every look
added is paid by sound attempts too, which is why the row stops at the target.

Mechanism 4, the gate before the step that copies a fault. A cell passes a checkpoint only when every condition
holds, and one missing condition stops it "even if all other conditions are perfect"; the gate stands before copying
because "replication is when any preexisting errors in DNA become permanent mutations"; the damage sensor "is
constantly translated and then immediately degraded", and it holds by that destruction being stopped; the hold
proteins on each chromosome "will remain there until microtubules are properly attached to the kinetochores of both
sister chromatids" (the checkpoints page, lines 135, 137, 207, 229) [opened]. Condition: a sensor per condition; one
sensor is one point of failure. In the kit: the hold that rests closed and is put on when the place is made (point
7), where the platform's own gates rest open.

Mechanism 5, what the base's tests see. "Build errors often pinpoint the location where an error is detected, but
they may not necessarily coincide with the actual required fix location"; repair by the build alone left "a
substantial number of blocks (69 and 101, respectively)" unedited on two repositories (the paper, lines 1113 to
1127) [opened]. In the kit: the cells of the base's tests and of the whole check against the reading kind are 1,
unless a check was made from the request.

The refusal column and the order of adding. A look that refuses sound work loads the loop as a fault does [mine: the
loop's load is conservation of flow, D143], and in one field a model's critique of its own kind made results worse
because it could not recognise a right answer (D140, mechanism 2). The block with the full law (a look is applied
while the faulty over the sound exceeds its harm over its catch, at one price) comes from a partial account
[account: S8b-39]. Here it sets only the order in which looks are added: by tokens plus refusal share times the cost
of a remake, over the logarithm of one over the cell. D125 already says where the row stops.

What speaks against the choice. It is a method of orders of magnitude applied to shares nobody has measured: until
measurements 40 and 42 the table holds little but 1 and "by construction". Where no program can test a kind, the
field of sound critics gives a model's look no soundness at all (D140). The exact method cost five times the coarse
one per item in its own field [account: S6b-35], hence point 9. One large fault at one place hardly moves a measure
taken over a whole job [account: S7-17, a block of P5's file read whole], hence point 11.

What repeats v3, with the law that puts it there: looks cheapest first (cost, and mechanism 3); planted faults at two
to five times (mechanism 2); discard, never mend (mechanism 3). New against v3: the sum by kind and the striking-out;
the refusal column; three outcomes and the hold that rests closed; the coarse score; the whole check read per place;
the row as one program; and what the illustration shows, that the reading kind binds.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/pslg-fuel-storage-lopa/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/icheme-xviii-23-pfd/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/arxiv-1504.02494-proofreading-thermodynamics/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/libretexts-dalton-young-8-01-checkpoints/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/codeplan/paper.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/hooks.md` ;
record: `research-tree/build/units/kit-final/transfer/GROUP-03.md` ;
the blocks S1-19, S2-13, S2-14, S3a-13, S3b-54, S6a-14, S6b-35, S8b-5, S8b-31, S8b-39 and S7-17 as accounts: if
S6b-35 is wrong the sum is computed for every place, at the cost of a program's time; if S8b-31 is wrong, looks that
overlap are still counted once, on D140's figures; if S8b-39 is wrong the order of adding is by tokens alone; if
S6a-14 is wrong nothing changes, since a program lists; if S3b-54 is wrong the three outcomes stand on mechanism 4
and on the hooks page; if S1-19 is wrong the tests of a place are those the map's edges name (L8);
assumption: a program, or a look by a model, can put a failed attempt into one kind often enough for the table to be
filled; assumption: a look meets a planted fault as it meets a real one of the same kind.

**Refuted if.** The kinds cannot be told apart on real failures, so that the table stays empty; or the sum with
measured cells is off from the faults found after the hand-back by more than a factor of ten on most kinds of place;
or the coarse score picks the places where later faults fall no better than chance; or planted faults are caught at
a clearly different rate from real ones of the same kind; or on most codebases no row that may be claimed meets the
target at a charge under a session's (then the quality limit of D125 binds, and the answer is not more looks).

### D140. A look by a model is a layer only for a named kind of cause, proved and capped; the base's tests go to the writer, a check made from the request does not

**Depends on.** D133 (the form that carries a look), D134 (what a view is made of), D137 (which model), D139 (the
cover table, the row, proofs). Lines assumed: L11, L12, L14. Places settled: 10, 41.

**Alternatives.** (a) Never a gate: only programs reject (kit v2; the field of sound critics). Strong: what passes is
sound as far as the checks go. Weak: the reading kind has no program behind it. (b) One look by a model that sees the
request, the template and the change and nothing of the writer, on another model where there is one, counted at its
measured share (kit v3). (c) A critic of the writer's own model on the writer's own record, whose reply mends or
replaces the work (three published codes). (d) The platform's gate by a model: one call on the event's input, or a
subagent with tools. (e) An ensemble's share of agreement as confidence, a second check of another kind behind it, a
person when the fit is poor (the self-driving laboratory). (f) The layer made of an alarm and a person, as process
safety counts it: credit only if independent of the cause, with time to act and one simple action; a ceiling on the
claim; two who are not fully independent counted far below two. (g) For the piece's own check: in the worker's hands
while it works, or kept out of the writer's sight.

**Ruled out.** (c): the same model on the same record, with a reply that mends, is by D139's conditions a second
writer and not a look [account: S3b-35]; and "the strategy of LLMs self-critiquing their solutions does not improve
over the baseline ... the performance is in fact worse because the system can't recognize a correct coloring and thus
merrily passes over fortuitously correct colorings" (lines 166 to 170) [opened]. (d): a gate that times out gives no
decision and the action passes, and at a worker's finish its input is the worker's own last message [account: S4a-29;
the page's rule on failing gates, line 942, opened]; a look of the kit is a request that the kit's program sends and
reads. (e) as the form: its members differ by construction, where samples of one hosted model differ by sampling
alone, and whether agreement goes with being right for code is not known [account: S5b-21]; its second layer of
another kind is kept. (a) is not ruled out by any text: it is what the kit falls back to, for a kind of place,
whenever a model's look fails its proofs.

**Choice.** (f), inside the limit of (a), with (g) split by what a check is.
1. *When.* A look by a model is bought only where D139's count asks for it, and for one kind of cause that no program
   covers at that place: the reading kind; the slip kind where no test reaches the place. Where a program can test, a
   program does.
2. *Form.* One request with no tools, sent and read by the kit's program. It is given: the person's words for the job,
   or the template entries that bear on the place; the place's text before and after; the texts of its view, by
   another draw than the writer's where the count needs the look independent of the view. It is never given: the
   writer's reasoning, any statement of the writer about its work, any other look's verdict.
3. *One question.* "Name a requirement of these words that this change does not meet, with the sentence and the lines;
   or answer none." One kind a look. A program tests that the sentence and the lines cited stand word for word in
   what was given; a verdict that cites what is not there is void.
4. *It only rejects.* Its answer has no field for a change.
5. *Another maker.* Where the count needs the look independent of the writer's blind spots, it runs on another model
   than the writer's, on a prefix of its own (L12, L14).
6. *What it counts for.* Nothing before its proofs. After them, its measured miss share for that kind, never claimed
   under 1 in 10; and under 1 in 100 never. A second look by the same model on the same view is not bought: it
   counts as one (D139, point 10).
7. *Its refusals.* Its refusal share is measured by passing changes that the whole check accepted through it. A
   rejection of an attempt that passed every program is a failed try (D141), once. A second such rejection, on the
   remake, does not send the place round again: writer and look disagree about the request, and the place leaves the
   loop as request-side (D141). A model's look can stop an attempt; it cannot by itself fail a place.
8. *The job's look.* One such look at the assembled change against the person's words before the hand-back, proved by
   leaving one place's change out and asking again.
9. *No look, no claim.* A place whose binding kind has neither a program nor a proved look is not counted as covered.
   It is named in the job's report, and where the job's target needs that cover the place goes by D132's lane, as
   work whose worth nothing on the handing side can judge.
10. *The piece's own check.* A check that tests a rule (the checks of form, the build, the base's tests that reach the
    place) is given to the writer as text wherever D134's view admits it, and its verdict is given to a remake (D141).
    A check that stands for more than it tests (a test made from the request for the new behaviour, a failing case
    that has to turn) is kept out of every writer's view; the writer gets the template entry that states what must
    hold.
Parameters: the miss and refusal shares; the proof interval; whether another model is unlike enough (measurement 42).
Optional spending: none; where the count does not need the look it is not bought.

**Why.** Mechanism 1, what may be claimed for a person behind an alarm. "credit can be taken for alarms to reduce the
probability of the Impact Event up to a RRF of 10", provided the alarm is "independent of the BPCS", with "sufficient
time for an operator to respond, and an effective action to take" (the paper, lines 317 to 319). The worked site
claims 0.1 for gauge, alarm and operator together, and 0.01 only where "The alarm response actions are simple, no
diagnosis is required by the operators before taking action, and there is always more than one operator"; it notes
that two layers which both rest on operators give no "diversity of response" (the report, lines 3329 to 3351). "a
figure of 10-1 is assumed for the probability of an operator failing to take correct action on demand", and a better
one only with "exceptional care ... monitored and reviewed" (the guidance, lines 173 to 177), to a floor the block
gives as 1 in 100 [account: S6b-30, for the floor]. From the handbook the report cites: "1 in 10 000 for a single
panel operator; 1 in 100 000 for two independent panel operators; 6 in 100 000 for two panel operators without
complete independence" (lines 3552 to 3554) [opened]. Law [mine, from those three figures]: full independence bought
a factor of 10, partial dependence a factor of 1.7. Condition: people and hardware. Whether a model's looks stand in
these ratios is not known (measurement 42). So in the kit the figures are ceilings on what may be claimed and not
sizes: points 3 (one simple question, one action), 5 and 6.

Mechanism 2, where soundness comes from. "LLMs cannot take on the role of hard critics with soundness guarantees";
"the soundness of the LLM-modulo framework is inherited from the soundness of the correctness (hard) critics" (lines
300 to 313) [opened]. Condition: a position paper; its cases are planning problems and puzzles of the authors' own
studies. In the kit: points 1 and 7. Nothing a model's look says makes a place sound.

Mechanism 3, a judge that knows the outcome. A group told nothing put an outcome at 33.8 %; a group told it had
happened put it at 57.2 %; over 2,188 estimates knowledge of the outcome "approximately doubles the perceived
probability of that outcome" (lines 7272 to 7285) [opened]. Experts agreed with a model's findings about ten points
more often when its reasoning was shown [account: S5a-54, from a partial account; a block of P5's file, read whole].
Condition: people. In the kit the remedy is a choice that costs nothing: the look is not told (point 2). Whether it
matters for a model is measurement 42.

Mechanism 4, redundancy and diversity do different work. "Diversity of elements is not effective for protection
against random hardware faults, but is useful in defence against common mode failures"; "redundant (non-diverse),
cross monitored control processors are extremely vulnerable to common mode failure" (the guidance, lines 491 to 493,
775 to 776) [opened]. Of four unlike proposers in a planning service: "Each model may exhibit distinct strengths and
failure modes not reflected in their quantitative performance on standard benchmark tasks" (lines 248 to 250)
[opened]. In the kit: the same look again is for chance misses; another model and another draw are for blind spots
(point 5).

Mechanism 5, the check in the writer's hands. With "The tests that define "done" for your requirement(s) ... you can
run them at any time", the tests being "excluded from your submission", one agent passed 98 where it had passed 62,
and two agents side by side 38 where they had passed 16 (listing 7, lines 2907 to 2911; the table's row, line 2449)
[opened], at about three quarters of the tokens [account: S3a-9, for the cost and for which column is which].
Condition there: the agent ran the tests itself, and the tests that scored it were the ones it saw. Where a
self-changing agent could reach its scorer it removed the measurement: "objective hacking ... occurs more frequently
when these functions are not hidden" (lines 5395 to 5397) [search]. In the kit [mine]: a program's check of a rule
covers what it tests whether or not the writer saw it, because a worker only proposes and cannot touch a check (D126,
property 6); so showing it costs no cell of the table and raises the pass share on it. What a writer can still do is
fit itself to a sample; so a check that stands for more than it tests is hidden. The 98 beside the 38 marks the
limit: a piece's own check does nothing for the border kind.

Mechanism 6, how far a model judge agrees with people. A judge given definitions and examples reached a recall of
0.77 and a precision of 0.833 on kinds of failure in traces (line 268) [search; which figure is which from the block
S3a-15]; one added check of the objective went with "max improvements of 15.6%" (line 360) [search]. Sizes of another
task; none is carried.

Size in the kit [mine, by L11, with assumed inputs]: a look with a prefix of 5 K of its own, a tail of 4 K (the place
before and after) and an answer of 0.3 K is charged r × 5 K + 4 K + 1.5 K: about 5.6 K to 6 K fresh-input tokens of
its model, thinking apart. A write of the same place (a prefix of 20 K, a tail of 4 K, an answer of 2 K) is 14.2 K
to 16 K. On the writer's own model a look is about two fifths of a write; on a model at 0.15 to 0.51 of that weight,
a twentieth to a fifth. In time it is one request on the place's path, or none where "looks at once" is on.

What speaks against the choice. The field of mechanism 2 would have no such look at all, and the three published
codes that have one get no layer from it. A check of new behaviour written by a model was right for 44 % of 213 in
one study [account: S1-49], so the hidden check of point 10 refuses sound work often and enters the table with its
refusal share. Tiers of one vendor may share their blind spots: not known.

What repeats v3: the look blind to the writer and on another model (mechanisms 3 and 4). New: one kind and one
question a look; cited evidence tested by a program; the cap on the claim; the rule that a model's look cannot fail a
place alone; the split of the piece's own check by what a check is.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/llmmodulo/paper.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/parallact/2611.00314.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/D/text/heuer-pia.l.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/mast-why-fail/2503.13657.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/dgm/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/hse-comah-control-systems/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/pslg-fuel-storage-lopa/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/icheme-xviii-23-pfd/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/plan-askcos/squeezed.txt` ;
the blocks S3a-9, S3a-14, S3a-15, S3b-35, S4a-27, S4a-29, S5a-41, S5a-54, S5b-21, S6b-30, S6b-40 and S1-49 as
accounts: if S3a-9's costs are wrong, showing the base's tests still rests on the pass shares opened; if S5a-54 is
wrong, keeping the writer's reasoning from a look rests on mechanism 3 alone; if S6b-30's floor is wrong only the
lowest claim changes; if S3b-35 is wrong, alternative (c) is ruled out by the opened sentence alone;
assumption: a model's look misses clearly less than everything among reading faults; assumption: another tier of one
vendor errs unlike enough to count as another maker.

**Refuted if.** Proofs show a model's look missing nine in ten planted reading faults on our kinds of place; or its
refusal share is so high that more sound attempts than faulty ones are sent round; or a look given the writer's
reasoning misses no more than one given nothing; or, with the base's tests in the writer's view, the faults found
after the hand-back per landed place are higher than with them withheld; or another tier misses the same planted
faults as the writer's tier does.

### D141. A place that fails: the cause first, told by a program; few tries, counted on the place; a fresh remake told the verdict; a named hand-back

**Depends on.** D126 (property 1: three forms of answer), D133, D139 (the row, the kinds, void), D140 (a model's
rejection). Lines assumed: L7, L14, L17. Places settled: 4, 34, 46.

**Alternatives.** (a) Back to the same worker in the same window, for a computed number of passes (kit v2; the
platform's own loop). (b) Thrown away whole, made again once with the failing output in the tail, then a stronger
model (kit v3). (c) The laboratories' ladder: counted retries with growing waits, the failure charged to the right
party, a changed form at the second try, then a held state. (d) Handlers keyed on the failure: a restart only when a
handler knows it. (e) Loops inside loops, with an advising model that picks among five actions and a replanner above
it. (f) Selection by few tries inside a fixed lifetime (the germinal centre). (g) Triage by a counted mark that can
be taken off: several marks before destruction (the cell's control of its proteins). (h) A second tier that takes a
stuck item apart in part and lets it try again; a cheap first line that holds and cannot finish. (i) Ten to fifteen
rounds against a sound critic. (j) Rounds of near variants on copies. (k) The valid part kept and only the rest
asked for. (l) No second run where the same inputs have already failed.

**Ruled out.** (a): each pass re-reads a window that now holds the wrong text (R1), and the platform bounds only
refusals with no tool call between them [account: S4a-30]; a worker of one request has no window to go back to. (e):
an architecture text with no measured outcome, whose deciding steps are a model's [account: S3a-16]. (i): its field's
rounds are against a critic that is sound for the whole problem; a place's row is not, so each further round at a
weak check raises the chance that a wrong attempt gets through (mechanism 1). (l): that the rest of the path is
known from a state holds for what a program does from it and not for a model's next attempt [account: S5b-27]; reuse
is for passed results (L22). (k) for a change: the parts of a change to one place are not independent as the items
of a list are; it is kept for packed requests (D143). The partial undoing of (h), and (j), are not ruled out: they
wait on measurements 47 and 53 (D142 holds (j)).

**Choice.** A program reads the failed attempt's own record and puts the failure into a class; each class has one
rule.
1. *Carrier.* A refusal, a time-out, a limit, an overload: not a try of the place. The controller sends again (D147);
   a model or a prefix on which several unlike places fail is set aside for a time.
2. *Resource.* The answer was cut at its cap, or the tail did not fit: never the same request again. The place is cut
   finer by D128's rule, or the request carries fewer places (D143). One such step a place.
3. *Form.* A check of form failed: one more request, told exactly what the program found (the rule, the name that
   does not exist). Its answer may be a need. One such step.
4. *Rightness.* A slot check or a look rejected the attempt: it is thrown away whole and the place is made again by a
   fresh request. The remake is given the verdict (which check, its message, cut to a set length) and nothing of the
   thrown attempt. The tries of rightness for a kind of place are computed from mechanism 1 once its two shares are
   measured; until then, two.
5. *The count is on the place.* A program keeps it, by class, and carries it to whatever is cut from the place; no
   worker sees it.
6. *Leaving the loop.* A place out of tries leaves by what its failures show. Worker-side (its tries failed unlike
   checks, or the kind's pass share on this model is low): tier two, which is the stronger model (D137) or unlike
   variants (D142). Request-side (its tries failed alike on one check or one entry; or other places on the same entry
   fail alike; or a model's look twice rejected what every program passed): not tried again. It goes back to what
   made it, as a need for the template (D130), as a place not yet named (D127), or to the person, and it waits in a
   named state that a program keeps, spending nothing. "Alike" is tested by a hash of the check's name and message.
7. *A mark is not a verdict.* A rejection by a look that is not sound alone (a model's look, a test known to fail
   without cause) counts as a try and as a mark. A place is classed request-side on two marks, never on one, and a
   mark is struck when a sound check later passes.
8. *The hand-back.* A worker answers in one of three forms (D126). A need names what is missing so that a program can
   test it: a symbol, a file, a key of the template. A true need is not a try and costs the place a wave (L7). A need
   for something that stood in the given text is a failed try of form. A second need for text from one place sends
   it to D132's lane. For every kind the report gives two measures: places landed right over all places, and over
   places landed.
9. *Where the pressure comes from.* From the limit on tries and, among variants, from the comparison of those present
   (D142). The tries of a kind are fixed before the width starts: no rule tightens them as the job's budget runs
   down, and check slots are never made scarce on purpose.
Parameters: the tries of rightness per kind; the length a verdict is cut to; the share of places tier two takes.
Optional spending: none; tier two is needed spending for a place the target needs.

**Why.** Mechanism 1, few tries select. "Any mechanism that limits the total number of encounters will lower the
probability of a successful interaction within a CC lifetime and will favour higher affinity clones because they
have a higher chance of binding successfully in an early attempt"; good candidates "will bind with high probability
on their first or second trial"; making every try harder is the weaker lever, since it "also strongly reduces the
selection probability for high affinity clones" (lines 433 to 435, 449 to 455) [opened]. Condition there: a
simulation; a candidate whose quality stays the same over its tries; death as the default. In the kit a remake is a
fresh draw, so what stays the same over the tries is the place and what it was given. Law [mine]: let a place stand
on sound inputs with chance 1 − π, and let an attempt pass the row with chance a on sound inputs and b on unsound
ones. The odds that a place passing at its i-th try stands on unsound inputs are π/(1 − π) × b/a × ((1 − b)/(1 −
a))^(i − 1); the odds that a place failing n tries does are π/(1 − π) × ((1 − b)/(1 − a))^n. Size, an illustration
with a = 0.8, b = 0.2 and π = 0.1, all assumed: a passer stands on unsound inputs with chance 0.03 at the first try,
0.10 at the second, 0.31 at the third and 0.88 at the fifth; a place that failed twice does with chance 0.64, three
times with 0.88. So tries sort places as well as attempts: late passers are the suspect ones, and a place that fails
twice is more likely wrongly made than unlucky. The count of tries is the largest i at which a passer's chance of
unsound inputs, times what the later looks miss, still meets the place's target. Missing: a, b and π (measurement 40,
"the gap between attempts made on a right and on a wrong understanding"; measurement 22, faults found later by the
number of tries).

Mechanism 2, a mended product cannot be shown equal to a fresh one. In a build system "the invalidation of a node is
an all-or-nothing affair: when a dependency changes, the dependent node is always rebuilt from scratch, even if a
better algorithm would exist that would mutate the old value"; the reasons given are "limited performance gains" and
the "Difficulty to validate that the result of the mutation is the same as that of a clean rebuild would be" (lines
126 to 144) [opened]. Condition: the unit is small enough that making it again is cheap; a place is (L4), an island
is not (D132). People shown an example repeated its features "even when participants received instructions to avoid
repeating particular features" [frame]; people, not models. Against both stand three searches over agent designs
that each ended on retries shown the earlier attempts with their test results [account: S3a-40]. So "nothing of the
thrown attempt" in point 4 is the branch built first, and measurement 47 (a remake shown the failed attempt against
one shown nothing) decides it.

Mechanism 3, failures sorted by the part they implicate. Of 17 targets a laboratory could not make, "Some failure
modes result from inaccuracies in the computed stability of the target and therefore cannot be addressed by
modifications to the experimental procedures": "computational barriers (green, three targets)" beside the
experimental ones (lines 263 to 265, 280 to 282, 311 to 313) [opened]. And from the platform's own page: "When
several threads come back having assumed something wrong, worked around missing access, or stopped with "blocked",
the cause is usually the same gap in the project's setup rather than a problem with each task" (line 563) [opened].
Law: retries reach worker-side failures only; the request-side share is a floor under what any number of tries
leaves. Condition: the class can be told from the failed attempt's record. A check says where a rule broke and not
where the change belongs (D139, mechanism 5), so the test of "alike" is a program's and its errors are to be counted
(measurement 20). Size there: 3 of 17, 18 % [mine].

Mechanism 4, tiers sized by what the cheaper one leaves, and a mark that can be taken off. Chains that "fail to fold
efficiently through Hsp70-associated cycling are often handed off to chaperonins", which serve "approximately 10% of
newly synthesized cytosolic proteins"; a cheap holder cannot finish: release "does not occur spontaneously" (lines
128 to 131, 140 to 142, 161) [opened]. "A chain containing four or more ubiquitin moieties is often necessary" before
destruction, and "ubiquitination is reversible" (lines 902 to 916) [opened]. In the kit [mine]: with two tries and a
pass share q, a share (1 − q)^2 of the places reaches tier two: 4 % at 0.8, 16 % at 0.6; the cell's tenth is a q of
about 0.68. If one mark is false with chance f, two marks from unlike looks are both false with chance f^2 where
they err apart. Missing: the share tier one leaves (47); the share of marks that are false (42).

Mechanism 5, a named state outside the round, entered before the costly phase. A cell whose conditions do not hold
"remains in G 1", or leaves the cycle for a state entered "for short periods of time until replacement cells are
required"; that cells stall after copying is "considered exceedingly rare" (lines 143 to 145, 152) [opened]. In the
kit: a request-side place waits before any further write is spent on it.

Mechanism 6, a hand-back with a worth. One environment's reward: correct answer 1, incorrect answer −1, unsure
answer 0.1 (the table, lines 1219 to 1223; its cells are interleaved in the copy) [opened]. Law [mine]: under that
table answering is worth more than handing back only above a chance of 0.55 of being right. Condition: learned there
by training. The kit trains nothing (D126, property 7), so the table acts through what a program counts (point 8),
and whether a hosted model's need goes with its being wrong is measurement 48. One system with the right to refuse
did 66 % right, handed back 21.9 % and did 11.6 % wrong [account: S5a-50, from a partial account].

The rule for carriers, the lighter path at a second attempt, the one further request for a fault of form and the
default of no restart for a failure no handler knows come from blocks whose places this session did not open
[account: S2-30, S5a-19, S3b-10, S3b-42, S3b-27].

Size of the loop [mine]: with n tries and a share f failing each, a place takes (1 − f^n)/(1 − f) requests: 1.3 at
f = 0.3 and 1.5 at f = 0.5 for two tries, against 1.43 and 2 with no limit.

What speaks against the choice. Against a checker that is sound for the whole problem, many rounds won (82 % within
15) [account: S1-48]: where a job brings such a check for a place, b of mechanism 1 is near nothing and the computed
tries rise by the same law. The class is told by a program from the names of checks; a wrong class sends a
worker-side place to the person.

What repeats v3: discard and a fresh start (mechanism 2); the stronger model after the tries (mechanism 4). New:
classes with separate counts; the remake told the verdict only; request-side places not tried again; the hand-back
counted; tries computed from two measured shares.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/arxiv-qbio-0611046-gc-selection/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t3-skyframe/skyframe-content.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/lab-a-lab/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/claude-projects.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/mdpi-2025-catalyzing-protein-folding/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/mdpi-2024-heat-shock-response/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/libretexts-dalton-young-8-01-checkpoints/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/ai-aviary/text.txt` ;
record: `research-tree/build/units/kit-final/transfer/GROUP-07.md` ;
the blocks S2-30, S5a-19, S3b-10, S3b-27, S3b-42, S3b-40, S3b-53, S4b-30, S5a-50, S5b-23, S6a-24, S6b-46, S8a-25,
S3a-56 and S3a-40 as accounts: if S3b-42 is wrong the one further request for a fault of form becomes a number that
measurement 37 sets; if S3b-27 is wrong, request-side places are still not retried, on mechanism 3; if S2-30 and
S5a-19 are wrong a carrier's failure is still no try of the place, since a check's verdict and a transport error can
be told apart by a program; if S5a-50 is wrong the kit has no measured case of a hand-back at all and point 8 stands
as a form to be measured; if S6a-24 is wrong point 9 falls and nothing else;
assumption: a worker told it may answer with a need does so, and does not guess; assumption: the name and message of
a failing check tell like failures from unlike ones.

**Refuted if.** Faults found later do not rise with the try at which a place passed (then tries only cost, and the
limit goes where cost puts it); or a remake shown the failed attempt passes clearly more often with no more faults
later (then point 4 turns round); or the class a program gives disagrees with the cause found by hand in most
failures; or needs are rare while the check of names catches made-up names often (workers guess and do not ask).

### D142. Variants: two unlike makers where the pass share is low, chosen by the row and by agreement, the others kept as spares

**Depends on.** D133, D135 (the area's prefix), D137 (the tiers), D139 (the row), D141 (tries, tier two). Lines
assumed: L9, L11, L12, L14, L17. Places settled: 1, 30, 31, 32, 33.

**Alternatives.** (a) Excess only on idle slots; the first that passes kept, the others stopped (kit v2). (b) M from
the pass share, so that 1 − (1 − q)^M reaches the wanted chance; made different by model, stated approach and
examples; among passers the fewest lines changed; the passing others kept (kit v3). (c) Many samples, filtered by
tests, the most frequent passer chosen (a published repair system: four sets of locations times ten patches). (d) The
selection cycle of the germinal centre at full strength: rounds, a low bar, descendants by a graded score, pools kept
apart, most winners round again. (e) A deciding process that picks each next attempt from all results so far, under
a budget. (f) A scarce second judge that takes the best of those present at a deadline; a tournament by pairs. (g)
Variants as forks of one conversation. (h) Each variant over a view drawn anew. (i) A vote where no check runs. (j)
The loser's material moved into the winner.

**Ruled out.** (a): stopping passers throws spares away. The count of (b): M attempts of one maker are worth far fewer
independent tries (mechanism 2), so M from q alone buys too many. The count of (c), for the same reason: "the
performance plateaus at around 40 samples ... later samples may be ignored" (lines 956 to 967) [opened]; its selector
is kept. (e): a place has two or three variants, so inside a place there is no search to steer [account: S2-17]; the
choice between places is the controller's. (f) as scarcity: the field's judges are one to a hundred candidates or
more (lines 576 to 584) [opened], and a place has too few; its rule of comparing those present is kept. A judging
model among passers: where a check runs the check ranks [account: S5a-28]. (g): a fork runs on the session's own
model and cannot be an unlike maker [account: S4a-2]; what carries a worker is D133's. (i): a vote "requires some
natural binning of responses" and "plateaus more quickly than oracle verification" (lines 300 to 302) [opened]: no
check, no selection. (j): it undoes the independence that spares and later looks need [account: S8a-15]. (d) is not
ruled out: it needs checks that grade and a smooth landscape, neither measured for code; it is the other branch for
hard places, behind measurement 53.

**Choice.**
1. *Whether.* Variants are optional spending, with a switch per area. M is 1 for a kind of place whose first attempts
   mostly pass. Where the pass share is low and the budget is slack, M is 2; it is 3 only where a third unlike maker
   has a measured worth.
2. *Unlike by maker and by view.* The second variant runs on another model (D137 says which; the weaker tier where
   its pass share for the kind is near) and so, since a cache holds one model's text only, on a prefix of its own;
   that prefix is another draw of the view (D134). A second sample of the same model on the same prefix is used only
   where measurement 41 shows it worth its price for that kind.
3. *At once, then in turn.* The M of the first wave start together. A place that fails its tries gets its tier-two
   attempt chosen from what the failures showed (D141). Nothing further decides.
4. *Checked in a funnel.* Every variant passes the programs of the row. The look by a model is spent on the one
   kept; if it rejects, the next passing variant is looked at before anything is written again.
5. *Which is kept.* When the first variant has passed its programs, the others that have done so within a margin of
   5 % of the row's time are compared with it. In this order: the higher grade, where the place's checks grade (the
   reaching tests passed; the job's own check); then agreement, by bins that a program makes (equal outcomes on
   every reaching test and an equal hash of the outward text), the larger bin; then the smaller change. No model
   judges among passers.
6. *Spares.* Every other passer is kept, with the hash of its outward text and its bin. When D131 names a place at
   fault after a failed whole check, a spare goes in before anything is written (L9): first one whose outward text
   equals the failed one's and whose bin differs; else another, and then the tests of the places that read it run
   again. Spares are never merged, and whole combinations of variants are never listed: a variant is checked where
   it differs, by its own place's checks.
7. *Hard places.* Until measurement 53 shows that a place's checks grade, and that attempts on the way to a right
   form score above a low bar, a place out of tries goes to tier two and not into rounds.
Parameters: the pass share below which M is 2; the margin; the worth of each pair of makers in independent tries.
Optional spending: all of it.

**Why.** Mechanism 1, the law of waiting. For the first of M independent runs "PM(t) = M k exp(-M k t)", so that
"the folding rate for one of the M simulations in the ensemble to fold is M times faster"; its limit: "no single MD
simulation can fold a protein faster than the time it takes to transit the folding barrier" (lines 230 to 245, 307
to 318) [opened]. Condition: runs that are independent; the field has that from thermal noise, the kit has to make
it. In the kit the unit of waiting is the wave [mine]: a job of n places whose attempts fail with share f needs
about 1 + ln n/ln(1/f) waves; with variants worth M_e independent tries the waves beyond the first are divided by
M_e, and the first wave's writes are multiplied by M. Size, an illustration: n = 100 and q = 0.8 give 3.9 waves;
with M_e = 2, 2.4 waves, for about a hundred more writes. In tries the gain is (1 − (1 − q)^M_e)/q and never above
1/q: at q = 0.9 there is next to nothing to gain.

Mechanism 2, what M of one maker are worth. One proposer's first choice was right 33 to 53 % of the time and one of
its first ten 56 to 85 % [account: S5a-36]: by 1 − (1 − q)^x that is an x of 2.05 and of 2.5 [mine, checked]. In a
laboratory "only 30% of the 353 synthesis recipes tested by the A-Lab produced their targets" (line 190) [opened],
and up to five first recipes made 30 of 57 targets [account: S5b-26]: an x of 2.1 [mine]. Selection loses too: the
system of alternative (c) fixed 96 where "the total number of possible issues that AGENTLESS can solve is 126"
(lines 967 to 971) [opened]. Condition: other fields and other makers; the kit's own figure is measurement 41. Until
then: two, and unlike.

Mechanism 3, unlike inputs and unlike makers. "each different location sets may localize different ground truth
locations and provide different context": kept apart they gave 96 fixes, one greedy set "more than 88" (lines 927
to 934) [opened]. "when multiple models recommend the same precursors, this can be interpreted as a sign of
confidence in that recommendation" (lines 250 to 253) [opened]. For the view: "the error for a given particle may be
split into two parts: a random part which depends on the tree CS, and a systematic part which is independent of the
tree CS. Averaging suppresses the random part ... but has no effect on the systematic part"; "Holding these
quantities fixed provides no benefit"; and repeats are the dear way, since with cost in proportion to the number of
averages the errors fall as its root "at best" (the tree-code paper, lines 165, 1494 to 1496, 2095) [search]. In the
kit: a variant on the writer's own prefix repeats the misses of the view; another draw removes only the part that
belongs to the draw; and by the field's order a wider view comes before repeats (handed to D134 with L13).

Mechanism 4, who wins a race. "The dominant CTL clones began their numerical expansion earlier than subordinate
clones ... a one-day advance in clonal activation causes an 8- to 16-fold difference in cellular abundance" (the
book, lines 3310 to 3313) [search]: the first ready wins, by its start and not by its worth. In a simulation
selection was strongest with few judges and a deadline close above the time a judgment takes: "a small increase in
tapop from 2.1 to 4 hours already reduces affinity maturation to a level comparable to site competition" (lines 600
to 603) [opened]. In the kit all variants start within a second (L17), so "first" is the shorter answer or the
faster model. The margin of point 5 (2.1 against 2 is 5 %) lets those nearly done be compared, at a cost to the
place's time not worth naming. Missing: faults found later for first-passing against later-passing attempts
(measurement 40).

Mechanism 5, a batch first and the dear stage for the failures. "If these literature-inspired recipes fail to
produce >50% yield for their desired targets, the A-Lab continues to experiment ... until the target is obtained as
the majority phase or all synthesis recipes available to the A-Lab are exhausted" (lines 115 to 122) [opened]: point
3.

Size in the kit [mine, by L11, with a prefix of 20 K, a tail of 4 K, an answer of 2 K, r from 0.01 to 0.1 and w =
1.25, thinking apart]: one write is 14.2 K to 16 K fresh-input tokens of its model. A second variant on another
model, its prefix shared by ten such places, is 2.5 K + 0.2 K to 2 K + 14 K: 16.7 K to 18.5 K of that model's
tokens. On a model at 0.15 to 0.51 of the first one's weight that is 2.5 K to 9.4 K, a sixth to two thirds of the
first write; on a model at 2.7 to 5.6 times the weight, three to seven times it. The slot time of the row doubles
with M, and by D143's count the slots are what binds first.

What speaks against the choice. Whether two tiers of one vendor fail unlike is not known; if they fail alike, M_e
is near 1 and the part buys nothing. A spare that changes the outward text costs its readers' checks [account:
S2-16]. The smaller change as the last key has no law behind it: it is a choice, kept because less text is less to
check.

What repeats v3: variants as optional spending, made different on purpose, losers kept (mechanisms 1 and 3). New: M
bounded by what one maker's attempts are worth; the second variant on another model and another draw; the funnel;
agreement before size; the rule that picks a spare; no rounds before a measurement.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/foldingathome-genomeathome/squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/agentless/paper.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/plan-askcos/squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/lab-a-lab/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/ai-aviary/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/barnes2026-treecode2/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/immune/frank2002-book/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/arxiv-qbio-0611046-gc-selection/text.squeezed.txt` ;
record: `research-tree/build/units/kit-final/transfer/GROUP-04.md` ;
the blocks S2-16, S2-17, S4a-2, S5a-27, S5a-28, S5a-36 (its accuracy figures), S5b-8, S5b-26 (its 30 of 57) and
S8a-15 as accounts: if S5a-36's and S5b-26's figures are wrong, "two" has no size from any field and stands only
until measurement 41; if S2-16 is wrong a spare is put in and its readers' tests always run again; if S5b-8 is
wrong, joint checks are run for every pair of changed places that share a test;
assumption: attempts by unlike makers on unlike draws fail differently often enough to matter; assumption: a
program can put passing variants into bins by their outcomes on tests.

**Refuted if.** The joint table shows two unlike variants failing on the same faults as often as two samples of one
maker; or M stays 1 everywhere (the part is then idle, not wrong); or selection among passers loses most of the
cases in which a right variant existed; or nearly every second attempt changes the outward text, so that a spare
costs as much as a remake.

### D143. One place a request on a cached prefix; packing only for tiny places under a binding meter; the pace of a round set at the check slots

**Depends on.** D128, D130 (generations; entries declared final), D133, D139, D141. Lines assumed: L3, L4, L10, L11,
L17. Places settled: 5, 7, 42, 45, 57, 58.

**Alternatives.** (a) A session per task that works until done, the next round begun before the last ends (kit v2).
(b) One place a request; a small first wave of one place per template entry only when the meter binds (kit v3). (c)
Work held and moved in batches (the database's buffered trees): k places a request, the prefix's read divided by k.
(d) The forms of the reactor course: one mixed pass or stages in series; the fed form, in which the shared text
stands and the items are fed one at a time; the rate of production against conversion per pass; the best end of a
run with its start-up counted. (e) A split only after k start costs of own work (heartbeat scheduling). (f) Pieces
cut again from measured sizes, a request closed at the first of two caps (the laboratories' engine). (g) The first
item run for real before the rest; the receiver's early check a few per cent into a transfer, with a stop on
silence. (h) The next step started on a guess and kept only on a match. (i) A steady low error rate inside the run,
with a clean-up at the end (hundreds of agents on one codebase). (j) A gate held at each unit, the whole waiting for
the last; a phase ended by its own clock.

**Ruled out.** (a): R1, and the frame's D126. (c) as the default: its law divides a fixed cost per transfer by the
batch (in the text's case 16 times faster for at most "twice as many I/Os", lines 109 to 124) [search]; here the
fixed cost is the read of a cached prefix, a hundredth to a tenth of fresh text (L3), so the limit it relieves binds
only for tiny places; it is kept for those. (e): its unit is a worker that holds work and hands parts of it off; a
worker here holds nothing; its law is handed to D128 [account: S1-41; lines 84 to 86 opened]. (i) for the hand-back:
its ground is that "the system has effective ownership and delegation over the whole codebase" and that "a final
"green" branch is needed" (lines 166 to 168) [opened]; the kit works in a person's files under a target that is not
traded; its warning is kept (point 5). (g) as a standing first wave: it puts one request and one row on every job's
path; it is kept for the regime in which the meter binds, and its free parts always. (d), (f), (h) and (j) are
parts of the choice.

**Choice.**
1. *One place a request* (k = 1), on its area's cached prefix: the fed form. A request is packed (k above 1) only
   for a kind of place where three things hold together: the meter is the active limit; the prefix's read is at
   least the place's own charge (r P ≥ t + 5 o, in L11's terms); and measurement 43 has not shown faults per
   decision rising, or places failing together, as k grows. Then k is the least that brings r P/k under a tenth of
   the place's own charge, up to two caps (eight places; the answer inside the output cap with room to spare), each
   place's set-up over-estimated. Every place of a packed request is checked and accepted alone. A packed request
   cut at its cap is a failure of resource (D141) and goes out again at half.
2. *A pass is one request, and it ends by its clock*: a cap on output and on time per kind of place, from the
   measured spread (measurement 39). For a holder that is a session the same law gives long runs and not short
   ones; that is handed to D132 and D152.
3. *Conversion per pass is not a set point of its own.* The model and effort of a kind are D137's. This decision
   fixes the test: per kind, the tokens and the waves a landed place is expected to take (the formulas under Why),
   and the rule of which side binds. When the check slots are full, the pass share is raised before the width is (a
   stronger tier, more effort, variants off). When slots stand idle and the meter binds, the cheaper pass with more
   remakes is right.
4. *The first results.* Always, and at no cost in time: programs test the template and every request before
   sending; the first starts hold one place of every template entry and of every kind; their rows get the slots
   first; and when the first answers on an entry fail alike (two of the first three), the places on that entry not
   yet started are held and the entry goes to D130 as a need for the template. Only when the meter binds are the
   other places of an entry held until its first place has passed.
5. *Accuracy inside the run.* No gate of full correctness stands before a place is accepted. A place is accepted on
   its own row; the generation waits once, for the whole check. A fault found later in an accepted place is mended
   by one remake of that place or by a spare, started by the program; no other worker is sent at it.
6. *Starting on what is not checked.* Inside a generation, only where one place reads another that is written in
   the same generation (D129): the reader may start when the writer's answer has passed the checks of form, on the
   guess that its row passes. The reader is accepted only if the writer's accepted outward text has the hash the
   reader was given. One step ahead and no further. This is optional spending (the switch "early readers"). Across
   generations a place starts early only on entries D130 has declared final (L10); that costs nothing unless an
   entry is withdrawn, and then the answer is refused by its tag.
Parameters: the caps; "two of the first three"; the tenth; the eight. Optional spending: "early readers". Savings
used when the meter binds: packing, and the held first wave.

**Why.** Mechanism 1, the fed form and the two orders. With a wanted reaction of one order and an unwanted one of
another from the same feed, selectivity goes as the concentration to the power of their difference: where the
wanted order is the higher, "Favors PFR because CA starts at CAo then drops", where it is the lower, "CSTR
favored"; and "If a reactant has a negative order effect on rate, add in small quantities ... Start with B, slowly
feed A" (lines 939 to 942, 1237 to 1246) [opened]. In the kit: the concentration is the number of open places one
request holds; right decisions and faults are the two reactions; the two orders are not known for any model
(measurement 43). Until they are, the form is taken that is safe when like items spoil each other: one item against
text that stands. One measured case: all five items of one request failed alike [account: S5a-42].

Mechanism 2, what packing saves. By L11 a place at k = 1 is charged r P + t + 5 o; packed, r P/k + t + 5 o [mine,
the batching law with the kit's terms]. Size, with a prefix of 20 K: an ordinary place (t = 4 K, o = 2 K) has 14 K
of its own against a read of 0.2 K to 2 K, and packing saves 1 to 12 % of it; a tiny place (t = 0.3 K, o = 0.1 K)
has 0.8 K of its own against 2 K at r = 0.1, and packed by eight it goes from 2.8 K to 1.05 K. On the count of
tokens, which is another measure (the frame, section 3.2), an ordinary place at k = 1 sends 26 K through and packed
by eight 8.5 K; the choice follows time and the charge, and the count is reported. In time [mine]: where the width
is free, a request of k places writes k answers one after another and the wave is k times as long; where the width
is set by the meter it is not. Hence the first of the three conditions.

Mechanism 3, the best end of a run counts its start. The rate of production of a batch is what one cycle makes over
"t + td"; the best time satisfies "(toptimum + td ) dX A/dt − X A = 0"; "There may be no optimum" (lines 907 to
922) [opened]. For first-order progress the best end lies at 0.44, 0.68 and 0.88 of the whole for a start of 0.2, 1
and 5 time constants [account: S6b-12]. In the kit: the start of a request is a cached read and a hand-out, small
against the writing, so the best run is the shortest that makes something a check can judge: one place. The start
of a session is 56 K to 59 K of fresh text (L3), so a session is run far before it is ended.

Mechanism 4, production against conversion, and a pool that saturates. As the flow rises, production tends to its
ceiling while "the concentration of B in the output solution is vanishingly small" (lines 822 to 827) [opened]: the
most places a minute come with the dirtiest outflow, and whatever sorts it carries the load. A fixed pool is first
order at low load and zero order at high [account: S6b-15, a block of P4's file read whole]. In the kit [mine]: the
rows of a wave ask the slots for n × M × t_c seconds of slot time, and each later wave for its share f of that;
four slots give four seconds a second (L3). The slots and not the writers set the wave when n M t_c/4 is above one
request's time: with a request of 60 s and a row of 20 s in its slot, from 12 places on. From there every remake and
every variant is paid in the round's time, which is point 3. Missing: a row's slot time per kind and a request's
time (measurement 36); the pass share against load (44).

Mechanism 5, the receiver holds the stop. "Send one small piece of the real work"; "Fix the gap once ... then send
one thread before sending the rest of the work again" (the platform's page, lines 175, 563 to 567) [opened]. In a
transfer between two sites the first check comes at 15 to 20 minutes of about twelve hours, and a missing
confirmation stops the sender [account: S6b-39, a block of P5's file read whole]. In the kit [mine]: with n places
and p starts at once, the first p answers are back while n − p places have not started, so the early check is free
whenever n is above p. A held first wave puts one request and one row on the path and saves, when an entry is
wrong, the charge of every other place on it. Missing: the share of failures common to workers on one entry
(measurement 26).

Mechanism 6, a local hold and one release. The hold proteins on each chromosome "will remain there until
microtubules are properly attached to the kinetochores of both sister chromatids"; then all are released at once
(the checkpoints page, line 229) [opened]. And the warning from practice at hundreds of writers: "When we required
100% correctness before every single commit, it caused major serialization ... Many agents would pile on and
trample each other trying to fix the same issue" (line 164) [opened]. In the kit: point 5.

Mechanism 7, starting early without outrunning the first look. For a guess one step ahead "the end-to-end latency
reduction has an upper bound of 50%" (line 308) [search]; with the guess "it passes", hits per step tend to q/(1 +
q) and wasted writes to (1 − q)/(1 + q) [account: S3a-33, a block of P4's file read whole]: 5 % wasted at q = 0.9,
25 % at 0.6. The cell's limit: where the driven step far outruns the first discrimination, "although the system is
far from equilibrium, we do not obtain any improvement over the error rate near equilibrium" (lines 278 to 281)
[opened]. In the kit: the one-way step is acceptance, not the start. A reader started early is still only a
proposal and is accepted on a match, so nothing is built on what the first look has not passed.

The load of the loop, for the controller [mine; conservation of flow, account: S3a-43 for the field's form]: with a
share f failing a wave and n tries, writers carry (1 − f^n)/(1 − f) requests a place, times M; the slot checks
carry the same, less what the checks of form reject; a look by a model carries the share that passed the programs.

What speaks against the choice. If right work rises with what one request holds, k = 1 is the wrong form and larger
ordered pieces are right: measurement 43 decides, and no text read gives the order for a model. The count of
mechanism 4 rests on four slots and on assumed times.

What repeats v3: one place a request (mechanisms 1 to 3); the held first wave only under a binding meter (mechanism
5). New: the rule and the size of packing; the pace of a round set at the slots; the stop on like failures at no
cost in time; early readers accepted on a match.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/c1-mit-10-37-reaction-engineering/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/database/bender2015-b-epsilon-trees-login/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-algorithm-2026-12-01/text/07-hb.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/claude-projects.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cursor-selfdriving/self-driving-codebases.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/speculative-actions/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/arxiv-2111.01189-proofreading-energy-error/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/libretexts-dalton-young-8-01-checkpoints/text.squeezed.txt` ;
record: `research-tree/build/units/kit-final/transfer/GROUP-new-batched-work-through-levels.md` ;
the blocks S2-32, S3a-33, S3a-43, S3b-34, S5a-42, S6a-26, S6b-12 (its three end points), S6b-15, S6b-39 and S7-19
as accounts: if S2-32 is wrong the two caps are numbers that measurement 43 sets; if S3a-33's law is wrong the
switch "early readers" stays off until measurement 41 gives the hit share along a chain; if S6b-39 is wrong the
stop on like failures rests on the platform's page alone; if S5a-42 is wrong nothing changes before measurement 43;
assumption: the time of a request grows with the length of its answer; assumption: the tests that reach a place
take tens of seconds in a slot on most codebases.

**Refuted if.** Faults per decision fall as more places share a request; or a cached start is not small in time
against the writing (then the shortest run is not the best); or most failures of a first wave are common to an
entry (then the held first wave is always worth its time); or on most jobs the check slots set the pace even when
only the reaching tests are run (then width buys little, and the serial share is the codebase's own tests).

---

## Consistency across the decisions of this part

How the five meet. The join sets them against the other parts.
- D139 and D140. The table of D139 is where a look by a model gets its worth; D140 says what such a look is given,
  what it is asked and what it may claim. The illustration of D139 and the cap of D140 say one thing from two sides:
  against the reading kind one proved look takes off a factor of ten at the most.
- D139 and D141. Every look only rejects, and a rejection throws the attempt away: that is the one-way step the
  product of D139 needs. A void (D139) is no try (D141).
- D140 and D141. A model's rejection is a try and a mark; two marks make a place request-side; a model's look never
  fails a place alone.
- D141 and D142. Tier two is the stronger model or unlike variants. A spare is looked at before a remake is written.
  The tries of a kind are fixed before the width starts, and variants do not change them.
- D142 and D143. Variants multiply the slot time of a wave; where the slots bind (D143, mechanism 4) the switch for
  variants goes off before the width is cut. A packed request carries places of one area and never two variants of
  one place.
- D139 and D143. The first answers on each template entry are checked first, and like failures hold the entry's
  other places. Proofs take slots only when slots are idle, except the proofs a counted look needs.
- All five lean on one set of numbers that nobody has: the pass share and the raw fault shares by kind (measurement
  40), how alike attempts fail (41), what each look misses and refuses (42), the order (43), the times (36).
- Open between them: a remake's tail holds the verdict only (D141) while the base's tests stand in the writer's view
  (D140). If measurement 47 turns point 4 of D141 round, the remake also sees the thrown attempt, and nothing in
  D140 changes.

## What this stage takes and gives, where work waits, and its faults

**Takes.** From the cut (D128): places with their kind, their reach and their template entries; the tests that
reach each place (L8). From D135 and D134: an area's prefix and each place's tail, and further draws of a view on
request. From D137: a model and an effort per kind, and a weaker and a stronger tier. From D125: the allowed share
of faulty jobs. From the controller: starts, the budget's regime (slack or binding), the lap.

**Gives.** For every place: an accepted change with the outcomes of its row, or a named hold with its class; its
spares, with hash and bin. To D131: the whole check's cells by kind, and the rule that picks a spare. To the
controller: the loads as formulas and the switches. The record is given the facts listed in the hand-back under L21. To
the person, through the report: for each kind of place the two measures of D141, the faults each look caught, the
names caught at the check of names, and the kind of cause the row could not claim.

**Where work waits.** In front of the check slots (by D143's count the first queue to form). In the named state of
D141, for places that are request-side. At the end of a generation, for the whole check. Nowhere for another
place's acceptance, except a reader for the writer it reads.

| fault | detected where | contained by | masked or reported | counted |
|---|---|---|---|---|
| an answer out of form, outside its own text, or with a made-up name | the checks of form, at the answer | the place: nothing is applied | masked by one further request; reported when that step is used up | per kind of place and model; the names are the measure of made-up names |
| a slip | the tests that reach the place; the whole check | the place; the generation | masked by a remake or a spare | per look that caught it, per try |
| a wrong reading | a proved look by a model; a check made from the request; else nobody | not contained where no look may be claimed | reported: the kind the row could not claim | faults found after the hand-back |
| a wrong template entry | like failures of its first places; the whole check | the entry's places not yet started are held | reported to D130 as a need | per entry |
| a look dead unseen | its proofs | counted absent; the places that need it are held | reported | per look and kind |
| a look that did not run | void | the place's hold | masked by running it again; reported if it stays | per look |
| a refusal of sound work | a later pass by a sound check; the refusal measurement | one remake | masked | the refusal column |
| a planted fault on its way to the landing | the tag, at the landing | the landing | reported | per proof |
| a failing carrier | the program, from the kind of error | not charged to the place | masked by sending again | per model and prefix |

## Weakest points of this part

1. Nearly every number that sizes these five decisions is unmeasured: the raw shares by kind, the cells, the two
   pass shares of D141, the worth of two makers, the slot time of a row. The decisions are rules with formulas; the
   illustrations are not forecasts.
2. The illustration of D139 says that the reading kind binds, and that no row which may be claimed meets a target
   of 5 % of jobs over 100 places unless the raw share of reading faults is itself low. If that holds on real jobs,
   accuracy is settled by the template and the view (P1, P2) and by whether a job brings a check from the request,
   and not by this part.
3. The list of kinds of cause is this session's, made from the blocks; no text read gives such a list for single
   requests on code. Telling a slip from a reading from a fault of the view on a real failure may itself need a
   model's request, which is then a look with misses of its own.
4. Several rules rest on blocks whose sources this session did not open (the carrier's ladder, the lighter path,
   the handler's default, the coarse score, the spare's outward text, the two caps of packing), and six on partial
   accounts that are not opened by anyone (S8b-31, S8b-39, S5a-50, S5a-54, S3b-42, S3b-54).
5. The law for tries in D141 is this session's own derivation from one sentence of the field. The field's model has
   a candidate of fixed quality; the reading that what stays fixed in the kit is the place and its inputs is in no
   text.
6. "Another model" means another tier of one vendor on this plan. If tiers fail alike, point 5 of D140 and point 2
   of D142 buy nothing, and both decisions shrink to one look and one variant.
7. D143's count, that the check slots set the pace from about a dozen places on, uses four slots and assumed
   times. If it holds, the limits this part was designed around (tokens, width) are not the first to bind, and the
   controller needs the slots as a limit of the first rank.
8. The frame's line L17 ("a place is fired once per generation") does not fit a loop of tries and variants inside a
   generation as it is worded; that is said first in the hand-back.
9. Kit v3's four blocks were read before these decisions were shaped, not after. The check against the settled way
   of seeing gives the law behind each repeated feature; it is no proof that a better form does not lie further off.
