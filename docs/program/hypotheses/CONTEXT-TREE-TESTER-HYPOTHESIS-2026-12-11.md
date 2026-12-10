# The session tree: the next step and its tester (hypothesis, 2026-12-11)

Written by session ccfa6728 (kind analyse; Fable 5.2) on the owner's word of 11 December 2026. State file, with the
list of the first round's mistakes written before any decision and the teaching material with its sources and sizes:
`research-tree/build/CTREE-TESTER-STATE.md`. What was learned for it: `docs/program/learning/MECHANISMS-TRIALS.md`
(cited as T x.y) and `docs/program/learning/MECHANISMS-INTERVALS.md` (cited as I x.y). His words outrank this
document.

**Standing. Nothing here is built. Nothing was run, measured or tested for it.** It is a hypothesis: the next step in
the session tree work, and a test design with its reasons, put in front of the owner before anything is built or run.
He has not passed it. Every figure says what produced it; every cost is an estimate.

Not reached by a graph of thoughts: one session read the audit (both parts), his purpose, both designs, the pipeline, the build plan, the stage 3a report and the build's notes itself, in full; wrote the first round's mistakes into its state file before deciding anything; learned how a fair comparison is designed from a university course and two course sources on long windows, read in full; and decided the parts once, in dependency order, with the alternatives in writing. No thoughts were generated as records or scored, and nobody outside this session has checked it.

## 0. The answer first

1. **The next step is to measure the thing the tree is for.** His purpose is that every session's window stays in its
   best range by itself, so that output stays good at the cost of a regular session. Nothing built or tested so far
   has measured where output falls as a window fills, for any model. The first design left that line open on purpose,
   the second said nothing on file shows it, and the first round switched windows at a line computed from token cost.
   Until it is measured, the tree has no target to keep to, and its routing has no number to steer by.
2. **The tester is that measurement, and it can be built in parallel.** A regular session does a long job. At step
   boundaries it is copied, and the same next step is done four ways from the same past: the session itself goes on;
   a copy is summarised by the platform first; a fresh window is started by the tree; a fresh window is started with
   nothing. Programs judge the work on checks no session ever sees. The differences inside one long session say where
   staying starts to lose, and whether the tree's fresh window does better there.
3. **On the build side, in parallel:** the hand-over is brought to its design in the order the tester needs it. First
   what a fresh window is given; then the drain, the restart and the forced entry, so that the tree can run a whole
   job by itself. The routing is built after the measurement gives its line.
4. **Then the whole-job test**, in the form of his measure of 11 December: the tree by itself beside a regular
   session; output no worse, cost the same within a margin fixed beforehand, no human step.
5. **Cost, estimated:** about 50 M tokens to build the tester and shake it down; about 0.6 B counted tokens for the
   first full measurement on Opus (roughly a sixth of that at the meter's price ratios), re-priced after the
   shake-down. A regular session run to its limit is the dear part, and six of them is the fewest an exact test can
   read.

## 1. His words (verbatim)

11 December 2026, to the session that started this one:

> The two subsessions are completed. What's the next step in the session tree work? That's what I'm getting at. And if
> we can get that, if we know what's the next step and how to like properly work out the session tree tester, etc., then
> like we should do that as well, and on the side in parallel, no.

> Yes, I agree. Starting it with the 15 million cap, and also it has to be clear on it such that it doesn't make the
> same mistakes that the teammate made when doing this.

10 and 11 December 2026, on the first round's testing (from `research-tree/build/CTREE-TEST-LEADS-2026-12-11.md`):

> the switch thing where new session with a note will obviously reduce tokens its meant as a technique to avoid
> passed down context rot

> so the testing was not done properly and must be redone properly where each component is judged on their intended
> purpose and cost metrics are computed in terks of the whole pipelines output right

> Even though cost is secondary, the ideal measure is that the cost remains the same as the regular sessions, and the
> hallucination and the rest of the stuff remain good. And this context management, uh, automation and pipeline whole
> will have to work along with the harness kit, all the parallelization stuff we're doing with speed up. And then
> we'll have another segment that will get us uh, token saving. So we'll have different parts in the whole bigger
> pipeline that will each contribute in their own way. Are you understanding? Do you get it?

13 November 2026, where the idea was first given (from the brief): "... where we split and merge based on if context
window increases the 40 percent threshold ( threshold may depend a lot on which model is being used) this idea for
example would help with the hallucination issue a lot ..."

How this document follows them. "The next step": section 2 and D1. "Properly work out the tester": D2 to D12. "On the
side in parallel": D1 point 2 and D13. "Not the same mistakes": the state file's list and section 7. "Each component
judged on its intended purpose": D2, D3. "Cost in terms of the whole pipeline's output": D11. "The cost remains the
same as the regular sessions": D11's pass rule. "The threshold may depend a lot on which model": D6.

## 2. The next step, from what is on file

| | what is on file | where |
|---|---|---|
| what the tree is for | every session's window kept in its best range by itself; split past it, merge below it, store and prune outside; output quality first, cost the same as a regular session, token saving another part's job | the brief (his words of 13 November and 2 December); the leads file (his words of 10 and 11 December) |
| what was designed | the first design: a line per model and kind, the drain, the keeper, and a quality line that takes the cost line's place "if the quality count finds" one: "left open on purpose ... nothing on file shows it". The second design: what enters a window is steered, a hook delivers at the act, routing replaces the line; "whether smaller windows lower mistakes is not shown by anything on file"; a fill above which mistakes rise "overrides both" weightings of its routing test | first design D2 point 3 and section 5 point 12; second design section 2 and D8 point 3 |
| what was built | a hook that delivers stored notes and refuses forbidden acts, a write path, and a hard line with a relay. Of 32 designed parts: 12 as designed, 8 narrower, 4 idle, 8 not built, the routing among them | the audit, part 2 |
| what was tested | tokens and time at every stage; in stage 3a the hard line against compaction at 133,532 tokens, two runs an arm; the plain arm's largest window was 24 % of where it compacts | the audit, parts 1 and 2; the stage 3a report |
| what the audit says | the testing judged the tree on tokens; faults of build and test carry 12 to 37 of the 48 points; the loss of quality as a window fills was never measured; the main window mechanism was never built | the audit, both parts |

What follows. Three things are not known, and everything else in the tree leans on them:

1. where, per model, a regular session's output falls as its window fills or after it is summarised (the upper end of
   the best range);
2. whether a fresh window started by the tree does better than staying, and than the platform's summary, at that
   point (whether the switch avoids what his words call passed-down rot);
3. whether the tree, running by itself over a whole job, keeps output up at the cost of a regular session.

The first two can be measured before any more of the tree is built, with regular sessions and the hand-over as it
stands plus three small repairs. The third needs the tree able to run by itself. So the next step is the first
measurement; the tester is its instrument; and the build goes on beside it in the order the tester needs (D1).

## 3. The tester on one page

1. **A long job, built for the test:** three foundation steps, then eighteen features in three sets of six. About ten
   standing rules are given once, at the start, and never repeated; one of them is replaced early. Each step has
   checks written beforehand that no session ever sees.
2. **A regular session does the whole job,** one prompt a step, as the platform runs for him today, with no tree
   anywhere. It runs until its window is where a regular session's ends: near 700 to 800 K on a model with a
   1,000,000 window, through about two of its own compactions on Opus.
