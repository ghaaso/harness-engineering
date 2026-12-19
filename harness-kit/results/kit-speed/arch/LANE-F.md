# Lane F: how chemical synthesis and chemical plants get parallel work done, and done right

Field session F of the kit's research and architecture round (brief `briefs/KIT-ARCH-LANE-EF.md`, part F; common brief
`briefs/KIT-ARCH-COMMON.md`, section 6 governs). Written by the session that did the reading (session 5715c00e, on
Fable; an earlier session F was stopped before it wrote anything and left eight fetched texts, which were read here).
Teaching material only; no paper was opened. Nothing here was run, simulated or built. The subject is synthesis
planning and process design themselves, at the level of their logic: no laboratory procedure, reagent or condition is
written about, and none is needed for the kit.

How to read this file: section 0 lists the teaching texts the design session must read itself; section 1 holds what
governs, each principle in the field's own terms with its place in the text, what it can and cannot do, what it rules
out or forces for a coding job, and the assumption that fails for model sessions; section 2 the pipelines where one
unit covers another; section 3 the mapping table; section 4 candidate nodes; section 5 where the field stops; 6 not
read; 7 the ledger. Figures from the texts are properties of mechanisms (yields, cycle times), not results. "Counted"
means a count of the owner's past transcripts (`units/kit-speed/MEASUREMENTS.md`): an estimate, never a test.
A line marked [general knowledge] was not read in this session and carries no weight.

## 0. Teaching texts the design session must read itself

