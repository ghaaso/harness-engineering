
## 3. How the mechanisms of each group fit together or exclude one another

Each group: what its blocks from different fields say together, where one sets a condition on another, and where
two cannot both hold at one place (those places are rows of section 4, named here as "place n"). The record's own
text for groups 1 to 10 is not repeated. At the foot of each group: which blocks were opened here, which
statements come from a session's list; every other block named rests on the index's row alone.

### Group 1. Width from independence that is made before the work starts (70 blocks)

*What independence is, and how far a program can show it.* The field on the structure of code gives the record's
"pieces whose reach does not meet" a test and a limit. S1-1 states a dependence as two accesses to one location,
one of them a write, in an order. S1-3 states what an analysis can answer: "independent (proved)" or "may
depend", never a proof of dependence; one place of unknown reads makes a set not runnable all at once; the
condition is met for statically resolved names in typed code and broken for names built at run time, reflection,
configuration and generated code. S1-4 orders the tests (cheap exact ones first, results remembered), S1-17 and
S1-45 and S5b-7 are three ways of forming pieces from the answer (own places of one slice; shards by ownership;
overlapping reaches merged into hulls), S5b-2 and S8b-10 say that each stage has its own unit of independence and
which work needs the whole. All of this stands on final group 11: without the sets of places written and read
before the round, S1-8's condition is not met.

*The cut.* Borders by a rule come from four fields and fit as one arrangement with different counts behind it:
equal pieces with fixed borders (S5a-1), by length, by counted load or with the border put into a gap between
coupled units (S3b-2, S3b-3, S3b-4), by estimated load corrected from the last imbalance (S7-14), as the shape of
a distributor (S6b-7, whose own condition, identical channels, is broken: places differ and only the form of the
request is alike). S3a-2 adds the bound measured on model sessions: useful width is bounded by the count of
disjoint units, and the cuts measured there were made by a model, not by a program. The blocks exclude one another
at the count and size of pieces: one block per slot (S1-2), 1.845 pieces per slot with a floor of 26 (S3b-1), an
optimum with more pieces than workers (S5a-5), the outermost independent level (S1-7), a split on demand after k
start costs with tokens at most (1 + 1/k) times the one-hand tokens (S1-41, filed in group 7), and the tree
code's law that every overhead falls as the grain grows (S7-15, filed in final group 16): place 12.

*What crosses a border.* Three forms in the record's own field (S5a-2), two more in its code (S3b-6), a border
moved so that nothing spans (S3b-4), a false dependence removed by private copies and a join after the barrier
(S1-5), a forwarding form that keeps the old name alive (S1-47), regions that overlap or hold copies (S7-28, in
final group 24): place 13. On the margin itself two blocks narrow the record. S1-8: a margin cut from the base
text is valid exactly for the reads whose last writer in the round is no one; a read whose last writer is another
piece of the same round is a flow dependence, and the base text is the wrong value for it. S3a-7's measured margin
(about 130 tokens, 98 %) is a description of the neighbour's finished change, which is that second class. S8a-19
(group 9) adds that across a border of the chromatin field's kind the base reads stay standing, so a registered
read across a border does not by itself say that a margin was too narrow.

*Order, release and the limits of width.* Release by inputs with no ring (S2-3), any order that keeps every
dependence forward (S1-6), stubs first and levels with a barrier (S3a-4), no barrier (S2-8), the whole graph
planned in one request (S3a-29), stages joined by queues (S3a-52). The serial share s has a floor and sizes now:
the field's own s was about 0.5 % against about 6 % for the designs that kept their merges, which at four workers
is 3.9 against 3.4 (S5a-1); precise locating does not parallelise and sits in s (S1-14); what stays central grows
with the job (S5a-9); speed-up differs by stage and a short stage gets slower as machines are added (S5b-1); the
best width is a property of the kind of job (S5b-31); below a threshold of work per unit of overhead nothing is
spread (S2-5); a system of helpers spent about 15 times a chat's tokens against 4 for one agent (S5b-36).

*The unit and what stays shared.* The platform's single request sent by a program (S4a-1) is the record's unit;
S2-6, S2-9 and S5a-4 state what it may see and that the same checks pass at any width (the identical result is
broken by the platform). What stays shared is read rarely and in bulk (S5a-7, S5a-8, S2-7, S3b-5), a whole-job
figure is gathered in parts (S5a-3, S3b-12, S5b-6), and S6b-8, S6a-11 and S6a-13 carry the laws of many alike
(the faulty one named from shared measures; random draws and what the rare draw costs).

Opened: S1-3, S1-8, S3a-2, S6b-7, S1-41, S7-15. List: `c:S5a#1`, `c:S3b#1`, `c:S5b#16`, `c:S8a#6`.

### Group 2. Starts prepared ahead and in excess; a reserve that fires by itself (22 blocks)

