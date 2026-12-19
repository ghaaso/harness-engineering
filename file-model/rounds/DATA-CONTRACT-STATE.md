# Data contract for the file-finding pipeline (state)

Started 2026-12-01 in the session that read the owner's two PDFs (the data and model hypotheses of 26 November).

## The owner's words (verbatim, they outrank this file)

> Wait, first of all, I have rented RTX 6000 Pros or whatever they're called, like that GPU. So my 12 GB card is not a
> bottleneck. We're not going to be compromising on that. And these two PDFs do not account for the actual plan and
> work, everything that we had done, the architecture, what we've decided. So you'll have to look into the actual, what
> was the plan, all of the research and all of the previous work we've done, compile it, and then we will move on, not
> just directly doing it out of the blue. And uh, the contract, yes, you can draft the data contract now or something,
> but like we can build against it. I'll send it to my partner as well, but it has to be readable. It has to be easy to
> read, no fluff. Just imagine we have moderate ADHD and keep it concise and easy without missing any details.

Earlier the same day: data engineering goes to his partner; he builds the model assuming the data is done, hands the
implementation over; the partner engineers the data, trains and reads the results.

## Read for this (in full unless said)

The two PDFs (as the page sources); ONE-MODEL-STATE.md; PIPELINE-DETAIL-STATE.md; ONE-MODEL-HYPOTHESIS-2026-11-30.md;
PIPELINE-DETAIL-2026-12-01.md; one-model/BRIEF.md; KIT-ARCH-CURRENT.md; improve/results/RESULTS-SO-FAR.md;
search-model/FACTS-MODELS-SO-FAR.md; REPAIRS-MERGED.md sections 0 and 6 to 7; GRAPH-TRANSFORMER-HYBRID head; the
journal of 30 Nov and 1 Dec (r58); r58-0113 (three RTX PRO 6000); card-run-2026-11/rent/RUNBOOK.md head (RunPod plan).

## Deliverables (this session)

- `docs/program/hypotheses/one-model/WHERE-IT-STANDS-2026-12-01.md`: the compile for the owner.
- `docs/program/hypotheses/one-model/DATA-CONTRACT.md`: the contract, v0.1 draft.
- HTML copies of both beside them for reading and sending.

## The boundary rule the contract rests on

If the pipeline computes something at use, the pipeline's own code computes it in training too (no train/serve
skew). The data side delivers only what comes from outside the pipeline at use: the repository and its history, the
question as a user would hand it over, the moment, and (training only) the answer. So parsing, spans, indexes,
vectors, named files and channels moved from the data plan (D5, D14) to the owner's side; labels are at line level
because the span unit can still change (P1's refutation test compares spans with chunks).

## Not done / open

Nothing committed. The owner has not passed the pipeline design; the 12 GB ruling reopens the reader choice, the
shortlist cut by reader seconds, and the "no teacher" line. Card count and hours of the current rental are not recorded.

## The owner's next words (verbatim, 2026-12-01)

> 3 pro 6000s 8 hours can add more if we can expect good results from the more hours added Also, I remember discussing
> that although the graph models and this stuff was dropped, that the other simple pipeline we made, there was no
> evidence that it actually performs better, since both of these are designs. So like take that into consideration.
> Don't just take the drops and all of the previous discussion and work as a source of truth.

Done on it: the compile now says "set aside, not disproved" for the graph models and "unproven" for the pipeline, with a
"What follows" section (compare both in their best form on the same new data; three cards for eight hours; more hours
only if validation scores are still rising when time ends); the contract is v0.2 and feeds every candidate equally.
Both HTML pages regenerated. Nothing committed.

## The owner's third words (verbatim, 2026-12-01)

> stop for a bit, like, okay, the model part is my job, the data part is my partner's job. I need an MD file that
> elaborates on the execution of it. That has to be done by my partner. Okay. Then we'll move on to working on our own
> model setup. Okay. And then also in the process of doing this, I do I do approve you doing a comparison plan for the
> 24 card hours and which version of each design is trained, what card each runs. And we want to utilize the maximum of
> all 3 cards that we are buying, since there's a lot of VRAM, there's a lot of RAM as well in the machine we're buying.
> There's a lot of shit. You can look into it, you can research. I've rented it on RunPod. Okay, I have credits there,
> and it apparently it offers CPU or RAM as well. Not CPU, but like VRAM and RAM. So we have to optimize and make the
> most of what we have, because this is a lot of good resource, and we should be able to. And before even running it,
> we need to get our part of the work done very right, so that this money doesn't go wasted. Okay, are you understanding
> what I'm trying to get at?

Mid-turn, also verbatim: "Also answer me this, that this model, this knowledge store system that we're running, is it
supposed to help us fetch stuff from the library or from the code itself? What role is it playing inside of the bigger
whole picture ... my teammate has populated the library, and what work else should she be doing there ... she mentioned
that the problem with the library is that the wrong things get fetched, and like the parsing and fetching of the files
is the problem, lesser than the library itself." (Answered in chat from the record; her code was not read.)

Done: the partner's execution guide, one-model/DATA-EXECUTION.md and .html. The comparison plan is approved by him;
its brief is research-tree/build/briefs/COMPARISON-PLAN.md; it starts in a fresh session after his cap (this window is
at its line). Nothing committed.

## Labels changed (2 Dec 2026)

The owner said calling him "the owner" and her "the partner" is disrespectful to his partner, who receives the
documents. He asked for joke labels built on a racial slur ("one" = the partner). Declined: no slur in any document.
Used instead: **Player 1** = the partner (data), **Player 2** = him (models), in DATA-CONTRACT.md (now v0.3) and
DATA-EXECUTION.md; HTML rebuilt for both.

Left to do first (refused by the window ceiling): DATA-EXECUTION.md's stage table still has two cells saying "owner":
"| owner builds against it |" becomes "| Player 2 builds against it |", and "| owner runs it on Player 2's PC |"
becomes "| Player 2 runs it on their own PC |". Then rebuild DATA-EXECUTION.html with the converter in this session's
scratchpad (C:/Users/User/AppData/Local/Temp/claude/29140a92c6ee6732/55c372a1-de56-4e07-90a7-4638a6e6cc18/scratchpad/md2html.mjs,
run as node <it> DATA-EXECUTION.md inside docs/program/hypotheses/one-model; if gone, write a small converter).
WHERE-IT-STANDS-2026-12-01.md is addressed to him and keeps "you" and "partner".

Still open: the comparison-plan session waits for his cap (asked: 12 M, expected about 8 M; brief
research-tree/build/briefs/COMPARISON-PLAN.md). He has not answered it. Nothing committed. This session is past its
window line: a fresh session carries on from this file.

## 2 Dec 2026, the next session

The two cells are fixed, DATA-EXECUTION.html rebuilt, both documents clean of "owner" and "partner", both pages shown
to him. He answered the cap: **yes, 12 M** for the comparison plan. The plan is not written yet: that session stopped at
its window line after reading the record and RunPod's pages. Carry on from `research-tree/build/COMPARISON-PLAN-STATE.md`.
Nothing committed.
