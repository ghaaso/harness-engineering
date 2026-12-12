# Hand-over: the kit's decision layer by algorithm design and analysis (1 December 2026)

From the algorithm session (transcript e3513809, Opus), which did step 1 and prepared step 2, then reached its window
checkpoint (219 K at the start of step 1; hard line 290 K). For one fresh **designer** session (Opus; it reads the
material itself, rule 9) started by the session that briefed this one (local_61714ab8). Nothing committed.

## 1. The task, as briefed (the owner's words outrank everything here)

The owner's words, verbatim (1 December 2026): "We need a sort of a generalizable algorithm that is consistent across
all cases, like if not all cases, most cases, as algorithm analysis and design usually is. I think you should also
focus on that, learning that field as well, so that you can use algorithm design and analysis along with parallel
processing, multi-core, all of that stuff, so that you're able to actually use established use a good algorithm which
we can fine tune towards this specific use case. Understood? I think that's what we're missing here. That's the
direction that would fix our mistakes. And am I being clear here? And don't take me as a source of truth. Like,
actually review my opinion here." After the review of it (the order below) he said: "Yes, go ahead".

The order he approved:
1. Count, from his own session history on disk (no run, no download), what share of his real jobs can speed up at all
   under the kit. Define the class from the reviews' findings (Fable F1) and say exactly what you count. **DONE.**
2. The field: teaching material first (courses, textbook chapters), then papers. Algorithm design and analysis
   (problem modelling, greedy and exchange arguments, approximation, lower bounds), online algorithms and competitive
   analysis, scheduling theory (precedence, a shared serial stage, uncertain durations, rework), plus whatever the
   formal model of step 3 shows is needed. Read in full by the designing session (rule 9). Before any download, the
   list goes to him with source and size, and a token cap from a measured basis, as one approve: and cap: question.
   **List ready (section 4); his word pending.**
3. Write the kit's problem as one formal model with its invariants (what must always hold: acceptance obligations,
   the plan's completeness, recoverable landings). Map it to its established class, then derive one event-driven
   algorithm with proofs and day-one constants. Check it against every finding of both reviews, saying which it
   answers and which it cannot. "Consistent" means a guarantee on every job (never much worse than one session, near
   the best possible), not speed-up on every job. Constants are set from measurements, never by sweeps over forms.

Deliverable: `docs/program/hypotheses/KIT-ALGORITHM-2026-12-01.md`. Progress notes: append to
`research-tree/build/KIT-RESEARCH-STATE.md`. Do not commit; never stash, reset or switch branches (shared checkout).
Report to local_61714ab8 in five lines at most when done or when a step needs his word.

## 2. Read first (in this order; about 45 K tokens)

