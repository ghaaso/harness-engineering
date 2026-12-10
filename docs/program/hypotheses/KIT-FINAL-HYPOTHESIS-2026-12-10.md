# The kit's final design: a reasoned hypothesis (10 December 2026)

Joined by session J (Fable, effort max), the last session of step 4 of the final-design round, on the brief
`research-tree/build/briefs/KIT-FINAL-STEP4-DESIGN.md`, section 7. It joins the frame (session F) and five parts
(sessions P1 to P5), whose files stand beside each other in `research-tree/build/units/kit-final/design/`. His words
(section 1) outrank the brief, the frame and this file.

**Standing. Nothing here is built, run, simulated, tried or tested.** Nothing after kit v1 has run. This is a design
with its reasons: a hypothesis. Every size given for the kit is a derivation from a law with numbers that are named, or
an illustration with assumed inputs; none is a result. He has not passed it.

Not reached by a graph of thoughts: seven sessions of one model worked through a graph of decisions in dependency order (a frame, five parts written in two waves, a join); no separate runs generated or scored thoughts, and nobody outside these sessions has attacked it.

**What is whose.** The decisions D125 and D126 are the frame's and D127 to D154 the parts'. They stand in section 6
as their sessions wrote them, put there by a program and not typed again, except for the changes the join made, each
listed in section 7.2. Sections 1 to 5 and 7 to 15 are the join's. The architecture for the implementer is
`harness-kit-final/ARCHITECTURE.md`; one line for every one of the 558 blocks is
`research-tree/build/units/kit-final/design/BLOCKS.jsonl`; the frame, whole, is `design/FRAME.md`.

**How each statement is known.** Inside a decision the marks are its own session's: [opened] means opened by that
session at the place named, [search] a sentence found by a search, [account] taken from a block whose source that
session did not open, [index] from a block's index row only, [frame] and [part] another session's text, [mine] that
session's own inference or arithmetic. In the join's sections [part] and [frame] mean a decision or the frame as
written, and [mine] the join's own step. **The join opened no source text**: everything it says of a field comes
through a decision, and is no surer than that decision.

Contents: 1 what he asked for · 2 the method · 3 the frame: floors, quantities, words · 4 the design in a few
sentences · 5 the kinds of architecture · 6 the graph of decisions, and the decisions · 7 consistency across the
decisions · 8 the system as a whole · 9 the seven measures together · 10 what is expected, and how that is known ·
11 what is measured first, and what ends the design · 12 set against v3 and v2 · 13 how it was kept clear of each
named mistake · 14 the weakest points · 15 what was not read

---

## 1. What he asked for

His words, whole, are in three files: `research-tree/build/KIT-FINAL-DESIGN-STATE.md` (10 December),
`research-tree/build/KIT-REDO-STATE.md` ("His words for this round", 7 December) and
`docs/program/KIT-V2-DIAGNOSIS-2026-12-07.md` section 0.

- Of kit v2 (7 December): "so generic and so simplistic", where it "should have been the complete opposite, with
  none of the cons and very extreme high level of pros that we could even have published".
- His order (7 December): everything that was lost is fetched, read, compiled and stored; the resources are used
  properly; then "one Fable 5.2 Max session, start a new redesign with none of the mistakes that we had previously
  made, and actually do it properly this time and get those extreme results that are in those fields and be able to
  transfer them into results from our here fields".
- Of kit v3 (10 December): "V3 is not complete and it's not a fully proper final pipeline with all of the resources
  that we wanted to use and incorporate, whether these resources were incorporated properly or not ... so that we can
  have the final design, the final pipeline"; and after it a comparison of v1, v2, v3 and the final design, "whether
  we're actually improving and whether we're on pace and on the right path to getting the extreme gains".
- His ruling of 9 December: no review rounds and no refuter; the whole pipeline is built, then run and tested
  backwards.

Read as [frame]. The final design is v3's question asked again with everything the fields hold in hand: 558 blocks,
where v3 carried 103 of 876 mechanisms. What made each field extreme (very many workers, cheap enough to waste,
independent of each other, working from a complete template, with known sizes) is made on the kit's side; a platform
limit nobody has tried is written as not known. A mechanism arrives with its law, its condition and its size, or it
has not arrived. A size that only a run can give is a measurement with what it decides. "Extreme" has a stated
meaning: a measure is extreme when it is near its floor, and for each measure the design says what stands between the
two and whose limit that is.

## 2. The method

The frame set the method from the teaching material before it chose anything (`design/FRAME.md` section 2, with the
places it opened). Its twelve parts, in short [frame]: the unit is the mechanism with its law; two kinds of carrying
are kept apart (an arithmetic law carries once its premises are given to the kit, a measured case stays the field's
and only its arrangement is carried); each condition is sorted by who holds it (the problem, the platform, a choice),
and the kit's side is changed before a condition is written down as failing; a size is a derivation and says so; each
limit is asked what it costs; one idea is put together across fields before it is weighed; alternatives are ranked by
what speaks against them; decisions are taken in a hierarchy; the design effort is cut the modular way (interfaces
first, parts side by side, then a check of what the parts do to each other); the check against the settled way of
seeing is made by structure; every block ends with a verdict; the whole is reviewed as a system by the join.

How the step was cut [frame]. One window cannot hold 558 blocks, so the design was cut along its own graph: the frame
closed the aim (D125), the kind of architecture (D126), the floors, the words and 23 lines between the parts; four
parts were written at once on those lines and a fifth after them; each part read its group files whole and opened the
sources its choices lean on. The join is the modular way's last step: it found what the parts do to each other and
settled it at one or two decisions each (section 7). It reviewed no reasoning and ran nothing.

## 3. The frame: floors, the kit's quantities, and the words

**The function** [frame]. From a request and a codebase at a fixed base, produce a change that meets the request and
breaks nothing a check can see, and hand it back; do only the work a correct change needs, each piece once, all at
once, and show it. Four amounts describe a job: the distinct text a model must read (U), the edits that must be
written (W), the depth (the longest chain of decisions that truly need an earlier decision's result) and n, the
number of places changed.

| measure | the floor any arrangement meets |
|---|---|
| token count | U + W + the looks, each token once |
| token cost | the distinct text, fresh once for each model that reads it, plus W and the looks, each on the weakest model and effort that passes it; a count and not a cascade |
| time taken | depth times one request-time plus one whole check; bounded by 1/(s + (1 - s)/p), and s has a floor of its own |
| throughput | per job it follows time; across jobs it is the window over the charge per job |
| efficiency | the floor over what was spent, per measure |
| quality | the fault share of raw work times what the looks let through, summed over the kinds of cause (D139) |
| hallucinations | names and statements not found in the given text or in a run: zero where a program can test them |

**The quantities** are the frame's table (its section 3.2, Q1 to Q14), each with how it is known. What every
decision leans on [frame]: a session sends its whole conversation with every request, so a worker of n requests sends
n S + a n(n - 1)/2 through its window and a worker of one request sends its text once; a prefix P read by n requests
inside the cache's life is charged w P + (n - 1) r P; on this plan's one fit a cached read weighs a hundredth of a
fresh token or less, so the charge of a job is set by fresh text, cache writes and output with its thinking; the
count and the charge are two measures that move apart; width is a rate of tokens and not a count of sessions; a
single request with no conversation around it exists on the platform, sent by a program inside a session, and its
rate and number at once are stated nowhere. Not known for the kit: the pass share of first attempts, the fault share
of passing work, how alike attempts fail, what each look misses, the serial share s, the time of one request and of
one check, the size of a meter point in tokens of each kind.

**The words.** The frame's table of words (its section 3.3) holds. The parts added words, each defined at the head of
its part. The join settled four things about them [mine]:
- *Group and area are one thing.* P2's "group" (the places that share one cached level of their own, made by nearness
  or by kind) is what the frame and P3 and P4 call an "area"; an area's "prefix" is its chain of levels, of which
  only the group's own level is written when the group is opened.
- *Two kinds of point.* A "declared point" is P1's: a kind of answer at which the set of work may change (a need for
  text, a found place, a need for the template), with a generation's start and end. P4 used the same words for the
  moments at which the controller may change a setting; those are now "points of control": the end of a wave and the
  two borders of a generation.
- *A wave is a count, not a barrier.* A request's wave is the number of the pass of its place in the generation; a
  wave has ended when every request with its number is closed.
- *One tag and one count.* Every request carries the tag of D149 (job, generation, wave, place key, variant, try with
  its class, kind of start, attempt number). A figure is "counted" when it rests on 20 cases of its kind.
Symbols are local to a decision: the letters S, W, a, g and k each stand for different things in different decisions,
and the architecture document writes them out in words.

## 4. The design in a few sentences

1. A job has one objective inside three limits that are never traded (the person's files, the job's budget on the
   plan's meter, one writer per text): least elapsed time to a hand-back that meets the job's quality target, with
   every one of the seven measures reported against that job's own floor (D125).
2. Programs hold every fact, every order and every check. A worker is one model request with no tools: it reads
   exactly what a program gave it, returns one answer in a fixed form and holds nothing afterwards (D126, D133).
3. A model names the places a request touches, in stages, on skeletons a program made; a program's rule table grows
   that start set from the kind of each change; a place that was missed gets in by one of four doors (D127).
4. A program cuts the job into places by a test of independence over typed read and write sets, removes the false
   dependences, and leaves what it cannot prove independent in one hand, as an island (D128).
5. What several places must agree on is written first, by one head, as a template of keyed entries that programs
   check before any worker starts (D129). Work runs in closed generations with no barrier inside; what was found
   while working is let in or held at declared points, and at most three generations are run (D130).
6. Every request starts with at most four cached levels of shared text, computed for the job by a program from the
   read sets, a level only where a break-even count says it pays (D134, D135, D136); model and effort go by kind of
   place to whatever lands a place inside the fault target at the least charge (D137).
7. Accuracy is counted before the width starts: a sum over kinds of cause, in which a look counts only where it is
   independent of the cause and has been proved alive by planted faults (D139, D140). A failing attempt is thrown
   away and made again, few tries, the count kept on the place (D141); two unlike makers where the pass share is low
   (D142); one place a request (D143).
8. One controller program admits starts by the least of a few single rules, serves remakes before fresh places and
   gives up optional spending in an order computed for the job (D144); tokens are counted where they are spent and
   reserved at the start, under three levels below every line of the plan (D145); the controller's only state is a
   ledger, and a thin port inside one host session sends its requests (D146); slow places get a second start where
   the measured spread says it pays (D147).
9. Rules are held by construction first, then by holds that rest closed inside the kit's own programs, then by the
   platform's gates, proved by planted faults at every job's start (D148).
10. Accepted edits are put together on one copy in any order, the codebase's whole check runs once a generation, a
    fault of the join is found by substitution against the base, and the person's files change once (D131).
11. Work that cannot be cut goes by lanes that a program chooses (D132); a session is used only there, ends at a line
    set ahead and is followed from the record, never compacted (D152).
12. The record is written first and every request is made from it (D149); a result is reused only under a key made of
    everything its request was given (D150); the kit's own forms are released and versioned and the kit is installed
    as one unit (D151); the map is kept true by rebuilding and a standing store holds counted entries (D138).
13. Every request is counted by the program that sent it, a job's report cuts the gap to its floors into named parts,
    and a gain is judged on paired, held-out jobs (D153). The pipeline is built whole on its record, then one real
    job is read backwards from the hand-back (D154).

## 5. The kinds of architecture, side by side

The frame set seven kinds side by side and chose among them in D126, which stands whole in section 6. In short
[frame]:

| | kind | what speaks against it |
|---|---|---|
| a | one long session with tools (the vendor's) | every request sends the whole conversation again; one line of requests; it checks its own work |
| b | a lead session with helper sessions, joined at the end | where measured it bought width with tokens and little time, because joining stayed one at a time |
| c | writer sessions on one workspace, tested at the write or admitted before it | the test refuses paid work, more with every writer, and sees files, not meaning |
| d | **the modular way with workers that hold nothing** (chosen) | a worker of one request cannot look anything up or run its own check; everything hangs on how often one request writes a place right, and on the share of a job a program proves independent |
| e | whole-job attempts raced | the pass share of a whole job falls geometrically with its places |
| f | one request for the whole change | writes in series, ends at the window; kept as the small case |
| g | a released description per kind of job | a coding job's places and borders differ per job; kept for the kit's own forms (D151) |

Kinds (a), (c), (f) and (g) each keep a place inside (d): the lanes (D132), the guards at acceptance (D131), the
small job (D132, lane 1) and the released forms (D151).

## 6. The graph of decisions, and the decisions

Thirty decisions. Every decision depends on D125 and D126. The 75 places where mechanisms compete
(`research-tree/build/units/kit-final/transfer/TRANSFER-FINAL.md` section 4) each have one owner among them (section
7.5). The last column says whether the join changed the decision's text (section 7.2).

| id | by | the question it settles | replaces in v3 | changed |
|---|---|---|---|---|
| D125 | F | the aim | D110 | |
| D126 | F | the kind of architecture | new as a block | yes |
| D127 | P1 | locating: how the places a job touches are found, and how a missed place gets in | D114 | |
| D128 | P1 | the test of independence and the cut; what a place and a piece are | D113 | |
| D129 | P1 | what spans borders: what is written first so that places agree | D113 | |
| D130 | P1 | when the plan is made: generations, work found while working | D113 | yes |
| D131 | P1 | joining, and how the fault of a join is found | D118 | yes |
| D132 | P1 | the lanes: which work does not go through the width | D124 | yes |
| D133 | P2 | the unit's form on the platform | D111 | yes |
| D134 | P2 | the view: what a worker is given | D112, D114 | yes |
| D135 | P2 | the tree of shared text | D112 | yes |
| D136 | P2 | what is prepared ahead and what is kept warm | D114, D112 | |
| D137 | P2 | the model and effort of every request; the floors | D122 | yes |
| D138 | P2 | the map's upkeep; what is remembered across jobs | new | |
| D139 | P3 | the count of looks | D116 | yes |
| D140 | P3 | a look by a model; the piece's own check | D116 | yes |
| D141 | P3 | a place that fails | D116, D119 | yes |
| D142 | P3 | variants and spares | D117 | |
| D143 | P3 | what one request carries, and the pace of a round | D119, D120 | yes |
| D144 | P4 | the controller | D120, D110 | yes |
| D145 | P4 | the meter and the job's budget | D120 | yes |
| D146 | P4 | the centre and the hand-out | D120 | yes |
| D147 | P4 | the slow place and spare capacity | D115 | |
| D148 | P4 | enforcement | new | yes |
| D149 | P5 | the kept record | D121 | yes |
| D150 | P5 | reuse and invalidation | D121 | |
| D151 | P5 | the fixed forms and the unit of installation | new | yes |
| D152 | P5 | the life of a holder | new | yes |
| D153 | P5 | measuring | D122 | yes |
| D154 | P5 | the order of proof, and what ends the design or one decision | D123 | |

What each decision depends on and feeds is in its own "Depends on" paragraph and in the frame's section 6.

### D125. The aim: one objective inside limits that are never traded; a budget for each job; every measure reported against its floor

**Depends on.** His words of 2 December ("speed, throughput, and cost" together) and of 7 and 10 December ("extreme
results", "extreme gains"); the seven measures of the repository's instructions; cause 7 of the diagnosis; Q2 and Q3
of section 3.2.

**Alternatives.** (a) Speed first, tokens reported and not judged (kit v2). (b) One weighted sum of the seven, the
weights asked of him. (c) A fixed target for every measure, all held at all times. (d) Least elapsed time per job
inside limits, a fixed order of what is given up, switched by which limit is active, a floor per measure (kit v3).
(e) Least charge per landed job, time left free. (f) The form of (d) with three changes: a budget in meter points for
each job, fixed before its width starts; the quality target set per job and never traded by the controller; every
measure reported for every job against that job's floor, the floors as corrected in section 3.1.

**Ruled out.** (a) by his words, and because across jobs throughput is the window over the charge per job (R2): cost
is throughput. (b) puts a design question to him, and the rate between a second and a token is not one number: a
limit that does not bind has no price and one that binds has one (Boyd, lines 14574 to 14594) [opened]. (c) cannot be
held; the control field keeps a priority list because not everything can be (the course, lines 353 to 358) [opened].
(e) wastes time whenever the window is slack, when a token costs nothing. (d) is kept in form and falls short in two
places. Its token limit was the plan's window line only, with no share for a job: one wide job can take a window,
since ten workers spend quota about ten times as fast as one [account: S4b-7] and 43 points in ten minutes were seen
here [record]. And its quality target was "no more faults than the vendor's session leaves on the same jobs": two
designs ten points apart near a pass share of 0.8 take about 120 jobs each to tell apart [mine: the standard error of
a difference of two shares, 0.32/n under the root, against 0.1 at the usual level; the block S5a-52 has the same
figure], so that target cannot be checked on a job. It stays the comparison of the last step of proof.

**Choice.** (f). Never given up: the person's files stay untouched until the whole check has passed on exactly that
result; the job's budget and the plan's lines on both windows and on the family limit; one writer per text. Not traded
while a job runs: the fault share per place that the job's quality target implies (the allowed share of faulty jobs
over the number of places); it changes only on the person's word, given before the job. The objective: least elapsed
time from the request to a hand-back that meets that target, inside the budget. Given up when a limit is active, in a
fixed order: optional spending first, then width. Each part marks every spending of its own as needed or optional;
the order among the optional ones is D144's, the budget's size and the set point are D145's, and neither is asked of
him. Reported for every job against its floor: elapsed time; tokens by the four kinds; the charge in points per
window and per model family; jobs per window at that charge; efficiency as floor over spent for each of these;
faults caught by each look and faults found after the hand-back; names not in the map or the given text, caught per
look, and statements of the hand-back with no kept fact behind them. The cost is never a held variable: it is an
outcome set against a floor.

**Why.** Mechanism 1, the priority list of plant-wide control: "P1: MV inequality constraints (can never be
violated) P2: CV inequality constraints (may sometimes be given up) P3: MV or CV equality constraints (may often be
given up) P4: Desired throughput (give up when reach bottleneck) P5: Self-optimizing variables (can be given up)";
"Pair a manipulated variable (MV) that is likely to saturate with a low-priority controlled variable (CV) (can be
given up)"; "Only neighboring switches need to be considered" (the course, lines 350 to 368) [opened]. Condition: the
active limits can be told while running. Its fuller method needs a steady-state model good enough to find them, which
the kit has not [account: S6b-19], so the kit holds constants and switches by readings. Size in its field: none is
carried; the course's cases are its own. In the kit [mine]: "speed and cost at once" is then not a weight. It is two
regimes with a switch. While the job's budget is slack a token has no price and optional spending buys time; when it
binds every token has a price in time and optional spending goes first. The width is what saturates, and it is paired
with what may be given up (time), so that no rule has to act when it does. Mechanism 2, the price of a limit: an
inactive constraint "can be tightened or loosened a small amount without affecting the optimal value", and for an
active one the multiplier "tells us how active the constraint is" (Boyd, lines 14574 to 14594) [opened]. Condition:
the text's results need strong duality and hold for small changes; none of that is shown for a job, so it is used as
a question. Mechanism 3, the meter: the windows are "shared across all models", a family limit stands beside them
(costs.md line 235) [opened], and a session "sends your full conversation with every request" (line 388) [opened]. A
job that runs wide spends at many times the rate a window sustains (R3), so the budget is a limit of every wide job
and not only of a full week. Mechanism 4, the floors: time has the bound 1/(s + (1 - s)/p), which one field met with
s of about half a per cent (D126); accuracy has the product of what independent looks miss as its floor. Neither is a
forecast for the kit. Missing: the size of a point in tokens of each kind (measurement 31); how late the plan's
reading is and whether a program can read it (35); s on real jobs (58).

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/c3-thailand19-course5/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/D-learning/D10-boyd-convex-optimization/bv_cvxbook.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/costs.md` ;
record: `research-tree/build/ROUTER.md` ; record: `research-tree/build/KIT-FINAL-DESIGN-STATE.md` ;
record: `docs/program/KIT-V2-DIAGNOSIS-2026-12-07.md` ; the blocks S6b-19, S4b-7 and S5a-52 as accounts: if S6b-19
is wrong about what the fuller method needs, the constants of D144 could be computed and not held; if S4b-7 is wrong
about the rate, the budget binds later and nothing else changes; assumption: a job's quality target can be stated as
an allowed share of faulty jobs and divided over its places.

**Refuted if.** The active limit cannot be told from the readings a program has (its own count per answer and the
plan's late reading); or a budget computed from the window makes most jobs wait, so that throughput is the plan's
and not the kit's; or the fault share per place that the target implies cannot be met by any row of looks at a
charge under the vendor's session's, so that quality is the binding limit on most codebases.

### D126. The kind of architecture: the modular way, with workers that hold nothing and islands in one hand

**Depends on.** D125; the one reversal kit v2 made (the state of the work is kept on the work); his ruling that the
pipeline is not one architecture for everything.

**Alternatives.** The seven kinds of section 5.1: (a) one long session with tools; (b) a lead with helper sessions;
(c) writer sessions on one workspace, tested at the write or admitted before it; (d) the modular way with workers
that hold nothing; (e) whole-job attempts raced; (f) one request for the whole change; (g) a released description per
kind of job.

**Ruled out.** (a) as the default: a worker of n requests sends n S + a n(n - 1)/2 through its window and works in
one line (R1; costs.md line 388) [opened]; kept as the lane for what cannot be cut. (b): where it was measured on
coding sessions it bought width with tokens and little time (4 writers: time ×2.29, charge ×4.26) because joining
stayed one at a time [account: S3a-5]; a helper system spends "about 15× more tokens than chats" against 4× for one
agent (line 47 of the vendor's text) [search], which by R2 is 3.75 times fewer jobs a window; its large form, planners
over hundreds of workers, kept what (d) also has (a worker with one task, its own copy and no talk) and dropped what
D125 holds (an accuracy per place), in a codebase the agents own: "When we required 100% correctness before every
single commit, it caused major serialization" and "The error rate remains small and constant" (the builder's text,
lines 164 to 166) [search]. (c): the version test refuses paid work and more of it with every writer, and sees files,
not meaning; "once the manager can no longer partition the repository into disjoint units, additional engineers
create contention faster than useful parallel work" (line 569) [search]: the bound on width is the cut, which (c)
does not make. Its two tests are kept inside (d) as guards (D131). (e): the pass share of a whole job is the product
of its places' shares, so the attempts needed grow with the job, where attempts per place do not [mine]. (f): the
limiting case of a small job. (g): a job's places and borders differ per job; what can be released once is the kit's
own stages and the forms between them, and that is where the field's arrangement goes (D151).

**Choice.** (d), as seven properties that every part takes as fixed.
1. *State on the work.* Programs keep every fact. A worker is one model request with no tools: it reads exactly what
   a program gave it and returns one answer in a fixed form (a change to its own place; a need for text; a need for
   the template; and, for two kinds of request only, no change needed from a candidate of D127 and this is larger,
   with a start set, in lane 1 of D132: the five kinds of D151, point 8). It holds nothing afterwards and can be lost
   or thrown away at the price of its tokens. Which of the
   platform's forms carries it is D133's.
2. *Independence before the write.* A program cuts the job and says of any two places "independent (proved)" or "may
   depend", never more. What more than one place must agree on is written first, as the template. Only then the width.
3. *Fixed inputs.* Every text a worker is given carries the version it had. No worker reads another worker's
   unaccepted change. Accepted changes reach later requests only through a program, at the points D130 sets.
4. *Islands.* Places that a program cannot prove independent, and that the template cannot make so, are one piece in
   one hand: one request where it fits, else one session. A job's width is at most its number of disjoint pieces. A
   job that is one island, a small job, and work whose worth is judgment go by the lanes (D132).
5. *A program is the centre.* No model's turn decides a start. Models are called for three kinds of work only:
   naming the places a request touches, writing what places must agree on, and writing or looking at one place.
6. *Proposals only.* What a model writes is a proposal that programs check, put together and land; the person's
   files change once, at the end (D125).
7. *No trained part.* Every part is a program or a hosted model as it is. A trained part would be a hypothesis of
   its own under the repository's rules 3 and 9; this design neither designs nor judges one, and the blocks on
   training and on a search over the harness's own form are placed by D153 with that reason.

**Why.** Mechanism 1, the modular way of making a thing. For a modular artifact "testing and refinement is a checking
activity. The tests are intended to detect unanticipated interactions among the components ... their resolution is
usually localized to changes to one or two components"; for an integral one it "is a tuning activity ... changes are
likely to be required to many components. Relatively more time will be spent in this phase"; the modular way
"Requires the top-down creation of a global artifact architecture"; "no single architecture is optimal in all cases";
"In most cases the system-level performance penalties of a modular architecture are dwarfed by the benefits of a
reduction in project management complexity", with software named (Ulrich, lines 2530 to 2531, 2997 to 3002, 3027 to
3029, 3166) [opened]. Condition: the interfaces can be fixed before the parts. Size in its field: none; it is a
design text. In the kit [mine]: the template is the change's own "global architecture", the whole check is the
"checking activity", and the text's rule that the kind is chosen function by function is property 4: modular where
independence is proved, one hand where it is not.

Mechanism 2, width from independence made before the work. One genome pipeline cut the same job three ways. By
natural units it stopped at their number. By intervals with three merges "These three lengthy single-threaded
processes counteract the savings ... average CPU utilization is less than 30%". By equal regions with fixed borders
"Nearly all inter-process dependencies in the workflow have been removed, including elimination of two major merge
points", scaling was "only limited by the need for a few synchronization points and the inherently serial steps", and
it "closely matches that predicted by Amdahl's law ... a speedup in excess of 13-fold between 8 and 192 cores", where
the two others reached "a maximal 3-fold plateau at 48 cores" (`churchill-2015`, lines 28, 48, 52, 53) [opened].
Law: speed against one line of the same work is 1/(s + (1 - s)/p). Size there, by that law [mine, checked]: 13-fold
from 8 to 192 gives s of about 0.5 %; a 3-fold ceiling over the 8-core run gives about 6 %. Condition: every piece's
inputs are fixed before it starts, and what spans pieces is taken out first (there an extra unit "strictly for reads
spanning subregions", line 49) [opened]. The genome has a coordinate that says what is near; code has none. That is
the problem's, so the kit makes the independence (the template) and proves what it can (mechanism 4). Size here, a
derivation with the field's two values and not ours: s = 0.005 gives 3.9 at p = 4 and 40 at p = 50; s = 0.06 gives
3.4 and 13. Missing: s on real jobs (measurement 58).

Mechanism 3, no talk between running pieces. "there is no direct communication between the processes running in
parallel, which is key to perfect scaling behaviour without bounds"; a master or direct communication gives
"sub-linear scaling behaviour, which normally worsens as more and more parallel running processes become involved"
(`virtualflow-2020`, lines 36, 59) [search]. On model sessions talk did not carry: a message counted only if read
before the first edit, and about a fifth were [account: S3a-10]; on this platform a message is read at the receiver's
next gap between tool calls, and a worker of one request has no gap [account: S4b-24]. Two workers on coupled text
with nothing settled passed 16 against one hand's 62 [account: S3a-8]: that is property 4, since one hand was the
best arrangement measured for a coupled pair.

Mechanism 4, what a program can say about independence. "Memory Disambiguation is Undecidable at Compile Time";
within its domain an analysis finds "No solution → No data dependence" or "Solution → there may be a dependence"
(the course's slides, `L9.txt` lines 209 to 233; the arrows are lost in the copy) [opened]. Condition: names that
resolve by syntax and types; broken for names built at run time, reflection, configuration and generated code
[account: S1-3]. In the kit: property 2's two answers, and property 4's rule that "may depend" means the same piece
or an order between pieces. Missing: the share of a job's pairs of places that a program proves independent
(measurement 7). The whole kind hangs on that share.

Mechanism 5, the unit exists on the platform. A program inside a session "can send its own requests to a model":
the request holds "The `model` you pass", the caller's `system`, "One user message, your `prompt`", project context
"Not included", tools "None", and it bills "to the user's plan" (`plugins_mods_api.md`, lines 82 to 96) [opened]. So
"a piece all of whose inputs are fixed before it starts" is a property of such a request and not a discipline.
Condition, the platform's: a session has to host the program; the rate and the number at once are stated nowhere and
were never tried (measurement 33). Size here [mine, an illustration with assumed inputs]: by R4 a place costs, in
fresh-input equivalents, w P/n_a + r P for the shared text over an area of n_a places, plus its own text, plus its
answer and thinking. With P = 20 K, n_a = 10, own text 4 K, w = 1.25 and r between 0.01 and 0.1 the input side is
6.7 K to 8.5 K. A helper session for the same place writes its fixed load of 56 K to 59 K before any work and then
what it reads. The input side then differs by about ten; the output side is the same unless thinking differs. It is
not the 13 to 39 of Q6: on this plan's fit a cached re-read weighs a hundredth or less (section 3.2).

What speaks against the choice, and where it is settled. A check of "done" in the worker's own hands took one
agent's pass from 62 to 98 on that check at three quarters of the tokens [account: S3a-9]; property 1 keeps the check
with the program, and D140 and D141 decide how its result reaches a remake. A funnel that prefers precision in what a
worker is given rests on the worker searching again; for one request that ground is broken [account: S5b-25], so D134
gives a view that over-reports and a need that widens it. From the request to the first places no program does it
alone [account: S1-22]: the first of property 5's three kinds of model work. Thinking is output and can be tens of
thousands of tokens a request [account: S4b-17]: D137 sets effort per kind of place.

What repeats v3, and the law that puts it there: the unit of one request (mechanisms 2, 3 and 5); the template first
(mechanism 1); a program as the centre (mechanism 3). What is new against v3: islands by a program's proof and the
bound on width they give; the kind stated apart from the platform's form; closure left open to D130; the laws of the
meter of section 3.2 in place of Q6.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/D/text/ulrich-design-2012.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/churchill-2015/text-from-xml.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/virtualflow-2020/text-from-xml.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t1-cs243/L9.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/costs.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/storm/2605.20563.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/anth-research-system/multi-agent-research-system.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cursor-selfdriving/self-driving-codebases.txt` ;
the blocks S3a-1, S3a-5, S3a-6, S3a-8, S3a-9, S3a-10, S1-3, S1-22, S4b-17, S4b-24, S5b-25 and S5b-34 as accounts: if
the measured figures on coupled pairs (S3a-8) are wrong, property 4 loses its measured support and stands on
mechanism 4 alone; if S3a-5 is wrong, kind (b) is ruled out by the token figures only; assumption: a place can be
written right from text a program prepared often enough to pay; assumption: a program proves enough pairs independent
for most jobs to have several pieces.

**Refuted if.** On the same real places the charge per landed place of one-request workers, all tries, looks and
the naming of places counted, is not below a session's; or most places still answer with a need after one widening;
or a program proves so few pairs independent that most jobs are one island (the kind is then (a) with a good view,
and the design is D134 to D138 and the lanes); or the template does not settle within three generations on most
jobs; or s is above a half on most jobs; or the platform accepts single requests only at a rate below what four
sessions spend.

### D127. Locating: two kinds of answer kept apart; a start set by a model in stages, candidates by a rule table from the kind of change, four doors for what was missed

**Depends on.** D125; D126 (properties 1, 2, 5); the lines L3, L6, L7, L11. It settles places 14 and 71 of the
transfer record's section 4. It replaces v3's D114.

**Alternatives.** (a) A session explores by search and reading (the vendor's way; kit v1). (b) A ranking: a bounded,
ranked part of the map shown to a planner (v2), rules mined from the history of joint change, a counted or learned
ranker of files. (c) v3: a licence per place; candidates from the map's answer to the request's words, grown along
every edge and along history; one small request per candidate (touched? how? what else?). (d) A program's proved
superset alone: everything reachable from the starting places. (e) Narrowing by a model in fixed stages on
program-made summaries, alone. (f) A searching helper of few turns with many calls each, or retrieval as tools in
the worker's own order with a stop rule. (g) The impact-analysis process of software maintenance at full strength:
two kinds of answer that are never mixed and that bracket the truth from above and below; the start set from a model
in stages, joined with what a run executed and with history; the candidate set by a program's rule table from the
kind of each change; every candidate confirmed by the request that would also write it; discovered places let in at
declared points; the five impact sets counted for every job.

**Ruled out.** (a) as the default by D126 (R1); kept as a lane (D132). (b) as the answer: "One can either have precise
suggestions or many suggestions, but not both" (the history-mining paper, lines 567 to 568); at its loose setting
recall is 33 % and precision 29 % (lines 574 to 581) [opened]; and a set that leaves out a place that has to change
"is in fact useless ... the actual modification will be certainly affected by errors" (the impact lecture, line 54)
[opened]. A ranking is kept as a source that adds candidates; a trained ranker is no part of this design (D126,
property 7). (d) alone cannot start: "It is difficult to fully automate the concept assignment problem because
programs and concepts do not occur at identical levels of abstractions" (line 69) [opened]; and a reachable set has
"a likelihood of overestimation" (line 81) [opened], so it is not a list of places to write. (e) alone opens a job
with about half its places missing: on one benchmark the true locations survive in 81.67 % of issues at the file
stage, 58.33 % at the element stage and 50.67 % at the line stage (the staged-narrowing paper, lines 813 to 839)
[opened]. (f): a helper that prefers precision rests on a worker that can search again [account: S5b-25]; a worker of
one request cannot. (c) is kept in two parts (candidates made by a program, over-reported; one request per
candidate). It falls short in four: it follows every edge, with no rule for which relation a change travels along;
its request does not ask the kind of change, which is what makes the next candidates computable; one kind of answer
served both "which places change" and "what may a place read"; and nothing measured it.

**Choice.** (g). Fixed:
1. *Two kinds of answer.* May-affect is a program's superset by reachability on the map; it can prove "not affected"
   and never "affected"; it feeds the reach of a place and the test of independence (D128). Likely-changes (a model's
   naming, history, a trace) only adds candidate places; it never removes a dependence.
2. *The start set* comes from the request by model requests in fixed stages on program-made text of falling size:
   the tree of names, then the skeletons (headers, signatures, fields, comments) of the files named, then for each
   symbol one row: touched, its kind from the closed list of D128, what else it expects to exist or change. All
   requests of a stage go at once. The set is joined with the places a test run executed with the named behaviour
   and not without it, where the request names a behaviour a test can run, and with the loose co-change rules of the
   repository's own history. A request that starts from a failing check or a named symbol starts from the map.
3. *The candidate set* is a program's: for every entry of the template (D129) the rule table names the users: a body
   edit, none unless its contract changes; a face, its callers and overriders on the map before and after; a shape,
   the users of the field, the constructors, the sub- and super-classes; a deletion, all users; a new symbol, none in
   the base. Where a build or type check exists the template is applied as stubs and checked: the failing sites are
   certain places. An edge marked "maybe" is followed as "yes".
4. *No separate confirming pass.* A candidate is fired in the width as a place of kind adapt; "no change needed" is
   one of its legal answers and then counts it into the false-positive set at the price of one request.
5. *The reach* of a place is a walk from its own text over every edge kind, callers as well as callees, each read
   marked proved or maybe; computed when asked, from stored direct edges and per-symbol summaries made once per
   content version. No table of all pairs is kept (place 71).
6. *A missed place gets in by four doors*, each a declared point of D130: a worker's need; the guard at acceptance
   (an edit outside its own text or to a face no entry lists, D131); a failed check, mapped by the rule table to the
   producer of the face used at the failing site as well as to the site; the strict co-change rule at the hand-back
   (a look, handed to P3).
7. *Counted per job:* the start, candidate, actual, discovered and false-positive sets, and from them inclusiveness,
   change rate, S-ratio and amplification.
Parameters: the text shown per stage; the thresholds of the loose history rules (support 1, confidence 0.1 to
start). Optional spending, each with a switch: candidates reached only over "maybe" edges; the last naming stage
sampled several times and merged; the recording test run where the tests are slow. Token-saving mode when the budget
binds: a confirming pass on the weakest model before the writer's model is used.

**Why.** Mechanism 1, the impact sets and the law of adequacy. A starting set is grown into a candidate set; what is
found only while implementing is the discovered set, "an underestimation"; candidates not touched are the
false-positive set; the error is "(|DIS| + |FPIS|)/|CIS|"; inclusiveness is 1 only if the actual set lies inside
the candidate set; "For a larger CIS, the probability of identifying all actual impacts is higher; the down side is
that many false positives are encountered"; the candidate set may be built incrementally: "only SLOs that are
actually impacted by the change request are put in the CIS. The identification process is recursively executed"
(the lecture, lines 20 to 54, 86) [opened]. Condition: "one can implement a CR in many ways, the AIS set is not
unique" (line 20): recall against one landed change understates. Size in its field: none. In the kit [mine]: a false
positive a program makes costs no tokens; one that is fired costs a request of r P + t + 5 o. With L11's P = 20 K, a
candidate's tail of 1 K and answer of 0.1 K that is 1.7 K to 3.5 K fresh-input equivalents, against 14 K to 16 K for
a written place (tail 4 K, answer 2 K): 12 to 22 % of it. With S the share of fired candidates that do change, the
false ones add (1/S - 1) times that to the writers' charge: 12 to 22 % at S = 0.5, about 110 to 200 % at S = 0.1,
and six to eleven times the writing at L6's upper end of 50 candidates a place. So S is this decision's binding
limit, and its price is why candidates are sorted into certain, proved-edge and maybe-edge, the last being optional.
One pass costs fewer tokens than a cheap confirming pass followed by the writer when S > 1 - C_c/C_w, C_c/C_w being
the weak model's weight against the writer's (0.15 to 0.51 by L3): above S of 0.49 to 0.85; in time one pass is
always shorter by one request. Missing: S and the discovered set by class on past changes (measurement 10), and on
real jobs (54).

Mechanism 2, narrowing in stages. "using the prompting-based or the embedding-based retrieval method alone can
locate the ground truth file in 78.7% and 67.7% of cases respectively. This can be further improved by combining
them to obtain 81.7%"; "by using the complete file content, not only is the cost much higher but also the number of
localized groundtruth issues is reduced"; four samples merged keep 56.33 % at 342 lines where one keeps 50.67 % at
189 (lines 832 to 839, 873 to 876, 895 to 897) [opened]. Law: what survives is the product of what each stage
keeps; unlike locators together keep more than either; more text per stage kept less. Condition: one benchmark of
Python issues, one model, one known patch per issue. So the figures are not the kit's; the arrangement is carried,
and the doors exist because a start set of this kind is far from inclusive.

Mechanism 3, the rule table. "When the body of a method M is edited, we perform escape analysis ... If yes, the
callers of M ... are identified as affected blocks. Otherwise, the change is localized to the method and there are
no affected blocks. If the signature of a method is edited, the callers and methods related to it through
method-override relation in the inheritance hierarchy are affected"; "We assume that there is no use of a newly added
class or an import in the code" (the planning paper, lines 532 to 550) [opened]. Condition, the problem's: rich in
"statically typed languages like C# and Java", harder in "Python (without type hints) or JavaScript"; not handled:
"data flow dependencies, complex dynamic dispatching ..., algorithmic dependencies ..., and various execution
dependencies", and "configuration files, metadata files, project setting files" (lines 1543 to 1567) [opened]: these
are the "maybe" edges and the places of kind conf. That system applies the table after each edit, serially ("it
currently focuses on updating one block at a time", line 1578) [opened]; the kit applies it before the writing,
which is possible only where the kind is known beforehand: the reason the naming row carries the kind and the
template carries every face. Size there: rules and model left 2 of 672 target blocks unedited [account: S1-24].

Mechanism 4, supersets. "Because a CFL-reachability problem can be solved in an approximate fashion by treating it
as an ordinary reachability problem, this provides an automatic way to obtain an approximate (but safe) solution,
via a method that is asymptotically faster" (linear against cubic); "Interprocedural slicing is log-space complete
for P" (the reachability report, lines 79 to 90, 122) [opened]: precise locating does not spread over workers; it
is a program's time inside s. "Generally, a call graph captures no information flowing via returns" (the lecture,
line 93) [opened]: hence callers are followed too. The matched-call rung is built only if the plain reach swallows
the map (measurement 9); its cost is a program's seconds [account: S1-10].

Mechanism 5, a check as a door, never the only one. "Build errors often pinpoint the location where an error is
detected, but they may not necessarily coincide with the actual required fix location" (lines 1123 to 1126)
[opened]; changes of behaviour that break no rule are not flagged at all [account: S1-26].

Mechanism 6, history. Loose: suggestions in 66 % of queries, recall 33 %, precision 29 %, a right one among the top
three in 70 %. Strict: a warning for "only one out of every 33 missing items", right in two of three, a false alarm
in 2 % of finished changes; new features "cannot be predicted from history" (lines 574 to 593, 621 to 623)
[opened]. Condition: the repository has a history of separate commits (the problem's). Mechanism 7, a run: "(i)
execute the program once with a feature and once without the feature; (ii) mark portions of the source code that
were executed the first time but not the second time" (the lecture, line 69) [opened]: exact for that run, an
under-report [mine]; it needs code that runs and tests (measurement 27). Mechanism 8, place 71: a stored table of
all pairs reached "226 million" rows at a million nodes (the provenance-store paper, line 840) [search] and was
replaced by walks on demand, about twice as slow per question [account: S5b-14]; a code map has long chains through
shared helpers, which is worse than that field's case.

Time [mine]: the two naming stages are two request-times in series before the head (1 to 3 minutes at L3's 30 s and
90 s); they are part of s. Against the choice: a view chosen for precision [account: S5b-25] (D134 settles the view;
here a miss is a missed place); with no clue in the request, agents that search did better than fixed stages
[account: S1-23], hence the lane of D132. Repeats v3: one request per candidate (the lecture's incremental
approach); a program's over-report (the law of adequacy).

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t4-impact-lecture/lecture4.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/agentless/paper.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/codeplan/paper.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/zimmermann/paper.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/C-codestruct/C9-reps-graph-reachability/reps-tr1386-iisc.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/aiida-2020/text.txt` ;
the blocks S1-9, S1-10, S1-13, S1-16, S1-24, S1-26, S5b-14, S5b-25 and S4b-13 as accounts: if S5b-14 is wrong about
the lazy form's speed, reach is still computed on demand and only its time changes; if S1-26 is wrong, a failed
check is a better door than said and nothing else changes; if S4b-13 is wrong about a language server answering
exactly, fewer edges are proved; assumption: a model shown skeletons names the kind of change at a symbol rightly
often enough for the template to be written on it; assumption: users over proved edges hold most of the places that
have to adapt.

**Refuted if.** On real jobs places the job needed are found only by the whole check or after the hand-back on most
jobs, the four doors notwithstanding; or the fired candidates cost more than the writing on most jobs at every
setting of the switches; or so many edges are "maybe" that the reach of most places is most of the map; or the kind
landed differs from the kind named at more than about a third of places.

### D128. The test of independence and the cut: read and write sets over typed locations, false dependences removed before grouping, pieces as what remains connected

**Depends on.** D125 (one writer per text); D126 (properties 1 to 4); D127; L3, L4. It settles places 11, 12 and 63.
It replaces the cut of v3's D113.

**Alternatives.** (a) A planner model names boxes and borders (v2), a chain of planner models, or a manager model
that splits by file and gives coupled files to one engineer. (b) Borders on the container: by file, folder or owner,
dependent edits grouped. (c) The genome field's cut at full strength: equal pieces with fixed borders along a
coordinate, their number a multiple of the slots. (d) v3: a program cuts into places "by a fixed rule", with no test
stated. (e) A split on demand: a worker hands off its largest independent part after k start costs. (f) The
compiler field's way at full strength: read and write sets over typed locations; every pair of places tested by a
ladder of conservative tests with two answers; false dependences removed, not obeyed; the pieces are the connected
components of what is left; the width is computed from that graph before the run. (g) Decomposition slices: the
places that lie in one output's slice only. (h) A model writes the rule that cuts and a program applies it.

**Ruled out.** (a): "91.4% of k=4 tasks are single-file, yet 50.0% still carry dependency signals and 21.7% of
first-round tasks overlap another's file scope ... once the manager can no longer partition the repository into
disjoint units, additional engineers create contention faster than useful parallel work" (the version-check paper,
line 569) [opened]; kept from it is the manager's rule, "Files with strong or circular dependencies are grouped
together and assigned to the same engineer" (the dependency-graph paper, line 65) [opened], run by a program. (b): a
container's border says nothing of reads; the field uses it for changes "very narrow in scope, preserving local
semantics" (the large-scale-change chapter, line 130) [opened]; its legality rule is kept (mechanism 5). (c): its
condition is content that can be cut anywhere along a coordinate that says what is near ("the extremely large size
of the human genome ... enables achievement of near-embarrassingly parallel execution", the balanced-regions paper,
line 72) [opened]; code has neither (the problem's). Its arrangement is kept (borders fixed before the work, every
later step per piece, what spans taken out first); its rules of equal length and of pieces per slot fail. (e) needs
a worker that holds a piece and hands parts off, which is a session; for a worker of one request the start cost its
bound is built on is one request [account: S1-41]; kept inside an island's session. (g) waits: its guarantee is for
an exact dependence graph of one procedure (the slicing survey, lines 2729 to 2762) [opened], and the share of
places in one slice only is not known (measurement 6). (h) fits a repeated edit only (D132). (d) is right in kind
and states no test, no kinds of dependence, no definition of a place and no bound on width.

**Choice.** (f). Fixed:
1. *Locations.* A location is a named thing an access reads or writes: the body of a symbol; its face (name,
   signature, type, visibility, registering marks, and its contract line); the shape of a type, field by field; one
   entry of an accumulating list (imports, a registry, exports, routes, a changelog, a manifest); a key of a file
   that is not code, or the whole file where no key can be told; a name that does not exist yet.
2. *A place* is one unit of own text of one kind from the closed list: body, face, shape, new, delete, entry, conf,
   test, adapt, text. It is never cut inside a body, and units the map ties as one (a declaration with its
   definition, an overload set) close a place together. Its write set is its own text; its read set is its reach
   (D127), each read proved or maybe.
3. *The test.* Places a and b are independent if and only if W(a) meets neither R(b) nor W(b), and W(b) does not
   meet R(a). A program answers "independent (proved)" or "may depend", by a ladder, cheapest first: no file and no
   symbol in common; no path on the map between the written locations of one and the reads of the other; the same
   over matched calls where that rung is built; whatever is left may depend. Every rung is never wrong in the
   direction of "independent". Answers are remembered under the content versions of the two places.
4. *Removal before grouping.* A "may depend" is removed where its kind allows: an output or anti dependence on an
   accumulating list becomes a reduction; one on a new or scratch name becomes a reserved private name; a read of a
   face that another place of the job changes becomes a read of the template's entry; a spanning rename or
   replacement becomes a forwarding form where the language has one (all D129). Not removable: a read of a body that
   another place rewrites; a place that exists only if another's decision goes one way; every "maybe" from a name
   that does not resolve.
5. *Pieces.* The connected components of what remains. One place alone is a place. Several are an island, written by
   one hand (D132), unless every edge among them is an order the head declares one-way; then they are ordered places
   (D130). A ring is always an island.
6. *How many, how large.* n and c are the job's; no rule of pieces per slot is set. The greatest width (the largest
   set of pieces none of which waits for another) and the depth are computed from the graph before the run and
   reported. A place above S tokens of own text is cut only at inner borders whose parts are proved independent;
   else it is one hand's. S and the packing of small places into one request are D143's.
7. *One writer.* Before a generation a program shows that no location is written by two places; a plan that fails is
   refused and the two places are made one.
8. *Each stage has its own unit:* locating by file and symbol, writing by place, checking by test.
Parameters: S; whether the matched-call rung is built.

**Why.** Mechanism 1, what a dependence is. "Data dependence exists for a dynamic instance i and j iff either i or j
is a write operation; i and j refer to the same variable; i executes before j", in three kinds: true, anti, output
(the parallelisation lecture, lines 335 to 356) [opened]. The test of item 3 is that definition on two sets [mine].
Condition: both sets can be listed before the write. W follows from the kind (D127). R is what the request was
given, because the unit has no tools: "Since functions can only interact with each other by way of requesting
dependencies, functions that don't depend on each other can be run in parallel and Bazel can guarantee that the
result is the same as if they were run sequentially"; a read "without a registered dependency" can "cause incorrect
incremental builds" (the build-engine page, lines 61 to 64, 83 to 86) [opened]. Held by a choice (D126, property 1),
with one hole that is the platform's: what a model takes from its training is registered nowhere.

Mechanism 2, what an analysis can say. "Memory Disambiguation is Undecidable at Compile Time"; "No solution [->] No
data dependence; Solution [->] there may be a dependence"; "Typically solving many tiny, repeated problems ... Use
memoization to remember the results of tests performed ... Apply a series of relatively simple tests ... Backed up
by a more expensive algorithm"; "A single missed dependence renders loop not parallelizable ... Ask users for help
on unresolved dependences" (the compiler course, lines 209 to 233, 300 to 313, 499 to 502; the arrows are lost in
the copy) [opened]. Size in its field: none. In the kit [mine]: n(n - 1)/2 pairs, 45 at n = 10 and 4,950 at n = 100,
each rung a set operation: a program's milliseconds and no tokens. Missing: the share of pairs proved (measurement
7) and of edges that are "maybe" (8).

Mechanism 3, removal. "Any anti- and output- loop-carried dependences" are eliminated "by assigning in local
context"; a reduction needs "Only associative operations" and "The result is never used within the loop", with one
partial result per processor combined after a barrier (lines 726 to 797) [opened]. Conditions: whether the
combining is free of order is the problem's; that no place reads the combined list during a generation is a choice.

Mechanism 4, the grain. "Parallelizing innermost loops will slow down the program! Outermost loop parallelized";
"DoAll loops have 'barriers'" (the compiler course, lines 448 to 468) [opened]. Law [mine]: time is at least the
serial part plus the spread part over p, plus starts times the start cost, plus barriers times their wait. In the
field the start cost forbade a fine grain; a helper session here wrote first after a median 209 s [account: S1-7].
A worker of one request starts at r P tokens and one latency, so the grain can be the place. The field's law of
piece size ("Very few, large chunks will lead to a high per-task runtime but an unevenly balanced workload, whereas
many little files will result in a large task scheduling and tool initialization overhead"; regions at "twice the
number of cores"; a job of 225 and 469 tasks falling from about 90 % to about 70 % efficiency between 8 and 16
nodes: the map-reduce paper, lines 70, 100; the balanced-regions paper, line 72) [opened] balances slots that cost
while idle. Here an idle slot spends no tokens, and time is about the larger of the longest piece and all work over
p: so the count is not tuned, and the small job is a lane (D132).

Mechanism 5, the legality of a piece and the bound on width. "individual shards should be committable independently.
This means that they don't have any interdependence or that the sharding mechanism can group dependent changes (such
as to a header file and its implementation) together" (the chapter, line 286) [opened]. By coupling stratum, low,
medium, high, the shared workspace passed 97.7, 94.4 and 70.9 %, one agent 77.7 and 59.5 %, separate copies 82.1,
89.0 and 36.3 % (the version-check paper, line 564) [opened]: the more coupling, the more the arrangement decides.
Size here [mine]: a job whose largest island holds a share h of the writing is at most 1/h times faster than one
line, whatever the width: 4 at h = 0.25; at L4's three values, with all islanded places in one island, the bound is
s alone, 4, and 1.

Mechanism 6, two coupled changes (place 63). One agent holding both requirements passed 62 % and 86 %
(contradictory, complementary); two unaware workers 16 % and 57 %; the best synchronised form 32 % and 77 % at 2.23
and 1.39 times the tokens, and it "still trails the single-agent oracle by 30 and 9 percentage points"; "in 58% of
contradictory failures each agent's half passes its own tests but no combination of the two patches passes the joint
tests"; "53% of complementary failures merge successfully but fail because the two halves diverge on a name,
signature, or data shape" (the two-requirements paper, lines 321, 327, 329) [opened]. So what must change in two
ways is an island, and what must agree on a shared name or shape is the template's (D129). Condition: instances
"selected to require coordination" (line 348) [opened]; two agents; the form used here, workers of one request with
the shared part fixed first, was not measured there.

Mechanism 7, the face. A per-file summary "is stable over modifications to function bodies"; "typing inside a
function's body never invalidates global derived data" (the analyzer's architecture, lines 165, 174) [opened]: a
place of kind body changes no other place's inputs. Condition: a face that syntax gives; broken by inferred types,
re-exports, macros and registering marks [account: S1-29]: those faces are "maybe".

Against the choice: over-reported reaches merge transitively and can chain a job into one island [account: S5b-7];
measurement 10 gives the largest set of places whose reaches meet. Repeats v3: a program cuts; "B needs what A
writes" orders (any order is legal that keeps every true dependence forward [account: S1-6]).

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t1-mit6189/lec11.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t1-cs243/L9.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t3-skyframe/skyframe-content.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t3-rustanalyzer/architecture.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/storm/2605.20563.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/caid/2603.21489.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/parallact/2611.00314.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/churchill-2015/text-from-xml.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/halvade-2015/text-from-xml.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t4-swegoogle/ch22.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/C-codestruct/C8-tip-slicing-survey/tip94.txt` ;
the blocks S5b-7, S1-41, S1-6, S1-7, S1-29, S2-39, S3b-4, S3b-5 and S3b-8 as accounts: if S5b-7's merging rule is
wrong the pieces are still the components, which is graph arithmetic; if S1-29's list of broken cases is too short,
more faces are wrongly taken as fixed and the guard of D131 shows it; assumption: the write set of a place follows
from its kind; assumption: most "may depend" between the places of one job are of the removable kinds.

**Refuted if.** On real jobs the largest island holds more than half the places on most jobs; or more than about a
third of accepted answers turn out to have changed a face or needed a body that the cut called independent; or the
whole check fails on most jobs for faults between places the test called independent; or workers of one request
with the shared part fixed in a template pass complementary pairs no more often than two unaware workers did.

### D129. What spans borders: a template of keyed entries written first; every read served by its last writer; reductions and forwarding forms in place of a second writer

**Depends on.** D126 (properties 2, 3); D127; D128; L5, L11. It settles places 13 and 64. It replaces the template of
v3's D113.

**Alternatives.** (a) Talk: messages or sync points between running workers, a meeting on one transcript, every
worker reading every other's trace. (b) The spanning item sent to both sides and reconciled afterwards: by score, by
a rule, by a merging model. (c) A piece of its own, done first with both sides together: the spanning piece; stubs
committed before any delegation; v3's template by one head. (d) A read-only margin of the neighbour from the base, a
finding in the margin assigned by position. (e) The border moved into a gap, or regions that overlap or hold copies.
(f) Removal by form: a reduction; a forwarding form. (g) A first pass in which every worker reports what all need,
one task joins, a second pass works on the result. (h) Decisions recorded as text that code points at through a
reference a program checks. (i) The compiler field's value rule at full strength, with (c), (d), (f) and (h) inside
it: for every read, who writes it last decides where its text comes from.

**Ruled out.** (a): "only 67%/68% of the messages are ever read, 21%/23% are read before the recipient's first edit";
"61% of runs with a concrete agreement still produce a merge conflict, and those runs pass at only 19%" (the
two-requirements paper, lines 2788, 2790) [opened]; a worker of one request has no gap in which to read a message
[account: S4b-24]. (b): two writers on one text (D125); "the reconciler remains below the sequential AB baseline's
54% contradictory success" (line 326) [opened]; in the genome field the doubles are one finding made twice and "are
rarely observed" (the map-reduce paper, line 46) [opened], where two workers' edits are two different findings.
(d) alone gives the base text where the neighbour is being changed, which is the wrong value (mechanism 2). (e)
alone: a coupling across files has no gap [account: S3b-4]. (g) as the default costs every place a second request;
it is what a generation is when the first was not enough (D130). (c) is kept; it had no rule for which reads the
base serves, no form of an entry, and neither conventions nor forwarding.

**Choice.** (i). Fixed:
1. *The template* holds what more than one place must agree on, as keyed entries: face (the new signature as a stub
   the build accepts, its contract line, the old and new name, a forwarding form where the language has one); shape;
   name (a reserved new name with the place that owns it); list (an accumulating location declared reduced: the form
   of one entry and the order-free rule that combines them); convention (a decision several places lean on, with the
   check that holds it, or "no check"); order (b after a). An entry has a key that does not move with the text (the
   symbol's id), the places it bears on, and the entries it leans on.
2. *Who writes it:* the head, as one request, from the request, the start set with its kinds, the skeletons of
   those places and of the users the rule table names, and the conventions the base already follows; where the
   start set exceeds one request, by levels (the top entries, then one head per part with the top as fixed text).
3. *Checked by programs before the generation starts:* every name resolves or is reserved exactly once; the
   entries' graph has no ring; applied as stubs the template builds where a build exists; every written location
   has one owner. A template that fails goes back to the head; no worker starts on it.
4. *The neighbour's side*, per read, by its last writer. No place of this job writes it: the base text. Another
   place of this generation changes its face: the entry, never the base text of that face and never unaccepted
   text. Another place rewrites the body this place has to read: an order entry (the successor starts after
   acceptance and is given the accepted text) or, if each needs the other, one island.
5. *Reductions.* Each place returns its own entries for a declared list; a program combines them after the
   generation's places are accepted; no place reads the combined list meanwhile. A list whose entry depends on the
   whole list (a unique number, a priority) is not reduced: the head fixes those values as entries.
6. *Forwarding.* A spanning rename or replacement in a language with aliases or wrappers is three steps: the alias
   by a program with the template; the users as adapt places in any order, each right against either name; the
   removal by a program before the whole check.
7. *At the border* a place writes its own text only; what it would change beyond is a need (D130), and a program
   cuts it off (D131).
8. *Conventions.* A worker may lean on a convention only if it is an entry or a check a program runs.
Parameter: the entries a place is given (its own, and those its reads touch). Optional spending: none.

**Why.** Mechanism 1, the three devices of one field. A unit of its own for what spans: "The addition of an
artificial chromosome strictly for reads spanning subregions (including interchromosomal reads) allows for
parallelized deduplication without the need for a costly merge step". A margin: "at both ends of each region, we
include a 3 kilobase overlap of the adjacent region", a double being assigned "based solely on the location of the
variant call and its position relative to the fixed subregion boundaries". A table for the whole built in parts:
"generating covariate tables for each subregion and merging them into a single recalibration table for the entire
sample ... producing identical results" (the balanced-regions paper, lines 49, 50, 72, 89) [opened]. A copy in both:
"two intermediate key, value pairs are created, one for each chromosomal region" (the map-reduce paper, line 42)
[opened]. Condition for the first: what spans can be named before the pieces run; a program names it for faces from
the kinds, and nobody names coupling of behaviour that no edge shows (the problem's). Size there: 3 kilobases on
regions of about 3 million, a thousandth [mine].

Mechanism 2, the last writer. "Who did the last write on the location read? Same processor [->] just read the local
copy; Different processor [->] get the value from the writer; No one [->] Get the value from the original array"
(the parallelisation lecture, lines 1112 to 1118; arrows lost in the copy) [opened]. In the kit [mine]: the value of
a writer that has not run can be had only where it is fixed beforehand. A face can be fixed beforehand, which is
what the template is for; a body cannot, hence an order or one hand. Missing: reads by last writer in the three
classes on past changes (measurement 12).

Mechanism 3, the neighbour's change as a short text. "a message describing the scripted change, averaging about 130
tokens ... the mean interference count fell from 2.50 to 0.04, a 98% reduction ... the result assumes a complete and
accurate description of the change"; "For return-type changes, the informed agent still averaged 0.13 failures per
run despite seeing the new interface"; the count is of tests that fail joined and not alone, and "Both sets come
from the same combined test suite" (the interference paper, lines 116, 160, 161) [opened]. Condition: a complete and
accurate description. There it was written from the finished change; here the head writes it before the body
exists, so it is a decision, and its completeness is tested on the accepted text (D131's face test). Size here
[mine]: about 0.13 K a changed neighbour; three are 0.4 K of a tail; a template of 10 entries is 1.3 to 2 K, of 100
entries 13 to 20 K, the top of L5; written by the head at 5 to 1 that is 6.5 K to 100 K fresh-input equivalents,
some 7 % of the writing of 100 places at 15 K each. Its writing is one request's output and lies in s; by levels
the parts' entries are written at once.

Mechanism 4, stubs before any delegation: "adding minimal function stubs when required by the task. These
preparatory changes are committed to the main branch so that all subsequent engineer branches are created from a
consistent base state"; the manager is told to "add them with clear docstrings and `pass` statements" and to write
no bodies (the dependency-graph paper, lines 68, 553) [opened]. Mechanism 5, an owner named: with the partner's
requirement known "85% assign ownership of the contested code, and merge conflicts fall from 65% to 15% of runs",
passes at 61 % against 29 % (line 2791) [opened]; the cutting program holds every write set, so every text has its
owner before the width (D128, item 7). Mechanism 6, the forwarding form: "type aliasing and forwarding functions
are invaluable for allowing existing users to continue to function while we introduce new systems and migrate users
to them non-atomically. For languages that lack these features, it is often difficult to migrate systems
incrementally" (the chapter, line 210) [search]. Condition: names and types, not behaviour; the language's.
Mechanism 7, a recorded decision: "The problem is two pictures of reality, and merge tooling can't fix a
disagreement. Instead, we have agents record decisions in shared design docs. Code that depends on a decision
carries a compile-checked reference back to its doc" (the swarm account, line 102) [search]: the entry's key is
that reference and the face test the program that checks it; a convention with "no check" has none, and says so.

Against the choice: an entry seen did not remove every return-type fault; a fault of three or more places together
is not covered [account: S3a-7]; a wrong entry spoils every place that bears on it until a check notices, which is
why item 3 exists and why D143 decides whether one piece runs first. Repeats v3: one head writes the template
(mechanisms 1 and 4); a shared list combined by a program (the reduction); stubs built against their users.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/churchill-2015/text-from-xml.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/halvade-2015/text-from-xml.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t1-mit6189/lec11.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/passes-alone/2609.25396.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/caid/2603.21489.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/parallact/2611.00314.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t4-swegoogle/ch22.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cursor-swarm-econ/agent-swarm-model-economics.txt` ;
the blocks S4b-24, S3b-4, S3b-6, S5b-4, S5b-37, S2-41 and S1-47 as accounts: if S4b-24 is wrong and a single request
could be reached by a message, talk is still ruled out by the opened sizes; if S1-47's limit of the forwarding form
is wrong, more spanning changes can be forwarded; assumption: most of what the places of one change must agree on
is names, shapes and contracts that one head can fix first.

**Refuted if.** More than about a third of places answer with a need for the template in the first generation; or
faults that belong to two places are found by the whole check on most jobs although both places kept their
entries; or accepted bodies contradict their entries often enough that the face test refuses more than about a
fifth of answers; or the template's writing takes more than half of a job's elapsed time on most jobs.

### D130. When the plan is made: closed generations, three declared points, release by inputs with no barrier inside, one barrier at the end

**Depends on.** D126 (property 3); D128; D129; L5, L7, L10, L17, L18. It settles places 3 and 15. It replaces the
closed generations of v3's D113.

**Alternatives.** (a) The whole plan fixed before the run and nothing let in. (b) The plan grows with the work:
obligations added after every edit, any place adding places at once. (c) Levels, each closed by a barrier and a row
of gates. (d) v3: closed generations; every need waits for the round's end, a place that asks no new shared
decision is served at once. (e) Rounds, each planned from the last one's results; levels planned when reached.
(f) The laboratory engines' form at full strength: structure changes only at points declared beforehand, each with
the rule a program runs, and an explicit close; inside, release by inputs and no barrier; an insert only where
nothing that depends on the changed point has started. (g) No closure: every write tested against the versions read.

**Ruled out.** (a): a start set is far from inclusive (D127), and a plan with no door "will be certainly affected by
errors" (the impact lecture, line 54) [opened]. (b): the built system is serial ("one block at a time", the planning
paper, line 1578) [opened]; with many writers a place added while its neighbours are written gives two pictures of
one state; kept from it is the closed list of what a worker may hand back. (c): a level lasts as long as its slowest
piece; without the barrier "when tasks of one generation terminate, those of the following generation immediately
starts executing. This eliminates the idling of cores for all generations but the last one" (the pilot paper, line
430) [opened]. (g) refuses paid work, more with width: acceptance 81.2 % at four writers and 67.1 % at eight (the
version-check paper, line 563) [opened]; kept as a guard (D131). (d) is kept; it had one barrier for everything, no
test for "served at once", no bound, and no word on when an entry stops being open.

**Choice.** (f) on (d)'s generation. Fixed:
1. *A generation* is one closed version of the template on one base. It starts when the template's checks pass
   (D129, item 3). It ends when every place is accepted, finally refused or held as a need. Then, in this order: the
   reductions, the forwarding removals, the whole check once. Every request carries the one tag of D149, point 1 (job,
   generation, wave, place key, variant, try with its class, kind of start, attempt number); an answer of an older
   generation is refused.
2. *Inside: no barrier.* A place is ready when its entries are closed, the base is fixed and every place it is
   ordered after is accepted; a ready place is released at once. A look starts when its answer exists. A wave is a
   count and not a barrier: a request's wave is the number of the pass of its place in this generation, and a wave has
   ended when every request that carries its number is closed; that end and the generation's two borders are the
   controller's points of control (D144).
3. *Three declared points*, each a kind of answer with its program rule. A need for text: answered inside the
   generation by D134, the place fired again in the next wave. A found place that asks no shared decision (an edit
   shown to be needed outside the worker's own text; a failing site; a candidate of history): admitted at once as a
   new place if its write set meets no read or write set of any place fired or accepted in this generation and it
   needs no new entry; else held. A need for the template (a face has to change, an entry is wrong or missing, an
   order or an island has to be added): held to the end; the entry is marked contested, places that bear on it are
   no longer fired, and answers already in flight on it are neither applied nor thrown away until the close.
4. *The close.* All held needs go to the head together. The head amends entries or lets them stand. A program lists
   what runs again by D150's walk (its rule 6): every place whose request was given a text that changed, cut where a
   remade place's outward text is unchanged. Since an open entry is given only to the places it bears on (D135, point
   5), that is the places that bear on a changed entry and those ordered after them. Every other accepted
   answer stands. That is the next generation.
5. *Final entries.* An entry is final once every place it bears on has answered with no need against it and every
   entry it leans on is final; a program declares it at that moment. D143 may start work early on final entries only.
6. *A bound.* Three generations; a job not closed by then leaves the width (D132).
7. *The order of release* is the partial order of the true dependences and nothing else; which ready place goes
   first is D146's.
Parameters: the bound of 3; what counts as "no shared decision" beyond the test of item 3. Optional spending: none
of its own (the early start is D143's).

**Why.** Mechanism 1, declared points. "By default, Snakemake determines the entire DAG of jobs upfront, before the
first job is executed. However, sometimes the analysis path that shall be taken depends on some intermediate
results ... one can make use of Snakemake's conditional execution capabilities ... This function is re-evaluated
after the checkpoint has been executed (and its output files are present)" (the engine's article, line 1131)
[opened]. Law [account: S2-42]: the set of work is fixed but at declared points, each naming the result it waits
for and the rule a program runs again; an open set has an explicit close; a loop carries a bound. Condition: the
points can be named before the run. In code any place may find work (the problem's), so what is declared here is
the kinds of need and their rules, not the places. Size in its field: no text measures the forms against each other
[account]. Missing: the share of places that raise each kind of need, and at how many points (measurement 51).

Mechanism 2, release by inputs. "A unit v_j is eligible for delegation only if all its dependencies have been
satisfied" (the dependency-graph paper, line 63) [opened]; a group of tasks that has to wait for capacity is "a
`generation'", and time at best is generations times one task (the pilot paper, line 185) [opened]. Law [mine]: with
a barrier a generation lasts as long as its slowest place; without one only the job's last places trail. An idle
slot spends no tokens here, so the barrier's price is time, and tokens only where a wait outlasts T_L and a prefix
is written again. Size here [mine, an illustration with assumed inputs]: a job takes about t_loc + G (t_head + d
t_req + t_chk). With two naming stages and a head of one request-time each, d = 1 and a whole check of 120 s, that
is 270 s at G = 1 and 690 s at G = 3 for requests of 30 s, and 570 s and 1,350 s for 90 s. Each further generation
costs 210 s or 390 s. That is the price of holding a need, and what the second rule of item 3 saves each time it
applies.

Mechanism 3, the condition of an insert. Workflows may be "generated dynamically, so that jobs can define further
jobs during execution" (the workflow-engine paper, lines 247 to 249) [opened]; in the system that lets a task insert
work before its children, the insert is allowed only while every child still waits [account: S5a-17]. And for a
write outside what was declared: "execute(m) only if Covers(I, m) [or] [Promotable(I, m) [and] Admit(Promote(I, m))
succeeds atomically] A rejected promotion leaves [the intent] unchanged. Therefore failed speculation cannot
silently expand existing authority"; "A narrow declaration improves parallelism but risks blocking a legitimate
supporting edit. A broad declaration improves recall but may serialize unrelated work" (the claim-plane paper, lines
35, 53; symbols lost in the copy) [opened]. The second rule of item 3 is that promotion with D128's test as the
admission. Size there: six pairs, "not a publication-grade effect estimate" (line 109) [opened].

Mechanism 4, closure. Preparation is not repeated while the run lasts: "Repression of new origin licensing during
the S phase is important to avoid re-" replication (the origins review, line 143) [search]; the fault has two
sides, too few starts prepared and the same stretch done twice [account: S6a-3]. In the kit [mine]: with a share u
of places found during a generation, closure delays u of the work by one generation; without closure every found
place needs a guard against a second writer; the test of item 3 is that guard for the class that needs no other.

Mechanism 5, rounds. "the Planner is limited to planning only within one iteration at a time", replanning from the
last iteration's results (the function-calling paper, line 435) [opened]: the number of generations is the depth of
what cannot be known beforehand. Mechanism 6, a place whose input is not ready is never started and held: a
suspending scheduler "is better than a restarting scheduler only if the cost of avoided duplicate work outweighs
the cost of suspending tasks" (the build-systems paper, lines 1070 to 1072) [opened]; a single request cannot be
suspended at all, and remaking it costs at most its tokens.

Against the choice: "A plan fixed before the run cannot adapt to what is found" [account: S1-25], which the points
answer only for what a worker or a check can name; every surprise about a face costs a generation; a system of
hundreds of writers that dropped per-step gates accepts a steady error rate instead [account: S5b-34], which is
D143's question. Repeats v3: closed generations (mechanisms 4, 5); a place that asks no shared decision served at
once (mechanism 3), now with its test.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/A/snakemake/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/A/radical-pilot/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/caid/2603.21489.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/claim-plane/2607.21909.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/toil-2017/squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/llmcompiler/2312.04511.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/bsac/paper.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/courtot2018-dormant-origins/text.txt` ;
the blocks S2-42, S2-3, S2-8, S5a-17, S6a-3, S3a-29, S3b-12, S2-41 and S3b-20 as accounts: if S5a-17's condition is
not what that system's code holds, the test of item 3 still rests on the opened promotion rule; if S2-8's figures
for a barrier's cost are wrong, the direction stands on the opened pilot paper; assumption: most needs are raised
by the first answers of a generation, so that few places are lost to a contested entry.

**Refuted if.** More than about a third of places raise a held need in the first generation; or generations do not
settle within three on most jobs; or places admitted at once are later refused by the guard, or named at a failed
whole check, more often than places of the plan; or the wait for the last places is more than half of a
generation's time on most jobs.

### D131. Joining: the cut is the admission, four tests at acceptance, one copy assembled in any order, one whole check; a fault of the join found by substitution against the base

**Depends on.** D125 (the person's files change once); D128; D129; D130; L8, L9, L19. It settles places 6, 47 and 61.
It replaces v3's D118.

**Alternatives.** (a) A session or a merging model joins at the end (v2). (b) Separate copies landed one at a time
through the tests; a branch and a pull request per worker. (c) One shared workspace, every write tested against the
versions read. (d) Admission before the write on declared reach, with frozen patches. (e) v3: all accepted changes
of a generation applied to one copy in any order, the whole check once, a failure traced "by splitting", a failing
pair made one place. (f) The train: the union of affected tests once, each failing test run again per change.
(g) Every pair of finished pieces joined and checked in the background. (h) Interference told with no run, by
comparing slices or by pairs that read each other's written text. (i) All three points of testing in one line,
each at the strength its field has: before (the cut), at acceptance (tag, versions, own text, face), after (one
whole check), and a ladder for the fault of a join that ends in substitution against the base.

**Ruled out.** (a): the reconciler stayed below a single hand-off (D129); agreements did not prevent conflicting
edits (the two-requirements paper, line 2790) [opened]. (b): "the main branch remains the single source of
integrated state" through merges one at a time (the dependency-graph paper, line 68) [opened]: a step every piece
passes singly; time 2.29 and charge 4.26 times one agent's at four writers [account: S3a-5]. (c) alone: acceptance
falls with width (D130), and "Version tracking catches file-level conflicts but not semantic ones" (the
version-check paper, line 135) [opened]. (d) alone: "Unknown overlapping writes fail closed. Broad scope overlap is
not optimistically treated as independence" (the claim-plane paper, line 28) [opened], and with a planner's broad
declarations every measured pair ran in series [account: S3a-6]; its admission is D128's test with typed reach, a
read of an entry being its "contract_dependency" (line 29) [opened]. (g): n(n - 1)/2 whole checks. (h) by slices
needs dependence graphs of single procedures with "Correspondences between `related' vertices ... assumed to be
available" (the slicing survey, lines 2681 to 2682) [opened]; its pair rule is kept inside the cut. (e) and (f) are
kept; (e) had no test at acceptance, no reference for the splitting, and no rule for a stale piece.

**Choice.** (i). Fixed:
1. *Before* (place 61): no place is fired whose write set meets another's reads or writes except through an entry
   or an order (D128).
2. *At acceptance*, by a program, in this order, the first failure deciding. Tag: the generation is current and the
   ledger lists the attempt as open (D146, rule 6; the tag is D149's); an answer of an older generation is refused,
   and one for a closed attempt is a spare or is dropped. Versions: every text the request was given still has the
   version given; else the answer is stale.
   Own text: the edit lies inside the place's write set; what lies outside is cut off and becomes a need, never
   applied. Face: the place's outward summary after the edit equals its summary in the base as amended by its
   entries; else the answer is held as a need for the template. Then the form checks handed to P3.
3. *Putting together.* Accepted edits are applied by a program to one copy, keyed by place and content, so that
   applying one twice changes nothing; their order is free, since the write sets are disjoint and no accepted edit
   changed another's given text. Then D130's closing steps and the whole check on exactly that copy; the person's
   files change once, after it has passed. The whole check is run so that it reports test by test (ran, passed,
   failed); with the recorded reach that gives, for every place, the tests that reached it and how each ended (D139,
   point 11; D149 keeps it). Where a codebase's runner gives only pass or fail, the whole check is one cell for the
   job and the report says so. After a spare or a remake has gone in (item 4) the whole check runs once more on the
   new copy, since it has to pass on exactly the result that is handed back (D125); only the search for the suspect
   runs the failing tests alone.
4. *A failed whole check.* A test that failed on the base or flickers is set aside (by a run made during
   locating). The suspects of a failing test are the changed places among what it reaches (recorded reach, else the
   map's). One suspect: that place; a spare goes in (L9) or it is made again with the failure shown. Several: the
   test is run again with half of the suspects put back to their base text, and so on. If no single place explains
   it, the set is written down as "may depend", made one island and written by one hand in the next generation.
   More failing tests than a set number, or suspects across most places: the template is the suspect, and the
   failure goes to the head as a need.
5. *A stale answer or piece* (place 47) is never merged and never mended by a model: it is discarded and made again
   from the present texts, and with it only what was ordered after it.
6. *The base moves.* The base's version is read at the start of each generation and before the hand-back; a changed
   file makes stale the places that were given it; the whole check is run again on the new base before the
   person's files change.
7. *Counted per job:* refusals by each of the four tests; and D, the tests that fail joined and not alone, on the
   same tests.
Parameters: the number of failing tests at which the template is the suspect. Optional spending: none of its own.

**Why.** Mechanism 1, the test at the write. "A write (a_i, f, c) is valid if and only if the agent's local state is
still consistent with the current workspace"; "correctness requires consistency of S_i, not of W" (the
version-check paper, lines 70, 73) [opened]. Condition: all access through the mediator; held by construction,
since workers propose and a program applies, and the program knows S_i exactly. Size there: 6.00 reviewed attempts
at 81.2 % and 10.25 at 67.1 % (line 563) [opened], so 4.9 and 6.9 accepted a run [mine]: attempts 1.71 times,
accepted 1.41 times. In the kit [mine]: inside a closed generation a given text changes only by an ordered
predecessor or by the person, so the versions test refuses next to nothing while the cut is right; its refusals
measure the cut (measurement 50).

Mechanism 2, the face test. "if you change the body of `foo`, all facts about `bar` should remain intact" (the
analyzer's architecture, line 175) [opened]: the test recomputes exactly those facts for the edited place, by a
parse, and compares. It is what turns "independent" from a claim of the cut into a property of each accepted
answer. Condition as in D128, mechanism 7. Mechanism 3, cutting back to one's own stretch: a double in a margin is
removed "based solely on the location of the variant call and its position relative to the fixed subregion
boundaries" (the balanced-regions paper, line 89) [opened]; each output kept only if it overlaps its own range
[account: S3b-6].

Mechanism 4, why the whole check is never skipped. "76% of merges completed cleanly, 16% of merges resulted in a
textual conflict (TEXTUAL), 1% ... in a build failure (BUILD), and 6% ... in a test failure" (the speculative-merge
paper, lines 269 to 272) [opened]: of 83 points that merged as text, 7, about 8 %, failed the build or the tests
[mine; the paper's next sentence, "33% of the 399 merges", does not agree with its own percentages]. "Every TEXTUAL
relation- ship could have been prevented by earlier incorporation of others' changes" (lines 375 to 377) [opened]:
hence item 6. Condition: teams of people over days; the rate is not the kit's.

Mechanism 5, many changes tested as one. "they rarely interact with one another, and most affected tests are going
to pass ... As a result, we can test more than one change at a time", on two facts: changes "very narrow in scope,
preserving local semantics" and "correct more often than not"; "For each nonflaky test that fails, rerun it
individually against each change"; for shards, "first running the union of all affected tests for all shards, and
then for each individual shard running just the intersection of its affected tests with those that failed the first
run"; "independent low-probability events are almost certainties at large enough scale" (the chapter, lines 125 to
149, 280, 282) [opened]. Condition: each place more likely right than wrong after its looks (P3's).

Mechanism 6, a known-good reference. "Unlike a test suite with hundreds of independent tests, compiling the Linux
kernel is one giant task. Every agent would hit the same bug ... The fix was to use GCC as an online known-good
compiler oracle ... If the kernel worked, then the problem wasn't in Claude's subset of the files. If it broke, then
it could further refine by re-compiling some of these files with GCC ... it was still necessary to apply delta
debugging techniques to find pairs of files that failed together but worked independently" (the compiler account,
lines 103 to 104) [opened]. In the kit the base text of every place is that reference, and the stubs and forwarding
forms of D129 keep a mixed copy building. Law [mine]: halving names one fault among m suspects in about log2 m runs
of the failing tests: 3 at m = 8, 5 at m = 32; a fault that needs two places together is not named by halving, by
the account's own last sentence, and takes the island of item 4. Mechanism 7, two sound writes that fail together:
"Write Skew Anomaly can occur in Snapshot Isolation when two concurrent transactions modify different" objects (the
database course's notes, line 49) [search]; the pairs are those in which each read what the other wrote [account:
S7-25]. D128's test is symmetric in reads and writes, so such a pair is never fired as independent; what is left is
reads no program registered, which item 4 finds and turns into an edge.

Mechanism 8, made again, not mended. "treat specific changes as cattle: nameless and faceless commits that might be
rolled back or otherwise rejected at any given time with little cost" (the chapter, line 272) [search]. Size here:
at most one request's tokens a place. Mechanism 9, checked and landed bytes are the same: integration "applies the
same persisted patch bytes ... This closes a common time-of-check/time-of-use gap between verification and
integration" (the claim-plane paper, line 45) [opened]. The join itself costs no tokens; its time is one whole
check a generation and, on a failure, log2 m runs of the failing tests in the four slots of L3.

Against the choice: suspects need to know what each test reaches (measurement 27), and for a place no test reaches
the map's wider answer stands in; several faults at once break the halving [account: S1-19]; a gate of full
correctness before every commit "caused major serialization" in one large system (the frame's D126), where the kit
asks it once a generation. Repeats v3: any order; the whole check once; a failing pair made one place; the person's
files changed once (mechanisms 3, 5, 6).

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/storm/2605.20563.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t3-rustanalyzer/architecture.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/crystal/paper.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t4-swegoogle/ch22.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/anth-c-compiler/building-c-compiler.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/claim-plane/2607.21909.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/C-codestruct/C8-tip-slicing-survey/tip94.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/database/cmu15445-f26-notes-21-multiversioning/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/caid/2603.21489.txt` ;
the blocks S3a-5, S3a-6, S3b-6, S7-25, S1-19, S1-46, S1-33, S1-38, S1-44 and S3a-52 as accounts: if S3a-5's figures
are wrong, landing one at a time is still ruled out as a step every piece passes singly; if S7-25 is wrong about
which pairs clash, item 4 still finds them, later; assumption: a copy in which some places stand at their base text
and others at their accepted text builds, given the stubs and forwarding forms; assumption: faults that belong to
two places are rare enough that finding them at the whole check costs less than an order of landing.

**Refuted if.** The tests at acceptance refuse more than about a fifth of answers; or the whole check fails on most
generations for faults no single place explains; or mixed copies do not build on most codebases, so that
substitution cannot be run; or faults found after the hand-back trace to edits that passed the own-text and face
tests.

### D132. The lanes: a job's way computed by a program from its own graph; one request, one hand, a pattern applied by a program, a searching session, a session with the person

**Depends on.** D126 (property 4); D127; D128; D130; L3, L23. It replaces v3's D124. It owns no place of section 4;
it takes the rules of leaving the width from D128, D129 and D130.

**Alternatives.** (a) Every job through the width. (b) A gate with three lanes on a planner's judgment (v2). (c) v3:
the same parts with their limiting cases named and no rule that decides among them. (d) One agent first, the team
only where it fell short. (e) A lead with helper sessions in batches, or a team of sessions. (f) The lane computed
for each job by a program: the time and the charge of each way predicted from the job's own graph by formulas whose
constants are measured; the width of a kind of job read from a measured curve on a reduced job; a threshold of work
against overhead below which nothing is spread; and one lane more, a change that is one transformation at many
sites, written once and applied by a program.

**Ruled out.** (a): the serial steps are fixed costs, and a small job balances badly: "the load balancing is more
challenging as there are only 225 map tasks and 469 reduce tasks in total. A high parallel efficiency of [about] 90%
is obtained when using 8 worker nodes; the efficiency drops to [about] 70% when using 16" (the map-reduce paper,
line 100) [opened]. (b): a model's turn would decide a start (D126, property 5). (d): "nearly additive runtime and
cost" [account: S3a-5]. (e): about 15 times a chat's tokens against 4 for one agent [account: S5b-36], and about 7
times a session's for a team in plan mode [account: S4b-6]; kept for one lane only. (c) is kept; "the limiting cases
can be told at the scan" was its assumption, and the repeated edit and the way back from a lane were absent.

**Choice.** (f). The lanes, and who holds each:
1. *One request* (the small job). Gate, by a program before any model: the request's names resolve on the map to
   code that, with its skeleton view, fits S_one tokens. The request is the worker's, with one more legal answer,
   "this is larger", which carries the start set with kinds and takes the place of D127's second stage. Its edit is
   accepted by D131's tests against the map, then the whole check. Held by a worker request.
2. *One hand* (an island). One request given all the island's places where their text fits S; else one session with
   a view a program prepared and the island's entries. Its result returns as proposals for the island's places and
   passes D131 like any other. A chain of ordered places longer than a set depth is an island. Held by a request or
   a session (D152).
3. *A pattern* (the repeated edit). Where the start set is one transformation at many sites, the head writes the
   transformation once; a program applies it at every site the map lists; programs check; only the sites it does
   not fit become places. Held by the head and programs.
4. *A searching session* (no clue). Where the first naming stage returns nothing, or two samples of it disagree, one
   session of few turns with many calls each produces a start set with kinds (files and line ranges, no prose);
   then the width. Held by a session.
5. *A session with the person* (work whose worth is judgment, or a codebase to which no check can be brought); the
   hand-back says that nothing checked the result. Held by a session.
6. *Leaving the width.* A job not closed in three generations, or in which more than a third of the places raised
   held needs, goes on as one island session given the hand-over record of D152, point 7 (fixed entries a program
   makes from the ledger), not the ledger itself.
The width of a job is every ready piece at once up to the controller's limit (D144, D145); its greatest width, its
depth and its least time are computed from its graph before the run and reported. Between lane 1 and the width the
program compares predicted times inside the budget: width if n exceeds n* (below). Parameters: S_one; a and b of
the formula (measurement 36); the chain depth; per kind of job, the width at which a measured curve of time stops
falling (widths 1, 2, 4, 8 on a reduced job, measurement 58). Optional spending: none.

**Why.** Mechanism 1, the threshold. An engine's guide to its own executors: "For good performance, task-duration / # nodes
[sign lost] 0.01: e.g., on 10 nodes, tasks [sign lost] 0.1 s" (the parallel-scripting paper, lines 322 to
324) [opened; by the example the lost sign reads "at least"]. Law: work is spread only where the work per unit over
the overhead per unit is above a ratio that rises with the width. In the kit [mine]: with a the part of a request's
time that does not grow with its answer and b the time to write one place, one request takes a + n b and the width
takes 2a + (a + b) + d (a + b), two naming stages, a head that writes about one place's worth, and d levels. The
width is the shorter when n > n* = (1 + d) + (2 + d) a/b: at d = 1, 5 places for a = b, 3.5 for a = b/2, 8 for
a = 2b. Lane 1 also ends at what one request may write, 64,000 tokens of output at most (Q14). The charge of the
two ways is about equal per place where the places share their text [mine: the frame's illustration of 6.7 K to
8.5 K of input a place against one fresh read of the shared text divided over the places], so time decides.
Missing: a and b (measurement 36).

Mechanism 2, the width is a property of the kind of job. "bench- marking algorithms with a reduced dataset is
important before scaling up to an entire" study (the accelerator benchmark, line 529) [search]; across six programs
the fastest width ran from 2 to 8 and some were slower at 8 than at 4 [account: S5b-31]; a short stage took longer
as machines were added [account: S5b-1]. So no width is assumed to pay: the curve is measured per kind, and until
it is, the bound from the graph stands (D128: 1/h for the largest island's share h) [mine].

Mechanism 3, one hand for what is coupled: D128, mechanism 6; in the same study "in 15% of conversations, one agent
implements both requirements while the other withdraws" (line 334) [opened]. Mechanism 4, the pattern: changes "very
narrow in scope, preserving local semantics" are made by a tool and are "correct more often than not" (the chapter,
lines 130, 133) [opened]; above about 500 edits a tool was cheaper than hands, and a typed language rejects a wrong
transformation before any test [account: S1-47]; one engine's design record puts model steps only where reasoning
is required, "synthesizing the decomposition function", and has a step whose course a perturbed input does not
change be a program [account: S2-9, a design record with nothing measured]. Condition: semantic-preserving changes;
a feature is not one, so the lane takes the repeated part of a job only. Mechanism 5, no clue: a search by name
"often fails when the concepts are hidden in the source code, or when the programmer fails to guess the program
identifiers" (the impact lecture, line 69) [opened]; with no clue searching agents did better than fixed stages
[account: S1-23]; a helper of four turns with up to eight calls each stood in for 10 to 20 turns in a row [account:
S5b-25]. Mechanism 6, the width known beforehand: the greatest number of tasks at once "can be computed easily in
advance by analyzing the workflow structure" [account: S2-2].

Against the choice: the gate of lane 1 tests size, not smallness; a one-line request can be a change across the
codebase, and then the answer "this is larger" and D131's tests catch it at the price of one request. Practitioners
hold that such systems work best while writes stay in one hand [account: v3's D124]; the islands and lanes are
where this design agrees. Repeats v3: the limiting cases (mechanisms 1, 3).

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/halvade-2015/text-from-xml.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/A/parsl/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/parabricks-bmc-2023/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/parallact/2611.00314.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t4-swegoogle/ch22.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t4-impact-lecture/lecture4.txt` ;
the blocks S5b-31, S5b-1, S5a-9, S2-2, S2-5, S2-9, S1-47, S1-23, S5b-25, S5b-36, S4b-6 and S3a-5 as accounts: if
S5b-31 and S5b-1 are wrong, the curve is still measured and only the caution loses its cases; if S2-9 and S1-47 are
wrong about what a tool does more cheaply, lane 3 is dropped and its sites are places; assumption: a and b are
stable enough per model and kind for a predicted time to rank the ways; assumption: a program can tell one
transformation at many sites from the start set's rows.

**Refuted if.** Over a set of real jobs fewer than half of the places are written through the width; or lane 1's
predicted time is wrong by more than a factor of two on most small jobs; or the proposals of island sessions fail
D131's tests more often than the width's places do; or the measured curve shows no fall of time from width 1 to
width 2 for most kinds of job.

### D133. The unit's form on the platform: one bare completion sent by a program on a start a program wrote; a session only where a lane needs one

**Depends on.** D125; D126, properties 1, 3, 5 and 6; lines L1 to L3 and L12 of the frame's section 7.3; Q1, Q4, Q5
and Q14 of its section 3.2. It settles places 25, 26 and 27 of the transfer record's section 4 and feeds D134 to
D137, D141, D142, D145, D146 and D148.

**Alternatives.** For what carries a worker, a look by a model, a naming request and the head: (a) a bare
completion: a program loaded into a session sends one request that holds a model it names, one user message and no
tools; strong: the request holds exactly what was put in it, any model per request, on the plan; weak: it can look
nothing up, and its rate and number at once are stated on no page read. (b) A fork request from that program: the
host's conversation with the prompt at the end; strong: reads the host's cache; weak: the host's model only, and
everything the host has read rides along at every request. (c) A fork subagent; as (b), with tools and several
requests. (d) A fresh subagent from a lean definition, one turn, no tools: the nearest thing to the short session
kit v2 shipped. (e) A workflow agent: the platform's own fan-out, which holds later starts so that they read what
the first wrote. (f) A headless run, plain or bare. (g) A whole session: a background session, a teammate, a cloud
thread (the helper of kit v1 and v2). v3 chose (a) in one sentence and left its form open. For a chain of steps on
one place: (h) one held session; (i) a fresh start from the kept facts at every step; (j) separate requests chained
on one cached start. For several lookups by one worker: (k) one a message; (l) several at once inside a loop; (m)
all named in one answer and served together by a program.

**Ruled out.** (g) and (c) as the worker: anything that keeps a conversation pays R1, and a helper session here
carries 56,000 to 59,000 tokens before any work [frame]; a team of sessions spends "approximately 7x more tokens"
than one session in plan mode [account: S4b-6]. (f): "bare mode doesn't use your subscription login"
(`headless.md` line 43) [opened], so its bare form is outside the plan's meter, which D125 never trades; its plain
form "runs the hooks in a project's `.claude/settings.json` and connects the servers in its `.mcp.json`, even in a
folder you've never trusted" (line 41) [opened] and is a loop with tools. (b) as the worker: its model is "The
session's model" and its messages "The conversation so far, then your `prompt`" (`plugins_mods_api.md` lines 88 to
90) [opened], so a place would be charged r times the host's whole window and could go to no other model. (h): R1.
(k) and (l): each lookup, or each batch of lookups, is a further request that reads its window again [index:
S4a-10]. Not ruled out, because only a measurement can: (d) and (e). They are the other branch if bare completions
are accepted too slowly (measurement 33), and the choice says what that branch costs. (i) against (j) is no choice
in the kit: a program writes every request and answer to the kept facts at no tokens (L21), so both are had.

**Choice.** (a), (j) and (m), with (b) kept for the lanes.
1. *The worker, the look by a model and the naming request are each one bare completion* sent by the kit's program
   from inside a host session. The program passes: the model and effort D137 gives; the request text as blocks, the
   shared levels first, each closed by a breakpoint, the tail last (D135); an output cap per kind of request that
   covers thinking and answer; a time limit per request, which is the lap D147 sets. Shared text is never put into
   the system field (D135 gives the reason).
2. *The answer is text in a fixed form of five kinds* (D126, property 1; D151, point 8). Every worker has three of
   them, and two belong to single kinds of request: no change needed, for a candidate of D127, and this is larger,
   with a start set, in lane 1 of D132. The three: a change to the place's own text, as
   edits a program applies to the text it gave; a need for text, as a list of items, each with its name if known,
   its kind, where it is thought to lie and what it is wanted for; a need for the template, naming the entry that
   is wrong or silent. A program checks the form block by block. The exact syntax is D151's.
3. *After every answer the program reads four things*: whether the model answered, the reason if not, the answer,
   and the four token counts with the two cache counts. The cache counts are the proof that a level was read and
   not written; a level whose counts are both zero was not cached and is merged into the next level; the test is made
   on the warm request (D136, point 2), or on the first place of the level where that request is switched off, before
   any other place of the group is sent, so that no level's key changes under a request already sent (D150, rule 2).
4. *The head* is carried by the same form: one request where the template's inputs fit one window, otherwise one
   request per group and one that reconciles their entries. Where D129 or D132 send the head, an island or a lane's
   work to a session, that session is a subagent with tools started through the platform's fan-out, or a run the
   controller starts by the platform's commands (D146); it is never the host, which takes no turn (D146, rule 2); its
   life is D152's. Inside such
   a session several answers on what it has already read are fork requests, each charged r times the session's
   window plus its prompt and output.
5. *A chain of steps on one place is a row of separate requests.* The program builds the next request in one of two
   ways. Append: the earlier request's text, then the new material; the fourth breakpoint is kept for the end of
   the earlier text, so the step reads it at r if it comes inside the cache's life. Reset: the tail is built again
   without the earlier attempt (what a remake is given is D141's). Nothing is ever held in a worker.
6. *Lookups are a batch.* A worker names all its needs in one answer and a program serves them together, so a
   place with needs costs two requests whatever their number.
7. *Parameters a measurement sets:* the output cap per kind of request (thinking tokens per effort level,
   measurement 36); how many requests the program keeps in flight (measurement 33; D146 and D144 own the number);
   whether (d) or (e) replaces (a). *Optional spending:* none in this decision.
8. *The other branch.* If bare completions are refused or slowed below what the width needs, the worker is a
   workflow agent of one lean definition (no project instructions, no skills, no tools, one turn), started through
   the platform's fan-out. What it costs against (a) is under "Why".

**Why.** Mechanism 1, a request that holds only what was put into it. "`$.model.complete` sends your prompt on its
own"; the request contains "The `model` you pass", "A short attribution block, then your `system` if you pass one",
"One user message, your `prompt`", project context "Not included", tools "None"; "Both calls use the session's
credentials, so they bill to the user's plan" (`plugins_mods_api.md` lines 82 to 96) [opened]. Law: the request's
tokens are its start, the place's text and its output, once; nothing is discovered and nothing rides along.
Condition, the platform's: a session hosts the program, at version 2.1.287 or later for the call and 2.1.292 or
later for text in blocks (line 135) [opened; the first version from the frame]; the output cap is 1,024 tokens
unless set, up to 64,000 or the model's limit, and a hook's own running time is 10 seconds an event, not counting
time inside the call [account: S4a-1, whose carrier opened the reference page]. The rate, the number at once, and
whether such calls count against the 20 running subagents are stated nowhere: not known, and tried by measurement
33. "A Claude API failure doesn't reject the call, so check `r.isAnswered`, and read `r.reason`" (line 123)
[opened]: a failed request is an answer the program has to read, which is point 3. Size in its field: the page's
example is a label of 20 tokens; no size of use is given. Size in the kit [mine, an illustration at the frame's
values]: one request for a place is charged r (P0 + P1 + P2) + t + g (th + a) in fresh-input tokens of its model
once its levels are written. With 20 K of levels, a tail of 4 K and 4 K of thinking and answer this is 8.2 K to
10 K at g = 1 and 24.2 K to 26 K at g = 5, for r of 0.01 and 0.1. A helper session for the same place writes or
reads its 56 K to 59 K before any work.

Mechanism 2, the cache as this form has it. "The API caches the start of a request, called the prefix, up to a
cache breakpoint that you set"; blocks are passed as an array with `cache: true` on the last block of the static
content; "a cache entry lasts five minutes after its last use. The TTL comes from the user's Claude Code settings,
not from the call"; "Breakpoints per request: the API accepts up to four"; "`usage.cache_creation_input_tokens`
counts the tokens the call wrote to the cache, and `usage.cache_read_input_tokens` counts the tokens it read"; and
four ways it fails with no error: a prefix "under the model's minimum length", caching disabled by a variable, a
gateway that strips the field, another program that "rewrites the start of the text" (lines 129 to 180) [opened].
"Each model has its own cache" (`prompt-caching.md` line 79) [opened]. Condition: the starts are byte-equal, on one
model, inside the life; the program holds the first, D137 the second, D136 the third. Whether two bare completions
of one host, or of two hosts, read each other's writes follows from the rule of matching prefixes and was never
exercised (measurement 32). The minimum length is on a page nobody read (measurement 2).

Mechanism 3, the platform's own fan-out does what the kit's program has to do. "Two agents that run with the same
model, effort level, agent type, tools, output schema, and working directory build the same
tools-and-system-prompt prefix, so an agent that starts after a matching sibling's response has begun reads that
sibling's cache on its first request"; "Claude Code holds all but the first until the first agent's response
begins, then releases the held agents together", for at most 5,000 ms by default; "Up to 16 concurrent agents by
default", settable from 1 to 256 (`workflows.md` lines 350 to 365) [opened]. For the choice this is evidence that a
later request reads what an earlier one wrote once the earlier response has begun. For the other branch it is the
limit: what such agents share is the tools-and-system start of one agent type, so a group's list could not be
shared between them as far as the page says, and each place would read its group's level fresh. In the kit [mine]:
with a group level of 12 K that adds about (1 - r) 12 K, 11 K to 12 K fresh tokens a place, and the definition's
own start on top (measurement 38). A fresh subagent's start holds its own prompt "plus environment details that
Claude Code appends", the task message, the instruction files unless the definition omits them, and a git snapshot
(`sub-agents.md` lines 1130 to 1135) [opened].

Mechanism 4, steps run with nothing isolated between them are one design. In a three-step flow line "all reaction
steps have to be designed to be compatible with the whole sequence"; a step fed straight from the one before gave
poorer results than alone because something that used to happen while the material waited no longer happened, and
an element was added for it [account: S6b-6]. Law: none in numbers; the rule is that when a wait is removed, what
happened during the wait is listed and given an element. In the kit [mine]: a session's loop did four things
between its requests that a worker of one request loses. Searching: replaced by the view and the need (D134).
Running its own check: replaced by the looks (D139, D140). Reading its own earlier steps: replaced by the append
form of point 5, and only where a step needs them. Noticing that the task is wrong: replaced by the need for the
template. A fifth, mending in the window that made the fault, is dropped on purpose (D141). The field's other half
holds too: for one place k steps through fresh starts cost k times the start, and chained on one cached start
w + (k - 1) r times the start plus what each step appends [account: S5a-8, law mine there]; keeping every step's
output costs the kit nothing, since a program writes it.

What speaks against the choice. A worker that cannot read while it writes fails where the needed text cannot be
listed beforehand; that share is the problem's and is not known (measurement 46 gives it as nu and as failures
traced to the view). A request cannot be continued from a partial answer on any page read, so the field's cheaper
lookup, in which the same reply is finished after the lookup [account: S3b-36], is not available: a widening pays
its thinking and its answer again. The host session is one more thing that can stop; D146 and D148 own it. A fork
"can't spawn further forks" and takes the parent's model (`sub-agents.md` lines 1298 to 1303) [opened], so the
lanes' variants cannot go to a weaker model.

What repeats v3: the unit of one request without tools (the law is mechanism 1; v3's block D111). New against v3:
the form is named with its fields, limits and silent failures; the head, the look and the naming request have a
form; the chain and the batch of needs are decided; the other branch has a price.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/prompt-caching.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/workflows.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/headless.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/sub-agents.md` ;
record: `research-tree/build/units/kit-final/design/FRAME.md` ;
the blocks S4a-1, S4b-1 to S4b-6, S5b-38, S6b-6, S5a-8 and S3b-36 as accounts, and S4a-10, S5a-20, S5a-21, S5a-22,
S2-33, S3b-29 and S3b-43 from their index rows: if S4a-1 is wrong about the output cap of 64,000, a head's
template or a large place does not fit one answer and is cut by D128 or sent to a session; if it is wrong about the
10 seconds, the program has to send from a timer and not from a hook, which is D146's matter; if S6b-6 is wrong,
the list of what the loop did stands as this session's own. assumption: the host session can keep several bare
completions in flight at once; assumption: a level written by one bare completion is read by the next one whose
start is byte-equal, as the page's rule of matching prefixes says.

**Refuted if.** The cache counts of the second and later requests of a group show its levels written and not read,
with starts byte-equal, on one model, inside five minutes; or a host session cannot keep more requests in flight
than four sessions make; or an output cap that covers thinking leaves too little for a place's answer at every
effort level; or, on the same real places, the charge per landed place of bare completions with all widenings
counted is not below that of one-turn subagents of a lean definition.

### D134. The view: everything a program can prove or suspect the place reads, as signatures; bodies and far text by a price rule; a need that a program answers once

**Depends on.** D126 (properties 1 to 3); D127 and D129 through lines L4 to L6; D133; lines L7 and L13. It settles
places 17, 18, 19 and 40 and feeds D135 and D141.

**Alternatives.** For what is given out of what may matter: (a) everything that may matter, an over-report being
safe (the structure of code); (b) a pick by one model request told to lean towards including; (c) chunks scored by
a cheaper model, the top few kept; (d) chosen for precision, a short ranked list; (e) a lookup on demand. For who
opens: (f) a program's rule before the request; (g) the worker's own calls in a loop. For the rule: (h) by global
reference count inside a fixed budget (a product's map; 1,000 tokens by default); (i) by distance from the place on
the map; (j) by rank against the request (v2 gave its planner such a list); (k) by cause: the earlier change that
makes this place change; (l) a fixed rule of size over distance on fixed attributes, applied before the round, with
distance taken to the node's nearest member (the tree code); (m) opening by the error each use would add, set
against the answer's own size (the later tree codes); (n) by likeness; (o) a walk from the place along the
structure, with stops (the chromatin scanner). v3: one list per area of exact signatures, a need that puts text
into the tail, no bound on misses. For where accuracy is bought: (p) a wider or thicker view; (q) more attempts.

**Ruled out.** (g) and (e) in their field's form: a worker of one request has no second step (D133). (d): its
ground is that a worker who lacks something searches again; here that ground is broken [frame, from S5b-25]. (c)
and model-made summaries in general as the default: a summary of about 100 words "can drop" the one far line
[account: S3b-41]; for the judging step the smaller models "decrease overall accuracy ... relative to not using a
model at all" [account: S5a-48; opened for D137]; and each chunk is a paid request. (h) and (j) as the rule: both
rank by something other than what this place reads, and (h)'s own form relies on the model asking for more files
in a second turn [account: S1-28]; (h) is kept for one thing, cutting the coarse page to its budget. (n): this
repository's one test of likeness for this purpose was a null for one form [account: S8b-11], and the exact edge
outranks a broad likeness in any top-few cut (mechanism 5). (b): a model's pick costs a request and its misses are
no better known than a program's; its lean is kept and given a number. (m) alone: it needs a scale that does not
exist before the first round. Not ruled out by any reading: how wide the view should be. That is (p) against (q),
and only the kit's own two curves settle it (measurement 46).

**Choice.** (a), (f), (i), (k), (l) and (o) together, then (m) once the kit has counts.
1. *The layers of a view*, in the order they stand in the request (D135 says which level holds which):
   text whose bearing does not fall with distance (the answer's form, the conventions, the request, the template's
   entries); the far part, as summaries of the nodes of the tree over the map; the near part, the place's read set
   from the map (L6), both the proved and the maybe reads; the entries of the template that bear on this place,
   each with the change it follows, as before and after; the place's own text, whole and last, inside a sketch of
   what encloses it (the other members as declarations).
2. *Kinds of content are opened apart.* Every item of the read set is given as its signature. Its body is given
   only when the price rule of point 4 passes. Call sites of the place are given as stretches around each site,
   two stretches closer than a gap being merged; they are given when the place's entry of the template changes what
   callers see, otherwise only their count.
3. *Summaries are made by a program from the node alone and are one-sided.* A summary lists every child of its
   node by name and, within its budget, the items other nodes use most. It may be coarse; it never says "not
   here" of something that is there, so every item can be addressed through it (D138). No model writes one.
4. *The price rule.* An item of s tokens whose chance of being needed is pi is given beforehand when pi times the
   charge of a second request for that place exceeds what giving it costs: s in a tail, or s (r + w/n) in a level
   shared by n places. With no counts yet, pi is not known and the first rule is fixed: signatures of the whole
   read set; bodies of direct neighbours up to a body cap; a node is given as its children when any place of the
   group lies within the opening distance of its nearest member, else as its summary. When the standing store
   holds counts of needs by kind of place, kind of item and distance (D138), pi is read from them and the same
   rule opens by estimated need. That is (m).
5. *Guards a program runs on every request before it is sent:* the place's own text is there, whole; the node that
   holds the place and every direct neighbour are open at least as signatures, whatever point 4 says; every item of
   a summary belongs to its node; each level is byte-equal to its registered text.
6. *The need.* A first answer that is a need for text is answered by a program inside the generation: each named
   item is found through the map's index (D138) and appended to the place's tail with its own direct signatures,
   and the place is sent again (D133, the append form). One widening a place a generation; a second need is a
   failure of the view and goes to D141. A need for the template goes to D130.
7. *Where accuracy is bought:* in the view first, as far as the first curve below pays; attempts after. Attempts on
   one view repeat that view's miss. A second draw of a place's view, where D140 or D142 asks for one, is made by a
   program by another rule than the first: the place's chain under the other organiser of D135's point 4, and the
   opening distance one step wider; every draw has an id that the attempt line keeps (D149).
8. *Parameters a measurement sets:* the body cap, the opening distance and the gap (start values from the price
   rule with the frame's numbers: a body cap of 400 tokens, distance 2 for signatures and 1 for bodies, a gap of
   20 lines); the budget of a summary; the widenings allowed. *Optional spending, with a switch per group:* opening
   beyond the price rule. While the job's budget is slack it buys time (a miss costs a wave); when the budget
   binds it is the first thing of this decision to go.

**Why.** Mechanism 1, a summary stands for a far group to a stated accuracy, and the rule that opens it. A node
"of mass M and extension l at distance r" is used unopened by a fixed rule of size over distance, or by one that
"tries to limit the absolute force error introduced in each particle-node interaction by comparing a rough estimate
of the truncation error with the size of the total expected force"; "At the same computational cost, the relative
criterion always delivers somewhat more accurate forces"; and "for the first force computation, an estimate of the
size of the force from the previous timestep is not yet available. We then use the ordinary BH opening criterion to
obtain such estimates, followed by a recomputation of the forces" (`gadget2-springel2005`, lines 482 to 486, 532
to 539) [opened]. Where the fixed rule fails: the errors "originate in situations where the distance to the nearest
particle in the node becomes very small. When getting very close or within the node, the error can even become
unbounded"; the guard is that the body "lies outside a box about 20% larger than the tree node", which "robustly
protects against the occurrence of pathologically large force errors while incurring an acceptably small increase
in the average cost" (lines 540 to 551) [opened]. The forms that cannot fail measure to the cell's edge: there "the
separation is, by construction, always greater than zero", and the safe rule runs at the speed at which the centre
rule already fails (Salmon, lines 5086 to 5088, 5108 to 5129) [opened]. Conditions of the field's error law
[account: S7-1]: an accuracy stated first (a choice: held); contributions that add (broken, and it is the
problem's: one far line can be needed wholly); a summary made from the source alone (held by point 3); a need that
is smooth away from its source, and summaries that do not grow with the node (not known; the second is counted
from the map, measurement 11). So no bound on misses carries, and the design takes from the field what does not
need the broken condition: the distance to the nearest member (point 4), the guard (point 5), the first round on
the fixed rule with the work done again where it missed (point 6), and the rule by estimated error once a scale
exists (point 4). Size in the field: the guard's box is a fifth larger; the relative rule was better at equal cost
in one model of two galaxies. In the kit: none can be derived; the share of first answers that are needs is nu.

Mechanism 2, a one-sided test on fixed attributes can be settled before the round. "the correctness of the
algorithm is assured if the DomainOpeningCriterion returns 'false-positives,' but no 'false-negatives'"; under an
edge rule "there are no false-positive returns", because the test that hands a worker its tree uses the same
distance as the walk [account: S7-14, whose carrier opened Salmon 5989 to 6067]. A search by summaries misses
nothing when each summary is a predicate true of all below it and the test may wrongly say "might be here" and
never "not here" [account: S7-29, on an account only]. In the kit: points 3 and 4, and the rule that a summary
handed out is not altered inside a generation (L7). If S7-29's account is wrong the guarantee of point 3 is this
session's own requirement and loses its field.

Mechanism 3, what an edit request needs to hold. For a block inside a class "we sketch the enclosing class ... we
also keep declarations of the enclosing class and its members"; the context is "(a) spatial context, which contains
related code such as methods called from the block, and (b) temporal context, which contains the previous edits
that caused the need to edit the block"; without the second, the model "does not possess information about the
derived class's method, leading it to believe that no changes are necessary", and where a signature changed it
"fails to recognize the need for updates to all the callers" (`codeplan/paper.txt`, lines 361 to 373, 1287 to 1305)
[opened]. Size there, one repository, both contexts removed together: missed blocks from 0 to 39 and spurious ones
from 0 to as many as 54 [account: S1-27; the table was not opened here]. Condition: the cause exists only after
the causing change is made. In the kit the causing change is the template's entry, written before the width, so
the cause is given as before and after to every place it bears on (point 1); that is the kit's side changed to
meet the condition. The two directions carry: no cause, missed places; no surrounding signatures, invented names.
The second is the hallucination measure, and a program tests it (every name an edit uses is in the map, the given
text, the template or the edit itself).

Mechanism 4, read only what the computation needs, by kind of content first. Leaving out the one field that held
60 % of the bytes gave 1.7 and filtering half the items 1.3, because a filter "must first deserialize a column,
process the filter, and then read all records who passed" [account: S5b-9, opened by its carrier]. Law: tokens
given are the kept kinds' share times the kept items, and a filter that must read an item to judge it pays for the
read. In the kit a program's parse separates signature from body at no tokens, so point 2 costs nothing to apply;
the shares of the kinds in a codebase's text are counted (measurement 14).

Mechanism 5, the lean, with its number. One built system picks resources by a model told "It's better to include
slightly more resources than to miss potentially useful ones" [account: S3b-45]; the structure of code has the same
lean for a program's cut, a coarser analysis being a superset [index: S1-11]. In a top-few cut the source with the
larger spread decides and not the one with the larger mean [account: S8b-15], which is why exact edges are ranked
before any likeness. The kit's number [mine]: a second request for a place costs r (P + t) + g (th + a) and one
wave. With 20 K of levels, a tail of 4 K, 4 K of output and r of 0.1 that is 6.4 K to 22.4 K fresh-input tokens
for g of 1 to 5. A signature of 40 tokens in a tail therefore pays from a need chance of 0.2 % to 0.6 %, a body of
800 tokens from 3.6 % to 12.5 %, and in a level shared by ten places about four times sooner. So signatures of
the whole read set clear the rule at any chance worth the name, and bodies need a few per cent: the first rule of
point 4. What bounds the view from above is not tokens. Text that is not needed "can also add noise that makes
Claude less effective" [account: S4a-4, the platform's page], and in one system 5 summaries in the last request
gave the highest accuracy and 15 the highest precision [account: S5a-48]. That bound is a fall of the pass share
with width, and nobody has measured it for a place.

Mechanism 6, where accuracy is bought. For the tree code "CPU time is proportional to the number of averages, so
errors scale like tcpu^(-1/2) at best. In contrast, changing theta yields errors which scale roughly as
tcpu^(-1.4)"; the error "may be split into two parts: a random part which depends on the tree ... and a systematic
part"; averaging over cuts drawn anew lowers the first and "has no effect on the systematic part" [account: S7-16,
on an account only]. In the kit, as the two curves of line L13 [mine]. Let v(x) be the share of places whose view
of width x lacks something they need, and u the share that fail for any other cause; the pass share of one attempt
is q = (1 - v)(1 - u), and its charge is A(x). (1) The view: the charge per landed place, A/q, falls with x while
-v'(x)/(1 - v(x)) is above A'(x)/A(x); with A near 20 K, a further 1,000 tokens of view pay if they lower the
view's misses by more than about a twentieth of what passes. (2) Attempts: M attempts on one view pass with chance
(1 - v)(1 - u^M) at best, so they buy against u only, never above 1/q in tries (P3's law), and the view's v is
their ceiling. Attempts lower v only if each has a view drawn by another rule, which is a second level written
apart (L12). The field's order and the kit's arithmetic agree: opening first, repeats after. If S7-16's account is
wrong, the order rests on the arithmetic alone. Missing: v(x) and u per kind of place (measurements 46 and 40).

What speaks against the choice. One far line can matter wholly, so nu has a floor no rule removes. The read set
is a superset only where names resolve by syntax and types (L6); for names built at run time the "maybe" marks
over-report or miss, and the misses of a worker with no tools are registered nowhere except in its own answers
[account: S4a-16], so nu counts the needs a worker knew it had and nothing else. A lookup through the reply cost
one continued reply in its field and costs a whole second request here (D133). A power law of need against
distance along the code would say how thick each level of summaries should be; the chromatin field has such a law
for its own thread, with an exponent between 1 and 1.5 that decides whether every doubling of distance holds an
equal share of contacts [account: S8a-17]; for code the exponent is a fit on the read table (measurement 21), and
until then every level gets the same budget.

What repeats v3: exact signatures and no model's prose about code (mechanism 2's one-sidedness); a need that puts
text into the place's tail (mechanism 1's recomputation). New against v3: the layers with the cause; kinds of
content opened apart; the nearest-member distance and the guards; the price rule and its switch; opening by
estimated need from the kit's own counts; the two curves; the limit of one widening.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/gadget2-springel2005/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/salmon1991-thesis/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/codeplan/paper.txt` ;
record: `research-tree/build/units/kit-final/design/FRAME.md` ;
the blocks S7-1 to S7-5, S7-8, S7-9, S7-14, S7-16, S7-29, S1-27, S1-28, S3b-13, S3b-36, S3b-39, S3b-41, S3b-45,
S4a-4, S4a-16, S5a-14, S5a-48, S5b-9, S8a-17, S8a-20 and S8b-15 as accounts, and S1-11, S1-12, S5a-11 and S5b-25
from their index rows or the frame: if S1-27's figures are wrong, the cause and the sketch rest on the opened
examples without a size; if S5b-9 is wrong, opening by kind of content still follows from the price rule; if
S4a-16 is wrong and a single request's misses can be registered, nu can be measured more fully and nothing else
changes. assumption: a worker that lacks something says so in a need more often than it invents; assumption: the
read set of L6 holds most of what a place needs, so that nu is well under a half.

**Refuted if.** With the first rule, more than about half the places answer with a need, or still fail for a cause
traced to the view after one widening; or the pass share falls as the view is widened inside the range the price
rule opens, so that the rule's optimum lies below signatures of the read set; or failures traced to the view do
not fall when the standing store's counts replace the fixed rule; or invented names per landed place are no fewer
with the far summaries than without them.

### D135. The tree of shared text: at most four cached levels, computed for each job by a program; a level only where its members pass a break-even count; nearness or kind as the outer organiser, whichever charges less

**Depends on.** D128 and D129 through lines L4 and L5; D133; D134; lines L3, L11 and L12; the relation R4. It
settles places 20, 21, 22 and 23 and feeds D136, D137, D142 and D144.

**Alternatives.** For the shape: (a) every place its own tailored text, read fresh (the tree code's walk per body).
(b) One start for the whole job. (c) A root and one list per area (v3; the tree code's shared list, without
levels). (d) Levels, each inherited by all below it: what all need at the top, a group's far summaries at the
group's level, the near text at the leaf (the fast multipole form). (e) A fixed tree of areas over the codebase,
the same for every job, with a start as a path from root to leaf (the balanced index). (f) Sessions that read an
area and are kept alive by a clock (v2). For what a place shares its start with: (g) its neighbours along the code;
(h) its kind, wherever it lies; (i) both at once. For what many places need: (j) sent whole to all; (k) the needed
part in each place's own text; (l) placed by a count. For the fan-out of the tree of summaries: (m) the code's own;
(n) about three, with levels a program adds.

**Ruled out.** (a) as the rule: every token is fresh at every worker; it is kept for groups under the break-even,
where it is the cheaper. (b): each place reads every other area's list, the extra length x grows with the job, and
past r (1 + x) = 1 sharing loses even in tokens. (f): what a model has read lapses five minutes after its last use
and is paid for by R1 [frame]. (e): a job that touches every area once would write a level for each place, and a
level read once costs w where fresh text costs 1. (i) side by side: the cache matches "the start of each request
... The match is exact ... There is no per-file or per-segment caching" [account: S5b-38], so two organisers can
only be nested. (j) for everything: a level is read by every request under it whether or not the place uses it.
(m) where a node has many children: fifty summaries read flat cost fifty, two levels of about seven cost fourteen
[account: S8b-8].

**Choice.** (d) inside the platform's four levels, with the groups of (c) computed per job, (l) for single items,
and (g) or (h) by computed charge.
1. *The order of a request, most shared first.* L0, the base's level: the answer's form and rules, the codebase's
   conventions, and the coarse page (the top of the tree of summaries, with the items that have very many users);
   the same bytes for every request of every job on this base and model. L1, the job's level: the request, the
   template's entries that bear on places in many groups, and the signatures changed since the coarse page was
   made (D138); the same for every request of one generation. L2, the group's level: the union of the group's read
   sets as D134 gives them, the summaries of the nodes that are far for this group and not already in L0, and the
   template's entries that bear on the group. The fourth breakpoint is kept free for one of: a sub-group, when a
   group is split at its cap; an island's shared text; the earlier text of a chained place (D133); a second view
   for a look or a variant (L12). Then the tail: the role and the order (worker, look and naming request differ
   here and nowhere before), the place's own opened items, the place's text last.
2. *All shared text stands in the prompt's blocks, never in the system field,* and every request begins with the
   same first block.
3. *A level is made only for a group that passes the break-even count.* With U the tokens of the shared text and x
   its extra length over what one place needs of it, a level pays when the group has more than
   w (1 + x)/(1 - r (1 + x)) places. A program computes U and x from the read sets (L6) before the round.
4. *The groups are computed, not fixed.* Along the tree over the map, sibling places are merged while the merged
   group's computed charge is below that of its parts; a group over its cap is replaced by its children; a group
   under the break-even goes to tails. For each job this is done twice, by nearness and by kind of place, and each
   place takes the chain that charges less by R4. The two can be mixed in one job, since every request has its own
   chain under the common L0 and L1.
5. *A single item that several places need* stands in a level when more than w + r n of the n places under that
   level need it, and otherwise in the tails of those that do. An item with users in many groups is counted over the
   job and stands in L1. A template entry stands in a level only when it is final (D130, item 5) or when every place
   under that level bears on it; an entry that is still open and bears on only some of them stands in the tails of the
   places it bears on and of those whose reads touch it (D129's parameter), so that an amendment makes stale exactly
   the places D150's walk reaches.
6. *The tree of summaries* gets added levels wherever a node of the map has more than about eight children, so
   that fan-outs lie near three to four. A group's far list is the siblings of its ancestors.
7. *What this hands to the other parts* (L11, L12). P0 2 K to 10 K; P1 0.5 K to 22 K; P2 2 K to 30 K; all levels
   together 2 K to 60 K; the tail 0.3 K to 12 K. A worker request is charged r (P0 + P1 + P2) + t + g (th + a) in
   fresh-input tokens of its model; each level is charged w times its length once per model and per unbroken
   stretch of use; with k places a request the levels' read is divided by k. A second view for a look or a variant
   is one more write of the level that differs, not of the chain.
8. *Parameters a measurement sets:* w and r (measurement 31; until then w = 1.25 and r = 0.1, the dear end for
   reads, so that the first trees err towards tails); the caps of L0 and of a group (start 8 K and 24 K); the least
   length the cache accepts (measurement 2). *Optional spending:* none here.

**Why.** Mechanism 1, the cache's own law. R4 [frame]: a start of P tokens read by n requests, none further than
the life after the one before, is charged w P + (n - 1) r P. "Breakpoints per request: the API accepts up to four";
"`system` comes before `prompt` in the prefix, so a breakpoint in `prompt` covers `system` too, and a call with a
different `system` misses the cache"; "Put the static content that your calls share at the start of `prompt`
unless you know that your requests go directly to the Claude API", because elsewhere the system text begins with
a block "whose fingerprint comes from the start of the user message", and "In a mod that other people run: use
`prompt`, because you don't choose their provider" (`plugins_mods_api.md` lines 157 to 167) [opened]. Condition: a
byte-equal start on one model; a program holds it. So the tree has at most four cached levels on any one request
(point 1), the kit, which is for any person's codebase and provider, keeps the system field out of it (point 2),
and the role of a request stands in the tail, or a look could not read the level its writer's group wrote. Size in
the kit: the formulas of point 7.

Mechanism 2, one list for neighbours. The tree code "reduces the overhead of tree search by using the fact that
neighboring bodies have similar interaction lists"; "since the interaction lists so generated are not precisely
tailor-made for individual bodies, they must be somewhat longer for a given accuracy. Thus to obtain the expected
speed-up requires faster evaluation of interactions" (`text-treeguide.txt` lines 51 to 80) [opened]. Its later
form with sizes: a shared list "typically increases the number of particle-cell interactions computed by [about]
20 per cent, and the number of particle-particle interactions by a factor of a few"; the total cost "has a broad
minimum for intermediate values" of the group's size, about 64 on one processor, and "if the force summation is
accelerated ..., the minimum CPU time will be reached for a larger" group; where a group's list grows absurdly
the scan "aborts ... [and] simply processes the immediate descendents" (`barnes2026-treecode2`, lines 2335 to
2347, 2376 to 2378; the symbols are lost in the copy) [opened]. Law carried: the shared list is the tailor-made
one times (1 + x), made once for n. Condition: neighbours need nearly the same outside text. In the field that is
a fact of space; in the kit it was "not known" until now, and the design changes the kit's side: the read sets
exist before the round (L6), so x is computed for every candidate group and the level is made only where the
count says it pays (points 3 and 4). The abort is the cap of point 4. Size in the kit [mine, from R4]: the
break-even count is 2 places at x = 0.2; 4 at x = 1 (3 if r is 0.01); 9 at x = 3 (6 if r is 0.01); at x = 9 a
level never pays in tokens with r = 0.1 and pays from 14 places with r = 0.01. "Summation accelerated, larger
groups" reads here: the less a cached read weighs, the larger the group that pays.

Mechanism 3, levels, and the field's warning about them. Between groups the fast multipole form holds a far
summary once, at the highest level whose whole group may use it unopened, and everything below inherits it, so
that the total goes as the number of items and not as that number times its logarithm; it "is beneficial only if
the forces for a large fraction of the sinks within a cell are to be computed simultaneously" [account: S7-10].
The warning: "The asymptotic rates, O(N log N) vs. O(N), do not tell the whole story ... the exact value of the
crossover point depends exponentially on the precise constants ... The turnover point can be changed by many
orders of magnitude by relatively small adjustments in parameters or algorithms" (Salmon, lines 1149 to 1155)
[opened]. In the kit: what is far for every group stands in L0 and what is far for one group in its L2 (point 1);
the condition is a job with many places a group, and where it fails (a job of a handful of places) the walk per
place is the form, which is what the break-even gives. And the warning is taken as a rule: the crossover is
computed for each job from the kit's own constants (w, r, x, n), never assumed from the asymptotic form.

Mechanism 4, the sum over the levels. A supply tree holds, per leaf, the sum of what each level holds over the
leaves it serves, and what one leaf draws is its path [account: S8a-3]; a unit's flow is the leaves in its crown
times one leaf's flow, which is conservation [account: S8a-6]; exchange happens only at end units of one size
[account: S8a-2]. In the kit [mine]: the tokens held are H = P0 + P1 + the sum of the groups' P2, the path of a
place is its three levels, and a job on one model is charged w H + r n (path) + the tails + g times the outputs.
An illustration at the frame's values, n = 100 places in 10 groups, P0 + P1 = 8 K, P2 = 12 K, tails of 3 K, 4 K
of thinking and answer: the levels are written for 160 K, read for 20 K to 200 K (r of 0.01 and 0.1), the tails
are 300 K; the input side is 4.8 K to 6.6 K a place, against 17 K if each place read its own tailored text fresh
(x = 1). The output side is 4 K to 20 K a place (g of 1 to 5), which is 38 % to 81 % of the place's charge. So the
tree cuts the input side about threefold and the whole charge by 1.4 to 2.4, and what is left is mostly output:
the reason D137 sets effort per kind. The count moves the other way: a place reads 27 K where tailored text would
be 21 K. The two measures are reported apart [frame]. With n = 10 in two groups the input side is 7.2 K to 9 K a
place against 17 K.

Mechanism 5, where a shared fact stands. A fact copied into every unit is free only where repeats are stored
once, and ruinous where every copy is paid: 200 GB on disk became more than 5 TB in memory [account: S5a-13,
S5b-5]. Sending a table to every worker "introduces a serial step that runs for several minutes" [account:
S3b-17]. What every worker of a project starts with is paid by all, "whether or not the task touches it" [account:
S4b-10]. Law in the kit [mine]: a fact of f tokens needed by m of the n places under a level costs m f in tails
and f (w + n r) in the level; that is point 5. The serial step is the write of a level, which every request under
it waits for; D136 makes it short.

Mechanism 6, two organisers on the same scales. In the chromatin fold, nearness along the thread and likeness of
kind both set what meets what; they "span comparable length scales, overlap, and coexist"; a border is made by
contact added inside it and is crossed often in single cells; the first level of packing takes any content at an
even spacing, the top is firm, and between them the texts give no fixed structure [account: S8a-22, S8a-19,
S8a-18]. No law of the field sizes the kit's choice. What carries is the arrangement and one consequence the
block draws: a cache by exact start lets only one organiser be the outer. The design therefore fixes neither: it
computes both for each job (point 4), leaves the middle levels unfixed between a firm L0 and the place, and puts
reads across a group's border into tails instead of forbidding them. Which organiser explains more of what
places read is a fit on the read table (measurement 21).

Mechanism 7, the fan-out. With equal summaries, a way down through a tree of fan-out b reads b ln R / ln b of
them, least at b = e; against the best this is 1.06 at 2, 1.005 at 3, 1.06 at 4, 1.42 at 8 and 4.70 at 50
[account: S8b-8, on an account only; the arithmetic checked here]. An index keeps its nodes between half full and
full and its root is read most [account: S7-27, on an account only]. Condition: levels that cost nothing in
themselves; met, since a program walks the tree and adds the levels. If the two accounts are wrong, point 6 loses
its field and stands as arithmetic.

What speaks against the choice. A shared list holds text a given place does not need, and whether that lowers
the pass share is not measured (measurement 46). The groups are recomputed for every generation, and a level
whose text changed is written again; the field next door loses its reading state in minutes and regains it in
hours [account: S8a-21]. The guard is that a program keeps a level byte-equal whenever its content did not
change and orders each level so that what changes least stands first; what a new cut costs in rewrites is
measurement 59. Every model used writes its own levels (D137 counts it). The rule at a branching of the vessel
field [account: S8a-4] has exponents with no counterpart here and waits on the same measurement.

What repeats v3: a root and one list per area, exact text only (mechanisms 1 and 2). New against v3: the four
levels with what stands in each; the system field kept out; the break-even count computed from the read sets;
groups by nearness or by kind per job; the count for a single item; the cap as the field's abort; the added levels
of the tree of summaries; the sizes of point 7.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/barnes-treecode-guide/text-treeguide.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/barnes2026-treecode2/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/salmon1991-thesis/text.txt` ;
record: `research-tree/build/units/kit-final/design/FRAME.md` ;
the blocks S7-6, S7-10, S7-13, S7-27, S7-28, S8a-2, S8a-3, S8a-6, S8a-18, S8a-19, S8a-21, S8a-22, S8b-7, S8b-8,
S5a-13, S5b-5, S3b-17, S4b-8, S4a-3, S4b-10 and S5b-38 as accounts, and S3b-12, S3b-16 and S5a-2 from their index
rows: if S7-10 is wrong about what stands at which level, L0 and L2 are still sized by the break-even count; if
S8a-22 is wrong, the two organisers are still both computed, since the count needs no field; if S5b-38's sentence
on exact matching is wrong and parts of a request are cached apart, the nesting rule is too strict and the tree
could hold both organisers. assumption: the places of a group read enough of the same text for x to stay small
on most jobs; assumption: the cache accepts each level at the sizes of point 7.

**Refuted if.** The cache counts show a group's level written again for most of its places although the starts
are byte-equal; or on real jobs the break-even count is passed by so few groups that nearly all text goes to
tails, so that the tree is a root and nothing else; or the pass share of places on a shared level is lower than
on tailored text by more than the level saves; or levels written again after a new cut cost more than sharing
saved in the generation before.

### D136. Prepared ahead: everything a program makes, for every place, and nothing a model reads. Kept warm: a level while a place under it is queued, and for one break-even interval after

**Depends on.** D130 through lines L5 and L10; D135; lines L3, L16 and L17; Q3 and Q4. It settles place 2 and
feeds D144 and D147.

**Alternatives.** (a) Every place and area prepared three to five times over (the genome's licences; the transfer
record). (b) A share by the root of the need and nothing for the rare (the immune repertoire's allocation). (c) A
level kept alive by idle reads, or left to lapse. (d) The five-minute life, or the one-hour life at a dearer
write. (e) The entry with the farthest next queued use dropped, where the queue is known; or estimates from past
use (the last use but one; a split moved by what was dropped). (f) Wait a bounded time for a warm start, or start
cold. (g) Paths started in excess where need passes a threshold and then tested for redundancy (the vessels).
(h) v3: licences in excess and no lists in excess, the first worker of an area writes its list and the others are
held; v2: loader sessions on a clock.

**Ruled out.** (a) for anything in the cache: an unused write is charged w times its length, and the genome's law
holds only where an unused prepared start costs nothing more. (g): every start is a paid request [index:
S8a-14]. The estimates of (e) inside a generation: the places are fixed at its start, so the next use of every
level is known and the bound itself applies [account: S7-21]; a split that adapts answers a question a job does
not have [account: S7-22]. v3's hold in (h): the first place of every level runs alone, which is a whole
request-time in series for each level; it is kept as the fall-back. v2's clock [frame]. Not ruled out, because
only measurement 31 can: the one-hour life.

**Choice.**
1. *What programs make is prepared ahead, in excess, for everything:* the map, the tree over it, the summaries,
   every node's read set, sketch and content key, at set-up and after every landing, in idle time; for a job, the
   tail of every candidate place. It costs no tokens, so excess is free.
2. *What the cache holds is written just in time and never in excess.* A level is written only for a group with a
   place queued, by a warm request sent one step before the group's first place: the base's and the job's levels
   first, then the groups' levels at once. If measurement 32 shows that a request cut off at its cap does not
   write the cache, the first place of each level goes alone and the rest are released when it has answered.
3. *Depth first.* The places of a group are sent together and the group is finished before its slots go to a new
   one. A group is started only if its places can be served inside the life: the groups in work at once number at
   most p T_L / t, with t the time of one request.
4. *Idle gaps.* A level under which a place is still queued or awaited (a widening, a remake, a look's verdict)
   is read by a keep-alive request every T_L less a twentieth. A level with nothing queued is dropped at once if
   no use can come; if one may come (the whole check can send a place back, L9) it is kept while the chance of
   that use times w is above the gap in lives times r, and never longer than T_L w / r after its last real use.
5. *Between jobs* the base's level is kept alive for at most T_L w / r after a hand-back.
6. *The five-minute life is the default.* The one-hour life is a setting of the person's program; it replaces the
   keep-alive reads if measurement 31 shows its dearer write below what those reads cost.
7. *Under an active limit* no new group is started and the groups in work are finished (for D144).
8. *Needed and optional.* Needed: the keep-alive reads of point 4 under queued places (each avoids a write).
   Optional, each with a switch per group: the warm requests (they buy time); keep-alive on a chance; point 5.
   *Parameters a measurement sets:* w / r and the two write weights (31); whether a capped request writes, and
   how soon a second request can read (32); t (36).

**Why.** Mechanism 1, excess is free where an unused start costs nothing more. v3 opened the genome's case (far
more starting points prepared than used, the excess what gives robustness) and drew the line this decision keeps:
free for what programs prepare, not for what is paid when written [v3's block D114, read here; its source not
opened again]. An unused level costs w times its length. Preparing a round costs the same however few places are
due once fewer than about a hundredth of the items are [account: S7-11], which is why the program-made part is
made for every node and not per job.

Mechanism 2, the life restarts at each use. "Cached prefixes expire after a period of inactivity. Each request
that hits the cache resets the timer"; "Every turn since then has read through that prefix, which kept the entry
warm"; the one-hour life "charges a higher rate for cache writes" and "costs more on short bursts of work that
never idle past five minutes"; requests outside a main conversation get "Five minutes" on a subscription unless
`subagentPromptCacheTtl` is set (`prompt-caching.md` lines 253 to 290) [opened]; for a bare completion "The TTL
comes from the user's Claude Code settings, not from the call" (`plugins_mods_api.md` line 156) [opened]. Law
[mine, from these]: a level of P tokens read every interval under the life through an idle time T costs about
(T / T_L) r P; left to lapse it costs w P at its next use; reading is the cheaper while T is under T_L w / r. A
read through a group's level also reads the levels above it, so the base's level lives while any group is worked.
Size in the kit: T_L w / r is 62 minutes at w / r = 12.5 and about ten hours at 125; a chain of 20 K kept for an
hour costs 2.5 K to 25 K in reads against 25 K for writing it again. The platform spaces its own five-minute
tasks at 4 minutes 45 seconds for this reason [account: S4b-9]. Condition: a keep-alive is itself a request and
counts against whatever rate the platform allows (measurement 33).

Mechanism 3, the interval is a ratio of prices, and what is kept after the last use. "The cost/benefit tradeoff
for keeping a 4 Kbyte page p in memory buffers is an interarrival time ... of about 100 seconds"; the period for
which history is kept "should be about twice this period" (`oneil1993-lruk`, lines 440 to 445) [opened]. The
field's number moved with its prices [account: S7-20]; the kit carries the form and computes its own. For a level
whose next use is not known [mine]: paying r P a life until the reads add up to one write, and then stopping,
never costs more than twice the best choice in hindsight; that is the bound T_L w / r in points 4 and 5. Where the
next use is known (the generation's queue), no estimate is needed: keep it if that use comes inside T_L w / r,
drop it otherwise.

Mechanism 4, admission and thrashing. "The basic assumption in memory allocation is that a program will not be
run unless there is space in memory for its working set"; look-ahead was avoided for "the strong possibility that
preloading could be futile"; "when too many working sets occupy main memory, each is displacing another's pages
... 'thrashing' ... a large number of programs stalled in the page-wait state"; "first to balance memory, then to
balance processor" (`denning1968-working-set`, lines 520 to 524, 790 to 792) [opened]. Law in the kit [account:
S7-23, law mine there]: a level stays alive by real work only while a request under it falls in every life; with
p slots and t seconds a request at most p T_L / t requests fall in one life. Size: 13 groups at p = 4 and t = 90 s,
40 at p = 4 and t = 30 s, 160 at p = 16 and t = 30 s. Past it levels lapse and are written again: the meter goes
on writes while no place lands, which is thrashing in the kit's terms. Points 3 and 7 are the field's two rules.

Mechanism 5, a share with a cut-off. Where the cost of a miss is bounded, the best split of a fixed store gives
the rare kinds nothing [account: S8b-32, opened by its carrier]. For a level the miss is one write, bounded; so a
level is not written on a chance (point 2), and the only chance paid for is the short one of point 4.

Mechanism 6, the serial step. Sending the small side to every worker is a serial step, T(p) = t_send + t_work / p
[account: S3b-17]; one costly opening is shared by all who ask within an interval [account: S3b-24]; the platform
holds its own fan-out's later starts "until the first agent's response begins", for at most 5,000 ms
(`workflows.md` line 354) [opened]. A bare completion returns only when it is complete, so the kit's program
cannot see a response begin. The warm request makes beginning and end nearly one: its output is cut at a few
tokens. Size in the kit [mine]: with the illustration of D135 (levels of 8 K and ten times 12 K) the warm requests
add r times 208 K, 2 K to 21 K tokens, about 3 % of the input side at most, and take two short steps where v3's hold
took about two request-times (60 s to 180 s at 30 s and 90 s a request). Not known, and tried by measurement 32:
whether a request cut at its cap writes the cache, on models that always think.

The one-hour life, as arithmetic on the provider's list ratios (2 against 1.25 for the two writes) [frame, Q3]:
it pays when the idle lives bridged per level exceed 0.75 / r, which is 37 minutes of gaps at r = 0.1 and about 6
hours at r = 0.01. How the plan's meter weighs the two writes is not known, so the default needs no change to
the person's settings and the other branch waits for measurement 31.

What speaks against the choice. Keep-alive requests are spending that lands nothing; under a binding budget the
optional ones go first (D144's order). Depth first makes a generation's last groups start late; D147's reserve
and D144's sharing of capacity may break it for a slow place, at the price of mechanism 4. A level written by a
warm request and then never read (its group's places all refused before starting) is a write lost; the queue
makes that rare, not impossible.

What repeats v3: excess for what programs prepare and none for lists (mechanism 1). New against v3: warm requests
in place of the hold; depth first with a count of groups in work; the keep-alive rule with its interval and its
bound; the known queue in place of any estimate; the one-hour life as a branch with its break-even.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/prompt-caching.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/workflows.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/database/oneil1993-lruk/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/database/denning1968-working-set/text.txt` ;
record: `docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md` ;
the blocks S7-20 to S7-23, S7-11, S8b-32, S3b-17, S3b-24, S2-29, S4b-8, S4a-3, S4b-9 and S8a-23 as
accounts, and S6a-8, S2-10, S2-12, S4b-15, S3b-11, S8a-14 and S2-22 from their index rows: if S8b-32 is wrong
about the cut-off, a small share of levels written on a chance could pay and point 2 is too strict; if S4b-9's
4 minutes 45 seconds is wrong, the keep-alive interval is still T_L less a margin. assumption: a request that
reads a level renews every level above it, as the page's sentence on reading through a prefix says; assumption:
a keep-alive request with an output cap of a few tokens is charged its read and little else.

**Refuted if.** With reads spaced under the life the cache counts still show levels written again; or more than
about a tenth of a job's input-side charge goes on levels written a second time; or the warm requests do not
shorten the wait before a group's places start; or keep-alive reads over real jobs cost more than the writes they
avoided.

### D137. The model and the effort of every request: by kind, whichever lands a place inside the job's fault target at the least charge; the weaker first only where a failure is loud; the floors computed after the cut

**Depends on.** D125 (the fault share per place that the job's target implies; the budget); D135 (the levels each
model writes); D139 and D141 through lines L14 and L15; line L3; Q2 and Q3. It settles place 50 and feeds D144,
D145 and D153.

**Alternatives.** For the model: (a) one model for every place under a shared start (what the tree of shared text
would wish). (b) Each place on the weakest model that passes it, found by a cascade from the strongest tier down,
with a pinch (v3). (c) A table by role: planner, writer, summariser (v2; several built systems). (d) Fixed before
the job from estimates. (e) An assignment that follows what the run measures. (f) The cheap class first, raised at
a retry, the class of a kind fixed by its first results (the laboratory schedulers). (g) The cheaper tier with
several variants and a selector in place of the dearer tier once. (h) A fast weak model that acts at once and a
slow strong one that overwrites it. (i) A route fixed by kind of job. For effort: (j) the platform's default;
(k) one level for a job; (l) a level per kind of request. For the floors: (m) none (v2); (n) two cascades, each
with a pinch (v3); (o) a count per model and, where a family's limit binds, a transport rule.

**Ruled out.** (a): on the frame's numbers the levels are the small part of a place's charge and output the large
part (D135), so holding a place on a dearer model to save one write loses (mechanism 1 has the count). (n) and
(b) as v3 had them: a cached start is not used up by being read, so for text nothing cascades; and for strength a
cascade needs a supply per tier, where the plan's windows are "shared across all models" with a family limit
beside them [frame, Q2; account: S6b-1]. A pinch exists only where a family's limit binds. (c) and (i): a table is
not a measured pass share per kind of place [account: S3a-22, S3b-46], and a route that rests on this
repository's habits says nothing for another person's codebase. (h): the strong model runs for every place, so
both are always paid [account: S3a-34]. (j): the default thinking "can be tens of thousands of tokens per
request" (`costs.md` line 349) [opened]. (d) alone: estimates stacked by multiplying shares err low (mechanism 7).
Not ruled out: (g). It is D142's, and point 1 holds its place.

**Choice.** (e), (f), (l) and (o).
1. *The rule.* For every kind of request the standing store (D138) holds, per model and effort, the pass share q,
   the thinking and answer tokens and the time. The expected charge of a landed place is
   C = W_m [r (levels) + t + g (th + a)] / q, plus the looks that this model's passing work needs to stay inside
   the fault share per place (P3's formula, L14). The kind goes to the model and effort with the least C. Where
   D142 runs M attempts, q is replaced by the chance that one of M passes and the charge by M attempts. The table
   is set for a generation before its width starts, so that each model's levels are known and written once; it is
   fixed inside the generation and revised between generations and jobs from the outcomes.
2. *The weaker model first, only where a failure is loud.* A place that a program's check, a build or type check,
   or a test reaches goes first to the weaker model when its pass share there is above the ratio of the two
   charges; a place that fails is raised one model, once. A place no such look reaches is given the model whose
   passing work meets the target with the looks it has, never the weaker one for its price.
3. *A second model in a group* is allowed where the places moved save more than w times the levels that model
   has to write for them.
4. *A family's limit.* While a model family's limit is the active one (D144's reading), kinds move off that
   family in the order of least added charge per token freed, and no token of the short family goes to a kind
   that another family lands inside the target. At most (families + kinds - 1) routes carry anything.
5. *Effort is set per kind of request:* the lowest level at which C is least. Until measured: the lowest level
   for places whose change a template entry fixes, the middle one for other writing, a high one for the head, a
   low one for naming requests and for looks by a model. Where a change of effort does not keep the cache, effort
   counts with the model as part of what a level is written for.
6. *The head and an island's session* take the strongest model the plan offers at the start: a fault in the
   template costs a generation.
7. *Requests that judge relevance* (naming; any scoring of candidates) are not assumed to be the weakest model's
   work. They start on the middle model and are measured.
8. *The floors,* computed by a program for each generation after the cut. Count: the distinct text given, once,
   plus the edits and the looks' text. Charge: for each model the distinct text it reads, written once, plus the
   answers at the least thinking, plus the looks, each on the weakest model and effort that passes. Time: the
   depth times one request-time, the warm steps and one whole check. The floors take q = 1 and nu = 0; they are
   reported beside what was spent (D125), and a forecast is given as a range above the floor, never as a point.
9. *Parameters a measurement sets:* every entry of point 1 (measurements 31, 36, 40, 42); how many results fix a
   kind's row inside a job (start 20, the one count of D149, point 7; the scheduler behind mechanism 3 uses 25).
   *Optional spending, with a switch per group:* a
   stronger model or a higher effort than point 1 gives, to buy pass share while the budget is slack.

**Why.** Mechanism 1, the cache belongs to the model, and what crossing costs. "Each model has its own cache";
"With an API key or a Claude subscription, changing effort keeps the cache on Fable 5.1 and later, Opus 5.5,
Sonnet 5.5, and Haiku 5.5", and on other providers a change of effort reads everything with no hits
(`prompt-caching.md` lines 79, 97 to 99) [opened]; a bare completion runs on "The `model` you pass" and takes
`effort` as an option (`plugins_mods_api.md` lines 88, 125) [opened]. Law: a model used for a group writes that
group's levels once more. Size in the kit [mine]: levels of 20 K written for a second model cost 25 K of its
tokens. A place that costs 10 K to 26 K on the stronger of two models (D133's sizes) and moves to one that weighs
0.15 to 0.51 of it [frame, Q3] saves 4.9 K to 22 K if it passes alike, and the write costs 3.8 K to 12.8 K on the
same scale. One to three places pay for it. That is point 3, and it is why (a) falls: the two wishes of the
transfer record cross, and on these numbers strength wins wherever a kind has a handful of places in a group.

Mechanism 2, the cascade and the one condition it needs. In the field's table each interval's surplus is passed
downward and the largest shortfall added at the top; it holds for a quantity that is used up when used and moves
one way along a scale, and a pinch divides the problem in two [account: S6b-1, S6b-2, opened by their carrier;
v3 opened the same text]. On one meter with weights there is one supply and no pinch: the floor is then each
place on the tier whose weighted tokens per landed place are least, which is point 1. The plan has both forms at
once, so the cascade's rules are kept for the case they fit, a family's limit that binds (point 4): no transfer
across the pinch, and a least-cost transport plan uses at most (sources + sinks - 1) routes [account: S6b-3]. The
field's free parameter, the least approach, becomes the pass share below which a tier is not given a kind;
attempts per landed place are 1/q as area is one over the approach [account: S6b-4]. Whether a family's limit
ever binds before the shared windows on this plan is not known (measurement 31 and the plan's reading).

Mechanism 3, the cheap class first. Schedulers give a task a small class by default and a larger one at a retry
(1 GB at the first try and 4 GB "for remaining tries"; memory as the attempt number times a step); one measures
the first tasks of a category and then fixes the allocation, a new maximum counting after 25 successes [account:
S2-31, on an account only]. Law [mine there]: weak first costs c_w + (1 - q_w) c_s against c_s, so it is the
cheaper when q_w is above c_w / c_s. With the frame's weights that is a pass share above 0.15 to 0.51 for the
middle model before the strong one, and above 0.18 to 0.37 for the strong one before the strongest. Condition,
and it is the block's own: in the field a class that is too small fails loudly and the retry is safe; a weak
model can fail silently. The design changes the kit's side to meet it: weak first only where a program's look
reaches the place (point 2). If the account is wrong about the schedulers, the inequality still stands as
arithmetic.

Mechanism 4, assignment that follows the run. On one survey's worked example with estimates that turn out wrong,
a fixed plan took 34 units, a queue 30 and the adaptive rule 25; "The accuracy of task runtime estimates is known
to largely affect scheduling"; one system keeps for each resource "a score which increases with each successful
task execution and decreases with each failed attempt" [account: S2-25, opened by its carrier]. The example's
units are arbitrary and no gain is carried. Condition: kinds that repeat, inside a job or across jobs. In the
kit the table follows the outcomes between generations; inside one it is fixed, for a reason the field does not
have: a level is written per model.

Mechanism 5, a dearer resource pays only above its price ratio. Six programs on 2, 4 and 8 accelerators: the best
width ran from 2 to 8 by program, and the cost ratio is "the cost of the workflow [divided] by the xSpeedup"; one
program saved 56 % at 52-fold and another lost 629 % at 3-fold, which puts that machine's break-even near 23-fold
[account: S5b-31, opened by its carrier]. In the kit: the strongest model in place of the strong one pays for a
kind only where it cuts the charge per landed place more than 2.7 to 5.6 times [frame, Q3], through fewer tries
and fewer looks. For the head the fold is a whole generation, which is point 6.

Mechanism 6, a judging step has a threshold of strength. "smaller models ... decrease overall accuracy when used
for RCS, relative to not using a model at all. This indicated there is a comprehension threshold that must be met
for effective summarization and relevance evaluation"; the authors came "to utilize the best performing model for
the RCS operation. This differs from the intuition in prior work, which utilized a cheaper model"; and accuracy
rose significantly with the depth of the ranked list "from 1 to 10 ... and a long tail of diminishing performance
gains from 10 to 30" (`ai-paperqa2/text.txt`, lines 173 to 185, 731 to 734) [opened]. Condition: their task, the
scoring of passages against a question. v3 gave its scan to the cheapest model on an assumption; here the least
strength for such a step is measured (point 7; measurement 46 has the row).

Mechanism 7, thinking is output, and estimates err low. "Thinking tokens are billed as output tokens"; "You can't
turn off thinking on Opus 5.5, Sonnet 5.5, Haiku 5.5, or the Fable models"; "Adaptive-reasoning models ignore
nonzero budgets, so use effort levels there instead" (`costs.md` lines 349 to 353) [opened]. Size in the kit
[mine]: for a place with an answer of 2 K, thinking of 2 K against 20 K is 20 K against 110 K of output charge at
g = 5, beside an input side of 5 K to 7 K: about fourfold on the whole place. After sharing, effort is the
largest single lever on the charge. Not known: thinking tokens per level and model, and what a lower level does
to q (measurements 36 and 40). On estimates: a product of shares taken as independent "shrinks quickly", and
errors grow with every factor, "usually underestimates that can be off by several orders of magnitude" [account:
S7-24, opened by its carrier]; so the floors are bounds with q = 1 and forecasts are ranges (point 8). Targets are
set before the design they judge [account: S6b-5]; here that is after the cut and the template, when the duties
are known, as v3 had it.

What speaks against the choice. With a vote, a cheaper and specially fitted model did the dearer model's
single-attempt work on one kind of task at a hundredth of the price and could not on another [account: S5b-22];
its cheap worker was trained, which D126 excludes, so only the arrangement carries, and point 1 lets a weaker
model with M attempts win a kind where the count says so. Nothing here assumes that a stronger model passes what
a weaker one passes: q is per kind and model. Every figure of point 1 is missing today; until they exist the
table is the start values of points 5 to 7, which are a judgment and are marked so.

What repeats v3: a model by measured pass share per kind, and floors before the writing (mechanism 3's
inequality; mechanism 2). New against v3: one rule in the charge per landed place; the loud-failure condition;
the count for a second model in a group; the pinch only under a family's limit; effort per kind; judging steps
not assumed cheap; floors as bounds.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/prompt-caching.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/costs.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/ai-paperqa2/text.txt` ;
record: `research-tree/build/units/kit-final/design/FRAME.md` ;
the blocks S6b-1 to S6b-5, S2-31, S2-25, S5b-31, S5b-22, S4a-5, S4b-16, S4b-17, S3a-22, S3b-46, S3a-28, S3a-34,
S7-24 and S5a-48 as accounts, and S4b-7 from the frame: if S6b-1 is wrong and text or strength does cascade on
this plan, v3's two floors come back beside point 8; if the frame's weights are wrong, every threshold of this
block moves with them and its form stays; if S5b-31 is wrong, point 6 rests on the cost of a lost generation
alone. assumption: a kind of place has a pass share stable enough to choose by; assumption: the looks make a
weak model's failure loud where a program's check or a test reaches the place.

**Refuted if.** Places written by the weaker model fail their looks so often that raising them costs more than
the stronger model first; or, at equal looks, faults found after the hand-back are more frequent among places the
weaker model landed; or the pass share falls so fast with effort that the default level has the least C for most
kinds; or a kind's pass share moves so much from one generation to the next that the table chosen from it does no
better than one model for all.

### D138. The map kept true by rebuilding; a program holds the index; a standing store of separate counted entries; a stored rule acts first where its failure is loud

**Depends on.** D127 through line L6 (the map's kinds of node and edge); D131 through line L19 (accepted changes
are applied to a copy by a program); lines L7 and L22. It settles places 24, 69 and 72 to 75 and feeds D127,
D134, D137 and D150.

**Alternatives.** For the upkeep of the map and its summaries: (a) made again at once after every landing; (b)
computed on need, with a bit per node; (c) updated in place by increments; (d) changes held as a delta and merged
every k landings; (e) rebuilt from the code at an interval the drift law gives. For addressing a large store: (f)
a place-value tree walked down; (g) several independent coarse parts, with room for correction; (h) a tag that
keeps likeness; (i) an exact index held by a program. For what is remembered across jobs: (j) nothing (v1, v2);
(k) kept facts by content key and measured shares, in one sentence (v3); (l) a text of lessons that a model
summarises again; (m) two stores: the job's facts taken whole at once, and a standing store of separate entries
moved in small steps; (n) lessons under sparse tags with an adding read-out, recalled by likeness. For how an
entry grows: (o) a fixed step whose effect falls with what is held, and a discount; (p) a constant factor with a
cap. For idle time: (q) priority by counted use; (r) a mark; (s) shares by frequency; (t) the surprise signal.
For who acts on a kind of place: (u) a request always; (v) a stored rule where its measured confidence is higher.

**Ruled out.** (c) alone: a state kept up by increments drifts, and a kind of change the updater never registers
grows with the count, not with its root [account: S8b-4]. (a) inside a generation: the levels have to stay
byte-equal (L7). (f) walked by a model: a request for every level [account: S8b-8]. (h) as the main path: the one
test here was a null for one form, and where a program compares tags the sparse form retrieves worse than a
dense one [account: S8b-11]. (l): a store rewritten whole at each update is a learner with a large step and loses
old items [account: S8b-20], and a model's summary is the weakest kind of statement in a store. (n): its laws
need uncorrelated cases, which places of one codebase are not, and past its capacity a recall by likeness blends
into what was never stored [account: S8b-17, S8b-18]. (p): growth by a constant factor "quickly leads to very
suboptimal repertoire compositions", and that "persists, even if ... some global regulation caps" it [account:
S8b-33]. (j): every job would start from the start values.

**Choice.** (b) and (e) together; (i); (m) with (o); (q) and (t) by programs; (v) under a condition.
1. *Upkeep.* Inside a generation the map, the tree and the summaries are frozen. At its end a program updates the
   map for the changed files, clears the bit of every node above a change and computes those summaries again when
   they are next needed. During the whole check it also rebuilds the map from the code and compares the two. A
   difference is a fault of the updater: it is counted, and the rebuilt map is taken. No text a model wrote is
   kept up anywhere.
2. *The cached coarse page is not rewritten for a change.* Changed signatures go into L1 as a list. L0 is made
   again from the present base whenever it has to be written anyway, and otherwise when its stale share passes a
   cap (start: a quarter).
3. *Addressing.* A program holds the index, one entry per item of the map; it is never laid out in a request. A
   need is resolved by the exact name; failing that, by its coarse cues first (the kind of item, the area or
   file) and its fine cue after (a part of the name, the purpose), with exact edges ranked before any likeness;
   the top few are opened.
4. *The standing store,* one per codebase, written by programs only, as separate entries under exact keys:
   (i) figures per kind of request, model and effort: pass share, need share, thinking, answer, time, catches per
   look; (ii) counts of needs per kind of place, kind of item and distance (D134's scale); (iii) stored rules per
   kind of place and template-entry key: a rewrite a program applies, with its uses and passes; (iv) faults per
   kind of place: the class, the look that caught it, the count; (v) the read table: what every request was
   given and what its needs named. Every entry carries the content keys of the code its cases came from.
5. *Growth.* A case moves a figure by one over its count; after 20 cases by a fixed step of a twentieth. Nothing
   grows by a factor. The discount is by key and not by the clock: an entry weighs as the share of its cases
   whose content keys still exist in the base.
6. *Where a finding is written.* At once and whole into the job's kept facts (D149); into the standing store by a
   program when the job ends. The job's facts are kept until the entries they fed have 20 cases.
7. *Idle time* is spent by programs, at no tokens: the rebuild of point 1, the figures, the read table, and the
   replay of every stored rule on the present base (one that no longer reproduces its cases is retired). Going
   over by a model has a fixed budget per idle period, which is zero until a measurement shows a gain.
8. *What reaches a request.* The figures go to D134 and D137 and cost no tokens. Of the faults, the few most
   counted lines for the kind stand in the group's level, inside a fixed budget (start 300 tokens).
9. *Who acts.* A stored rule acts in place of a request for a place when the template entry's key equals the one
   the rule was made under, its pattern matches the place exactly, and a loud look reaches the place. Its output
   is a proposal and passes the same looks; where it fails, the request follows. A rule is made inside a job when
   the first landed places of a kind are instances of one rewrite: by a program that generalises the pairs of
   before and after, or by one request that writes the rewrite, taken only if a replay reproduces every pair.
   Whether a small first wave is run so that a rule exists for the rest is D143's.
10. *Parameters a measurement sets:* the steps and budgets above; the landed places before a rule is tried (start
    3); measurements 23, 28 and 60. *Optional spending:* the lines of point 8; any model work in idle time.

**Why.** Mechanism 1, a state kept up by increments, and the landmark. In the field's network the drift is
diffusive, the state is lost when it has moved half a spacing, a biased input does not average out, and the
correction has to arrive before that [account: S8b-4, opened by its carrier]. In counts [mine there]: with a
chance eps that one increment leaves the state wrong it is clean after n increments with chance (1 - eps)^n,
37 % after 100 at eps of 1 %. Condition: a landmark at hand. For state a program makes from the code the rebuild
costs no tokens, so the interval is one generation and the limit does not bind; the field's test, holding and
incrementing tried apart, is the comparison of point 1 (measurement 28 plants the changes). For the update in
place: single moments "allow simple dynamical tree updates", the forerunner that left a thicker part stale had
"a time asymmetry, which had the potential to introduce secular integration errors", and without updates "the
tree construction overhead would become dominant" (`gadget2-springel2005`, lines 478 to 481) [opened]. In the kit
a summary is a list (D134), which composes simply and can be updated exactly; nothing thicker is kept.

Mechanism 2, changes held and moved in batches. "batching messages divides the insertion cost by the batch
size", and reads pay for it, since a query must look at every level [account: S7-19, opened by its carrier]. Law
[mine there]: if each landing adds d tokens that later requests read and a rewrite costs w P, the tokens per
landing are least for a rewrite every sqrt(2 w P / (r d)) landings. Size in the kit: for a coarse page of 6 K and
60 tokens a landing that is 50 landings at w / r = 12.5 and about 160 at 125. Point 2 follows it in a simpler
form: the list rides in a level that is written every generation anyway, and the page is made again when it is
cold.

Mechanism 3, reading a compact code back needs a table as long as the range. With one read-out entry per unit of
range the compact code "does not now display an exponential advantage" [account: S8b-3, opened by its carrier].
In the kit the table is the map's index; held by a program its length costs no tokens, and laid out in a request
10,000 symbols at about 12 tokens are 120 K. A fine cue helps only after coarser ones have cut the candidates
below its repeats [account: S8b-9, on an account only]; in a top-few cut the exact signal decides over the broad
one [account: S8b-15]; several independent coarse answers single out an item, and using only a share of what
they could name leaves room to correct a wrong one: for 10,000 items and 8 answers a cue, 4.4 cues with no room
and 8.9 with half [account: S8b-1]. That is the form of a need (D133) and the order of point 3. If S8b-9 is
wrong, the order of cues loses its field and the over-report carries the load.

Mechanism 4, two stores with opposite steps, and how an entry grows. An item is taken whole at once by the fast
store and reaches the slow one by small interleaved steps; a step of 1 holds the last case only and a small step
settles on the rate [account: S8b-20]; what the slow store keeps is the spread of the cases [account: S8b-24, on
an account only]. In the model of the repertoire "each pathogen encounter leads to a fixed increment", the effect
of a hit falls with what is already held, "negative feedback ... is very important", "the precise levels of
updating do not need to be finely tuned", and a change limited to the entries that match "comes within 1%" of the
best global update [account: S8b-33, opened by its carrier]. Condition: few kinds present at a time, which is
the share of a job's places of a kind met before; not known (measurement 23). In the kit: a mean is exactly a
fixed increment whose effect falls with the count (point 5), entries are separate so an update is local, and the
field's discount by time becomes a discount by key, because a program knows exactly which code changed [mine].

Mechanism 5, the planner and the habit. "Each process proposes an action, and the action chosen for execution is
the one proposed by the process judged to be the more trustworthy of the two as determined by measures of
confidence that are maintained throughout learning. Early in learning the planning process ... is more
trustworthy ... But with continued experience, the model-free process becomes more trustworthy because planning
is prone to making mistakes" (`sutton-barto-cmu/text-ch14.txt`, lines 1475 to 1483) [opened]. A habit is blind to
a change in what is wanted: animals trained to 500 presses went on pressing for a reward made worthless, those
trained to 100 stopped [account: S8b-27]. A run that came out the same was exported as a fixed workflow "without
agentic decision-making" for high-throughput use [account: S5a-44]. In the kit: the confidence of a rule and of
a request are counts per kind (point 4); the habit's blindness is met by the first condition of point 9, the
equal key of the template's entry; and since a rule's attempt costs no tokens, it goes first wherever its
failure is loud [mine]: the expected charge is then (1 - h) C in place of C, h being the rule's share of passes.
Size, an illustration: a kind of 60 call sites, a rule after 3, h = 0.9 and C of 10 K to 26 K save 0.5 M to
1.3 M tokens and 51 request-times. The count at which rule and request cross per kind is measurement 60.

Mechanism 6, what is gone over. The count of re-runs made while still at work explained 0.554 of what was
replayed later; going over is a fixed amount that a cue moves and does not add to; a surprise is the outcome
against what was expected [account: S8b-21, S8b-25, S8b-29; S8b-22 for the mark]. The limit all four relieve is a
fixed budget. In the kit the going over is a program's and costs no tokens, so that limit binds only for work by
a model, whose budget is zero (point 7); the counted use and the surprise are kept as what ranks the lines of
point 8.

What speaks against the choice. Exact keys carry nothing over to a case that is like and not equal; that is the
price of no blends, and the store that would carry it over fails its own conditions here (the law of count: an
entry broad enough to cover like cases fires as often on cases it has no bearing on [account: S8b-30]). A rule
written by a request is program text nobody proved; a replay shows that it reproduces its cases, not that it is
right elsewhere, so it rests wholly on the looks. A language server could answer where a symbol is and whether
an edit type-checks [account: S4a-17]; whether the map uses one is D127's.

What repeats v3: content keys and measured shares per kind (one sentence there; mechanism 4). New against v3:
the rebuild as landmark with the comparison; the list in L1; the index and the order of cues; the five kinds of
entry; growth and the discount by key; programs only in idle time; the stored rule and its three conditions.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/gadget2-springel2005/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/hippocampus-cortex/sutton-barto-cmu/text-ch14.txt` ;
record: `research-tree/build/units/kit-final/design/FRAME.md` ;
the blocks S8b-4, S7-11, S7-19, S7-7, S8b-1, S8b-3, S8b-9, S8b-11 to S8b-15, S8b-17 to S8b-27, S8b-29, S8b-30,
S8b-33, S5a-44 and S4a-17 as accounts, and S8b-28 and S5b-14 from their index rows: if S8b-4 is wrong about
drift, the rebuild is still free and the comparison only costs program time; if S8b-33 is wrong about growth by a
factor, the mean of point 5 stands as ordinary counting; if S8b-27's account of the habit is wrong, the first
condition of point 9 is stricter than needed and nothing else changes. assumption: kinds of place recur within a
codebase often enough for an entry to reach 20 cases; assumption: the accepted edits of a mechanical kind are
instances of one rewrite that a program can apply.

**Refuted if.** The rebuilt map differs from the kept one in most generations, so that the updater is not worth
having; or needs resolved through the index open a wrong item more often than the right one; or a kind's figures
from earlier jobs forecast the next job's no better than the start values; or the outputs of stored rules fail
their looks more often than requests do, or faults found after a hand-back trace to them.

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
   its own text. Name: it uses a name that is in neither the map nor the given text, nor defined in the edit itself
   (the one test of D134, mechanism 3). Template: it breaks an entry.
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
    hold. Such a check is written by one request of its own, of the look's form (D133) and with a kind of its own in
    the attempt line (D149), sent when the template's checks have passed, beside the first wave. It is given the
    person's words and the template's faces and nothing a writer wrote; a program keeps it only if it fails on the
    base; its text has a maker line, and a program tests on the ledger that its key stands in no writer's request; it
    runs in the whole check and before the job's look. It is bought where the count of D139 asks for cover of the
    reading kind and the request names a behaviour a test can run.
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

**Depends on.** D126 (property 1: the forms of answer), D133, D139 (the row, the kinds, void), D140 (a model's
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
8. *The hand-back.* A worker answers in one of the fixed forms (D126, property 1; D151, point 8). A need names what is
   missing so that a program can
   test it: a symbol, a file, a key of the template. A true need is not a try and costs the place a wave (L7). A need
   for something that stood in the given text is a failed try of form. A second need for text from one place sends it
   to D132's lane 2, as an island of one place: one hand that can look things up. For every kind the report gives two
   measures: places landed right over all places, and over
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
   yet started are held and the entry goes to D130 as a need for the template. Only when the meter binds are the other
   places of an entry held until its first place has passed. The same hold serves D138's stored rule (its point 9):
   when the meter binds, the other places of a kind that has more than a set number of them wait until its first three
   have landed and a rule has been tried on them; the saving is the places left times the rule's pass share times a
   place's charge, the price one wave for the kind.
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

### D144. The controller: single rules joined by a least-of selector; remakes before fresh places inside a fixed total in flight; giving up in a merit order fixed for a generation

**Depends on.** D125 (the limits, the objective, "optional spending first, then width"); D126 (a program is the
centre; workers hold nothing); D130 (generations and their declared points, L18); D136 (the keep-warm switch, L16);
D139 to D143 (the loads and the optional spendings with their switches, L15); L4 and L11 for the sizes. It hands over
L17. It settles places 8, 9, 36, 54, 55 and 56 of the amended transfer record.

**Alternatives.** (a) One program that recomputes every size from the rates measured on the job at each event (kit
v2): it follows the job; it needs a model of the job and its settings are steps. (b) Three regions named beforehand
(tokens slack, the meter active, the check slots active), a few values held constant, one fixed list of what is given
up (kit v3, D120 with D110). (c) One optimising controller over all settings at once (the control field's
multivariable form): no switching logic and smooth changes; it needs a dynamic model and goes down as one piece. (d) No
allotting centre: one common quantity held at the root, every area opening and closing its own end units by its own
need, capacities that grow and shrink by one local rule on local signals (the vessel field at full strength): no table
and no plan of the tree, and it serves 10^9 end units that no plan could list. (e) A cascade: a slow true measure
(faults found after the hand-back, the whole check's result) moves the set point of a fast one (the pass share at a
place's looks). (f) The control field's decentralised form at full strength: layers a factor of four apart in time; in
the lowest, one single rule per limit, each giving the number of starts its limit allows, the least of them winning;
the active limits held first, then a few variables whose constant set point loses little; a flow fixed inside the redo
loop with the fresh feed left free; what saturates paired with what may be given up; settings from a recipe computed
before the width and trimmed only at points of control.

**Ruled out.** (a): a stepped setting worked out again from its own outcome need not settle. In the tree-code field's
worked case the iteration flips between two step sizes for ever, "about one quarter of one percent of the time ... far
too frequent to be negligible in a realistic situation" (the block-time-step paper, lines 161 to 166) [opened]; and a
model of the job good enough to compute a best size is not had [account: S6b-19]. (c): the same missing model; n inputs
and n outputs make n squared tunable elements against n for single loops (the control paper, lines 548 to 559)
[opened]; it returns only if single rules "will require excessive reconfiguration of loops" (lines 610 to 615) [opened].
(d): the limit it relieves does not bind here: its field has it because the structure "cannot be predetermined for
every individual vessel" [account: S8a-12], and the kit's controller holds every place and area of a generation as an
exact count. Its own failure is the kit's case: of two equal paths in parallel "fed by a fixed total flow rate" the one
that widens is rewarded "and tend[s] to increase further ... the diameter of one segment approaches zero and the other
carries the entire flow" (the shear-adaptation paper, lines 144 to 147) [opened]; under a binding meter the total is
fixed. Two parts of it are kept inside (f): the valve stands one tier above the end units, and need is told upward as a
count. (e) inside a job: a job has one to three generations (L5), so the slow measure gives at most three readings; the
condition "Response period of the primary loop has to be at least 4 times larger than the response period of the
secondary loop" (the control text, line 77) [opened] cannot be met. Across jobs it is handed to D153 as the form in
which the table of per-kind values is trimmed. (b) is kept in what it holds and falls short in three places: it names
its regions by hand, where a selector tells the active limit by which rule won; it has no rule for the redo loop; and
its list of what is given up is the same for every job, where the price and the gain of each item hang on q, P and the
spread of times of the job in hand.

**Choice.** (f), as eight rules.
1. *Layers.* Per request (seconds): the time limit, the lap, the retry of a passing failure (D147), the claim (D146).
   Per event: admission (rule 2). Per point of control (the end of a wave, the border of a generation; D130, item 2):
   the switches
   of optional spending and the trims. Per job: the recipe and the budget (D145). Per window: which jobs run (D145,
   D146). A layer writes only set points of the layer below and reads its counts; every constant of a lower rule sits
   in one table that the layer above can write.
2. *Admission by a least-of selector.* One rule per limit, each answering "how many more starts": the budget rule and
   the line rules of D145 (room over the declared charge of the next request); the count rule (requests in flight under
   the platform's number, a setting until measurement 33); the look rule (answers waiting for a check slot under b); the
   hand rule (one writer per text; an island's chain one request at a time); the ready rule. The starts allowed are the
   least of these. The rule that gives the least is the active limit, and its name goes into the record at every change.
3. *The total in flight is the fixed flow.* Inside the allowed total, remakes and looks by a model are served first and
   fresh places take what is left; fresh starts may fall to nothing. Second starts and early starts stand behind fresh
   places (D147).
4. *Overload.* The trigger is the stock of failed work waiting, whatever its cause; the sensor is that no slot is left
   once remakes and looks are served. The first move is rule 3 itself: fresh starts stop, nothing in flight is touched,
   nothing is added. If fresh starts have stood at nothing for one whole wave while tries remain, the controller raises
   one alarm for the generation (D148) and opens no new area.
5. *The valve is the area.* Opening an area costs its prefix once (w P). Areas are opened in the generation's order
   (D146); an open area with places left gets a start at least once per T_L less the platform's own margin (15 s in
   300) [account: S4b-9]; no area is opened that the allowed total cannot feed at that pace. An area's share never
   rises because its places pass more often; D142's growth of variants is capped per place and counted inside its area.
   While any token rule is the active limit no new area is opened.
6. *Held constant:* the active limits at their set points (rule 2 does it); the total in flight; the look buffer b, at
   twice the check slots (8 at four slots) until measurement 44. The job's cost is never held.
7. *Giving up.* Every optional spending arrives from its part with a price in tokens, a price in slot-seconds and a
   gain in seconds, as formulas (L15). Before the width starts the controller sorts them by gain per unit of each
   resource, at the per-kind table's values; the lists stand for one generation and are sorted again at its border from
   the job's own counts. When a token rule is the active limit, spendings are switched off from the bottom of the token
   list, one per point of control, in areas not yet opened first, until the forecast to the generation's end fits;
   after
   the last, the width falls with the rule itself. A spending whose gain rests on a share not yet counted in this job
   (counted: 20 cases of its kind, the one count of D149, point 7)
   stands below every one whose gain is counted. They return in the reverse order, one step per point of control.
8. *Steps.* A stepped setting (variants, places per request) changes by one step, only at a point of control, and a
   rise is taken only at a generation's border. The table of model and effort by kind changes only at a generation's
   border, one step at a time (D137, point 1; its point 4 acts there too); the tries of a kind are fixed before the
   width starts and are not the controller's to change (D141, point 9).
Fixed: the eight rules. Parameters that a measurement sets: b; the count limit; a least interval between starts if the
platform slows bursts (measurement 33); the table per kind of place and model. Optional spending of the controller's
own: none.

**Why.** Mechanism 1, layers of single rules. "the control system is usually divided into several layers, separated by
time scale ... The layers are linked by the controlled variables, whereby the setpoints are computed by the upper layer
and implemented by the lower layer" (the control paper, lines 19 to 35); of single loops: "tuning may be done on-line;
no or minimal model requirements; easy to fix and change", against "complicated logic required for reconfiguration when"
the active limits move (lines 554 to 566); closing a lower loop "introduces no new control limitations" provided its
set points and its measurements "are available at the next layer" and its controller is stable (lines 610 to 621)
[opened]. Condition: time scales that separate. Who holds it: a choice, made from the job's own shape (a request, a
wave, a generation, a job, a window). Size in its field: a factor of four between adjacent loops (the control text,
line 77) [opened]. In the kit [mine]: with a request of 30 to 90 s a five-hour window is 200 to 600 requests long,
between 4 cubed and 4 to the fifth, so three to four layers of loops fit above a request; the choice has four. A wave
lasts one to three request times, so a trim on a wave's outcome would stand less than four times above the lap; that
is why outcome-driven trims wait for the generation's border (rule 8). The count of what can be held [account: S6b-18]
is the settings less the stocks held less the settings at a limit: with the width at a limit, rule 6 names three held
things and leaves the switches of optional spending as the only free ones. Settings chosen from a measured property of
the job, switched without transients, are the field's answer where no one setting serves [account: S3a-51]: the table
per kind and rule 8.

Mechanism 2, the selector and the pairing. "Design one controller for each CV. Switching: Use min/max selector on
controller output"; "Pair a manipulated variable (MV) that is likely to saturate with a low-priority controlled
variable (CV) (can be given up)"; when it saturates: "Do nothing. Why? Because control of this CV should be given up
anyway"; "Only neighboring switches need to be considered" (the fifth course, lines 350 to 384, 499 to 502) [opened].
Condition: one input serves several limits; here the input is the start. Who holds it: a choice. Size there: none
carried. In the kit [mine]: the width is what saturates and elapsed time is what is given up (D125), so no rule has to
act when a limit is reached; and the least of the rules is itself the reading D125 asked for: the active limit is told
with no model of the job. Six rules as single loops are six tunable elements; as one joint controller, 36.

Mechanism 3, where the rate is set, and why a rule on the feed loses little here. "Identify the main bottleneck ...
Set the production rate at this location"; with the rate set elsewhere the loss "is usually zero, as deviations ... can
be averaged out over time, provided we have storage tanks"; inventory is held "using the outflow downstream of the
location where the production rate is set, and using the inflow upstream of this location" (the control paper, lines
305 to 314, 377 to 392) [opened]; at a bottleneck "Back-off = Lost production" (the first course, lines 634 to 638)
[opened]. Conditions: storage between the stages; a bottleneck that stays put. In the kit [mine]: an answer waiting for
a look is a file and costs no tokens to hold, so the storage exists by nature; what a long stock costs is late notice
of a fault that a whole wave shares (the bank's rule that everything made between a stage going bad and a check
noticing is bad [frame, 2.3]) and a lapsed prefix for its remake; hence b small and bounded. Tokens are committed when
a request is sent, so for the meter the feed is the bottleneck's own location. The bottleneck moves inside a job (the
head, then the meter or the slots, then the whole check), which in the field makes re-assignment "probably unavoidable"
(lines 399 to 402) [opened]; the selector follows it without re-assignment because every stock before the looks is
held by what is put in. Size there: none that can be assigned [account: S6b-21]. In the kit: b at twice the slots is
the laboratory software's factor for a waiting stock [account: S2-23, S2-21], a first value.

Mechanism 4, the redo loop. "Fixing the fresh feed rate of a recycled component is NOT a good idea. Possibility of
overfeeding induced instability", with "Snowballing" and "NO FEASIBLE STEADY STATES" on the figure (the seventh course,
lines 111 to 116) [opened]; the opposite fixing fails where the feed has to be kept: "keeping D or F constant (Luyben
rule) yields infeasible operation for relatively small feedrate disturbances" (the control paper, lines 706 to 708)
[opened]. Condition: the feed may fall. Who holds it: D125 (a job has no rate it must keep). Law [mine, with L15]: at a
share f failing per pass the writers and looks carry 1/(1 - f) times the places: 1.11, 1.43 and 2 at f = 0.1, 0.3 and
0.5; with the total fixed at p the fresh rate is p (1 - f) / T_r and falls by itself as f rises. A second start takes a
slot of the same total, so the lap cannot feed load into load. Missing: whether f rises with the number in flight
(measurement 44). By D126 no worker reads another's unaccepted work, so only the platform's own slowing could couple
them [account: S6b-14 for what follows if it does].

Mechanism 5, overload. Causes of unlike kinds start one response; "protein transcription and translation are halted,
possibly to reduce the burden of protein damage", while the helper genes are induced "until the cells are normalized";
the pile of damaged product appears "to be the likely initiating event" (printed doubled in the copy); the switch "is
negatively regulated by the chaperone proteins ... This suggests a negative-feedback loop" (the heat-shock review,
lines 70 to 79, 143 to 147, 166 to 168) [opened]. Condition: starts can be stopped at once; held by D126 (one program
decides every start). The text hedges ("possibly", "suggests") and the cell's sizes are not carried. In the kit: rule
4; no separate measure of load exists or is needed.

Mechanism 6, the valve one tier above the end units, with need told upward [account: S8a-8, S8a-13; the fourth power
of the field's law has no counterpart]. In the kit [mine, from R4]: an area's tokens do not depend on its pace unless a
gap passes T_L, when (w - r) P is paid again: 24.8 K at P = 20 K, w = 1.25, r = 0.01. With p in flight the allowed
total feeds about p T_L / T_r areas at the least pace: 20 at p = 4 and 60 s, 13 at p = 4 and 90 s, 213 at p = 64 and
90 s. So the valve binds at small widths or long requests, and at an area's tail; L16's forty areas at once are not
reachable below a width of about eight to twelve.

Mechanism 7, the order of giving up. A limit that is not active has no price [frame, D125, its place in Boyd]; so each
spending is priced in the resource whose rule is active and in no other. The ranking by gain per unit of it is [mine];
the tie rule is the field's "we stack guaranteed improvements ... and then implement theoretical improvements on top of
these", rolled back from the last until the target is just met [account: S6b-27]. Illustration with assumed inputs
(P = 20 K, tail 4 K, answer and thinking 2 K at 5, r = 0.01: 14.2 K a later request; n = 100; T_r = 60 s; tries taken
as independent): a second variant at q = 0.6 adds 0.71 attempts a place, about 1.0 M, and saves about 2.5 waves: 3 to
7 K tokens for a second saved. Second starts at a spread of one (D147) add 13.6 requests, 0.19 M, and save about five
request times: 0.6 K a second. The variant is given up first and the second start last; at a spread of a half the
second start buys nothing and leaves the list. None of this is a result.

What speaks against the choice. In the field's own case four of fifteen combinations of limits were "NOT handled" by
one structure with selectors [account: S6b-24]. Under a fixed list more slots can finish later, within
1 + (n - 1)/n' [account: S1-40]. The laws are for steady running and a job starts and ends empty. When one stage is
made faster the saved time can return as bursts on the stage behind it [account: S3a-36]: hence the least interval
between starts as a parameter. What repeats v3, and the law that puts it there: starts pulled by the active limit
(mechanism 3); a few values held constant ("The main issue here is not to find the optimal setpoints, but rather to
find the right variables to keep constant", the control paper, lines 262 to 264 [opened]); optional spending first
(D125). New against v3: the selector as the teller of the active limit; rule 3 and rule 4's sensor; the merit order per
resource; the area as the valve; steps at points of control; the layers with their factor.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/c3-skogestad-cce2004-complete-plants/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/c3-thailand19-course5/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/c3-thailand19-course1/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/c3-thailand19-course7-kaistha/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/F/woolf-control/11-03.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/mdpi-2024-heat-shock-response/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/makino-etal2006-blocktimesteps/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/vessels/pries-secomb-shear-adaptation/text.txt` ;
record: `research-tree/build/units/kit-final/design/FRAME.md` ;
the blocks S6b-19, S6b-18, S6b-21, S6b-24, S6b-27, S6b-14, S2-21, S2-23, S3a-36, S3a-51, S1-40, S4b-9, S8a-8, S8a-12
and S8a-13 as accounts: if a usable model of a job existed (S6b-19), alternative (a) or (c) would return; if a local
rule were shown stable under a fixed total with fewer set values than the table (S8a-12, S8a-13), (d) would return for
the sharing between areas; if S2-23's factor is wrong only b's first value changes; if S4b-9's margin is wrong rule 5's
interval changes by seconds; assumption: each part's formulas for price and gain can be evaluated before the width
from counts a program has; assumption: f does not rise with the number in flight.

**Refuted if.** In runs the active limit named by the selector changes more often than once a wave on most jobs (the
lists then never apply); or fresh starts stand at nothing with tries left on more than a small share of generations
(the loop is then the job, and the cut or the view is at fault); or the order computed before the width differs from
the order counted at the generation's end on most jobs; or holding b at any constant costs more elapsed time than a
size recomputed from the measured check time on the same jobs; or f rises with the number in flight.

### D145. The meter: tokens counted where they are spent and reserved at the start; a budget from the job's own plan; three levels under every line; the plan's reading as the slow trim and as a separate trip

**Depends on.** D125 (the budget and the lines are never given up); D133 (every answer returns its four counts and its
model; L11, L21); D137 (the job's floors and the model per kind); D144 (the selector, the order of giving up). Q2, Q3
and Q14 of the frame. It settles place 59.

**Alternatives.** (a) The platform's default: run until the plan refuses, wait, continue into the next window. (b) A
set-back from the line by the largest rise seen between two readings, with the plan's reading as the only instrument
(kit v3: 43 points in ten minutes). (c) The platform's own caps on a run, in turns and in money at list price. (d) A
table of spend per kind of worker fixed before the run, and width as the least of the capacities over the needs (the
genome code's resource rule). (e) The process industries' arrangement at full strength: the quantity is measured where
it is spent; the set point stands back from a hard limit by the reading's bias plus rate times response time; three
levels, each sized as if the one below had failed, the last on a separate path; a slow loop that integrates holds the
level while a fast one holds the pace; declared amounts are admitted against named limits.

**Ruled out.** (a) as the rule: the line is crossed first and signalled after ("A thread that stops at your plan's
limit waits and by default continues on its own when the limit resets. Its work then counts against your next usage
window", the projects page, line 499 [opened]); D125 forbids crossing. It stays as the net under the third level. (b):
when "the usage endpoint is rate limited" the reading shown is the last one loaded "within the past 60 minutes" (the
costs page, line 104) [opened], and a loop on a late reading is bounded: "Time delays ... require that the bandwidth
and the crossover frequencies be sufficiently small" (the limits chapter, lines 822 to 827 [opened]; the inequality's
symbols are lost in the copy, and the block S3a-50 reads it as no correction faster than 0.64 to 1.9 times the delay).
On that reading alone the pace could be corrected once in tens of minutes while a wide job spends in minutes. (c):
turns and list-price money are not points of the plan (the caps are "--max-turns" and "--max-budget-usd", the mods
page, lines 359 to 360 [opened]); a worker of one request has no turns; whether a program's own requests add to a
run's money total is stated on no page read. Kept as a possible outer trip for the lanes' sessions. (d) is kept as the
form of the job's plan inside the choice; alone it has no answer to a table that is wrong, and its source's table "is
fixed per job type; the code does not measure" [account: S3b-14].

**Choice.** (e), in six rules.
1. *Where tokens are counted.* At the answer: the four counts and the model of every request, exactly, by the program
   that sent it. Before it, at the start: a reservation of the request's declared amount, its input as built and its
   output at the cap it is sent with. The job's position is spent plus reserved, turned into points by a table of
   weights per kind of token and model.
2. *The budget.* Before the width starts the controller computes the plan of the job from counts it has: the prefixes
   written (w P per area, per T_L and per model), the requests of places at 1/(1 - f) by kind, the candidates of D127
   counted among the places (a first wave of n/S requests where n places change and S is the share of fired candidates
   that do), the looks by a model with the proofs of every counted look (D139, point 6), the check made from the
   request where one is bought (D140, point 10), the head and the naming requests, each by L11's charge; then the
   optional spendings as planned. Budget = k_B times
   the needed part, plus the optional part. k_B is a parameter: the ratio of actual to planned needed spend that
   nineteen of twenty earlier jobs stayed under (D153 keeps the ratios); 2 until five jobs have run, since in this round
   estimates fell short by 1.2 to 2.6 [frame, 4.3]. The budget is reserved against the free room of each meter at the
   job's start. A job whose needed part does not fit a meter's room is not started wide: the person is told the room,
   the need and the reset, and the job waits or runs the part that fits, by a setting given before the job.
3. *Three meters, one rule each.* The five-hour window, the weekly window and the limit of each model family have a
   line each: the plan's limit, or a lower one the person has set before the job. Each gives one rule to D144's
   selector. When a family's rule is the active one D137 is told and may move kinds of place to another family; the
   shared windows cannot be relieved that way.
4. *Three levels under a line.* Level 1, shedding: when the forecast to the generation's end passes the set point,
   D144's rule 7 begins. Level 2, the set point, where starts stop in ordinary running:
   SP = line - bias - rho_o (a + T_stop). The bias is the relative error of the weights times the job's own spend since
   the last reading that agreed; rho_o is the largest rise per minute of the plan's reading that the kit's own count
   does not explain, from the log the kit keeps on this plan; a is the age of the reading in hand. The job's own
   requests add no rate term, because they are reserved when sent. Level 3, the trip: the plan's own reading, taken by
   a second path (the session's usage call, and the platform's refusal itself), at line - (rho_o + the own rate) T_stop:
   no request of any kind is sent, whatever the kit's count says.
5. *The slow loop.* Each fresh reading of the plan is set against the kit's count over the same span; a share of the
   difference is added to the weights each time and carried forward, so that the level the job holds is the plan's and
   not the table's. Between readings the last trim is held and the set point moves down with a.
6. *At a line.* The job does not fail and does not run on. Starts stop; what is in flight returns and is kept; the
   state is the record. The person is told once, at once, by a route that spends no model tokens (D148), with the
   reset time and what the wait will cost: the prefixes of the open areas written again, the sum of w P. At the reset
   the job goes on by itself unless the person has set otherwise, after reading the plan and checking the base again
   (D131).
Fixed: the six rules. Parameters: the weights (measurement 31); k_B; rho_o; the trim's share; the lines. Optional
spending: none.

**Why.** Mechanism 1, measure where it is spent. Time delays "cannot generally be avoided by choice of sensor or"
actuator location and are a matter of the "computing and communications architecture" (the limits chapter, lines 287
and 289 [search]; the frame opened the passage). A request's "`result.usage` holds the token counts the Claude API
reports for a request, plus the `model` that answered: `input_tokens`, `output_tokens`, `cache_read_input_tokens`, and
`cache_creation_input_tokens`" (the events page, line 339) [opened], and a program's own request returns a usage
object of the same kind [account: S4b-2]. Condition: the sender is a program that sees every answer; held by D126 and
D146. In the kit [mine]: the delay of the job's own count is nothing and its error is the error of the weights. By the
frame's one fit the weights are known within factors (Fable 2.7 to 5.6 against Opus [frame, Q3]), so until measurement
31 the bias is the large term, and rule 5 exists to shrink it while the job runs.

Mechanism 2, declared amounts against named limits [account: S2-20]: a start is admitted if and only if the declared
amounts of what runs, plus its own, stay within the limit. Condition: the declarations can be trusted. For a request a
program built the input is exact and the output is a cap; a choice. A sent request cannot be called back; the
reservation is what makes that harmless. The form of the table is the genome code's [account: S3b-14].

Mechanism 3, the back-off and the levels. "If constraint cannot be violated dynamically ('hard constraint'): Required
Back-off = 'measurement bias' + maximum dynamic control error"; where only the average matters, the bias alone;
"Reduce variance ('Squeeze') and 'shift' setpoint"; worked: a limit of 95 with a bias of 1 and a control error of 2
gives a set point of 98, and 96 into a tank that averages (the first course, lines 605 to 610, 625 to 628, 643 to
654) [opened]. The levels: the high alarm "is NOT used to control routine filling (filling should stop before the
alarm sounds)"; each gap is sized on "the worst combination of filling rate and time taken"; at the last "It should be
assumed that the action taken to respond to the [alarm] has not been successful", "The remote and automatic systems
must now be assumed to have failed - even if they appear to be working", and each margin "must be recorded in writing"
(the fuel-storage standard, lines 904 to 905, 994 to 1006, 1031 to 1032) [opened]. Conditions: a hard limit; a worst
rate that is known. The plan's line is hard by D125. The worst outside rate is the person's other use: the person's,
not knowable ahead, so it is logged. Size there: 3 points of purity; three gaps of minutes times the fill rate. In the
kit, formulas with illustrations [mine]: by the frame's one fit a job of 100 places at 1.67 attempts and 15 K
fresh-input equivalents a request is 2.5 M, about 0.4 points of the weekly meter on Sonnet, 1.1 on Opus and 3.7 on
Fable; at p = 16 and 60 s the own rate is 0.24 M a minute, and a T_stop of 1.5 minutes is 0.06 to 0.5 weekly points by
tier (the five-hour meter's weights are not fitted). The stop is cheap. The costly term is rho_o a: at the one rise
this repository has logged (43 points in ten minutes on the five-hour meter [frame, Q2]) a reading ten minutes old
stands for 43 points and one an hour old for more than the window. With outside use that large the job is paced by
the reading's age and not by its own spend. That is the price of sharing one meter; it is the person's, and the kit
cannot remove it.

Mechanism 4, the slow loop. A fast loop whose sensor resets cannot hold a level; the level is held by the slowest
loop, which acts until the error is gone; a correction in proportion leaves a share of the disturbance (15 of 100 in
its field); the level defended is the level at the sensor [account: S8a-10]. By the cascade's condition (the control
text, line 77) [opened] the trim has to act at least four times more slowly than the admission it steers; readings
minutes apart against starts seconds apart meet it. Condition: a reading a program can take: "`usage()` ... returns
context window use and plan limits" (the mods page, line 428) [opened]. Its unit, its age and how often it may be
called are on a page nobody read (measurements 2 and 35); the plan's page gives no event for a meter crossing a line
[account: S4b-25].

Mechanism 5, the wait. A passing failure is retried with doubling waits and then paused with its state, not failed;
for a spent window no such ladder reaches the reset, so the pause is the whole mechanism [account: S3b-23]. Condition:
nothing is lost by stopping; held by D126 (the state is on the work), which is what makes the platform's default
costly for a session and cheap here. The platform's own wait goes stale when the computer has slept about half an hour
[account: S4a-6]; the timer here is the controller's (D146).

What speaks against the choice: the reading may be an hour old; the weights were fitted once, on sessions of another
shape; k_B is a guess until jobs have run; a budget per job can hold back a job the window would have carried; a
second path for the trip exists only inside a session (the usage call), so with the port down the trip is the
platform's refusal alone. What repeats v3 and the law that puts it there: a set-back from the line (mechanism 3). New:
the count at the answer and the reservation; the budget; three levels with a separate trip; a formula in place of one
logged rise; the trim; the family rule; the wait as a planned state with its price.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/c3-thailand19-course1/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/pslg-fuel-storage-lopa/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/D-learning/D15-astrom-murray-fbs/fbs-limits_24Jul2020.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/F/woolf-control/11-03.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/costs.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/claude-projects.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_events.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `research-tree/build/units/kit-final/design/FRAME.md` ;
the blocks S2-20, S3b-14, S3a-50, S8a-10, S3b-23, S4a-6, S4b-7, S4b-25, S4b-38, S4a-7 and S4b-2 as accounts: if S3a-50's
reading of the delay bound is wrong, alternative (b) is ruled out by the sixty minutes alone; if S8a-10 is wrong about
the residue of a proportional correction, rule 5 could correct in one step; if a single request does not return its
usage (S4b-2), the count moves to the port's hook on each request and nothing else changes; assumption: the weights of
the kinds of token are stable over a job's length; assumption: a program can take the plan's reading at ages of minutes.

**Refuted if.** After the trim the kit's count in points still differs from the plan's reading by more than the room
a job needs (the weights cannot be steered by); or the plan's reading cannot be taken by a program at all, or only at
ages where rho_o a exceeds a window's room on a quiet plan; or more than one job in twenty is stopped at its budget
with k_B at its counted value; or a job that waited at a line and went on costs more in rewritten prefixes and a stale
base than starting again.

### D146. The centre and the hand-out: one program whose only state is the ledger, with a thin port inside a host session; it waits by event; one pool, the longest first; no shared claim

**Depends on.** D126 (properties 1 and 5); D130 (L18); D133 (the worker is a single request sent by a program inside
a session: the frame's Q14 and L11); D144 (rules 2, 3 and 5). It settles places 16, 49, 51, 52, 53, 60 and 65.

**Alternatives.** (a) A model's conversation as the centre (the platform's project conversation). (b) A script the
platform runs, starting one subagent per item (the workflow): 16 at once by default and a held start so that helpers
read one prefix; its unit is a session with tools. (c) A program outside the platform that starts, reads and stops
whole sessions. (d) The whole controller as functions inside the host session's own process. (e) No centre: workers
pull from a shared list and claim by a file lock (kit v3's alternative (c)). (f) Nested dispatchers, one per area
under a root (the laboratories' answer to a slow centre). (g) The laboratories' pilot at full strength: one
placeholder taken once from the slow outer scheduler, tasks bound late inside it at the inner program's own rate;
here one host session that takes no turns, a thin port in it that sends single requests and reads the plan, and the
deciding program beside it as an ordinary process whose only state is the ledger.

**Ruled out.** (a): each decision is a turn over a window: "Claude uses tokens of its own reading what threads report
and deciding what to do next" (the projects page, line 510) [opened]; a centre that takes a minute a decision has a
ceiling near 0.02 a second [account: S5a-16, mine there], under one start in the time of a request; D126, property 5,
forbids it already. (b) and (c): what they hand out is a session, which D126 ruled out as the worker; both stay as
carriers of the lanes' sessions (D132), (c) by the commands the platform supports for it [account: S4b-27]. (e): the
absence of a centre relieves a limit that does not bind: one store on a database "saturates between 5-6.5 workflows per
second", and its makers' rule is that "utilization will be high when the level of concurrency is kept at or below the
number of seconds per task" (the workflow-system paper, lines 685 to 694) [opened]; the kit needs p / T_r starts a
second, 0.04 to 2.1 over L3's range; and a lock by file failed at twenty equal sessions in one account and served
sixteen in another [account: S5b-35]. (f): the same limit; nesting bought an order of magnitude where one scheduler
stood at 10 jobs a second [account: S2-19], and a program in memory stands orders above the need. (d) is not ruled out
by anything that was tried. What is read weighs against it: the module "has no Node.js APIs, no timer globals such as
`setTimeout`, and no network or file access of its own"; a process it runs is cut if "still running at the timeout,
which is 30 seconds by default"; "Timers stop after the module reloads"; and a hook "has a time limit on its own
execution time" whose value is on a page nobody read (the mods page, lines 194, 269, 418, 436) [opened]. It is kept as
the other branch: if the reference page (measurement 2) and one trial show that a process call can run a check to its
end and that timers live as long as the host, the port and the controller may be one program.

**Choice.** (g), in ten rules.
1. *The controller* is one process per job on the person's machine. It holds the map, the cut, the copies, the check
   slots, D144's selector and the ledger. Everything it knows is rebuilt by reading the ledger; it may be stopped and
   started at any moment. A second controller on the same job is kept out by one claim on the ledger, taken by one
   atomic act with the holder's process id, and released only on evidence that the process has exited: the holder
   writes a line each minute, as the port does (D152, point 11), and the claim passes to another only when that line
   has been missing for a set number of intervals (start: two) and the process is gone; a process id alone is not
   taken as evidence.
2. *The port* is the kit's code inside one host session (the placeholder). It does four things and decides nothing: it
   sends the requests the controller orders (the model and effort, the prompt as blocks with their breakpoints, the
   output cap, the time limit; no system text, by D135, point 2);
   it writes each answer whole, with its usage, into a spool folder under the attempt's id before it tells the
   controller; it reads the plan on a timer and passes the reading on; it carries the gates D148 gives it. The host
   session takes no turn after its start.
3. *The channel* between the two is local files, with an event behind them and a slow poll behind the event (60 s).
   Either side may be absent for a while and nothing is lost: orders wait in a folder, answers wait in the spool. After
   a person's stop the platform refuses a program's calls until the next input and queues none; the orders stay in
   their folder and the port makes them again.
4. *Waiting.* No session waits. The controller waits on an answer's event, on a check's exit, on a timer.
5. *The hand-out* is one list for the job, pulled by free capacity: a slot is never left idle while the selector
   allows a start and a place is ready. Inside D144's classes the order is: islands first; then places by a count from
   the map that stands for their time, the longest first; ties by the generation's order of areas. That order is made
   by the same count before the width: groups that hold an island first, then by their longest place; D143's first
   starts (one place of every template entry and of every kind) are taken first among the places of the groups D144's
   rule 5 has open. One pool of request
   slots and one pool of check slots; no partition per area.
6. *No shared claim.* The controller hands out; a place is fired once per tag (D149, point 1), that is once for each
   wave, try, variant and second start that D141, D142 and D147 allow; every start reads the
   ledger first; an answer is taken only for an attempt the ledger lists as open and a place not yet accepted; any
   other answer is a spare (D142) or is refused by its tag.
7. *Buffers.* Ready work is held ahead of the workers without bound: programs make it and it costs no tokens. Answers
   ahead of the looks are held to b (D144).
8. *The ledger's speed.* One appended, flushed line per change of state; whole texts go to files named by their
   content; a start is announced only after its line is written. Required: six times the changes of state a second,
   that is 6 (p / T_r) times the changes one place makes.
9. *Between the person's jobs* on one plan: a job is admitted by D145's reservation; when two or more admitted jobs
   meet an active limit the allowed starts are shared in proportion to one over each job's remaining planned spend, at
   least one each; never all to the shortest.
10. *A job's width has a ceiling of its own:* the least of its disjoint pieces c and W / S.
Fixed: rules 1 to 8 and 10. Parameters: the poll behind the event; the count that stands for a place's time
(measurement 39); the exponent of rule 9. Optional spending: none.

**Why.** Mechanism 1, the pilot. One placeholder is taken once from the machine's own scheduler and then "accepts and
executes tasks directly submitted to it": the outer scheduler decides once, the inner one per task at its own rate
[account: S2-12, itself account only]. Its condition is a way to start tasks inside the placeholder that does not go
through the machine's launcher. The platform has one: "A mod can send its own requests to a model"; the request holds
"The `model` you pass", then "your `system` if you pass one", "One user message, your `prompt`", project context "Not
included", tools "None"; "Both calls use the session's credentials, so they bill to the user's plan" (the mods page,
lines 82 to 96) [opened]. Who holds the condition: the platform. How many such calls run at once and in a minute is
stated nowhere (measurement 33). Size in its field: more than 100 tasks a second [account]. In the kit [mine]: the
outer scheduler decides once per job, at the host's start, and every start after it is the port's call. A timer's
callback "runs outside any event, so it keeps running between turns and doesn't start one" (line 213) [opened]: that
is what lets the host stand without turns; how long it stands is not on the page.

Mechanism 2, the ceiling of a centre is one over the time of one decision. Size in its field: 5 to 6.5 a second on a
database, "over 99% for a 100 second task ... if the concurrency is kept low" (lines 685 to 705) [opened]; in memory
three to six orders more [account: S2-19]. In the kit [mine]: starts a second are p / T_r: 0.04 at p = 4 and 90 s,
0.53 at 16 and 30 s, 2.1 at 64 and 30 s. With six changes of state a place the ledger takes 0.3 to 13 lines a second;
rule 8's factor of six is the field's own margin (a load of one against a ceiling near six) and asks for 2 to 77
appends a second. Missing: the timed append on a person's machine (measurement 17). Continuity gives a second size:
every place passes the controller, so its own serial work per place has to stay under T_r / p, 0.47 s at p = 64 and
30 s [account: S8a-1, mine there].

Mechanism 3, the two parts kept apart. "When a client cannot upload the results of a work unit to the originating
work server, it instead returns the work to the collection server ... This allows the client to continue to make
progress even when the servers are down ... When the server returns, it is not flooded with requests from waiting
clients" (the volunteer-computing paper, lines 206 to 220) [opened]. Condition: the second receiver can tell which
results are owed; here by the attempt's id. In the kit: the spool. An answer that has been paid for is never lost with
the controller, and a restarted controller does not send again what is still in flight; a place whose answer never
comes is D147's.

Mechanism 4, waiting by event. Under polling one internal step moves per interval; the code that replaced polling
keeps a slow poll "as a fail-safe" behind the event [account: S5b-15, S3b-26, S2-27]. In the kit [mine]: a place makes
about six changes of state; a poll of five seconds at each would add 30 s to a request of 30 to 90 s; the event adds
nothing, and the slow poll bounds a lost event at one interval. Who waits sets the price: a session's wake re-reads
its window (R1), a program's costs no tokens [account: S4b-25, S4a-32].

Mechanism 5, the order. For any list that never idles a free slot the finish is at most W/p + S, and the useful width
is about W/S [account: S1-39]. The order still matters: "if the number of data blocks is reasonable and there is no
obvious long tail task, the whole program is generally load balanced", and "long tail tasks could be avoided by
prioritizing time-consuming blocks even without fine-grained segmentation" on one node, while on six nodes the slow
blocks had to be cut as well (the variant-calling paper, lines 110 and 361) [opened]. Condition: a cheap count that
ranks places by time; the field's count caught nearly all slow blocks with about one flag in three right, and a wrong
flag cost little [account: S5a-10]. Not known for code (measurement 39). Law in the kit [mine]: a wave lasts about the
larger of its longest place and all work over p, so the tail rules when p exceeds n / K; at K = 3.4 (the field's) that
is n under 14 at p = 4 and under 218 at p = 64: at L3's widths the order is worth having on most jobs.

Mechanism 6, one pool. Pooling a number of streams saves a share of capacity that a partition gives up in order to
keep one part's runaway from the rest; the partition's condition is a failure that holds a resource without releasing
it [account: S3a-45, S3a-53]. In the kit that condition is removed instead: every request and every check has a time
limit (D147) and tries are one to three (L15), so nothing holds a slot without end; four partitions half busy would
cost 37.5 % [account].

Mechanism 7, between jobs. Shares as each job's work to a power near minus one beat equal shares by 11 % and
first-come by more on one cluster's mix, and "parallelism control has the greatest impact" [account: S2-24]. Condition:
the work known before the run; D145's plan gives it. The figure is not carried; the rule and rule 10's ceiling are.

What speaks against the choice: two programs and a channel are more to build and to break than one; the host's life
with no turn taken, the number of calls at once and the time limit of a hook are untried; "Every one of these calls is
itself an event" that an earlier mod "can observe, rewrite, or refuse" (line 439) [opened], so on a managed machine the
port can be refused. What repeats v3 and the law that puts it there: one program outside every session (mechanism 2);
starts pulled by free room (D144). New: the pilot's two parts and the spool; the event with a poll behind it; the
longest first; the ledger's required speed; the width's own ceiling; shares between jobs.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/fireworks-2015/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/foldingathome-beberg-2009/squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/adshcspark-2019/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/claude-projects.md` ;
the blocks S2-12, S2-19, S5a-16, S8a-1, S5b-15, S3b-26, S2-27, S4b-25, S4a-32, S4a-33, S1-39, S5a-10, S3a-45, S3a-53,
S2-24, S5b-35, S4b-27, S3b-19, S3b-20, S2-36 and S4b-21 as accounts: if the pilot's sizes (S2-12) are wrong nothing
changes, since none is carried; if S1-39's bound does not hold for a list that is reordered as places finish, rule 5
loses its guarantee and keeps its field case; if S3a-53's cost is wrong the choice between a pool and partitions rests
on the time limits alone; if S2-24 is wrong rule 9 falls back to first come, first served; assumption: a host session
can stand without turns for a job's length; assumption: the platform accepts a program's single requests at the
selector's rate.

**Refuted if.** The platform accepts single requests from a program only at a rate or a number at once below what the
selector would otherwise allow on most jobs (the count rule is then always the active limit, and the form of the
centre is beside the point); or a host session cannot be kept alive without turns for a job's length; or timed appends
of the ledger fall under rule 8's figure; or the longest first, by any count the map has, ends waves no sooner than
the generation's plain order; or one area's faults hold the pool often enough that a partition's cost would have been
the smaller loss.

### D147. The slow place and spare capacity: a second start at the wave's tail, sized from the measured spread; a time limit that replaces; spare slots to the same place before the next

**Depends on.** D126; D130 (a wave and its end; L10, L18); D133 (L11); D141 and D142 (tries; which passing attempt is
kept; spares; L15); D143 (the early start); D144 (rules 2, 3, 5 and 7); D146 (the hand-out and the spool). It settles
places 35 and 37.

**Alternatives.** (a) No second starts. (b) Idle slots spent by a priority order (kit v2). (c) A lap per kind, a
multiple of the measured time, armed for every place; under a limit no new areas (kit v3, D115). (d) A constant chance
of firing per unit of time while the first is out (the first hypothesis of the genetics text). (e) A time-out that
declares the first attempt dead and issues the place again (the laboratories' heartbeat). (f) Slow places foretold by
a count, cut finer and started first, and no reserve. (g) At the limit the first attempt is kept as far as it got, or
forced to one answer. (h) Spare slots to the next place, on the guess that this one passes. (i) The cell's reserve
joined to the cluster software's trigger, at full strength: starts armed in excess before the run at no cost; a second
start that fires by itself as the first runs late against its kind's own median, and only once most of the kind has
answered; under slowing the reserve is spent inside units at work and units not started are held; the stretch with no
start inside it is named.

**Ruled out.** (a): right only where the spread of times is small (below). (b): it spends on what is idle, not on
what is late. (d): one of two hypotheses of its field ("It is currently not clear what drives the firing of dormant
origins", the dormant-origins review, line 296 [opened]; the other was read by nobody), and it fires on places that
are not late. (e) alone: a time-out replaces where a lap adds, and replacing throws away a request that may be about
to answer; kept as the second clock. (g): a part of a change to code is not a change, and one request has no state to
answer from [account: S3b-47]. (f) is not a rival: it is D128's cut and D146's order, and acts before the wave where
the reserve acts inside it. (h) is kept and ranked (rule 5). (c) is kept in form and changed in size and trigger:
armed for every place at one multiple, it fires where it cannot gain.

**Choice.** (i), in six rules.
1. *Armed.* Every unit that is one request has a second start prepared before the wave: a place, an island that fits
   one request, the head, a look by a model. The preparation is the first start's own text and costs nothing. One
   second start per unit per wave.
2. *The lap.* A second start fires for a unit in flight when all of these hold: the reserve's switch is on for its
   area (D144); a share phi of its kind in this wave has answered (0.9), or, for a kind with fewer than ten in the
   wave, the kind's time in the table stands in for the median; its elapsed time has passed g times the median of
   those answers (g = 3 at first) and a floor; a slot is free behind remakes and fresh places. If the area's prefix has
   gone unread for T_L the second start is priced with the prefix written again.
3. *Per kind, from the spread.* Once a kind has twenty timed answers in a job (before that, from the table) the
   controller computes the wave's expected end with and without the reserve from the kind's spread, sets g at the
   knee, and switches the reserve off for the kind where its gain per token falls under the next item of D144's list.
4. *The first to pass its looks is kept* (D142 says which if both pass); the other's answer, if it passes, is a spare.
   A sent request is not called back unless the platform proves able to (measurement 1).
5. *Spare capacity,* in this order: the wave's own late units (rules 1 to 3); then early starts of the next generation
   on entries D130 has declared final (D143); then nothing. While any token rule is the active limit second starts
   fire only in open areas and early starts not at all.
6. *A lost worker,* by kind of failure, each with its own clock. An error returned: a passing one (the platform's
   overload, a lost connection) is tried again on a counter of its own, apart from the place's tries, with doubling
   waits (20 s first, five attempts, 300 s in all), and then the place is held with its state; a refusal for the plan's
   limit goes to D145 at once; any other error ends the attempt with no wait. Silence: every request is sent with a
   time limit of G times its kind's median (G = 10 at first, never under g + 1); at the limit the attempt is closed as
   lost and the place is fired again with its attempt number raised; an answer that comes late is a spare or is
   refused by its tag. An answer written and not taken into the ledger: found at every start of the controller by
   reading the spool against the ledger.
The stretches with no reserve are named in every job's record. They are a session in a lane (D132) and the whole check.
Fixed: the six rules. Parameters: phi, g, G, the floor, the ladder. Optional spending: every second start and every
early start.

**Why.** Mechanism 1, a reserve that fires by itself. "Under normal conditions, dormant origins do not fire and are
passively replicated by the fork coming from adjacent activated origins"; "When the fork is slowed down ... the
density of active origins increases. In contrast, in conditions that accelerate fork speed ... fewer origins are
active"; the cell "starts compensating for the decrease in fork speed within half an hour", "at the level of
individual clusters"; the engines are loaded "in a large excess", and removing part of the excess gives
"hypersensitivity to replication inhibitors due to the lack of dormant origins" (the dormant-origins review, lines 237
to 261) [opened]. Conditions: spares armed before the run; an unused spare cleared at no cost; a neighbour that can
finish the stretch. In the kit: the first holds by rule 1 (a choice); the second holds for the prepared text and
breaks for a fired request, which costs its charge, so the reserve is optional spending (D125); the third is D126's
state on the work. Size there: 20 to 30 % of the armed starts used [account: S6a-1]; not carried. A reserve is spent
by firing and has to be armed again [account: S6a-39]: one per unit per wave.

Mechanism 2, the trigger. "How many times slower a task is than the median to be considered for speculation": 3;
"Fraction of tasks which must be complete before speculation is enabled for a particular stage": 0.9; a least run
time "to avoid launching speculative copies of tasks that are very short"; the whole off by default (the cluster
software's configuration page, lines 2873 to 2906) [opened]. A second system ends tasks "twice as slow as compared to
the average" and needs "a large number of small tasks" for its statistics (the task-library manual, lines 1150 to
1159) [opened]. Conditions: many like tasks; slowness that belongs to the attempt and not to the task. Who holds them:
the first is the job's (kinds with few places fall back on the table); the second is not known for a model's requests.
Law in the kit [mine]. Let a kind's times be log-normal with spread sigma about a median of one. A wave of n ends near
the time x that one place in n passes. With a second start at g a late unit ends at g plus the lesser of two draws,
so x solves n P(T > x) P(T > x - g) = 1. At n = 100 and g = 3 with sigma = 1: 13.6 % fire and the wave ends near 5.3
medians in place of 10.2; at g = 2, 24.4 % fire for 4.7. With sigma = 0.5: 1.4 % fire and the end stays at 3.2; no g
gains more than a sixth, and that for a fifth more requests. So the reserve pays where the spread is about one or
more and not at a half, and g = 3 sits at the knee of the first case. A lap that is relative to the wave's own median
rises with the platform's load, so a slow platform does not set second starts off. Missing: the spread per kind
(measurement 39); whether a second attempt's time is independent of the first's (41 asks the like question of
outcomes).

Mechanism 3, under slowing. The checkpoint kinase "is required for firing of dormant origins within active
replication clusters, as well as for repression of other replicons that are not yet active" (lines 242 to 244)
[opened]. Condition: the state of a unit is on the unit. In the kit: rule 5's last sentence, and D144's rule 5.

Mechanism 4, the stretch with no start. The regions that break show "a paucity of replication origins" and "an
incapacity to activate additional origins in response to replicative stress"; "their fragility correlates with the
absence of additional replication origin firing when replication is slowed down"; "Most ... correspond to long genes
(>300 kb)" (lines 280 to 286) [opened], against units of about 100 kb [account: S6a-1]. In the kit [mine]: the cell's
own failure (the gate passed with the stretch unfinished) cannot occur, since a generation ends only when every place
is settled (L10); it shows as a late job, and the named stretches say where. What is armed has to stay valid while it
is held [account: S6a-8]: rule 2's last sentence.

Mechanism 5, a clock per kind of failure [account: S5a-18, S2-34, S3b-23]. Silence is found after a multiple of the
reporting interval (4 and 10 in two systems, two missed beats in a third); the ladder waits 20 s times 2 to the
(N - 1), five attempts. A request reports once, at its end, so its interval is the request. Restart against suspend
[account: S1-33]: suspend only if the work repeated on a restart costs more than holding the worker; for one request
the repeated work is at most that request, so the answer is always restart.

What speaks against the choice: the model of times is an assumption until measured; if slowness belongs to the place
(a long answer, long thinking at a fixed effort) the second start is as slow as the first, and only D146's order
helps; the loser spends to its end. The archive's tail rule (idle capacity to the last tasks) is taken only as rule
2's last condition, because a free slot is not free tokens [account: S3b-15]. What repeats v3 and the law that puts it
there: the lap, and no new areas under a limit (mechanisms 1 and 3). New: the trigger's two conditions; the law that
sizes the reserve per kind or removes it; the head and the looks armed; the second clock; the order of spare capacity.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/courtot2018-dormant-origins/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/A-labsched/spark/configuration.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/A-labsched/taskvine/index.txt` ;
the blocks S6a-1, S6a-2, S6a-5, S6a-8, S6a-39, S2-11, S3b-15, S3b-47, S3b-23, S1-33, S5a-18, S2-34 and S5a-10 as
accounts: if the ladder's figures (S3b-23) are wrong only rule 6's waits change; if S5a-18's multiples are wrong G's
first value changes and the measured spread sets it anyway; if S3b-47 is wrong about partial output, alternative (g)
would return for requests that carry several places (D143); assumption: the times of one kind of place are near
log-normal, or at least have a spread a program can estimate from twenty answers; assumption: a second attempt's time
does not follow the first's.

**Refuted if.** The slowest answers of a kind stay within about twice the median on real places (the reserve is then
off everywhere and the decision is its rule 6); or second starts answer no sooner than the firsts they shadow; or
waves with the reserve end no sooner than without it at the spread measured; or the ladder of rule 6 is reached so
often that held places, not slow ones, set the job's time.

### D148. Enforcement: by construction first, then holds that rest closed inside the kit's own programs, then the platform's gates set to refuse and proved at every job's start

**Depends on.** D125 (the three limits never given up); D126 (properties 1, 3, 5 and 6); D131 (accepted changes are
applied by a program to a copy and the person's files change once; L19); D133; D146 (the controller and the port);
L20 (the rules each part hands over). It settles places 62, 66, 67 and 68.

**Alternatives.** (a) Words to the model: an instruction in the prefix. (b) A list of tools without the write tools.
(c) Settings hooks that refuse a write before the tool call (kit v2's gates). (d) The write call answered by a program,
its arguments taken as the proposal. (e) A copy of the tree per worker, checked by the platform and merged afterwards.
(f) The safety practice of the process industries and the cell's checkpoint at full strength: a rule that must hold is
held where the action is impossible, or where a hold rests closed and is lifted only by a positive report; every guard
has a stated cover, a stated direction of failure and a proof with planted faults at a rate above the demand; two
guards count as two only when they share no cause; every bypass is named, shown and returned.

**Ruled out.** (a): "An instruction like "never edit `.env`" in CLAUDE.md or a skill is a request, not a guarantee"
(the features page, line 189) [opened]. (b): a tool list without the edit tools "can still change files through Bash"
[account: S4b-32]. (c) alone: "On most events, when a hook fails or times out, Claude Code still carries out the
action. A policy hook with a wrong path or a crashing script then lets everything through" (the hooks page, line 942)
[opened]; and a gate on the edit tools does not see a shell's writes [account: S4a-24]. (d) alone: a hook that fails
before it passes the call on is skipped, "and the next handler runs in its place", and if its own handler fails too
"the command then goes on as it would without the mod" (the events page, lines 461 to 485) [opened]: the write then
happens. (e) alone: the four checks "read the path an edit targets, the directory a command runs in, and the text of
the command. None of them tracks which files a shell command writes, so a command that writes into the main checkout
without running git there, such as `cp` or a shell redirect, isn't refused by them" (the worktrees page, line 121)
[opened]. Each of (c), (d) and (e) is kept as a layer for the sessions of the lanes; none carries a limit of D125 alone.

**Choice.** (f). Every rule of the kit gets the strongest carrier, in this order, that exists for it, and the job's
record names the carrier, what it does not see and which way it fails.
1. *By construction.* The action does not exist. A worker is a request with no tools (D126): it cannot read, write,
   run or ask. So "no worker writes the person's files", "a worker reads only what it was given" and "no worker reads
   another's unaccepted change" need no gate. Text in an answer is data: the controller acts only on the fields of the
   fixed form, and an instruction that reached a worker through the code it was given can reach nothing but that
   worker's own proposal.
2. *A hold that rests closed, inside the kit's own programs.* The actor goes on only on a positive entry in the ledger,
   written by the checker, for exactly the thing in hand. The lander writes the person's files only if the ledger holds
   "the whole check passed" for the hash of the result it is about to write and the person's tree still has the base's
   hash; a missing, unreadable or differing entry is no landing. The port sends only orders that carry the ledger's
   line for their start, so the budget and the lines of D145 stand before every request. An answer becomes a proposal
   only if a program parses it in the fixed form with every name from the closed lists; a small repair by program
   first, else the attempt is a failed attempt, counted by D141. Each form check of L8 and each rule the parts hand
   over by L20 that speaks of what a proposal holds is of this kind: checked by a program on the proposal, before any
   look by a model.
3. *The platform's gates, for sessions with tools* (the lanes of D132). Such a session works in a copy the kit's
   program made; it runs with the tools its lane needs and with deny rules for everything outside the copy; the hooks
   the kit adds are set to refuse on failure where their event allows it, and the kit's hook in the host carries a
   handler that denies; after the session ends a program compares the person's tree with the base's hash before
   anything of the lane is taken. These are three layers of unlike kinds (the copy, the rules, the scan). The scan sees
   every write and can undo none: it stops the landing.
4. *Proved at every job's start.* Before the width the kit plants one fault for each guard that carries a limit of
   D125 and requires the refusal: a landing with no pass entry; an order with no ledger line; a reading above the line
   fed to the trip; a change that carries a proof's tag offered to the lander (D139, point 6); and, where a lane will
   run, a write outside the copy by the edit tool and by a shell copy. A guard
   that does not refuse stops the job before any token is spent.
5. *Checked before the start, never asked during.* A program checks every precondition before the first request: the
   platform's version against the floors of what is used, the port loaded, the models allowed, the plan readable, the
   copy makeable, the base recorded and its whole check passing, the tools and rules of each lane. A worker of one
   request asks nothing. A lane's session runs where "a call that needs approval is denied unless something approves
   it" (the headless page, line 324) [opened], and the kit approves nothing in the person's place; a denial listed in a
   lane's result holds that lane's product until a program has shown the denied action was not needed, else the lane
   hands back as held.
6. *Nobody at the keyboard.* The host session is started in a folder of the kit's own (the run's folder under the
   unit's data folder, D151, point 9) and never inside the person's codebase, because a run with no terminal "treats
   the folder as trusted, so hooks committed in a repository's
   `.claude/settings.json` run in a folder you've never trusted" (the hooks page, line 4384) [opened]; a lane's session
   in a copy of the codebase is started unattended only if the person has trusted that codebase before. The kit raises
   four things to the person and logs everything else: the budget cannot cover the needed part; the job waits at a line
   until a stated time; a precondition is missing; the job has left the width. Each has one fixed response. They go by
   a status file and, where the host has a surface, by the platform's notice; nothing is written into a conversation.
7. *Overrides.* No setting switches off a guard of a limit of D125. Any other loosening is a named line of the job's
   description, shown in the record while it holds, and it ends with the job. The kit's gates live in the kit's own
   unit of installation (D151) and never in the person's settings files.
Fixed: the order of carriers and rules 1 to 7. Parameters: none. Optional spending: none; the proof at a job's start
costs seconds of a program's time and no tokens.

**Why.** Mechanism 1, a rule is as strong as what holds it. A hook "Fires on its event without Claude deciding"; with
a skill "Claude interprets the instructions; outcome can vary"; "If a rule must hold every time, make it a hook rather
than a prompt instruction" (the features page, lines 181 to 189) [opened]. The request a program sends has "Tools:
None" (the mods page, line 92) [opened]. Law [account: S4a-20, S4a-25, mine there]: a rule in a gate holds on the
gate's cover times the share of its runs that reach a decision. In the kit [mine]: for rule 1 both factors are one by
the form of the request, so D126's unit is also the strongest carrier there is. The guarding then moves from between
the model and the machine to inside the kit's own programs, which act "with the same permissions as the user running
Claude Code" (line 418) [opened] and which no guard of the platform covers [account: S4a-39].

Mechanism 2, the hold that rests closed. The cell's damage sensor "is constantly translated and then immediately
degraded ... When DNA damage is detected, p53 gets phosphorylated, which stops it from being degraded"; it "is mutated
in as many as 50% of all cancers" (the checkpoints text, lines 207 to 209) [opened]. Law [account: S6a-9, mine there]:
a gate that rests closed costs one report per passage and cannot fail silently by not being called; a check that is
called costs nothing at rest and fails silently when the call is lost. Condition: a choice. The field's own limit
carries with it: one sensor is one point of failure; hence rule 4. In the kit the report is a line a program writes,
so the standing cost of the field has no counterpart.

Mechanism 3, the direction of failure, and the proof. The platform's gates fail open unless told otherwise (above); a
timed-out hook "doesn't block the tool call ... so don't count on a stalled hook to act as a gate. To block the call
when the hook times out, set `onFailure: "block"`" (the hooks page, line 908) [opened]. A guard on demand fails with
its rate of going dead times the interval between proofs, over two, "provided the function can be proof-tested at a
frequency that is greater than the demand rate"; "the test frequency, 1/T, should be at least 2 and preferably" five
"times the demand frequency" (the reliability paper, lines 93 to 100; the sign before the 5 is lost in the copy)
[opened]. Condition: proofs made end to end, under the conditions of a real demand [account: S6b-29]. In the kit
[mine]: the demand on a guard of D125's limits is rare (a kit that works never tries to land unchecked work), so real
demands prove nothing about it; a proof at every job's start makes the interval one job whatever the rate of going
dead, which is not known (measurements 29 and 42).

Mechanism 4, order and reach on the platform. "The first mod is outermost: it sees the event before the others and the
result after them, and it decides whether the others run at all"; hooks of managed settings run "before the first
mod's" hook; those of other settings files "run after the last mod calls `next`" (the events page, lines 439 to 455)
[opened]. So no gate the kit installs can be sure to stand first. That is the platform's, and it is the reason no
limit of D125 rests on a platform gate. Where a gate is defined decides who can switch it off [account: S4a-40]: rule
7's last sentence.

Mechanism 5, the answer's form. A reply checked by a program against a form and closed lists, with a named error and a
counted try behind it, lost under one reply in a hundred to form for one model and most replies for another in one
recorded system [account: S3b-30; S5a-45, a partial account]; the remedies go in the order of their cost, a program's
repair first. Not known: that share for the kit's form and models (measurement 37). Mechanism 6, overrides and alarms:
every bypass authorised, recorded and returned, and what is not a replacement in kind proved again before the next
start [account: S6b-34; the line between the two is not given there, and rule 4 makes it unnecessary by proving at
every start]; alarms kept within what their receiver can act on, each with one plain response [account: S6b-33].

What speaks against the choice: the kit's own programs are guarded by nothing but their tests and rule 4; the scan of
rule 3 cannot tell an escaped write from the person's own edit, and refuses both; on Windows a path check written with
forward slashes never matches, and where PowerShell is the shell a matcher on the other shell never fires [account:
S4a-24], so the lanes' layers are weakest on the machine this was written on; whether the sandbox confines a shell's
writes there is on a page nobody read; the rules the other parts hand over by L20 were not seen, so this decision
gives the rule that assigns a carrier and not the table. What repeats v3 and v2, and the law that puts it there:
proposals only, and the lander's stop (D126; mechanism 2). New: the order of carriers; the hold in place of the called
gate; the proof at every start; the host outside the codebase; the four raised states.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/features-overview.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/hooks.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_events.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/worktrees.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/headless.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/libretexts-dalton-young-8-01-checkpoints/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/icheme-xviii-23-pfd/text.squeezed.txt` ;
the blocks S4a-20, S4a-21, S4a-22, S4a-24, S4a-25, S4a-26, S4a-39, S4a-40, S4b-31, S4b-32, S4b-33, S4b-34, S3b-30,
S5a-45, S6b-29, S6b-33, S6b-34, S6a-9, S4a-34, S4a-35, S4a-43, S4a-18, S4a-28, S4b-22, S4a-16, S3b-55 and S5a-43 as
accounts: if S4a-24's list of routes is short of one, rule 3 has a hole the scan still finds after the fact; if S5a-45
(a partial account) is wrong the form check still rests on S3b-30; if the platform's guards did cover a program's own
acts (against S4a-39), rule 2 would be a second layer and not the only one; assumption: a program can read, before a
job, every precondition rule 5 lists; assumption: the base's hash can be taken and compared at the price of seconds.

**Refuted if.** A planted shell write from a lane's session reaches the person's tree with all three layers in place
and the scan does not find it; or the proof at a job's start passes while the same fault, planted in the middle of a
job, is not refused; or more than a small share of answers fail the form check after repair on the models D137
chooses (the hold then throttles the width); or the preconditions cannot be read by a program on this platform (the
port's listing, the version, the trust of a folder), so that jobs stop at their start for causes a person has to find.

### D149. The kept record is written first and the request is made from it; one maker for every text; results cross and replies do not; fields as fine as the borders and no finer than their count of fillings

**Depends on.** D126 (properties 1, 3, 5 and 6); D127 to D148 through L21 (each part's list of facts to keep is in
its hand-back and is taken whole); D146 (the ledger is the controller's only state; one appended, flushed line per
change; texts in files named by content; the spool); D148 (holds lifted only by a ledger entry); D138, point 6 (how
long a job's facts are kept); L21 and L22. It settles place 29, and the record's side of place 28. It replaces v3's
D121.

**Alternatives.** (a) State in the windows of sessions, with notes at a hand-over (a session as it is). Strong:
nothing to build. Weak: a value in a window ends with the window. (b) A ledger with claims, leases, registered reads
and entries written by workers (kit v2). (c) Facts kept by the program per place and generation, "sufficient and
finest at the borders", tested by one long session against short workers (kit v3, D121). (d) The whole transcript as
the record, which is the platform's own: every message in a file, a resumed session reads it all again. Strong:
complete. Weak: it is a path and not a state. (e) A summary in fixed sections written by a model at each hand-over,
or a small shared store or log that models write at fixed points (S3b-38, S3a-20, S5a-38; the platform's
compaction). Strong: short. Weak: a model's account. (f) A shared world model that a model updates between cycles
(S5a-29). (g) The provenance engine's arrangement at its strength (S5b-10, S5b-11, S5b-12, S2-36, S3b-18, S3b-20,
S3b-21, S3b-22): the record is written first and the run is made from it; a stored text never changes and is known by
its content; every text has one maker and an orchestrating step only returns what exists; writes go content first,
pointer second, announcement last; every start reads the record first. Neither v2 nor v3 had it. (h) (g) with what
four other fields add: fineness has two errors and so an optimum (S5a-26); results cross a round and replies do not
(S3b-32); a hand-over record is built from what the incoming side needs and is cross-checked by it (S6b-38); what
comes back is counted on both sides of the reader (S3b-9); a kept thing has a declared life (S2-37, S8b-28) and a
place that outlasts the events around it (S4a-11).

**Ruled out.** (a): the one reversal v2 made; the platform's own table says where a value has to live to last
(mechanism 6). (b): an entry written by a worker is a model's account of itself, and with one request per place
nothing is ever half done, so the entry has no job (v3's ground, D121) [file]. (d): a successor that is given the path
takes it for a requirement: "with history, overwrites rise from 15% to 30% of handoffs and redos from 15% to 39% of
reentrant runs" (the paper on agents in shared codebases, line 330) [search]; and whoever reads a transcript pays its
whole length at every request (R1). (e) and (f): statements a model made by combining several outputs were right
far less often than statements from one task: "82.1% of literature review-based statements were validated with
primary sources, and 57.9% of synthesis statements" (that system's text, line 158) [search]; a report written by one
model over all items missed 24.5 % of them at 20 items a run and none at 3 [account: S5a-40, read whole]; a summary
saved only at the end loses the run at a crash [account: S3b-38, from a partial account]. (c) is kept in substance
and falls short in four places: it asks for sufficiency and does not say how it is obtained; it knows one direction
of fineness only; it does not fix the order of writes or what a restart may assume; and it names no life for what is
kept.

**Choice.** (h). Fixed:
1. *Written first.* For every request the controller first appends the attempt line: one tag for all parts (job,
   generation, wave, place key, variant, try with its class, kind of start, a rising attempt number); the kind of
   request (worker, look, naming, head, warm, keep-alive, proof, check from the request); the content key of every
   level and of every part of
   the tail, in order; model, effort, output cap, time limit; the versions of the request's form and of the place's
   row. The request is composed from that line and the texts it names by one function, and from nothing else. So the
   record holds all a worker was given by the order of writing, not by care.
2. *Texts never change.* Every text is stored once under the hash of its content; a line names texts by key. What
   changes (a place's state, a switch, a mark) is a new line, never an edit. The order of every write: the text's
   bytes, then the line that names it, then the event that tells of it; a deletion runs the other way.
3. *One maker.* Every text has exactly one maker line: a request's answer, or a named step of a program (a
   composition, a cut, a reduction, a summary, an assembly). A step that chooses or passes on (the selector, the pick
   among passers, a spare put in, the lander) writes "returned", never "made". A program checks on the ledger:
   made-by at most one; links only from later to earlier. The graph of makers has no ring; it is the graph D150
   walks.
4. *What comes back.* The answer whole as it was returned, with whether the model answered, the reason if not, the
   four counts and the model; then the parser's records, one per part of the fixed form (D151), with the count per
   answer: blocks in = records out + counted drops. A reader that drops without counting ends the attempt as void,
   never as a pass. Then each look's outcome (pass, fail, void) with the check's name and the hash of its message.
5. *States.* A place has a closed list of states in a fixed order (cut, ready, sent, answered, form passed, row
   passed, accepted, assembled, landed) and named side states (held as a need, stale, lost, refused, request-side,
   spare). Every stage begins by reading the stored state and returns what is stored where its work is already
   there.
6. *What crosses.* From one request to the next on the same place: only what programs made (a verdict as the check's
   name and message, cut; the items a need named; the accepted outward text of a place it is ordered after). Never a
   reply, a reasoning, a worker's statement about its work, or a thrown attempt. From one generation to the next: the
   entries with their states, the accepted answers, the held needs, the set that runs again, the counts. A decision
   that more than one place leans on crosses only as a template entry (D129). No line is a model's statement about
   several workers' outputs. Where a model's words are kept (a head's entry, a look's cited sentence) they are that
   request's answer, with its maker, and act only through the tests their owners name.
7. *Fineness.* The fields are those the parts handed over under L21, each read by some rule, and no others. They are
   finest at the borders: every change of a place's state, every text given, every test's outcome. A field acts as a
   figure only once it has been filled 20 times (D138's count); below that the report says "not yet known" and the
   start value stands. What holds across many places is named first, as template entries and the base's conventions,
   and is never obtained later by summarising fine lines.
8. *A holder's hand-over record* has fixed entries per kind of holder (D152 gives them), made by a program from the
   ledger.
9. *Where it lives and how long.* In files, one folder per run, under the kit's own data folder (D151) and never
   inside the person's codebase: the ledger, the text store, the spool. Nothing a later start needs is kept in a
   window, in a session's state or in a mod's store. A run's folder is kept until the job is handed back or given
   up and the standing store has taken its counts (D138, point 6). Inside a run, texts whose every consumer has
   finished and been accepted (copies, variants that did not pass) are removed once per generation, in one sweep.
10. *The account.* The hand-back to the person, the report (D153) and the ledger of proof (D154) are printed from the
    record by a program.
Parameters that a measurement sets: the count at which a field acts; how long a run's folder is kept after the
hand-back. Optional spending: none; the record costs no tokens.

**Why.** Mechanism 1, sufficiency by the order of writing. "if the repository is populated first by the user with
all the information needed to run the simulation, the process of creating the input files and running the
calculation can be automated and easily repeated. The resulting repositories are therefore necessarily consistent"
(the workflow engine's first paper, lines 140 to 144) [opened]. In its later form: "calculations are defined as
processes that create new data"; "workflows are not allowed to generate new data, but can only return existing data";
"a data node can be created by at most one calculation"; content is "immutable once the node is stored, since ...
allowing them to be changed would invalidate the provenance of descendants"; the graph of data and calculations has
no ring "because of the causality principle" (its second paper, lines 158 to 167, 394 to 396, 407 to 410, 418 to 423)
[opened]. Law: if the run is a function of the stored record, the record holds all the run was given. Condition: all
inputs are stored, and the code that ran. The first is a choice, met by D126's property 1 as far as the platform adds
nothing to a bare completion (stated so on the page the frame opened; not tried). The second is the platform's: the
code is a hosted model known by name, which is the field's own weaker case [account: S5b-10], so "can be made again
from the same inputs" carries and "the same output" does not. Size in its field: none measured. In the kit [mine]: a
place makes about ten lines an attempt; 100 places at f = 0.3 with their looks come to a few thousand lines and a
few megabytes of texts a generation. The field's cost of such a store showed at millions of entries [account:
S5b-12]; this limit does not bind for a job.

Mechanism 2, the order of writes and a start that reads first. In the engine's code: "The bytes go in first, so the
attribute never refers to a file that was not written"; outputs and state are set before the change is announced,
because "parent processes may start running again before the state change is completed"; a task for a process
already ended is not run ("not continuing process ... which is already terminated") and a task for a record that is
gone is acknowledged, since rejecting it "would cause the task to be resent and start to ping-pong" (the archive of
the engine's code: `engine/persistence.py` lines 73 to 88, `engine/processes/process.py` lines 578 to 584,
`engine/processes/launcher.py` lines 62 to 75) [opened]. Law: a crash between any two acts leaves at worst a text
nothing names; delivery more than once, with a start that reads the end state first, gives one effect. Condition: one
dispatcher; two live holders are not seen [account: S3b-20]. A choice: D146's single claim holds it.

Mechanism 3, two errors of fineness. "while a fine partitioning will minimize approximation error, the limited
quantity of trajectory data means that fine partitionings will increase statistical error"; estimated slow times
"are always underestimated" with too coarse a basis; "lumping of states will degrade the approximation quality ...
and potentially lead to vastly underestimated timescales" (the review of that method, lines 104, 107, 117) [opened];
merging afterwards "can be dangerous, and we discourage its use" (the second text, line 173) [search]. Condition:
given the state, what follows does not depend on the path. A worker of one request has no path; for a session the
condition is D152's to keep. In the kit [mine]: a share counted on k fillings has a standard error of the root of
q(1 - q)/k: 20 points at k = 5 and q = 0.7, 10 points at k = 20, under 5 at k = 100. A field cut so fine that its
cells hold a handful of cases separates nothing; hence the count in point 7, and the rule that the slow things are
written as entries and not recovered by merging.

Mechanism 4, the record a successor is given. "Miscommunications and misunderstandings are most likely to occur when
the parties communicating have a different understanding of the current state"; the remedy is to "Carefully specify
what key information needs to be communicated", "based on a pre-determined analysis of the information needs of
incoming staff" (the guidance on hand-over, lines 30 to 32, 35, 64 to 67) [opened]; sites that "relied on event-type
logs or unstructured logs" did not specify it, and the standard lists the entries by position, among them "control
systems bypassed", "isolations in force", "trips defeated", and what must "be carried forward across successive
shifts" (the standard for fuel storage sites, lines 2010 to 2036) [opened]. Condition: the field's exchange is
two-way; a worker that has ended cannot be asked, so a program's cross-check against the work stands in (D152). In
the kit: a ledger of events in order is the field's "event-type log"; points 5 and 8 add the state a successor reads.

Mechanism 5, where a value lives. "Where a mod keeps a value decides how long the value lasts": a module variable
until a reload; session state until "The session ends, or the user runs `/clear`, `/resume`, or `/branch`"; the mod's
store until it is deleted or left unused, per machine (the mods page on state, lines 1251 to 1259) [opened]. Law
[mine]: a value outlasts exactly the events its store outlasts; a file in the run's folder is ended by none of these.
Mechanism 6, what fails without a sign. "r.text exists only when the model answered, so check r.isAnswered first"
(the mods page on requests, line 115) [opened]; a start too short for the cache is not cached "and it returns no
error" (the same page's section on cache hits, lines 171 to 175 of the earlier copy) [opened]. So point 4 keeps the
fields that say whether each thing held, and counts both sides of the reader [account: S3b-9].

What speaks against the choice. A vendor's essay asks for the reverse, every worker seeing every other's whole
trace [account: S5b-37]; in the kit's terms that is k squared reads, and its case is parts written at once with
nothing fixed first, which D129 fixes. What no record can hold is a rule nobody wrote down: one field found 5,000
wrong items in 180 billion from an unwritten rule of order, silent in every run [account: S5a-15]. Only a second
making by another route, or a look, finds such a fault. A statement by a model about its own unfinished work
("accepted debt", S3a-17) has no place here; what a job did not do is named by a place's state. What repeats v3, and
the law that puts it there: facts kept by programs and slow things in the template (mechanisms 1 and 3); the test
against one long session (mechanism 3's condition). New against v3: sufficiency by construction, the order of
writes, one maker, the count on both sides of the reader, the count of fillings, the hand-over record, the declared
life. Missing: short workers through the record against one long worker at several lengths (measurement 45); items
missing from a hand-back (48).

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/aiida-2015/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/aiida-2020/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/repos/aiida-core/aiida-core.zip` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/msm-chodera-noe-2014/squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/msm-schwantes-2014/squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/ai-kosmos/squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/parallact/2611.00314.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/hse-common3-handover/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/pslg-fuel-storage-lopa/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_interface.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/api.md` ;
record: `docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md` ;
the blocks S5b-10, S5b-11, S5b-12, S2-36, S3b-18, S3b-22, S3b-32, S3b-9, S5a-40, S5a-15, S5b-37, S2-37, S8b-28,
S7-18 and S7-26 as accounts: if S5b-10 is wrong about the field's weaker case, nothing changes, since the kit never
claims the same output twice; if S3b-32 is wrong that the field carries results only, point 6 stands on the measured
harm of a path and on D141; if S5a-40's count is wrong, alternative (e) is ruled out by the 57.9 % alone; S3b-38,
S3b-44 and S3b-55 come from partial accounts and nothing rests on them alone; assumption: what a place needs can be
given as text by a program, so that nothing a worker used lies outside what the attempt line names; assumption:
conventions can be written as entries well enough to be followed.

**Refuted if.** On the same places with the same looks one long session makes clearly fewer faults per place than
workers of one request, the faults fall as the worker gets longer, and a fuller template and base level do not close
the gap; or a job whose controller is stopped at arbitrary moments and started again ends with another set of
accepted places, or sends a request for a place already accepted; or requests are found to hold text that no attempt
line names (the platform adds to a bare completion); or the per-kind fields do not reach their count on most jobs, so
that no stored figure ever acts.

### D150. Reuse and invalidation: a key made of everything the request was given; passed results only, the variant in the key; redoing along the graph of makers, cut where the outward text is equal

**Depends on.** D149 (the attempt line is the key's content; the graph of makers); D127 (reach and summaries per
content version); D128, item 3 (a pair's answer is remembered under the content versions of its two places); D129
and D130 (entries, generations, what runs again); D131 (versions tested at acceptance; a stale answer never merged);
D138 with L22 (a stored rule is not a stored result); D142 (variants, spares, bins by the hash of the outward text).
It settles place 48. It replaces the sentence on reuse in v3's D121.

**Alternatives.** (a) No reuse; everything is made again (a session as it is; kit v2 in effect). (b) v3's sentence:
across jobs, by content key, "the reuse is of an attempt, which still meets the looks". (c) A deep key: the request's
words and the base alone, one lookup for a whole place or job, no walk. Strong: the cheapest test. (d) A key on what
was actually read, with the version of the instruction, and several stored values a key (the build systems' traces:
S1-35). (e) Redoing only the reverse closure of what changed, stopped where a remade thing comes out the same, with
revisions and classes of durability (S1-34, S1-38, S5a-34). (f) Likeness in place of equality: a result reused for a
place that is nearly the same (S8b-13, S8b-16). Strong: many more hits where places repeat with small differences.
(g) No second run on the same inputs after a failure (S5b-13's premise; S5b-27). (h) (d) and (e) fitted to a maker
that is not a function: results of programs reused freely; results of requests reused only if they passed, with the
variant's number in the key; the cut-off on the outward text.

**Ruled out.** (c): "Tasks must be deterministic: If the tasks are not deterministic then it is possible to violate
correctness", and "No early cutoff ... since the results of intermediate computations are not considered" (the
paper on build systems, lines 1359 to 1363) [opened]. A model's write is not deterministic: a place copied under a
deep key can disagree with a neighbour written afresh. (g), for requests: its ground is that equal inputs give the
known output [account: S5b-13], which fails for a model; a failed answer under a key says nothing about the next
try, on which D141 counts. It is kept for programs, whose outcome on an equal text is equal. (f), for results: it is
not ruled out by evidence. A wrong reuse lands a fault that looks like a pass, and the share of near-equal places is
not known (measurements 15 and 55). It is kept as the other branch in the form D138 already has: a stored rule, which
is applied anew and passes the looks (L22). (a) gives up what costs nothing to keep. (b) is right in kind; it lacks
the key's contents, what may serve, and the walk.

**Choice.** (h). Fixed:
1. *Two kinds of stored result.* What a program made (a pair's answer of independence, a summary, a read set, a
   form check, a build's or a test's outcome on a given text) is a function of its inputs: it is stored under the
   content keys of those inputs and the program's version, and reused whenever the key is equal, inside a job and
   across jobs. What a request made (a naming answer, a template, an attempt, a look's verdict) is not: rules 2 to 5.
2. *The request key* is the hash of the attempt line's defining fields: the kind of request; the version of its
   form; the content keys of every level and of every part of the tail, in order; model; effort; the output cap; the
   variant's number. Left out: the attempt number, the kind of start, the slot, the time limit, the times, the job.
   So a second start has its first's key and one answer serves both; a second variant never meets the first's.
3. *What may serve.* A stored answer serves an equal key only if it was answered and its line is closed; it passed
   every look of the row in force now (a row with a new look runs only that look on it); the stored hashes of its
   texts still equal the hashes computed now; and it did not end on a failure of carrier or resource. A stored
   failed answer never stands in for a try and never blocks one; it is kept for the counts and as D141's verdict.
4. *Several answers under one key* are chosen among by D142's rule and by nothing new.
5. *Where it acts.* A controller started again, or a job that waited at a line, sends nothing for a place already
   accepted (D149, point 5). In the next generation a place whose request key is unchanged keeps its accepted answer
   with no request. A job run again from its start, after a stop or a fault of the kit, continues where it failed.
   Across jobs only an equal key serves; how often keys repeat is not known, and no size of the design rests on it.
6. *The walk.* When a text changes (the head amends an entry; a spare or a remake replaces an accepted answer; the
   base moves; the map is updated at a generation's end), what is done again is the reverse closure of that text's
   key over "was given", on the graph of makers, cut at every place whose outward text has the same hash before and
   after. Marking too much is allowed and marking too little is not: every text a request was given counts as read,
   used or not, and a read marked "maybe" counts as a read.
7. *Classes of durability.* Three: the base outside the job's reach (it cannot change inside a job unless the person
   edits it: one comparison of its last-changed revision per generation clears every request given only such text);
   the base inside the reach (it changes at a generation's border); the job's own texts (entries, accepted answers).
8. *Versions are in every key.* The versions of the forms, the row, the map's builder and the summariser are fields
   of the key, so a new release of any of them makes every result made under the old one miss, at once.
9. *Reuse against variety.* The variant's number in the key keeps D142's unlike attempts unlike. A spare is the
   reuse of a passing loser; it is picked by the hash of its outward text (L9), which is the cut-off used forward: a
   spare with an equal hash makes nothing downstream stale.
Parameters that a measurement sets: whether results are kept across jobs at all (measurement 15). Optional spending:
none; reuse only saves.

**Why.** Mechanism 1, minimal redoing with a cut-off. "A build system is minimal if it executes tasks at most once
per build, and only if they transitively depend on inputs that changed since the previous build" (the paper, lines
164 to 165) [opened]. What is rebuilt is "the reverse transitive closure of the set of changed input files"; and
"change pruning: if a node is invalidated, but upon rebuild, it is discovered that its new value is the same as its
old value, the nodes that were invalidated due to a change in this node are 'resurrected'", as when a changed
comment gives the same object file (the build tool's page, lines 91 to 93, 116 to 122) [opened]; the same in a
second system: "even though the inputs changed, the output didn't" (its page on the algorithm, the section on
backdating) [opened]. Condition: an equality test on what was remade. A worker's product is not a function of its
inputs, so the kit compares the outward text, which a program makes from the place's text alone: body edit, same
outward text, nothing downstream changes [account: S1-29, read whole]. Whose condition: the language's, where a
file's face follows from syntax; it is broken where the face depends on inference through other files (the same
block). Size in its field: one, on an account: an hour's build in three minutes for a commit that changed no binary
[account: S1-34]. In the kit [mine, an illustration with assumed inputs]: a second generation after the head amends
3 of 30 entries, each bearing on 4 of 100 places, redoes about 12 places; since D131's face test accepts a place only
if its outward text equals its entries, their readers are not redone. That is about a tenth of a first pass, not a
whole one. The shares it needs are measurements 10 and 51.

Mechanism 2, what a key must hold. A trace that stores values returns "a list of possible values ... there may be
more than one, because some build tools are non-deterministic"; it verifies a key "by looking at their immediate
dependencies"; a deep one looks only "at the terminal input keys" and has the two faults named above (the paper,
lines 1313 to 1315, 1341 to 1344, 1359 to 1363) [opened]. Law [account: S1-35]: a finished task may be skipped or
copied if and only if the version of its instruction and the hashes of every text it actually read are equal now.
Condition: the list of what was read is kept with the product. Here the field needs tracing and the kit does not: a
worker of one request reads exactly what the attempt line names (D126, property 1), so its read set is closed by
construction [mine]. A session with tools has no closed read set; its answers are not reused by key.

Mechanism 3, which finished work may serve. In the engine's code a stored result is valid only if `is_finished` and
`is_sealed`; "Matching input hashes do not guarantee the same returned node identities"; and stored hashes are
computed again before they are trusted (the archive, `orm/nodes/process/process.py` lines 60 to 88) [opened]. Its
paper: the hash holds "the immutable node attributes and the file repository contents. In addition, for a
calculation node the hashes of all its inputs", and a failed workflow "can be fixed and simply rerun from scratch:
thanks to the caching mechanism, it will effectively continue from where it previously failed" (lines 995 to 1001,
1024 to 1030) [opened]. A second system states the premise the kit lacks: equal documents give equal results
"provided that the jobs are themselves deterministic" (lines 460 to 463) [opened]. So a hit is a result that passed,
not the result a new run would give; hence rule 3.

Mechanism 4, revisions and durability. "The Salsa database always tracks a single revision. Each time you set an
input, the revision is incremented ... For each input, we also track the revision in which it was last changed";
where a function "only consume[s] values of high durability and, if no high durability input has changed, it can
skip traversing their dependencies" (its two pages) [opened]. Condition: changes are applied by one program at known
moments; D131 has that. In the kit a generation is the revision. Size of a hit [mine]: one request saved, r times
its levels plus its tail and output on its model; the share of hits is not known (measurement 15).

What speaks against the choice. A key from content finds exact repeats only [index: S7-30]; a program's hash is the
far end of separation, and a nearly equal cue finds nothing [index: S8b-13, S8b-16]. So the same edit at fifty call
sites gets no reuse here; it is D132's pattern lane and D138's stored rule. An update that stops where the change
dies needs values whose sameness can be told; a model-written summary has none but equal text [account: S5a-34, from
a partial account]; the kit's summaries are made by programs (D134), so equality is a hash. A wrong product in a
reuse store is copied into every later job [account: S1-36, read whole]: that is why only passed results serve and
why the hashes are computed again. What repeats v3, and the law that puts it there: keys from content, and reuse of
an attempt that still meets the looks (mechanisms 2 and 3). New: the key's contents, the two kinds of result, the
walk with its cut-off, the classes of durability, the variant in the key.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/bsac/paper.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t3-skyframe/skyframe-content.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t3-salsa/algorithm.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t3-salsa/durability.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/aiida-2020/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/repos/aiida-core/aiida-core.zip` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/fireworks-2015/text.txt` ;
the blocks S1-32, S1-34, S1-35, S1-38, S3b-28, S5a-23, S5b-13, S1-29, S1-36 and S2-28 as accounts, and S7-30,
S8b-13, S8b-16, S5b-27, S1-4 and S8b-7 from their index rows: if S1-29 is wrong that a body edit leaves the outward
text unchanged, the cut-off cuts nothing and rule 6 redoes the whole reverse closure, which is safe and dearer; if
S1-35's law is wrong in the direction of too small a key, rule 3's second look at the hashes is the only guard;
S5a-34 comes from a partial account and rule 6 does not need it; assumption: a place's outward text is a function of
its text that a program can compute in the languages the kit serves.

**Refuted if.** Places kept in a later generation on an unchanged key are named at fault by the whole check more
often than places written afresh; or the walk with its cut-off marks most of a job after an ordinary amendment, so
that every generation costs a whole pass; or an answer reused across jobs lands a fault traced to text that was not
in its key; or hits inside a job are near none and restarts are rare (the part is then idle, not wrong).

### D151. The fixed forms: a description that names no worker, a run made once from released forms; one place record between the parts; the kit installed as one unit pinned by its content

**Depends on.** D126 (kind (g) ruled out for jobs, kept for the kit's own stages and forms); D127 to D148 (what each
stage takes and gives; L21); D133, point 2 (the answer's exact syntax is left to this decision); D146 (the order,
the answer in the spool, the reading; the status file); D148, rule 7 (the kit's gates live in the kit's own unit).
It settles the fourth form of place 11 as far as the kit's own stages go. New: v3 has no decision on it.

**Alternatives.** (a) No fixed form: a model writes the plan and the workers' instructions as prose for each job (a
lead with helpers). (b) Forms left to each part, the set-up kept in the repository's own settings folder (kit v2 and
v3 in effect). (c) A released description per kind of job, run by an engine (S6b-41 at full strength). Strong: the
plan is tested once and run many times. (d) The description kept apart from its running, with every item a
requirement or a hint, and settings taken from the nearest level (S2-40). (e) One written form as a narrow waist
between the parts, each kind of worker and check behind an adapter (S5a-12, S5b-17); a place as an environment
behind a reset-and-step contract (S3b-49). (f) (d) and (e), with (c)'s release and once-only run applied to what is
the same in every job: the kit's own forms; and the platform's unit of installation, pinned by content (S4a-41,
S4a-42).

**Ruled out.** (a): a plan in prose cannot be tested by a program before the width, and D128, item 7, and D129, item
3, need exactly that [part]. (c), for jobs: a job's places and borders differ per job (the frame's ground); how alike
jobs of a kind are is not known, so it is not ruled out by evidence. It is kept where it holds already: D132's
pattern lane is a released recipe applied by a program, and the kit's forms are released. (e)'s environment with a
step loop: a worker of one request takes no step; of that block only "done" kept apart from "cut short" is used, and
D141 has it. (b): P4 had to assume the worker's form to write its port (its hand-back, point 6); a fixed form makes
that one adapter.

**Choice.** (f). Fixed:
1. *Three documents for a job.* The description says what: the request's words, the base's key, the places with
   kind, write set, read set and marks, the entries, the order edges, the checks of each place by name, the target,
   what done means. It names no model, effort, width, number of attempts or form of worker. The mapping says how,
   this time: D137's table, D142's M, D143's k, D144's switches and lists, D145's budget and lines, D132's lane.
   Programs write it at run time from the standing store. The run is the ledger (D149). The description is closed
   for a generation; the mapping changes only at points of control (D144); every line of the run names the versions of
   both.
2. *Requirements and hints.* Every item of the description is a requirement (met, or the job is refused before the
   width with the item named) or a hint (may be ignored; never needed for success). Every setting of the mapping is
   taken from the nearest level that gives one: place, kind, area, job, the kit's default. A value the person gives
   for a run stands above the stored ones.
3. *Released forms.* For each kind of request (a worker per kind of place, a look per kind of cause, each naming
   stage, the head, the warm request) one form: the tail's fixed text, the answer's syntax, its parser, its rule for
   the output cap. For each kind of place its row. A form has a version, the hash of its content. It is released
   when it has passed the standing set of small jobs with known results (D154) and the proofs of its checks. A run
   uses released forms only. A change of job changes the description alone; a change of a form is a new release and,
   by D150's rule 8, a new key.
4. *A run is made once.* A run is the description, the mapping's versions, the forms' versions, the unit's hash and
   the base's key. It gets a random id when it is made, beside its content keys, and is executed once. The same job
   done again is a new run that reuses by key.
5. *A request for a state is not the state.* Between the controller and the port, the check slots and the lander
   only three written things pass (D146): the order, the answer or outcome, the reading. An order asks for a change;
   only the outcome's line in the ledger is the change. "Sending", "checking" and "landing" are states that wait for
   a report, and a silent one is D147's.
6. *The place record is the waist.* Every part reads and writes a place only through one record, which holds its key, kind, state
   (D149's list), reach, entries, the tags of its attempts, each look's outcome with the check's name and the hash
   of its message, its grade where its checks grade, its cost by kind of token and model, its marks. Kinds of worker
   (a bare completion; a workflow agent of one lean definition, D133's other branch; a session in a lane; a stored
   rule; a pattern program) and kinds of check (the checks of form, a build, the reaching tests, a look by a model,
   the whole check) stand behind adapters to that record. Adapters number the kinds of worker plus the kinds of
   check, never their product. An adapter is written by hand.
7. *No shared state between parts.* Parts exchange records and texts by key through the ledger and the stores, and
   nothing else; no part keeps a derived value outside them. Each part is tested alone against the record's schema.
   The schema has its own version, apart from the way it is written to disk.
8. *The answer's syntax* (for D133). Plain text in marked blocks, one kind an answer: change blocks, each with the
   key of a location from the list the request gave and either the location's new text whole (for own text under a
   set length) or an old stretch and its replacement, exact; need-for-text items (the name if known, the kind, where
   it is thought to lie, what for); a need for the template (the entry's key or "missing", and what is wrong); "no
   change needed" for a candidate (P1); "this is larger" with a start set, in lane 1 only (P1). What does not parse
   is counted as dropped and fails the check of form.
9. *The unit of installation* is one plugin folder of the platform: the port (a mod's module), the one hooks file
   with the gates of D148 for sessions in lanes, the agent definitions for the lanes and for D133's other branch,
   the controller and its programs as executables, the released forms as files. Not in it: text that is always
   loaded (the base's level is the kit's own text in the request); state (the runs' folders and the standing store
   go to the unit's data folder, which survives an update); anything in the person's settings files. The unit is
   pinned by its content, states the host versions it was made for, and a program checks that range before a job
   (D148, rule 5).
Parameters that a measurement sets: the length under which own text is returned whole (measurement 37 gives the
share of answers that pass the check of form under each syntax). Optional spending: none.

**Why.** Mechanism 1, the recipe apart from the equipment. "A principal element of Batch Control is to separate the
process control from the equipment control"; equipment loops "know how to control their own hardware, however these
control loops are not linked together into a process"; "the recipe can define any process configuration, within the
maximum design limits of the equipment"; a change of process "requires no change to the equipment design. Only the
recipe needs to be validated"; "Once the Master Recipe has been tested, it can be released ... A Control Recipe is
generated from a released Master Recipe. Each Control recipe can be executed only once, so that each production
batch is traceable to this unique instance"; "The states ending in 'ING' are transient states in the batch engine,
which request a state change"; parameters at three scopes (a vendor's account of the batch standard, lines 63 to 81,
89 to 95, 107 to 109, 186 to 193, 432 to 433) [opened]. Condition: equipment that holds for any recipe inside its
limits. In the kit that is a form that holds for any place of its kind: an assumption until the pass share by kind
is measured (40); the problem's and a choice. Size in its field: none; it is a standard. In the kit [mine]: what has
to be tested again after a change is the form changed and nothing else; a new job tests nothing of the kit.

Mechanism 2, requirements against hints. "A task execution never fails due to the inability of the execution engine
to recognize or satisfy a hint"; "A hint must never be required for successful task execution" (a workflow
language's specification, lines 6317 and 6565) [search]; a second standard speaks of "well-defined hints or
mandatory requirements" (its paper, line 279) [search]. The field's sizes are on an account: the same descriptions
kept over twenty years of machines, 23,405 workflows moved to other sites without change [account: S2-40]. Condition:
a description complete enough to run anywhere; for code it is the cut with its entries and checks, which D128 and
D129 make. In the kit [mine] the gain is not across machines. One description can be run at widths 1, 2, 4 and 8
(measurement 58), under both branches of D133 (45) and by two versions of the kit, without being cut again; without
it each such comparison differs in its cut as well as in what it means to compare, and D153's paired design falls.

Mechanism 3, one waist. "we developed a 'narrow waisted' layering model for building scientific analysis systems"
(a genome stack's report, lines 170 to 171) [search]. A laboratory system keeps its planner "agnostic about actual
scientific procedures" so that it "can thus be applied to different procedures simultaneously", and says of the
adapter: "this programming exercise is the only manual step to the deployment, and cannot be automated" (its paper,
lines 199 to 206) [opened]. Law [account: S5b-17]: with one interface a new part needs one adapter. The price is in
the same block: what the interface hides, the planner cannot use; one number back loses the reason for a failure.
So the place record carries the check's name and the hash of its message, and the cost, not one bit. The condition
for putting together parts that were tested alone is no shared state between them [account: S5a-12, an old account
whose places were not opened]; point 7 makes it hold.

Mechanism 4, the unit. "A plugin is a directory of skills, agents, hooks, and MCP servers, plus a `plugin.json` file
... Claude Code loads the directory as one unit"; the install folder "changes when the plugin updates. Don't write
state there", and the data folder is "a directory that survives updates"; "Without a version constraint, your plugin
accepts any new release of a dependency. If that release renames an MCP tool your plugin calls, your plugin breaks
for everyone who updates"; `engines` gives "The Claude Code versions that the plugin works on" (the plugin pages:
creating, line 9; components, lines 610 to 612; dependencies, line 25; the manifest, line 143) [opened]. Law
[account: S4a-42]: a unit is the same on two machines only when it is pinned by content. The platform's conditions:
which host version runs here (measurement 4); whether a mod's module loads from a plugin in the kind of host D146
needs. Neither was tried.

What speaks against the choice. A fixed form outlives its reasons. The field that named the waist reports layers
merged in practice, and an interface set too low that leaks or set too high that hides what a user needs [account:
S5a-12]. The edit syntax of point 8 is this session's own, with no source behind it: it is a parameter with its
measurement, and the form with the fewest failed answers stands. What repeats v2 (an installed kit) has the law of
mechanism 4; nothing here repeats v3, which has no such decision.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/copadata-batch-control/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/A-labsched/wdl-spec/SPEC.master.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/A-labsched/cwl/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/adam-avocado-2015/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/lab-chemos/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_create.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_components.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_dependencies.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_manifest-reference.md` ;
the blocks S2-40, S5a-12, S5b-17, S4a-41 and S4a-42 as accounts, S3b-49 from a partial account, and S3b-5, S5a-11 and
S3b-26 from their index rows: if S5a-12 is wrong about what makes parts compose, point 7 stands as a choice with no
field behind it; if S2-40's sizes are wrong nothing changes, since none is carried; if S4a-41 is wrong about what a
plugin can hold, the unit is two things (a plugin and a program beside it) and point 9's pin covers both; assumption:
the kinds of place are few and stable enough for one form a kind.

**Refuted if.** One description cannot be run at two widths, or under the two forms of worker, without being cut
again; or the pass share of one form varies across the places of its kind as much as across kinds; or a form's
result on the standing set does not foretell its pass share on real places; or the unit cannot carry the port on
this platform.

### D152. The life of a holder: classed by how fast its worth falls and whether it comes back; a session ends at a line set ahead and is followed from the record; an idle one is not revived; no compaction

**Depends on.** D126, property 4 (an island is one request where it fits, else one session); D132 with L23 (the
lanes and who holds each); D133, point 4 (such a session is a subagent with tools or a run the controller starts,
never the host); D143, point 2 (for
a session the law of a pass gives long runs, handed here); D146 (the host session takes no turn; the controller can
be stopped and started); D147 (a session in a lane has no reserve); D148, rule 3 (a lane's session works in a copy);
D149 (the record, and its point 8). It settles place 28. New: v3 had no session to hand over.

**Alternatives.** (a) The session runs on through the platform's compactions, with or without text a program feeds
into the summary (as shipped; S4a-13, S4b-14). Strong: nothing stops. Weak: a hand-over through a model's summary.
(b) A note written by the session at a threshold (kit v2). (c) No rule: every worker is a request and the lanes are
"a session as it is" (kit v3). (d) Renewal on a fixed count of requests. (e) The field of worn working parts at its
strength (S6b-42, S6b-43, S6b-44): each part classed by how fast it declines and whether the decline can be undone;
renewal as routine where it is fast and reversible; a level of worth, set ahead, at which a slow part is replaced;
grades of renewal weighed by what each costs, gives back and how often it can be repeated; a decline fitted with a
floor. (f) An idle session revived, or a fresh one started (S4b-19). (g) (e) with (f) settled by the platform's own
cost law, the field's law of hand-over (S6b-38), checkpoints inside the unit (S5a-22, S5b-16) and the change of
worker made by a program and not between workers (S6a-40).

**Ruled out.** (b): the note is a model's account of itself (D149). (c): P1 gives the share of places in islands as
unknown between none and all [part]; with that share large the lanes are most of a job and need a rule. (d): a count
of requests sees neither the size of the window nor an idle gap. (a), as the default: a compaction "replaces your
message history with a summary. This invalidates the conversation layer: the next request has a new, shorter history
that doesn't share a prefix with the old one" (the page on the cache, line 179) [opened], and what such a summary
loses is the early, standing instructions [account: S4b-14]; it is the alternative D149 ruled out, with the cache
thrown away as well. It is not ruled out by a measurement: faults per place before and after a compaction, against a
successor from the record, are measurement 45, and (a) stays the other branch for lane 5, where the window is the
person's own conversation.

**Choice.** (g). Fixed:
1. *The classes.* A worker, a look, a naming request and the head are requests: their life is one request, renewed
   every time, and there is nothing to decide. A cached level declines fast and wholly and comes back by a write:
   D136. A session's window grows with every step; it comes back wholly by a fresh start from the record and partly
   by a compaction. An entry of the standing store and a stored rule decline slowly, as the code changes, and come
   back only by being derived again: D138. A released form declines when a model changes: D151, with the standing
   set run on a clock (D154).
2. *Where a session is used* is D132's: an island too large for one request, a search with no clue, work with the
   person, a job that left the width. It runs in a copy (D148) on the model D137 gives it.
3. *No hand-over inside a unit where that can be had.* A session is given one island. An island whose planned text
   (its places and their views) is more than half the end line is not started as one session: it goes back to D128
   as a sign that the cut is wrong, or runs as a chain of sessions with its hand-overs planned at place borders.
4. *Checkpoints by a program.* When the session says a place of its island is done, the kit's program takes that
   place's change from the copy, runs the checks of form and D131's tests, and writes the place's line. The session
   is told the verdict and nothing else. So an end of any kind loses at most the place in hand.
5. *The end line,* set before the session starts, is the least of: the platform's auto-compact window less a margin
   of two of the session's largest steps, so that a compaction never starts; the worth line, which is the fill at
   which the pass share of the session's places has fallen to a set share of its first places' (not applied until
   measurement 45 gives it); and the size line of point 3. The kit's hook also refuses a compaction in its sessions.
6. *Ending.* A session is ended, never compacted, at its end line; when it has been idle past its cache's life and
   its window is larger than a successor's start; and when its process is lost. The controller starts the successor.
   Sessions never hand over to each other.
7. *The hand-over record,* made by a program from the ledger and the copy, and nothing written by the session that
   ends: the job's words and the island's entries, as the first session had them; every place of the island with its
   state and the key of its accepted change; the copy set back to its last checkpoint, with the unfinished work in
   hand thrown away; the verdicts so far for the open places, cut; the needs raised and their state; the guards in
   force and every denial listed (D148); what stands for the whole island (entries, conventions), read from the
   record again and not from the predecessor.
8. *The cross-check,* by a program before the successor's first request: the copy's tree has the hash of the last
   checkpoint; the base's key is the one recorded; the tests stand as the ledger says; the lane's rules are in
   force. A difference stops the lane (D148's hold) and is reported.
9. *A searching session* is short by D132's rule and returns a start set. If it reaches its end line without one, a
   single successor is given the files and ranges it had named so far; after that the job goes to lane 5.
10. *A session with the person* is the person's. The kit writes nothing into it. Its status file says when the
    idle rule of point 6 would make a fresh start cheaper. Keeping it warm while the person is away is optional
    spending, bounded below.
11. *The host and the controller* hold nothing (D146). A lost controller is started and reads the ledger. A lost
    host is started and finds its orders in their folder; what is lost is the requests in flight (D147). The port
    writes a line each minute, and a missing line, not a missing process, tells the controller that the host is gone.
12. *The platform's own hand-overs are not used for a kit session:* a resume, a move to the background, a
    compaction. A fork is used only as D133 has it, for several answers on what a live session has read.
Parameters that a measurement sets: the worth line and its share (45); the margin; the half of point 3. Optional
spending: reads that keep a lane-5 session warm, at most T_L (w / r)(1 - S/W) of waiting.

**Why.** Mechanism 1, the decision by rate and reversibility. "it is inevitable that all catalysts will decay"; a
table classes each cause of decline as fast or slow and as reversible or not (fouling: fast, yes; poisoning: slow,
usually; sintering: slow, sometimes; chemical degradation: varies, no); "The ability to reactivate a catalyst depends
upon the reversibility of the deactivation process"; "The decision to regenerate/recycle or discard the entire
catalyst depends largely on the rate of deactivation. If deactivation is very rapid ... repeated or continuous
regeneration becomes an economic necessity" (the review, lines 32, 1709 to 1722, 2384, 2391 to 2393) [opened]. The
level is set ahead: a part is replaced at "the minimum design activity level (typically 65-75% of fresh activity)",
while one plant ran until "50-60% of the initial activity has been lost"; grades: rejuvenation, where "activity is
partly recovered, but none is added", against regeneration, "complete restoration", at "approximately 60%" of the
price of new (lines 2805 to 2807, 2851 to 2853, 2893 to 2897, 2995 to 2996) [opened]. A decline is fitted with a
floor: the simple power law "is, in general, not valid ... because it assumes that surface area or dispersion
ultimately reaches zero", and the general one adds the limit, with an order "either 1 or 2" (lines 906 to 921)
[opened]. Condition: the rate of decline is known for the part. For a session it is known in cost (R1) and not in
worth; that is the missing number (measurement 45). The field's three factors of activity have no counterpart and
are not carried. In the kit [mine]: every request fresh on a kept prefix is the field's fastest case, renewal as
routine; a fresh start from the record is its regeneration, whole and dearer; a compaction is its rejuvenation,
partial, with a harm of its own, since what it drops is not seen again.

Mechanism 2, what renewal costs on this platform. A session "sends your full conversation with every request", and
"your first message after a break longer than the cache lifetime misses the cache and reprocesses your full context"
(the page on costs, lines 388 to 390) [opened]; "The idle thread re-reads its whole conversation when a follow-up
reaches it, so a fresh thread can use less" (the page on projects, line 519) [opened]; a summary's request "reads
your prefix from the cache" while warm and "reprocesses that history as uncached input" when cold (the page on the
cache, lines 184 to 186) [opened]. A hook can refuse: "If compaction was triggered proactively before the context
limit, Claude Code skips it and the conversation continues uncompacted", and if it was triggered to recover from a
limit error "the current request fails" (the hooks page, lines 3496 to 3497) [opened]; a subagent's window for it can
be set to "a token count of `100000` or more" (the subagents page, line 1227) [opened]. Derivations [mine], with W
the window, S a successor's start (the fixed load, the hand-over record, the texts it must read again), a the tokens
a step adds and m the steps left. Going on costs r m W + r a m(m - 1)/2 in re-reads; a successor costs w S and then
r m S + r a m(m - 1)/2. A successor pays on the charge only if m > w S / (r (W - S)). With S = 105 K, W = 300 K and
w = 1.25 that is 7 steps at r = 0.1 and 67 steps at r = 0.01. So at this plan's one fit the charge gives almost no
reason to end a working session early, which agrees with D143's long runs; the end line is set by the hard limit and
by worth. An idle session is another matter: reviving it costs about W fresh, a successor w S, so the successor is
cheaper whenever S is under W. Bridging k lives of idleness costs k r W and saves w (W - S): it pays while
k < (w / r)(1 - S/W), which is 8 lives at r = 0.1 and 81 at r = 0.01 with the sizes above. These are illustrations
with assumed sizes; the weights are measurement 31.

Mechanism 3, the hand-over. The highest risks are named: "During plant maintenance, particularly when this work
continues over a shift change", "When safety systems have been over-ridden", "Following a lengthy absence from
work"; and the structural remedy: "plan maintenance work to be completed within one shift, thereby eliminating the
risk" (the guidance on hand-over, lines 50 to 53, 60 to 61) [opened]. Those are points 3, 7 and 8: no hand-over
inside a unit, the guards in force listed, a cross-check after an absence. With the path shown, a successor
overwrote twice as often (D149's place) [search]; so the copy is set back to a checkpoint and the unfinished work is
not passed on. A checkpoint inside a unit bounds the loss to the stretch between two of them [account: S5a-22; one
sentence of its text seen: "checkpointing reduces the amount of work that is lost", line 133] [search]; here it is a
program's work and costs no tokens, so it is always taken. The change of worker is made by the part that sets the
hold for the next one, not by two workers agreeing [account: S6a-40].

What speaks against the choice. Starts hold most of a plant's incidents [account: S6b-37], and every successor is a
start; point 8 and D148's list of preconditions are the answer, and the derivation above does not add starts for the
charge's sake. The field's one-at-a-time renewal of layers has no counterpart for levels of a prefix, where a
changed level ends every level after it [account: S6b-44]. Nobody has measured that a summary is worse for a session
than the record; the choice rests on D149's ground and on one study of hand-overs between agents. What repeats v2 is
a hand-over at a threshold; the law that puts it there is the level set ahead (mechanism 1), and the note is now a
program's.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/catalyst-deactivation-review/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/prompt-caching.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/costs.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/hooks.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/claude-projects.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/sub-agents.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/agent-view.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/hse-common3-handover/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/foldingathome-beberg-2009/squeezed.txt` ;
the blocks S4b-14, S4a-13, S4b-18, S4b-19, S4b-20, S5a-22, S5b-16, S6a-40, S6b-37 and S6b-44 as accounts: if S4b-14
is wrong about what a summary loses, alternative (a) is ruled out only by D149's ground and the other branch weighs
more; if S4b-20 is wrong about what carries when the platform moves a session, point 12 loses nothing, since the kit
uses none of those moves; assumption: a session can be made to finish one place of an island before it starts the
next, so that checkpoints fall at place borders.

**Refuted if.** Successors started from the record make clearly more faults per place than sessions that ran on
through a compaction at the same window; or faults per place do not rise with the fill of the window inside its
range (the worth line is then idle, and only the hard line and the idle rule stay); or most island sessions reach
their end line before their island is done; or the cross-check often finds a copy that differs from the last
checkpoint.

### D153. Measuring: the four counts at every request, by the program that sent it; the report as named parts of the gap to the job's floors; guards watched by exception; a gain judged on paired, held-out jobs after the spread is known; settings computed from the store, one change at a time

**Depends on.** D125 (what is reported for every job); D137, point 8 (the floors); D139 (the cover table and the
proofs); D145 (the meter, the trim, the weights); D146 (a stamped line at every change of state); D149; D138 (the
standing store and its read table); D151 (one description run more than one way). It settles place 70. It replaces
the report against floors of v3's D122.

**Alternatives.** (a) Estimates from transcripts afterwards (this repository's present way). (b) The platform's own
meters: a session's usage page, the totals a helper's result carries, the plan's bars. (c) Floors computed after the
cut, the report beside them, paired whole jobs at least twice (kit v3). (d) One score a job: the suite passes; total
tokens. (e) The fields' instruments at their strength: counters on both sides of every wrapper (S3b-9, S3b-56);
overhead as a sum of named parts over an intrinsic cost (S7-15); three figures of a checked process drawn against
the error (S6a-31); the spread of times through a vessel as a diagnosis (S6b-16); indicators that lead and lag,
reported by exception (S6b-36); accuracy as a distribution against a reference, in paired runs (S7-17); held-out
sets and repeated runs (S5a-52, S5a-54, S5b-33); tests ranked by realism (S6b-47); a table of contacts balanced
before any ratio is read (S8a-24), against a null model (S6a-17); a model that runs where formulas stop (S3a-47).
(f) The kit improves itself: a search over its own form (S3a-37) or a model fitted on its passed work (S5b-24,
S5a-35). (g) (e), with every setting computed from the store's counts by its decision's own formula.

**Ruled out.** (a), as the instrument: an estimate from a transcript cannot tell the four kinds of token apart, and
this repository's own note says such estimates run low [file]. It stays the way to count past sessions. (b): a
helper's totals "cover the final request only", "This isn't a total across the whole run" (the hooks page, lines
2044 and 2053) [opened]; the session's cache line "covers the main conversation only, not subagents", and the plan's
shares "can add up to more than 100%" (the page on costs, lines 54 and 64) [opened]. (d): one check on the whole job
is an average over many places, which one large fault hardly moves [account: S7-17], and a total names no stage.
(f): by D126's property 7 and the repository's rules 3 and 9, which forbid a trained part without a hypothesis of
its own and a sweep over forms to find a design. The blocks on it are placed outside, except two laws of measuring
taken from them: one change a round, so that a change in the score belongs to it, and the spread of one change's
score over repeats (0.055 on that field's test set) [account: S3a-39]; and one finding, that a design made on one
model or set carried to another from almost nothing to more than at home [account: S3a-41]. (c) is kept; it lacks
the instrument, the parts, the spread and the read table.

**Choice.** (g). Fixed:
1. *The instrument is the sender.* For every request the kit sends, the port writes the answer with the four counts
   and the model before anything judges it (D146, D149). A request is counted when it is sent (D145's reservation)
   and when it is answered, whatever becomes of it: failed tries, proofs, warm and keep-alive requests, naming and
   head requests stay in the job's count. For a session in a lane, whose requests the kit does not send, the unit's
   mod reads the same four counts at every request of the session and of its helpers and writes the same line. No
   figure a model reports about itself is used, and no total the platform gives for a helper.
2. *Conservation checks,* by a program at every generation's end, a breach reported by exception: per answer, blocks
   in = records out + counted drops; per place, attempts opened = attempts closed; per job and model, tokens by kind
   summed over requests = the job's totals; per reading, the kit's count in points against the plan's (D145 keeps
   the difference); places in work less throughput times mean time = stock that is not moving.
3. *Where each number is read.* The pass share, the need share, tries and times per kind, model and effort: the
   ledger. The fault share of passing work: faults found after acceptance and after the hand-back, per landed place.
   What a look misses: its proofs (D139). The serial share s: the time in steps every piece passes one at a time
   (the naming stages, the head, the template's checks, the warm step, the whole check, the landing) over elapsed
   time, from the
   ledger's stamps. The weights: D145's slow loop, first measurement 31. The plan's reading: the session's usage
   call. Tokens re-read per token taken in are printed and never used for the charge (the frame, 3.2).
4. *The report of a job* is printed from the record, each measure against the job's floor, and the gap is cut into
   parts that each have an owner. Tokens and charge above the floor: copies (a level read by more than one request,
   and a level written more than once); rework (attempts that did not land: failed tries, variants not kept, second
   starts, stale answers); looks by a model and proofs; locating (naming, candidates that answer "no change
   needed"); the template beyond its first writing; control (warm and keep-alive requests). Time above the floor:
   waiting for a check slot; waiting for the slowest of a wave; the steps of s; waves beyond the first; waits at a
   line. Each part is given as a share of the floor, and the parts have to add up to the gap. For quality, per kind
   of place: wrong places landed over places landed, time per landed place, tokens per landed place, and landed
   right over all places beside landed right over landed (D141). For hallucinations: names refused at the check of
   form per landed place, and statements of the hand-back with no line behind them.
5. *The spread of times as a diagnosis.* Per kind of place, from start to acceptance: the mean, the variance, the
   square of the mean over the variance (the number of stages in a row the times behave like), a second peak (a
   second route: a widening, a remake), a place accepted without a stage of its row (which has to be none), and the
   stock that is not moving. Read for the middle of a large job; for a small job the report says "too few".
6. *Guards by exception.* For every guard (each look of a row, each hold of D148, the trip of D145): one count that
   lags (faults of its claimed kind found later) and counts that lead, chosen by three questions (what has to be
   right on every occasion; what wears; what happens most often): whether it ran on every place it was dealt, its
   voids, whether its proof fell inside its interval, its share of refusals. Only exceptions are raised. What comes
   free (tokens, passes, time) is never read as a sign that a guard works.
7. *How a gain is judged.* The unit is one description (D151) run two ways: paired by job, and inside the kit by
   place. Before two settings are compared, one setting is repeated and its spread is written down; a difference
   under twice the standard error of the paired differences is reported as "not told apart". The jobs are held out:
   no setting, form or store entry was made on them, which a program tests by the content keys the store's entries
   carry (D138); repositories other than the owner's are among them. The baseline is the vendor's session at its
   own best setting on the same jobs, with the same checks and the same later look deciding right and wrong on both
   sides. Every figure says how many runs and jobs it rests on. Small fast tests rank two candidates of one setting
   once measurement 57 has shown that they rank as whole jobs do; a rate (tokens a job, faults a place, s) is taken
   from whole jobs on real repositories only, and kept against the position in the job. The whole distribution over
   places is shown with its outliers, never a mean alone. The value of a width is given as the job's charge over
   its speed-up against the baseline; it is reported and never steered by alone (D125).
8. *The read table.* Rows are requests by place, columns are items; each cell counts given, used (a program finds
   the item's name in the accepted change) and named in a need. Before any ratio is read the counts are corrected
   for each item's own visibility and each place's own appetite, by fitting row and column factors until both sums
   are equal; a link is judged against a base of distance on the map and kind of item; a finding is used only if it
   stands under two corrections (the fitted one, and one with the factors named: length, entry point, given to
   all); a high cell says nothing of how often within one job.
9. *Where formulas stop.* A size inside one loop comes from its decision's formula. A size that hangs on several
   loops at once (the selector with the look buffer, remakes and second starts; areas with their warm reads;
   generations with held needs) comes from a running model: a program that plays the stocks and flows with the
   distributions measured per kind, and in which the real controller's rules run unchanged, since their only inputs
   are events (D146). It is an estimate and is called so; it is used for a setting only after it has given back a
   whole job's stage times within the spread.
10. *How settings change.* Every parameter of D127 to D152 has a start value, the formula that computes it, the
    counts of the store it reads, the count at which the computed value replaces the start value (20), and its
    step (D138, point 5; D144, rule 8). Between jobs one setting a kind changes at a time; the change stays if the
    paired report does not tell it worse. Not changed by this route: the limits of D125, the looks a count
    requires, the forms (a form changes by a release).
11. *Place 70.* A law that a program can hold is held by construction (one writer, own text, the face test), and so
    measures nothing; the measure of error is taken where the law is not forced: the refusals at those tests, the
    reading kind, the faults found later.
Parameters that a measurement sets: the count at which a figure acts; the factor on the standard error; the size of
the held-out set. Optional spending: none inside a job. Repeats and the standing set are experiments with their own
word.

**Why.** Mechanism 1, the instrument. "`result.usage` holds the token counts the Claude API reports for a request,
plus the `model` that answered: `input_tokens`, `output_tokens`, `cache_read_input_tokens`, and
`cache_creation_input_tokens`. The hook runs for subagents' requests too" (the mods page on events, line 339)
[opened]; a bare completion's result "has a `usage` object" with the cache fields (the page on requests, line 167 of
the earlier copy) [opened]; a session's call "returns context window use and plan limits" (line 428) [search]. Law:
counts are exact per request; tokens per landed place need the kit's own tie from a place to its requests, which is
the tag. Condition: the hook needs a mod; where mods do not run, a session in a lane cannot be counted this way.

Mechanism 2, overhead in parts. The tree code's thesis has a section each for the "Complexity overhead", the
"Waiting overhead", the "Communication overhead" and the "Load imbalance overhead", splits the work into "the
intrinsic work, Tintrinsic, associated with calculation and the additional time", and finds: "Most of the overhead
is due to processor synchronization and redundant calculations" (its contents, lines 432 to 438; lines 1169, 6166 to
6169) [search]. Law [account: S7-15]: the overhead over the intrinsic time is the sum of the parts. Condition: a
yardstick that is the same under any cut; here the floors of D137, which take q = 1 and no needs. In the kit [mine,
an illustration with assumed sizes]: 100 places on a level of 20 K, a tail of 4 K and an answer of 1 K at five
times, thinking left out, have a floor near 925 K fresh-input equivalents; copies are 2 % of it at r = 0.01 and 21 %
at r = 0.1; rework at f = 0.3 is 43 % of the places' own charge. On those numbers the large part is rework, not
copies. Nothing says the numbers are ours; the cut into parts is what would show it.

Mechanism 3, the spread of times. "A useful diagnostic tool is the residence time distribution"; its variance
"measures the broadness of the distribution"; for tanks in a row the number of tanks is the square of the mean over
the variance; and "RTD (residence time distribution) are useful for diagnosis, but not for reactor design" (the
course notes, lines 1314 to 1333, 1484 to 1490) [opened]. Condition: steady flow; a job has a start and an end.
Mechanism 4, guards. "Active monitoring provides feedback on performance before an accident or incident, whereas
reactive monitoring involves identifying and reporting on incidents"; injury rates "were not predictive of process
safety performance"; an audit may verify "that the right systems are in place rather than ensuring that systems are
delivering the desired safety outcome"; "As success should be the normal outcome then choosing a negative metric
guards against being swamped by data (reporting by exception)"; and the three questions (the standard for fuel
storage sites, lines 2150 to 2153, 2163 to 2165, 2177 to 2180, 4213 to 4215, 4225 to 4231) [opened].

Mechanism 5, judging a gain. A share counted on n runs has a standard error of the root of q(1 - q)/n; two designs
ten points apart near 0.8 take about 120 jobs each (the frame, D125) [mine]. The difference of two runs on the same
job has the variance of the two less twice their covariance; if a job's outcome goes with how hard the job is, pairs
tell a smaller difference: at a correlation of a half, about half as many jobs [mine; the correlation is not known,
measurement 57]. The fields' own practice: "We used splits that were impossible to have been scraped in training
data"; "The comparisons are not exactly matched between humans and other previous reported results" (an agent
system's paper, lines 634 to 638) [opened]; of comparing two tools on 100 items, the quality of a result "is in our
opinion is an ill-defined metric" and "The only fair way to find out is to synthesize the compounds" (a planning
tool's paper, lines 251 to 258) [opened]; "we calculated a cost ratio metric by dividing the cost of the workflow by
the xSpeedup" (an accelerator study, lines 432 to 434) [opened]. Tests by realism: "the ideal test would require
only a small catalyst sample, a simple, inexpensive apparatus, and a few minutes"; small tests are "especially
useful for screening ... to determine relative strength"; "the more realistic large-scale tests are probably needed
for accurately determining design attrition rates" (the review, lines 1616 to 1617, 1636 to 1639) [opened].

Mechanism 6, the read table. "Oi,j = Bi Bj Ti,j where the sum of all relative contact probabilities Ti,j for each
bin equals 1. The biases are only assumed to be multiplicative. This is solved by matrix balancing, or proportional
fitting by an iterative correction algorithm"; the other way names each bias as a factor (the course text, lines
269 to 281; the signs between the letters are lost in the copy) [opened]; the law of even cover is offered as "a
null model for detecting deviations from random coverage" (the paper on coverage, lines 22 to 24) [opened].
Condition: bias that multiplies per place; assumed in the field and not shown for reads of code. The field's table
is symmetric; the kit's has requests on one side and items on the other, so two sets of factors are fitted [mine].
Mechanism 7, a model that runs. For numbers present and for blocking "we can avoid tracking the time. All we need
to do is to collect the relevant information about the process at PASTA time points" (the queueing text, lines 8269
to 8275) [opened]. Condition: arrivals of the kind that rule is named for; the kit's starts are a dispatcher's own
[account: S3a-47], so the sampling is checked against time averages inside the model.

What speaks against the choice. The discipline of point 7 is dear: at 120 jobs a side, or 60 in pairs, for ten
points, most settings of the design will stand at their start values for a long time. Holding jobs out shrinks what
the store may learn from. A proof loads the look it proves. A quantity kept by construction stops measuring
[account: S7-17], which point 11 answers only in part. The measure of a search against chance (S5a-53) needs a job
whose every outcome is known beforehand and fails for real jobs. What repeats v3: floors as the denominators, and
paired whole jobs at least twice; the laws are mechanisms 2 and 5.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_events.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/hooks.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/costs.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/salmon1991-thesis/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/c1-mit-10-37-reaction-engineering/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/pslg-fuel-storage-lopa/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/catalyst-deactivation-review/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/ai-aviary/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/plan-aizynthfinder/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/parabricks-bmc-2023/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/chromatin/mit-6047-compiled/text-ch22-chromatin-interactions.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/arxiv-1004.5587-coverage-statistics/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/D-learning/D1-2-zukerman-queueing/1307.2968.txt` ;
the blocks S7-15, S7-17, S6a-31, S3b-9, S3a-39, S3a-41, S3a-47, S6b-8, S3a-38 and S2-26 as accounts; S3b-56, S5a-52
in part, S5a-53 and S5a-54 from partial accounts; S5a-4, S5a-9, S1-40, S3a-54, S8a-11, S2-15, S3b-53, S3b-54, S6b-5,
S6b-35, S7-10, S8a-6 and S3a-28 from other parts' notes: if S7-15 is wrong about which parts were large in its
field, nothing changes, since no size is carried; if S3a-39's spread is wrong, the rule that the spread is measured
first stands on arithmetic; if S6a-31's three figures are not that paper's, they are still counts a program makes;
assumption: a program can tell from an accepted change which of the given items it used.

**Refuted if.** On a quiet plan the kit's sum of counts differs from the plan's reading by more than the trim
explains (requests the kit does not see); or the parts of a job's gap do not add up to the gap within a few per
cent; or one setting repeated on one job spreads so widely that no setting can be told from its neighbour on the
jobs that can be afforded; or small tests rank settings otherwise than whole jobs do; or the running model, fed the
measured distributions, misses a whole job's stage times by more than the spread; or a finding from the read table
turns round between the two corrections.

### D154. The order of proof: readings first, the whole pipeline built on its record, then one real job read backwards from the hand-back; every decision ended by a named result

**Depends on.** Every decision, through its "Refuted if"; his ruling of 9 December (no review rounds; the whole
pipeline is built, then run and tested backwards); the repository's rule 3 (his word for every experiment, named
with source and size) and rule 9 (the kit has to work where it was not made); the sixty measurements of
`TRANSFER-FINAL.md`, section 5, and those the parts add. It replaces v3's D123.

**Alternatives.** (a) Platform facts first, by how much hangs on each; then the unit; then the template; then
paired jobs; nothing outer built over an inner part that has not held (kit v3, D123). Strong: the cheapest way to
learn that the unit does not pay. (b) The switch at one site, one site with many places, planning, paired runs (kit
v2). (c) Build everything, then compare whole jobs. (d) The whole ladder of sixty measurements, cheapest first,
before anything is built. (e) His ruling at its strength: the pipeline is built whole, with every point of
measurement in it and the open branches behind adapters; before the build only what can be read without a run;
then one real job, read backwards from its result. (f) The order a plant is brought into service (S6b-37, S6b-39,
S6b-47): a review before the start, a first check a few per cent in, small tests to rank and the real test to size.

**Ruled out.** (a) and (b): by his ruling, not by evidence. They are ladders of gated steps, each a round with its
own word; v2 was sent to be built on such a ladder before its design held, and v3's was never run [file]. What they
say about which result ends what is kept. (d): most of the sixty cannot be run before the kit's own programs exist
(the map, the cut, the forms), and a test runs only if its result changes what is done next. (c), as v3 ruled it
out ("the dearest way to learn that the unit does not pay") [file]: answered by (e) in two ways. The first run is
not a comparison, which one job cannot be (mechanism 4). And what v3 feared to lose is one adapter: both forms of
the worker stand behind the place record (D151).

**Choice.** (e), with (f)'s order inside it. Fixed:
1. *Before the build, readings only:* measurements 1, 2 and 4 and the pages behind P4's facts on the usage call and
   on a folder's trust. They fix constants of the forms: the output cap, a hook's time limit, the least length the
   cache takes, the version floors.
2. *The order of building.* First the record, the text store, the place record's schema and the forms' files (D149,
   D151), with the instrument in the sender (D153). Then the programs that need no model: the map, reach, the cut,
   the template's checks, the tests at acceptance, assembly, the lander, the copies, the check slots. Then the port
   and the request forms, with both branches of D133 behind the worker's adapter. Then the controller, its selector
   and the meter. Then the rows of looks and the proofs. Then the lanes and the holders. Then the report and the
   standing store. A part is tested alone against the schema as it is built; that is a builder's test and no round.
3. *What the programs alone show,* on copies of real repositories, with no model and no tokens: measurements 6 to
   13, 17, 27, 28 and 30. They are run as the cut is built, and first of all 7 and 10 (the pairs proved
   independent, the largest island, the pieces a cut gives), because the kind of architecture hangs on them.
4. *The first sitting with a model:* D148's planted faults, then the platform's facts in a few tens of requests:
   32 (a prefix shared between bare completions, and its lapse), 33 (how many at once), 31 (the weights), 35 (how
   late the plan's reading is), 36 (times), 37 (answers that pass the check of form). If 32 or 33 fails, the
   worker's adapter is changed to D133's other branch and the sitting is held once more.
5. *The first job:* one real job on a copy of a held-out repository, at the width the selector allows. It is not a
   comparison. After the first wave (one place of every entry and kind, D143) the report is read once; then the job
   runs to its hand-back. Then it is read backwards. Is the handed-back change right, by the whole check, the job's
   look and a later look? If not: which place, which kind of cause, which look should have caught it. Then the
   report: each measure against its floor, the gap in its parts; the largest part names a stage, and that stage's
   decision is the first whose "Refuted if" is read against the record. Then stage by stage towards the start:
   landing and assembly, the looks, the loop, control, the view and the tree, the template and its generations, the
   cut, locating. The walk does not stop at the first stage that shows a gap; it stops at a stage whose inputs were
   right and whose outputs were not.
6. *Then the measurements on real places,* in the order the first job's gaps give and not in a fixed one, each only
   if its result can change a setting or end a decision. Where the first job gives no order: 40 with 42 (the pass
   share and the cover table), then 41, 46, 45, 43, 44, 39, 47 to 54, and 57 before any two settings are compared.
7. *Then whole jobs:* 58 (one description at widths 1, 2, 4 and 8, each repeated); 59; then the comparison his
   words of 10 December ask for, on held-out jobs, in pairs, each at least twice, the spread first (D153): the
   vendor's session against the kit. Kit v1 can be run beside them; v2 and v3 were never built and are set beside
   the final design as designs only. Then 60, over many jobs.
8. *What ends the design* is the frame's list for D126, each with where it is first read: most jobs one island (3);
   single requests accepted below what four sessions spend (4); most places still answering with a need after one
   widening, the template not settling in three generations, the charge per landed place not under a session's (5
   and 6); s above a half (7).
9. *What ends one decision* is its own "Refuted if". Where each is first read: at 1, D133 and D148 in part; at 3,
   D127, D128, D129, D138 and D146 (the ledger's speed); at 4, D133, D135, D136, D145, D146, D148 and the form
   check of D151; at 5, D130, D131, D144, D149 and D150; at 6, D134, D137, D139 to D143, D147 and D152; at 7, D132,
   D151 (one description run two ways) and D153.
10. *What a result may and may not do.* A result on one repository is a result about one form on one repository. A
    count from transcripts, a replay and the running model are estimates and not tests. No family of methods is
    ruled out by one run.
11. *His word.* Everything from point 3 on is an experiment under rule 3 and is named with its source and size
    before it runs. Nothing of it was tried.
Parameters: none. Optional spending: none.

**Why.** Mechanism 1, the test that fits a modular thing. For a modular artifact the last step "is a checking
activity. The tests are intended to detect unanticipated interactions among the components ... their resolution is
usually localized to changes to one or two components"; for an integral one it is tuning, with changes "to many
components" (the design text, at the places the frame opened) [frame]. Condition: the interfaces are fixed before
the parts; D151 fixes them. So building the whole and then testing it is the order that belongs to the kind D126
chose, and the first refutation of this decision is that the faults do not sit at one or two parts.

Mechanism 2, bringing a plant into service. Among the principles after incidents at start-up: "Conducting and
completing a thorough pre-startup safety review" (the safety board's digest, lines 82 to 83) [opened]. A transfer is
checked early: "initial verification that the fuel movement phase is as expected ... after around 15-20 minutes ...
If 'No' it should be treated as an abnormal situation" (the standard for fuel storage sites, lines 1345 to 1350)
[opened]; that is 2 to 3 % of a transfer of about twelve hours [account: S6b-39]. Small tests rank and the real
test sizes (D153, mechanism 5) [opened]. In the kit: D148's planted faults before the first request; the report
after the first wave; a few places to rank, whole jobs to size.

Mechanism 3, what to try first. A limit that binds has a price and one that does not has none (the frame's method,
part 5) [frame]. The kind hangs on two shares nobody has measured (the frame, 9): the pairs a program proves
independent, which needs no model and so comes at point 3, and how often one request writes a place right, which
heads point 6. Mechanism 4, why the first job is read and not compared [mine]: at about 120 jobs a side, or half
that in pairs, for ten points near 0.8, one job tells two designs apart in nothing; but one job's record names, for
every token and second above the floor, the stage that spent it (D153, points 4 and 5). Size [mine, an illustration
with assumed inputs]: the first sitting is tens of requests, under a million tokens; a first job of 100 places at
L11's charge with f = 0.3 and two thousand tokens of thinking a request is of the order of three to six million
fresh-input equivalents on its model. The cap is his to set.

What speaks against the choice. v3's ground partly stands: if the first sitting shows that neither form of the
worker is accepted at a useful rate, what was built after the port was built for nothing. The order of point 2 puts
the port early, so that the sitting can be held the moment he gives his word; whether the build waits for it is not
decided here, and by his ruling it does not. Reading backwards finds the stage that shows a gap before the stage
that caused it; hence the stopping rule of point 5. What repeats v3 is the list of results that end the design; the
law that puts it there is mechanism 3.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/csb-startup-shutdown/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/pslg-fuel-storage-lopa/text.squeezed.txt` ;
record: `research-tree/build/units/kit-final/transfer/TRANSFER-FINAL.md` ;
record: `research-tree/build/units/kit-final/design/FRAME.md` ;
record: `research-tree/build/units/kit-final/design/PART-1.md` ; record: `research-tree/build/units/kit-final/design/PART-2.md` ;
record: `research-tree/build/units/kit-final/design/PART-3.md` ; record: `research-tree/build/units/kit-final/design/PART-4.md` ;
record: `docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md` ;
record: `research-tree/build/KIT-FINAL-DESIGN-STATE.md` ;
the blocks S6b-37, S6b-39 and S6b-47 as accounts beyond the lines opened: if the 2 to 3 % is wrong, the first check
still falls after the first wave by D143; assumption: the stages can be run on copies of real codebases without
touching anyone's files; assumption: a held-out repository with a suite of its own can be had for the first job.

**Refuted if.** A later stage overturns what an earlier one was taken to show; or on the first jobs the largest
parts of the gap cannot be tied to one or two decisions (the design is then integral in fact, and building it whole
before testing was the wrong order); or the first job cannot be run at all for a cause that nothing in points 1 to
4 could have shown.

---

## 7. Consistency across the decisions

The parts were written side by side on the frame's 23 lines, and the fifth after the four. Each hand-back lists the
frame's assumptions its part could not keep and what did not fit; P5's adds what it saw in the other four. This
section settles each. Where a settlement changed a decision's text, the text in section 6 is the changed one. The
parts' own files are untouched; they hold the wording before the join.

### 7.1 How the decisions hold each other

- The unit of one request with no tools (D126, D133) is what makes the read set of a worker closed (D128), the
  record sufficient by the order of writing (D149), a result reusable by key (D150), every try a fresh draw (D141)
  and "no worker writes the person's files" true by construction (D148). If D133's form fails on the platform, its
  other branch stands behind the same adapter (D151) and those five keep their ground only as far as a lean agent of
  one turn reads nothing it was not given.
- The template (D129) carries three loads at once: it makes places independent (D128), it is the cause shown to
  every place it bears on (D134), and by D139's count it is where the reading kind of fault is settled for all
  places at once. It is guarded three times: its own checks, the stop on like failures of its first users (D143),
  and the face test on every accepted answer (D131).
- Everything optional has a switch and a price (variants, looks at once, early readers, second starts, warm requests,
  keep-alive on a chance, opening beyond the price rule, a stronger model than the table gives), and one rule orders
  them (D144, rule 7). None is needed for a correct result. Needed spending is never switched: the row the count asks
  for, its proofs, tier two for a place the target needs, the keep-alive reads under queued places.
- Two measures pull two ways in three places, and each is settled by a law, not by a weight: a shared level raises
  the count and lowers the charge (D135, by the break-even count); more looks raise accuracy and refuse sound work
  (D139, the row stops at the target); width buys time with tokens (D125, by which limit is active).
- No decision needs a platform fact known to be false. D133, D136, D145 and D146 need facts that were read and never
  tried (section 11).

### 7.2 What the join changed in the decisions

Each line: the decisions whose text changed, what changed, and the misfit behind it. Marked [mine] where the
settlement is the join's own rule and not one part's wording carried to another.

1. **One tag** (D130 item 1, D131 item 2, D146 rule 6). P1, P3 and P4 each named a tag, and the frame's "a place is
   fired once per generation" cannot hold beside tries, variants, widenings and second starts. All three now name
   D149's tag; a place is fired once per tag; an answer is refused for an older generation, and taken for the current
   one only while the ledger lists its attempt as open.
2. **A wave is a count** (D130 item 2), and **points of control** (D144, D151). D130 has no barrier inside a
   generation, while P3 and P4 reason in waves and P4 asked that a wave's end be a declared point. The wave is now
   defined by the tag, and P4's "declared point" (the moments a setting may change) is renamed "point of control",
   since P1 uses "declared point" for the kinds of answer at which work may be added.
3. **What runs again** (D130 item 4) is D150's walk, as P5 asked. For the walk to give D130's sentence, **open
   entries stand in tails** (D135 point 5) [mine]: D135 put template entries into shared levels, so an amended entry
   would have made stale every place under the level, whether or not the entry bears on it, and P1 had said that no
   place is given more than its own entries and those its reads touch. An entry now stands in a level only when it is
   final or bears on every place under it. Arithmetic [mine, with the frame's values]: an entry of 0.13 K needed by 8
   of 10 places costs about 1 K in tails against 0.3 K in the level; one amendment of it in a level would redo ten
   places at about 14 K each.
4. **The whole check reports test by test, and runs again after a repair** (D131 item 3). D139's point 11 and D149's
   point 4 need the outcome per test and place; D125 needs the check to have passed on exactly the copy handed back,
   which P3 had counted and P1's wording had not.
5. **Five forms of answer** (D126 property 1, D133 point 2, D141 point 8). P1 added "no change needed" and "this is
   larger"; D151 already had five.
6. **A lane's session is never the host** (D133 point 4, D152's "Depends on"). D133 let the host itself carry an
   island; D146 has the host take no turn. The carrier is a subagent started through the platform's fan-out or a run
   the controller starts; which of the two is a platform fact nobody tried.
7. **Leaving the width** (D132 lane 6): the island session is given D152's hand-over record, not the ledger.
8. **The check made from the request has an owner** (D140 point 10; with it D149's kinds of request and D145's
   plan). P3 proposed a request of its own beside the template; P5 gave it a maker line. Both are now in D140.
9. **A second draw of a view** (D134 point 7) [mine]. D140 and D142 ask D134 for a second draw and D134 named none.
   It is the place's chain under the other organiser, which D135 computes anyway, one step wider.
10. **The level merge is made on the warm request** (D133 point 3), so that no key changes under a request already
    sent, as P5 asked.
11. **One count** (D137 point 9, D144 rule 7): 20 cases, D149's; D137 had 25 and D144 left "counted" open.
12. **Tries and the model table are not the controller's to step** (D144 rule 8). D144 listed tries and the tier
    among its stepped settings; D141 fixes tries before the width starts and D137 fixes the table inside a generation.
13. **The plan of a job counts what the other parts add** (D145 rule 2): candidates that answer "no change needed"
    (P1: a first wave of n/S requests), the proofs of counted looks (P3), the check made from the request.
14. **The centre** (D146 rules 1, 2 and 5). The claim reads a line the holder writes each minute, as P5 asked; the
    order carries no system text, since D135 keeps shared text out of that field; the generation's order of areas,
    which P4 asked of P1 and nobody gave, is made by D146's own count [mine].
15. **Enforcement** (D148 rules 4 and 6). A change that carries a proof's tag is among the faults planted at every
    job's start, by D148's own rule applied to P3's twelfth rule; the host's folder is the run's folder, as P5 found.
16. **Small agreements** (D139 point 1, D153 point 3, D141 point 8, D143 point 4). A made-up name is one not in the
    map, the given text or the edit itself, in all three parts. The serial share counts the naming stages, as D127
    says. A second need for text goes to lane 2 by name. The held first wave also serves D138's stored rule, which
    D138 had handed to D143 and D143 had not taken up [mine]: only when the meter binds, since the hold costs a wave.

### 7.3 The frame's lines that could not be kept, and how each now reads

| line | what the parts found | how it reads now |
|---|---|---|
| L4, L6 | candidates are fired in the width (P1) | "n places" in the loads of D139 to D147 is the places fired; in the first wave n/S |
| L5 | a template above about 100 entries passes 20 K (P1) | written by levels; no level's cap changes, since a place is given its own entries (7.2, item 3) |
| L8 | the whole check once per generation (P1, P3) | once per generation and once more per spare or remake put in; it reports per test |
| L11 | the charge with levels and warm requests (P2) | per request r (P0 + P1 + P2) + t + g (th + a); each level w times its length once per model and stretch of use |
| L12 | a second view costs one level, and one breakpoint is free (P2) | a place has one of: a sub-group, a chained tail, a second view; another model writes its own chain |
| L15 | tries 1 to 3; 2 to 6 looks (P3) | two tries of rightness, one step of form, one of resource; a row of up to seven positions; proofs are a load |
| L15 | a price in tokens and a gain in time (P4) | also a price in slot-seconds: the rows a spending adds times one row's slot time |
| L16 | 1 to 40 areas at once (P2, P4) | at most p T_L over one request's time: 13 at four requests in flight and 90 s |
| L17 | fired once per generation; a fixed order of giving up; a late place always gets a second start | once per tag; the order is computed per job and stands for a generation; the reserve only where the spread pays |
| L3 | four check slots (P3) | kept; by D143's count the slots set the pace from about a dozen places on, so the look rule is a limit of the first rank in D144's selector |
| 7.2 | S2-31 and S5b-22 were listed in the wrong files | both lie in P2's own file and are placed there |
| 7.5 | blocks on a search over the harness's form are outside | S3a-39 and S3a-41 are used by D153 as laws of measuring, the exception the rule allows |

### 7.4 Settled as a reading, with no change of text

- Which groups are open is D144's rule 5 (and D136's point 3 says the same count); among the ready places of the
  open groups the order is D146's rule 5. "Depth first" means that a new group is opened only when the open ones
  leave slots free.
- Inside the allowed total the order is: keep-alive reads that are due (needed spending, D136), remakes and
  widenings, looks by a model with their proofs, fresh places, second starts, early starts [mine for the first].
- D137's point 4 (a family's limit) acts at a generation's border, by its own point 1; inside a generation the
  family's rule only holds back starts on that family.
- D144's and D145's 1/(1 - f) is the upper form of D143's (1 - f^n)/(1 - f); a budget planned on it errs high.
- The largest own text of a place has no start value in D128 or D143; until measurements 36 and 39 it is the top of
  the frame's range, 8 K tokens, and a place above it goes to D128's item 6.
- The count that stands for a place's time (D146) starts as the place's own text in tokens.
- P2's rule that no model-written text enters a shared level has two exceptions by D129 and D135 themselves: the
  person's words and template entries, which are the head's answer after the template's checks.
- A test that a place of this job writes or changes (kind test) is a text a writer wrote: by D139's point 2 it is
  struck out of this job's cover table. What the rows do with a base test that the request makes obsolete is not
  settled (section 14).

### 7.5 The 75 places

Every place of the transfer record's section 4 is named by exactly one decision as settled: D127 14, 71; D128 11,
12, 63; D129 13, 64; D130 3, 15; D131 6, 47, 61; D133 25 to 27; D134 17 to 19, 40; D135 20 to 23; D136 2; D137 50;
D138 24, 69, 72 to 75; D139 38, 39, 43, 44; D140 10, 41; D141 4, 34, 46; D142 1, 30 to 33; D143 5, 7, 42, 45, 57,
58; D144 8, 9, 36, 54 to 56; D145 59; D146 16, 49, 51 to 53, 60, 65; D147 35, 37; D148 62, 66 to 68; D149 29; D150
48; D152 28; D153 70. D151 adds the fourth form of place 11 for the kit's own stages. A place is "settled" as a
choice with its other branch and the measurement that decides between them; none is settled by a result.

### 7.6 The rules that hold without a model's goodwill

P1, P2 and P3 handed over 33 rules; P4 gave the rule that assigns a carrier and the direction of failure (D148) and
had not seen them. Applied here:

| carrier, and which way it fails | the rules |
|---|---|
| by construction: the action does not exist | a worker reads only what it was given and writes nothing; a request is composed from its attempt line by one function; shared text is never in the system field and the role stands in the tail; a look's request has no field for the writer's reasoning, statements, tries or another verdict; a look's answer has no field for a change; a remake's tail is built from the verdict's fields; no form merges two attempts; a naming answer can only add candidates; warm and keep-alive requests carry a cap of a few tokens; the model of a request comes from the generation's table; summaries, the index and the store have programs as makers |
| a program's check on the proposal, before any look by a model; an answer that fails is not a proposal | the edit lies inside its write set; no face changes that no entry lists; every name is in the map, the given text or the edit; the tag and the versions; a reduced list is not written; a look's verdict cites text word for word or is void; an early reader's hash; the output of a stored rule and the proposals of a lane's session pass the same tests |
| a hold that rests closed and is lifted only by a line of the ledger | one owner per location before a generation starts; each level byte-equal to its registered text or the request is not sent; the template's key fixed for the generation; a found place only on the admission test; a place accepted only on a pass from every look of its row, a void never a pass; one widening a place a generation; the count of tries; the landing only on "the whole check passed" for the hash in hand, and never a change with a proof's tag |
| a copy, deny rules and a scan; open at the finishing events, and then the scan refuses the landing | everything a session in a lane does |
| detected, not prevented (the platform's) | another program that rewrites a request's start: seen in the cache counts and by the audit of what a request held |
| stays text, and is the looks' to catch | how well a worker keeps a convention with no check; whether quoted text from the codebase is obeyed (a worker can only propose) |

### 7.7 The blocks

`BLOCKS.jsonl` holds one line for each of the 558 blocks: the five parts' files joined by a program, every block id
of the 29 group files present exactly once. The parts' own counts were used 367, weighed 151, waits 20, fails 17,
outside 3. By the frame's rule the join set to used the 30 blocks that lie in one part's file and that another
part's decision leans on (29 had been weighed "for" that part, one waited); each such line says so in its note, and
38 lines that were used already carry a note of the other decisions that lean on them. **After the join: used 397,
weighed 122, waits 19, fails 17, outside 3.** Blocks that a part took from an index row only were not set; they stay
weighed. Of the 558, 172 rest on an account only and the blocks from the eight partial accounts count as account
only wherever they are used.

### 7.8 Left open by the join

Whether a lane's session is a subagent or a run the controller starts (a platform fact). What a base test that the
request makes obsolete does in a row. Whether "no change needed" from a candidate at a site the stub build already
fails should be refused by a program at once; as written it is found by the whole check. The slot-second prices of
the optional spendings are given as a rule and not as formulas per spending.

## 8. The system as a whole

**Stocks.** Places not yet ready (ordered after another, or on a contested entry); ready places; requests in flight;
answers waiting for a check slot; accepted answers; spares; needs held for the close; places in a named state
outside the loop (request-side, held); cached levels alive; the room left in the job's budget and under each line of
the plan; check slots; orders in their folder and answers in the spool; the standing store.

**Flows.** Name, write the template, cut, compose, admit, send, answer, check the form, check in a slot, look,
accept, close the generation, put together, whole check, land, hand back, count.

**Loops, nested by speed.** (1) Per request, seconds: the lap and the second start, the time limit, the retry of a
passing failure. (2) Per place, a request-time: one step for a fault of form, a remake for a failed check, a
widening for a need for text, then tier two. (3) Per wave: the switches of optional spending, one step at a time.
(4) Per generation, minutes, the slow loop: held needs go to the head, the head amends, the walk names what runs
again; and beside it the failed whole check, the substitution, the spare or remake, the whole check again. Three
generations at most. (5) The meter: the kit's own count at every answer (no delay), the plan's reading as a slow
trim, the trip. (6) Across jobs: the standing store's counted figures set the next job's table, one setting a kind
at a time; a form changes only by a release.

**Loops that feed themselves, and what holds each.** Lapse, rewrite, more tokens, a binding meter, fewer starts, more
lapses: held by the valve on groups and by finishing a group before opening the next (D136, D144). Failures, remakes
that take the total in flight, fewer fresh starts: stable by D144's rule 3, with one alarm when fresh starts stand
at nothing for a whole wave. A path that is used more and so gets more: capped per place (D142, D144).

**Where work waits, by design.** Before the head, for the naming stages. Before the width, for the head's writing,
the template's checks and the warm step. In front of the check slots, bounded at twice the slots: by D143's count
the first queue to form. A place ordered after another, and a place on a contested entry until the close. Everything
at a generation's end, for the last places and then for the whole check. A whole job at a line of the meter, with
its state in the ledger. Nothing waits in front of a writer while no limit is active.

**What sets the pace.** The rule that wins the selector, whose name is kept at every change: first the head and the
naming stages (the serial share), then in the width the check slots or, under a full window, the meter, then the
whole check. Never the number of places by itself: a job's width has the ceiling of its disjoint pieces and of its
work over its longest chain.

**Regime** [frame's sheet]. Places are decoupled, so the limit is one stage's rate and not the sum of all
stoppages. A join waits for its slowest input: the lap is for that. The persistent sources of faults are the
template and a released form: everything made from a wrong one is wrong until a check notices, hence the three
guards of the template and the release test of a form. Independence is put in on purpose (another model, another
draw of the view, a look that is told nothing of the writer). Nothing runs only in an emergency: the guards of the
three limits are proved at every job's start.

**Conservation.** Every accepted answer has one tag and one template generation; a place is accepted once; every
token is of one of four kinds and is counted once, by the sender; blocks in equal records out plus counted drops;
attempts opened equal attempts closed.

**Delays.** The plan's reading (up to an hour old by the platform's own bound); the cache's life (five minutes);
the whole check (the codebase's own time); a generation (the price of holding a need).

## 9. The seven measures together

| measure | moved by | paid for in | read in a job's report as |
|---|---|---|---|
| time taken | D126, D128 (width from proved independence), D130 (no barrier inside), D131 (no join in series), D146 (the longest first), D147 (the tail) | tokens for D142, D147 and the warm requests; slot time for D139 | elapsed time against depth times one request plus one whole check; the gap in parts: slots, the slowest of a wave, the serial steps, waves beyond the first, waits at a line |
| throughput | follows the charge when a window is full and time when it is slack (D125, D145) | | jobs per window at the job's charge |
| token count | D126 and D133 (no growing window) | D135 raises it: shared levels are longer than tailored text | the four kinds per request, summed once |
| token cost | D135 and D136 (cached levels), D137 (model and effort by kind; thinking is the largest lever left), D127 (candidates sorted by class), D150 (reuse) | spent by D139, D140, D142, D147 | points per window and model family against the floor; the gap in parts: copies, rework, looks and proofs, locating, the template, control |
| efficiency | D137 (the floors), D153 (the parts of the gap) | | the floor over what was spent, per measure |
| quality | D129 (the template), D134 (the view), D139 to D141 (the row, the proofs, few tries), D131 (the whole check on exactly what is handed back) | time and tokens for looks; sound work refused | wrong places landed over places landed, per kind; faults caught by each look; faults found after the hand-back |
| hallucinations | D133 (no tools: only given text), D134 (signatures of the whole read set), D139 (the check of names), D149 (the account printed from the record) | | names refused at the check of form per landed place; statements of the hand-back with no line behind them |

The rule that weighs them is D125: inside limits that are never traded, least time; optional spending first, then
width, when a limit is active; the cost is an outcome set against a floor and never a held variable.

## 10. What is expected, and how that is known

Nothing was measured. Each line is a law with its premises, from the decision named; an illustration uses assumed
inputs and is not a forecast.

- **The charge of one place** (D133, D135). One request is charged r times its levels plus its tail plus the output
  at its weight. With 20 K of levels, a tail of 4 K and 4 K of thinking and answer: 8 K to 10 K fresh-input
  equivalents if output weighs as input, 24 K to 26 K if it weighs five times. A helper session carries 56 K to 59 K
  before any work. For 100 places in 10 groups the tree of levels brings the input side to about 5 K to 7 K a place
  against 17 K for tailored text read fresh; what is left is mostly output, 38 to 81 % of a place's charge.
- **Effort** (D137). Thinking of 2 K against 20 K on a place with an answer of 2 K is about fourfold on the whole
  place at an output weight of five. After sharing, effort per kind is the largest single lever on the charge.
- **Locating** (D127). A fired candidate that needs no change costs 12 to 22 % of a written place. With S the share
  of candidates that do change, the false ones add (1/S - 1) times that: 12 to 22 % at a half, 110 to 200 % at a
  tenth. S is not known.
- **Time** (D126, D128, D130, D143). The bound is 1/(s + (1 - s)/p); with the genome field's own two values of s,
  half a per cent and six per cent, that is 3.9 and 3.4 at four at once and 40 and 13 at fifty. A job whose largest
  island holds a share h of the writing is at most 1/h times faster than one line. A job takes about the locating,
  plus for each generation the head, the depth in requests and one whole check: with requests of 30 s and an assumed
  whole check of 120 s, 270 s for one generation and 690 s for three. With four check slots, requests of 60 s and
  rows of 20 s, the slots and not the writers set the pace from about 12 places on.
- **The loop** (D141, D142, D147). With two tries a place takes 1.3 requests at 30 % failing and 1.5 at 50 %. A job
  of 100 places at a pass share of 0.8 takes about 3.9 waves, and 2.4 with two unlike variants worth two independent
  tries. A second start at three medians ends a wave of 100 near 5.3 medians in place of 10.2 if the spread of times
  is about one, and gains nothing at a half.
- **Quality** (D139). The law is a sum over kinds of cause. In its one illustration (100 places, 5 % of jobs allowed
  a fault, assumed shares) the reading kind, which no program tests, is 93 % of what lands, and one proved look by a
  model leaves the sum 65 times above the target. If real shares are like that, accuracy is decided by the template,
  the view and a check brought with or made from the request, and D125's quality limit binds where there is none.
- **The meter** (D145, D154). A job of 100 places is of the order of 2.5 M to 6 M fresh-input equivalents; by the
  one fit of weights this repository has, 2.5 M is about 0.4 points of the weekly window on Sonnet, 1.1 on Opus and
  3.7 on Fable. The first sitting on the platform's facts is tens of requests, under a million tokens.
- **Against the vendor's session**: no ratio is given. What a session charges per place on a coding job is not
  measured, and neither is the pass share of one request.
- **In their own fields** the mechanisms have sizes that are not carried as figures: thirteen-fold from 8 to 192
  processors once the merge steps were removed; scaling without bound where running pieces do not talk; ten times fewer failures for a second operator who is fully independent; 20 to 30 % of prepared starts used.

## 11. What is measured first, and what ends the design

Nothing below was tried. From the first run on, each step is an experiment that needs his word, named with its
source and size (D154). The numbers are those of the transfer record's section 5.

1. **Before the build, readings only.** 1 (whether a sent request can be stopped); 2 (the reference page for mods
   and the API's pages: the output cap's default, a hook's time limit, the least length the cache takes, the two
   write rates); 4 (the running version against the floors); the pages on the usage call and on a folder's trust.
2. **The build**, in D154's order: the record, the text store, the place record and the forms; the programs that
   need no model; the port and the request forms with both branches of the worker behind one adapter; the
   controller, the selector and the meter; the rows of looks and the proofs; the lanes and the holders; the report
   and the standing store.
3. **What the programs alone show**, on copies of real repositories, no model, no tokens. First 7 (the pairs of
   places a program proves independent) and 10 (the candidate, discovered and false-positive sets of past changes;
   the pieces a cut gives; the largest island): the kind of architecture hangs on them. Then 6, 8, 9, 11, 12, 13, 17
   (the ledger's timed appends), 27 (the tests that reach each place, and the places none reaches), 28, 30.
4. **The first sitting with a model**, a few tens of requests: the planted faults of D148; 32 (whether one bare
   completion reads the level another wrote, when it lapses, whether a request cut at its cap writes); 33 (how many
   single requests run at once and in a minute); 31 (what each of the four kinds of token weighs, per model); 35 (how
   late the plan's reading is); 36 (times, and thinking per effort level); 37 (answers that pass the check of form);
   with 34, the instrument, built in. If 32 or 33 fails, the worker's adapter is changed to the other branch and the
   sitting is held once more.
5. **The first job**: one real job on a copy of a held-out repository, read once after its first wave and then
   backwards from its hand-back: is the change right; which place, which kind of cause, which look; each measure
   against its floor and the gap in its parts; then stage by stage towards the start, stopping at a stage whose
   inputs were right and whose outputs were not. It is not a comparison.
6. **On real places**, in the order the first job's gaps give; failing that 40 with 42 (the pass share by kind,
   model and try; what each look misses, by planted faults), 41 (how alike attempts fail), 46 (needs and failures
   against the width of the view), 45, 43, 44, 39, 47 to 54, and 57 (the spread of one setting) before any two
   settings are compared.
7. **Whole jobs**: 58 (one description at widths 1, 2, 4 and 8, each repeated, which gives s); 59 (a window that
   binds); the comparison his words of 10 December ask for, the vendor's session against the kit on held-out jobs, in
   pairs, each at least twice; then 60. Kit v1 can be run beside them; v2 and v3 were never built and are set beside
   this design as designs only (section 12).

**Platform facts with no number yet**, each with how to try it in the hand-backs of P4 and P5: how long a host
session stands with no turn taken, across idleness and a sleep; whether a program's own requests count toward a
run's caps; the usage call's unit, age and allowed rate; whether deny rules and the sandbox confine a shell's copy
on Windows; whether a program can read a folder's trust; the time to hash a codebase; whether the unit's module
loads from a plugin in a host with no terminal; whether a hook's refusal of a compaction holds in a session the kit
started; which form carries a lane's session with nobody at the keyboard.

**What ends the design** (D126, D154), each with where it is first read: most jobs are one island (step 3); the
platform accepts single requests only below what four sessions spend, in both forms of the worker (step 4); most
places still answer with a need after one widening, or the template does not settle within three generations, or
the charge per landed place is not below a session's (steps 5 and 6); s above a half on most jobs (step 7); more
faults after the hand-back than the vendor's session leaves on the same jobs (step 7). What ends one decision is its
own "Refuted if"; where each is first read is D154's point 9.

## 12. Set against v3 and v2

Neither was built or run; this is design against design. The column for v2 is from the decisions' own
"Alternatives" and from the diagnosis; `harness-kit-v2/ARCHITECTURE.md` was not opened by the join.

| the question | kit v2 | kit v3 | the final design |
|---|---|---|---|
| the aim | speed first, tokens reported | D110: least time inside limits, a fixed list of what is given up | D125: a budget per job in meter points; the quality target per job, never traded; every measure against the job's floor |
| the worker | a short session with tools | D111: one request, no tools, form left open | D126, D133: the same unit with its fields, limits and silent failures named; the other branch priced |
| locating | a ranked part of the map shown to a planner | D114: candidates along every edge, one request each | D127: two kinds of answer; a rule table by kind of change; no confirming pass; four doors; five sets counted |
| the cut | a planner names boxes and borders | D113: a program cuts "by a fixed rule" | D128: the test, the ladder, removal of false dependences, islands, the width computed beforehand |
| what spans | settled while working | D113: a template by one head, a stub build | D129: keyed entries, the last-writer rule, reductions, forwarding forms, conventions as entries |
| when the plan is made | a moving base with notices | D113: closed generations | D130: declared points with their rules, an admission test, final entries, three generations |
| joining | batches through a second gate, a merger | D118: any order, one whole check, splitting | D131: four tests at acceptance; substitution against the base; a stale answer never mended |
| what cannot be cut | three lanes on a planner's judgment | D124: limiting cases named | D132: the lane computed by a program; six lanes, among them a pattern applied by a program |
| the view | a ranked list | D112, D114: exact signatures per area | D134: layers with the cause; a price rule; guards; one widening; two curves |
| shared text | loader sessions kept alive by a clock | D112: a root and one list per area | D135, D136: up to four cached levels computed per job; a break-even count; warm requests; a keep-alive bound |
| the models | a table by role | D122: the weakest that passes, two cascades | D137: least charge per landed place; weak first only where failure is loud; effort per kind; floors as bounds |
| memory across jobs | none | one sentence | D138: the map rebuilt and compared; a standing store of counted entries; a stored rule |
| the looks | cheap checks in order, three gates | D116: a product of miss shares, planted faults | D139: a sum over kinds of cause; a cover table; three outcomes; a coarse score |
| a model's look | never a gate | D116: blind to the writer, at its measured share | D140: one kind and one question, proved, capped at one in ten, never failing a place alone |
| a failing place | back to the same worker | D116, D119: discard, two tries, a stronger model | D141: classes of failure; the count on the place; request-side places not retried; a named hand-back |
| variants | on idle slots, the first passer kept | D117: a number from the pass share, spares kept | D142: two unlike makers on unlike draws; chosen by the row and by agreement |
| a request's load | a session per task | D119, D120: one place; a small first wave under a binding meter | D143: the same, with the rule of packing, the stop on like failures and the pace set at the slots |
| the controller | every size recomputed from rates | D120: three regions named by hand | D144: layers; a least-of selector that names the active limit; an order of giving up computed per job |
| the meter | reported | D120: a set-back by the largest rise seen | D145: counted at the sender and reserved; three levels; a trim; the wait as a planned state |
| the centre | one dispatcher | D120: one program | D146: a controller whose only state is the ledger, a port in a host session, a spool |
| the slow place | idle slots by priority | D115: a lap armed for every place | D147: fired at the wave's tail, sized from the spread or switched off |
| enforcement | settings hooks | limits named, no carrier | D148: construction, holds that rest closed, proofs at every start |
| the record, reuse | a ledger with claims and leases | D121: facts kept by programs | D149, D150: written first, one maker, a key, the walk |
| forms, installing | an installed kit | none | D151: description, mapping, run; released forms; one unit |
| a session's life | a note at a threshold | no session | D152: an end line, checkpoints by a program, a hand-over record, no compaction |
| measuring | rates on the job | D122: floors, paired jobs twice | D153: the sender as instrument; the gap in parts; the spread first; held-out jobs |
| the proof | a ladder of gated steps | D123: platform facts, the unit, the template, pairs | D154: readings, the whole build, one job read backwards |

**Kept from v3 because the law lands there** (each decision names the law): the unit of one request, the template
first, a program as the centre, closed generations, discard and not mend, any order of joining and one whole check,
spares, the lap, floors as denominators. **Gone from v3:** the two cascades for the floors, the hold of an area's
first worker, the product of miss shares as the law of the count, the lap armed for every place, the fixed list of
what is given up. **New with no forerunner:** D138, D148, D151, D152, and in every decision the condition of each
mechanism with who holds it.

## 13. How this design was kept clear of each named mistake

The diagnosis' eight causes (kit v2).
1. *What was read was not what he named.* The published, engineered systems and all fifteen fields are in the 558
   blocks; each part read its group files whole; every block has a verdict (section 7.7).
2. *The fields were asked a software question.* The frame is the job's floors and seven kinds of architecture; no
   part was asked to relieve a cap of an existing skeleton. In part only: the kind chosen is v3's again.
3. *Strength filed as an assumption that fails.* A condition is sorted by who holds it, and the kit's side is
   changed first: the cause given before the change exists (D134), read sets computed so that sharing can be counted
   (D135), weak first only where a failure is loud (D137), the queue known so that no estimate is needed (D136).
4. *A transfer rule that passes only what fits.* A platform limit nobody tried is "not known" with how to try it;
   17 blocks are marked as failing, each with the condition named.
5. *Nobody who designed had read.* Each decision's "Rests on" names the places its writer opened. In part only: see
   section 15; the join opened nothing.
6. *No sizes.* Every mechanism has its size in its field and a derivation in the kit, or the measurement that is
   missing.
7. *One measure of seven.* D125, section 9, and the report of D153.
8. *One pass, compiled into plain function words.* The architecture document keeps, per part, the mechanism, its
   condition and its size. **Not avoided:** every session of this step is the same model, each wrote in one pass,
   and nobody outside them has checked anything.

What step 1's map showed about v3 (103 of 876 mechanisms carried; the condition lost most often; whole fields
absent): every block is placed, and the form of a decision asks for the condition and its holder. The round's own
(readers priced too low, estimates broken by full windows): each session read in few messages and wrote as it went.
This step's own: two parts used one word for two things and nobody saw it until the join; a line of the frame
("fired once per generation") could not hold and three parts each repaired it differently; one matter (the check
made from the request) and two values (the order of areas, the second draw) fell between the parts; the form check's
rule that a hypothesis is written only after both learning files are read was met by reading them, and no decision
rests on them.

## 14. The weakest points

1. **Two shares nobody has measured carry the whole kind**: how often one request writes a place right, and how
   much of a job a program proves independent. With the second small, most jobs are islands and the design is its
   lanes.
2. **Accuracy is bound where no program can test.** By D139's own illustration the reading kind is nine tenths of
   what lands, and a model's look may claim one in ten at best. Then quality is settled by the template, the view
   and a check made from the request, which in the one study cited was right for 44 % of cases.
3. **Platform facts read and never tried**: whether bare completions share a cache, how many run at once, whether a
   capped request writes, whether a host stands without turns, how old the plan's reading is. D133, D136, D145 and
   D146 stand or change on them, and the reference page that holds some of the limits was read by nobody.
4. **The weights.** What a cached read and an output token weigh against fresh input was fitted once, on sessions of
   another shape; thinking per effort level is not known. Every break-even of D134 to D137 and the budget move with
   them.
5. **The kind of a change is named from skeletons before anything is written**, and write sets, candidates and the
   template follow from it. Over-reported reaches can chain a job into one island.
6. **The check slots may set the pace** from about a dozen places on. Where a codebase's tests are slow, width buys
   little and the serial share is the codebase's own.
7. **"Another model" is another tier of one vendor.** If tiers fail alike, the look by a model and the second
   variant buy nothing.
8. **The join's own settlements have no source behind them**: the second draw of a view, open entries in tails, the
   order of groups, the hold for a stored rule. They are the least invention that makes two decisions agree, and each
   is a parameter with a measurement (41, 46, 51, 60).
9. **The lanes are the least designed part and may be most of the work.** A session's record rests on checkpoints at
   place borders that nobody has tried; its guards are weakest on Windows; which form carries it is not known.
10. **Judging a gain needs about sixty paired jobs for ten points**, so most parameters will stand at start values
    for a long time, and the start values are judgments.
11. **A test the request makes obsolete** has no rule in the row; and a wrong "no change needed" is found only by
    the whole check.
12. **The frame's ranges had no measurement behind them**, the kind chosen is v3's again, and the check against the
    settled way of seeing was made after v3 had been read.
13. **One model wrote all of it.** Seven sessions of one model, no outside reader, no run.

## 15. What was not read

**By the join.** No source text of any field, and no account. No group file: the 558 blocks were joined, counted
and checked by a program, and about 75 lines were looked at. The transfer record's sections 1 to 3; kit v3's record
before its section 7; `harness-kit-v2/ARCHITECTURE.md`; the library; the carrying sessions' hand-backs. Read whole:
his words, the diagnosis, the frame, the five parts with their hand-backs, v3's sections 7 to 15, the transfer
record's sections 4 to 7. The two learning files for trained models were read whole because the form check asks it
before such a file is written; no decision here designs or judges a trained model and nothing rests on them.

**By the frame and the parts** (each hand-back has the list). The frame read 59 blocks and no group file whole. Each
part read its group files whole and opened sources at chosen lines only: about thirty texts in P1, fifteen in P2,
about fifty places in P5, each at five to sixty lines; the rest of what the choices cite is account and is marked.
P2 took 24 blocks of other parts' files from their index rows. P3 did not open eleven blocks the frame listed for
its decisions. P5 read of the other parts only the "Choice" and "Refuted if" paragraphs and the hand-backs, so a
clash between their mechanisms and its own could be seen only by the join, which opened no source.

**By nobody in this round** (the transfer record's section 7). The texts behind the eight partial accounts, whose
readers the platform's safety check stopped: they were not tried again, and blocks from them count as account only.
The platform's reference page for mods, the API's pages on the least cacheable length and the write rates, and the
pages on headless runs, permissions and precedence among gates. The second hypothesis for how a reserve fires; the
founding papers of proofreading; the texts that could not be had or were scans. Of the 558 blocks, 172 rest on an
account only. No laboratory procedure was read for or written down.
