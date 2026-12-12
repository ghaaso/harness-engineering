# The kit: the sandbox tests of the final design's limits (plan and state)

Opened 2026-12-10 by session 0a4f6d29 (Fable). It planned only: no folder made, nothing downloaded, no request sent,
nothing built. Before it: `research-tree/build/KIT-FINAL-DESIGN-STATE.md` (the round that wrote the final design and
the comparison), `harness-kit-final/ARCHITECTURE.md` (the design; its section 15 is its own order of proof) and
`research-tree/build/units/kit-final/compare/COMPARISON.md` (the four kits side by side).

## His words (verbatim, 10 December 2026; they outrank everything below)

After reading the comparison:

> read a bit, and it's saying that we even after this redesign, we're still, the speed is not improving as much, and
> we're at the ceiling of the previous redesigns. After so many redesigns, we've been unable to break through the
> 3-point-something ceiling of speedups, and even that speedup is not generalizable across all tasks. So, which is very
> concerning for me, because then what are these redesigns giving us exactly? Is this sure that we won't be able to
> break this ceiling, or just not tested yet and we're just assuming? I need some clarity, or like, is it even worth
> building it then? Because what are we even gaining by doing these redesigns then?

His proposal:

> So to be able to find out whether we can get a very good amount of speed up, it's for us to test an upper limit of
> how many lanes that we can have and set, and see whether this redesign supports how much lanes to how much, then that
> would give us how much speed up we can get. And I was thinking, instead of running it whole, building it and running
> it whole, we should have some sort of sandbox environment, sandbox repo separate from this, where we can set
> something up and iteratively fast-paced testing of this design from pieces that we know, that the pieces that
> actually matter, not the whole design, so that we would have, that would give us the confidence that yes, this is
> going to give us the results we're looking for, and we just start designing it. Okay. And the test should be going
> pretty fast, and this shouldn't take very long. What is your opinion on this?

His word for this plan:

> Okay, you can write the plan, testing the limits of this design. Although uh, about how you're saying how much it
> depends on how much the job can be split into independent parts, right? And doesn't the genome, chemical, and all of
> the research we did actually uh, fix that issue for us and give us the solution to that?

## Read as

1. Before any full build: fast tests, in a sandbox repository apart from this one, of the pieces of the final design
   that decide the gain, not of the whole design.
2. The tests find the limits: how many lanes there are, and how much speed the design can give with them.
3. Fast and short. The result is to give the confidence to build, or the reason not to.
4. For this question it replaces "build all of it, then run" (his ruling of 9 December, r58-1015); the rest of that
   ruling stands: no regular reviews.

His question on the research is answered in "What the research settles" below.

## The question the tests answer

Speed against one line of the same work is at most 1/(s + (1 - s)/p), and at most 1/h (the design's section 3 and
section 5). Three numbers decide it, and none is measured for code:

| number | what it is | what the design assumed |
|---|---|---|
| p | how many pieces are really in work at once: the smaller of what the platform lets run and what the checks can carry | four, from this PC's check slots; "13 to 40 times" needs about fifty |
| s | the share of a job that runs one step after another: the plan at the start, the whole check and the landing at the end | 0.5 % and 6 %, the genome pipeline's two values, "the field's and not ours" |
| h | the share of the writing held by the largest piece that cannot be split | not stated for any job |

