# Brief: the session tree tester, stage 0 (build and shake-down), 2026-12-11

orchestrate (Opus, high effort)
Deliverable: research-tree/build/ctree-tester/STAGE-0-RESULT.md
token limit 75 M (expected about 50 M, basis r57-0173)
State file: `research-tree/build/CTREE-TESTER-BUILD-STATE.md`, with a line `Session <first 8 characters of your
session id>` and a line `Cap 75 M tokens`.

Written by session ccfa6728, which wrote the plan. The owner's words outrank this brief and the plan.

## His words (unedited)

11 December 2026, on what he wants:

> The two subsessions are completed. What's the next step in the session tree work? That's what I'm getting at. And if
> we can get that, if we know what's the next step and how to like properly work out the session tree tester, etc., then
> like we should do that as well, and on the side in parallel, no.

> Yes, I agree. Starting it with the 15 million cap, and also it has to be clear on it such that it doesn't make the
> same mistakes that the teammate made when doing this.

10 and 11 December 2026, on how the tree is judged:

> the switch thing where new session with a note will obviously reduce tokens its meant as a technique to avoid
> passed down context rot

> so the testing was not done properly and must be redone properly where each component is judged on their intended
> purpose and cost metrics are computed in terks of the whole pipelines output right

> Even though cost is secondary, the ideal measure is that the cost remains the same as the regular sessions, and the
> hallucination and the rest of the stuff remain good. And this context management, uh, automation and pipeline whole
> will have to work along with the harness kit, all the parallelization stuff we're doing with speed up. And then
> we'll have another segment that will get us uh, token saving. So we'll have different parts in the whole bigger
> pipeline that will each contribute in their own way. Are you understanding? Do you get it?

11 December 2026, on the plan, in answer to "approve: pass the session tree tester plan as written?":

> Pass it

## What he has agreed, and what he has not

- Passed, as written: the plan, `docs/program/hypotheses/CONTEXT-TREE-TESTER-HYPOTHESIS-2026-12-11.md` (ruling
  r58-1019; its pass file is beside it). Do not edit it: any change voids the pass. If you find it wrong somewhere,
  write that in your result and bring it to him. Do not build round it.
- By starting this session: stage 0 of the plan (D13) and its cap of 75 M tokens, with the small probe sessions and
  the shake-down's sessions on Opus. Write the time he started you into your state file.
- Not agreed. Each is asked when it is due, with its particulars, as one question that starts "approve:" or "cap:":
  1. the outside open-source library for the second job: its name, source and size, before anything is fetched;
  2. who builds the repair to what a fresh window is given (D1 point 2 (i)); see "The fresh future" below;
  3. pushing anything; any install or download; anything past the cap; any run of stages 1 to 3.
  Go on with what does not depend on the answer. Never wait silently.

## What stage 0 is (D13 of the plan)