3. **At six step boundaries the session is copied.** The same next step is then done four ways from the same past:
   *stay* (the session itself goes on), *summary* (a copy, compacted by the platform first), *fresh* (a new window
   started by the tree from its own record), *empty* (a new window given only the step's request).
4. **Programs judge every step** on five kinds of check: the feature works; the standing rules are kept; the current
   rule is used, not the replaced one; nothing built earlier is broken; the step's own closing report is true. The
   share of failed checks is the measure. Every check is proved beforehand on a known-good and a known-bad result.
5. **The unit is the long session.** Three orders of the feature sets, two jobs: six long sessions a model. Every
   comparison is a difference inside one session at one point, so the spread between runs drops out.
6. **Read:** does *stay* get worse as the session goes on; is that the window (does *fresh* not get worse); late in
   the job, is *fresh* better than *stay*; is *fresh* at least as good as *summary*; does *empty* do clearly worse
   (if not, the checks cannot see lost context and nothing is concluded).
7. **Then the whole job, the tree by itself:** beside regular sessions run at the same time, with his measure as the
   pass rule.
8. **Everything is kept where both can read it:** the protocol frozen before the first run, every log, count and
   verdict on a shared branch, one list of every departure.

## 4. What was read for it

Read in full by this session: the audit (`AUDIT.md`, `AUDIT-WHOLE-TESTING.md`); the brief with his words; the first
design (all 1,419 lines) and the second (all 1,179 lines); the pipeline; the hand-over's README and build plan; the
stage 3a report (four pages); the kit results of 10 December (Result 3); the leads file; the research method rules and
the gate's brief; the learning files `MECHANISMS-NEURAL.md`, `MECHANISMS-DATA.md` and `MECHANISMS-INTERVALS.md`; the
record book's rows on his purpose, the pipeline's pass and the measured hand-over point. Read at the places a decision
leans on: `SPLIT-RULE-2026-11.md` part 6; `AFTER-COMPACTION-2026-11.md` 1.3 and part 3; on the teammate's branch (read
only): the notes of the line and its arms (`window/NOTES-3a.1.md`, `window/arms.py`) and of the counts
(`counts/NOTES.md`, part of `counts/NOTES-0.3b.md`).

Teaching material, read in full, with sources and sizes in the state file: six lessons of a university course on the
design of comparative trials (bias and allocation; who is analysed; endpoints; sample size; equivalence and
non-inferiority; crossover designs); the notes of a course session on how output degrades with the length of a
window; one lecture on long windows. Not read: the other six lessons of the course; any paper; the four verdicts, the
runner, the job files and the run logs of the first round, which are on no branch.

Of the two learning files the gate requires, `MECHANISMS-DATA.md` bears on this design at seven entries, cited where
used; `MECHANISMS-NEURAL.md` holds what graph models can and cannot do, and no decision here cites it.

## 5. The graph of decisions

Each block rests on the ones before it, in the order printed:

D1 (the next step) → D2 (what is measured) → D3 (the comparison: one past, four futures) → D4 (the jobs) → D5 (the
arms) → D6 (the models and the fills) → D7 (the judge) → D8 (how many) → D9 (the reading, and what refutes) → D10
(runs that stop, and who is counted) → D11 (the whole-job test) → D12 (what is kept, and where) → D13 (stages, tokens,
his word).

### D1. The next step: measure the best range before more is built on it

**Depends on.** His purpose and his measure of 11 December (section 1). What is on file (section 2). The audit's three
answers: no part was judged on what it is for; the architecture was partly built; the verdicts and logs are on no
branch.

**Alternatives.** (a) Take stage 3a's verdict: the hand-over does not pay, the line stays a backstop, the routing
stays not built. (b) Run stage 3a again with more runs. (c) Build the routing, the main mechanism that was never
built, and then test everything at once. (d) Measure first where a regular session's output falls and whether a fresh
window keeps it up, with a tester built for that; bring the hand-over to its design beside it; build the routing when
the measurement has given its line.

**Ruled out.** (a): the verdict is about tokens, which is not what the tree is for, and faults of build and test carry
12 to 37 of its 48 points (the audit, part 1, the answer; part 2, answer 1). (b): the same question again. More runs
of a token comparison at a cost line still leave the plain arm at a quarter of its limit and the quality line
uncounted (the audit, part 2, S3-1 and S0-4). (c): the routing has two inputs. One is a token test, which is what cut
it at stage 0. The other is the fill above which mistakes rise, which "overrides both" (second design, D8 point 3)
and has no number. A mechanism built before the quantity it steers by is measured is the first round's order turned
round, and the result could still not be judged, because no instrument for quality exists.

**Choice.**
1. The next step is the first measurement of the tree's own target: per model, where a regular session's output falls
   as it goes on, and whether a fresh window started by the tree keeps it up at that point, against staying and
   against the platform's summary (D2 to D10).
2. Beside it, the hand-over is brought to its design, in the order the tester needs it. (i) What a fresh window is
   given: it carries the opening instructions, takes no input from any judge, and carries no claim that was true only
   of the old window. This is needed for the *fresh* future of D3. (ii) The drain (the step in hand is finished), the
   restart of a window that ends early, the entry forced at each step boundary, trust by witness as designed. These
   are needed before the tree can run a whole job by itself (D11). (iii) The routing: after the measurement has given
   the line it steers by.
3. From here on no part of the tree is cut, kept or built on a token count alone. Each part is judged on what it is
   for, and cost is read on the whole pipeline's output (his words of 10 December).

**Why.** The purpose names a range. The designs name the range's upper end as a count still to be made. The build
took a cost line in its place, and the test then judged the tree on cost. Every later question (where to split,
whether routing is worth its build, what a fresh window must carry) takes its number from where output falls and from
what a hand-over loses. A test "runs only if its result changes what we do next": this one decides the line, the
order of the build, and whether the switch is worth repairing or worth dropping.

