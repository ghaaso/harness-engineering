# Kit system design: state

Started 1 December 2026 from the review chat (transcript 8bfe0c4d, Fable; it only starts and checks, it runs no
helpers of this round, so its own tokens are outside the cap).

Cap 75 M tokens (expected about 59 M: the designer 15 M, four part designers 37 M, two finders 6 M, records 1 M; each
from a measured role cost, hc1-0110 and the two kit rounds of this file's neighbour KIT-RESEARCH-STATE.md).

- The owner's two rulings, asked and answered in the review chat on 1 December 2026, verbatim:
  "cap: 75 M tokens for the whole design round? Expected about 59 M from measured role costs: lead designer 15 M, four
  part designers 37 M, two source finders 6 M, records 1 M. That is about one point of the weekly meter, which reads
  15 % now." = "75 M (Recommended)".
  "approve: the designer may fetch text only for the two subjects with nothing downloaded yet (course material on
  program analysis and compiler front ends; papers and model cards for open pre-trained models that find the files for
  a task)? No weights, no datasets, no code; at most 60 MB in all; each item listed with its source and size." = "Yes,
  text only".
  Not yet journal records: to be added by the checking session through `node tools/journal.mjs`.
- Usage read at the start, 1 December 2026 about 22:45 UTC of 30 November: weekly all models 15 %, weekly Fable 11 %,
  reset 7 December 12:00 UTC.
- Brief: `research-tree/build/briefs/KIT-DESIGN.md`. Deliverable:
  `docs/program/hypotheses/KIT-SYSTEM-HYPOTHESIS-2026-12-01.md`. Parts and the check script:
  `research-tree/build/units/kit-design/`.
- The designer session adds its own line below (the word Session and the first 8 characters of its id, nothing else on
  the line), then its progress.

## For the session that checks the hand-back

The review chat stood at 479 K of its 500 K window line when it started the designer, so the check is done by a fresh
session he starts from this file, or by the review chat after a compaction. The check, once: run
`node research-tree/build/units/kit-design/check-design.mjs`; read the hypothesis against R1 to R12 and the table of
old faults (brief, section 7); open a sample of the passages its decisions cite; record the two rulings above; show
him the design as a page (plain words, no paths or unit names on it); the pass is his alone. One review, no panel; a
repair round only for a breaking fault. Background: `research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md`.

## Progress

Session 8e44d724

- Designer (Opus 5.5, kind analyse). Read in full: the brief, REPAIRS-MERGED.md, RESEARCH-METHOD-RULES, the four
  learning files (MECHANISMS-NEURAL and -DATA each in one full read), the replaced design sections 0 to 2 and 4,
  REVIEW-FABLE-2.md whole, REVIEW-CODEX.md findings 1 to 15, harness-kit/ORCHESTRATION.md.
- Frame written: `research-tree/build/units/kit-design/FRAME.md` (classes C0-C3, F0-F2, A0-A1; promise per class;
  objects and hand-offs; account rules; case owners; formats). Check script written: `check-design.mjs` beside it.
- Usage read before wave 1: weekly all models 16 %, Fable 11 %; my window 212 K of 400 K.
- Wave 1 started together: F1 (collect, Sonnet, limit 4.5 M), F2 (collect, Sonnet, 4.5 M), P1 (analyse, Opus, 12 M),
  P2 (analyse, Opus, 14 M). Wave 2 (P3, P4, 12 M each) waits for the finders.
- Window plan: the checkpoint line is about 330 K; part files are capped at 30 KB so that reading them in full and
  writing the hypothesis fit. If the line comes first, this file says where it stopped.
