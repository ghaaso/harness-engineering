# The second model's look at every place, solved from its field: a reasoned hypothesis (11 December 2026)

> **Read with `research-tree/build/KIT-CURRENT-FACTS.md` (note added 11 December 2026).** The figures in this file were worked out before the teammate's raw logs were measured, and were not computed again. Measured since on kit v3: the second model's look takes 5.7 s at the median and 7.6 s at the mean, not the fitted 33 s; a wave's own time is 84 s, not 29 s; each failed round failed on one place left without an accepted change, whose old text no longer built against the plan; accepted places always fitted (0 misfits in 1,005). This design's gain rests on the look at 33 s more than any other. Where this file and that one differ, that one is the later.

Written by session a18e877c (field session F2 of the round that takes the kit's bottlenecks through their fields;
kind analyse, Fable). The owner's words are in `research-tree/build/briefs/KIT-BOTTLENECK-FIELDS-2026-12-11.md`,
section 1, and outrank this file.

**Standing. A design on paper and a computation with a formula. No model was called, no pipeline built or run, no
codebase tested, and he has not passed it.** Every number is marked: [m] measured by the teammate's build;
[c] computed by a program of this session from the repaired formula (an estimate, not a test); [fit] fitted by the
formula's authors; [quoted] from a text read here; [assumed]; [mine] this session's reasoning.

Not reached by a graph of thoughts: one session read the teaching material itself, in full, wrote the mechanisms, derived the decisions in the order of section 4, and computed the gain with a small program on the repaired formula; no separate thoughts were generated or scored.

The notes behind every decision: `docs/program/learning/MECHANISMS-VERIFICATION.md` ("the notes", with entry
numbers). The program and its output: `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/fields/F2/look.mjs`
and `runs2/formula/fields/F2/look.md`. State: `research-tree/build/KIT-FIELD-2-STATE.md`.

## 1. The bottleneck

After a place passes its check in a slot, a second model reads the change and accepts it or sends it back. In the
formula this is v_r t_r: 1.3 looks a place (one on every accepted change and three planted in ten) of 30.1 s each
[fit, implied: no request log exists], 39 of the 48 to 51 lane seconds a place [c], and the largest part of the
chain. As built it was the largest charge, 1.65 of 6.20 points [m]. What it bought [m, her table: 38 planted faults
on 28 places of one Go codebase]: the programs caught 2, the tests of the package 5, the look 29; of the 31 that
programs and tests missed the look caught 22 (0.71); it refused 1 sound change in 49.

## 2. The answer in short

1. **The field is software verification, and the classical problem is two problems joined**: the oracle problem (who
   says a result is right where no program can) and the economics of inspecting goods made in series (how much to
   inspect, where along the line). The field does not say "look less". It says four things, in this order.
2. **Take the look off every place's path** (D195). A place is released when its programs pass; the look runs beside
   it and only has to finish before the result is landed; a rejection undoes that place alone. This is how a slow,
   fallible check is placed in the field (fast and reliable checks before, the rest after, with an undo). It lets no
   fault through. It shortens the chain: 92 to 34 s at 5 like places, 228 to 101 s at 5 linked places [c].
3. **Plant faults as a sample, not on three changes in ten** (D199). The plants exist to measure the look; a sample of
   about 57 a job does that. It lets no fault through and takes 0.3 looks a place down to 0.02 at 3,000 places.
4. **Make the look the check of a witness** (D201). As designed the look is asked whether the change is right, which
   is the size of the writer's own task; the field's form is that the writer returns, with the change, which lines
   meet which sentence of its entry, and the look checks those links. A look is kept on every place. Its time is
   then about one write's, 8.2 s [assumed: nothing measures it]; the build's 30 s itself was never measured.
5. **Cut the number of looks only by evidence** (D196 to D198, D200). For a stream whose share of faulty changes is
   known, looking at a fixed fraction is never the best: it is all or none. A sampling plan is the meter and the
   guard, not a way to keep the catch: where it looks at an eighth it lets through nearly everything the look would
   have caught. So the default stays a look on every place, and a kind of place goes to "first article and a sample"
   only where planted faults show that the place's own programs catch what the look would (today they catch 0.18).
   Programs are made to see more by one executable check an entry, written from the person's words (D200).
6. **The gain by the formula** [c; estimates]. The look's terms move the kit's time only where lanes, not check
   slots, hold the job up: at the design's widths that is places that need thought with quick checks, and every kind
   once another field has relieved the slots. Steps 2 to 4, with a look still on every place:

   | job (plain session: 60 and 360 min) | lanes/slots | kit before, min | kit after, min | gained, min (10th to 90th) |
   |---|---|---|---|---|
   | needs thought, quick checks, 1 h | 16/4 | 57 | 41 | 15 (10 to 22) |
   | needs thought, quick checks, 6 h | 16/4 | 253 | 158 | 90 (61 to 132) |
   | needs thought, quick checks, 6 h | 50/16 | 135 | 104 | 30 (20 to 43) |
   | every other kind, 1 h and 6 h | 16/4 and 50/16 | | | 1 to 3 |
   | many like places, 6 h, slots relieved | 50/64 | 444 | 300 | 135 (91 to 196) |
   | linked, 6 h, slots relieved | 50/64 | 201 | 149 | 51 (33 to 73) |
   | needs thought, slow checks, 6 h, slots relieved | 50/64 | 136 | 106 | 29 (20 to 44) |

   The sure part alone (steps 2 and 3, the 30 s look kept): 26 minutes of the 90, 9 of the 30, 40 of the 135.
