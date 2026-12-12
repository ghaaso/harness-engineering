# P2: the commit protocol, the check as a parameter, the whole machine (repairs 3, 5, 6)

Part designers P2, P2b and P2c, 1 December 2026, Opus. P2 read 08 (BHG chapter 1, pages 1-24) and 09 (Zuul, Project
Gating) in full; P2c re-opened 08 page 20 and 09 "Testing in parallel" for its repairs. Quotes: `P2.notes.md`.
The machine: `machine/transitions.json` (the table), `machine/check-machine.mjs` (the checker), `machine/check-output.txt`
(its last run: ALL PASS 23 cases, 130837 states, exit 0). Not reached by a graph of thoughts: one designer line
(P2, P2b, P2c) reasoning from the two sources, the merged list, the two reviews and the other parts' hand-overs.

## Hands to the others

**To P1 (the account, as encoded).** The machine keeps P1's account as state: `B = alpha·U + E − charged − in-flight
helper work − Σ open reservations`, checked `B ≥ 0` and spend `≤ (1 + alpha)·U + E` after every event of every world
(S4). Events: Reserve (in full or not at all), Meter (ReservationReached), Extend, TakeBack, LandFail, Close (of an
attempt), Publish, Discard, Sync, and Settle at the close. One change against P1's text, argued in D27: **a helper
start reserves `r_start + c_call + price(first item)` together and claims at once.** Consequence for P1's E: with
`E = (w0 − 1)·r_start + w0·c_call`, the first claim is not covered, so an opening split waits until
`alpha·U ≥ r0 − c_call` per helper (the holder's credited work pays it). If helpers are wanted at time zero, E must hold
the first claims: `E = (w0 − 1)·(r_start + r0) + w0·c_call`. That is P1's and the designer's number to set; the
machine's bound holds either way.

**To P3.** At the head the machine asks `interferes(L, Δ)`, Δ = published since L's base, and reads four answers:
`no`; `yes` or `unknown` (delay: a re-read reserved as a Sync, then the level's full check of the merged tree);
`clash` (a non-empty `resdiff`: rejected as a failed landing). At C0 the re-read is the only remedy (D29).

**To P4.** `AdviceReady` is one input event; its effects are the order of items and the batch of unstarted items. S9
holds in every reachable state: no published tree, obligation, met item or balance changes in its step (D30).

**To the designer.** The checker's lines `S1` to `S12` are properties of the machine, not the seven repairs S1 to S7
of the merged list. `check-design.mjs` matches `PASS Sn` by name: a row of the hypothesis for repair Sn that names the
checker would be satisfied by the machine's Sn line, which says something else. Name the machine's lines in words
there, or rename one of the two series. The checker prints one `PASS Xnn` line for X01 to X22 and X24; X23 has none
(Cases). It runs in about 20 s.

### D20. Objects, keys and generations

**Depends on.** FRAME section 3; repair 6.
**Alternatives.** (a) One job record whose sub-state is implied by handlers (the replaced design). (b) Seven objects,
each with its states, ids and generations: job, session (attempt), item, queue entry (landing), run, obligation,
account; every result carries its key.
**Ruled out.** (a): implied state is where Fa D1a, D3e, D3f and Cx 5 lived: a handler could not say whose message a
late result was.
**Choice.** (b). An observation is keyed by (tree, check specification, environment); a run by (kind, tree); an entry
by item, with session and attempt generation; a session's generation rises at each start, so a LandFail carrying an
old generation does not reach the new attempt (S32, else S33 to the holder). The owner-line run is keyed by the
owner's tree. Only rows change states (the holder's end and the settlement are rows S30, A04).
**Why.** A scheduler can refuse what it can attribute (Q08b p3); Zuul freezes one repo state per item (Q09e). Keys turn
attribution into equality. The checker's mutation run showed it: storing a cancelled run's late result changed no
line, because a result keyed by its exact tree cannot be read as another tree's.
**Rests on.** record: research-tree/build/units/kit-design/P2.notes.md; record: research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md
**Refuted if.** A replay finds a result applied under a key other than its own, or a reachable situation the seven
objects cannot name.

### D21. One commit point: the head of a queue of landings, with runs ahead

**Depends on.** D20; repair 3.
**Alternatives.** (a) Apply results as they arrive (the replaced design: a result ahead closed a unit, struck a test,
started a redo). (b) Locks per item and per test, taken before work. (c) A FIFO queue of landings; results ahead are
observations; lasting changes only at the head, against the published line and the current obligations.
**Ruled out.** (a): every history of Cx 2 and Fa D2a to D2c is a result on an unpublished tree changing lasting
state. (b): a lock needs the read set ahead of time; the scheduler "can predict neither the operations that will be
submitted in the future nor the relative order" (Q08k p21), and an agent's change exists only when made.
**Choice.** (c). The head has the scheduler's three outcomes (Q08j p20): publish; remove (the item back to a session);
wait (for a run, a probe, the owner-line run, a re-read). Only rows marked `commit` change the tip, an obligation, a
met item, a redo or the delivery (S2, every reachable state). Runs ahead are Zuul's speculative prefixes: each entry's
run is of the tip plus every landing ahead of it, `c` at once; a removal cancels the runs behind. At window G = 2 the
head publishes two landings when the deeper prefix passes before the head's own run ends; a failing group blames no
one and waits.
**Why.** The prefix tree is the change "applied to the tip ... exactly as it is going to be merged" (Q09a), so a run
ahead is an observation the head uses unchanged. Order of the queue is order of commitment, so nothing behind a failing
head is judged (Q09b: X04), and a landing built on a removed one goes with it (Q09d, row E02).
**Rests on.** record: research-tree/build/units/kit-design/P2.notes.md; record: research-tree/build/units/kit-algorithm/REVIEW-CODEX.md; count first: how often the deeper prefix passes while the head's own run is still running
**Refuted if.** The checker or a replay shows a lasting change by a row not marked `commit`, or a published tree that
one-at-a-time testing of the same landings would not publish (S3 also counts group publications a single test of the
head would differ on: 0).

### D22. The verdict computed once, at the head, from stored observations

**Depends on.** D21, D24.
**Alternatives.** (a) Cache a verdict per landing when its run ends. (b) Store per-test observations under the key;
compute the verdict at the head, against the obligations current then.
**Ruled out.** (a): a cached verdict copies a fact that depends on obligations that change after it was made; the lost
fix of Cx 2 (third history) is such a copy. A repeated fact needs every copy updated (D 4.1).
**Choice.** (b), `judge`: `tests` targets must pass and `new` ids must fail; each obligation passed on the tip that the
candidate fails is a regression only after a probe of the tip (D24); in an integration only the meet counts (D32).
Observations of trees no longer a prefix are dropped.
**Why.** One fact in one place. X07 then follows from where the verdict is computed, not from a rule about it.
**Rests on.** D 4.1; record: research-tree/build/units/kit-design/P2.notes.md
**Refuted if.** The checker finds a head decision that differs from one-at-a-time testing on the world (S3), or a
replay finds a verdict that would change if recomputed at the head.

### D23. The check as a parameter, C0 to C3

**Depends on.** D22; FRAME sections 1 and 2; P3 D46 and D49; repair 5.
**Alternatives.** (a) Assume a full per-test run (the replaced design). (b) A handler per missing feature: no targets,
flaky, no command. (c) One machine with `job.level`; the level changes only which observations exist.
**Ruled out.** (a): fails on every codebase without stable ids (Fa D1, Cx 4, Cx 7). (b): the pile of ifs repair 5
removes.
**Choice.** (c). One row reads the level: E09, "no check exists: published unverified", placed after the text, clash
and overlap rows. C0: no run starts, nothing is met or reported verified; landings serialise behind P3's overlap
answer and the re-read. C1: one observation id, the command. C2: ids. C3: C2 with the specification hash in the key,
so a changed test file is a different observation and a test change is a landing of its own. Flakiness is not a case:
an id seen both ways is what makes an obligation unknown (D24).
**Why.** The level decides which evidence exists; the head's rule over evidence stays one rule. The worlds `nocheck`
(C0, every pair's overlap unknown) and `cmd` (C1) run through the same table as the C2 worlds; S12 checks that no run
starts and nothing is met at C0.
**Rests on.** record: research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md; record: research-tree/build/units/kit-design/P3-CODE-FACTS.md; record: research-tree/build/units/kit-design/machine/check-output.txt
**Refuted if.** A row other than E09 has to read the level, or a C0 or C1 replay publishes a tree that the same
landings tested one at a time would not, without the report saying the outcome is unverified.

### D24. Obligations three-valued; a failure counts after one probe of the parent

**Depends on.** D22, D23.
**Alternatives.** (a) A set K of test ids, an id struck when it fails (the replaced design). (b) A status per id on the
published tip, none, passed, failed or unknown; a candidate's failure counts against `passed` only after one probe of
the tip; a probe failure turns `passed` into `unknown`.
**Ruled out.** (a): a test that fails now and then is struck, and a later real regression of it publishes (Fa B7a,
Cx 4).
**Choice.** (b), rows O01 to O10: none becomes passed or failed at the first observation of a published tree; passed
becomes unknown on a probe failure and failed only from an integration outside the meet (D32); failed becomes passed
when a publication passes it, unknown when a probe passes it; unknown stays. No row returns to none (S10).
**Why.** Three values say what the evidence says. The probe asks the parent the candidate's question, so a failure is
a regression only if the parent passed it after the candidate failed it. One confirmed failure removes the landing.
**Rests on.** record: research-tree/build/units/kit-algorithm/REVIEW-CODEX.md; record: research-tree/build/units/kit-design/P2.notes.md; count first: share of test ids per suite whose outcome changes on an unchanged tree
**Refuted if.** A replay shows an id struck or a regression of a passed obligation published; or `unknown` grows on a
real suite until the obligations say nothing (then one probe is too few: count first).

### D25. Item targets typed: none, tests, new tests

**Depends on.** D22, D24; P1 D10, D11.
**Alternatives.** (a) An item closed when "its tests" pass, an empty list meaning done (the replaced design). (b) A
typed target: `none` (no verdict closes it; done only by its own publication, unverified), `tests` (ids that must pass
on the published tip), `new` (ids its landing registers, which must be present and failing).
**Ruled out.** (a): an item with no targets was closed by another's publication (Fa D1b), and tests written to fail
could not be registered (Fa D1c, Cx 1).
**Choice.** (b). An item is met (closed as done) only at a publication on which all its `tests` targets pass; its own
queued landing is discarded in the same step (E17), which is why row E01 is unreachable. A follow-up item that makes a
registered test pass has it as a `tests` target and the registering item as predecessor.
**Why.** What "done" means is a property of the target's type, so no row tests for emptiness.
**Rests on.** record: research-tree/build/units/kit-algorithm/REVIEW-FABLE-2.md; record: research-tree/build/units/kit-design/P2.notes.md
**Refuted if.** The checker finds an item met with a failing or a `none` target, or a registered id that was not
failing when registered.

### D26. Claims and precedence: one item per session, built on its own landings

**Depends on.** D20, D21; P1 D10.
**Alternatives.** (a) A session claims an item only when all its predecessors are published. (b) A session may also
claim an item whose predecessor is its own queued landing and build on it; every other session sees only published
trees.
**Ruled out.** (a): a list whose second item needs the first waits one full check per item, and a lone holder idles
(Cx 1).
**Choice.** (b), `nextClaimable`. One item in progress per session; one claim per item; an item taken back is free
only at its session's acknowledgment (D33).
**Why.** Processes of one transaction "can freely exchange messages" (Q08d p6); a landing that read its predecessor is
judged after it and removed with it (Q08e p6-7, row E02). Cascadeless reading for everyone else (Q08f p9, S7).
**Rests on.** record: research-tree/build/units/kit-design/P2.notes.md
**Refuted if.** The checker finds an item held by two sessions or queued twice (S6), or a state with items left and no
move (S5).

### D27. The account as machine state; a start buys its first claim

**Depends on.** D20; P1 D2, D3, D5, D6, D9, D17.
**Alternatives.** (a) P1's events with a start reserving its start and call ceiling only (P2b's encoding). (b) The
start reserves start, call ceiling and its first claim at that item's price, in full or not at all, and claims at once.
**Ruled out.** (a): a start could be paid and end at once when its claim could not be paid: a start whose batch earns
nothing, which P1 D9 rules out. The first run reached it in the text and width worlds; S4 now checks "no start paid without its first
claim".
**Choice.** (b), and P1's account (Hands). Reserve is asked only after a guard saw the balance pay it (A02
unreachable). Meter: the holder is credited and never cut; a helper extends in full at the doubled price or is taken
back. LandFail: back to the batch at the doubled price (S32) or to the holder (S33). Close of an attempt charges its
spend and its one overrun call. Publish credits the landing's work; Discard charges it. Sync is reserved; refused
means no sync. The plan call is reserved at P1's beat.
**Why.** A start exists to do item work (P1 D9); reserving the first claim with it makes "a start the balance cannot
pay does not happen" true of the whole act. Chains end: each step doubles against `B ≤ alpha·cap + E`.
**Rests on.** record: research-tree/build/units/kit-design/P1-ACCOUNT-SPLIT.md; record: research-tree/build/units/kit-design/P2.notes.md; count first: holder work before the first split is paid, per class of job
**Refuted if.** The checker finds `B < 0`, spend above `(1 + alpha)·U + E`, a chain longer than
`log2((alpha·cap + E)/r0) + 1` steps, or a start with no claim; or replays show the first-claim reservation delaying
opening splits by more than they gain.

### D28. Stops as events with a reason

**Depends on.** D27; P1 D18.
**Alternatives.** (a) Stop the job at two equal failure signatures; cut a session at tokens since its last best (the
replaced design). (b) `Stopped(reason)` as a session's input event, reasons ceiling, crash and end_turn; OwnerStop and
the cap as job events; no row reads a failure signature.
**Ruled out.** (a): two stops with one failing test stopped the job (Fa D3c, Cx 11); the stall clock cut a healthy
holder (Fa D3d).
**Choice.** (b). Holder: ceiling or crash, a successor continues (S05); end_turn closes its claimed item as not done
(S04). Helper: ceiling or crash, a paid successor (S07) or take-back (S08); end_turn returns its item to the holder
(S06). Only OwnerStop enters `stopping` (S8, in the table and in every state); `stopping`, `closed` and `stopped` are
states; after the owner's stop the only spend is one call in flight per session.
**Why.** A stop is an observation of one session, not of the job. The job ends by its variant (items fall to
published, met or closed; chains end; the cap) or by the owner.
**Rests on.** record: research-tree/build/units/kit-design/P1-ACCOUNT-SPLIT.md; record: research-tree/build/units/kit-algorithm/REVIEW-FABLE-2.md
**Refuted if.** The checker finds `stopping` entered on another event, spend after the owner's stop beyond one call
per session, or a deadlock or cycle (S5).

### D29. The overlap answer from P3 at the head

**Depends on.** D21; P3 D43, D44, D49.
**Alternatives.** (a) Git's text merge alone. (b) An overlap as a failed landing: removed, price doubled (P2b's
encoding). (c) A delay: on `yes` or `unknown` the head reserves a Sync and waits for its session's re-read; `same`
moves the landing's base to the tip and the level's full check of the merged tree judges it; `amend` removes it as a
failed landing; `clash` (a resolution diff) rejects it at once.
**Ruled out.** (a): blind to a read of what another change wrote (Q08i p12, the lost update). (b): charges a chain
step for a dependence the session could not see, and throws away a change the re-read would keep.
**Choice.** (c), rows E04 to E08, S34, S35. A session gone or cancelling, the automatic integration (no session), or a
re-read the balance cannot pay: the landing goes on as a failed landing (E05, E08).
**Why.** The scheduler's actions are execute, reject and delay, and a delayed operation is later executed or rejected
(Q08j p20, re-opened). A possible interference is neither pass nor fail, so it is a delay; a definite clash is a
reject. After the re-read the change is tested as it will be merged (Q09a): the queue's prefix run is that test.
**Rests on.** record: research-tree/build/units/kit-design/P2.notes.md; record: research-tree/build/units/kit-design/P3-CODE-FACTS.md; count first: share of landings whose overlap answer is yes or unknown, per facts level
**Refuted if.** The checker finds a landing published over an overlap it did not re-read (S12); or replays show
re-reads answered `same` so often that the waits cost more than the clashes caught.

### D30. AdviceReady changes nothing lasting

**Depends on.** D20; P4 M6.
**Alternatives.** (a) Advice decides which landings go first or whether one is checked. (b) One input event whose only
effects are the order of items and the batch of unstarted items.
**Ruled out.** (a): a wrong answer would change what lands or what is spent (merged list section 6).
**Choice.** (b), rows J12 (running) and J13 (any other state: nothing). S9: in every reachable state the event, and
the internal steps it causes, leave published trees, obligations, met items and the balance as they were (36162 advice
transitions checked, with order and batch advice from a list that may be wrong).
**Why.** The machine keeps its promises with no model (R7); the event is where model output enters, so the property
is checked there.
**Rests on.** record: research-tree/build/units/kit-design/P4-MODEL.md; record: research-tree/build/units/kit-design/machine/check-output.txt
**Refuted if.** A replay finds a head decision wrong (S3) only when advice is in the log, or the advice step itself
changes a lasting component.

### D31. The base run on demand

**Depends on.** D24; P1 D14.
**Alternatives.** (a) Always run the base suite at the start (the replaced design). (b) A probe of the tip only when a
decision needs it: a candidate fails a test whose obligation is `none` on a tip never observed, or fails a `passed`
obligation the tip was not probed for since its publication; an eager base run as a parameter.
**Ruled out.** (a): a small job pays a suite run one session would not (Fa C2, Cx 7), and a job can end before the
base run does (Fa D4, Cx 5).
**Choice.** (b). Lazy by default: the base run is the first probe. Eager: it starts with the job, is not a probe (a
candidate failure still needs a probe made after it), and is cancelled when no decision needs it; its late result is
dropped (R02).
**Why.** An observation is made when a decision needs it; nothing about future operations is predicted (Q08k p21). A
one-item job makes one run.
**Rests on.** record: research-tree/build/units/kit-design/P1-ACCOUNT-SPLIT.md; record: research-tree/build/units/kit-design/P2.notes.md; count first: share of jobs whose first candidate fails a test
**Refuted if.** The checker's small worlds start a run one session would not make, or a job waits for a base run no
decision needs.

### D32. Foreign commits on the owner's line

**Depends on.** D21, D24.
**Alternatives.** (a) Rebase the job line on the moved owner's line (the replaced design was silent: Fa D4, Cx 2).
(b) The job line stays private; ForeignCommit adds an integration item with an automatic landing queued; at the head
it is judged on the meet, the tests passing on both the job's tip and the owner's tip; if the automatic landing is
stale or overlaps, the holder makes it.
**Ruled out.** (a): the obligations would take in failures the job did not make, and a red owner's line would block
every landing.
**Choice.** (b), rows J03 to J05, O05. An integration failing a test that fails on the owner's line too turns that
obligation `failed` (outside the meet, listed in the report). During the close the job reopens for the integration
(J04); after the cap the result stays on the job line (J27).
**Why.** The meet is what both lines vouch for; anything outside it is the owner's line's own state.
**Rests on.** record: research-tree/build/units/kit-design/P2.notes.md; record: research-tree/build/units/kit-algorithm/REVIEW-CODEX.md
**Refuted if.** The checker or a replay delivers a tree failing a test that passes on both lines, or delivers after the
owner's line moved without its integration published.

### D33. Cancellation, acknowledgments and late results

**Depends on.** D20, D27.
**Alternatives.** (a) Free a claim when the cancel is sent. (b) A handshake: a cancel moves a session or run to
`cancelling`; a session's claim is freed at its CancelAcked; a run's late result is dropped; the call in flight is the
session's one overrun, paid from its call ceiling.
**Ruled out.** (a): the item could be claimed by a second session while the first still writes (Cx 1).
**Choice.** (b), rows S14, S15, S22, R02, R04; a repeated cancel does nothing (S23, R05).
**Why.** "pass an operation, wait for an acknowledgment, pass another operation" (Q08l p22). The key (D20), not the
dropping, is what makes a late result harmless; dropping saves work.
**Rests on.** record: research-tree/build/units/kit-design/P2.notes.md
**Refuted if.** The checker finds an item held by two sessions (S6), or a replay finds a late result that changed a
verdict.

### D34. The close: one delivery

**Depends on.** D21, D32.
**Alternatives.** (a) Push each publication to the owner's line. (b) The job line is private; the close is one
compare-and-set of the owner's line when every item is published, met or closed and nothing is queued, running or
claimed.
**Ruled out.** (a): a stop would leave half a job on the owner's line.
**Choice.** (b), rows J25 to J29: `closing` waits for quiescence; delivered only if the owner's line has not moved or
its integration is published; a stop never delivers (S11); `closed` and `stopped` absorb every event, each late input
kind offered in the check (S5).
**Why.** "if a transaction terminates normally, then ail [OCR: all] of its effects are made permanent; otherwise it has no effect
at all" (Q08a p1); nothing after Commit or Abort (Q08b p3); a publication is never undone (Q08c p5).
**Rests on.** record: research-tree/build/units/kit-design/P2.notes.md
**Refuted if.** The checker finds a second delivery, a delivery on a stop, or a change after `closed` or `stopped`.

### D35. The machine as a total table, checked exhaustively

**Depends on.** D20 to D34; repair 6.
**Alternatives.** (a) Handlers in prose with lemmas by reading. (b) A table of rows (object, states, event, guard,
target, actions), each cell ending in an `always` row, rows marked `commit` and `unreachable`; a checker that tries
every order of input events in small worlds, with an oracle judging each head decision against one-at-a-time testing.
**Ruled out.** (a): the replaced design's lemmas missed faults one reviewer found and the other did not (repair 3).
**Choice.** (b). 7 objects, 13 input and 21 internal events, 119 rows, 160 cells. 15 worlds (3 items at most, holder
and one helper, queue up to 3, 1 or 2 runs at once, window 1 or 2, C0, C1, C2), depth-first with hashed states, cycles
by back edges, deadlocks as states with no move; 23 named histories; properties S1 to S12. One run of six deliberate
breaks: five turned lines FAIL (S3, S4, S12, X07, X08, X20); the sixth showed D33's point.
**Why.** A property checked in every reachable state of a world is a fact about the table within its bounds; a named
history is a fact about the case a review found. The build can be tested against the same table and event log.
**Rests on.** record: research-tree/build/units/kit-design/machine/check-output.txt; record: research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md
**Refuted if.** A fault found later in a replay is a state of a world within these bounds, or the build and the table
disagree on a replayed event log.

## Cases

Each: the property of the structure that removes it, then the checker's line (`machine/check-output.txt`).
- **X01.** A free-text item is planned by a reserved plan call at P1's beat; admitted items join the list (J07). `PASS X01`.
- **X02.** A `none` target is closed only by its own publication, never met by another's (D25). `PASS X02`.
- **X03.** A `new` target is judged by presence and failure; the obligation goes failed, then passed (D25). `PASS X03`.
- **X04.** Nothing behind the head is judged; the queue re-forms without the removed one (D21). `PASS X04`.
- **X05.** An item is met only at a publication, its own landing discarded in that step (D25). `PASS X05`.
- **X06.** A text conflict with a landing ahead gives no run and no verdict until that one is published (D21). `PASS X06`.
- **X07.** The verdict is computed at the head against the current obligations (D22). `PASS X07`.
- **X08.** Only observations of published trees reach the obligations (D21, D24). `PASS X08`.
- **X09.** Results are keyed by exact tree; a cancelled run's late result is dropped (D20, D33). `PASS X09`.
- **X10.** A failed landing is a chain step at a doubled price; unpaid, the item goes to the holder (D27). `PASS X10`.
- **X11.** Chains end, the holder's end of turn closes the item, the job closes, spend stays in the bound (D27, D28). `PASS X11`.
- **X12.** The holder has no reservation and no stall clock; a window line hands its attempt on (D28). `PASS X12`.
- **X13.** `stopping`, `stopped`, `closing`, `closed` are states; only OwnerStop enters stopping (D28, D34). `PASS X13`.
- **X14.** A start is charged; credit comes only from published item work and the holder's (D27). `PASS X14`.
- **X15.** A session builds on its own queued landing (D26). `PASS X15`.
- **X16.** A landing is judged alone at the head; the regression goes back to the first item (D21, D22). `PASS X16`.
- **X17.** The base run is a parameter; a job that ends first cancels it and drops its late result (D31). `PASS X17`.
- **X18.** An integration item judged on the meet, delivered once (D32, D34). `PASS X18`.
- **X19.** A claim is freed only at the session's acknowledgment (D33). `PASS X19`.
- **X20.** Three-valued obligations; a probe failure makes `unknown`, never strikes (D24). `PASS X20`.
- **X21.** Lazy base run: a one-item job makes the one run one session makes (D31). `PASS X21`.
- **X22.** The bound has no width in it; width changes and a window wait are input events (D27). `PASS X22`.
- **X24.** Stops and failures are events; no row reads a failure signature (D28). `PASS X24`.
- **X23 (no line).** Whether a long item with few tokens splits is a decision of P1's regime on the time clock
  (P1 D15); the machine has no clock, so the case is a replay count, not a state of a world.

## Limits

- Bounds: three items, one helper, queue three, two runs, window two, one foreign commit, two advice events per world;
  plan calls only in the free-text world. A fault that needs more is not excluded; the worlds are the cases of the reviews, not a proof.
- Keys in the worlds are trees only; specification and environment are fixed per world, so C3's pinned specification
  and a test-changing landing are designed (D23), not checked.
- Rows that never fire: J05 and J27 (a foreign commit after the cap; no world reaches the cap and a foreign commit),
  S23, S29, R05 (repeated cancels and exits).
- The world's test outcomes are a function of the tree; a test that changes with time, order or network is modelled
  only as one seen both ways on one tree.
- Counts first: shares of overlap answers per facts level, of flaky ids per suite, of first candidates failing, and of
  holder work before the first paid split.

DONE