*The reserve.* Genetics carries the record's law whole with three additions: a unit's spares are held once its
start has fired and under slowing the reserve goes to units in work (S6a-2); starts have unequal weight and an
order fixed before the run (S6a-4); what is held armed must stay valid while held, which for a prefix read by a
model is its cache life (S6a-8). S6a-2's condition says that firing by chance is one of two hypotheses of the
field and that the other was not read. Laboratory scheduling gives the lap as a rule in numbers: a second start
when a place's elapsed time passes c times the median of its kind, only after a share phi of the kind has
finished, with a floor, c = 3 and phi = 0.9 in one system and c = 2 on the mean in another; at phi = 0.9 the rule
acts on the last tenth of a kind only, and a kind with few places has no statistics and falls back to a fixed lap
(S2-11). The archives add what is done to the first attempt at its limit (S3b-47) and that at the tail the last
tasks take the idle capacity (S3b-15). Timer, chance per unit of time, a time-out that replaces instead of adds
(S2-34, group 8) and a slow place predicted and cut finer before the round (S5a-10, group 1) all want one place:
place 37.

*Starting ahead.* The agent papers give the law the record's row 5 lacked: with the next place started on the
guess that its predecessor passes, hits per step tend to q / (1 + q), the share of a chain's time saved is about
that times the check's share of a step, and a miss throws away one written place (S3a-33, with S3a-32 and S3a-35).
It needs the steps to be independent (Q9). It spends spare writes on the next place, where the reserve spends them
on the same place: place 35.

*Excess by growth.* The vessel field makes paths in excess where need passes a threshold and then tests each for
redundancy by two conditions a program can decide (S8a-14); its reason for the excess is that placement is random,
which is absent where a program names the places from the map; excess with weak removal gives a dense and badly
supplied network. S8a-7 states what a block does to everything below it. This excludes the record's "three to
five times over" only for places the map cannot name before the round (place 2).

*Set up once; closure.* State set up once and shared (S2-10, S3b-11 with its lock and its check before reuse, S2-12,
S3b-50); a worker's givens are a snapshot taken at its start (S4b-15); preparation closed while the run lasts
(S6a-3), against a built system that extends its plan after every edit (S1-25) and follow-on work read from a
worker's last output (S3a-27): place 3. S6a-1, S6a-5 and S6a-12 hold the sizes of the excess, the stretch with no
start and the law of any k of n.

Opened: S2-11, S3a-33, S8a-14; S6a-2 (condition only). List: `c:S6a#12`, `c:S6a#13`, `c:S6a#14`, `c:S8a#12`.

### Group 3. Accuracy from independent looks, with a reset between them (55 blocks)

*The count of looks.* Five blocks from four fields each put a condition on the record's n = ln(e/e0)/ln(m); none
excludes another, and all wait on Q9 and Q10. Chemistry: the field's law is a sum over kinds of cause, each kind
multiplied only by the looks that are independent of that cause, so one e0 and one m overstate what the looks give
(S6b-28). Genetics: m to the power n is a floor reached only as the pace goes to nothing, it needs a one-way step
between two looks and looks that act by throwing out (S6a-28); two ways of telling at one exit count as the
stronger alone (S6a-30); driven too fast, the first look is skipped (S6a-29). The immune field: looks that are
overlapping pulls on one pool of faults follow a saturating law, faults left = A(0)/(1 + B), not a power
(S8b-31); and a look has a second strength the record does not hold, the share of sound places it refuses or
spoils, so that a look is worth applying only while e/(1 - e) is above the price times that share over its catch
(S8b-39). The tree code: the part of an error that belongs to the cut falls as M^(-1/2) under cuts drawn anew and
the rest does not (S7-16). Places 38 and 39.

*What a layer is worth.* Its testing (S6b-29: tests more frequent than demands), the ceilings on what may be
claimed and the one figure for partial dependence, 6 in 100,000 against 1 in 100,000, for people (S6b-30), common
cause (S6b-31), a hold that is always being made (S6a-9), the thing itself measured in a form that shows when it
is stuck (S6b-32). The platform's part of this is in final group 15: a gate that fails is open by default.

*A look by a model.* On one side of the record's row 10: a check made of model turns is a soft critic and the
field reports self-critique lowering results (S1-48); in three published codes the critic is the same model on the
same record and mends or overwrites, so that by the record's own conditions none counts as a layer (S3b-35); two
like passes caught none of five faults of a kind neither looked for (S5a-41); a judge that knows the outcome
(S3a-55). On the other: measured agreement of model judges with people (S3a-15), layers of unlike kinds (S5b-21),
the platform's two built-in forms of a model gate with their limits (S4a-29), who may end a run (S3a-14).
Place 10.