1. `research-tree/build/units/kit-algorithm/STEP1-COUNT.md` (step 1's result and what it counted).
2. `docs/program/hypotheses/KIT-DECISION-LAYER-2026-12-01.md` (the first design; whole).
3. `research-tree/build/units/kit-decision-layer/REVIEW-FABLE.md` (F1 to F19, W1 to W8; whole) and
   `REVIEW-CODEX.md` (findings 1 to 4; 4 is cut off in the paste).
4. `docs/program/hypotheses/KIT-THROUGHPUT-2026-11-30.md` sections 1 to 3 (the measured problems).
5. `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md` (rules 1 to 7).
Do not read the whole board: the start hook puts its table in front of you; look records up with
`bash library/lookup.sh -f <id>` (r57-0414, r57-0415, r57-0416, c1-0300, hc1-0104, t7-0100 are the ones the reviews
lean on). This session reached 219 K after reading the board whole plus the files above: budget your window.

## 3. What step 1 found that the design must carry

About six in ten of his requests write at most one file (no design speeds them up; the right result for them is no
cost added), but they hold about a fifth of his active time. The time sits in large jobs that write many files; most of
it in jobs where the model already ran helpers side by side. Only one job in ten is both large and has tests a landing
check could use (four in ten of the time), so "no check" must be a state of its own. All shares are upper bounds.

## 4. Step 2: the reading list (to put to him as approve: and cap:)

Why each item is on it: the formal model has to be named before the algorithm, and the candidate formulations that
the record and the reviews point at need their teaching material. These are candidates for the designer to judge
after reading, not conclusions:
- the job as tasks with precedence on m identical workers, durations unknown in advance (list scheduling, Graham's
  bound, its anomalies, the online and non-clairvoyant forms and their lower bounds): items 1, 2, 3, 9;
- the landing check as one shared serial stage after the workers (a two-stage flow shop with parallel machines then one
  machine, or parallel machines with a common unloading server, depending on whether a worker waits for its landing:
  Fable F6): items 5, 10;
- whether and when to split, with a bound in work and span (granularity control; Fable F19): item 4;
- landings that stay recoverable and acceptance that keeps its obligations (recoverable and cascade-free schedules;
  merge queues that test ahead; Codex 1, Fable F10): items 6, 8;
- when to stop and restart a unit whose run length is random (Fable F7): item 7.

Open copies found by a Sonnet helper with web search and HEAD requests only (nothing downloaded; its full table with
alternatives: `sources-found.md` in this folder). Words are estimates for the parts to read.

| no. | material (teaching first) | open copy | size | read | about words |
|---|---|---|---|---|---|
| 1 | Wayne, slides for Kleinberg and Tardos, "4. Greedy Algorithms I" (exchange argument, minimising lateness) | cs.princeton.edu/~wayne/kleinberg-tardos/pdf/04GreedyAlgorithmsI.pdf (author) | 9.47 MB | 4.1, 4.2 | 3,000 |
| 2 | Wayne, "11. Approximation Algorithms" (load balancing, list scheduling, LPT, lower bounds) | .../pdf/11ApproximationAlgorithms.pdf (author) | 5.99 MB | load balancing part | 2,500 |
| 3 | MIT 6.854 lecture notes, "Online algorithms" (competitive ratio, adversary, lower bounds, ski rental) | courses.csail.mit.edu/6.854/21/Notes/n25-online.html (course) | 0.02 MB | all | 3,000 |
| 4 | Sgall, "On-line scheduling: a survey" (1998; list scheduling, precedence, non-clairvoyant, lower bounds) | iuuk.mff.cuni.cz/~sgall/ps/schsurv.pdf (author) | 0.36 MB | all, 36 pp. | 15,000 |
| 5 | Graham, "Bounds for certain multiprocessing anomalies", BSTJ 45 (1966) (the 2 - 1/m bound with precedence; anomalies) | archive.org/download/bstj45-9-1563/bstj45-9-1563.pdf (journal scan; OCR text beside it) | 4.95 MB | all | 6,000 |
| 6 | Schwiegelshohn's slides from Pinedo's "Scheduling" (flow shops, flexible flow shops) | web-static.stern.nyu.edu/om/faculty/pinedo/scheduling/schwiegelshohn2006.pdf (course, on Pinedo's site) | 1.58 MB | flow-shop part | 2,000 |
| 7 | Acar and others, "Heartbeat scheduling: provable efficiency for nested parallelism", PLDI 2018 | chargueraud.org/research/2018/heartbeat/heartbeat.pdf (author) | 0.72 MB | sections 1 to 4 | 10,000 |
| 8 | Bernstein, Hadzilacos and Goodman, "Concurrency Control and Recovery in Database Systems" (1987), chapter 1 (recoverable, cascade-free and strict executions) | microsoft.com/en-us/research/wp-content/uploads/2016/05/chapter1.pdf (author's page) | not known: the server refuses automated requests (403); opens in a browser | all | 10,000 |
| 9 | Zuul documentation, project gating (testing ahead in a merge queue) | zuul-ci.org/docs/zuul/latest/gating.html (project) | 0.16 MB | all | 2,500 |
| 10 | Luby, Sinclair and Zuckerman, "Optimal speedup of Las Vegas algorithms", IPL 47 (1993) (restart series) | cs.utexas.edu/~diz/ ... optimal_speedup_of_las_vegas_algorithms.pdf (author) | 0.31 MB | all, 8 pp. | 5,000 |

Ten items, about 25 MB plus item 8, about 59,000 words (round 1 read about 70,000). Not open, so not on the list:
Graham 1969 (SIAM), Hall, Potts and Sriskandarajah 2000 (common server), Gupta 1988 and Lee and Vairaktarakis 1994
(two-stage hybrid flow shop); an open paper on the common-server model exists (arXiv 2306.16669, 40 pp.) but is a
research variant, left out unless the model needs it. Item 8 may need his browser if the server keeps refusing curl.

**Cap, from a measured basis.** Round 1's research session read about 70,000 words in full and wrote the design in
5.0 M tokens (30 calls); its successor spent 7.8 M on quote checks and 39 records at about 181 K a call. Here: reading
59,000 words is about 4.2 M at round 1's rate, the formal model with proofs about 2 M more than round 1's write-up,
quote checks and records by a small successor from the notes about 2 M (about 18 calls at about 110 K): expected
8 M, **cap 10 M** (a quarter above; round 1 passed its cap by 0.8 M). This session's own spend (step 1 and the list,
about 6 M) is outside it.

The question for him, as one line: "approve: download the ten items above (about 25 MB plus chapter 1 of Bernstein,
Hadzilacos and Goodman), read in full by one designer session that then writes the formal model and the algorithm;
cap: 10 M tokens (expected 8 M)".

## 5. After his word

- Download into `C:\Users\User\Documents\projects\research-runs\kit-algorithm-2026-12-01\sources\` (outside the
  repository, as round 1): `curl --ssl-no-revoke`, check the `%PDF-` header and the announced size, then
  `pdftotext -layout` (on the path at /ucrt64/bin). Several connections in parallel if one crawls.
- Read each item in full yourself; keep reading notes with exact quotes and page or slide numbers in
  `docs/program/hypotheses/KIT-ALGORITHM-2026-12-01.notes.md`, written as you go (they are your hand-over if the
  window line comes).
- Write the deliverable in parts as files early. Save the mechanisms read as records through `node tools/journal.mjs`
  (dry run, then `--append`), or leave that to a small successor that works from your notes.
