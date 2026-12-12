# Kit decision-layer research: state

Session c78edf7a (the top session that started it), 1 December 2026.
Cap 12 M tokens (expected about 10 M, basis: about 65 calls with the window growing to about 200 K; ruling r58-0042).

- Approved by the owner: r58-0042 ("Yes, go ahead").
- Plan and the owner's words: `docs/program/hypotheses/KIT-THROUGHPUT-2026-11-30.md`, sections 7 and 8.
- Sources, downloaded and checked (all ten complete, `%PDF-` header, sizes as announced), each with its text from
  `pdftotext -layout`: `C:\Users\User\Documents\projects\research-runs\kit-throughput-2026-12-01\sources\` (about
  70,000 words in all). Paper six is Rocha and Borba, "Using acceptance tests to predict merge conflict risk",
  Empirical Software Engineering 28:27, 2023.
- Deliverable: `docs/program/hypotheses/KIT-DECISION-LAYER-2026-12-01.md`.
- Research session: started (see the session list); its progress notes go below.

## Progress

- 2026-12-01, research session (52497d79): all ten sources read in full by the session itself. Deliverable written in full
  at research-tree/build/units/kit-decision-layer/KIT-DECISION-LAYER-2026-12-01.md (the window ceiling refused the docs
  path). Notes 01-07 in docs/program/hypotheses/KIT-DECISION-LAYER-2026-12-01.notes.md, 08-10 in
  research-tree/build/units/kit-decision-layer/NOTES-08-10.md. Records not yet added. The window ceiling stopped the
  session; the owner approved a hand-over in advance; closing steps for a successor:
  research-tree/build/units/kit-decision-layer/HANDOVER.md.
- 2026-12-01, successor session (c8f034ae): DONE, the hand-over's eight steps.
  - Deliverable in place: docs/program/hypotheses/KIT-DECISION-LAYER-2026-12-01.md (the units copy kept unchanged as the
    record of what the research session wrote).
  - Quotes: every quote of the deliverable and of the notes grepped in the ten source texts; all found at the page or
    slide cited (the three flagged ones in 10: p4, p7, p7; two-column passages of 05 and 10 checked by hand; slide numbers
    of 07, 08, 09 checked against the printed numbers).
  - Changed in the docs copy only: the 97 % of re-read tokens cited to t1-0108 (it had t1-0500, an open task) twice; D4's
    sentence on w1-0331 said to state what that record holds; quote marks around "slop" as in 01 slide 16; source 10's
    title capitalised; sections 6 and 7 as the hand-over asked. r57-0170, r57-0416, r57-0841 said what the text says.
  - Notes: NOTES-08-10.md appended unchanged to docs/program/hypotheses/KIT-DECISION-LAYER-2026-12-01.notes.md (sources
    01 to 10 now in one file).
  - Records: 39 under prefix kd1 (library/journal/2026-12-01/kd1.jsonl): kd1-0300 to kd1-0337, 38 quoted mechanisms,
    each with its exact quote and page or slide, every quote checked against the source text; kd1-0400, the design as a
    hypothesis. `node tools/journal.mjs --check` passes.
  - Tokens (count-session.mjs, per message id): research session 5.0 M (30 calls), successor 7.8 M (43 calls, about
    181 K a call: a 91 K fixed start plus the board and the deliverable read whole). Task total 12.8 M against the cap of
    12 M (r58-0042): passed by about 0.8 M during the records step; the state file and the report were done after it and
    nothing else. Nothing committed.
- 2026-12-01, top session (c78edf7a), checkpoint: design read and shown to the owner as a page (https://claude.ai/artifact/Uj1UkkYsvxJSUqS63HdbM9), the 0.8 M overrun reported. Both research sessions done; the PR #9 their notes name is the working line's pull request of 25 November, not a new one. Design, notes and kd1 records not committed. Next: the owner's word on planning the build into the kit (asked, not answered). The top session's window is at its checkpoint (285 K): continue from this file and KIT-THROUGHPUT-2026-11-30.md in a fresh session.
- 2026-12-01, successor session (c8f034ae), after the owner's request kd1-0001: hand-off for any reviewer at
  research-tree/build/units/kit-decision-layer/REVIEW-HANDOFF.md (the owner also gives it to another model). Fable
  adversarial review (session 2c8e90e4, xhigh, about 3 M tokens of a 14 M limit) at
  research-tree/build/units/kit-decision-layer/REVIEW-FABLE.md: the frame holds (script steers, own branch per unit,
  git undoes, tests judge); the design as written does not: not yet one algorithm (22 open points), three formulas
  wrong (D5 clash loss, D2 check term should be cZ/S', D1 extra-worker test Q > js), D3's factor 2 and D7's bound do
  not carry over, speed-up only for large lists of independent failing tests, no token bound. Its last section lists
  seven changes. Not acted on: waits for the owner's word and the second model's review.
- 2026-12-01, successor session (c8f034ae), checkpoint at its window line (323 K). The second model's review (Codex),
  pasted by the owner, saved verbatim at research-tree/build/units/kit-decision-layer/REVIEW-CODEX.md (the paste ends
  inside finding 4). Both reviews agree: not one algorithm; a rollback can lose a whole unit; the plan's completeness is
  unchecked; same-frame grouping is a guess; the bounds are for simpler machines; broad speed-up not shown. Codex adds:
  acceptance can keep a lost fix (a landing's passing tests must become obligations for every later check; publish only
  after the full check); clashes in meaning; the duplicate-fix test must run the earlier landing alone; a file against a
  folder of the same name clashes with no shared file.
  The owner's direction, verbatim (2026-12-01): "We need a sort of a generalizable algorithm that is consistent across
  all cases, like if not all cases, most cases, as algorithm analysis and design usually is. I think you should also
  focus on that, learning that field as well, so that you can use algorithm design and analysis along with parallel
  processing, multi-core, all of that stuff, so that you're able to actually use established use a good algorithm which
  we can fine tune towards this specific use case. Understood? I think that's what we're missing here. That's the
  direction that would fix our mistakes. And am I being clear here? And don't take me as a source of truth. Like,
  actually review my opinion here."
  The successor's reading, given to him: right that the design is a patchwork of per-decision sources with no formal
  problem statement; but no one algorithm is best on every workload (r57-0015; 09 slide 48), so "consistent" can only
  mean a guarantee on every job (never much worse than one session, near the best possible), not speed-up on every
  job (a job with no parallel part cannot speed up); the worst faults found (lost fix, plan completeness) are missing
  invariants, not a missing scheduling algorithm; "fine tune" must mean constants set from measurements, never sweeps
  (rule 9). Proposed order, waiting for his go: (1) count the share of his jobs that can speed up at all (transcripts,
  no run); (2) teaching material on algorithm design and analysis (problem modelling, greedy and exchange arguments,
  approximation), online algorithms and competitive analysis, scheduling theory, read in full by the designing session
  (downloads named with source and size for his word first, rule 3); (3) a formal model of the kit's problem with its
  invariants, mapped to its established problem class, then one event-driven algorithm with proofs, checked against both
  reviews. All in a fresh session: this one is at its window line.
- 2026-12-01, algorithm session (this one; brief: redo the decision layer by algorithm design and analysis; the owner's
  "Yes, go ahead"). Read: CLAUDE.md, the board, the method rules, this file, the first design, both reviews, the
  hand-off, the analysis. Step 1 DONE: research-tree/build/units/kit-algorithm/STEP1-COUNT.md (972 typed jobs on
  this PC; 62 % wrote at most one file but hold 22 % of active time; upper bound 38 % of jobs / 78 % of time could
  speed up at all; only 10 % of jobs / 40 % of time are large and ran tests; 26 % / 69 % already ran helpers side by
  side). The session's window reached its checkpoint (219 K at the start of step 1, hard line 290 K), so steps 2 and
  3 go to a fresh designer session: hand-over research-tree/build/units/kit-algorithm/HANDOVER.md (being written).
  Step 2's list is ready: ten items, about 25 MB plus one chapter, about 59,000 words; cap 10 M (expected 8 M) from
  round 1's measured basis; the approve: and cap: question is written in HANDOVER.md section 4 and goes to the owner
  through the starting session. Hand-over complete: research-tree/build/units/kit-algorithm/HANDOVER.md. This session
  stops here (about 6 M tokens); nothing downloaded, nothing committed.
- 2026-12-01, the owner, typed in the algorithm session after its report put the list and the cap to him, verbatim:
  "start". Taken as his approve: of the ten items (HANDOVER.md section 4) and the cap of 10 M (expected 8 M). The
  algorithm session started the designer session (kit-algorithm-design) from HANDOVER.md.
- 2026-12-01, designer session (kit-algorithm-design, Opus, kind analyse; started from HANDOVER.md on the owner's
  "start"). Read the hand-over, step 1, the first design, both reviews, the analysis sections 1 to 3, the method rules.
  Now downloading the ten approved items to C:\Users\User\Documents\projects\research-runs\kit-algorithm-2026-12-01\
  sources\ and reading them in full; notes in docs/program/hypotheses/KIT-ALGORITHM-2026-12-01.notes.md.
- 2026-12-01, designer session (kit-algorithm-design): downloaded all ten items; read in full 01, 02, 03, 04, 05,
  06 (flow-shop part), 07 (sections 1-4), 08 (1.1-1.2); notes with quotes in
  docs/program/hypotheses/KIT-ALGORITHM-2026-12-01.notes.md. Window checkpoint reached (260 K, hard line 306 K) before
  the deliverable. Hand-over for a fresh designer session: research-tree/build/units/kit-algorithm/HANDOVER-2.md (what is
  left to read: 08 rest, 09, 10; the model, invariants, class and algorithm the reading points to; about 4 M of the
  10 M cap left). Nothing committed.

## 2026-12-01, second designer session (Opus, analyse; transcript 527a91ff)

- Read 08 sections 1.3-1.4, 09 and 10 in full; opened at the page Sgall p7-8 and p20, heartbeat p3 and Theorems 2-3,
  Pinedo p165-168, Graham's chain step. Notes appended.
- Measured from transcripts (no run): a helper's time to first write 210 s and tokens before it 1.26 M (medians of
  1,085); a writing helper's life 341 s, 2.76 M tokens (p90 1,520 s, 10.9 M); achieved parallelism of his large
  parallel jobs 2.2 (median of 174); 34 % of jobs (78 % of time) would pass the first heartbeat with two or more files.
- Wrote `docs/program/hypotheses/KIT-ALGORITHM-2026-12-01.md`: model FF2(Pm,1) non-clairvoyant with precedence; one
  event-driven algorithm (heartbeat split, list scheduling, dependent pipeline, Luby restarts); four invariants; bounds
  (work and time within (1 + 1/k) of one session plus R; time ≤ 3·OPT derived, lower bound 2 - 1/m quoted); day-one
  constants; every review finding marked answered, partly or not. Not done: journal records (to a small successor).
