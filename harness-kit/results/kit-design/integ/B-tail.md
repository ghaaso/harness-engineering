## 6. The system in the kit, and how it is tested

### D50. Where each part sits, the events the kit must deliver, the order of building

**Depends on.** P1 to P4; the frame's objects.
**Alternatives.** (a) Everything inside the session hooks, as the kit is wired today. (b) One dispatcher process
outside the sessions that owns the transition machine, the account and one ordered event log; sessions are workers
that emit events through hooks; the fact index and the adviser are local services the dispatcher queries. (c) The
model orchestrates in one session, as stock Claude Code does.
**Ruled out.** (a): the kit's wiring is one start hook and five before-call hooks, which deliver no token counts after
a call, no test results after a commit and no cancellation acknowledgements (Codex finding 5); a hook also cannot hold
state across sessions. (c): a model's decision is not a fixed function of state and event (R3), and it is the baseline
to beat, not the design.
**Choice.** (b). The dispatcher is the machine of P2 run on the event log, replayable. Events the kit must deliver that
it does not deliver today: the tokens of each completed call (the account's Meter, D3), each item commit with its tree
(landings), each check run's per-test results with their key, the end of a session's turn and its reason (D18), the
acknowledgement of a cancel, the base run's end, a foreign commit on the line, `AdviceReady`. Order of building: (1) the
machine as a library with its event log and replay, tested against P2's table and checker; (2) the account's metering
from transcripts, once per message id, and the event hooks; (3) the queue, the check runner at levels C1 to C3, the
base run and the job's own line; (4) layer 2's tier A index with `rw`, `interferes` and `resdiff`; (5) the file
tracer and selection; (6) the start map; (7) the adviser at A1.0; (8) A1.1 and A1.2 only after M8's steps.
**Why.** Each step can be tested on its own before the next rests on it, and steps 1 to 3 alone keep every promise
(R7): layers 2 and 3 only add speed. The machine is the same table the Rust build can be tested against (repair 6).
**Rests on.** record: research-tree/build/units/kit-algorithm/REVIEW-CODEX.md; record: research-tree/build/units/kit-design/P3-CODE-FACTS.md; record: research-tree/build/units/kit-design/P4-MODEL.md; assumption
**Refuted if.** An event the machine needs cannot be delivered by the session harness on another person's machine
(then that transition must be driven by polling, and its cost enters D7's waits).

### D51. Testing without waste: what is predicted, the tests in order of cost, the three-arm test as a plan

**Depends on.** D50; every decision's **Refuted if.**
**Alternatives.** (a) Build, then run the three arms on many repositories. (b) Tests in order of cost, each run only if
its result can change what is done next: first what needs no run, then cheap runs, then the three-arm test.
**Ruled out.** (a): the owner's words of 1 December: testing will take a lot of tokens and time, so the design must
be sure first; a count that stops a part costs nothing to make first.
**Choice.** (b). Step 1, no run, data held: P2's checker (done in this round); replay of his recorded jobs through the
machine for the regime's verdicts; the counts named `count first` in the decisions: start spend quantiles and the
share of a helper's pre-first-write tokens spent finding files it later writes (M8, D48), share of plans admitted
(D11), share of landing pairs with an overlap (D44), item neighbourhoods meeting (D47), check contexts that do not slow
each other (D14). Step 2, cheap runs: the tracer's overhead on one base run (D45); the adviser as is (M8 step 2).
Step 3, a plan only: one session, stock Claude Code and the kit on the same snapshots, requests and acceptance checks,
on repositories the design never saw, by class (C0 to C3, F0 to F2, small, 40-minute and 4-hour jobs, list and free
text). Measures: the seven (accepted requests an hour, tokens per accepted request in both units, time to acceptance,
independent quality checks, incorrect done claims, invented paths). Stop rules: an arm stops on a job at the job's cap;
the test stops after its first stratum if the kit's median against stock is below the spread between two repeats of
stock, and at once if a published tree fails an obligation the kit claimed.
**Why.** A test separates hypotheses that survived the argument (research rule 4); the expected result is written
first (section 0's table); held-out repositories are the only evidence for "general" (repair 7, rule 5).
**Rests on.** D 6.1; D 7.2; D 7.3; N 8.4; record: research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md; record: research-tree/build/units/kit-design/P4-MODEL.md
**Refuted if.** On held-out repositories the kit's median against stock on 40-minute list jobs with a check under two
minutes is below 1.3, or any job's spend exceeds (1 + alpha)·U + E.

## Consistency across the decisions

- **Overlap in both directions.** The frame asked for one direction; P3 (D44) checks both, because a published change
  that adds a caller keeps reading what a later landing rewrites (item 10 p363). P2's machine sees only the answer
  (no; yes or unknown: a charged re-read, then the full check; clash: rejected), so the protocol is unchanged (D29).
- **The advice ceiling.** P4 (M6) lets advice separate free-text items; P1 adopted the advice-free ceiling w_ceil (D4,
  D8, D13), so E and the spend bound never depend on the model; P2's `AdviceReady` property is its check.
- **Sync.** P1 charges a holder's re-read after another's publication; P3's remedy for an overlap is that re-read; P2
  carries it as an event. One charge, three places, one name.
- **Restarts.** None (D17): an item's attempts are one chain whose price doubles against a bounded balance; P2 encodes
  the price per item. Luby's series was ruled out on its own premises (10 p2, p4).
- **Selection and obligations.** P3 (D46) selects tests per landing and runs the full suite on the head when free and
  always at the close; P2 judges obligations only at the head on stored per-test results, so C2's promise holds on the
  final tree and a miss at the close names a broken premise of selection.
- **No tests, no parser.** P1 (D14) splits C0 only on facts; P3 (D49) gives F0 width 1 and C0 with F0 one session; the
  frame's promise for that cell is one session's. No rule names a level: the levels only change which remedies exist.
- **The small job.** P1 (D13, D14): outside the regime, no base run and no added check; P2 runs the base run only on
  demand (X21).
- **The open assumption.** P1's D2 assumes a helper's work on an item equals one session's; if helpers work less
  efficiently, U overstates useful work. The bound still holds on charges; what it measures is a count (D51 step 1).
- **The loop in P1's dependencies** is broken by the computation order of section 1.

**Open between the parts** (found by the successor on reading the assembled file; faults of substance, listed and not
repaired, for the checking session and the owner):
- **E against the start's first claim.** P1 (D4, D8) sets E = (w0 − 1)·r_start + w0·c_call so that a split by
  knowledge starts at once, before any credit. P2 (D27) makes each start reserve its first claim too, so with P1's E an
  opening split waits until the holder's credited work pays r0 − c_call per helper. P2 gives the E that keeps "at
  once": (w0 − 1)·(r_start + r0) + w0·c_call. Until P1's number is set, q = 0 in D7 and the gains of section 0 assume
  an E the machine does not yet carry; the spend bound holds either way.
- **The check term against the queue.** P1's time model (D7, D14) takes landings checked together on one tree, a
  failing batch bisected in about log2(batch) rounds. P2's machine (D21) runs Zuul's prefixes, c at once, publishes at
  most two at the head together, and has no bisection. The gain table rests on P1's form; the machine checks P2's.
- **A clash at the head.** P3 (D44) rejects a landing with a resolution diff to its session; P2 (D29) rejects it as a
  failed landing, a step of the item's price chain, while D29 itself rules out charging a chain step for an overlap
  the session could not see.
- **A helper's unlanded item after a stop.** P1 (D18) returns it at its doubled price; P2 (D28) gives it to the holder
  at the helper's end of turn. Both end the chain; they differ on whether another helper may claim it later.
- **Not in the machine.** P3's selected check and the closing full run (D46) and P1's time clock (D15) are not states of
  P2's worlds: the machine checks C0 to C2 with every run whole.

## Requirements met

| id | decisions | how it is shown |
|---|---|---|
| R1 | D4, D13, D16, D49, M5, M8, D51 | no promise holds a constant from one person's history: priors only size reservations and are replaced by the job's measurements (D16); section 0 states the promise per class, the no-test, no-parser cell included |
| R2 | D3, D10, D17, D18, D44, P2's decisions | the table "No return of the old faults": each structural cause and each case removed by a property, not a handler per case |
| R3 | P2's machine, D50, M6 | every program decision is a transition of one total table on one ordered event log (P2's checker checks the table is total); a model decides only an item's work, a plan proposal and advice, and advice is logged and replayed |
| R4 | D5, D6, D7, D17, P2's head-only commit | spend at most (1 + alpha)·U + E by the account's invariant; time at most the holder's path plus named waits; lasting effects only at the head (P2's checker properties) |
| R5 | D7, D13, D14, D46, D48, M2 | section 0's table per class of job, against one session and against stock, each term marked measured, assumed or count first; the start (D48, M6) and the check (D14, D46) are the two terms the design lowers |
| R6 | D11, D17, D44, D47, M7 | a wrong plan costs one charged call; a wrong overlap guess is met at the head by the interference check; wrong advice is found at the item's first commit against its own diff |
| R7 | D4, D49, M6, D50 | with F0 and A0 every query answers unknown and the same rules hold (D49); E has an advice-free bound (D4); building steps 1 to 3 of D50 keep every promise |
| R8 | M1 to M9, P4's candidates table | twenty-one candidates with source, size, licence, training data and tuning; the choice (CodeRankEmbed and gte-reranker-modernbert-base, transferred once by SweRank's recipe; SweRankEmbed-Small as a measuring arm because its licence is non-commercial) with alternatives |
| R9 | section "Reading ledger" | every source and learning file, who read it, in full or which pages |
| R10 | P2's decisions, `machine/transitions.json`, `machine/check-machine.mjs` | the checker's output `machine/check-output.txt`, run again by `check-design.mjs` |
| R11 | D51, M8, every **Refuted if.** | predictions with what refutes each; tests in order of cost, those needing no run first; the three-arm test with measures and stop rules as a plan |
| R12 | D50 | where each part sits, the events the kit must deliver that it does not deliver today, the order of building |

