# The session tree's testing, end to end: problems found so far (leads, not a verdict)

Written by session 0a4f6d29 on 11 December 2026 (local date) on the owner's word. Read for it: the build plan
`handover/context-tree-build-2026-12-02/01-plan/CONTEXT-TREE-BUILD-PLAN.md` (its answer and stages 0 to 3), the
architecture `docs/program/hypotheses/CONTEXT-TREE-PIPELINE-2026-12-02.md` (its answer and section 2), and the
four-page stage 3a report (`C:\Users\User\Downloads\ctree-stage3a-report-2026-12-10.pdf`). **Not read:** the verdicts
of stages 0, 1 and 2; any run log or transcript (on the teammate's Mac by the report's words); the code under
`research-tree/build/ctree/` on the branch `work/2026-12-10-context-tree` beyond its file names. Every item below is
a lead for whoever audits with those in hand.

## His words (verbatim, 10 and 11 December 2026)

> the switch thing where new session with a note will obviously reduce tokens its meant as a technique to avoid
> passed down context rot

> so the testing was not done properly and must be redone properly where each component is judged on their intended
> purpose and cost metrics are computed in terks of the whole pipelines output right

> this is one question i pointed out where it was flawed, investigate the whole session tree testing end to end and
> find the problems issues

## A. Parts judged on something other than their purpose

1. **The switch to a fresh window was judged on tokens.** The plan's rule for stage 3a (its "Changes" line under the
   3a table) is: tokens per accepted unit not below the earlier-compaction arm, counted and on the meter, and the
   token aim is refuted. Nothing in the rule asks whether quality holds up better over a long run. [read: plan]
2. **The routing test seems to have been removed at stage 0, again on tokens, and by a replay.** Stage 0's table:
   count (6), "the routing test gives the same tokens as a fixed line", leads to "stage 3 keeps the line, 3b is not
   built". The 3a report says "3b is not built (unchanged from stage 0)" and shows three arms where the plan has four
   (stock, earlier compaction, the first design's line, the routing). So the design's own way of choosing stay, split
   or a fresh window never ran in a trial; what ran as "hand-over" is the first design's fixed line. [read: plan and
   report; the stage 0 verdict was not seen: to be confirmed]
3. **Stages 1 and 2 are judged on what happens inside a session, not on the job's result.** Stage 1 reads acts against
   a binding, names flagged, deliveries used, calls to the first write. Stage 2 reads wrong entries reaching a
   successor, rework, time per entry. No stage asks whether the job came out better or cheaper. [read: plan]
4. **A count over past sessions gates what is built.** Stage 0 replays the owner's own transcripts; its counts decide
   whether the lookup, the hook, the routing and the catalog cut are built at all. A replay is an estimate, and the
   corpus is one person's work in one repository. [read: plan]

## B. What the trial left out, so its result cannot speak for it

5. **No run without the tree in stage 3a.** "The tree ran in all 12." The plain arm had the hook and the store on, so
   the tree as a whole was never compared with no tree there. (Stage 1 planned a with-and-without pair: 4 sessions on
   one task with a hand-made store; its result was not seen.) [read: report, plan]
6. **The arms were not given the same memory.** Entries delivered on the long job: 37 a run in the plain arm, 100 and
   101 with compaction, 84 and 105 with the hand-over. [read: report, the table of 12 runs]
7. **The fresh window started with less than the design gives it.** In the architecture a fresh window starts from
   the catalog, the area's loaded record and the start packet. The plan for 3a says the loader is not built and puts
   "the start packet T2 alone" in its place. [read: plan; whether the catalog was given was not seen]
8. **Upkeep, promotion and the set points were frozen.** Built (their files are on the branch) and never exercised in
   use: "Set points: 0 moves, frozen in the trial". [read: report; file names]
9. **Recall was never used.** No session asked the store a question in 12 runs. [read: report]
10. **The parts that need the job runner were stood in for.** The witness feed, the routing beside the job runner's
    rule and the area loader rest on kit v2, which was not built; stage 3b, inside it, is not built. [read: plan]
11. **Only Sonnet, only one long session.** The plan says so itself: "Not tested by it: Opus long sessions."

## C. Faults inside the runs that were made

12. **The done-check of the deciding job was wrong** (it ran `mem.py`; the plan names `mem`). Checked on one side: at
    the job's base `8e52a521` the bench's plan names `mem` throughout and never `mem.py`. It failed three runs that
    had passed every test, and it reached the hand-over's packets, which told the new windows that two steps had
    failed. [read: report; plan side checked in the repository; the script was not seen]
13. **A stored rule worded for "a session" blocked the new windows** (10 of 11 blocks); one hand-over run was ended by
    it after 3 of 6 steps. So of the two hand-over runs on the deciding job, one was cut short by a rule and the
    other carried wrong packets. Neither is a clean run of the hand-over. [read: report]
14. **A note carried "passed this session" into a new session** and got that window's writes refused. [read: report]
15. **A stored fact the job made false stayed marked valid in 5 of 6 runs.** This is the store's own discipline
    (events change state), not the switch. [read: report]
16. **The 11 refused acts were never read,** so whether they blocked correct work is open. [read: report]

## D. What the evidence can carry

17. **Two runs an arm.** The report gives the chance of the split at 1 in 6. The same job on the same side differed by
    9.6 % between two runs that never switched.