7. **The floor.** On a place's path the look can go to nothing. In lane work it cannot: a judgment that the plan's
   entries say what the person asked, and one that the assembled change does, has to be made by a reader, at least
   once an entry (0.04 to 0.5 looks a place on the five jobs [m]), and each such look takes at least the reading of
   what it checks. With no look at all the cells above would be 2.51 and 3.47 against 2.10 and 3.22: the design
   takes about four fifths of what the term holds.
8. **Not known.** The share of accepted changes that carry a fault (it decides whether any look pays: 86 looks for
   one fault caught at 2 %, 1,727 at 0.1 % [c]); the look's real time; whether a witness check catches as much as
   the open question; how many planted faults the job's own new tests catch at the whole check; whether faults
   cluster by entry. Section 10 sizes each measurement.

## 3. The field, and the classical problem

The brief pointed at software verification. The reading confirms it and adds one field the brief did not name:
statistical quality control, the inspection of goods made in series (the testing textbook itself opens with it:
notes 1.6). The look is an inspector standing where no program is an oracle (notes 7.1), in a line that makes many
items by one process. Three results carry over whole:

- **What a check can be** (notes 1.1 to 1.3). Verification checks one description against another; validation
  against the need takes judgment. Every automatic check errs one way or checks a simpler property. The remedy the
  field teaches is to split the judgment from the mechanical check and to make the judgment once, in a form a
  program can then enforce.
- **Where a check belongs** (notes 2.1, 2.2, 2.4). A function is checked completely only at the ends; a check
  further down is a performance aid whose amount is "an engineering tradeoff based on performance", and it has a
  price in "delay added by waiting for internal consistency checks to complete". Slow or fallible checks run after
  acceptance, with an undo.
- **How much to inspect** (notes 4.4, 4.6, 4.7). For a known stream, all or none; sampling to learn which; a skip
  plan only on demonstrated quality; every such plan lets through what it does not look at.

## 4. The graph of decisions, and the decisions

