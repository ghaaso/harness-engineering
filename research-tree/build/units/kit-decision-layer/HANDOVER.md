# Hand-over: the kit's decision layer, the closing steps (1 December 2026)

From the research session (transcript 52497d79) to its successor. The research session hit its window ceiling (the hook
refuses every call but the checkpoint). The owner said, in this session, verbatim: "Also, if you end up reaching the
context limit and you have to shift to another session, no need to ask me. I'm giving my approval in advance. Just
prepare a good handoff that doesn't mess anything it up and transfer the context concisely and accurately, and just
start the new session and keep the process going. Okay, just don't wait for me." His words outrank this file.

## Where it stands

- Task (from the top session local_fd056d92-a79d-4dc4-9e7c-160096ef2122, run c78edf7a): "analyse: the deterministic
  decision layer of the Harness Kit, designed from the ten approved sources, each read by you in full." Deliverable
  `docs/program/hypotheses/KIT-DECISION-LAYER-2026-12-01.md`. Token limit 12 M (r58-0042), Opus. State file
  `research-tree/build/KIT-RESEARCH-STATE.md`.
- DONE: all ten sources read in full by the research session itself
  (`C:\Users\User\Documents\projects\research-runs\kit-throughput-2026-12-01\sources\`; page-marked copies, if still
  there: `C:\Users\User\AppData\Local\Temp\claude\29140a92c6ee6732\52497d79-14c9-4d4d-8de4-6bec20f39401\scratchpad\`).
- DONE: the deliverable, complete, all eight decisions plus the place of the model, the day-one values, eleven
  measurements needed, consistency, sources: `research-tree/build/units/kit-decision-layer/KIT-DECISION-LAYER-2026-12-01.md`
  (written there because the ceiling refused the docs path).
- DONE: reading notes 01 to 07 in `docs/program/hypotheses/KIT-DECISION-LAYER-2026-12-01.notes.md`; 08 to 10 in
  `research-tree/build/units/kit-decision-layer/NOTES-08-10.md`.
- NOT DONE: the records; the deliverable in its place; the notes joined; the state file's progress (a short line was
  appended); the report.

## Steps for the successor (do these only; no new design, no helpers, no page)

1. Read usage (get_usage). Read `library/INDEX.md` and `library/README.md` (prefix rule, `tools/journal.mjs` usage).
2. Verify the deliverable's quotes, one targeted check: grep each quoted phrase of the units file in the source `.txt`
   files (exact words; symbols were lost in 02, 03, 04, 10). Three are flagged in NOTES-08-10.md as unchecked (10 p4
   "checkpoint all the time if checkpointing is free", 10 p7 "either half or twice", 10 p7 "cannot be used to restore").
   Fix a quote or a page number that does not match; change nothing else.
3. Look up the record ids the deliverable cites but the research session did not list as looked up: r57-0170, r57-0416,
   r57-0841, w1-0331, t1-0500 (`bash library/lookup.sh -f <id>`). If one does not say what the deliverable says, correct
   the sentence.
4. Copy the deliverable to `docs/program/hypotheses/KIT-DECISION-LAYER-2026-12-01.md`, then in the copy:
   section 6's last paragraph: notes cover sources 01 to 10 in the notes file; records under the prefix actually used.
   Section 7's last bullet: replace by "Finished by a successor session after the window ceiling (hand-over:
   research-tree/build/units/kit-decision-layer/HANDOVER.md); the successor checked quotes and record ids and changed
   only <list>." Leave the units copy as the record.
5. Append NOTES-08-10.md's three sections to the docs notes file (use Edit or Write; a shell command containing the
   word "merge" trips the migration gate).
6. Records: one per mechanism, each with an exact quote and its page or slide, under a prefix of the session's own
   (proposed `kd1`; check it is free with `bash library/lookup.sh kd1-`), through `node tools/journal.mjs` (dry run,
   then `--append`). Mechanisms, about 30: 01 p9 dynamic assignment, p16 long tasks first, p28 cutoff, p29 parallel
   slack, p45 steal the larger piece; 02 p24 greedy bound, p25 factor 2, p28 parallelism; 03 p2 ski rental, p2 doubling
   search from the prediction, p5 learned Bloom filter, p8 naive predictions astray; 04 p2 break-even, p2 naive use not
   robust, p3-4 Algorithm 2, p6 no guarantee without preemption; 05 p1 cost of merging all pairs, p5 zero common files;
   06 p2 the false-negative/false-positive asymmetry, p20 Tables 3-4 (58.4 % base, 96.70 % flagged, precision 0.59),
   p28 ranking by summed intersections; 07 slide 38 lazy versioning, slide 42 optimistic reads pessimistic writes,
   slide 44 eager good and bad, slides 57-58 fallback path; 08 slide 7 copy strawman, slide 29 serializable keeps
   consistency, slide 30 conflict; 09 slide 14 backward validation, slide 24 global latch, slide 25 OCC when conflicts
   low, slide 29 re-execute at commit; 10 p2 Young/Daly, p5 per-task not enough, p7 learn by trial and error, p7 balance
   heuristic, p8 verify before each checkpoint. Optionally one record for the design itself (standing: hypothesis).
7. State file `research-tree/build/KIT-RESEARCH-STATE.md`, under "## Progress": done, deliverable path, notes, records
   (prefix and count), tokens used, what the successor changed.
8. Report to the top session: `SendMessage` to local_fd056d92-a79d-4dc4-9e7c-160096ef2122, five lines at most: what was
   done first, then what the design concludes and how sure it is. Suggested content: "Done: the decision layer
   (docs/program/hypotheses/KIT-DECISION-LAYER-2026-12-01.md), <n> records under <prefix>. Every steering decision is a
   deterministic rule where a fact triggers and a forecast only moves the trigger: rent-or-buy split (at most 1 + 1/λ of
   the best), decision rule v2 width, greedy longest-path order (within 2), exact clash checks at per-turn save points,
   doubling check-ins to stop, landing judged against the base's failures. Sure of the bounds under their stated
   assumptions; not sure those assumptions hold for model sessions until the eleven measurements are taken; the weakest
   input, the predicted write set, barely separates risky pairs, so it ranks and never blocks." Do not commit (the task
   does not say to); never stash, reset or switch branches.

## The owner's words for this work (verbatim; they outrank this file and the brief)

30 November: "Okay, before doing anything, we need to narrow down or even think on how we're actually going to resolve
these issues and the faults, etc. Especially the fact that if we are having to go into sessions and manually type in
please start sub sessions, there's no point to the plugin in the first place. The whole point is to take effort off of
the user and run it properly while not wasting tokens and having a very considerable amount of speed up. And if that is
not being achieved, that would be disappointing. And if it is only achievable in very specific scenarios, then it's
even more unacceptable and not good from that regard. Because we obviously can't sell the kit either. We can't give it
to other people because it fails in that regard. So what you can't answer from here, I get the timelines, you can't
really see that. So let's just ignore that for a moment. Without seeing the timelines, we need to investigate what's
going on. Where are the problems? Where are the bottlenecks? Why are we unable to achieve considerable speed up? This is
the kind of thing where Gustafsson said that as the problem size increases, the parallel portion increases while the
serial portion stays the same. And Amdahl law keeps the problem size fixed across all the problems. So we have to work
on the Amdahl law part of converting the serial section into the parallel section as much as possible, maximizing the
parallel set. So it seems to me like that sort of problem, but don't take it as a rule or a decision from me. You have
to expand and actually think into this problem and look through your parallelization knowledge and your technical
architectural pipeline knowledge, the implementations, etc., covering those problems, investigating where the problems
actually lie, how we can fix that while not making it extremely complicated, time intensive, cost intensive, etc. So
that's the point here. So we have to do that before doing anything else or moving on. Okay."

On who decides (by "would be such a good approach" he means it would not be): "I would argue that using an LLM, whether
it's Fable, Sonnet, or whatever, at runtime to decide how wide should it go, what it should happen, what should not
happen, etc., would be such a good approach to it, because LLMs hallucinate and they have their own problems, a lot of
problems, and we would simply be, it would not be deterministic, which could compromise our system and have it make
mistakes. Since we're building a level of abstraction, user will not know what's going on. Okay, so what we should be
going for is a very good algorithm, some sort of algorithm that decides it for us. We will use no tokens. It will be
fast enough if we use Rust or some fast language, and we test it and make it so etc., etc. Pretty sure there are
algorithms out there. There is research on this, or like learning university lectures, etc., etc., that do cover this
stuff, how to decide and make these things. We could explore that route as well, and minimize LLM involvement where we
need deterministic outputs. Okay, not everywhere, specifically where having non-deterministic outputs gives us
considerable damage and bad results. So yeah, that is what I'm leaning towards. Let me know what you think and if I'm
wrong or not. Okay."

1 December: "Yes, okay, fair enough. I do. I think we're on the better right track now. And also, your point that
parallel computing has solved this, and that the problem is that an algorithm can still be wrong. We have to minimize
the wrong situation. Like, for example, Dijkstra's algorithm, although expensive and long to run, is never wrong when
computing the shortest path if the inputs are correct. So if that's the same case you're talking about the inputs being
correct into the algorithm, we have to work on those inputs so that they're as good as possible. And the second part,
you're right. The wrong guesses should be cheap, and we should be able to revert back to the previous state such that
we can correct those wrong guesses instead of going through a whole session and finding out later that is the most
expensive wrong part. So I wanted to showcase the two aspects of these. Okay, so keep both of these in mind before the
research starts and plan it out. Let me know how it goes."

His approval of the plan: "Yes, go ahead".