18. **Half the trial could decide nothing.** The short job crossed the line in 2 of 6 runs.
19. **The deciding job is on the owner's own repository** (it builds the memory tool from the bench's plan at a base
    of this repository); the outside repository is the short job that decided nothing. [read: report; repository]
20. **The long job was too short to show rot.** Two switches a run; the plain arm's largest window was 229,784 tokens,
    24 % of where it would compact. A window was never driven into the range where rot is expected.
21. **What the next window needed was judged by one reader an arm,** not blind (46 and 47 needs).
22. **Three plain steps were reached and not accepted;** the report does not say why. The lead of compaction over
    the plain arm (12 of 12 against 9 of 12) rests on them; per step reached the two are within 4 % on the meter.
23. **Time per step includes waiting between windows:** the gaps were 54 % and 18 % of the two hand-over runs' time.
24. **A build decision follows from this by the plan's rule** ("3b stays not built", "stage 4 waits"), on two runs of
    which neither was clean.

## What the trial does show

The hook and the store ran: 2,199 calls, no errors, none past its deadline, 0.6 to 5.9 % of a session's time; 650
entries delivered, 94 filed. A fresh window's first call was about 48,000 tokens against 61,000 to 67,000 after a
summary, and it has no summary call of about 138,000 tokens. The packet of at most 9,000 characters carried 25.5 % of
what the next window needed against 52.2 % for the summary.

## E. The purpose, checked in the record (added 11 December on his word)

His words to this session (verbatim):

> Also, check the requirements or the documentation if you want to. As far as I'm aware, the point of the session tree
> was not as much to reduce token cost. It was to maintain output quality and zero context rot, etc., etc. The
> hallucination factors, that those sort of things. And in my opinion, it should reduce cost as the tree grows, because
> a single node will have less of a context window. Although if we have one session of 400k context versus having two
> sessions of 200k context, the context the token usage would be relatively similar. So the whole point of the session
> tree, correct me if I'm wrong, was not the cost reduction of tokens. It was about how good we can make the output and
> how good we can manage the context management, how good it can get. And see, pushing the limits of context
> management, automated context management, where the user does not have to manage all of that stuff. So that's what
> the pipeline is for. But if you start testing it on things it wasn't made for, then obviously it will fail. So that
> is the biggest problem I am seeing right now. If there are more, let me know.

What the record says, in the order it was written:

25. **His words of 2 December** (`research-tree/build/briefs/CONTEXT-TREE-BRIEF-2026-12-02.md`, lines 52 to 59; the
    record book's r58-0063): the point is that a session past "the optimal context range" is split and small ones are
    merged, automated as in a database; and on cost, in one breath: "Hopefully this would be saving a lot of cost for
    us as well. Because of the less context being processed. No, but no less context would not be processed. It would
    just be we would always be in the optimal range". So the purpose he gave is the best range, kept by itself. Cost
    is a hope he took back as he said it.
26. **The brief written from those words added tokens as a chief aim** (the same file, lines 12 to 14): "The aims are
    his seven measures, chiefly fewer hallucinations (a window that grows until it compacts loses state in its
    summary), fewer tokens (every call re-reads the whole window), and never needing to compact."
27. **The first design still put quality first** (`docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md`,
    "Order of the measures", about line 1380): "Hand-over fidelity first: his first aim is hallucinations ... Then
    tokens, counted and on the meter. Then time. Then quality after the hand-back." It gives two lines that refute
    the design: fidelity (the share of hand-overs with a wrong statement or a dropped loop not below the compaction
    arm's), then tokens.
28. **The build plan's pass rule for the trial kept the token line alone** (the plan's line 207), and the stage 3a
    report's headline is that line.
29. **The trial did take the design's first measure, and the switch did worse on it too**: 25.5 % of what the next
    window needed reached it against 52.2 %, and 8.5 % was carried wrong against 0 %. That measure is how good the
    note is. It is not rot. And the note was the packet alone (lead 7) with a wrong check's results in it (lead 12).
30. **The best range was never measured.** The first design names a quality line, W_q, and says (about line 417) "the
    split point stays the count line or W_q ... until W_q is counted". The trial's switch point, 133,532 tokens, is the
    token-count line. So the tree switches where a cost formula says, standing in for the point where output quality
    drops, which nobody has counted for any model.
31. **No stage measures rot**: output quality against how full or how old a window is, or over several rounds of
    summaries. Nor the merge of small sessions, nor a threshold per model (one model ran).

## F. How he wants each part judged (11 December 2026)

His words (verbatim):

> Even though cost is secondary, the ideal measure is that the cost remains the same as the regular sessions, and the
> hallucination and the rest of the stuff remain good. And this context management, uh, automation and pipeline whole
> will have to work along with the harness kit, all the parallelization stuff we're doing with speed up. And then
> we'll have another segment that will get us uh, token saving. So we'll have different parts in the whole bigger
> pipeline that will each contribute in their own way. Are you understanding? Do you get it?

Read as: the session tree's pass rule is output quality (hallucinations, rot and the like kept low); its cost
measure is "the same as regular sessions", a guard and not a gain to be shown. Speed is the harness kit's part and
token saving a further part's. A test of the tree that asks it for a token gain asks it for another part's job.
