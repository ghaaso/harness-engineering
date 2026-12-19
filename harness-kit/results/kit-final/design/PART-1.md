# Part P1 of the kit's final design: the job made into independent work (decisions D127 to D132)

Written 10 December 2026 by session P1 (Fable, effort max) on `research-tree/build/briefs/KIT-FINAL-STEP4-DESIGN.md`
section 6 and on `design/FRAME.md`. His words (the frame's section 1) outrank the brief, the frame and this file.

**Standing. Nothing here is built, run, simulated, tried or tested.** Every size given for the kit is a derivation
from a law with named numbers, or an illustration with assumed inputs; none is a result.

**How each statement is known** (the frame's marks). [opened]: opened by this session at the lines named; texts are
under `C:\Users\User\Documents\projects\research-runs\`. [search]: the sentence found by a search, nothing around it
read. [account]: taken from a block of the transfer directory; this session read the block whole and did not open the
source. [mine]: this session's inference or arithmetic.

Read whole for this part: the four group files of P1 (120 blocks), the 28 blocks of other parts' files that the
frame's section 7.2 names for these decisions, the paragraphs and rows of the transfer record for groups 1, 10, 11 and
13, and v3's D113, D114, D118 and D124 (after the requirement of each decision had been written from the fields' laws).

## The decisions of part P1 (they belong under the record's graph of decisions)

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
   reductions, the forwarding removals, the whole check once. Every request carries job, generation, wave, place key
   and variant; an answer with an older tag is refused.
2. *Inside: no barrier.* A place is ready when its entries are closed, the base is fixed and every place it is
   ordered after is accepted; a ready place is released at once. A look starts when its answer exists.
3. *Three declared points*, each a kind of answer with its program rule. A need for text: answered inside the
   generation by D134, the place fired again in the next wave. A found place that asks no shared decision (an edit
   shown to be needed outside the worker's own text; a failing site; a candidate of history): admitted at once as a
   new place if its write set meets no read or write set of any place fired or accepted in this generation and it
   needs no new entry; else held. A need for the template (a face has to change, an entry is wrong or missing, an
   order or an island has to be added): held to the end; the entry is marked contested, places that bear on it are
   no longer fired, and answers already in flight on it are neither applied nor thrown away until the close.
4. *The close.* All held needs go to the head together. The head amends entries or lets them stand. A program lists
   what runs again: the places that bear on a changed entry and those ordered after them. Every other accepted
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
2. *At acceptance*, by a program, in this order, the first failure deciding. Tag: generation and wave are current;
   else refused. Versions: every text the request was given still has the version given; else the answer is stale.
   Own text: the edit lies inside the place's write set; what lies outside is cut off and becomes a need, never
   applied. Face: the place's outward summary after the edit equals its summary in the base as amended by its
   entries; else the answer is held as a need for the template. Then the form checks handed to P3.
3. *Putting together.* Accepted edits are applied by a program to one copy, keyed by place and content, so that
   applying one twice changes nothing; their order is free, since the write sets are disjoint and no accepted edit
   changed another's given text. Then D130's closing steps and the whole check on exactly that copy; the person's
   files change once, after it has passed.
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
   held needs, goes on as one island session given the record so far.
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

## The stage as a whole (what the join's sheet asks of a part)

**Takes:** the request; the base at one version; the map (D138) true for that base. **Gives:** to the workers, for
each place its kind, its own text, its reach with marks, its entries, its tag; to the looks, each place's accepted
answer and the tests that reach it; to the controller, the graph of pieces with its greatest width and depth, the
declared points, the ready set; to the record, the facts listed in the hand-back.

**Where work waits:** before the head (the naming stages); before the width (the head's writing and the template's
checks); a place ordered after another, until that one is accepted; a place on a contested entry, until the close;
everything at the end of a generation, for the last places and then for the whole check.

| fault | detected where | contained by | masked or reported | counted as |
|---|---|---|---|---|
| a place the job needed was not named | a need; the guard at acceptance; a failed check; the history rule | the declared points of D130 | reported | the discovered set |
| a candidate that needed no change | its own answer | one request | masked | the false-positive set |
| a kind named wrongly | the face test | the place; a need for the template | reported | kind named against kind landed |
| two places called independent that are not | the versions and face tests; else the whole check | the generation; then an island | reported | refusals; D on the same tests |
| a wrong or missing entry | the template's checks; needs of the places that bear on it | the entry and the places that bear on it | reported | needs per entry; generations |
| an edit beyond its own text | the own-text test | cut off, never applied | reported as a need | refusals |
| a stale answer | the tag and versions tests | discarded, made again | masked | stale answers |
| the base moved under the job | the version read at start and before the hand-back | the places given the changed file | reported | base changes |
| a fault that belongs to two places | the whole check and the substitution | an island in the next generation | reported | pairs written down |
| a job that does not close | the bound of three generations | lane 6 | reported | jobs that left the width |