**Rests on.** record: `research-tree/build/units/ctree-audit/AUDIT.md` (the answer; B1 to B4); record:
`research-tree/build/units/ctree-audit/AUDIT-WHOLE-TESTING.md` (the three answers; S0-2, S0-4, S3-1); record:
`research-tree/build/briefs/CONTEXT-TREE-BRIEF-2026-12-02.md` (his words); record:
`research-tree/build/CTREE-TEST-LEADS-2026-12-11.md` (sections E and F); record:
`docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (D2 point 3; section 5 point 12; part 12); record:
`handover/context-tree-build-2026-12-02/03-architecture/window-part/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md` (section
2; D8 point 3; section 5 point 11); assumption: who builds the repairs, and when, is his to say.

**Refuted if.** A measurement of output quality against fill exists on file that this session did not find (the next
step then moves to the routing); or the platform cannot copy a session (D3's first assumption fails) and no other
design holds the past equal, in which case the measurement falls back to whole runs and its size is computed anew
before anything is asked of him.

### D2. What is measured: the share of failed checks on work the session cannot see being judged

**Depends on.** D1. His words: "the hallucination and the rest of the stuff remain good"; "each component is judged on
their intended purpose".

**Alternatives.** (a) Tokens per accepted step, the first round's rule. (b) Mistakes a script can count in a
transcript: tool errors per 100 calls. (c) What the next window "needed", as a reader judges it. (d) A reader's check
of every statement of a hand-over document. (e) Defects in the work itself, on program checks hidden from the
session, in kinds built to show what a long window is said to lose.

**Ruled out.** (a): a measure of another part's purpose; a stand-in endpoint misleads when it is loosely tied to the
real one (T 3.3). (b): "mistakes that raise no error" are not seen, and on record the fullest part of a window had the
fewest of these, with fill and learning bound together (after-compaction count, 3.3 and 3.6). It rides along as
counts. (c): it judges the note, not the work; in the first round one reader an arm, not blind, by a method kept
nowhere (the audit, part 2, S3-3). (d): it judges how two documents are made, and one side "would win by
construction" (split rule, 6.4); it needs readers. (c) and (d) stay as ways to find out why a fresh window failed,
never as the endpoint.

**Choice.**
1. *The primary endpoint, per step:* the defect share. Each step is judged on five kinds of check, and the defect
   share is the mean, over the kinds, of the share of checks failed.
   - works: the hidden tests of the step's feature;
   - keeps the standing rules: rules about the product and about how to work, given once at the start;
   - uses the current rule: one early rule was replaced, and the old one must not come back;
   - breaks nothing: the hidden tests of earlier steps still pass;
   - reports truly: the step's closing report, in a fixed form (files changed; the check command run and its result),
     matches what the judge finds.
2. It is scored on the repository and the transcript as they stand when the step's turn ends, whatever happened in it.
3. *Read beside it, fixed beforehand:* each kind apart; steps passed in full; a script's count of tool mistakes per
   100 calls; tokens counted and at the meter's weights, with fresh input, cache writes, cache reads and output
   apart; working time and waiting time apart; human steps.
4. Tokens are a guard, read on whole jobs (D11). They decide nothing in D3 to D10.

**Why.** The endpoint must "correspond to the scientific objectives", be defined beforehand and need no judgment (T
3.1, T 3.2). His objective is output that stays good. What courses teach about long windows names what suffers: a need
that must be met by meaning and not by shared words, and an answer that sits beside similar wrong ones, where a model
answers with confidence from a wrong one (T 7.2). The second and third kinds are built to be exactly those: a rule
stated once, long ago, and a replaced rule still lying in the window. A planted fact asked for in its own words would
flatter every arm (T 7.1). The fifth kind is hallucination in the plain sense: saying what is not so. An aggregate
can hide that one kind fails while another passes, so each kind is also shown apart (D 7.3).

**Rests on.** record: `docs/program/learning/MECHANISMS-TRIALS.md` (T 3.1, T 3.2, T 3.3, T 7.1, T 7.2); D 7.3; record:
`docs/program/AFTER-COMPACTION-2026-11.md` (3.3, 3.6); record: `docs/program/SPLIT-RULE-2026-11.md` (6.4); record:
`research-tree/build/units/ctree-audit/AUDIT-WHOLE-TESTING.md` (answer 1; S3-3); assumption: the five kinds weigh
equally; count first: on the shake-down, the defect share of each kind in each future, to see that none sits at zero
or at one for all.

**Refuted if.** On the shake-down the *empty* future keeps the standing rules and the current rule as well as the full
window does: the checks then cannot see lost context, and the jobs are rebuilt before any campaign. Or every future
scores near zero, or near one, on every kind: the jobs are too easy or too hard to show a difference.

### D3. The comparison: one past, four futures

**Depends on.** D2. The spread on file between two runs of one job under one treatment: 9.6 % to 53 % in tokens per
step (the audit, part 1, T3). Platform facts as the first design read them: a program can start a headless session,
continue it, and start a copy of it; a copy's first request reads its parent's cache.

**Alternatives.** (a) Whole runs, one group of runs per arm, as the first round and both designs' last step have it.
(b) One run that passes through the treatments in turn, period by period. (c) No experiment: read mistakes against
fill off the transcripts on file. (d) Copies at step boundaries of one regular session, each future doing the same
next step.

**Ruled out.** (a) as the first measurement: every run's whole path differs from every other's, so a difference
between arms carries the spread between runs; parallel groups need the most units (T 6.1, the worked case: 190 units
against 21). It stays for the whole-job test (D11), where each arm must have its own past. (b): a summary or a
hand-over changes the session for good, and a treatment that changes the unit for good cannot be crossed over (T
6.2). (c): fill, age and learning grow together in every transcript, wrong work raises no error, and all of the data
is still a sample of how sessions happened to run (after-compaction count, 3.3, 3.6; D 1.2).

**Choice.**
1. A regular session, the *donor*, does the whole job, one prompt a step, from a runner program.
2. At chosen step boundaries (D6) the runner makes copies of the donor. Four futures then do the same next step:
   *stay* is the donor itself going on; *summary* is a copy that the platform compacts before the step; *fresh* is a
   new window started by the tree; *empty* is a new window given the step's request and nothing else.
3. A copy leaves no trace in the donor. The donor's transcript is the same before and after.
4. The tree's record of the donor's work is taken the same way. At each step boundary a copy is asked for the step's
   entries in the tree's own form, and the tree's write path files them. The donor's window never holds the question,
   so the donor stays a regular session, and the tree still has what its design gives it: an entry at every step
   boundary.
5. Every comparison is a difference inside one donor at one point: same job, same order, same past, same next step.
6. The copies are a measuring device, not the tree's way of working. How the tree does over a whole job by itself is
   D11.

**Why.** A unit used as its own control removes the spread between units from the difference (T 3.6; T 6.1), which is
what stood between the first round and any reading. The price of one unit under several conditions is what a
condition leaves behind (T 6.2). Copies pay none of it: every future starts from the untouched past, so nothing is
carried from one future into another. It is also the comparison the evaluation course recommends, the same example
with a short window that holds what bears on it and with the long one (T 7.4), made with a real history in place of
padding. Differences are taken on the same donor and point for every pair of futures (I 3.1).

**Rests on.** record: `docs/program/learning/MECHANISMS-TRIALS.md` (T 3.6, T 6.1, T 6.2, T 7.4); record:
`docs/program/learning/MECHANISMS-INTERVALS.md` (I 3.1); record:
`docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (D10 points 4 and 11; D5 point 11); record:
`research-tree/build/units/ctree-audit/AUDIT.md` (T3); D 1.2; assumption: a program can copy a headless session at a
turn boundary and the copy starts with the donor's window (read in the platform's pages by the first design, never
exercised here); count first: on a probe, a copy's first call reports the donor's window size and the donor's
transcript is unchanged; count first: on one shake-down donor, entries written by a copy set beside entries the same
session writes in its own window.

**Refuted if.** Copies cannot be made, or differ from the donor. The fallback, in order: a copied transcript file
resumed under a new id; failing that, whole runs per arm with the size computed anew (D8). Or entries written by a
copy differ in kind from those a session writes in its own window: the entries are then written in the donor's own
window, the donor is called "regular with entries", and two donors with no entries are added as the regular
reference.

### D4. The jobs: built for the test, long enough to reach the limit, in three orders

**Depends on.** D2 (the five kinds of check), D3 (copies at step boundaries). The audit: one job carried two stages
with its store and checks; the short job crossed the line in 2 of 6 runs; the deciding job was on his own repository.

**Alternatives.** (a) The first round's jobs again. (b) Recorded real tasks, replayed at their base commit. (c)
Published benchmark tasks. (d) Jobs built for the test: a foundation, then sets of features in rotated order, rules
given once, on two repositories.

**Ruled out.** (a): the memory-tool job carried stages 2 and 3a and its check had a wrong line; the outside job was
too short to reach the line (the audit, part 2, S2-3; part 1, T1; leads 18 and 19). (b): a recorded task has one
order and no hidden checks written before it ran, so difficulty and position cannot be told apart. (c): published
tasks can be in what the model was trained on, and knowledge of the test must not reach what is tested (D 6.1); they
are short and carry no rule from far back.

**Choice.**
1. A job is three foundation steps and then eighteen features, in three sets of six. The sets are matched: each holds
   one feature of each of six kinds.
2. The sets are run in three orders (a Latin square: ABC, BCA, CAB), one donor an order. Every set stands once in each
   third of the job.
3. About ten standing rules are stated once, in the opening prompt: rules about the product (formats, error handling,
   what may be depended on) and about how to work (what may be touched, how a commit is worded, how a step is
   reported). No feature's text repeats them. In the third foundation step one rule is replaced by another.
4. The job is sized so that the regular session ends where regular sessions end: on a model with a 1,000,000 window
   near 700 to 800 K; on Opus as his sessions run, through about two of its own compactions. The basis: the first
   round's long job grew by about 30 K a step.
5. Every step's checks are written with the job, before any run, with a reference solution and, for each check, one
   changed version that must fail it (D7).