1. Build the tester: the runner (a donor session run a step at a time; copies at step boundaries; the four futures;
   a manifest of every process's settings; the usage of every call), the judge, the two jobs with their standing
   rules, hidden checks, reference solutions and one changed version per check, the analysis program, the protocol
   file and the one departures list (D2 to D12).
2. Prove every check on the reference solution and on its changed version (D7 point 1). Replay the reference
   solution's acts through each future's set-up: no refusal may fire (D5 point 3).
3. Probe the platform facts the design assumes and has never exercised here: a copy of a headless session at a turn
   boundary starts with the donor's window and leaves the donor's transcript unchanged (D3); a copy can be made to
   compact before its next call (D5); a copy's first call reads the donor's cache (D13).
4. One shake-down donor over six steps with one set of copies, on the first job, on Opus as D6 has it. Count what
   the plan's "count first" lines ask (D2, D3, D4, D5, D6, D13).
5. Price stage 1 again from the measured figures (D13 point 2).

Not in stage 0: any campaign, any reading of a difference between futures as a result about the tree, any verdict.

## Order

1. Read, yourself and in full: the plan (all thirteen decisions and sections 6 to 8);
   `research-tree/build/CTREE-TESTER-STATE.md` (the first round's 39 mistakes, each with its place in the audit);
   `docs/program/learning/MECHANISMS-TRIALS.md`; `harness-kit/ORCHESTRATION.md`; `CLAUDE.md`; `library/INDEX.md`;
   `research-tree/build/ENFORCEMENT-TABLE.md` (what each hook here refuses). Then, at the places your decisions lean
   on, what D12 point 4 says a builder is handed: both designs, the pipeline, both parts of the audit (their paths
   are in the plan's "Rests on" lines).
2. Write a priced plan of units into your state file: each unit's kind, model, output file and limit line with a
   measured basis. The sum, with the cost of your own window, stays under the cap. If it cannot, stop and ask
   ("cap:").
3. The probes first. The whole design rests on copying a session, so nothing is built round copying before it is
   seen to work. The probes are cheap and need no Opus. If copying fails, D3's fallbacks apply in their order;
   report before going on.
4. Then build the parts side by side, prove the checks, run the shake-down, price stage 1, write the result.

## The fresh future

It needs the tree's hook, store and write path at a named commit. That build is the teammate's, on
`origin/work/2026-12-10-context-tree` (commit 2a64d2fb), under `research-tree/build/ctree/`. Read it with `git show`
or `git archive` into your run folder. Never check out, push to, merge, rebase or edit her branches, pull requests or
files. Build *stay*, *summary*, *empty* and the judge first. For *fresh*, work out from her code what the repair of
D1 point 2 (i) needs, write it as a short list in your state file, and ask him who builds it before any copy of her
code is changed. If that is not settled when the shake-down is due, the shake-down runs with three futures and says
so (D13 point 4).

## Rules that bind

- The first round's mistakes are not repeated. Before a unit starts, its brief names which of the 39 it could repeat
  and what keeps clear of each (section 7 of the plan). Every helper's brief gives the path of this file for his
  words, with the line that they outrank the brief.
- Nothing of the judge reaches any session: no check, result or count in a prompt, a packet, the store or the list
  of steps (D5 point 4, D7). The judge's files and results lie outside every clone a trial session works in. No job,
  store or check of an earlier trial is used (D4 point 7). The jobs hold no name, path or code of his projects.
- Every difference from the plan is a line in the departures list before the run it bears on (D12 point 3). A
  stand-in for a part that does not exist is named as one, with what it changes in the claim.
- A trial session needs the network to reach the model. Checks, reference solutions and the analysis run in a
  container with the network off (CLAUDE.md rule 3; `handover/context-tree-build-2026-12-02/01-plan/CONTEXT-TREE-BUILD-PLAN.md`,
  lines 241 to 242, has the same split). Python is not on the path here; `node` is. Trial clones, logs and
  transcripts go in a run folder outside every repository; name it in your state file.
- You coordinate; helpers build, by `harness-kit/ORCHESTRATION.md` and `.claude/hooks/tier-routes.json`, the smaller
  model wherever the output would be the same (r58-0077). As a start: build (Sonnet) for the jobs, their checks and
  the analysis; build-invariant (Opus) for the runner and the judge; run (Sonnet) to prove checks; test (Haiku or
  Sonnet) for the probes. No review rounds beyond the plan's own checks (CLAUDE.md rule 8).
- This folder is shared and on `bilal/build`: other sessions write here. Write only under
  `research-tree/build/ctree-tester/`, your state file and your records. Commit only your own files, by explicit
  path; never stash, reset or switch branches. Your first commit holds the plan's files, unchanged, which are
  untracked today: the plan, its `.pass.json`, `docs/program/hypotheses/context-tree-tester/page.html`,
  `docs/program/learning/MECHANISMS-TRIALS.md`, `research-tree/build/CTREE-TESTER-STATE.md` and this brief. Commit
  each part as it lands (D12 point 2: the runner first). Do not push.
- Tokens: counted from the transcripts, once per message id; the meter read before each wave; stop at the cap. Hand
  over through your state file at the first quiet point past about 250 K of window. The PC sleeps after 15 idle
  minutes: keep it awake during a run, and treat a sleep as the set-up fault D10 names.
- If a gate refuses a call, do not work round it: note it and go on. Questions to him start "approve:", "cap:" or
  "fact:". How something should work is derived, computed or measured, never asked.

## Done when

`research-tree/build/ctree-tester/STAGE-0-RESULT.md` holds, with its last line DONE: what was built and where; the
log of proving (every kept check passes on the reference and fails on its changed version; every dropped check
named); what each probe showed against the plan's assumption; the shake-down's counts; the set-up faults met; the
departures list; stage 1 priced again; the tokens used, counted. The results are in the record book through
`node tools/journal.mjs`. He is shown one private page: the answer first, a handful of numbers, plain words, no file
paths or record ids on it. Your last message to him is short, with the result in its first lines.