<!--FAULTS-->

## Reading ledger

| source or file | read by | extent |
|---|---|---|
| 01-greedy (Kleinberg-Tardos, greedy) | P1 | in full |
| 02-approx (approximation, list scheduling) | P1 | in full |
| 03-online (Karger, online algorithms) | P1 | in full |
| 04-sgall (Sgall, online scheduling) | P1 | in full |
| 05-graham (Graham 1966) | P1 | in full, from the OCR text |
| 06-schwiegelshohn (scheduling textbook) | P1 | in full, 208 pages |
| 07-heartbeat (heartbeat scheduling) | P1b | in full, p1-15 |
| 08-bhg (Bernstein, Hadzilacos, Goodman, chapter 1) | P2; P2c re-opened p20 | in full, p1-24 |
| 09-zuul (project gating) | P2; P2c re-opened "Testing in parallel" | in full |
| 10-luby (Luby, Sinclair, Zuckerman) | P1b | in full, p1-13 |
| MECHANISMS-NEURAL.md | designer; P4 | each in one full read |
| MECHANISMS-DATA.md | designer; P4 | each in one full read |
| MECHANISMS-REASONING.md, COMPARISON-WITH-OUR-WORK-2026-11-25.md | designer; P4 | in full |
| F1's 30 items (program analysis, compiler front ends) | P3 | as P3.notes.md lists: items 01, 13, 16, 17 not read; 12, 14, 26 only the passages cited; 10 without pp. 367-375 |
| F2's 22 papers and 24 model cards | P4 | as P4.notes.md lists: cards and method sections of the kept candidates in full |
| REPAIRS-MERGED.md; REVIEW-FABLE-2.md; REVIEW-CODEX.md | designer (merged list whole, Fable whole, Codex 1 to 15); each part its findings | as stated |

The designer opened no source passage beyond the part files and notes: its window line came first (state file). Its
successor opened none either; it read the brief, the state file, the two mechanisms files, the frame and the four part
files in full.

## Limits, and what this round did not do

Nothing was built, installed, trained or run on the kit. Every gain in section 0 is best-case arithmetic. The counts
marked `count first` are not made. P1, P2 and P2b each reached a window line; P1b and P2c finished their parts from their
notes. The designer reached its own line before the final check; its successor wrote the table of old faults,
assembled this file and ran the two checks (state file). The machine's bounds: three items, one helper, a queue of
three; C3's pinned specifications are designed and not run (P2 Limits).