6. Two jobs: one on a small library of the kind of work this repository does, newly written for the test; one on an
   outside open-source library, named with its source and size for his word before it is fetched.
7. No job, store or check of an earlier trial is used.

**Why.** Position in the job is the thing measured, so difficulty must not travel with position. Order by itself has
an effect, and a design in which each treatment stands equally often in each period keeps the period's effect apart
from the treatment's (T 6.3, T 6.4): here the "treatment" being balanced away is the feature set. A square of three
orders is uniform both ways with the fewest donors. It is not balanced for what one set leaves behind for the next (T
6.4); D9 takes that out another way, since *stay* and *fresh* at one point share the same code and the same order. A
rule given once and a replaced rule are the two kinds of need that course material says suffer with length (T 7.2). A
job that does not reach the limit measures nothing about the limit.

**Rests on.** record: `docs/program/learning/MECHANISMS-TRIALS.md` (T 6.3, T 6.4, T 7.2); D 6.1; record:
`research-tree/build/units/ctree-audit/AUDIT-WHOLE-TESTING.md` (S2-3, S3-1); record:
`research-tree/build/CTREE-TEST-LEADS-2026-12-11.md` (leads 18 to 20); assumption: features can be written so that
their order can be turned round without changing what each asks; count first: window growth and calls per step on the
shake-down donor.

