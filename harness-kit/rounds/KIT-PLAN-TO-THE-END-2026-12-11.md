# The kit from here to its end: stages, sessions, and what runs side by side (11 December 2026, 20:15 UTC)

Written by the kit's coordinating session (b06c3d2b, Fable) on the owner's word. It is the orchestration document
for the work from here (the ruling r57-0034: the tree is planned before any session starts). The picture of it:
`research-tree/build/units/kit-plan/plan-to-the-end.svg`. Facts: `research-tree/build/KIT-CURRENT-FACTS.md`. Rules for
every start: `harness-kit/ORCHESTRATION.md`. **Nothing in this plan is started by this file: every wave needs his
word, with its cap.** Marks: [m] measured, [c] computed, [mine] this session's reasoning, [record] from a named file.

## 1. His words (verbatim, they outrank this file)

After the two measurements of 11 December were reported to him:

> Okay, yes, that is a very good observation that it is so extremely fast because it remembers the code because it's been trained on it. So yes, the measurements and the testing should be code on it on code that it has never seen before. Yes, well played, and plan out our next things accordingly, like properly, how we're going to carry forth all of the planning and testing and wrapping it all up and the end, like how so, like then we'll start the sessions and how much we can do it in parallel, etc., etc.

His standing rulings are verbatim in section 1 of `research-tree/build/briefs/KIT-CUT-MEASURE-2026-12-11.md`: no test
on a job a plain session does in minutes; a job's length is never a cause of a speed-up; a thing is named by what it
is. And: "I just wanted to keep progressing and work properly ... not just become idle and waste time."

Read as [mine]: every further measurement and test is on code the models have not seen. He wants the whole road in
one plan: the stages, where each can stop, which sessions run, what runs at once, and how it ends.

## 2. Where it stands (the facts file has the figures)

- The pipeline and its formula are on paper; nothing is built; neither design is passed by him.
- On three stretches of well-known code the jobs split well under real plans, and a plain session finished two of
  them in 17 and 26 minutes, written largely from recall: by the formula the pipeline does not pay there [m].
- Not once has a job been seen on which a plain session is slow. The jobs timed so far took 4.5, 17 and 26 minutes.
- Twenty of the formula's forty inputs are assumed; three were measured this evening and differ from what was
  assumed (the planner's time, the time to the first edit, the tokens a minute of a plain session).

## 3. The three ways it can end

1. **The speed-up holds.** The pipeline is built, tested on about twenty jobs in code the models have not seen, and
   written up; the kit is packaged for a second person.
2. **There is nothing to win.** On code the models have not seen a plain session is fast, or its time does not go
   into writing places. The speed claim stops with a written result that says what was measured and what was not.
   The formula with its measured baseline and its gate can still be a short paper [record: the paper plan, 2d]. The
   work moves to the parts judged on other measures: the session tree (quality at the same cost), the token part.
3. **The inputs say a job pays, and the run by hand does not.** Then the design is wrong at a stage the run names:
   one repair from that stage's field, or stop.

## 4. The stages, each with the point where it can stop

Every stage: what it answers, what runs, what it gives. No stage is sized by hours; jobs are chosen by how they are
built and what a place costs.

**Stage 1. Is there a target at all? (no timed run; three sessions at once)**
- 1a. How his own long tasks really ran: from the session logs on this PC, for each long task its working minutes,
  seconds a place, and where the time went (writing, reading, waiting on commands and tests, the rest). Card
  task_eb697d0c is ready.
- 1b. Where test jobs in unseen code can come from: which of his own repositories have tests that can judge a
  change, and which past changes in them are large and covered by tests; and, as a second source, changes in public
  repositories made after the models' training ends (a list only; nothing fetched).
- 1c. The formula's three newly measured inputs put in, and the pass line computed for any job (places, share
  through one hand, the suite's seconds) and no longer for three fixed jobs, so that stage 2 chooses by a computed
  need.
- **Stop or go 1** [c; corrected on 12 December by stage 1c, which found that the first wording joined two
  conditions that do not fit]: with a share w of a task's working time able to run side by side at k times the
  speed, the whole gains 1 / ((1 - w) + w / k). A long task goes on if its places, at its plain pace, reach a k of
  at least w / (w - 1/3), read from the pass line at that target; with w of a third or less it never pays.
  Otherwise the second ending.
- **What stage 1 gave (12 December; the facts file has the figures)**: long tasks exist and are slow per place (21 s
  at the middle), but only 9 % of their time is writing and 38 % the model's own work; about half is commands. The
  typical long task does not reach the rule. A narrower set can: at most 33 stretches (61 working hours), builds of
  two of his products, with 60 % of the time in the model's own work. **Verdict [mine]: go on, on that narrower
  target, with the ceiling said: about 2.5 times there, about 1.5 on the typical long task, before fixed costs.**
  Beside the plan: the largest slice of his long sessions is commands and waits, a bottleneck of its own.

**Stage 2. The test jobs (one session; its own check runs use at most four slots)**
- Four to six jobs in unseen code, chosen by structure from 1a to 1c: at least two that the pass line says can pay,
  one that should not (tied, or fast for a plain session), from at least two repositories. Each job: the base
  commit, the request in its author's own words, a judge (tests that fail on the base and pass at the end), a
  container, the list of tests that fail anyway. The packet's scripts exist (the first packet; the timing run's).