And one number that decides whether width costs more than it gives: how often one small request writes its piece
right (the design's measurement 40).

## What the research settles, and what it leaves to a test

It gives the way to split: take out first what more than one piece must agree on, give every piece its neighbours'
side as fixed text, close the plan while the pieces are written, and have no step that every piece passes one at a
time. In the genome pipeline that way took the unsplittable share from about 6 % to about 0.5 % (the record's
derivation from `churchill-2015`). It does not give the size of that share for a coding job. The record says why: "The
genome has a coordinate that says what is near; code has none." In code one far line can matter wholly, so how much of
a real change the plan can make independent is a property of the change, and it is counted, not derived. Test 3 counts
it.

## The four tests

Money and time are spent in the order that can stop the work earliest.

**Test 1. Lanes, the model side** (the design's measurements 31, 32, 33, 35, 36; its step 4).
For each form of single request the platform offers (the design's two branches of the worker): one request alone, for
its fixed load; then bursts of 4, 16 and 64 of the leaner form, each burst sharing one loaded text.
Read: how many run at once and what refuses the rest; whether requests after the first read the shared text from the
cache; the four kinds of tokens per request; the time of a request and its spread; the plan's meter before and after
each burst.
Stop rule (the design's own): the platform accepts single requests only below what four sessions spend, in both forms.

**Test 2. Lanes, the test side** (no model).
On each chosen codebase: the whole test run alone; then 2, 4, 8 and 12 at once (the PC has 12 cores); the time of the
tests that reach one changed piece; memory at each width.
It measures the "four check slots" that hold p near four in the comparison. No stop rule of its own; it gives the
checks' side of p.

**Test 3. The split, on real past changes** (the design's 7 and 10 in a simple form, 40, 58).
A past change is the answer key for which pieces change, so finding the places is not built and not tested.
- (a) No model: per chosen change, the pieces it changed, the links among them from an existing indexer, and the
  largest island. This is a simple cut, not the design's own cut program, and is reported as such.
- (b) With a model: the strongest model is given the request and the pieces as they stood, and writes the plan of
  what the pieces must agree on. Each piece is then written by one small request with no tools, all at once. An
  answer is a change, "I need text X" (served once), or "the plan is silent here" (held to the round's end; at most
  three rounds). A program applies the changes and the codebase's tests run.
  Run at width 1, at 4, and at the widest Test 1 allowed.
Read: the share of first answers that pass; the share still needing text after one widening; the share sending the
plan back; rounds to settle; whether the whole passes; elapsed time and tokens at each width; s from the width-1 run.
Stop rules (the design's own): most changes are one island; more than about half the pieces still need text after one
widening; the plan does not settle in three rounds; s above a half on most changes.

**Test 4. The same changes by plain Claude Code as shipped.**
One session, default settings, the same request, the same base, the same tests as the check. Elapsed time, tokens,
pass. Run only if Test 3 has not stopped the work.
Stop rule (the design's own): the charge per landed piece is not below the session's; or more faults than the session
leaves.

**What the result is.** p, s and h as measured, the ceiling they give by the formula, and beside it the speed really
seen at each width and against the plain session. A computed ceiling is an estimate; the seen speed is the test.

## The job set

Three open-source codebases by different teams, of different sizes, in at least two programming languages, each with
tests that run offline in a container in under about ten minutes. From each, two past changes chosen by a script over
its history, not by taste: one narrow (3 to 8 pieces) and one wide (20 or more), each with tests the change added or
altered. Six changes in all. Each codebase is named with its source and size in this file before it is cloned.

## The sandbox

A separate local repository beside this one (`projects\kit-sandbox`), with its own git and no remote unless he says
so. It holds the harness (a few hundred lines of Node; Python is not on this PC's path), the six job descriptions,
the raw results (one line per request and per run) and one results file. The codebases are cloned beside it, never
inside this repository. Their tests run in containers with the network off (CLAUDE.md rule 3). The folder gets the
tier hook before any session starts in it (r57-0026). What comes back here: one record file, the journal records,
and a page for him.

**Not built, and why it can wait:** finding the places, the controller and its ledger, the meter's control, the row
of counted checks and planted faults, variants and spares, second starts, memory between jobs, the lanes for jobs
that do not split, the hand-back step. They protect cost and accuracy at scale; none decides whether the speed is
there.

## Order

Tests 1 and 2 and the choosing of the job set start together. The harness is built beside them. Test 3 (a) needs the
job set; Test 3 (b) needs the harness and Test 1's width. Test 4 runs beside the last runs of Test 3. One coordinating
session (kind orchestrate, Opus: its helpers start no helpers); readers, runners and builders on Sonnet by the tier
routes; the plan-writing step of Test 3 uses the strongest model because the design does.

## Tokens (estimates from measured roles here; Test 1 replaces the per-request figures)

| part | expected | basis |
|---|---|---|
| the job set (two Sonnet helpers) | 2 M | 0.4 to 1.1 M each [m: r57-0173] |
| Test 1 (a small script, about 90 requests a form) | 3 M | a script 0.20 M [m: r58-0104]; a default helper's fixed load is 56 to 59 K [m: hc1-0104], the lean form's is what the test reads |
| Test 2 (one runner) | 1 M | [m: r57-0173] |
| the harness (one Sonnet build unit) | 5.5 M | 4.3 to 6.6 M [m: `research-tree/ORCHESTRATION.md` section 3] |
| Test 3 (a) | 1.5 M | one runner and a script |
| Test 3 (b): 6 changes, 5 runs each (width 1 once, 4 twice, widest twice) | 27 M | [e] about 0.6 M a run (the plan 0.15 M; 5 to 20 pieces at about 35 K each), times 1.5 for remakes and widenings |
| Test 4: 8 session runs | 32 M | [e] about 4 M a run; the first run replaces this figure |
| the results page | 2 M | [e] |
| the coordinating session | 12 M | 0.24 M a call [m: r57-0173] |

**Expected about 86 M; the cap asked is 110 M.** After Tests 1, 2 and 3 (a), about 8 M is spent and the first three
numbers are known: that is the first point at which the work can stop.

Elapsed time [e]: the first answers on the first day; the harness and Test 3 on the second; Test 4 and the page on
the third, if no usage window binds.

## What needs his word

1. His go and the cap.
2. Downloads, as one bound: up to three open-source codebases from github.com, at most 1 GB in all, and the container
   base images their tests need from Docker Hub, at most 3 GB in all; each named here with source and size before it
   is fetched.
3. Making the sandbox folder.

## What these tests cannot say

Six changes in three codebases are a small sample: they show whether the ceiling on those is near three or well above
ten, not what every kind of job will give. Accuracy at scale, the cost over weeks of use, and finding the places are
not tested. The answer key makes Test 3 easier than a real job in one respect (the pieces are known) and says so in
its result.

## Next

On his go: a fresh coordinating session reads `CLAUDE.md`, this file, `harness-kit-final/README.md` and
`harness-kit/ORCHESTRATION.md`, adds its `Session` line and the cap line here, reads the meter, and starts Tests 1 and
2 and the job set together. The plan handed to his teammate stays "not yet".

## Changed on his word, 10 December 2026: positions first

His words (verbatim; they outrank the order above):

> Okay, so what I'm seeing here is that all we have to do to get that massive gains is to somehow give our code
> positions like a genome has positions. And whether we use graphs for that, there are a lot of things we have to
> first investigate what we can do to give proper solid positions to the code so that the speed up and it all works
> like the genome stuff. That would be a game changer for us. So I think before we start testing, we down um
> investigating and figuring out whether graph databases, graph transformers, or any field of study in the CS domain
> would be able to give us this answer and be able to give the positions we need for the code itself, and then test
> how it goes.

**What the record already holds on this** (opened for this section: the design's section 5, the round's state file).
The field is program analysis, and the round read it whole (four readers, 316 entries, carried as 340). The design's
cut (D128) is its answer: a place's position is its place on the map of who reads and writes what; two places are
independent "if and only if neither writes what the other reads or writes", answered by a program that is "never
wrong towards independent"; long links are removed before grouping (a shared list becomes entries a program
combines, a new name is reserved, a changed face is read from the plan, a spanning rename gets a forwarding form);
the pieces are what stays connected. So code has positions, on a graph, not on a line; what a genome has and code
lacks is that its far links are zero.

**What is not in the record** [mine; from my own knowledge, not read here, to be read from teaching material]:
- How to choose the cut so that the fewest links span it: graph partitioning and community detection.
- How far a change spreads in real codebases, as software architecture measures it on the dependency graph.
- Where a learned model on the graph fits. A graph database stores the map; it does not make positions. A graph
  model gives likelihoods, so it can rank which places a job touches and which links matter, and it cannot prove
  that two places are independent: a wrong "independent" breaks the result silently, which the design forbids.

**Derived order** (the investigation is half a count and half a reading; both come before the model tests):

| first | what | who | tokens |
|---|---|---|---|
| A | **The positions study** (Test 3 (a), widened; no model). Over the multi-piece changes of each codebase's recent history, not six: the pieces each change touched, the links among them from an existing indexer, the largest island, and which kind of link holds it together (a shared type, a hub function, a list, configuration, a true flow of data). Then again with the design's removals applied where a program can apply them, and again with the history of joint change added | Sonnet build and run | about 3 M [m: r58-0104, r57-0173] |
| B | **The reading**, beside A: the three topics above, from teaching material whose scope is at least the task's (rule 9; source and size written here). It ends in which method gives the best positions and what would refute it | one reader, analyse, Opus | about 8 M [m: hc1-0110] |
| beside | Tests 1 and 2 (the lanes): they do not depend on positions | as planned | about 4 M |
| then | Test 3 (b) and Test 4, using the way of giving positions that A and B point to | as planned | as planned |

Stop rule after A and B: if most changes stay one island under every way of giving positions tried, the design is
its lanes for jobs that do not split, and the large gain is not on this path for those codebases.

Tokens now: expected about 96 M; the cap asked is 120 M. About 16 M is spent when A, B and the lanes are in.

## Changed again on his word, 10 December 2026: the solution for positions first, model tests after

His words (verbatim; they outrank everything above):

> First of all, if the code does have positions, you did mention previously that it doesn't. It has it on a graph
> instead of a line. Okay, so is giving it positions by means of a graph the best decision? We have to look into that
> as well. And let's suppose it all works out the way we want it to, and we can like do it how the genome processes do
> it. Make sure that will the result be like we can get greater than 4 speed up? The ceiling will be broken in the 4
> lanes, the limit that we have right now. Will that be the case? If yes, then first, as you said, we have to study
> that the program analysis and make sure that we do this right. A new helper session that has this task to go through
> program analysis and figure out how the ways of solving this, like learning material, not research papers
> themselves, and see where it goes from there. And then we can actually see about testing. First, we have to work out
> a solution for this, and once that solution is in front of us, the hypothetical solution, we can then test the full
> stuff without the drawbacks, the problems that we have right now. Because if we test right now, those things will
> come back to bite us, so there is no point, I would say. What do you think?

**Corrected.** This session told him on 10 December "A genome has positions ... Code has none" and later "Code does
have positions, on a graph instead of a line". The first was loose. The record's sentence is "The genome has a
coordinate that says what is near; code has none": code has no coordinate on a line; it has neighbours on the map of
who reads and writes what.

**Read as.** (1) Whether a graph is the best carrier of positions is itself part of the question. (2) One new session
studies program analysis from learning material, not research papers, works out the ways of solving it, and puts a
hypothetical solution in front of him. (3) Model tests come after that solution, not before.

**On "greater than 4"** [c: the design's formula; an estimate, not a result]. Positions decide how much of a job can
be spread (s and h). The four comes from the lanes (p). Both are needed: a perfect split on four lanes stays under
four; a perfect split on fifty lanes gives 13 to 40 by the formula with the genome's two values. Positions also help
the test side of the lanes: a program that knows which tests reach a piece runs only those.

**The order now.**

| step | what | who | tokens |
|---|---|---|---|
| 1 | **The positions session.** Starts from what the last round already read of this field (the code-structure accounts under `units/kit-final/accounts/`, 316 entries) and the design's cut (D128). Finds learning material whose scope is at least the task's (rule 9; courses, textbook chapters; a paper only where no learning material covers a point, and then for its mechanism). Reads it in full itself. Answers: what can carry positions for code and what each carrier can and cannot guarantee (the map of reads and writes; the tree of modules; regions and ownership; types and effects; nearness learned from history or meaning); how a cut is chosen so the fewest links span it; what removes a far link; how far changes spread in real code. Ends in a hypothesis in the gate's form: the solution, its alternatives, what would refute it, and what to measure | one session, analyse, Fable (the designer reads in full; an Opus helper stops near 250 to 330 K of window) | about 12 M [m: v3's design session 12.33 M; r58-0067: 7 to 14 M] |
| beside 1, if he says so | **The count, no model** (study A above): how real past changes are tangled, and by which kind of link. It measures the codebases, not the design, and gives the session the real tangles to solve. Needs the sandbox and the downloads bound | Sonnet build and run | about 5 M with the job set |
| 2 | He looks at the hypothetical solution | | |
| 3 | The lanes and the model tests (Tests 1 to 4 above), with the solution in them | as planned | as planned |

The candidates named in step 1 are topics, not a method: the session learns the methods from the material and is
handed none (his word of 1 December on methods made up by a session of the same model).

## His approval and the start, 10 December 2026

His words (verbatim; they outrank everything above):

> Are you saying it is absolutely impossible for us to break 4 with 4 lanes? And secondly, if we end up choosing the
> graph to give position, as you're saying, that is making sense as much sense as it could right now, like it fits the
> shape, then it is of utmost importance that the graph be optimized for our use case and not just be a general graph.
> Building the graph optimizations themselves will play a big role in the whole pipeline. So we need to see that and
> take care of that as well. So I need you to like properly plan this through so that we will end up with the type of
> breakthrough that we're looking for. Then yeah, I approve of the rest of the things, and you may begin now.

In the record book: r58-1017. Approved by it: the positions session with the no-model count beside it; 25 M tokens for
the two; the sandbox directory beside this repository; downloads of up to three open-source codebases and the tools
to map them, each named with source and size before it is fetched.

**On four lanes** [c: the design's formula and its own illustration; nothing measured]. Against one line of the same
work, four lanes cannot give more than four: that is arithmetic. Against the vendor's session as shipped it is not a
limit, because the work for each piece differs too: a session spends several requests on a piece (it searches, reads,
re-reads its growing window, runs tests, tries again), and the design spends about one, with the finding, the
applying and the testing done by programs. The two gains multiply. The third design's own illustration sets 100
pieces as 100 requests against one line of 300 requests, with assumed inputs. And the four is this PC's test queue,
a setting, not a law. Whether one request for a piece holds up is unmeasured.

**The plan as started.**

| session | kind, model | brief | limit (expected), basis | ends in |
|---|---|---|---|---|
| the positions solution | analyse, Fable | `research-tree/build/briefs/KIT-POSITIONS-SESSION.md` | 17 M (13 M), r58-0067 hc1-0110 | learning notes, the hypothesis with the graph made for this use and the cut, a picture and a page for him |
| the count, no model | build, Sonnet | `research-tree/build/briefs/KIT-POSITIONS-COUNT.md` | 8 M (5.5 M), r57-0173 r58-0104 | how real past changes come apart, by four ways of linking, over at least 100 changes a codebase |

His addition is in the first brief as its own part: if the carrier is a graph, it is designed for this use (its
nodes and grain, its kinds of link, which links are exact, how it is built and kept current with no model, which
questions it answers and at what cost, how it is stored), and the cut is chosen on it. Each session keeps its own
state file with its Session line and its cap line. After both: he looks at the solution; then the lanes and the model
tests of this file, changed as the solution says.

Meter read 2026-12-10 11:31 UTC: five-hour 62 % (reset 12:30 UTC), weekly 16 % all models and 23 % Fable (reset
17 December 06:00 UTC).

## Results that reached him before the model tests (noted by session 0a4f6d29; nothing started on them)

He showed this session two reports dated 10 December 2026, with no words of his own.

- **Kit v3 as built, against stock Claude Code** (his teammate's build and test, 8 pairs on 5 real Go jobs; the
  report is `harness-kit-v3/build/REPORT.md` on the branch `work/kit-v3-build`). Stock finished 8 of 8 and the kit 5
  of 8; all runs together 454.8 against 102.3 minutes and 6.20 against 0.49 points; neither handed back anything
  broken. It answers, with a real build, most of what Tests 1, 3 (b) and 4 above were to measure: needs 14 of 810
  places; the checks, four at a time, set the pace (1,377 checks of 14.3 s on one job); three models fail together
  (33 of 92 places against 6.5 if independent); stock did a 352-place change in 11.4 minutes with 113 tool steps.
- **The count** (`units/kit-positions/COUNT.md`, finished): code only, the typical change is one connected piece;
  with the design's removals the bound is about 1.7 times for the typical change.
- **The session tree, stage 3a** (12 runs; code on `work/2026-12-10-context-tree`): the hand-over cost 48 % more
  tokens per finished step than compaction at the same point. The correction its report asks him to review was
  checked here on one side: at the job's base `8e52a521` the bench's plan (`work/memory-bench/PLAN.md`) names the
  command `mem` throughout and never `mem.py`. The check script itself is not on any pushed branch and was not read.

**What this overturns in this file and in the positions solution** [m: the report's figures]: the derivation "against
the shipped session the two gains multiply ... if a session spends three requests a piece" rested on an assumed
premise. Measured: about a third of a tool step a place.

Tests 1 to 4 are on hold until he says what follows.