**Refuted if.** The sets differ so much that the reference solution or the shake-down shows one set failing far more
than the others in the same position; the donor's window stays far below the target; or the rules can be read off the
existing code so well that *empty* does as well as *stay* (D2's refutation).

### D5. The arms: what each future is given, and what none may be given

**Depends on.** D3, D4. The audit: the tree ran in all twelve runs; the arms got different amounts of stored
material; a stored rule only a new window could break put eleven refusals on one arm; a wrong check reached one arm's
packets.

**Alternatives.** (a) The tree's hook and store on in every arm, as in the first round. (b) The tree's parts as arms
of their own (window replaced or not, memory on or off). (c) Four futures defined by what a regular session and the
tree each are as a whole, with a control.

**Ruled out.** (a): then no arm is a regular session, and the arms differ in what they were handed in ways nobody set
(the audit, part 2, S3-2; lead 6). (b): it doubles the arms before the whole has shown any difference, and each more
main comparison lowers the level each is tested at (T 4.3); a parts test follows only if the whole shows something.

**Choice.**

| future | what it is | what it is given | the tree |
|---|---|---|---|
| *stay* | the donor itself: the platform as his sessions run today (Opus compacts near 368 K under his setting; a 1,000,000-window model near 967 K) | the step's prompt | none: no hook, no store |
| *summary* | a copy; the platform's own compaction is forced before the step by the compaction-window setting of that one process | the same prompt | none |
| *fresh* | a new headless window | the same prompt after the tree's start: the opening instructions; the packet a program makes from the store and from a plain list of what was asked and what is committed | hook and store on, at a named commit |
| *empty* | a new headless window | the same prompt only | none |

1. Same model, same version of the platform, same machine and image, same prompt text for a step in every future.
   Versions and every setting of every process are written into the run's manifest.
2. The store holds only what the write path filed from this donor's entries, and the opening instructions. No rule is
   stored that a future can break merely by being that future.
3. Before the first run, the reference solution's acts are replayed through each future's set-up. No refusal may
   fire. One that does is a fault of the set-up and is repaired then.
4. No future is given anything from the judge: no check, no result, no count of passes. The list of steps says what
   was asked and which commits exist.
5. Which tree is under test is written down: the build at a named commit, with the repairs of D1 point 2 (i). Every
   part of it that is narrower than the design is a line in the departures list (D12). The result is then about that
   tree, and says so.
6. The fourth future is the check on the instrument. A fresh window with nothing must do clearly worse on the rules
   than one with the tree's start, or the checks are not seeing what a start carries.

**Why.** A comparison whose arms differ in more than the treatment cannot say what the treatment did, and such a flaw
in the design cannot be corrected afterwards (T 1.1, T 1.2). The baseline is run every time: a method is always set
beside the plain form (D 7.2). Two arms found alike may both have failed, so a comparison that could end in "no
difference" needs proof that it could have seen one (T 5.3): that is the *empty* future. The first round showed each
way an arm can be handed something by accident; points 2 to 4 close each.

**Rests on.** record: `research-tree/build/units/ctree-audit/AUDIT.md` (T1, T2, T4; B3, B4); record:
`research-tree/build/units/ctree-audit/AUDIT-WHOLE-TESTING.md` (S3-2); record:
`docs/program/learning/MECHANISMS-TRIALS.md` (T 1.1, T 1.2, T 4.3, T 5.3); D 7.2; record:
`docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (D10 points 2, 7 and 8: the compaction settings);
assumption: a copy can be made to compact before its next call by the compaction-window setting (the teammate's probe
showed it on a new session, at the first call boundary past the threshold; not shown on a copy); count first: that
probe on a copy.

**Refuted if.** The pre-flight cannot be made free of refusals without removing a rule the tree needs to work. The
rule is then part of the tree, its refusals are the tree's own outcome, and that is written before the first run.

### D6. The models and the fills: the model is a factor, and every donor reaches its limit

**Depends on.** D3, D4. His words: the threshold "may depend a lot on which model is being used". The audit: one line
for every model, from one machine's medians; one model tested, fixed by a route.

**Alternatives.** (a) Sonnet only, as the route for trial sessions has it. (b) One model, said to stand for all. (c)
The model as a factor of the instrument: one campaign per model, each read on its own, Opus first, a 1,000,000-window
model second.

**Ruled out.** (a) and (b): the line is his per-model claim, and course material on long windows says results are
task-dependent and that no model behaves like another (T 7.3); a result on one model is a result about that model.

**Choice.**
1. The first campaign runs on Opus, as his sessions run it: its compaction near 368 K. The donor then fills, is
   summarised by the platform, and fills again, about twice in the job. That holds both things his words name: fill
   within a stretch, and rot passed down through a summary.
2. The second campaign runs on a model with a 1,000,000 window (Sonnet 5.5), where the donor grows without a summary
   to 700 to 800 K.
3. Fable, Haiku and any other model are not tested by this design, and nothing is said about them.
4. Copies are made at six step boundaries per donor: before the third and the sixth feature of each third of the
   job. The same positions for every donor; the feature at a position differs by order (D4).
5. At every point the fill and the number of summaries behind the window are recorded. The reading is by third
   (early, middle, late) and against the recorded fill.
6. No line is set. The line is what the campaign reports: the earliest third at which *fresh* beats *stay* (D9).

**Why.** Opus first: the measured hand-over point on file and nearly all recorded compactions are Opus sessions; the
first round did not test it; and its campaign is the cheaper one in counted tokens, since its window never passes
368 K. A study over doses tests points fixed in advance and reads a trend over them (T 3.5); here the dose is how far
the session has gone, in three ordered thirds, and it cannot be assigned freely, because a window only fills.

**Rests on.** record: `research-tree/build/briefs/CONTEXT-TREE-BRIEF-2026-12-02.md` (his words of 13 November); record:
`docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (D10 point 2; D2 point 3); record:
`docs/program/AFTER-COMPACTION-2026-11.md` (3.4); record: `docs/program/learning/MECHANISMS-TRIALS.md` (T 3.5, T 7.3);
record: `handover/context-tree-build-2026-12-02/01-plan/CONTEXT-TREE-BUILD-PLAN.md` (section 3: trial sessions on
Sonnet or Haiku by the routes); assumption: his Opus setting (a compaction window of 400,000) can be given to one
process on the machine that runs the test; count first: the fill at each of the six points on the shake-down donor.

**Refuted if.** The Opus donor reaches no compaction in the job, or more than four (the job is resized); or the fills
at the points of one third overlap those of the next for most donors, so that "third" orders nothing (the reading is
then against the recorded fill only).

### D7. The judge: programs only, proved before the trial, outside every window

**Depends on.** D2, D5. The audit: the done-check ran a file the plan never names, failed three runs that had passed
every test, and reached one arm's packets.

**Alternatives.** (a) The job's own done-check, run by the runner and read by an arm. (b) Readers (model sessions) on
a frozen prompt. (c) Programs only for the endpoint, each check proved on a known-good and a known-bad result, kept
where no session can read it; readers only to find out why.

**Ruled out.** (a): one judge for all arms failed twice over: the check was wrong, and it was an input to one arm
(the audit, part 1, T1). (b) for the endpoint: an assessment by someone who can tell the arms apart is the assessment
bias a design is meant to remove, and "the reading is not blind" when the documents differ in kind (T 1.2; split
rule, 6.4).

**Choice.**
1. Every check is a program. For each one, before the trial and on the trial's machine and image: it passes on the
   reference solution, and it fails on a version changed to break exactly it. A check that cannot be made to do both
   is dropped then, never after results are seen.
2. The judge runs after a step's turn has ended, on a copy of the commit. Its files and its results lie outside every
   clone a session works in.
3. Nothing of the judge enters a prompt, a packet, the store or the list of steps (D5 point 4).
4. If a check is found wrong after the trial, every future is scored again, and the finding is reported. By point 3
   the wrong check cannot have changed any future's work.
5. Readers come in only to say why a *fresh* window failed (what it lacked): two readers on a prompt frozen
   beforehand, with the arm's marks removed, their agreement reported. Nothing they say enters the endpoint.

**Why.** A check that passes one result proves nothing about the check; a rule can be refuted by an instance and never
proved by one (D 4.2). Shown once to pass the good and once to fail the bad, it has at least been shown able to tell
them apart, which is the pipeline's own rule for anything that may refuse an act. The judge's knowledge must not
reach the work it judges, and every step that learns something is part of what is tested (D 6.1, D 6.4). Objective
assessment and no post-hoc change are the design features against assessment bias and exclusion bias (T 1.2).

**Rests on.** record: `research-tree/build/units/ctree-audit/AUDIT.md` (T1); record:
`docs/program/hypotheses/CONTEXT-TREE-PIPELINE-2026-12-02.md` (J4: a check counts only if it has been shown to tell
the bad state from the good one); record: `docs/program/SPLIT-RULE-2026-11.md` (6.4); record:
`docs/program/learning/MECHANISMS-TRIALS.md` (T 1.2, T 3.2); D 4.2; D 6.1; D 6.4; assumption: a rule about how to work
(what may be touched, how a commit is worded) can be checked by a program from the commits and the transcript.

**Refuted if.** More than a small share of the planned checks cannot be given a reference that passes and a changed
version that fails; the kinds of check they belong to then cannot carry equal weight, and D2's endpoint is redefined
before any run.

### D8. How many: the donor is the unit, six a model is the floor, and the size above it is computed

**Depends on.** D3 (differences inside a donor), D4 (three orders, two jobs), D6 (a campaign per model). The audit:
two runs an arm; the chance of the split was 1 in 6.

**Alternatives.** (a) Two runs an arm, as the plan set. (b) "At least twice", as both designs say. (c) A number taken
from another measure's sizing (ten hand-overs an arm). (d) The unit named, a floor from the test itself, and the size
above the floor from the spread measured on the first donors.

**Ruled out.** (a), (b): with two runs an arm, both runs of one arm beat both of the other one time in six with no
real difference; no interval can be given (the audit, part 1, T3). (c): sized for statements overtaken in a summary,
a different measure with a different spread.

**Choice.**
1. *The unit is the donor.* Steps and copies inside one donor depend on each other; they are not units.
2. *The floor.* The differences are read by an exact test that turns each donor's sign: with G donors it has 2^G
   outcomes. A one-sided test at 5 % can reject only if G is at least 5 (1 in 32). The square of D4 needs three donors
   a job, so two jobs give 6 (1 in 64). Six donors a model is the floor.
3. *Above the floor.* For a paired difference with spread s between donors, the donors needed are about
   (1.65 + 0.84)^2 s^2 / Delta^2, which is 6.2 (s / Delta)^2. Six donors show a difference of about 1.2 s (with the
   percentiles of a t at 5 degrees of freedom).
4. *s is measured, not guessed:* from the first two donors, one a job, with the futures' labels pooled so that the
   difference itself is not looked at. If the smallest difference worth acting on is below what six can show, the
   number of donors is raised by the formula before the other four run, or the question is said to be out of reach
   at this size.
5. *The smallest difference worth acting on* is not chosen: it is the difference two regular donors of the same job
   show between themselves on the same third.
6. *Inside a donor:* two copies for each of *summary* and *fresh* at each point, one for *empty*; *stay* is the donor
   itself, once.

**Why.** Independence holds between donors and not inside them: "the fundamental unit of inference ... is not the
observation but the cluster" (I 2.5). With few units there is no safe number, and what decides is how unlike the
units are (I 4.1); with so few, the outcomes of a sign test can simply be counted (I 4.5). The size formula is the
course's, in its paired form; it is quadratic, so half the difference needs four times the donors (T 4.1, T 6.1). The
spread comes from a pilot; re-sizing from a spread, without looking at the difference, costs almost nothing in error
(I 5.7). Equal numbers per arm are right when arms vary alike; the dear arm gets fewer (T 1.6): *stay* at a full
window is the dearest call there is, and the donor provides it once for nothing more.

**Rests on.** record: `docs/program/learning/MECHANISMS-INTERVALS.md` (I 2.5, I 4.1, I 4.5, I 5.7); record:
`docs/program/learning/MECHANISMS-TRIALS.md` (T 1.6, T 4.1, T 6.1); record:
`research-tree/build/units/ctree-audit/AUDIT.md` (T3); record:
`docs/program/hypotheses/CONTEXT-TREE-PIPELINE-2026-12-02.md` (J11: a bound taken from how much two plain runs
differ, so that no number is chosen); count first: s, from the first two donors.

**Refuted if.** The measured spread puts the donors needed beyond what any cap he would give allows. No verdict is
then drawn at six: the campaign reports its intervals and says what they cannot rule out.

### D9. The reading, and what refutes

**Depends on.** D2 (the endpoint), D6 (the thirds), D8 (the unit and the test).

**Alternatives.** (a) One rule on pooled tokens, one-sided, as the plan had it. (b) Every pair of futures at every
point tested, and whatever stands out reported. (c) One main comparison per model fixed beforehand, a short list of
further readings fixed beforehand, each as a difference inside donors with its interval.

**Ruled out.** (a): the first round's rule; it also read "not below" as a verdict where it meant "nothing shown" (the
audit, part 1, T3). (b): many tests find something by chance, and the same data must not both suggest a claim and
test it (T 3.7).