*Few tries.* A limit on tries inside a fixed lifetime selects, on a model whose critical assumption (near variants
of a good one are good) is not known for code (S6a-22); a scarce judge with a deadline (S6a-23, S8b-34); the
record of the last test wiped (S6a-21); the count carried on the item and inherited (S8a-25); a cut attempt
dropped, not mended (S5b-23). Against them: counted, removable marks before discard (S6a-36, group 7), ten to
fifteen rounds against a sound critic (S1-48), the platform's loop back to the same worker (S4a-30). The piece's
own check in the worker's hands (S3a-9) stands against a scorer kept out of the writer's sight (S3a-42):
places 4 and 41.

*Order and platform.* The record's order of looks, cheapest first, has no counterpart among several gates on one
event of the platform: all run at once, every time, and the most restrictive answer holds; an order exists only
inside one gate or across events (S4a-23). Errors at the earliest stage a program can see them (S2-13), the gate
before the step that cannot be undone (S6a-6, S6a-7), one small real piece before the width (S4b-29), a coarse
screen over all and the exact method for the few (S6b-35), protection ahead of the part (S6b-45), the cause before
the remedy (S6b-46). Tests: which test sees which place (S1-19), a failing check says where a rule is broken and
not where the change belongs (S1-26), batches with a culprit search (S1-46), tests from checked runs (S2-15,
S2-16), a check that could not run is a third outcome (S3b-54). S8b-2 and S8b-5 carry the law of codes that stand
apart.

Opened: S6b-28, S8b-31, S8b-39, S1-48, S3b-35, S4a-23; S6a-28 (its field and law lines, in part); S6a-22 and
S6a-29 (condition only). List: `c:S6a#5`, `c:S6a#6`, `c:S6b#4`, `c:S7#15`, `c:S5a#18`, `c:S3a#12`, `c:S4a#9`.

### Group 4. Many variants, a target held on display, the winners expanded (34 blocks)

*How many.* The record's M from the pass share is bounded from five sides. In tries the gain of M attempts is
(1 - (1 - q)^M)/q, never above 1/q (S5a-24). Ten candidates of one proposer were worth about 2 to 2.5 independent
tries (S5a-36); 0.30 a try and up to five tries gave 0.53 where independence gives 0.83 (S5b-26). With a vote in
place of a check the gain stops near nine in ten (S5b-20). Selection itself loses: on one benchmark the selector
lost 30 of the 126 cases in which a right variant existed, variants made different by their inputs gave more than
the same number made by sampling, and a check written by a model was right for 44 % (S1-49). Every branch started
is paid whether or not it adds to the chance (S3a-33, group 2). S3a-40, S3a-56 and S6a-27 (a start only on several
independent signals) belong to the same place: place 30.

*Rounds and what they need.* The selection cycle (S6a-18, S6a-19, S6a-20, S6a-25, S8b-38), a deciding process
that picks the next test from all results (S2-17, S2-18, S5a-31, S5b-30), stages of rising cost (S3a-38, S5a-27,
S5a-28), a search made small (S5a-32, S5b-32), tested when made (S8b-37), a shared store of what failed attempts
showed (S5b-27). Several of these need a score with more than two values (S6a-19, S2-18, and S3a-37 in final
group 21); where a place's check only passes or fails they have nothing to grade. S6a-18's condition notes that
the exit not depending on quality is a setting of the field's model. Variants at once or one after another:
place 32.

*One prefix or several.* A variant on a shared prefix is cheap (the record's point 1; the fork, S4a-2; a run
branched by copying its environment, S3b-52) and, by S5b-26 and S7-16, alike: place 31. S5b-25 holds a funnel with
precision before recall in what a worker is given; its condition says the ground for it (a miss can be recovered
by a later search) holds for a worker that loops and is broken for a worker of one request.

*What is kept, and memory.* The first to be ready wins and starves the rest (S8b-35); the order of meeting fixes
the answer (S8b-36); a loser's material moves into the one that stays (S8a-15); divergences are scored where they
occur (S5b-8); a failed member of a map is retried once or dropped (S3b-42). Growth on a hit falls with what is
already held, with a discount time set by how fast the code changes (S8b-33). S6a-24 lists pressures that do not
select. Places 1, 33 and 34.

Opened: S1-49, S8b-33, S5b-25; S6a-18 (condition only). List: `c:S5a#6`, `c:S5a#7`, `c:S5b#7`, `c:S5b#8`.

### Group 5. Control: layers of simple loops, the rate set at the bottleneck, no centre (70 blocks)

*Layers and the late reading.* Three fields agree on the structure and each adds a size. Chemistry: adjacent
layers a factor of four apart, so that with requests of half a minute at most four layers of loops fit between a
request and the five-hour window (S6b-17, S6b-23, S6b-25, S6b-26). Vessels: a fast loop whose sensor resets cannot
hold a level, and the level is held by a slower loop that integrates (S8a-10). The learning bank: a loop on a
reading tau old acts no faster than once per 0.64 tau to 1.9 tau, a runaway that doubles in T can be held only if
tau is under 2.9 T, and the delay goes only if tokens are counted where they are spent (S3a-50, S3a-54). The
back-off is then the reading's bias plus the spend rate times (reading delay plus time to stop), the time to stop
being the longest request in flight since a sent request cannot be called back (S6b-20); the platform's own caps
are in turns and money (S4a-6), and width is the smaller of a count limit and the token rate over what one worker
spends a minute, on two meters, one shared and one per model family (S4b-7). All of it waits on how late the
meter's reading is (section 5).