All under `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\F\`, one folder per source, the text
file beside the original; addresses and bytes in `F\MANIFEST.md`. The first six are the ones to read; they are short.

| short name | what it is | folder and text | read here |
|---|---|---|---|
| DK | Douglas and Kirkwood, "Design education in chemical engineering, part 2", Chemical Engineering Education 1989: the hierarchical decision procedure for inventing a process, by its author | `cee-douglas/douglas-cee.txt` | all |
| PM | Manca, Politecnico di Milano, Process Systems Engineering, lesson 2 "Conceptual design" (43 slides): the same hierarchy with its decisions, guidelines and stop rule | `polimi-conceptual/L2.txt` | all |
| UB | Viguri and Cifrian, University of Cantabria open course, Chemical Process Design, topic 9 "Design and scheduling of batch processes" | `unican-batch/topic9.txt` | all |
| SK | Skogestad (NTNU), economic plantwide control course, part 3: where the production rate is set, inventory control, the regulatory layer, the eleven rules | `skogestad-plantwide/course3.txt` | all the extracted text (figure-only slides did not come through) |
| L8, L7, L1 | Findlay, University of Lethbridge, CHEM 4000 notes 8 "Ranking of synthesis plans", 7 "Protecting groups", 1 "Introduction to retrosynthetic analysis" | `lethbridge-chem4000/notes08...txt`, `notes07...`, `notes01.txt` | all three (structure drawings do not come through as text) |
| C | Corey, Nobel lecture 1990, "The logic of chemical synthesis": the method's founder on planning backwards and on the strategies that keep the plan tree small | `corey-nobel/corey-lecture.txt` | to the end of "Multistep synthesis: general" (lines 1 to 545); the worked example after it not read |
| IC2 | Armstrong and Craig, Imperial College, Synthetic Strategy lecture 2: the disconnection approach, "where should I disconnect", "how do I recognise a good disconnection" | `imperial-disconn/lec2.txt` | all |
| UCD | UC Davis CHEM 231A (LibreTexts), chapter 8 "Synthetic efficiency": linear against convergent, the stipulation on convergent routes | `ucdavis-231a/08.txt` (lines 122 to 149) | all (short) |
| HMC | Harvey Mudd E82, "Recycle and bypass" (21 slides): recycle, purge, what recycle buys and costs | `hmc-recycle/recycle.txt` | all the text (the balance equations are pictures) |
| M2, M23 | Fogler's course at Michigan, ChE 344, lecture 2 (reactor sizing, reactors in series) and lecture 23 (quasi-equilibrium, rate-determining step, catalyst sites) | `fogler/lec2.txt`, `fogler/lec23-rds.txt` | both, all |
| W1, W2, W3 | Woolf (Michigan), Chemical Process Dynamics and Controls, 11.1 feedback, 11.2 feed-forward, 11.3 cascade | `woolf-control/11-01.txt` to `11-03.txt` | the main sections of each; worked examples and the ends not read |
| KU, UO | Kubinyi, "Combinatorial chemistry technology" (deck); a medicinal chemistry lecture 7, "Combinatorial and parallel synthesis" | `uwec-combichem/dd-09.txt`, `uomus-combichem/lecture.txt` | both, all |
| WSP, WOP | Wikipedia, "Split and pool synthesis" (to the encoded-library section) and "One-pot synthesis" (lead) | `wiki-splitpool/page.txt`, `wiki-onepot/page.txt` | as stated; encyclopedia entries, used for arithmetic and a definition only |

One line each, changed no principle: L4 (building blocks: start from what already exists when the target shows it),
L5 (reaction-level), LS (Seider, batch process synthesis lecture: a worked product example), BU (Buffalo course page
on the rate-determining step: the page only, its reading not fetched).

## 1. What governs: principles and limits, each with what it forces for a coding job

The brief's five questions, answered from the texts first:
- **How many places can work start at once, and what must exist for that to be safe?** As many as the plan tree has
  leaves. What must exist first is the set of joins: every bond that will be formed later, each with a known way of
  forming it (F1, F2). In a plant, units side by side help only at the stage that limits (F15).
- **What sets the time of the whole when parts are made side by side?** The longest chain of dependent steps, not the
  number of steps (F3); in a plant the slowest stage divided by its parallel units (F15); in a mechanism the slow step,
  and adding work to occupied sites adds nothing (F9). And the hand-over between steps, which is why steps are run
  without one where they depend on each other (F6).
- **Where is accuracy bought, and at what price?** Not in the unit that makes: in the unit behind it that sorts
  (F11). The price is the loop's flow (one over the pass fraction), a work-up per isolation (F6), two steps per
  protected site (F5), or excess input where sorting is impossible (F7).
- **When is a faulty product repaired and when thrown away?** The field hardly repairs. It sorts, sends back what did
  not react (it is unchanged), removes what reacted wrongly, and bleeds off what can never react (F11, F12). A late
  intermediate that fails takes every step inside it along, so risk is taken early and each step has a second route (F4).
- **What keeps parallel work from interfering?** Physical separation with identity by position (F8); order of steps
  first, selectivity second, protection last (F5); in a plant, one place that sets the rate with every stock
  controlled outward from it (F13), and fast local loops under slow ones (F14).

In one list:
1. A synthesis is planned backwards from the target, as a tree, with no starting point assumed; the plan is the set of joins, not the details of the pieces (F1).
2. The place to cut is chosen by the join that will remake it and by balance: a cut that leaves one side as hard as the whole is no cut (F2).
3. Yield and time follow the longest linear sequence; the number of steps does not fall, the depth does; fragments must be exact before they are joined (F3).
4. Keep intermediates simple until late, take the risky step early on cheap material, hold a second route for every step (F4).
5. Interference inside one object is met by the order of steps, then by selectivity, and only then by protection, which costs two steps a site and is designed after the whole plan (F5).
6. The work-up between steps costs more than the steps; dependent steps are run in one pot with no isolation, and pay for it with no checkpoint between them (F6).
7. On a support, each step is driven to completion by excess, and purification becomes one generic wash; leftovers are removed by capture, not by judgment (F7).
8. One operation applied to many substrates gives a product of results for a sum of operations; identity is kept by position or by a tag built alongside (F8).
9. Where one step is much the slowest, everything before it waits and nothing after it matters; a catalyst's rate is per site and saturates (F9).
10. A process is invented level by level, coarse first, each finer level a black box to the one above, with a value that can only fall and a stop as soon as it is too low (F10).
11. No unit is asked to be complete: a reactor run where it is selective, a separator behind it, a recycle of what did not react (F11).
12. Whatever enters a loop and has no exit accumulates: every recycle needs a purge (F12).
13. A recycle loop near capacity snowballs: fix a flow inside the loop, set the production rate at the bottleneck, control every stock outward from that point (F13).
14. Control is layered: a fast local loop under a slow one; feedback corrects any error but only after it; feed-forward acts before it and is only as good as its model (F14).
15. In batch work the cycle time is the slowest stage over its parallel units; storage between stages lets each run at its own pace; short neighbours are merged; small production stays in one vessel (F15).
16. Separations are ordered: plentiful and easy first, difficult last on the least material, as few as possible inside a loop; the feed is cleaned only of what poisons (F16).

### F1. A synthesis is planned backwards from the target, as a tree, with no starting point assumed; the plan is the set of joins

**In the field's terms.** Before this method, planning "was strongly dependent on an assumed starting point"; the
method deconstructs the target "so as to convert that target structure to simpler precursor structures, without any
assumptions with regard to starting materials. Each of the precursors so generated is then examined in the same way,
and the process is repeated until simple or commercially available structures result" (C, "Retrosynthetic analysis").
The result is "a tree of intermediates"; because "a high degree of branching is possible at each node", strategies are
needed "to avoid explosive branching and the proliferation of useless pathways", and "the greater the number of
strategies which are used in parallel to develop a line of analysis, the easier the analysis and the simpler the
emerging synthetic plan" (C). One disconnection "gives two smaller targets rather than one large one"; the plan's
product is a **bond-set**, "a set of the bonds which will be formed via reactions in the forward synthesis", and it
deliberately leaves detail open: "specific leaving groups, etc. are not necessarily identified since there may be a
number of possibilities" (L1 pp. 3 to 7). The stop rule: pieces "so simple that [they are] recognisable either as a
commercially available chemical feedstock, or something whose synthesis is straightforward and/or well-established"
(IC2 p. 2). "There is rarely (if ever) such thing as a 'best' retrosynthesis" (L1 p. 4).

**Can.** Turn one target into independent smaller targets, recursively, before any material is touched. Everything
below a cut can then be made by different hands at once, because the only thing the two sides share is the join.
**Cannot.** Plan without knowing the target exactly, or without a stock of known joining reactions: "the chemist has
to be reasonably sure that a reaction exists to perform the corresponding connection in the forward direction" (L1
p. 4). Where no known reaction makes a join, the method stops and new chemistry has to be invented (C, strategy 6).

**Forces or rules out for a coding job.**
- The earlier model of a job (a front, then one piece per file) plans forwards from where the lead happens to start,
  and names pieces. The field's plan names **joins**: the places where separately made parts will meet, each with the
  way it will be made to fit. A piece is whatever lies between joins; it need not be a file.
- Work can be handed out at a cut as soon as that cut's join is fixed, not when the whole plan is done: the two sides
  of a fixed join are independent by construction. This is a rule for starting pieces during the front.
- The stop rule gives the piece size: cut until a piece is "available" (already in the codebase or a library) or
  "straightforward" (one session writes it in one go). Counted: a writing turn is a median 34 s and 5.7 K output
  tokens (count 13); whether a lead can cut that fine is not counted (state file, assumption 4).
- **Fails for sessions:** the target is drawn in full before planning, and the joins come from a catalogue with known
  scope. A coding job's target is partly found while working, and whether two parts written apart will fit is known
  only if the join is written down exactly (signature, schema, a test). So F1 carries over **changed**: it applies
  from the moment the shape of the finished change is fixed, and each join must be made exact before its sides start.

### F2. The place to cut is chosen by the join that will remake it and by balance

**In the field's terms.** "Where should I choose to disconnect? ... immediately adjacent to, or very close to
functional groups ... given that functionality almost invariably arises from the forward reaction." "A good
disconnection visibly simplifies the target molecule. Otherwise, the synthesis challenge doesn't get any easier": the
bad example leaves one fragment of a "similar level of complexity as that of target molecule" (IC2 p. 2). The choice
of bond-set is "dictated by four considerations: functional groups, skeletal structure, available building blocks,
expertise in particular reactions" (L1 p. 8). For efficiency, "break target molecules into precursors of roughly the
same size and complexity. In this way we can cut down the longest linear sequence" (UCD, "Convergent synthesis").
The strongest cuts are worth extra steps to enable: a powerfully simplifying transform "may justify the use of a
number of non-simplifying transforms" to set it up (C).

**Can.** Say where a cut is good before anything is made: where a reliable join exists, and where both sides come out
much simpler than the whole. **Cannot.** Promise that balanced cuts exist; some targets have a core that resists
(C: "substructural units ... which represent major obstacles").

**Forces or rules out.** A split into files is a cut chosen by where the text happens to be stored. The field would
ask of every cut: what is the join, is it of a kind known to work, and is the larger side clearly smaller than the
whole? Counted: the largest piece is 2.1 times the mean piece and holds 21 % of the work after the front (count 15,
item 5): the cuts being made are not balanced, and a job cannot finish before its largest piece. A cut that leaves the
largest side nearly whole should be refused and the large side cut again first. **Fails for sessions:** "simpler" is
visible on a drawn structure; the size of a piece of code to be written is not visible before it is written (the
pass criterion's own note: "a piece's time is not known before one has finished"). So balance has to be estimated from
what can be seen (number of edit sites, callers, tests touched): count first whether any such estimate predicts piece
time.

### F3. Yield and time follow the longest linear sequence; the number of steps does not fall, the depth does; fragments must be exact before the join

**In the field's terms.** "The overall yield of a linear sequence of steps quickly drops off": 10 steps at 70 % a
step give 2.8 %; made convergent, "there are still 10 overall steps in the synthesis, but our longest linear sequence
is only 6 steps" and the yield is 12 % (UCD). An eight-part target at 80 % a step: linear, seven joins in a row,
0.80^7 = 21 %; fully convergent, three levels of pairwise joins, 0.80^3 = 51 %; "convergent syntheses also tend to
keep the complexity of synthetic intermediates low until late" (L8 pp. 6 to 7). The stipulation: if the two fragments
are not each exactly one thing, the join gives "a statistical distribution" of products; "convergent routes ... require
that each intermediate in the synthetic pathway be either achiral or optically pure" (UCD, "Stipulations").

**Can.** Cut the depth of dependent steps from n - 1 to about log2 n for n parts, by pairwise joins in a tree, with
the joins of one level made side by side. Loss and delay then compound over the depth, not over the count.
**Cannot.** Reduce the total work; and it multiplies any ambiguity left in the fragments: two fragments each with two
possible forms give four products at the join. The join in ordinary synthesis is between two partners; joining many
at once in one step exists only as special reactions (KU: multicomponent reactions).

**Forces or rules out.**
- The present design joins all pieces in one step at the end. The field's form is a **tree of pairwise joins, each
  checked, the joins of one level running at once**. One n-way join that fails can have its cause in any of
  n(n - 1)/2 pairs; a failed pairwise join names its pair.
- Each fragment is made exact (it passes its own check against the join's written form) before it is joined; the
  check belongs before the join, not after the last one.
- The price is depth: log2 n rounds of joining, each with its own check. Counted: one full suite run is a median
  7.7 s against a final check of 20.6 s (count 12); after the last helper returns the lead works a median 95 s and
  4 turns (count 15, item 4). Not counted: how often the single end join fails, and how long finding the faulty pair
  takes; that decides whether a tree pays.
- **Fails for sessions:** yield is a fraction of a large number of molecules, so a 20 % loss is a 20 % loss. A job
  has one copy of each piece: a failed step is a whole redo of that step. The arithmetic carries over as probabilities
  of redo along a chain, not as fractions (the redo figures held, 9.6 % at 0.52 of a piece, are proxies).

### F4. Keep intermediates simple until late, take the risky step early on cheap material, hold a second route for every step

**In the field's terms.** An ideal plan is "Short ... Straightforward ... Simple. Keep the complexity of intermediates
low until late in the synthesis ... even simple reactions tend to give lower yields when the reactants have complex
structures ... Robust. If one reaction doesn't work as planned, there is a 'plan B' for that step ... Convergent"
(L8 p. 5). The design procedure for plants says the same from the other side: a "depth-first, least-commitment
strategy that attempts to complete a base-case design before we consider any alternatives, because we might encounter
some decision at a later stage ... that will make all of the process alternatives unprofitable" (DK p. 122).

**Can.** Put the loss where it is cheapest. **Cannot.** Remove the uncertain step; it only moves it.

**Forces or rules out.** Errors found late (cap 3) are partly an ordering fault. The uncertain part of a job (the
piece whose approach is in doubt, the join nobody has seen work) is done first and small, before other pieces are
built against it; operations on the large assembled change are kept few and simple. A second route per step is the
field's version of a spare (lane E's spare start places): named in the plan, started only on failure.
**Fails for sessions:** nothing chemistry-specific; what is missing is knowing which step is the risky one before it
is tried. Not counted.

### F5. Interference inside one object: order first, selectivity second, protection last; protection costs two steps a site and is designed after the whole plan

**In the field's terms.** "Protecting groups: a necessary evil?" "The worst case scenario is that every protecting
group adds two steps to the synthesis, one to attach it and one to remove it." The text's largest example used 42
protecting groups of 8 types and added almost 50 steps; had each been removed separately it would have been 84. The
saving came from two rules: "use the same protecting group in multiple places", and "use groups that can be cleaved
using the same reaction conditions". Before protecting at all: "if you can simply do the reactions in a different
order and get the same result, that's better ... So is choosing a reaction that will selectively affect one group
while leaving the other untouched." And the order of design: "develop a full retrosynthesis before planning exactly
which protecting groups to use"; to choose one you must know what it protects, "what reactions the protecting group
must survive" and "what functional groups will be present when you deprotect". Groups are classed by what removes
them, so that one can be taken off while another stays (L7 pp. 2 to 6).

**Can.** Let a step act on one site of an object that has several sites it would otherwise touch. Different classes
removed by different conditions let sites be opened one at a time in any order. **Cannot.** Come free: two steps a
site; and it cannot be chosen before the plan is known.

**Forces or rules out.**
- A lock or claim per file, taken and released by each worker, is the worst case the text names: two steps a site,
  each handled separately. The field's order is: (1) order the work so the clash does not arise, (2) give the worker
  a tool that can only touch its own site (its own copy of the tree, an edit confined to a region), (3) only then a
  guard, and then **one kind of guard on many sites, put on once and lifted in one step** (all shared interfaces
  frozen at the plan and released at the join).
- A fragment's join site is carried masked through its own steps and opened only at the join. For code: a part is
  built against a stand-in for the other side (a stub, a written contract), and the stand-in is removed at the join.
  That is two steps per join, so the number of kinds of stand-in is kept small.
- **Fails for sessions:** a protecting group's stability is a known property. Whether a session leaves a guarded
  place alone is enforced only by a hook or a tool, seen working once here (record r57-0105). And chemistry's object
  is acted on by one step at a time; a shared file with two writers at once has no counterpart, which is why the
  field's answer is separate vessels (F8), not finer protection.

### F6. The work-up between steps costs more than the steps; dependent steps are run in one pot

**In the field's terms.** A conventional step ends with a work-up of five operations: wash, separate and wash again,
dry, filter and evaporate, purify (UO p. 5). A one-pot synthesis subjects a reactant "to successive chemical reactions
in just one reactor ... avoiding a lengthy separation process and purification of the intermediate chemical compounds
can save time and resources while increasing chemical yield"; with reagents added one at a time and no work-up it is
"telescoping" (WOP). The limiting ideal, "a one-pot reaction in which all starting materials are mixed, leading
directly to the final product", is "not realistic for a chemical synthesis"; the workable goal is "forming more than
one skeletal bond in a single step" (L8 pp. 3 to 5). Batch plants state the same as a rule of thumb: "Merge adjacent
tasks whose sum of processing times does not exceed the cycle time" (UB section 6).

**Can.** Remove the fixed cost between consecutive dependent steps. **Cannot.** Be used where the steps' conditions
clash; and there is no checkpoint inside the pot, so whatever an early step got wrong is carried to the end of the
run (the texts read state the gain; this limit is my reading of why the ideal is called unrealistic).

**Forces or rules out.**
- The hand-over is the coding job's work-up. Counted: a fresh helper takes a median 209 s and 13 model turns to its
  first write, and 65 % of its active life is before that write; a thread already at work reaches its next new file
  in 44 to 60 s (count 13); after a helper returns, the lead's next message comes at a median 83 s (count 15).
- So: **split only at joins between independent branches; along a chain of dependent steps keep one worker and hand
  nothing over.** A fresh worker per dependent step is isolation after every step. Short neighbouring pieces go to
  one worker up to the cycle time (F15). Lane E's processivity principle says the same from the cell.
- What must stand behind it: a check at the end of each telescoped run (F11), since none exists inside.
- **Fails for sessions:** a pot does not fill up; a session's window does, and its turns slow as it grows (count 14,
  item 5: 1.3 s a turn under 100 K of context, 2.6 s over 200 K). The length of a telescoped run is bounded by the
  window, which chemistry has no word for.

### F7. On a support, each step is driven to completion by excess, and purification becomes one generic wash

**In the field's terms.** With the growing product bound to an insoluble support, "excess reagents or unbound
by-products from each reaction can be easily removed by washing"; "large excesses of reagents can be used to drive
the reactions to completion (greater than 99 %)"; "intermediates in a reaction sequence are bound to the bead and do
not need to be purified"; "automation is possible". It needs a support "inert to the synthetic conditions", a link
"stable to the reaction conditions used", "a means of cleaving the product", and protection for what is not involved
(UO pp. 2 to 4). The same idea without binding the product: after a step run with excess, add a bound **scavenger**
that takes up the leftover input or the side product and filter it off; or **capture** the wanted product on a
support, wash everything else away, and release it ("catch and release") (KU, "Polymeric scavengers", "Resin capture
strategy"). Why completion matters: steps in a row multiply (0.95^100 is about 0.006; UCD table), and on a support
nothing can be purified between steps.

**Can.** Replace a work-up that depends on what was made by one mechanical operation that is the same for every
step and every product; that sameness is what made automation and many syntheses side by side possible (UO p. 5: 24
reactions with 24 work-ups at once). **Cannot.** Remove a near-miss that is bound like the product: the wash only
removes what is unbound. So the accuracy has to be bought inside the step, by excess.

**Forces or rules out.**
- After every step, one fixed, mechanical clean-up and filter that does not depend on what the step did and needs no
  model turn: format, automatic fixes, build or type check, the piece's tests; what fails the filter is not
  diagnosed there, it is sent back (F11). Every piece arrives in the same frame so the same script fits all.
- "Excess" for sessions is spending more than one attempt's worth on a small step whose failure would travel:
  the stronger model, or two attempts with the first that passes the filter kept. The owner's speed-first ruling
  takes tokens out of the pass rule, so excess is allowed in this round.
- **Fails for sessions:** excess reagent does not harm a bound product. Two sessions on one text do harm each other,
  so excess must be selection among separate attempts, never two writers on one copy. And the wash works because
  bound and unbound are physically different; a code filter is only as sharp as the checks a codebase has. A codebase
  with no tests gives the wash little to hold on to: the support would have to be brought by the kit (build, types,
  a contract written with the plan). Not counted how many of the owner's jobs had a usable check per piece.

### F8. One operation applied to many substrates: a sum of operations, a product of results; identity by position or by tag

**In the field's terms.** Parallel synthesis: "a reaction is carried out in a series of wells such that each well
contains a single product ... quality rather than quantity"; a chemist who makes one or two compounds a week makes a
dozen or more (UO p. 4). Combinatorial: 50 x 20 inputs give 1,000 products (KU). Split and pool: divide the support
into portions, couple one building block to each, pool and mix, repeat; with k blocks in each of n rounds the products
number k^n while "the number of the required couplings increases only linearly"; 3.2 million products take 100
couplings, against 16 million done one by one. "The explanation ... is the use of mixtures in the synthetic steps": one
coupling applied to a mixture of n compounds makes n new ones. The price: on each bead one compound forms, but "its
structure is not known", so an **encoding tag** is built alongside, which must be compatible with the synthesis,
separable, and quick to read (WSP; UO p. 7). Mixtures are tested whole: "a negative result for a mixture of 100
compounds saves the effort of synthesizing, purifying, and identifying each" (UO p. 6). Coupling with a mixture of
blocks instead of splitting gives unequal amounts, because blocks differ in reactivity (WSP).

**Can.** Make results grow as a product while operations grow as a sum, whenever the same operation is valid on
every member of a set. Keep parallel products apart with no coordination: the vessel is the identity.
**Cannot.** Tell what is in a pooled mixture without a tag; and a mixture cannot be used where each member needs its
own next step.

**Forces or rules out.**
- Position as identity is the field's answer to interference: one piece, one isolated place (its own copy of the
  tree), named by the place. No lock is needed inside it.
- Sum, not product: a change that is the same transformation at many sites (a rename, a new argument at every call,
  a moved import) is one written operation applied to all sites by script, not one session per file. Counted: shell
  that writes a file is already 10.2 % of job time (count 15, item 2), so sessions do this now; not counted: what
  share of written files in a job are the same edit repeated.
- Pooled testing with labels: several pieces through one test run, each carrying a label so a failure is assigned
  to its piece (the record book already holds group testing, c1-0311; lane E's label principle adds the distance
  rule).
- **Dropped as an analogy:** the mixture itself. A codebase cannot hold many variants in one pot; split and pool has
  no session-level action beyond the three above.

### F9. Where one step is much the slowest, everything before it waits and nothing after it matters; a catalyst's rate is per site and saturates

**In the field's terms.** A rate-determining step exists "when a particular forward and backward rate is much slower
than other steps. Steps before [it] are [at quasi-equilibrium], steps after are irrelevant"; pictured as a reservoir
with hold-up before a narrow outlet (M23). It is the most drastic of three nested approximations, valid only when
one step is far slower (M23: "more drastic approx. ... moving in"). A catalyst works through a fixed number of sites,
"either empty or filled"; its worth is counted per site (turnover frequency), and the rate law has the saturating
form rate = v_max C / (K + C): once the sites are full, more reactant adds nothing; an inhibitor is something else
sitting on the sites (M23).

**Can.** Say where effort changes the rate and where it cannot. **Cannot.** Hold when two steps are of similar
speed; then control is shared (lane E's metabolic control principle is the fuller statement, and the two agree: a
single slow step is the special case).

**Forces or rules out.** The lead in the present design is a catalyst with one site: every piece is named by it,
handed out by it and taken in by it. Counted: the lead's next message after a helper returns comes at 83 s though
its own model time is 3.9 s (count 15, item 4): the site is occupied, waiting. Past that point more helpers add
nothing: the rate is zero order in helpers. The field's two remedies are more sites (several leads, each over a
branch of the plan tree) and a higher turnover per site (hand-out and taking-in done by script, not by a model
turn). **Fails for sessions:** rate laws describe a steady stream of very many events. They fit the long jobs with
many pieces (over 98 minutes: 55 % of all hours, a median 13 to 51 files); a three-file job is one event.

### F10. A process is invented level by level, coarse first, each finer level a black box to the one above, with a value that can only fall and an early stop

**In the field's terms.** Invention of a process is "large, open-ended"; there are 10^4 to 10^9 alternatives (PM
L2-4). The procedure is a hierarchy: 0 input information, 1 batch against continuous, 2 input-output structure,
3 recycle structure, 4 separation system, 5 energy integration, 6 detailed alternatives; "we develop an initial
solution that considers both the starting point and the final goal, but not the details of how we achieve that goal.
Then, we improve the solution by considering the next most important set of details" (DK pp. 120 to 122). A level
may be hidden in a black box exactly when its inside does not touch the rest: the distillation train can be boxed
because "the details will have no effect on the equipment remaining"; heat integration has "a weak coupling" to the
rest "and we may need to backtrack" (DK p. 121). Within a level the decisions are "precedence ordered, so that the
problem of conflicting subgoals is avoided"; heuristics fix structure, calculation fixes sizes. After each level the
economic potential is computed; it "decreases monotonously" as cost is added, and "as soon as an economic potential
assumes a value that is no more economically feasible, any further investigation would only worsen [it] and
therefore should be avoided" (PM L2-22). Raw materials are 33 to 85 % of cost, so the coarsest picture already
decides most (DK p. 122). "The higher the design detail is, the more the working field narrows" (PM L2-21).

**Can.** Reach a workable whole fast, stop a hopeless one at the first level that shows it, and show which parts'
insides are independent. **Cannot.** Find the best design; it finds a base case and lists backtracking points. Its
boxes are safe only where independence is known (for ideal mixtures it is known from physics).

**Forces or rules out.**
- The lead's front is not one serial block. Its coarse levels are serial (what goes in and out of the change, which
  boxes exist and what crosses their borders). **As soon as a box's border is fixed its inside can be given away**,
  while the lead goes on to the next box. Counted: the front is 12 % of job time but 38 % of the present design's
  limit (ceiling table); a helper already ran before the lead's first write in only 10.5 % of jobs (count 15).
- A bound that only falls: at each level an upper limit on the speed-up is known from what is fixed so far (one box:
  none). If it is too low, planning for parallel work stops there. This is the field's form of the kit's gate, and
  it costs only the levels already done.
- Weak couplings are a level of their own, done last: the things that touch every box (shared types, a registry,
  the build files) are not given to the piece workers; one worker does them after the boxes. The record book reached
  the same from the other side (w1-0403).
- **Fails for sessions:** independence of a box's inside is assumed, not known: code has hidden couplings (shared
  state, configuration, the build). So the border has to be checked, and backtracking has a real price, since
  planning is paid in the same currency as doing (section 5).

### F11. No unit is asked to be complete: a reactor run where it is selective, a separator behind it, a recycle of what did not react

**In the field's terms.** "No reactors go to completion. No separators have perfect separation. Wasted reagents are
wasted money. Recycle (like feedback) can improve performance." A reactor converting 10 % per pass, with a separator
and recycle, reaches an overall 95.7 %; "What did it cost?" (HMC slides 2 and 9): every unit in the loop carries
about ten times the fresh feed. "The unreacted reactants have to be separated, recovered and recycled"; conversion
per pass is a design variable, set where reactor cost, selectivity and the cost of the loop balance, and the range in
which the process pays narrows at every level as the separation is added (PM L2-8, L2-13; DK figures 9 and 12).
A by-product formed by a reversible reaction can be recycled until it stands at its equilibrium level, after which
no more of it is made (PM L2-10). A flash (a cheap, coarse split) in front of a column makes the column much smaller
(PM L2-29).

**Can.** Get a nearly complete result from a unit that is far from complete, by putting the demand for accuracy on
the sorter behind it. The maker is run where it does only the right thing; the sorter needs only to tell done from
not done. **Cannot.** Come free: the loop's flow is the fresh feed divided by the fraction that passes, and every
unit in the loop is sized for it.

**Forces or rules out.**
- **A sorter directly behind every writer**, and a way back for only the part that did not pass, to the same worker
  while it still holds the context. The present design has one sorter, at the end. With a pass fraction p per attempt
  the loop carries 1/p times the work; at the redo proxy of 9.6 % that is about 1.11: a cheap loop, if the sorter is
  cheap and close.
- The writer is not asked to finish everything in one pass; it is asked not to do wrong things. A piece that returns
  "these three sites done and passing, these two not" is a normal reactor outlet.
- A cheap coarse sorter first (does it parse, does it build), so the dear one (tests) sees less (F16).
- **Fails for sessions:** unreacted feed is unchanged and can go straight back. A failed attempt is not unchanged:
  it leaves partial edits. So the sorter must also revert what failed or pass on what was wrong, which a separator
  does not have to do. And "selective but incomplete" assumes the maker's errors are omissions; a session's errors
  include wrong work that passes a weak sorter (lane E's layers of independent checks cover that side).

### F12. Whatever enters a loop and has no exit accumulates: every recycle needs a purge

**In the field's terms.** "It is necessary to provide a purge before recycling, in order to avoid the accumulation
of components that could affect the correct operation of the plant" (PM L2-8). The purge is "used with recycle when
the separator has a split fraction of 0 on a trace species. Less expensive than an additional separator" (HMC slide
12). It loses some good material with the bad, so its size is a design variable (DK, level 2). The control course
gives the general rule: every component's stock must be "self-regulated by flows out of the system or by removal by
reactions", otherwise it has to be controlled (SK rule 7).

**Can.** Keep a loop stable against what it cannot convert, with no knowledge of what that is beyond "it is still
here". **Cannot.** Avoid loss: what leaves by the purge includes work that might have been saved.

**Forces or rules out.** Every retry loop has an exit for what it cannot convert: a part that has failed its check
a set number of passes leaves the loop by another path (the lead, another model, the person), and the number of
passes is computed from the pass fraction, not chosen. A session's own window is such a loop: failed attempts are the
inert that builds up in it; the purge is a fresh session with a short hand-over. **Fails for sessions:** nothing
field-specific; it is a conservation argument and carries over whole. What a plant knows and a kit does not is which
species is the inert: for sessions it shows only by repeated failure.

### F13. A recycle loop near capacity snowballs: fix a flow inside the loop, set the production rate at the bottleneck, control every stock outward from that point

**In the field's terms.** Where the production rate is set is a "very important decision that determines the
structure of the rest of the inventory control system"; "traditionally: at the feed. For maximum production: at the
bottleneck", the bottleneck being "the last constraint to become active as we increase throughput". Stocks upstream
of that point are then controlled against the flow (each unit pulls from the one before), downstream with it: the
control "radiates" from the point. It can stay at the feed "if the surge volume before the bottleneck is large".
For plants with recycle: "locate [it] inside the recycle loop", to avoid "overfeeding", because near the throughput
limit a small rise in feed gives a large rise in the recycle flow ("snowballing ... the dynamic consequence of
operating close to a bottleneck which is within a recycle system"); the older form of the rule is "fix a flow in
every recycle loop". "Think carefully about where to place it. Difficult to undo later" (SK slides 3 to 9, 29, 30;
rules 4 to 6).

**Can.** Run at the limit without piling work up before the slow place or starving it. **Cannot.** Be placed before
the bottleneck is known; and a setter that itself hits its limit has to be moved.

**Forces or rules out.**
- The present design sets the rate at the feed: the lead hands pieces out as it names them. If the slow place is the
  check or the lead's taking-in, finished pieces pile up before it, go stale against each other, and come back as
  redo, which loads the slow place further: the snowball. The field's form: **the slow place pulls**; new pieces
  start as it frees up, with a small buffer of finished work in front of it.
- Fix a flow in the redo loop: a set number of parts in redo at once; fresh starts take up the variation.
- The record book's worker count for one check (c1-0300) is the same balance from queueing; the field adds the
  loop and the rule that the place is chosen per job, once, from which limit binds (the front for short jobs, the
  check or the session limit for long ones).
- **Fails for sessions:** steady flow of many like units. A median job has three files. It applies to the long jobs.

### F14. Control is layered: a fast local loop under a slow one; feedback corrects any error but only after it; feed-forward acts before it and is only as good as its model

**In the field's terms.** Feedback measures the output, compares it with the target and corrects; it needs no model
of the cause (W1). Feed-forward measures a disturbance upstream and corrects "before the controlled variable
deviates"; it needs the governing equations, real systems are not ideal, and the correction factor "often must be
determined by trial" (W2). Cascade: "the output of the primary controller determines the set point for the secondary
controller"; the inner loop is the one "prone to higher frequency variation" and removes local upsets before the
outer variable feels them (W3). The regulatory layer is simple local controllers that stop drift and "make [the]
control problem easy as seen from [the] layer above"; layers must be separated in speed "by a factor 5 or more";
pairings follow "pair close: the response should be fast, large and in one direction. Avoid dead time". Of what to
hold: the active constraints, and "the purity constraint of the valuable product is always active"; "never try to
control the cost function" itself (SK slides 75 to 94, rules 1, 3, 9).

**Forces or rules out.** The check nearest in time and place to a writer's edit is the inner loop (run by the tool
on the write, answering in seconds); the whole-job check is the outer loop and should see only what no inner loop
can (faults between pieces). The present design's only error signal has the longest dead time there is. Feed-forward
is what is known before the write (who calls this, which tests cover it: lane C's field): it prevents an error
before any check, is wrong where its map is wrong, and so never stands without the feedback check behind it. Steer
by what is at its limit (the check slot, the session limit, the lead), not by the job's time. **Fails for sessions:**
these are general control ideas; the field's own part is the layering by speed. The factor-five separation is a rule
for continuous loops and is not shown to mean anything for a handful of events.

### F15. In batch work the cycle time is the slowest stage over its parallel units; storage decouples stages; short neighbours are merged; small production stays in one vessel

**In the field's terms.** If a batch must finish all stages before the next starts, the cycle time is the sum of the
stage times; with stages overlapping it is the largest stage time; with NP parallel units at a stage, run out of
phase, it is max over stages of (stage time / NP). The bottleneck is the stage with the longest time. A 12-hour
stage before a 3-hour stage: two units at the first halve the cycle; four remove all idle time; or storage between
them lets each stage run at its own cycle and batch size. "Merge adjacent tasks whose sum of processing times does
not exceed the cycle time": one vessel fewer at no loss of pace. Transfer rules matter: hand over at once (any
mismatch shows as idle time), wait in the unit (blocking it), or unlimited storage between (the least cycle time).
Change-over time between unlike products is why like batches are run in a row (UB sections 2 to 6). Level 1 of the
design hierarchy: batch for small output, long steps, many products on shared equipment, because one vessel
"allows carrying out several unit operations without changing the process unit"; a continuous line for large,
steady output; the split by size "is indicative" (PM L2-7).

**Forces or rules out.**
- Parallel units belong at the bottleneck stage only, and their number is the ratio of that stage's time to the
  next slowest: more is idle equipment. For a piece: write, check, join; counted medians are 43 s a piece (count 15),
  7.7 s a suite run (count 12).
- The merge rule gives the grouping threshold the speed-first round lacked ("pieces shorter than a start"): short
  neighbouring pieces go to one worker until their sum reaches the cycle time set by the slowest stage.
- Storage between stages: finished pieces wait in a buffer and the join takes them in batches of its own size;
  neither side waits on the other.
- Like work in a row for one worker avoids the change-over (a new context to load).
- The size gate is level 1, decided first from size alone: a small job stays in one vessel, the stock single
  session. Counted: under 7 minutes is 227 of 558 jobs and 3 % of hours; one-file jobs are 14 % of hours.
- **Fails for sessions:** stage times are known from a recipe before the plant runs. A piece's time is not known
  before it is done; the ratios have to be taken from running medians of the job itself.

### F16. Separations are ordered: plentiful and easy first, difficult last on the least material, as few as possible inside a loop; the feed is cleaned only of what poisons

**In the field's terms.** Sequencing heuristics: "most plentiful first; lightest first; high-recovery separations
last; difficult separations last; favor equimolar splits; next separation should be cheaper ... we try to promote a
flow rate decrease in order to perform the separations that are difficult with progressively smaller quantities";
remove corrosive and reactive components "as soon as possible"; choose "the sequence that minimizes the number of
columns inside a recycle loop"; components too alike to split are lumped, carried as one, and split later by another
method; "these heuristics may lead to contradictions" (PM L2-33 to L2-36). On the feed: an impurity is removed
before the process if it "is a catalyst poison", is not inert or is present in quantity; if it is easy to separate
from the product later, it is let through ("process it") (PM L2-11). A recovery unit is placed on the purge if
value is being lost there, on the recycle if what it removes harms the reactor (PM L2-28).

**Forces or rules out.** The checks form a train with an order: the cheap check that rejects most comes first, the
slow one last on what is left; what would break everything else (a tree that does not build) is removed first; the
loop back to the writer holds only the checks needed to decide "back or onward", the rest stand after the loop;
faults that cannot be told apart cheaply are carried as one class and resolved later by another means. Before the
writers: clean from the task and the given context only what would mislead every writer (a wrong path, a stale
file); the rest is cheaper to catch behind. **Fails for sessions:** the order rests on known properties of each
species (amount, ease of separation). For checks the counterparts (how much each rejects, how long it runs) are
measurable per codebase but not known beforehand: count them on the first pieces.

## 2. How the field composes its systems: pipelines where one unit covers another

Each row: the stage, what it is weak at, and the stage before or after it that makes up for that, with the place.

**A. A convergent synthesis, from plan to product**

| stage | weak at | covered by |
|---|---|---|
| Backward plan (tree of cuts, the bond-set) | the tree branches explosively; a planned join may not work in practice | several strategies applied together prune the tree (C); a second route per step (L8 p. 5); the risky step placed first (F4) |
| Fragments made side by side | loss compounds along each chain; a fragment may not be exactly one thing | chains kept short by convergence (L8 pp. 6 to 7); each fragment made exact before the join (UCD, "Stipulations") |
| Steps inside one fragment | a step touches sites it was not meant for; each step ends in a work-up | order, selectivity, then protection (L7 p. 4); dependent steps telescoped (WOP) |
| A telescoped run | no checkpoint inside; an early fault travels | one purification at the end of the run, before the join (my reading; F6) |
| Pairwise joins up the tree | the late material holds all earlier work; complex material reacts less cleanly | few late steps (convergence); intermediates kept simple until late (L8 p. 5) |
| Removal of protection | one step per group if done singly | the same group in many places, removed together (L7 p. 3) |

**B. A continuous plant** (the flowsheet of DK figures 1 to 5 and PM L2-26)

| unit | weak at | covered by |
|---|---|---|
| Feed | carries impurities | removed in front only if it poisons or is plentiful; otherwise taken out behind (PM L2-11) |
| Reactor | incomplete; makes by-products; the more it converts the less selective it is | separator and recycle (HMC slide 2; PM L2-8); run at the conversion where the whole pays (DK figure 9) |
| Phase split (flash) | coarse: light material stays in the liquid | a stabiliser column behind it (PM L2-30 to L2-32); in return it makes the column behind it much smaller (PM L2-29) |
| Separation train | dear; cannot split components that are alike | ordered so the hard split sees the least material; alike components lumped and split later another way (PM L2-33 to L2-35) |
| Recycle | builds up whatever has no exit; snowballs near capacity | purge (PM L2-8; HMC slide 12); a fixed flow in the loop (SK rule 5) |
| Purge | loses good material with the bad | a recovery unit on the purge stream when the loss is worth it (PM L2-28) |
| Slow outer control (composition) | answers late | a fast inner loop on a local measure (W3; SK slide 88) |
| Feed-forward correction | wrong where its model is wrong | feedback behind it (W2) |

**C. Synthesis on a support, many at once**

| stage | weak at | covered by |
|---|---|---|
| Step on the support | nothing can be purified between steps | excess input to drive each step past 99 % (UO p. 2) |
| Wash | removes only what is unbound | accuracy bought inside the step; final purification after release |
| Step in solution with excess | leftover input and side product in the mix | a bound scavenger filtered off; or capture the product, wash, release (KU) |
| Pooling | which product is where is lost | a tag built alongside each product (WSP; UO p. 7) |
| Test of a pooled mixture | a positive does not say which member | a negative clears all members at once; positives are taken apart afterwards (UO p. 6) |

**D. A batch plant**

| feature | weak at | covered by |
|---|---|---|
| Slowest stage | sets the cycle for all | parallel units at that stage only, out of phase (UB section 5) |
| Stages of unlike length | idle time at the short stages | storage between them, each at its own cycle and batch size (UB section 5) |
| Many short stages | a vessel and a transfer for each | adjacent tasks merged up to the cycle time (UB section 6) |
| Unlike products in turn | change-over time | like batches run in a row (UB section 3) |

**E. The design procedure itself**

| step | weak at | covered by |
|---|---|---|
| Early, coarse levels | decided on little information | a list of backtracking points; alternatives revisited once a base case exists (DK p. 122, p. 126) |
| Heuristics | may contradict each other (PM L2-35) | calculation of flows and costs at each level decides (DK p. 122) |
| Black boxes | assume their insides do not touch the rest | weakly coupled matters taken as a last level, with backtracking allowed (DK p. 121) |
| The whole | may spend effort on a design that cannot pay | the falling value checked after each level; stop at the first level that fails (PM L2-22) |

## 3. The mapping to a coding job done by model sessions

"Carries" means a session or a script can do it; "changed" names what has to differ; "dropped" means no session-level
action was found.

| in the field | in a coding job | what it needs | assumption that fails for sessions | verdict |
|---|---|---|---|---|
| target structure | the finished change, as what will exist and how it behaves | fixed before cutting | the target is partly found while working | carries, changed: plan backwards from the moment the shape is fixed |
| disconnection | a cut of the change at a join | a known way to make the two sides fit | fit is known only if the join is written exactly | carries, changed |
| bond-set | the list of joins, each written down | each join fixed before its two sides start | none | carries |
| synthon against the real reagent | the role a part must play against the code that will play it; the plan fixes roles, leaves means open | nothing more | none | carries |
| available starting material | code that exists; a part one session writes in one go | recognising it | a part's size is not visible beforehand | carries; count first |
| longest linear sequence | the longest chain of dependent steps | the dependency order | loss is a whole redo, not a fraction | carries as arithmetic |
| convergent tree | pairwise joins, each checked, a level at a time | a check per join | each level costs a check | carries; count first |
| exact fragment | a part that passes its own check against the join before joining | a check per part | some codebases have none | carries, changed: the kit brings the check |
| protecting group | a guard: a frozen interface, a stand-in, a claimed place | a hook or tool | its stability is not a known property | carries, changed; last resort |
| one removal for many groups | one kind of guard, lifted once | few kinds | none | carries |
| one pot, telescoping | one worker along a dependent chain | the chain | the window fills | carries, changed: bounded by the window |
| work-up | brief, start, hand-back, the lead's taking-in | nothing | none | carries (counted) |
| support and wash | the same frame for every part and one mechanical filter | checks to run | the filter is only as sharp as the checks | carries, changed |
| excess reagent | more than one attempt's worth on a small step | separate attempts | two writers on one text harm each other | carries, changed: select among attempts |
| scavenger; catch and release | mechanical removal of known leftovers; keep only what passes | formatter, fixer, build | none | carries |
| a well | an isolated copy per part, identity by place | cheap copies | none | carries |
| split and pool | none | | no pot of variants | dropped |
| encoding tag | a label on each part through a shared check | a label set | none | carries (lane E, labels) |
| one operation, many substrates | one scripted edit over many sites | the edit valid at every site | sites differ in small ways | carries; count first |
| rate-determining step | the stage everything waits on | measurement | a job of three pieces is one event | carries for long jobs |
| catalyst site, saturation | the lead's attention; the check slot | nothing | none | carries: it names the present ceiling |
| reactor, selective and incomplete | a writer that reports done and not done per part | results per part | a failed attempt leaves partial edits | carries, changed: revert or report |
| separator | a sorter directly behind the writer | cheap checks | a weak sorter passes wrong work | carries; needs independent layers behind it (lane E) |
| recycle | the not-done part back to the same warm worker | the worker kept | its window grows | carries |
| purge | an exit from the retry loop after a computed number of passes | the pass fraction | which part is hopeless shows only by failing | carries whole |
| by-product recycled to extinction | a recurring wrong output fed back so it stops | | a session has no equilibrium | dropped unless a count shows repeats |
| fixed flow in the loop; rate set at the bottleneck | a set number of parts in redo; the slow place pulls | which place is slow | too few events in short jobs | carries for long jobs |
| surge volume, storage between stages | a buffer of finished parts before the join | nothing | waiting parts go stale against each other | carries, changed: the buffer is kept small |
| inner fast loop | the check on the write | a fast check | none | carries |
| feed-forward | what is known before the write from the code's structure | a map (lane C) | the map is wrong in places | carries, never alone |
| batch against continuous | one session against a line of workers | the job's size | size is not known at the start | carries (the gate); count first |
| parallel units at the bottleneck; merge rule | workers only where it limits; short parts grouped | stage times | not known beforehand | carries, with running medians |
| order of separations | order of checks | each check's reject share and time | not known beforehand | carries; measured on the first parts |
| feed cleaned of poisons | the task and context cleaned of what misleads every writer | knowing what misleads | none | carries, small |
| falling value with early stop | an upper limit on the speed-up after each planning level | the limit's formula | none | carries |
| black box per level | a part of the plan whose inside is hidden | true independence | hidden couplings in code | carries, changed: the border is checked |
| plug flow against a mixed tank; reactors in series | fresh small windows in a row against one large window | how a session's rate depends on its window | not counted | weak: nothing new to do (the long window is already known as a cost) |

## 4. Candidate nodes and patterns for the kit's pipeline (from this field; not a design of the kit)

The four caps of the brief: (1) work starts in one place; (2) a piece is a whole file and the job waits for the
largest; (3) errors are found late; (4) one join at the end. Each node says which it acts on. All are hypotheses.

**N1. A backward plan that outputs joins.** The lead (or a planner) starts from the finished change and cuts it at
joins, writing each join down exactly; a piece is what lies between joins. Two tests on every cut: is the join of a
kind known to fit (a function signature, a schema, a test), and is the larger side clearly smaller than the whole;
a cut that fails the second is refused and the large side is cut again. Stop when a piece exists already or is one
session's single write. Rests on F1, F2. Acts on caps 1 and 2: both sides of a cut can start when its join is fixed,
and pieces are sized by the stop rule, not by the file. Must know: the shape of the finished change (not known at
the first second: this node begins when it is). Cost: the joins have to be written, which is model time in the
front (counted: the front is a median 126 s and 3 turns). Next to it: N4 (the joins are checked), N12 (which cut is
risky). To count: whether a lead can name joins finer than files, and whether any visible measure predicts piece time.

**N2. The size gate, first, with a limit that only falls.** Level 1 of the hierarchy: from size alone, a small job
stays one session. After each planning level, an upper limit on the possible speed-up from what is fixed so far; stop
planning for parallel work at the first level where it is too low. Rests on F10, F15. Acts on the "never slower"
demand without per-second gates. Must know: an estimate of size early (not counted whether the first turn predicts
it). Cost: none beyond the levels already done. Next to it: every other node (it decides whether they run).

**N3. Boxes given away during the front; the weakly coupled level last.** As soon as a box's border is fixed, its
inside is handed out while the lead goes on with the other boxes; whatever touches every box (shared types, a
registry, the build files) is taken out of the pieces and done by one worker after them. Rests on F10. Acts on cap
1 (the front beside the pieces: 3.64 against 3.08 in the estimate table) and on clashes between writers. Fails
where a border was wrong: then the box is redone, so the border is checked first (N4). To count: how often a border
named early changes later.

**N4. A tree of joins; parts exact before they are joined.** Each part passes its own check against the written join
before it is joined; joins are pairwise, each checked, the joins of one level at once. Rests on F3. Acts on cap 4
and on cap 3 (a failed join names its pair). Cost: about log2 n levels of joining, each with a check (a suite run is
a median 7.7 s). Weak when the check is slow or missing; covered by N7 and N11. To count: how often the single end
join fails today and how long finding the cause takes.

**N5. No hand-over along a dependent chain; short neighbours merged.** Split only between independent branches;
along a chain keep one worker; give short neighbouring pieces to one worker until their sum reaches the cycle time
of the slowest stage. Rests on F6, F15. Acts on the hand-over cost (209 s to a fresh helper's first write against
44 to 60 s for a worker already at work). Weak at: no checkpoint inside the run, and the window fills; covered by
N6 at the end of each run and by the purge. To count: the length of dependent chains in real jobs.

**N6. A sorter behind every writer, a way back, an exit.** Directly behind each writer a cheap check sorts done from
not done; only the not-done part goes back, to the same worker; after a number of passes computed from the pass
fraction the part leaves by another path; the number of parts in redo at once is fixed. Rests on F11, F12, F13.
Acts on cap 3. Cost: the loop's flow, 1/p of the work (about 1.11 at the redo proxy). Weak at wrong work that
passes; covered by a second, independent check after the loop (lane E). The sorter must revert or report what
failed, since a failed attempt is not unchanged feed. To count: the pass fraction per attempt, per kind of piece.

**N7. One wash for all.** Every piece arrives in the same frame; after every step one fixed script cleans and
filters (format, automatic fixes, build, the piece's tests), with no model turn and no diagnosis; known leftovers
are removed mechanically; only what passes is kept. Rests on F7. Acts on cap 3 and on the lead's taking-in (which
becomes a script: N14). Weak where a codebase has no checks: then the kit must bring them (build, types, a check
written with each join). To count: for each kind of codebase, what share of faults the mechanical filter catches.

**N8. Guards last.** Clashes are met by the order of work, then by tools that can only touch their own place, and
only then by a guard; a guard is one kind for many places, put on at the plan and lifted once at the join. Rests on
F5, F8. Acts on interference without per-file locking. Cost: two steps per guarded join.

**N9. One operation over many sites.** A change that is the same edit in many places is written once and applied by
script to all, each site labelled. Rests on F8. Acts on cap 2 for the repetitive share of a job (results as a
product, operations as a sum). Weak where sites differ; covered by N6 behind it (the sites that failed go back to a
writer). To count: the share of written files in a job that are one edit repeated.

**N10. The slow place pulls.** The rate of new starts is set at whichever stage limits (the check, the lead, the
session limit), found per job; that stage pulls work from a small buffer in front of it; workers are added only at
the limiting stage, in the ratio of its time to the next slowest. Rests on F13, F15, F9. Acts on cap 4 and on
wasted sessions. Applies to long jobs. To count: which stage limits, by size of job.

**N11. The check train in order.** The cheap check that rejects most first, the slow one last on what is left, what
breaks everything removed first, only the deciding checks inside the loop. Rests on F16. Needs each check's reject
share and time, measured on the first pieces of the job.

**N12. Risk first, and a second route.** The piece or join in doubt is done first and small, before others build on
it; the plan names a second route for it, started only on failure. Rests on F4. Acts on cap 3. Not known: how to
tell the risky piece beforehand.

**N13. Excess where nothing can be purified.** Inside a telescoped run, a small step whose failure would travel gets
two separate attempts, the first to pass kept. Rests on F7. Cost: tokens (outside this round's pass rule). Next to
it: N7 as the selector.

**N14. More sites, faster turnover.** Several leads, one per branch of the plan tree; hand-out and taking-in done by
script, not by a model turn. Rests on F9. Acts on the lead as the one occupied site (its next message 83 s after a
helper returns, with 3.9 s of its own model time). Lane B holds what the platforms allow here.

## 5. Where the field stops: what it does not do that the kit would need

- **It plans against a target that is fully drawn and a catalogue of joins with known scope.** It has nothing to say
  about finding the target while working, which is where a coding job's front goes.
- **Its numbers are fractions of very many molecules.** A yield of 80 % is certain when the count is 10^20. A job
  has one of each piece; the same figure is a one-in-five chance of a whole redo. Averages over a long job behave
  like the field's figures; a short job does not.
- **Plants are designed for the steady state.** A job is a start-up and a shut-down with little between. The texts
  read do not cover start-up.
- **Planning is nearly free against laboratory or plant time**, so the field plans fully before it acts. In a coding
  job planning is paid in the same currency as doing (the front is 12 % of job time and 38 % of the present limit).
  The field's plan-first habit carries over only where the plan costs less than it saves; N2 is the guard.
- **The planning itself is not parallel.** One chemist, or one program, grows the tree; the only parallelism in
  planning the texts name is several strategies applied at once to prune it (C).
- **No object is worked on by two hands at once.** The field's answer to shared material is separate vessels and
  one step at a time; it has no mechanism for two writers in one text, and suggests there should be none.
- **Who decides.** A synthesis and a plant are designed by people before anything runs; nothing in the texts read
  has the workers deciding the plan as they go.

## 6. Not read, not found

- Fogler's chapters on reactor sizing and on several reactions at once (the course site returned a small script
  page to a plain fetch, twice): selectivity in series and parallel reactions is therefore not in this file
  except the one-line mention in PM L2-20. Lecture 2 of the same course was read instead for reactors in series.
- Seider, Seader and Lewin's heuristics for process synthesis (only unofficial uploads were found; a course copy
  returned "not found"). The onion model of process design (the open course copy did not answer).
- Skogestad's parts 1 and 4 at the first addresses ("not found"); part 3 of the same course was read.
- A process chemistry lecture on route selection and telescoping (the address returned a sign-in page; not got
  round) and a scale-up handout (empty reply). Telescoping rests here on one encyclopedia definition and on the
  batch merge rule; the practice of removing impurities at chosen isolation points was not read.
- Debottlenecking as taught (the textbook chapter is behind a subscription); the batch notes' remedies stand in.
- Capping of failed chains on a support; flow chemistry and running many small reactors side by side; heat
  integration; start-up; layers of protection in process safety. None was read.
- The second half of Corey's lecture and Lethbridge notes 2, 3, 6 and 9: reaction-level examples, left out on purpose.
- The combinatorial chemistry course the earlier session meant to fetch (its server did not answer).
- The rate-determining-step reading of the Buffalo course (only its page was fetched).

## 7. Reading ledger

Teaching texts read end to end: 17 (DK, PM, UB, SK, IC2, L1, L4, L5, L7, L8, UCD, HMC, M2, M23, KU, UO, LS). Read
in part: 7 (C; W1, W2, W3; WSP; WOP; BU), each as stated in the table. Papers opened: 0.
Bytes are of the extracted text; originals and addresses are in `F\MANIFEST.md`.

| source | bytes of text | read |
|---|---|---|
| DK, Douglas and Kirkwood 1989 | 53,019 | all |
| PM, Milan lesson 2 | 38,357 | all |
| UB, Cantabria topic 9 | 28,376 | all |
| SK, Skogestad part 3 | 29,827 | all extracted text |
| C, Corey lecture | 50,708 | lines 1 to 545 of 970 |
| IC2, Imperial lecture 2 | 15,761 | all |
| L1, L4, L5, L7, L8, Lethbridge | 10,525; 12,925; 5,126; 7,851; 6,997 | all five |
| UCD, Davis chapter 8 | 15,922 (mostly page furniture) | the chapter text, all |
| HMC, recycle and bypass | 12,097 | all |
| M2, M23, Michigan lectures | 8,417; 10,421 | both, all |
| W1, W2, W3, Woolf 11.1 to 11.3 | 26,374; 25,211; 37,161 (with page furniture) | about the first 8,500 characters of each body |
| KU, Kubinyi deck | 23,827 | all |
| UO, lecture 7 | 7,112 | all |
| LS, Seider batch lecture | 14,205 | all; one line above |
| BU, Buffalo unit 8 page | 7,200 | the page; its reading not fetched |
| WSP, WOP, Wikipedia | 26,393; lead only | to the encoded-library section; the lead |

How the finding was done: two rounds of general web searches by this session (twelve queries, no project term in
any), then plain fetches of the addresses found; where a fetch failed the source is listed in section 6 and nothing
was done to get round it. Not counted: this session's tokens.