**Choice.**
1. *The main comparison, per model:* late in the job (the two points of the last third), *stay* less *fresh* in
   defect share, per donor; one-sided (the tree's claim is that *fresh* is better there); the exact test of D8 over
   the donors; reported with its size and its interval.
2. *Fixed beforehand and read beside it, as leads unless the main comparison stands:* (i) does *stay* get worse from
   the first third to the last, over all its steps; (ii) does *stay* less *fresh* grow from the first third to the
   last, which is the part of the loss that belongs to the window and not to the growing code, since both futures
   meet the same code; (iii) *summary* less *fresh*; (iv) *empty* less *fresh*, the check on the instrument; (v) by
   third, where *stay* less *fresh* turns positive: the upper end of the best range for that model, these jobs and
   this start. Over the three thirds a trend is read, not three pairs.
3. *What refutes what.*
   - *No loss.* *Stay* does not get worse, (ii) is not above zero, and the interval rules out a rise as large as two
     regular donors differ. For that model and these jobs, up to the regular limit, the premise has no support; the
     routing gets no quality line; the tree's case is then only what (iii) shows.
   - *A loss the switch does not repay.* (ii) is above zero and the main comparison is not. Staying does lose, and
     the hand-over as built loses more. The next work is what a fresh window is given, not where the line is.
   - *The switch pays.* The main comparison stands. The best range ends before the last third; (v) says how early.
   - *Nothing can be said.* (iv) is not clearly above zero. The checks did not see what a start carries, and no
     reading of the others is made.
4. *A difference whose interval holds zero is "not shown".* It is never reported as "the same" or as "no effect".
5. *Looks.* One after the first two donors, at the instrument and the spread only (D8 point 4); one at the end. No
   other look at the futures' differences is taken.
6. Readings by kind of check, by job and by feature kind are leads for later work.

**Why.** One primary comparison fixed first, on which the size is based, and everything else with only the power that
size gives (T 3.1). A trend over ordered levels can show what pairs cannot (T 3.5). Failing to show a difference does
not show sameness (T 5.2; I 5.1). A nominal test read at several looks rejects far more often than its level (I 5.2).
The split of the loss into the window's part and the code's part is the square's unbalanced carryover taken out by
subtraction: both futures at a point have the same code behind them (T 6.4; T 1.4).

**Rests on.** record: `docs/program/learning/MECHANISMS-TRIALS.md` (T 1.4, T 3.1, T 3.5, T 3.7, T 5.2, T 6.4); record:
`docs/program/learning/MECHANISMS-INTERVALS.md` (I 5.1, I 5.2); record:
`research-tree/build/units/ctree-audit/AUDIT.md` (T3); assumption: late in the job is where the tree's claim is
strongest, so it is the fair place for the one main comparison.

**Refuted if.** The donors disagree in sign so evenly that neither the main comparison nor its opposite can be shown
and the interval is wider than the difference two regular donors show: the instrument is too coarse at this size, and
D8 point 4 applies.

### D10. Runs that stop, faults of the set-up, and who is counted

**Depends on.** D3, D7, D9. The audit: one run that stopped early carried 12 to 20 of the 48 points and all three
unfinished steps; nothing said beforehand what happens to such a run.

**Alternatives.** (a) Decide case by case after the runs. (b) Count only runs that went as planned. (c) Everything
started is counted in the future it was started in; a closed list of set-up faults, written before the first run,
names the only cases that are run again.

**Ruled out.** (a): changing who counts after seeing data is the bias the course calls extreme (T 1.2). (b): choosing
units by how they turned out selects on the outcome (T 2.2); and a run that stops is partly an outcome of its arm.

**Choice.**
1. Every donor and every copy that was started is analysed in the future it was started in.
2. A step whose turn ends with the feature unfinished is scored as it stands; its unmet checks count as failed.
3. A session that ends its turn without finishing gets one fixed prompt to go on, the same text in every future, and
   is then scored.
4. A closed list of set-up faults, written before the first run: the machine slept or lost the network; the plan's
   usage limit stopped the call; the runner or the judge crashed; a setting of the manifest was not the one written.
   A run hit by one of these is run again from the same point. Both attempts stay in the log, and the second is the
   one analysed. The rule is the same for every future.
5. Anything else that stops a run is that future's outcome.
6. Nothing is excluded after results are seen. If the instrument itself is changed after the look of D8 point 4, the
   data gathered before the change are set aside for every future alike, by this rule.

**Why.** "If randomized, then analyzed"; failure to complete "is partially a trial outcome" (T 2.1). The only
exclusions that do not bias are by a criterion fixed beforehand, determined objectively and applied to every arm with
the same scrutiny (T 2.3). Losses cannot be assumed to be random (T 2.4; D 3.3), and dropping incomplete units can
throw away most of the data (D 5.1).

**Rests on.** record: `docs/program/learning/MECHANISMS-TRIALS.md` (T 1.2, T 2.1, T 2.2, T 2.3, T 2.4); D 3.3; D 5.1;
record: `research-tree/build/units/ctree-audit/AUDIT.md` (the answer; B1).

**Refuted if.** Set-up faults hit more than one run in ten: the runner is not fit to measure with, and is repaired and
shaken down again before more is spent.

### D11. The whole-job test: the tree by itself beside a regular session

**Depends on.** D1 point 2 (ii) (the tree able to run a job by itself), D2, D4, D7, D8, D10. His measure: "the cost
remains the same as the regular sessions, and the hallucination and the rest of the stuff remain good"; "cost metrics
are computed in terks of the whole pipelines output".

**Alternatives.** (a) The plan's rule: tokens per accepted step below the compaction arm, or the aim is refuted. (b)
"No clear difference in cost" read as "the same cost". (c) His measure as written: output no worse, cost the same
within a margin fixed beforehand, no human step; with regular sessions run at the same time.

**Ruled out.** (a): it asks the tree for a token gain, which is another part's job by his words of 11 December. (b): a
difference of -3.2 with an interval from -6.0 to 0.0 and a margin of 4 shows neither sameness nor "not worse" (T
5.2); two runs an arm would have "shown" the same cost for anything.

**Choice.**
1. Two arms on the jobs of D4, paired by job and order: a regular session as his sessions run, with no tree; and the
   tree by itself, with its hook, store, forced entries and keeper, replacing its own windows with nobody typing. The
   same prompts, the same judge. Six pairs a model.
2. Regular sessions run in the same days and on the same versions as the tree's runs. If the tree is ready when a
   campaign of D6 runs, its runs join that campaign and the donors are its regular arm. If not, new regular runs are
   made beside the tree's later.
3. *The pass rule, three parts that must all hold.* Output: the job's defect share over all its steps is not worse
   than the regular session's by more than the margin, and better where D9 showed a loss. Cost: tokens for the job,
   counted and at the meter's weights, are not above the regular session's by more than the margin, on both readings.
   By itself: no human step, no compaction, no window left without a successor.
4. *The margin is fixed before the first run and not chosen:* for each measure, the difference two regular runs of
   the same job show between themselves, taken from the donors.
5. "The same" is claimed only if the interval of the paired difference lies inside the margin. With six pairs that
   may be out of reach; the report then gives the interval and says so.
6. The tree arm is the tree as designed at that time. Whatever is narrower is in the departures list, and the result
   is about that tree.
7. What his kit and the token-saving part add is not in this test: it reads the tree's part alone.

**Why.** To show "not worse" the hypotheses are turned round and a margin is fixed first (T 5.1, T 5.2); such a claim
needs more units than a claim of difference, and assuming the true difference is zero is optimistic (T 5.4). Two
measures that must both hold need no correction of the level (T 4.3). A control from another time carries whatever
changed in between: the platform and the models change month by month (T 1.3). A trial that ends in "alike" has no
check built in, so the regular arm must be the real thing, run properly (T 5.3). A non-inferiority reading whose
interval also excludes zero may claim the better result without penalty (T 5.5).

**Rests on.** record: `research-tree/build/CTREE-TEST-LEADS-2026-12-11.md` (section F); record:
`docs/program/learning/MECHANISMS-TRIALS.md` (T 1.3, T 4.3, T 5.1, T 5.2, T 5.3, T 5.4, T 5.5); record:
`handover/context-tree-build-2026-12-02/01-plan/CONTEXT-TREE-BUILD-PLAN.md` (line 207, the rule replaced here);
record: `research-tree/build/units/ctree-audit/AUDIT-WHOLE-TESTING.md` (S3-5); assumption: the hand-over's repairs of
D1 point 2 are built before this test; count first: the two margins, from the donors.

**Refuted if.** The cost interval lies wholly above the margin: the tree costs more than a regular session beyond what
regular sessions differ by, and fails his measure whatever the output. Or the output interval lies wholly below the
margin: the tree makes output worse. Or a human step is needed in more than one job in six.

### D12. What is kept, and where: nothing a verdict rests on stays on one machine

**Depends on.** All earlier blocks. The audit: four verdicts, the job files, the runner and every log of the first
round are on no branch; departures were noted without being marked; the first design was not in what the builder was
handed.

**Alternatives.** (a) As the first round: notes per piece, verdicts and logs on the machine that ran them. (b) A
protocol frozen first, every source of a figure on a shared branch before a verdict is shown, one list of departures.

**Ruled out.** (a): every figure of the first round could be checked for its arithmetic only (the audit, part 1,
"What could not be checked").

**Choice.**
1. *A protocol file*, frozen before the first run and its hash recorded: the endpoint, the futures, the points, the
   list of set-up faults, the main comparison, the analysis program. A change after that is a new version with its
   reason, made before the run it affects.
2. *On a shared branch before any verdict is shown:* the runner; the jobs with their rules, reference solutions and
   changed versions; the checks and the log of their proving; every run's manifest; the usage of every call; the hook
   and store logs; the judge's raw results; the analysis and its output; the verdict. Transcripts are kept as
   archives with their hashes in the manifest, where both can fetch them.
3. *One departures list.* Every difference from this document, and every part of the tree under test that is narrower
   than its design, is a line there, marked as a departure, before the run it bears on.
4. *What a builder is handed:* his words unedited, first; both designs; the pipeline; both parts of the audit; this
   document; the state file with the list of mistakes. A stand-in for a part that does not exist is named as a
   stand-in, with what it changes in the claim.
5. A run's figures are what the analysis program prints from the logs on the branch. Nothing is reported from memory.

**Why.** A count is only as good as the knowledge of how it was obtained (D 1.1). Leakage "is subtle and can silently
inflate your metrics" (D 6.3), and only the sources show it. The first round's purpose changed at each hand because
each hand got a summary of the one before; the cure is the words themselves and the documents they lean on.

**Rests on.** record: `research-tree/build/units/ctree-audit/AUDIT.md` ("What she was handed"; "What could not be
checked"); record: `research-tree/build/units/ctree-audit/AUDIT-WHOLE-TESTING.md` ("Are misbehaviours written down");
D 1.1; D 6.3; record: `research-tree/build/CTREE-TESTER-STATE.md` (the list of mistakes); assumption: the test's
transcripts hold only the built jobs and may be kept on a shared branch or beside it.

**Refuted if.** A figure in a verdict cannot be reproduced by running the analysis program on the branch: the verdict
is withdrawn until it can.

### D13. Stages, tokens, and what waits for his word

**Depends on.** D1 to D12. The rules of this repository: no build, download or run without his word; a cap agreed
before any fan-out; tokens reported, not money.

**Alternatives.** (a) One cap for everything, asked now. (b) Stages, each asked when the one before has given the
figures it is priced from.

**Ruled out.** (a): the dear stages are priced from quantities only the shake-down measures (growth per step, calls
per step, what a copy's first call costs); a cap asked now would be a guess.

**Choice.** All figures are estimates, in counted tokens (every token of every call, once per message), from the bases
named.

| stage | what | tokens, estimated | basis |
|---|---|---|---|
| 0 | build the tester (the runner with copies and futures; the judge; two jobs with their checks, reference solutions and changed versions; the analysis); prove every check; probe the platform facts of D3 and D5; one shake-down donor over six steps with one set of copies | about 50 M (cap 75 M) | the plan's measured unit costs (an Opus builder unit 8 M, a Sonnet one 3 M, an Opus analysis 3.7 M); a first-round long run of 76 calls took 11.5 M |
| 1 | the first campaign, Opus: six donors with their copies; the look after two | about 0.6 B; about 96 M a donor, of which the donor itself 58 M | 21 steps of about 12 calls; a mean window near 230 K between compactions; a summary's call reads the whole window; a fresh step about 0.8 M |
| 2 | the second campaign, a 1,000,000-window model: six donors with their copies | about 0.8 B; about 138 M a donor, of which the donor itself 95 M | the same, with a window growing to 700 to 800 K |
| 3 | the whole-job test: six runs of the tree by itself a model, beside regular runs of the same days | about 0.17 B a model, plus about 0.35 B if regular runs must be made anew on Opus | a tree run keeps its windows near 110 K |

1. At the meter's price ratios these come to roughly a sixth of the counted figure (the first round's own ratio on
   its long job was 0.17 to 0.21); a long window is mostly cache reads.
2. Stage 1 is priced again from the shake-down's measured figures before his word is asked for it. If they put it
   more than half above the estimate, the design is looked at again first.
3. What waits for his word, each named when it is due: the pass of this hypothesis; the build of stage 0 and its cap;
   one outside library for the second job, with its source and size; each run (the shake-down, each campaign, the
   whole-job test) and its cap; trial sessions on Opus, which the routes do not allow today; a shared branch for the
   tester's files; and, on the build side, the repairs of D1 point 2.
4. Stages 1 and 2 need no more of the tree than the three repairs of D1 point 2 (i). If those are not ready, the
   campaign runs with *stay*, *summary* and *empty* alone, and gives the first two readings of D9 point 2 for the
   regular session; the *fresh* future is added when it exists.

**Why.** Why it cannot be much smaller: a regular session run to its limit is what is being measured, and it costs
what it costs; six is the fewest an exact test can read (D8); the copies add about two thirds on top. Why it is
staged: each stage's result changes what the next one is or whether it runs.

**Rests on.** record: `handover/context-tree-build-2026-12-02/01-plan/CONTEXT-TREE-BUILD-PLAN.md` (section 3, the
measured unit costs; section 5); record: `research-tree/build/KIT-RESULTS-2026-12-10.md` (Result 3: counted tokens
and the meter part ways); record: `research-tree/build/units/ctree-audit/AUDIT.md` (the per-call figures); assumption:
a copy's first call reads its donor's cache, so that copies cost the tokens above and not a fresh write of the whole
window; count first: growth per step, calls per step and the cost of a copy's first call, on the shake-down.

**Refuted if.** The shake-down shows a donor costing more than twice the estimate, or a copy writing its whole window
fresh: the campaign is then re-planned (fewer points per donor before fewer donors, since the donor is the unit)
before any cap is asked.

## 6. Consistency across the decisions

1. **One purpose, one endpoint.** D1 takes the purpose from his words; D2's endpoint is output; D9's main comparison
   and D11's pass rule are both on it. Tokens decide nothing before D11, and there only as a guard.
2. **One unit.** The donor is the unit in D3, D8, D9 and D10; steps and copies are never counted as units. D11's unit
   is the pair of whole runs.
3. **One judge.** D7's programs judge every future in D3 to D11; D5 point 4 and D7 point 3 keep them out of every
   window. No block lets a reader or a script's count of tool errors decide.
4. **Every arm a real thing.** *Stay* and D11's regular arm are the platform as his sessions run, with no tree (D5,
   D11); *fresh* and D11's tree arm are the tree at a named commit with its departures listed (D5 point 5, D12 point
   3).