*Where the rate is set.* The record's bottleneck rule (S6b-21 holds its sizes) meets a second mechanism from the
vessel field: one head held at the root, every area drawing by its own need, the valve one tier above the end
units (S8a-9, S8a-8). S8a-9's condition: by R3 the kit's source is already at or over its sustained rate, where
the total is fixed and what one branch takes another loses (S8a-7). A third: capacities that grow and shrink by a
local rule (S8a-12), which under a fixed total tips into one path unless need is signalled upstream (S8a-13).
Place 54. S6a-35, S6a-37, S6a-38 and S6a-39 carry the cell's overload response and its ceiling.

*What is held constant.* The active limits first, then variables whose constant set point loses little; with five
limits at most 32 regions; the method needs a model good enough to find the active limits, which is not had
(S6b-19, S6b-18, S6b-24). Stocks and their time constants (S6b-13), several steady states and a cliff (S6b-14), a
pool that saturates (S6b-15), the snowball in a loop with recycle (S6b-22), debottlenecking in order of ease
(S6b-27), alarms kept within what can be acted on (S6b-33). Places 9, 55 and 56.

*The centre and the hand-out.* The ceiling of a centre depends on what one decision costs: about 4 a second for a
centre on a database, 10^3 to 10^6 in memory (S2-19, S5a-16, S5b-15); a level of N_k units may hold a place
N_k / T (S8a-1). For any dispatcher that never leaves a slot idle while a place is ready the finish is at most
W/p + S, with nothing known about durations (S1-39), and more slots or shorter tasks can finish later within a
bound (S1-40). Who decides what runs next on the platform: a model turn by turn, a script, a program inside or
outside the session (S4a-9, S4b-26, S4b-27, S4b-28): place 16. Waiting by event (S2-27, S3a-24, S3b-26, S4a-32,
S4b-25): place 60. Admission, back-pressure, pool size, a stock of ready work, order among ready work (S2-20 to
S2-26, S3a-48, S5b-29, S3b-19): places 49 and 52. One pool against partitions (S3a-44, S3a-46, S3a-53): place 53.

Opened: S6b-17, S6b-19, S6b-20, S8a-9, S8a-10, S8a-12, S3a-50, S4b-7, S1-39. List: `c:S2#1`, `c:S4a#14`,
`c:S8a#9`, `c:S6b#7`.

### Group 6. A target computed before any design; the tree of prefixes; a model by strength (31 blocks)

*The two cascades.* S6b-1 restates the condition of the pinch: a quantity can be given such a target only if it is
used up when used and moves one way along a scale of quality. Tokens by tier have that form (R_k = R_(k-1) + S_k
- D_k from the strongest tier down); text already paid for does not, because a cached prefix is not used up by
being read, so for text only a floor carries (the union of the distinct text, each token fresh once), which is a
count and not a cascade. For tiers the cascade holds only if each tier has its own supply; on one meter with
weights there is no pinch. The platform's pages bear on both halves: there are two meters, one shared by all
models and one per model family (S4b-7, group 5), and the cache belongs to the model, so text shared across k
models is written k times (S4b-8, S4a-3, S4a-5). The record's two cascades therefore cross: a tree of prefixes
wants every place of an area on the model that wrote the prefix, a cascade of strength wants each place on the
weakest model that passes it (S4b-16, S2-31, S5b-22, S5b-31): place 50. S6b-2 to S6b-6 carry what follows from
the pinch, the order of design from the core outward and steps joined without isolation.

*The tree of prefixes.* The cache's law: a prefix P read by n requests, none further apart than its life, costs
w P + (n - 1) r P; one request marks at most four cached levels; a read through root and area renews both
(S4b-8). The tree code sizes the tree: all prefixes together go as N and not N log N when a far summary is held
once at the highest level that can use it unopened, and the leaf has a best size where the list part and the near
part balance (S7-10). The vessel field gives the partition at every level and bounds the leaves from below
(S8a-2). The platform holds its own fan-out's later starts until the first response begins, at most 5,000 ms, so
that they read one cached prefix (S5b-38). A shared fact copied into every record is free only where repeats are
stored once (S5a-13, S5b-5); sending the small side to every worker is a serial step (S3b-17); S3b-24 and S2-29
carry the shared opening and the bounded wait for a warm place. The shape of this tree is final group 24.

