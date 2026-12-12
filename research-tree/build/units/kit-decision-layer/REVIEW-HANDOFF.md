# Hand-off: adversarial review of the Harness Kit's decision layer (1 December 2026)

For any reviewer, human or model. Self-contained: a reader without the repository can work from this file alone; a reader
with it should also open the files in section 6. Job: find what is wrong with the design, not confirm it.

## 1. What the work is

The Harness Kit runs one coding job (fix these failing tests, do these issues, build this feature) across several model
sessions at once. Each session (a "unit" of work) runs in its own git worktree on its own branch; finished units "land"
one at a time on the main line through one serial check (build and tests). Measured problems that started this work:
the model deciding at run time never split a job (0 of 114 runs); a backlog run averaged 1.8 helpers at once over 547
minutes; on a small job splitting cost about 4 times one session; a helper costs about 59,000 tokens before doing
anything; one full test suite takes 596 s; one `git stash` serves every worktree, so units mixed each other's changes
(fault K-3); landing required a green suite, so it rolled back every fix while other bugs still failed (fault K-4).

The design under review replaces the model's run-time choices with algorithms. Status: a reasoned hypothesis. Nothing
built or run. Written by one session that read ten sources itself (section 5); no reviewer has read it yet.

## 2. The owner's words (verbatim; they outrank this file)

30 November, on who decides: "I would argue that using an LLM, whether it's Fable, Sonnet, or whatever, at runtime to
decide how wide should it go, what it should happen, what should not happen, etc., would be such a good approach to it,
because LLMs hallucinate and they have their own problems, a lot of problems, and we would simply be, it would not be
deterministic, which could compromise our system and have it make mistakes. Since we're building a level of
abstraction, user will not know what's going on. Okay, so what we should be going for is a very good algorithm, some
sort of algorithm that decides it for us. We will use no tokens. It will be fast enough if we use Rust or some fast
language, and we test it and make it so etc., etc. Pretty sure there are algorithms out there. There is research on
this, or like learning university lectures, etc., etc., that do cover this stuff, how to decide and make these things.
We could explore that route as well, and minimize LLM involvement where we need deterministic outputs. Okay, not
everywhere, specifically where having non-deterministic outputs gives us considerable damage and bad results." (By
"would be such a good approach" he means it would not be.)

30 November, the goal: "The whole point is to take effort off of the user and run it properly while not wasting tokens
and having a very considerable amount of speed up. And if that is not being achieved, that would be disappointing. And
if it is only achievable in very specific scenarios, then it's even more unacceptable and not good from that regard."

1 December: "We have to minimize the wrong situation. Like, for example, Dijkstra's algorithm, although expensive and
long to run, is never wrong when computing the shortest path if the inputs are correct. So if that's the same case
you're talking about the inputs being correct into the algorithm, we have to work on those inputs so that they're as
good as possible. And the second part, you're right. The wrong guesses should be cheap, and we should be able to revert
back to the previous state such that we can correct those wrong guesses instead of going through a whole session and
finding out later that is the most expensive wrong part."

1 December, after reading the result: "a set of rules isnt really a algo???" and "i also heard loops are outdated but
regardless i have doubt in the final result use fable 5.2 extra and have it adversarially review and analyse our work
and lets see where that goes".

How work is judged here: throughput, efficiency, token count, token cost, time taken, quality, hallucinations. Report
tokens, not money. A result must hold for small and large projects, on repositories the kit has never seen.

## 3. The design in brief (the deliverable has the full argument)

Shape claimed: a fact triggers each action; a forecast only moves the trigger; the loss from a wrong forecast is bounded
by a factor known in advance; a fact overrides every forecast once the work exists.

| decision | rule | claimed bound or check |
|---|---|---|
| D1 split | rent-or-buy with a size forecast: work alone, split the rest after a computed amount of solo work (sooner if the forecast says big) | at most (1 + 1/λ) times the best whatever the forecast (derived by the author from Kumar, Purohit, Svitkina, Algorithm 2, not quoted); λ = 1 on a new repository |
| D2 width | the smallest width over memory, processor, ready units, the check's saturation c(S+Z)/S, token windows, plus the job's parallelism W/D | each resource kept below saturation; corrected at the next start or finish |
| D3 order | greedy list scheduling, longest critical path first, ties by id; reservation and backfill for scarce shares | any greedy schedule within W/p + D, a factor 2 of the lower bound |
| D4 run together | hard edges from facts only (dependencies; failing tests with the same deepest stack frame merged into one unit); predicted file overlap only ranks | the forecast never blocks; D5 and D8 catch what it misses |
| D5 detect | at every save point, exact changed-file intersection and `git merge-tree` per pair; the later unit pauses and rebases; read clashes caught at landing by re-running tests | a missed clash costs at most one save-point interval |
| D6 save points | a hook commits each unit's branch at every turn end that changed files; undo by reset (unit) or revert (landing) | Young/Daly with near-free checkpoints: save whenever the state is coherent |
| D7 stop | check-ins at doubling budgets; stuck only if failure output and code are unchanged since the last check-in; one fresh retry on the next model, then hand back | waste at most twice the budget at which it stops |
| D8 accept | target tests pass, no selected test newly fails against the failures already present at the base, it builds; full suite per batch, bisect and revert | judged against the base's failures, never a green suite |