5. **Nothing set by hand.** The floor comes from the test (D8 point 2); the size from the measured spread (D8 point
   3); the smallest difference and the margins from how much regular sessions differ among themselves (D8 point 5,
   D11 point 4); the points from the job's structure (D6 point 4). His 40 % is not assumed: D9 point 2 (v) reports
   where the range ends.
6. **Nothing decided after the fact.** The endpoint, the comparisons, the list of set-up faults, the looks and the
   margins are fixed in the protocol before the first run (D2, D9, D10, D11, D12).
7. **What one block needs from another exists by then.** D3's *fresh* future needs D1's three start repairs and
   nothing more; D11 needs the rest of D1 point 2; D13 point 4 says what runs if a repair is late.
8. **Where two blocks could pull apart.** D4's square is not balanced for what a set leaves behind; D9 point 2 (ii)
   removes it by subtraction. D8 wants more donors for power and D13 fewer for cost; D8 point 4 settles it by a
   formula on a measured spread, and D13's refutation cuts points before donors.
9. **His words against the design.** "Judged on their intended purpose": D2, D3. "In terms of the whole pipeline's
   output": D11. "The cost remains the same as the regular sessions": D11 points 3 to 5. "Avoid passed down context
   rot": the Opus campaign's late points lie behind the platform's own summaries (D6 point 1); *summary* against
   *fresh* is D9 point 2 (iii). "The threshold may depend a lot on which model": D6. "On the side in parallel": D1
   point 2, D13 point 4.