- F2 stopped: drive C: full (8.6 MB free at the designer's check). It saved 18 model cards and their metadata
  (0.28 MB, `research-runs/kit-design-2026-12-01/F2/cards`, `api`) and a planned list of 22 papers (26.2 MB) in
  `sources-F2.md`; no paper text. Largest items on C: the Docker disk image 138.6 GB (last written 01:11), leftover
  headless-Edge temp profiles, a Rust build in another session. Nothing deleted. One question sent to the starting
  session: may about 1 GB be freed. F2 resumes from its file once there is space.
- The owner freed the drive (118 GB free at 03:58); F2 resumed by message.
- F1 DONE: 30 items, 21.7 MB, every subject has a teaching source (`sources-F1.md`).
- P1 STOPPED at its window line: D1 to D16 written, 01 to 06 read in full, 07 and 10 not read. Started P1b (analyse,
  Opus, limit 10 M) to read 07 and 10 in full and repair the decisions resting on them in place.
- Usage before wave 2: weekly 16 %, my window 247 K. Started P3 (analyse, Opus, 12 M) on F1's texts. P4 waits for F2.
- Spent so far by the creep gate's count: 13.8 M.
- Integration plan for my window: read the four part files in full once, write the integrating sections myself, splice
  the part decision blocks in by a script (no retyping through my window).
- F2 DONE (22 papers, 24 model cards). P4 started after a usage reading (weekly 16 %), limit 12 M.
- P3 DONE: D40 to D49, interference checked in both directions, test selection by files read on the base run.
- P2 STOPPED at its window line with no deliverable written; its design is checkpointed in P2.notes.md (08, 09 read
  in full). Usage read (weekly 17 %, my window 267 K); started P2b (build-invariant, Opus, limit 14 M) to build and run
  the machine from the checkpoint, then write P2-PROTOCOL.md.
- Spent by the creep gate's count at P2b's start: 34.6 M. Running: P1b, P4, P2b.
- P4 DONE (M1 to M9, 21 candidates; CodeRankEmbed MIT and gte-reranker-modernbert-base Apache-2.0 transferred once by
  SweRank's recipe; SweRankEmbed-Small non-commercial, measuring arm only). P1b DONE (07, 10 read in full; D17 no
  restarts, price chain doubling; D18 stops as events; P4's advice-free ceiling adopted in D4). Both forwarded to P2b.
- Designer read P1, P3, P4 in full. Written for the hypothesis, in `research-tree/build/units/kit-design/integ/`:
  `A-head.md` (status, the not-a-graph-of-thoughts line, the answer first with the promise per class and the predicted
  gain, the graph of decisions with the computation order that breaks P1's dependency loop), `B-tail.md` (D50 the
  kit, D51 the tests, Consistency, Requirements met R1 to R12, Reading ledger, Limits; a marker `<!--FAULTS-->`),
  `assemble.mjs` (splices the parts' decision blocks word for word and P4's candidates; writes the deliverable).

### Left for the successor (about five calls; P2b may still be running)
1. When `P2-PROTOCOL.md` ends `DONE` and `machine/check-output.txt` exists: read P2-PROTOCOL.md in full and the output.
2. Write `integ/C-faults.md`: heading `## No return of the old faults`, table `| id | property that removes it | shown
   by |`, rows S1 to S7 and X01 to X24. Properties: P1's "Cases" (X10 to X12, X14, X15, X21 to X24) and P2's "Cases".
   Write "checker case Xnn" in the shown-by cell only where the output has `PASS Xnn` (check-design.mjs then requires
   that line). X23: "not showable before a run: a replay count (D15)". S7: "not showable before a run: held-out
   repositories (D51)". Avoid the word checker in an S row unless the output has `PASS Sn`.
3. `node research-tree/build/units/kit-design/integ/assemble.mjs`, then `node tools/check-hypothesis.mjs
   docs/program/hypotheses/KIT-SYSTEM-HYPOTHESIS-2026-12-01.md`, then `node research-tree/build/units/kit-design/check-design.mjs`;
   repair form faults only; paste the script's output here.
4. Count tokens once per message id for this session and its helpers; hand back as the brief's section 8.

Draft return (twelve lines): one holder session that never stops, helpers as speculation paid from one enforced
account, lasting effects only at the head of a per-item landing queue; split at once by knowledge, blind only after an
admitted plan; code facts (symbol graph per tree) give separability, a two-way overlap check at the head, test
selection from files each test read, a start map; an open model (CodeRankEmbed plus a 150 M reader, transferred once)
advises text to files only. Gain, best case: 40-minute list job 2.7 to 6.3 against one session, 0.98 to 2.8 against
stock (the higher with layer 2's selected check and start map); small jobs and no-test no-parser codebases 1.0.
Largest risk: the start map and selection not cutting the start and the check elsewhere. Next for his word: the step-1
counts (no run), then 0.8 GB of weights, then a cap for the three-arm test.

STOPPED: window line (325 K, hard line 332 K) before P2b returned; parts P1, P3, P4 done, integration sections, assembly
and check scripts written; the old-faults table, the assembly run and the final check are left (steps above).

- After that line: P2b also STOPPED at its window line. Written: `machine/transitions.json` (7 objects, 23 events,
  about 120 rows, total by construction) and `machine/check-machine.mjs` (13 small worlds, X01 to X24 histories,
  properties S1 to S11; S9 = AdviceReady changes nothing lasting), and a second checkpoint in `P2.notes.md`. Never run;
  `check-output.txt` and `P2-PROTOCOL.md` are not written. A successor (build-invariant, Opus) first runs the checker,
  repairs failures in the table's structure only, keeps the search under 200 s, saves the output, and writes
  P2-PROTOCOL.md (D20 onwards) from the two checkpoints; then steps 2 to 4 above. The designer is past its own line:
  a fresh session is needed.


Session 13fe10f2
- Successor (Opus 5.5, kind analyse). Read in full: the brief, this file, MECHANISMS-NEURAL and -DATA (each one full
  read), FRAME, P1, P3, P4, A-head, B-tail, assemble.mjs, check-design.mjs; REPAIRS-MERGED sections 1 and 2. A trial
  assembly without P2 passed the form check (`ok`).
- 04:41: told by the starting session that P2b stopped at its window line; watch stopped. Usage read: weekly all
  models 18 %, Fable 12 %; my window 192 K of 400 K. Spent by count once per message id: first designer and its eight
  helpers 48.3 M, this session 2.9 M; 51.2 M of 75 M. Starting P2c (build-invariant, Opus, limit 10 M): run the
  checker, repair failures in the table's structure only, save `machine/check-output.txt`, write `P2-PROTOCOL.md`.
- Checkpoint (successor, window 228 K): P2c DONE (P2-PROTOCOL.md D20 to D35, 28,961 bytes; checker ALL PASS 23 cases,
  130837 states, exit 0, 20 s). Written `integ/C-faults.md` (S1 to S7 without the word checker, since the machine's S
  lines are its own properties; X01 to X22 and X24 as checker cases; X23 and S7 not showable before a run). Factual
  edits to A-head and B-tail (successor named, P2c in the ledger and limits, the four overlap answers). Next: assemble,
  the two checks, one read of the deliverable, contradictions listed, tokens, DONE.
- Successor's hand-back. Written: `integ/C-faults.md` (the table of old faults); the deliverable assembled
  (114722 bytes); factual edits to A-head, B-tail and assemble.mjs (P2c named, ledger,
  limits, the four overlap answers); in B-tail's Consistency a list "Open between the parts": five places where
  parts disagree (E against the start's first claim, P1 D4 and D8 against P2 D27; the check term, P1 D7 and D14
  against P2 D21; a clash at the head, P3 D44 against P2 D29; a helper's unlanded item, P1 D18 against P2 D28; the
  selected check and the time clock not in the machine). Faults of substance: listed, not repaired.
- `node tools/check-hypothesis.mjs docs/program/hypotheses/KIT-SYSTEM-HYPOTHESIS-2026-12-01.md`: exit 0, `ok`.
- `node research-tree/build/units/kit-design/check-design.mjs`: exit 0; 85 lines ok, last line `ALL OK: 23 X/S rows shown by the checker`; its checker line ` checker exits 0 (status 0); last line: ALL PASS 23 cases, 130837 states`.
- Tokens, once per message id (count-session.mjs): 8e44d724 coord 15.8M calls 67 per call 236K helpers 8 32.5M total 48.3M; 13fe10f2 coord 4.8M calls 27 per call 176K helpers 1 7.9M total 12.7M (its helper is P2c).
- Not done: P1's E not set to the first-claim form; the check term of P1's time model not matched to P2's queue;
  C3 and selection not run in the machine; rows J05, J27, S23, S29, R05 never fire; worlds have one helper and at
  most three items; the two rulings not yet journal records. The successor read lines 1-615 of the assembled file;
  lines 616-1231 (P2 D32 on, P3, P4, candidates, closing tables) it had read as their source files in full this
  session and checked by heading, not re-read, at its window line. Nothing committed (shared checkout).

DONE