D194 (what the look is for) decides D195 (where it sits) and D196 (how many). D196 decides D197 (the strata), D198
(the plan between all and none) and D199 (the meter). D194 and D199 decide D200 (programs first). D194 decides D201
(the look's own form) and D202 (the ends, the floor). All decide D203 (the terms, the gain, the order). The numbers
continue the kit's own (the formula ended at D183; field F1 holds D184 to D193).

### D194. What the look is for: the missing oracle for what no program tests, so it is judged on faults and not on time

**Depends on.** His words; her table of planted faults; the final design's count of looks and its look by a model
(its decisions D139 and D140); notes 1.1, 1.2, 2.1, 7.1, 8.2.

**Alternatives.** (a) The look is an early catch of what the whole check would catch later: a performance aid.
(b) The look is the only check there is for a kind of fault. (c) Both, split by kind of fault, each part judged by
its own law: for faults the whole check also catches, the saving in later rounds against the look's time; for faults
nothing else catches, the faults removed against the job's fault target.

**Ruled out.** (a) alone: the whole check runs the same tests on the joined copy; of 38 planted faults 31 passed the
programs and the place's tests [m], and those are not caught later by the same tests. (b) alone: faults of the
border between places are caught at the whole check and a per-place look hardly sees them.

**Choice.** (c). By time alone a look pays for itself where more than about 1 accepted change in 300 (50 lanes) to
1 in 100 (16 lanes) carries a fault the whole check would catch [c by hand: 30.1 s over the lanes, against 0.71 of a
failed whole check, one remake and a second whole check, about 250 s; with the formula's later round and its plan
request, about 1,050 s at 1,000 places, 1 in 1,200]. For the rest, which is most of what the look catches, no time
law applies: the look removes 0.71 of the faults that reach it and its worth is those faults.

**Why.** Verification of a place against its entry is a check between two descriptions; whether the entry says what
the person asked is validation and "necessarily involves human judgment" (notes 1.1). Testing is the optimistic
technique (notes 1.2): tests written before the request cannot hold the request's new behaviour, which is why the
place's tests caught 5 of 36. The end-to-end argument (notes 2.1) makes a lower check a performance aid only where
the end check exists and is complete for that fault; for the others the look is the oracle (notes 7.1) and the
all-or-none rule cannot price it (notes 4.7, 8.2).

**Rests on.** record: `docs/program/learning/MECHANISMS-VERIFICATION.md` ;
record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ; record: `harness-kit-final/ARCHITECTURE.md` ;
assumption: the planted faults (a flipped comparison, a changed number, a flipped boolean, a dropped error check, a
flipped sign) stand for the real faults that pass programs; the notes give the conditions and a counterexample (5.2).

**Refuted if.** Planted faults put through the whole check together with the job's own new tests are caught nine
times in ten: then the look is mostly a performance aid, alternative (a) holds, and looks are bought by the time
rule alone.

### D195. Where the look sits: beside every place's path, with an undo, and before the landing

**Depends on.** D194; the formula's writing of a round (its chain L holds the look); the final design's acceptance
and its rule that redoing stops where a place's outward text is unchanged; notes 2.2, 2.4, 3.5.

**Alternatives.** (a) On the path: a place is accepted only after its look (as built, and as the formula's design).
(b) The look sent at the same moment as the slot check (the final design's optional "looks at once"). (c) The look
queued when the slot check passes; the place released at that pass; the look on a free lane behind writes; the
landing waits for every look that was dealt. (d) All looks after the whole check.

**Ruled out.** (a): the chain carries 30 s a level for a check that refuses about 3 changes in 100 (0.71 of the
faulty ones and 0.02 of the sound ones [m]); the field's name for this is delay "waiting for internal consistency
checks to complete" (notes 2.2) and inspection as a bottleneck (notes 3.5). (b): it pays a look on every attempt the
slot check then refuses: 0.05 to 0.5 more looks a place by the design's tries. (d): every rejection then costs a
second whole check; (c) gives the same freedom earlier.

**Choice.** (c). A place is released to the places ordered after it when its slot check passes. Its look runs when a
lane is free, writes first. The whole check starts when every place has passed its slot check; looks still running
overlap it. The result lands only when every dealt look has answered. A rejection throws that place's change away
and makes it again, told the verdict; places that were given its body are made again; places that were given only
its outward text stand if that text is unchanged.

**Why.** It is the field's placement rule (notes 2.4): before the path "only fast, reliable" checks, the others
after, "and accept some number of rollbacks", because a change that passes the first "has a very high likelihood
(95%+) of passing the rest". The slot check is the fast and reliable one; the look is slow and wrong 2 times in 100
on sound work. The undo is cheap here for a reason of the kit's own: places depend on one another's outline, not
inside, so a remade place rarely invalidates another. In the formula the look leaves L and a place's own time; the
lane work A keeps it. L at 5 places: 92 to 34 s (like), 228 to 101 s (linked), 83 to 26 s and 108 to 55 s (need
thought) [c].

**Rests on.** record: `docs/program/learning/MECHANISMS-VERIFICATION.md` ;
record: `docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md` ;
record: `harness-kit-final/ARCHITECTURE.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F2/look.md` ;
assumption: a rejected place forces the remaking of other places seldom enough that the undo costs less than the
chain time saved; the positions design says so on paper and nothing has measured it.

**Refuted if.** In a run, more than one rejection in five forces another place to be made again; or the landing waits
on looks for longer than the whole check takes on most jobs.

### D196. How many looks: all or none for each kind of place, on measured shares; never a fixed fraction; never a group read as one

**Depends on.** D194; notes 3.2, 4.1, 4.7, 8.3; the record's earlier note on the cost rule (`MECHANISMS-CALIBRATION.md`
8.1: an action is taken where the chance times the cost of a miss exceeds the action's cost).

**Alternatives.** (a) A look on every accepted change (as built). (b) A fixed share of changes at random. (c) One
look over a group of places (the remedy he set aside for the test run and the look; weighed here on the field's
law). (d) A planning model flags the risky places. (e) All or none by kind of place, from the measured share of
faulty changes and the measured share the place's own programs catch, with a small sample kept where the answer is
none; a look on every place until those shares are measured.

**Ruled out.** (b): the cost of looking at a share f is a straight line in f, so a share between none and all is
never the least (notes 4.7); it only trades faults for time at a fixed rate. (c): pooling pays where the pooled test
answers for every member as surely as a single test; the field gives a reader's size as practice ("about 200
lines", one reader, one focus: notes 3.2) and no law for how the catch share falls with what is read at once, and a
pooled look has no bound that holds whatever comes in; it stays a measurement (section 10), not the design.
(d): a judgment without a proof behind it, which the final design already refused.

**Choice.** (e). With q the share of the changes a look sees that carry a fault, a look on every place catches
0.71 q a place and one look catches a fault once in 1/(0.71 q) looks: 86 looks (43 lane minutes) for one fault at a
faulty share of 2 %, 345 at 0.5 %, 1,727 at 0.1 %; where the place's own programs catch nine in ten, 705 looks at
2 % [c]. The kinds are sorted by faults caught for a look; looks go to kinds in that order until the job's fault
target is met; at most one kind is looked at in part.

**Why.** "Varying the quantity and severity of acceptance inspections ... in the inverse relation to the goodness of
the quality level as indicated by those inspections" (notes 4.1); a skip plan "only ... when it has been
demonstrated that the quality of the submitted product is very good" (notes 4.6). Nothing has demonstrated it here:
the share of faulty changes is not measured, so the answer today is all. The choice also says what would change it,
which (a) does not.

**Rests on.** record: `docs/program/learning/MECHANISMS-VERIFICATION.md` ;
record: `docs/program/learning/MECHANISMS-CALIBRATION.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F2/look.md` ;
count first: the share of accepted changes that carry a fault, by kind of place, on at least 1,000 places graded by
tests the writers did not see.

**Refuted if.** Kinds of place cannot be formed whose faulty shares differ by more than their intervals (then one
answer holds for the whole job); or a kind set to none shows, by tests held out, more faults than the bound it was
given.

### D197. The strata: the entry is the lot, its first article is always looked at, and kinds of place are the streams

**Depends on.** D196; her joint table of three models; her table of entries and places; notes 3.3, 4.3; the
performance notes on failures that come together (`MECHANISMS-PERFORMANCE-MODELS.md` 6.1, 6.4).

**Alternatives.** (a) One stream a job. (b) Streams by kind of place alone (new or changed, function or method,
test). (c) The places written under one entry of the plan are a lot; the first accepted place of every entry gets a
look whatever the plan says; the rest of a lot follows the stream of its kind, split further by what a program can
read (does a test reach the place; did it need a remake or more text). (d) Strata by file or package.

**Ruled out.** (a): three models' first tries failed together on 33 of 92 places where 6.5 were expected [m]:
failing belongs to the place, so one stream mixes easy and hard places and its mean says nothing of either.
(d): a file is not a unit of the plan; the entry is what a writer was told.

**Choice.** (c). Entries a place on the five jobs: 0.04 (like places), 0.23 (linked), 0.22 and about 0.5 (need
thought) [m, one job a kind]: the least looks a place that the first articles alone ask for.

**Why.** A fault of reading comes from what the entry says, and every place under it was told the same: a common
cause (performance notes 6.1). For changes made by one process across many places the field reviews the process
once and the instances lightly (notes 3.3). A sample of two or three cannot judge a lot (notes 4.3: with a look that
catches 0.71, three clean first places still leave a lot that is 30 % faulty accepted 49 times in 100 [c]), so the
first article is a test of the entry, not a verdict on its places.

**Rests on.** record: `docs/program/learning/MECHANISMS-VERIFICATION.md` ;
record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ;
record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
assumption: faults of reading cluster by entry; no table of faults by entry exists.

**Refuted if.** In graded places, entries with two or more faulty places are no more frequent than chance gives.

### D198. Between all and none: a skip plan with its numbers computed, used as the guard and the meter

**Depends on.** D196; D197; notes 4.3, 4.4, 4.6, 8.3.

**Alternatives.** (a) A single sample from each lot, then all or none of the lot. (b) A sequential plan in each lot.
(c) For each stream: a look on every place until i in a row pass, then a share f at random; any rejection returns
the stream to every place and sends a look to its places accepted without one. (d) Nothing between all and none.

**Ruled out.** (a) and (b): lots here hold 2 to 25 places; to refuse a lot that is 30 % faulty nine times in ten
takes 10 looks [c], which is the lot. (d): a stream set to none with no looks at all has no meter; a look with no
proof counts for nothing in the final design.

**Choice.** (c). The share looked at in the long run is F = f/(f + (1 - f) P^i), with P the chance one look passes
(0.98 less 0.71 q) [quoted law; m inputs]; the faults let through beyond a look on every place are 0.71 q (1 - F) a
place. Sizes [c]: i = 10, f = 0.1 looks at 12 to 13 % of a clean stream, 47 % of one that is 30 % faulty; i = 40,
f = 0.25 at 44 to 55 % of a clean one and all of a bad one. i and f are the pair with the least F whose worst case
over q stays inside the stream's allowance from the job's fault target.

**Why.** This is the one plan in the field whose inspection rises by itself as quality falls (notes 4.6). What it
cannot do is said plainly (notes 8.3): on a clean stream it lets through nearly all the look would catch (at 2 %
faulty, 10 more faults in 1,000 places where a look on every place leaves 4.7 and no look leaves 16.3 [c]). So it is
used where the place's own programs already carry the catch (D200), and as the watch on a stream that turns bad.

**Rests on.** record: `docs/program/learning/MECHANISMS-VERIFICATION.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F2/look.md` ;
assumption: within a stream the chance a look passes is steady over the run to the first clearance (11 to 83
places).

**Refuted if.** In runs the share of places looked at differs from F by more than a factor 1.5 at the measured pass
share; or bad streams are found late, after most of their places were accepted without a look.

### D199. The meter: planted faults are a sample for a job, beside every path; they measure the look and the programs

**Depends on.** D194; D196; notes 5.1 to 5.3; the data notes on weighting a sample by its chance of inclusion.

**Alternatives.** (a) Three in ten passing changes carry a plant (as built: 410 of f1's 1,756 looks [m]). (b) Plants
at two to five times the rate of real faults of the rarest kind (the final design's rule). (c) A fixed sample for a
job and kind of look, sized for a stated interval, put through the slot check and through the look, kept across
jobs on one codebase. (d) No plants.

**Ruled out.** (a): a quarter of the look work bought one number. (d): without plants the look's catch share and the
programs' are unknown and D196 has no inputs.

**Choice.** (c), with (b) as its floor where real faults are frequent. 57 plants give a catch share near 0.7 within
0.1 either way at 90 % [c: 1.645^2 x 0.7 x 0.3 / 0.1^2]; planted looks a place fall from 0.3 to 0.16 at 350 places,
0.06 at 1,000, 0.02 at 3,000. Plants never sit on a place's path. The share of faulty changes follows as real
catches over looks, over the catch share, each sampled look weighted by one over its share looked at.

**Why.** Plants are the marbles of the textbook (notes 5.1): they size what a check finds, and "a random sample ...
may be just as good" (notes 5.3). Their limits are kept: a miss may be a harmless plant, so miss shares are upper
bounds; and plants like a flipped comparison do not stand for a place that does the wrong thing well (notes 5.2).
An estimate from a sample needs the chance of inclusion of each unit (D 3.2), which the plan knows.

**Rests on.** record: `docs/program/learning/MECHANISMS-VERIFICATION.md` ; D 3.2 ;
record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
assumption: 0.1 either way is tight enough for D196's sorting; the size follows from whatever interval that needs.

**Refuted if.** Planted faults are caught at a clearly different rate from real ones of the same kind, by tests held
out on landed jobs (the final design's own line).

### D200. Programs before the look: one executable check an entry, written from the person's words; the look is bought where plants show the programs blind

**Depends on.** D194; D199; the final design's point on a check made from the request; notes 1.3, 1.4, 3.4, 6.4.

**Alternatives.** (a) The base's tests only (as built: they and the programs catch 0.18 of plants [m]). (b) Each
writer writes a test for its own place. (c) For every entry that states a behaviour, one request that is not a
writer writes a check from the person's words and the entry; a program keeps it only if it fails on the base; no
writer sees it; it runs in the slot check of every place the map says it reaches. (d) More static analysers.

**Ruled out.** (b): the check would take its notion of right from the maker; "it does not suffice to verify that the
output list is sorted" (notes 6.4). (d) alone: analysers of form and names cover what the checks of form already
cover.

**Choice.** (c), for every entry where a test can state the behaviour; plants through the slot check (D199) give the
share K the place's programs catch, kind by kind; a kind goes from all to the skip plan when 0.71 q (1 - K) is inside
its allowance (at 2 % faulty and an allowance of 2 in 1,000, from K = 0.86 [c]).

**Why.** It is the textbook's substitution (notes 1.3): the judgment (what must hold) is made once, in a form a
program enforces on every place, in place of a judgment repeated at every place; a redundant check that makes the
intention explicit (notes 1.4); "if there are components ... that can be automated, try to do so" (notes 3.4). Its
cost is one request an entry on the lanes during the front (65 entries: about 11 s at 50 lanes [c]) and its run time
in the slots, which is field F1's term and is not computed here.

**Rests on.** record: `docs/program/learning/MECHANISMS-VERIFICATION.md` ;
record: `docs/program/hypotheses/KIT-FINAL-HYPOTHESIS-2026-12-10.md` ;
assumption: a check of new behaviour written from the request is right often enough to be kept; the final design
cites one study in which such checks were right for 44 % of 213, which the keep-only-if-it-fails-on-the-base test
does not repair.

**Refuted if.** Such checks refuse more sound places than the look does; or plants show K under one half on most
kinds even with them.

### D201. The look's own form: the check of a witness the writer returns, link by link, against the entry's own text

**Depends on.** D194; the final design's look (one open question: "name a requirement ... this change does not
meet"); notes 6.1 to 6.5, 8.1.

**Alternatives.** (a) The open question over the whole change (as designed). (b) A second writer makes the place
again and the two are compared. (c) The writer returns with its change a trace: for every sentence of its entries
the lines that meet it, and for every changed stretch the sentence it serves. A program checks the trace's form
(every sentence and every changed line covered, every cited text word for word). The look is given the entry, the
place before and after, and the trace, and answers each link: do these lines do what this sentence says. (d) The
open question on a cheaper model.

**Ruled out.** (b): it is a second maker, at a write's cost and more. (a) is the costly case the field names: a
checker given no witness has the original task ("deciding [it] amounts to a solution of the original problem",
notes 6.2, 8.1); the implied 30 s against a write's 8.2 s is what that looks like.

**Choice.** (c). The look's time is taken as one write's, 8.2 s mean [assumed: a look that reads about what a write
reads and answers in a few hundred tokens where a write answers in about two thousand, by the final design's own
sizes]. The trace is a pointer, never evidence: the look's notion of right is the entry's sentence, kept by the
kit, not the writer's claim (notes 6.4).

**Why.** A witness makes checking "linear" in what is read and the checker short (notes 6.3); checkability and
simplicity are both needed, and a narrow question over cited lines has both where an open question has neither
(notes 6.2). Designing a checker also shows where a specification is vague (notes 6.5): an entry whose sentences
cannot be pointed at is found before any place is written.

**Rests on.** record: `docs/program/learning/MECHANISMS-VERIFICATION.md` ;
record: `harness-kit-final/ARCHITECTURE.md` ;
assumption: the witness check catches no less than the open question's 0.71; assumption: its time is near one
write's; assumption: the trace adds little to the writer's own time (field F5's term; not computed here).

**Refuted if.** On the same planted faults the witness check's catch share is below the open question's by more
than the interval of D199; or its time is not under half the open look's.

### D202. The ends, and the floor: a look at every entry when the plan is made and at the assembled change by entry

**Depends on.** D194; D197; notes 1.1, 2.1, 2.3, 3.2.

**Alternatives.** (a) Looks at places only. (b) One look at the whole assembled change. (c) A look at each entry
against the person's words when the plan is made; the first article of each entry (D197); and at the end a look by
entry at a sample of what was written under it, against the person's words.

**Ruled out.** (a): a wrong entry passes every look at its places; the field's counterexample is the checksum on
every hop that missed the fault inside the gateway (notes 2.1). (b): one reader over thousands of lines is outside
anything the field practises (notes 3.2).

**Choice.** (c). These looks, about two an entry and the first articles, are the floor of the term in lane work:
0.1 to 1.5 looks a place on the five jobs by their entries [c from m], and none of them is on a place's path.

**Why.** Whether the result does what was asked "can completely and correctly be implemented only with the knowledge
and help of the application standing at the end points" (notes 2.1); the ends here are the person's words and the
change that is handed back (notes 2.3).

**Rests on.** record: `docs/program/learning/MECHANISMS-VERIFICATION.md` ;
record: `harness-kit-final/ARCHITECTURE.md` ;
assumption: a look at an entry and a sample of its places catches a wrong entry; nothing measures it.

**Refuted if.** Jobs handed back with a wrong entry passed the entry looks as often as jobs without them.

### D203. The formula's terms, and the order in which the gain is taken

**Depends on.** D195 to D202; the repaired formula; the brief's baseline cells.

**Alternatives.** (a) Cut the number of looks first, by sampling. (b) Take first what lets no fault through: the
path (D195), the meter (D199), then the witness check once its catch share is measured (D201); cut looks only kind
by kind on evidence (D196, D200).

**Ruled out.** (a): by D198 a sampled look gives back most of the catch, and "nothing faulty handed back" is the
kit's one measured strength; the same time is had from D201 with a look on every place (2.10 against 2.11, and 3.22
against 3.22, in the cells of section 8 [c]).

**Choice.** (b). The terms: the look leaves L and a place's own time; v_r = looks a place by the plan + plants a
place, from 1.3 to 1.02 at 3,000 places and lower only by D196; t_r from 30.1 s to 8.2 s [assumed].

**Why.** A fit is refuted by data and never proved by it (D 4.2): every figure of section 8 is the formula's, and
the look's 30 s inside it was never measured, so the first step is the request logs or the single-request stage
that the plan already holds.

**Rests on.** record: `research-tree/build/units/formula-paper/REPAIR.md` ; D 4.2 ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F2/look.md` ;
record: `research-tree/build/FORMULA-PAPER-PLAN.md`

**Refuted if.** Measured alone, the look as built takes under 10 s: then the term is a third of what the formula
holds and the gains of section 8 shrink in proportion.

## 5. Consistency across the decisions

- D195 changes where the look sits and not how many; D199 and D201 change the lane work and not what is caught
  (D201 on a condition that D199's plants test); D196 to D198 and D200 change what is caught and are the only
  decisions that can let a fault through. D203 takes them in that order.
- D196's "all until measured" and D198's skip plan do not conflict: the plan starts at every place and reduces only
  after i passes, and D200 says in which kinds it may start at all.
- D197's first article and D202's entry looks are counted once each; together they are the floor D202 states.
- The final design already buys a model's look "only where the count asks for it" and scores places coarsely. This
  file keeps that and adds what its field gives: the placement (D195), the law that the answer is all or none and
  the price of a look in faults (D196), the plan with its formula (D198), the meter's size (D199), and the witness
  (D201). Where the final design caps what a look may claim, nothing here raises the cap.
- With other fields: fewer lane seconds a place lower the lanes the slots can feed (at 16 slots from 49, 41, 262
  and 37 lanes to 18, 16, 107 and 15 [c]), so less width is asked of field F5's ceiling and the slots of field F1
  bind sooner. D200 adds run time to F1's slots. D201 adds output to F5's write. D195's undo adds no round to F3:
  a rejected place is remade inside the round.

## 6. The rule in the pipeline's own terms

1. When the plan is made: a look at each entry against the person's words; for each entry that states a behaviour,
   one request writes a check, kept if it fails on the base and hidden from writers.
2. A place is written with its trace. Programs check form, names, the trace's form; in a slot the build and the
   tests that reach the place, the entry's kept checks among them.
3. At the slot pass the place is released. If its stream is at "every place", or it is its entry's first article, or
   the skip plan draws it, a look is queued behind the writes.
4. A look checks the trace link by link against the entry. Pass, fail or void; a fail undoes the place, which is
   made again told the verdict; a second fail on the remake sends the place out of the loop as the final design
   has it. A fail returns its stream to every place and sends looks to the stream's unlooked places.
5. About 57 planted faults a job go through the slot check and the look, beside every path; they give the look's
   catch share, the programs' share by kind, and with the real catches the faulty share.
6. The whole check starts when all places have passed their slot checks. At the end a look by entry at the
   assembled change. The result lands when every dealt look has answered.

## 7. The floor

On the path: zero, by D195. In lane work: v_r cannot go under the entry looks and first articles (0.1 to 1.5 a place
by the five jobs' entries, lowest where one entry serves many like places), because validation takes a reader
(notes 1.1) and a wrong entry is seen only at the ends (notes 2.1); t_r cannot go under the reading of what is
checked (notes 6.3). In faults: no number of looks of one kind takes the faults that pass under 0.29 of those that
reach the look; only a lower share of faulty changes does, which is D200's side and the writer's.

## 8. The gain through the formula

Made by `look.mjs`: the repaired formula's own band (1,500 draws a cell, every scenario on the same draws) with only
the look's terms changed. With the switch off the program returns formula-v2's cells exactly, and the brief's cells
(0.24, 0.58, 1.33, 0.81; 0.54, 1.35, 2.49, 2.00; 1.32, 3.05, 6.48, 4.18). All figures are estimates.

**Terms.** Lane seconds a place 47.7 to 51.4, of which looks 76 to 82 % [c]; after D195, D199 and D201: 17.2 to 20.9,
of which looks 41 to 50 %. One round of 1,000 places at 50 lanes and 16 slots: lanes 15.9 to 17.1 min become 5.7 to
7.0; slots 3.3 to 23.4 min unchanged; so the slots are the largest demand for three kinds of four, before and after.

**The cells** (speed-up, median (10th to 90th); kinds: like places, linked, need thought with quick checks, with slow
checks). "Sure part": D195 and D199, the 30 s look kept. "Witness": also D201, a look on every place. "Quarter":
the sure part with a look on a quarter of the places (D196 on evidence), no witness. "None": the term at zero.

| lanes/slots, places | look | like | linked | thought, quick | thought, slow |
|---|---|---|---|---|---|
| 16/4, 350 | baseline | 0.23 (0.16 to 0.32) | 0.49 (0.32 to 0.71) | 1.00 (0.64 to 1.56) | 0.68 (0.46 to 0.99) |
| | sure part | 0.23 | 0.50 | 1.06 (0.67 to 1.64) | 0.70 |
| | witness | 0.23 (0.16 to 0.33) | 0.50 (0.34 to 0.72) | 1.36 (0.84 to 2.17) | 0.70 (0.46 to 1.01) |
| 16/4, 1,000 | baseline | 0.23 (0.17 to 0.31) | 0.53 (0.38 to 0.74) | 1.15 (0.79 to 1.72) | 0.75 (0.53 to 1.06) |
| | sure part | 0.23 | 0.54 | 1.26 (0.86 to 1.88) | 0.75 |
| | witness | 0.23 (0.17 to 0.32) | 0.54 (0.38 to 0.75) | 1.68 (1.12 to 2.56) | 0.75 (0.53 to 1.07) |
| 16/4, 3,000 | baseline | 0.24 (0.18 to 0.35) | 0.58 (0.41 to 0.83) | 1.33 (0.92 to 2.02) | 0.81 (0.58 to 1.16) |
| | sure part | 0.25 | 0.58 | 1.48 (1.03 to 2.23) | 0.82 |
| | witness | 0.25 (0.18 to 0.35) | 0.58 (0.42 to 0.83) | 2.10 (1.46 to 3.19) | 0.82 (0.59 to 1.17) |
| | quarter | 0.25 | 0.58 | 2.11 (1.46 to 3.21) | 0.82 |
| | none | 0.25 | 0.58 | 2.51 (1.67 to 3.82) | 0.82 |
| 50/16, 350 | baseline | 0.37 (0.24 to 0.60) | 0.80 (0.50 to 1.39) | 1.40 (0.87 to 2.42) | 1.23 (0.79 to 2.04) |
| | sure part | 0.39 | 0.85 | 1.48 (0.92 to 2.56) | 1.27 |
| | witness | 0.39 (0.25 to 0.62) | 0.85 (0.54 to 1.43) | 1.64 (1.00 to 2.90) | 1.27 (0.81 to 2.09) |
| 50/16, 1,000 | baseline | 0.44 (0.29 to 0.66) | 1.05 (0.69 to 1.60) | 1.90 (1.22 to 2.95) | 1.60 (1.06 to 2.44) |
| | sure part | 0.45 | 1.09 | 2.02 (1.29 to 3.16) | 1.64 |
| | witness | 0.45 (0.30 to 0.68) | 1.09 (0.72 to 1.67) | 2.30 (1.45 to 3.78) | 1.64 (1.09 to 2.48) |
| 50/16, 3,000 | baseline | 0.54 (0.37 to 0.80) | 1.35 (0.93 to 2.03) | 2.49 (1.64 to 3.84) | 2.00 (1.38 to 2.99) |
| | sure part | 0.55 | 1.38 | 2.66 (1.76 to 4.15) | 2.02 |
| | witness | 0.55 (0.38 to 0.82) | 1.38 (0.95 to 2.07) | 3.22 (2.04 to 5.08) | 2.02 (1.39 to 3.03) |
| | quarter | 0.55 | 1.38 | 3.22 (2.04 to 5.08) | 2.02 |
| | none | 0.55 | 1.38 | 3.47 (2.19 to 5.62) | 2.02 |
| 50/16, 3,000, front and rounds out | baseline | 1.32 | 3.05 | 6.48 (4.28 to 9.67) | 4.18 |
| | witness | 1.36 | 3.08 | 13.52 (9.27 to 19.33) | 4.21 |
| 50/64, 3,000 (slots relieved) | baseline | 0.60 (0.40 to 0.90) | 1.60 (1.05 to 2.41) | 2.54 (1.67 to 3.83) | 2.51 (1.65 to 3.79) |
| | sure part | 0.65 | 1.73 | 2.73 | 2.69 |
| | witness | 0.78 (0.50 to 1.23) | 2.06 (1.32 to 3.26) | 3.26 (2.09 to 5.17) | 3.21 (2.06 to 5.06) |
| | none | 0.83 | 2.17 | 3.54 | 3.36 |

**Minutes on a one-hour and a six-hour job of the plain session** (kit's median minutes before and after; gained,
median (10th to 90th) of paired draws).

| kind, job | lanes/slots | before | sure part: gained | witness: after | witness: gained |
|---|---|---|---|---|---|
| like, 1 h (2,300 places) | 50/16 | 113 | 1.4 | 111 | 1.4 (0.8 to 7.2) |
| like, 6 h (14,300 places) | 50/16 | 492 | 1.8 | 485 | 1.8 (1.0 to 32) |
| linked, 1 h (822) | 50/16 | 62 | 2.7 | 59 | 2.7 (0.8 to 5.0) |
| linked, 6 h (5,108) | 50/16 | 231 | 2.6 | 228 | 2.6 (1.0 to 5.2) |
| thought, quick, 1 h (493) | 16/4 | 57 | 3.6 (2.5 to 5.4) | 41 | 15 (10 to 22) |
| thought, quick, 6 h (3,065) | 16/4 | 253 | 26 (17 to 38) | 158 | 90 (61 to 132) |
| thought, quick, 1 h | 50/16 | 37 | 1.9 (1.2 to 3.2) | 31 | 5.5 (3.7 to 8.2) |
| thought, quick, 6 h | 50/16 | 135 | 9.2 (6.2 to 13.5) | 104 | 30 (20 to 43) |
| thought, slow, 1 h and 6 h | 16/4, 50/16 | 84, 416; 43, 165 | 1.0 to 1.4 | | 1.0 to 1.4 |
| like, 1 h | 50/64 | 107 | 7.3 (4.8 to 10.6) | 84 | 23 (15 to 33) |
| like, 6 h | 50/64 | 444 | 40 (27 to 58) | 300 | 135 (91 to 196) |
| linked, 1 h | 50/64 | 56 | 4.3 (2.6 to 6.8) | 46 | 9.6 (6.4 to 14.7) |
| linked, 6 h | 50/64 | 201 | 17 (11 to 24) | 149 | 51 (33 to 73) |
| thought, slow, 1 h | 50/64 | 38 | 1.9 (1.2 to 3.3) | 33 | 5.4 (3.5 to 8.1) |
| thought, slow, 6 h | 50/64 | 136 | 9.2 (6.3 to 13.6) | 106 | 29 (20 to 44) |

So against the plain session's six hours, the kit of the baseline cells with this field's change alone stands at 158
min (16 lanes, 4 slots) and 104 min (50 lanes, 16 slots) on the one kind where lanes bind; elsewhere the look's
gain waits on the check slots.

## 9. What it costs elsewhere

- **Tries (v_w, v_c).** Unchanged while every place is looked at. Where a kind goes to the skip plan, about 3 fewer
  remakes in 100 places times the share not looked at. The trace adds output to every write [not computed; F5].
- **The share left (phi), rounds.** D195's undo happens inside the round. A place refused twice by looks leaves the
  loop as before. No effect on rounds is claimed.
- **Checks (B).** D200's checks add run time to the slots for the places they reach [not computed; F1]. Plants
  through the slot check: 57 checks a job.
- **Tokens.** As built the looks were 1.65 of 6.20 points [m]. By lane seconds a place the look's share falls from
  about four fifths to under a half; counted tokens a place by the formula's own tokens (about 13.6 K a request
  [fit]) fall by the 0.28 looks a place saved at 3,000 places, about 4 K a place; the witness check's tokens against
  the open look's are not known.
- **The seven measures.** Throughput and time: section 8. Efficiency and token count: as above. Token cost: not
  given in money. Quality: next point. Hallucinations: made-up names are caught by the checks of form, which are
  untouched; a look that cites text not given is void, and the trace's cited text is checked word for word by a
  program.
- **Nothing faulty handed back.** D195 and D199: no change (the same looks, later; the look's catch share is
  measured from 57 plants in place of 0.3 a place). D201: unknown direction until the plants measure the witness
  check; it is not used before. D196 to D198 with D200: these alone can let a fault through, by 0.71 of the faulty
  changes in the places not looked at, and are allowed only inside a kind's allowance. And a limit of the look
  itself that this field makes plain: at a faulty share of 2 %, a look on every one of 1,000 places still leaves
  about 5 faults [c]; the strength was measured on 5 hand-backs of 5 to 339 places with a judge that could not see
  quality on three of five jobs (the audit's T5).

## 10. What must be measured before this is believed

| | measurement | size | needs the pipeline | in the plan |
|---|---|---|---|---|
| 1 | The look's own time and spread, as an open question and as a witness check, on the same places | 200 places, two looks each: about 5 to 6 M tokens [estimate at 13.6 K a request] | no | C4 measures the open look; the witness arm is added; C1's logs would settle the as-built figure |
| 2 | The catch share of each form of look on the same planted faults (D201's condition) | 57 plants a form and kind; inside measurement 1 | no | added to C4 |
| 3 | The share of accepted changes that carry a fault, by kind of place and by entry (D196, D197) | 1,000 places graded by tests the writers did not see: 200 places tell 4 % from under 1 %, no finer | no | C4 gives the first 200; the rest is new, about 15 to 25 M tokens |
| 4 | Planted faults through the whole check with the job's own new tests (D194's line) | programs only, on the kept trees of the runs; machine hours | no | not planned |
| 5 | The checks written from the request: how many are right, how many sound places they refuse (D200) | 50 entries: about 1 M tokens and slot time | no | not planned |
| 6 | The undo: how often a rejection forces another place to be made again (D195) | counted in any run of a repaired build | yes | inside D1 |
| 7 | A look over several places at once: catch share against the number read (D196's alternative) | 57 plants at each of three sizes | no | not planned; only if he wants the grouped form weighed by test |
| 8 | The whole: the cells of section 8 | the plan's paired runs | yes | D1 |

## 11. What was read, what was not, and the limits

Read in full by this session: the texts listed in the notes' table of sources (two chapters and four lecture decks
of the testing textbook, the end-to-end paper, the acceptance-sampling pages of the statistics handbook, a course
note on quality control, three chapters of the Google engineering book, sections 1 and 5 to 7 of the survey of
certifying algorithms); the brief; the method rules; the results page; the audit; the formula hypothesis and its
repair, the stress report's sections 3 and 4 and the plan; the final design's architecture (parts 7 to 11) and its
decisions on the count of looks and the look by a model; her looks, report, needs, template, unit and blockers
files; the performance notes; the cost rule of the calibration notes; both gate learning files.

Not read or not had: the textbook's chapter on inspection (the full book is given against a request form, which was
not filled in); a source for the all-or-none rule (derived in the notes, 4.7); the literature on placing inspection
stations along a line (one survey refused the fetch); the notes on intervals; the positions design beyond what the
brief and the formula say of it; her run records, which are on her machine.

Limits. One table of 38 planted faults on one Go codebase carries the look's catch share, its false alarms and the
programs' share. The look's time is a remainder of a fit. Every gain is the formula's, on a design that has never
run. The share of faulty changes, on which the worth of any look turns, is unknown; the measured bound is loose
(no fault seen in about 138 looked-at places of one job with a judge that could see: under about 7 % before the
look [mine]). The design is general in form: it names no job of the five as its reason and uses their counts only
as sizes.

DONE