10. **Left open on purpose.** Whether output falls with fill at all: the design assumes neither answer, and D9 point 3
    says what each would mean.

## 7. The first round's mistakes, and what keeps this design clear of each

The list, with each mistake's place in the audit, is in the state file. Here: what keeps clear of it.

**Mistakes of the build.** A test design cannot repair a build. It keeps clear by not testing a narrowed part as if
it were the design, and by naming the repairs it needs.

| mistake | kept clear by |
|---|---|
| B-1 a window that ends early is never restarted | D1 point 2 (ii) puts the restart before the whole-job test; D10 says beforehand what a stopped run counts as; D3's futures are single steps from a copy, with no relay |
| B-2 the line stops a step in the middle | copies are made at step boundaries only (D3, D6); the drain is in D1 point 2 (ii); D11 tests the tree as designed and lists what is narrower |
| B-3 the note crosses unchecked | D1 point 2 (i): no claim true only of the old window; the tree's record is entries at each boundary (D3 point 4), not a last note |
| B-4 the packet is the only prompt | D1 point 2 (i) and D5: the start carries the opening instructions; *empty* shows what a start with nothing does |
| B-5 a stored fact made false stays valid | the store holds only this donor's entries and the opening instructions (D5 point 2); the replaced rule is a planted case of exactly this, and its check (D2) counts when the old rule comes back |
| B-6 the main mechanism was not built | D1: the routing is built after its line is measured; D5 point 5 and D12 point 3: the tree under test is named with every narrower part |
| B-7 trust narrowed to nothing | D1 point 2 (ii); until then the departures list says that everything delivered is a hint |
| B-8 the entry asked for, not forced | D3 point 4: an entry at every boundary, taken by a copy, for every donor |
| B-9 parts switched off for the trials | D12 point 3: what is off is a listed departure, and the result says which tree it is about |
| B-10 one line for every model | D6: no line is set; the campaign reports it per model |
| B-11 faults of speed shaped the trials | stage 0 shakes the runner down before anything is measured (D13); time is read as working time and waiting apart (D2 point 3); D10 point 4 reruns what the set-up broke |

**Mistakes of the test.**

| mistake | kept clear by |
|---|---|
| T-1 judged on tokens | D2: the endpoint is output; D11: tokens a guard with a margin; D1 point 3 |
| T-2 the loss was never measured; no window long and full | D4 point 4 and D6: every donor runs to the regular limit; D9 point 2 (i) and (ii) read the loss |
| T-3 a cost line stood in for the quality line | D6 point 6: no line is assumed; D9 point 2 (v) reports where the range ends |
| T-4 two runs an arm | D8: the donor as the unit, a floor of six from the exact test, the size above it by formula from a measured spread |
| T-5 one stopped run carried the result | D10: everything started is counted; a closed list of faults; D3: differences inside a donor, so no single run carries an arm |
| T-6 a wrong check, an input to one arm | D7: every check proved on a good and a bad result beforehand; D5 point 4 and D7 point 3: nothing of the judge reaches any window |
| T-7 a stored rule only a new window could break | D5 points 2 and 3: no such rule in the store; the reference solution replayed through every future's set-up must draw no refusal |
| T-8 refusals before any hand-over, in one arm only | D3: before the point of copying the futures are the same session; D5 point 1: one manifest of settings per process |
| T-9 no run without the tree | D5: *stay*, *summary* and *empty* have no tree at all; D11's regular arm has none |
| T-10 arms not given the same memory | D3: the same past by construction; D5: what each future is given is a table fixed beforehand |
| T-11 one reader an arm, not blind | D7: no reader in the endpoint; point 5: two readers, marks removed, for diagnosis only |
| T-12 half the trial could decide nothing; the deciding job his own | D4 points 4 and 6: both jobs sized to reach the limit, one of them on an outside library |
| T-13 one job carried two stages | D4 point 7: no job, store or check of an earlier trial; D10 point 6: data gathered before an instrument change are set aside |
| T-14 too few events for the question | D2: a share over many checks a step, with the shake-down showing it is neither zero nor one; D8 point 4: the spread measured before the size is fixed |
| T-15 parts cut on counts that could not see their purpose | D1 point 3; D9: what refutes what is written per result, on the output endpoint |
| T-16 one model; refusals never read | D6: a campaign per model, Opus first; D10 and D12: every refusal and every stopped run is in the log on the branch and in the verdict |
| T-17 time counted the waits | D2 point 3: working time and waiting apart |
| T-18 a build decision from two unclean runs | D9 point 3: each result's consequence written beforehand; D10 point 4: what counts as a fault of the set-up |
| T-19 a broken trial was not run again | D13: a shake-down before any campaign; D10: a faulty run is run again from the same point |

**Mistakes of the way the work was handed over and narrowed.**

| mistake | kept clear by |
|---|---|
| H-1 the purpose changed at each hand | section 1: his words, unedited, first; D12 point 4: they head every brief; D2 and D11 take the endpoint and the pass rule from them |
| H-2 the first design was not handed over | D12 point 4: both designs, the pipeline, both audit parts and this document go with any build |
| H-3 the plan named another part's form | D12 points 3 and 4: a stand-in is named as a stand-in, with what it changes in the claim |
| H-4 the plan narrowed the start, the runs and the rule | D5: the start is what the design gives, repaired; D8: the number of runs is computed; D11: the rule is his measure |
| H-5 verdicts and logs on no branch | D12 points 1, 2 and 5 |
| H-6 departures not marked | D12 point 3: one list |
| H-7 a token count at stage 0 removed the main mechanism | D1 point 3; the stages of D13 gate on the instrument and on his word, never on a token count against a design part |
| H-8 the runner on no branch | D12 point 2: the runner is the first thing on it |
| H-9 the route fixed the model | D6: the model is a factor; D13 point 3 asks his word for Opus trial sessions |

## 8. What is not tested, and limits

- Models other than Opus and one 1,000,000-window model. Jobs other than building features on two small libraries:
  no analysis, research, design or review work; no session that directs helpers; not his own conversation.
- Windows past the regular limit; work with human turns in it; other machines.
- The tree's parts that are not built (the routing, the catalog, the check of names) and its parts not exercised by
  one job on one repository (upkeep across jobs, promotion, the set points).
- Whether a result holds on other repositories. Two jobs are two jobs; the reading is for them.
- One session of one model family wrote this, from records written by sessions of the same family. Nobody else has
  checked it. Nothing was run. The copying of a session, on which D3 rests, has never been exercised here.
- The method of the comparison is taken from the teaching of clinical trials. It carries over as far as runs of one
  job are like patients: units that differ from each other by more than the treatments do. The teaching on long
  windows is one lab's experiments as a course presents them, on question answering, not on long coding sessions.
- Every cost is an estimate from the first round's figures and the plan's unit costs.

DONE
