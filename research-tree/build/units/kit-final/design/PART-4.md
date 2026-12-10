# Part 4 of the kit's final design: control, pace, the reserve and enforcement (D144 to D148)

Written 10 December 2026 by session P4 (Fable, effort max) on `research-tree/build/briefs/KIT-FINAL-STEP4-DESIGN.md`
section 6 and `research-tree/build/units/kit-final/design/FRAME.md`. His words outrank the brief, the frame and this file.

**Standing. Nothing here is built, run, simulated, tried or tested.** Every size given for the kit is a derivation
from a law with numbers that are named, or an illustration with assumed inputs; none is a result.

**How each statement is known.** [opened]: opened by this session at the place named (texts under
`C:\Users\User\Documents\projects\research-runs\`). [search]: the sentence itself, found by a search, nothing around it
read. [account]: taken from the block named, read whole by this session, its source not opened here. [frame]: a value
or a place of the frame, taken as the frame has it. [mine]: this session's inference or arithmetic. Read whole for this
part: the five group files of the frame's section 7.1 (111 blocks), the blocks of section 7.2 for D144 to D148, the
paragraphs of the amended transfer record for groups 2, 5, 15 and 19, its sections 4 and 5, and v3's D110, D115 and D120.

**Words added by this part** (the hand-back defines them): selector, active limit, total in flight, look buffer (b),
declared point, host session, port, spool. Symbols added: T_r one request's time; T_c one check's time; g the lap's
multiple; G the time limit's multiple; phi the share of a kind that must have answered before the lap acts; sigma the
spread of the logarithm of a kind's times; k_B the budget's factor; rho_o the outside draw on a meter in points a minute;
a the age of the plan's reading in hand; T_stop the time limit of the longest request in flight; W, S and K the work of
a job's places, its longest chain, and the slowest place over the mean.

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
before the width and trimmed only at declared points.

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
   Per event: admission (rule 2). Per declared point (the end of a wave, the border of a generation, L18): the switches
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
   list, one per declared point, in areas not yet opened first, until the forecast to the generation's end fits; after
   the last, the width falls with the rule itself. A spending whose gain rests on a share not yet counted in this job
   stands below every one whose gain is counted. They return in the reverse order, one step per declared point.
8. *Steps.* A stepped setting (variants, tries, places per request, the model's tier) changes by one step, only at a
   declared point, and a rise is taken only at a generation's border.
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
resource; the area as the valve; steps at declared points; the layers with their factor.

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
   written (w P per area, per T_L and per model), the requests of places at 1/(1 - f) by kind, the looks by a model,
   the head and the naming requests, each by L11's charge; then the optional spendings as planned. Budget = k_B times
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
   atomic act with the holder's process id, and released only on evidence that the process has exited.
2. *The port* is the kit's code inside one host session (the placeholder). It does four things and decides nothing: it
   sends the requests the controller orders (the model, the system text, the prompt, the output cap, the time limit);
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
   the map that stands for their time, the longest first; ties by the generation's order of areas. One pool of request
   slots and one pool of check slots; no partition per area.
6. *No shared claim.* The controller hands out; a place is fired once per generation (L17); every start reads the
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
   fed to the trip; and, where a lane will run, a write outside the copy by the edit tool and by a shell copy. A guard
   that does not refuse stops the job before any token is spent.
5. *Checked before the start, never asked during.* A program checks every precondition before the first request: the
   platform's version against the floors of what is used, the port loaded, the models allowed, the plan readable, the
   copy makeable, the base recorded and its whole check passing, the tools and rules of each lane. A worker of one
   request asks nothing. A lane's session runs where "a call that needs approval is denied unless something approves
   it" (the headless page, line 324) [opened], and the kit approves nothing in the person's place; a denial listed in a
   lane's result holds that lane's product until a program has shown the denied action was not needed, else the lane
   hands back as held.
6. *Nobody at the keyboard.* The host session is started in a folder of the kit's own and never inside the person's
   codebase, because a run with no terminal "treats the folder as trusted, so hooks committed in a repository's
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

## What this part's stage takes and gives, and where work waits in it

**Takes.** From P1: the generation with its declared points, its places, kinds and pieces, the order of its areas,
which entries are final. From P2: the charge of a request by L11, P per area, the keep-warm switch, the model and
effort per kind. From P3: the loads, tries and variants per kind, the looks per place, and every optional spending
with its switch, its prices and its gain. **Gives.** Orders to the port, one per start; the name of the active limit
at every change; the state of every switch per area; the job's budget and its position on each meter; the four raised
states; the pass entry that lifts the lander's hold.

**Where work waits.** (1) Ready places before admission: made by programs, free, unbounded. (2) Answers before the
looks: held to b. (3) Orders in their folder while the port is away, and answers in the spool while the controller is
away. (4) A whole job at a line (D145, rule 6), with its state in the ledger and its prefixes left to lapse. (5) A
job before its start, when its needed part does not fit a meter's room. What sets the pace is the rule that wins the
selector; the record holds its name over time.

## The stage's table of faults

| fault | detected where | contained by | masked or reported | counted |
|---|---|---|---|---|
| a request is slow | the lap, against its kind's median (D147, rule 2) | a second start; the first to pass is kept | masked; the second start is recorded | per kind and wave |
| a request is silent or lost | its time limit (D147, rule 6) | the attempt closed, the place fired again | masked up to the place's tries, then reported by D141's rule | per kind |
| a passing failure of the platform | the error returned | its own counter with doubling waits, then the place held | reported when a place is held | per class of error |
| the plan refuses | the error returned; the trip of D145 | every start stops; the job waits with its state | reported at once (one of the four) | per job and meter |
| the controller stops | its absence; the claim on the ledger | the spool keeps answers; the restart reads the ledger | masked; the restart is recorded | per job |
| the port or the host is gone | orders not taken within the poll | orders wait in their folder; nothing is sent | reported as a missing precondition | per job |
| the table of weights is wrong | the plan's reading against the kit's count | the bias in the set point; the trim | masked while inside the back-off; the trims are recorded | per reading |
| someone else draws on the plan | the same comparison | rho_o times the reading's age in the set point; the trip | reported when the job waits | per reading |
| a guard is dead | the proof at the job's start | the job does not start | reported as a missing precondition | per guard and job |
| a lane's session writes outside its copy | the deny rules or the worktree checks; else the scan | the landing is refused | reported | per lane |
| an answer is out of form | the parse by a program | not a proposal; a failed attempt | masked up to the tries | per kind and model |
| the base has changed under the job | the hash before landing | no landing; D131's rule for a stale piece | reported | per job |
| a second controller on one job | the claim on the ledger | the second one does not start | reported to whoever started it | per job |

## The weakest points of this part

1. D146's form stands on platform facts nobody has tried: a host session that stands without turns for a job's
   length, the number of a program's requests at once and in a minute, the time limits of a hook and of a process
   call. The reference page that holds some of them was read by nobody.
2. D145 steers by weights fitted once, on sessions of another shape, and by a reading that may be an hour old; where
   other use of the plan is large the job is paced by the reading's age. The budget's factor is a first value.
3. D144's order of giving up needs each part's formulas for price and gain. They were being written at the same
   time; L15 names a price in tokens and a gain in time, and this part also needs the price in slot-seconds.
4. D147's law takes a kind's times as log-normal and a second attempt's time as independent of the first. If long
   thinking at a fixed effort makes slowness a property of the place, the reserve gains nothing and only the order of
   D146 helps.
5. D148 gives the rule that assigns a carrier, not the table of the other parts' rules, which were not seen; and the
   layers round a lane's session are weakest on Windows.
6. Of the laws used, those on queues, on the bound for a greedy list, on shares between jobs, on the vessel field and
   on the pilot rest on accounts; the places opened were opened at five to sixty lines each.
7. This is one session of the same model as every session before it; nobody outside it has read this.