- **Stop or go 2**: fewer than three jobs with a working judge means the second source (public changes after the
  training ends: a download to be named) or judges written for his own jobs, each priced before it starts.

**Stage 3. The two inputs on those jobs (timed: one run at a time on this PC)**
- 3a. The plain session first, because it is the cheap way to rule a job out [m: this evening a fast job cost 9 to
  19 M and one run decided it]: one run a job, a second only where the first does not decide.
- 3b. Three plans a job, only on the jobs whose pace passes: the split, as measured this evening.
- For each job the formula's figure is sealed from its pace and its split before stage 4.
- **Stop or go 3**: at least two jobs pay by the sealed figures (the gate leaves the plain session, median speed-up
  at least 1.5). Otherwise the second ending.

**Stage 4. The formula's first real test, without the full build**
- The route the gate takes on large jobs, done by hand: sessions on the plan's groups, the first kit's landing
  program, one whole check. On one job that pays and one that should not, two runs a side, against the sealed
  figures. A second paying job only if the first holds.
- **Stop or go 4**: on the paying job the measured speed-up is at least 1.5 with the job's tests passing on both
  sides, and the sealed figure lies within the spread of two runs; the other job comes out as predicted. If the
  speed is missing: the third ending. If the speed is there and the figure is off: the formula is repaired once.

**Stage 5. His pass of the design, the build plan, the build.** The two design documents, with the measured inputs,
are put to him. The build gets its own orchestration document before any builder starts (r57-0034), the route of
stage 4 first, then whatever the formula says pays on his jobs. Built parts are used: the first kit's landing and
queue programs, the counting programs, this evening's planning and timing scripts.

**Stage 6. The test sized for a paper.** About twenty jobs in unseen code, three runs a side, at least three
repositories, a plain session and Claude Code's own helpers side by side as the two baselines, every figure sealed
before its run [record: the paper plan and its bar].

**Stage 7. Wrapping up.** The papers (the formula with its measured baseline and gate after stage 4; the pipeline
after stage 6); the kit packaged with every measurement beside it; the record book's entries; the commits and the
pull request to the shared line; one page that shows the whole result.

## 5. The sessions: role, model, tokens, and when each starts

Kinds and models by the tier routes. Limits carry their basis. A limit marked "at the gate" is computed from the
stage before it, because it depends on which jobs remain.