*Costs, keys, plans.* Tokens counted by kind (S3a-28), thinking as output that is not the answer (S4b-17), the
standing context every worker starts with (S4b-10), a model per role (S3a-22, S3b-46). Reuse by a key made from
content finds exact repeats only (S2-28, S7-30, S8b-7); the rest of reuse is final group 12. Plans on stacked
estimates (S7-24), the plan as an AND-OR tree chosen by cost so far plus estimated cost to come (S5a-33), a target
turned into a price (S3a-49).

Opened: S4b-8, S7-10, S8a-2; S6b-1 (its kit, law and condition lines read in the group file). List: `c:S6b#1`,
`c:S6b#2`, `c:S4b#11`, `c:S4a#8`, `c:S5b#4`.

### Group 7. Conversion per pass: the loop, the size of a piece, the end of a pass (33 blocks)

*How long a pass is.* One trade, seen from three fields, with what a start weighs (Q3) as its unknown. Stages in
series approach the best fast (ten reach 97.6 % of the limit), but positive order is not shown for any model and
every fresh stage pays a start (S6b-9). The best end of a run counts the start-up: (t + t_d) dX/dt = X, which for
first-order progress ends at X = 0.44, 0.68 and 0.88 for start-ups of 0.2, 1 and 5 time constants; a start that
costs nothing has the shortest runs (S6b-12). A held loop pays n w0 + a n(n - 1)/2 of input over n steps, and the
published loops bound n alone (S3b-29); a worker's requests number its batches of tool calls plus one (S4a-10).
S1-41 gives the same trade without any estimate of sizes. Places 58 and 12. S6b-10 and S6b-11 hold the choice of
form by the order of right work and of faults, and production rate against conversion per pass: place 57.

*The loop's load.* The check carries r / (1 - f); that law is conservation of flow and holds whatever the
arrivals, while the queue and time forms need Poisson arrivals, exponential service and routing without memory,
none of which the kit's rounds give (S3a-43, S3a-45). The same law holds at the level of single replies rejected
for form (S3b-30, final group 15).

*After a failure.* The ladders (S2-30, S5a-19, S3b-27, S3a-16), a later attempt on a lighter path (S3b-10), the
valid part kept and only the remainder asked for (S3b-34), mend or mark by a counted and removable tag or give up
(S6a-36), a stuck item undone in part by force (S6a-34), a cheap first tier and a costly second for a tenth
(S6a-32), a named waiting state (S6a-10), a phase ended by its own clock (S6a-26), failures sorted by the part
they implicate, of which retries reach only the worker's own (S5b-28), repair from the error message (S5a-42).
Place 4.