The model remains in three places: proposing the parts of a free-text request (checked by a validator), doing a unit's
work, resolving rebase conflicts (both checked by the landing tests). Eleven measurements (M1 to M11) are named to set
every constant: start cost, solo window growth, the share a split saves, forecast error, resume cost, clash rates,
flaky share, rerun spread, same-frame fix share, selection misses, the scalability law's constants.

## 4. What to attack (find faults; say what holds only where you tried to break it and failed)

1. Is this an algorithm at all? Eight procedures described in prose and joined by a dependency list. Can it be written
   as one exact procedure (state, events, outputs, every tie-break) without hidden judgment? Where would two
   implementations decide differently?
2. Do the proofs carry over? For each bound, list the source's assumptions (unit-time nodes, known DAG, free
   preemption, memoryless failures, fail-stop detection, the ski-rental cost model) and say where model sessions break
   them and whether the bound then fails or only weakens. Check D1's derived (1 + 1/λ) ratio yourself.
3. Do the pieces still hold when combined? E.g. D5's pauses against D3's factor-2 bound, D2's width against D1's split
   moment, D7's retries against the token cap, rebases that cascade.
4. Inputs (the owner's "correct inputs" principle): which inputs are really facts, which are forecasts called facts, and
   what happens on day one on an unseen repository?
5. Wrong guesses cheap and reverted early (his second principle): find a wrong guess that is caught late or costs a
   whole session.
6. Does it deliver "considerable speed-up" broadly, or only in narrow cases (lists of independent failing tests)? What
   share of real jobs gets no speed-up? Is the serial landing check the real ceiling?
7. Tokens: does any rule spend more tokens than the model-decided kit (per-turn commits, re-reads on resume, pauses,
   retries, full-suite batches)?
8. Better-known alternatives the author missed: work-stealing runtimes, MapReduce/Spark speculative execution,
   build systems (Bazel, Buck: exact dependency graphs), merge queues (Bors, Zuul, GitHub), CI test selection,
   deterministic databases (Calvin), learned schedulers. Say whether any replaces a decision outright.
9. The owner's remark that "loops are outdated": is the event-driven formulation a weakness or is the remark beside the
   point here?

## 5. The ten sources the design rests on (cited by number, page or printed slide)

01 CMU 15-418/618 lecture 8, work distribution and scheduling (Fall 2026). 02 CMU 15-210, parallel scheduling (greedy
bound). 03 Mitzenmacher and Vassilvitskii, "Algorithms with Predictions" (arXiv 2006.09123). 04 Kumar, Purohit and
Svitkina, "Improving Online Algorithms via ML Predictions" (arXiv 2407.17712). 05 Owhadi-Kareshk, Nadi and Rubin,
"Predicting Merge Conflicts in Collaborative Software Development" (ESEM 2019, arXiv 1907.06274). 06 Rocha and Borba,
"Using acceptance tests to predict merge conflict risk" (Empirical Software Engineering 28:27, 2023). 07 CMU 15-418/618,
transactional memory (Fall 2026). 08 CMU 15-445/645 lecture 17, concurrency control theory (Fall 2025). 09 CMU
15-445/645 lecture 19, timestamp ordering and optimistic control (Fall 2025). 10 Benoit and others, "Checkpointing à la
Young/Daly: An Overview" (IC3 2022, hal-03830322). Every quote of the design was found at the page cited (checked by
script and by hand on 1 December); whether the quotes support the conclusions drawn from them is not checked.

## 6. Files (for a reviewer with the repository)

- The design: `docs/program/hypotheses/KIT-DECISION-LAYER-2026-12-01.md` (sections 1 to 7). Read it whole.
- The analysis it builds on (measured problems, Amdahl and Gustafson framing): `docs/program/hypotheses/KIT-THROUGHPUT-2026-11-30.md`.
- Reading notes with exact quotes: `docs/program/hypotheses/KIT-DECISION-LAYER-2026-12-01.notes.md`.
- The sources' text and PDFs: `C:\Users\User\Documents\projects\research-runs\kit-throughput-2026-12-01\sources\` (one
  folder per source, a `.txt` from `pdftotext -layout`; two-column papers interleave their columns).
- Records: `bash library/lookup.sh -f <id>` (kd1-0300 to kd1-0337 the sources' mechanisms, kd1-0400 the design,
  r57-0414 to r57-0416 the earlier decision rule it extends).

## 7. Ground rules and output

- Do not edit the design, the notes, the sources or any record; write only your own report file.
- No downloads or web fetches. Knowledge from memory is allowed but marked "from memory, not read"; claims about the
  ten sources cite the page or slide.
- Output: a verdict in three lines first (does the design hold, what breaks, how sure). Then findings ranked by
  severity: breaks the design / breaks a bound / weakens a claim / wording. Each finding: where (decision and
  section), what is wrong, the evidence or counterexample, what would fix it. Then what you tried to break and could
  not. Then what you could not check.