| stage | session | role | kind, model | token limit (expected; basis) | starts |
|---|---|---|---|---|---|
| 0 | the commit of 11 December's documents | helper of the coordinator | run, Sonnet | 2 M (1.4; a Sonnet runner 0.4 to 1.1 M, r57-0173) | on his word "commit", beside wave 1 |
| 1a | how his own long tasks ran | leaf | analyse, Opus | 12 M (9; the day's analysis sessions 6 to 11 M) | wave 1 |
| 1b | where unseen test jobs can come from | leaf | collect, Sonnet | 8 M (5.5; collect 3.2 M and run 1.4 M medians, hc1-0110, for two sources) | wave 1 |
| 1c | measured inputs in; the pass line for any job | leaf | analyse, Opus | 8 M (6; the figures redone on 11 December had 6 M) | wave 1 |
| 2 | the packet of test jobs | orchestrator with Sonnet helpers | orchestrate, Opus | 25 M (20; this evening's preparation used about 10 M for three jobs whose packet existed) | after stop or go 1 |
| 3a | plain sessions timed | leaf that runs scripts | run, Sonnet; the timed sessions are plain Claude Code on Opus 5.5 | at the gate: 0.6 M a minute of plain session [m: 8.6 M in 16.9 min, 18.5 M in 26.2 min] plus 10 M | after stage 2 |
| 3b | three plans a job | leaf that runs scripts | run, Sonnet | 6 M a job (a plan 0.84 to 2.91 M [m], three of them, and 2 M) | after 3a, on the jobs that pass |
| 4 | the route by hand against the plain session | orchestrator | orchestrate, Opus | at the gate: each run about 1.2 times the plain run's tokens [c, the formula's count], and 30 M (the first run by hand's coordinator) | after stop or go 3 |
| 5 | the build | by its own orchestration document | there | priced there (an Opus builder unit took a median 32.3 M, r57-0173) | after stop or go 4 and his pass |
| 6 | the large test | by its own plan | there | 2 to 7 B in the paper plan; computed again from stages 3 and 4 | after the build |
| 7 | writing up | writer and one review | analyse, Opus | 20 to 30 M (the paper plan) | after stage 4, again after 6 |

Not measured: that Sonnet runs stages 3a and 3b as well as Opus did this evening. The scripts and the rules are
written; the first job of each is watched by the coordinator before the rest go.

The coordinator is one session on the scarce model, kind orchestrate-deep, and only coordinates: it writes briefs
that point at files, starts each wave on a turn he types, checks every result in its files before the next wave,
keeps the facts file, and reports in a few lines with a page. Its hand-over line is a window of about 250 to 270 K
[m, r57-0171]; this session is at 660 K, so **it is cleared before wave 1** and takes up from
`research-tree/build/KIT-POSITIONS-STATE.md`.

## 6. What runs side by side [c, by the decision rule r57-0414: the smallest of the limits]

- **Tokens are the limit that binds.** On the evening of 11 December the week stood at 73 % for all models and 83 %
  for the scarce one, the reset on 17 December 06:00 UTC. At about 15 M tokens a point [m: 11 to 19 by the day's
  readings] the 27 points left are about 400 M, for everything he does. Spread evenly that is about 75 M a day
  until the reset. Later demand is protected: this work plans on at most half of what is left this week.
- **The machine**: a timed run needs it quiet, so timed runs go one at a time and nothing heavy runs beside one.
  Sessions that only read, count and write can run at once; their width is set by tokens, not by the PC.
- **The scarce model**: only the coordinator, with a small window. Everything else on Opus or Sonnet.
- **His approvals**: one cap question a wave; a download named once a stage.

| when | what runs | at once | tokens |
|---|---|---|---|
| now, wave 1 | 1a, 1b, 1c, and the commit | three sessions and one helper | 30 M |
| then, wave 2 | the packet of test jobs | one session, check runs on four slots | 25 M |
| this week, as the daily amount allows | the first plain runs of stage 3a | one timed run at a time | about one run a day |
| after the reset on 17 December | the rest of stage 3, then stage 4 | one timed run at a time | stage 3 about 200 to 600 M, stage 4 about 200 to 400 M, by how long the jobs run |
| after stop or go 4 | his pass, the build, the large test, the papers | by their own documents | weeks of allowance |

Through stop or go 4 the plan costs about 0.5 to 1.1 B tokens [c, wide: it turns on how long the unseen jobs take a
plain session, which is the thing being measured]: about one to two weeks of the allowance beside his other work.

## 7. What is not in this plan

- No build before stop or go 4. No test job in well-known code (one well-known job is timed again only as the
  anchor of the comparison in section 9). "Nothing on the teammate's machine" stood here until 12 December; section
  9 replaces it on his word.
- No job chosen or explained by its hours.
- No design question put to him: each gate's rule is written here, and each cap is computed and asked once.

## 8. Where this plan is weak [mine]

- His logs may not cut cleanly into tasks (he steers his sessions). Then 1a says "not shown", stage 2 chooses by
  1b and 1c alone, and the first real pace comes from stage 3a at a higher cost.
- His repositories may lack tests that can judge a change. Then stage 2 needs the second source, which is a
  download, or judges written for his jobs.
- One PC: stages 3 and 4 run one timed run at a time, so they take days, not hours.
- A plain run on a truly long job is dear (about 0.6 M tokens a minute): the week's allowance, not the plan, sets
  the pace of stage 3.
- The models may change during these weeks; a baseline measured before a change is said to be so.

## 9. Added 12 December 2026, 11:45 UTC: his teammate tests on her own code, beside this plan

His words (verbatim, about 11:35 UTC on 12 December):

> also i need to give this design to my teammate so she can test is on her proijects unseen by the model so we have diversity in testing instead of opensource repos etc and see if models how much faster on unseen repos and opensource ones, will have to transfer the work into  a folder in github and give her the proper plan with our finding and for her to avoid failure modes

And a few minutes later, leaving:

> im going for a bit dont stall keep on with the stages and make appropriate decisions on my behalf

Read as [mine]: a second lane beside stages 2 to 4, on her machine, her account and her own repositories, with the
same stages and the same stop rules, so that the test jobs come from more than one person's code; and, on one
machine, the pace on well-known code beside the pace on code the models have not seen. While he is away the
coordinator decides what a stage needs in order to go on, by this plan's own rules, and writes each decision down
(what that covers and what stays his: the last section of `research-tree/build/KIT-POSITIONS-STATE.md`).

- What she gets: one self-contained folder in this repository on his pushed line: the design, what was found, her
  road (stages 2 to 4 turned to her side, each marked with whether it has run here), the faults already made, the
  protocol, the tools, sealed predictions, and the message he sends. Brief:
  `research-tree/build/briefs/KIT-HER-TEST-PACKET-2026-12-12.md`.
- One session prepares it: orchestrate, Opus, Sonnet helpers, 16 M (expected 12; the two earlier packets took about
  5.7 and 11.5 M). It runs beside stage 2: it reads and writes only, so it does not disturb a timed run.
- Her results count towards stop or go 3 and 4 and towards stage 6's "at least three repositories". A figure from
  her machine is said to be from her machine; her code and its names stay with her, only numbers come back.
- Nothing in this plan waits for her: the stages here go on.

DONE