*The hand-back.* "Unsure" has a stated worth and a break-even (0.55 under the field's table: S5b-19, S3b-53); with
the right to refuse one system did 66 % right, handed back 21.9 % and did 11.6 % wrong (S5a-50). S2-32, S1-37,
S3a-30, S4b-30, S3b-40, S3b-48, S5a-21 and S6a-33 hold the size of a batch, the unit redone whole, the loop's two
failures, the brief, where effects live, how an episode ends, a worker that carries on, and a tool for the one
slow step.

Opened: S6b-9, S6b-12, S3a-43, S3b-29, S1-41; S6a-36 (condition only). List: `c:S5b#10`, `c:S5a#17`.

### Group 8. State outside the worker: short runs composed through a kept record (49 blocks)

*Sufficiency.* One field obtains it by the order of writing: the record is written first and the run is made from
it, so the record holds all the worker was given; its weaker case is the kit's, since the code that ran is a
hosted model known by name only (S5b-10, with S5b-11, S5b-18, S2-36, S3b-18, S3b-21, S3b-22, S2-33, S3a-19,
S7-26). The record's "finest at the transitions" gets a second error that pulls the other way: a record too fine
for the data is noisy, and a field of the record filled only a handful of times carries no information (S5a-26).

*What crosses.* Results only, with the prompt rebuilt (input over R rounds R w0 + b R(R - 1)/2: S3b-32); a summary
in fixed sections (S3b-38); keys in place of objects (S3b-44); what a successor is given, state or also the path
(S3a-11); a record built from what the incoming side needs with a cross-check by it, where the field's two-way
exchange is broken because a successor cannot question a worker that has ended (S6b-38, S6b-39); a tree of agents
whose orders and reports cost 15.9 tokens spent per token held (S5a-37); S5a-29, S5a-38, S3a-20, S3a-17, S4b-37,
S5b-37. Place 29.

*The platform's own hand-overs.* Compaction costs r W when warm and loses the early, standing instructions; a
worker of one request never compacts (S4b-14, S4a-13); where a value lives decides how long it lasts (S4a-11);
transcripts, revival and what a stopped process loses (S4b-18, S4b-19); the three classes of where state lives at
a hand-over (S4b-20); what fails without a sign (S4b-36). Place 28.

*Loss and starts.* A lost worker's task returns (S2-34, S5a-18, S5a-20, S5a-22, S3b-20), capacity that can be
taken away (S2-35), lifetimes of what is kept (S2-37), starts as the share of incidents (S6b-37), preconditions
checked by a program before a start (S3b-55, S5a-43), rules of order nobody wrote down (S5a-15), the hold that
belongs to the work (S6a-40), the fast copy kept until the slow store holds the item (S8b-28), many workers
writing through a host that only serves (S7-18), S1-50 and S3a-26.

Opened: S5a-26, S5b-10, S4b-14, S3b-32, S4b-20, S6b-38. List: `c:S5a#19`.

### Group 9. What a worker is given to see (68 blocks, in the record's six sub-groups)

**(a) Summaries and the opening rule** (S7-1 to S7-6, S7-8, S7-9, S7-13, S7-29; S1-27, S1-28; S2-38; S3a-23,
S3a-25, S3a-34; S3b-13, S3b-33, S3b-36, S3b-39, S3b-41, S3b-45; S4a-4, S4a-8, S4a-14 to S4a-17; S4b-11, S4b-12;
S5a-14, S5a-48; S5b-9). The tree code's own rules exclude each other at one place. The fixed rule of size over
distance fails without bound where a large node's used part sits next to the place, and is safe if distance is
measured to the node's nearest member (S7-2); it can be applied before the round. Opening by estimated error needs
per node a number that bounds what its summary leaves out, and a scale, so it cannot be applied before anything
of the round is known (S7-4). One list shared by an area is the tailor-made list times (1 + x) and is the cheaper
when the places per prefix pass w(1 + x)/(1 - r(1 + x)) (S7-6). The record's "about 40 summaries" is 150 to 780
by the field's list per level (S7-3) and 35 or 25 by the tree of scales (S8b-8, final group 24). The other fields
hold other rules for the same place: by reference count (S1-28), by cause (S1-27), a pick told to lean towards
including (S3b-45), scored chunks (S3b-41), a lookup through a slot in the reply (S3b-36), each candidate
summarised by its own request (S5a-48). The platform bounds what a program can put into a window (S4a-14) and
what it can register of a worker's reads, which makes a count of misses a lower bound (S4a-16). Places 17 to 20.

**(b) A fixed store** (S7-20 to S7-23; S8a-23; S8b-25, S8b-30, S8b-32). Three laws fit as interval, count and
share: keeping a prefix alive pays when its next real use comes within T_L times w/r (S7-20); no more than
p T_L / t prefixes can be kept alive by real work (S7-23); the share of a fixed store goes as the need to the
power 1/(1 + alpha) above a cut-off, which for a prefix (a miss is one cold read, bounded) is the cut-off form
(S8b-32). All three wait on Q3 and Q4. S7-21 and S7-22 hold which entry is dropped; S8b-25 that going over the
record is a fixed amount. Place 2.

**(c) Tags, separation, recall** (S8b-9, S8b-11 to S8b-19). The record's "the sparse form is not needed" is kept
for a program's arithmetic; the blocks add a bound on what any such tags can tell apart, the degrees of
separation, that the spread and not the mean decides a top-few choice, the switch between recall and separation
at half the features shared, and the bounded capacity of recall by likeness. Place 48 (the key of reuse).

**(d) The fold** (S8a-17 to S8a-22). Three laws with sizes where the record had "no law carries": contact as a
power of distance, a border made by contact added inside it (reads = base + added; a table summed over runs shows
a border that single runs cross often: S8a-19), reach as speed times stay (S8a-20). Two organisers, nearness and
kind, overlap on the same scales (S8a-22), which a cache by exact prefix admits only nested: place 22.

**(e) A few parts that address a large range** (S8b-1, S8b-3). **(f) Replay and the two learners** (S8b-20 to
S8b-24, S8b-26, S8b-27, S8b-29; S5a-44). Two stores with opposite step sizes, where a store rewritten whole at
each update is a learner with a large step and loses old items (S8b-20); acting by the larger of two confidences,
with the count at which planner and habit cross measured per kind (S8b-27); a measured predictor of what is gone
over again (S8b-21). Places 72 to 75.

Opened: S7-2, S7-4, S7-6, S7-20, S7-23, S8b-32, S8a-19, S8b-20, S8b-27. List: `c:S7#4`, `c:S8b#2`, `c:S8b#3`,
`c:S8b#5`, `c:S8a#2`, `c:S8a#17`, `c:S4a#17`.

### Group 10. Several writers on text that is not independent (24 blocks)

*When a writer's reads are tested.* Before the write, on declared reach: started only if its reach meets no
running piece's, and at full strength of "fail closed" all six measured pairs ran one after another (S3a-6). At
the write, on the versions read: lands if and only if every given text is unchanged, with "mostly disjoint read
sets" a property of the cut (S3a-1). After it: separate copies joined through tests (S3a-5), a reconciling model
(S3a-12), and the fault two sound writes make together, found from pairs whose registered reads reach into each
other's written text both ways (S7-25). S1-18 gives a test of interference without a run and S1-43 the measured
rate at which merges clean as text still fail (about 8 % by that study's own percentages). Place 61.

*Talk, and what the platform adds.* A message counts only if read before the first edit (S3a-10); on the platform
delivered means queued (S4a-19), a message is read between tool calls, and a worker of one request has no gap in
which to read one (S4b-24). A copy of the tree per worker (S4a-18, S4b-22), a tool call answered by a program
(S4a-28), an update lost between a read and a write of one store (S4a-12), one worker per record (S4b-21), a
writer's work kept and landed (S4b-23): place 62.

*Practice at larger width.* Accounts from 16 and from hundreds of writers, not measured in the papers' sense: a
lock shared by 20 gave the throughput of 1 to 3, a gate of full correctness made the work serial, decisions were
recorded with checked references; the same account accepts a steady low error rate inside the run, against the
record's group 3 (S5b-34, S5b-35). Places 45 and 65. S3a-3 (a boundary held only by an instruction is crossed),
S3a-8 (two requirements on one code under each arrangement of two workers), S2-39, S1-44, S3b-37 and S3b-43
complete the group: places 63 and 64.

Opened: S3a-1, S3a-6, S5b-34, S7-25. List: `c:S1#3`, `c:S4a#18`, `c:S4b#13`, `c:S5b#15`.

### Final group 11. Locating: the places a change touches, found before the work (21 blocks)

Two kinds of answer that are not interchangeable (S1-3 says so in its own words). A program's superset: what a
change can affect is forward reachability in a dependence graph, a superset by construction that can be
everything, and coarser on a map with one node per symbol (S1-9); matched calls and summaries (S1-10, S1-13);
coarser analyses stay supersets (S1-11); a rule table from the kind of change, usable beforehand only where the
request fixes the kind (S1-24); where a name cannot be resolved the worst is assumed (S1-15). A ranking: stages by
a model, whose recall is the product of what each stage keeps (0.82, 0.58, about 0.50 on one benchmark) and where
more text per stage lowered recall (S1-23); co-change rules (S1-30); a learned ranker (S1-31); retrieval as tools
with a stop rule (S5a-47, S5a-46, S5a-49). Between them: cuts of the over-report that trade recall (S1-12), what
one run touched (S1-16, an under-report), the measures of an impact set (S1-20, S1-21), the language server
(S4b-13), reachability stored or computed (S5b-14), and the price of having no index (S6a-15, S6a-16). S1-22: from
the request to the first places no program does it alone. Places 14 and 71.

Opened: S1-9, S1-23, S1-24.

### Final group 12. Invalidation and reuse (8 blocks)

The blocks fit as one chain, each needing the one before. A task whose reads can be listed without running it can
be ordered beforehand (S1-32). Redoing follows the reverse closure of what changed and stops where a remade
summary is equal to the old one, so that a landed piece that changed only bodies invalidates nothing downstream;
the cut-off compares summaries and not whole texts because a worker's product is not a function of its inputs
(S1-34). A reusable result's key holds the version of the instruction and the hash of every text read (S1-35,
S3b-28, S5b-13, S5a-23), and for a model reuse stands for passed results only. Work reads an unchanging snapshot
and a change cancels what read the old one (S1-38); an update stops where the change dies (S5a-34). Reuse
excludes variety at one place: place 48.

Opened: S1-34. List: `c:S1#5`, `c:S5b#12`.

### Final group 13. When the plan is made (5 blocks)

Forms between the two sides of the record's rows 3 and 11: by levels, each when the run reaches it (S2-41); a set
of places fixed except at points declared beforehand, each naming the result it waits for and the rule a program
runs again, with an explicit close (S2-42); rounds, each planned from the last one's results (S3a-31); the
harness running the steps in a known order while the model fills in arguments (S3b-31); a closed list of actions
by which a job changes its graph while it runs (S5a-17). Places 3, 11 and 16.

Opened: S2-42.

### Final group 14. A fixed form between the parts (5 blocks)

(a) The job's description apart from its running: nothing in the description names a model, a width or a kind of
worker, and a program adds these at run time from measured quantities (S2-40); a description per kind of job is
tested and released, and each run is made from a released one (S6b-41). (b) One interface between the parts: one
written form, each part tested alone against it, on the condition of no shared state (S5a-12); adapters then
number the kinds of worker plus the kinds of check and not their product, each adapter written by hand, and what
the interface hides the planner cannot use (S5b-17); a place as an environment behind a reset-and-step contract
(S3b-49). Both parts compete with a plan made anew by a model for each job (place 11).

Opened: S2-40, S6b-41, S5a-12, S5b-17, S3b-49.

### Final group 15. Enforcement outside the model (16 blocks)

The blocks answer four questions in turn. Where a rule can be held: an instruction is a request, a hook fires
without the model deciding (S4a-20); the events, of which 17 of 34 can still stop an action (S4a-21); the four
strengths of a rule by who holds it (S4b-32, S4b-31). What a gate sees: its cover, which can be written down
before it is measured (S4a-24), and what the permission rules and the sandbox do not cover, the kit's own
programs among it (S4a-39). Which way it fails: open by default, and at the four finishing events the direction
cannot be set; the share of actions a gate guards is its cover times the share of its runs that reach a decision
(S4a-25). Who can overrule or switch it off (S4a-26, S4a-38, S4a-40, S4a-22). From other fields: a reply checked
by a program against a form and closed lists (S3b-30, S5a-45), every bypass authorised, recorded and returned
(S6b-34), authority that does not travel with text (S4b-33), an unattended worker's prompts become denials
(S4b-34). Places 66 to 68.

Opened: S4a-25, S4b-32, S3b-30.

### Final group 16. Measuring (16 blocks)

(a) The result: where each of the kit's numbers can be read by a program (S4a-7, S4b-38), counters on both sides
of a wrapper and every call counted when made (S3b-9, S3b-56), overhead as a sum of parts with the copied text as
the largest (S7-15), accuracy as a distribution against a reference (S7-17), three measures of a checked process
(S6a-31), the spread of times as a diagnosis (S6b-16), whether the guards are still alive (S6b-36), repeated runs
and held-out sets and what each way of measuring a gain cannot show (S5a-52, S5a-53, S5a-54, S5b-33), tests
ranked by realism (S6b-47). (b) The read table: counts corrected for each place's own visibility before any ratio
is read, a link judged against a base of distance and kind (S8a-24), and the law of even reading as that base
(S6a-17). Part (b) corrects the record's measurement 14.

Opened: S7-15, S8a-24, S6a-17.

### Final groups 17 to 23

**17. How the kit's sizes are computed (1 block).** Where formulas stop and a model that runs takes over; its
sampling rule assumes arrivals the kit does not have (S3a-47). Named second by S3b-14, S6b-5, S6b-18, S6b-27 and
S6b-35. Opened: S3a-47.

**18. The platform's forms of a worker (6 blocks).** One cost law for anything that keeps a conversation (S4b-1),
and five forms under it: a bare completion sent by a program, which costs the shared start, the place and the
output and has no tools (S4b-2); the fork (S4b-3); the fresh subagent (S4b-4); the headless run, whose bare form
does not use the subscription login (S4b-5); whole sessions (S4b-6). Place 25. Opened: S4b-2. List: `c:S4b#7`.

**19. Running unattended (3 blocks).** Questions and permissions answered by a program (S4a-34), a run with no
terminal and its pause at a tool call (S4a-35), telling the owner without the model's tokens (S4a-43). Index only.

**20. Packaging the kit as one unit (2 blocks).** What the unit of installation can and cannot hold (S4a-41) and
what pins it (S4a-42). Opened: S4a-41.

**21. Search over the harness's own design (3 blocks).** An archive of valid variants with parents drawn by score
and by how little they have been built on, which needs a graded score (S3a-37); one diagnosed change a round, with
one change's score spanning 0.055 over repeats (S3a-39); how far a searched design carries (S3a-41). Opened:
S3a-37.

**22. Selection turned into training (2 blocks).** Keep the runs that passed and fit on them (S5b-24); an estimate
learned from solved plans (S5a-35). S5b-24's condition: broken for hosted workers. Opened: S5b-24.

**23. The life of a working part (3 blocks).** Decline classed by speed and by whether it can be undone (S6b-42),
watched against a threshold set ahead (S6b-43), renewed by grades (S6b-44). Place 28. Opened: S6b-42.

### Final group 24. The trees: shape, sizes, upkeep (11 blocks)

(a) The tree over the code: nodes, levels and the capacity of a leaf (S7-7); the balanced index, in which a
prefix is a path and the root is hit most and lapses last (S7-27); items that belong to several regions (S7-28);
the tree of scales, where the summaries read on one way down are least near three children a node and a fixed
cost per level moves the best fan-out up (S8b-8). (b) The supply tree: what the levels hold per leaf follows one
number, n rho, with three cases, of which the record's logarithm is the middle one (S8a-3); the rule at a
branching (S8a-4); which of three shapes costs least (S8a-5); stem and crown as the accounting unit (S8a-6). The
laws of (a) and (b) size the same path differently and do not exclude each other: they count different things
(summaries read against tokens held). (c) Upkeep: build again, update or compute on need (S7-11); held changes
moved down in batches (S7-19); a state kept up by increments drifts, and a biased fault grows as n (S8b-4).
Places 21 and 69.

Opened: S7-7, S7-19, S7-27, S8b-4, S8b-8, S8a-3, S8a-5. List: `c:S8a#8`, `c:S7#6`.

---
