
---

## 5. The kinds of architecture, and the two decisions above the others

### 5.1 The kinds, side by side

Each kind is a class with its settable parts, described on the bank's sheet (M4) in short: what is fixed before the
run, where independence comes from, where work waits, what joins.

| | kind | strong at | what speaks against it | how that is known |
|---|---|---|---|---|
| a | one long session with tools (as shipped by the vendor) | coherence: one head holds everything; needs no cut; can look anything up | every request sends the whole conversation again; one line of requests; it checks its own work | the platform's own words (costs.md line 388) [opened] |
| b | a lead session with helper sessions, one per file or task, joined at the end; at hundreds of writers, planners over workers | uses what exists; reads widely | at 4 writers elapsed time ×2.29, charge ×4.26, turns ×3.71 for 6 points of pass [account: S3a-5]; a helper system "about 15× more tokens than chats" against 4× for one agent (the vendor's text, line 47) [search]; a helper for each of two coupled requirements spent 1.18 to 1.58 times one hand's tokens for an equal or lower pass [account: S3a-8]; at hundreds of writers a steady error rate is accepted inside a codebase the agents own [account: S5b-34] | blocks read whole; two sentences found by search |
| c | writer sessions on one workspace, their independence tested at the write (the versions read) or admitted before it (declared reach) | no plan needed before the work; nothing blocks until a conflict occurs | acceptance of writes fell from 81.2 % at 4 writers to 67.1 % at 8, and a refused write is paid work; "catches file-level conflicts but not semantic ones"; "once the manager can no longer partition the repository into disjoint units, additional engineers create contention faster than useful parallel work" (the paper, line 569) [search]; with declared reach held strictly all six measured pairs ran one after another | [account: S3a-1, S3a-2, S3a-6]; one sentence by search |
| d | **the modular way with workers that hold nothing**: programs hold state, order and checks; what several places must agree on is written first; each place is one model request on text a program prepared; what a program cannot prove independent stays in one hand | time, charge and accuracy move together on their main terms (D126) | a worker of one request cannot look anything up or run its own check; everything hangs on how often one request writes a place right, and on the share of a job a program can prove independent | D126 |
| e | whole-job attempts raced, the best chosen by the checks | the chance of one good result | as slow as one attempt at M times the tokens; the pass share of a whole job falls geometrically with its places, so the attempts needed grow with the job [mine] | arithmetic |
| f | the whole change written by one request that reads the whole codebase | no borders at all | writes in series at one model's speed; the whole codebase fresh on the strongest model; ends at the window | kept as the small case |
| g | a released description per kind of job, run by an engine (the laboratories' kind) | the plan is tested once and run many times; the description names no worker | needs jobs of a kind alike enough for one description to serve them; a coding job's places and borders differ per job | [account: S2-40, S6b-41] |

### 5.2 Why two decisions stand above the others

By method part 8 the first decisions are those that cut the space most and can be taken reliably without the rest.
Two are of that sort. The aim (D125) says what every other decision is weighed by. The kind of architecture (D126)
says what a worker is, where independence comes from and who orders the work; without it no part can say what a
"place", a "look" or a "start" is. Both are written here in the full form of section 8. Everything else is left to
the parts, including the platform's form of the unit (D133) and whether generations are closed by a barrier (D130).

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
   the template). It holds nothing afterwards and can be lost or thrown away at the price of its tokens. Which of the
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
