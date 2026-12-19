## No return of the old faults

One row per structural cause (S1 to S7, the seven repairs of the merged list) and one per case of the reviews (X01 to
X24). "Checker case Xnn" means the line `PASS Xnn` in `research-tree/build/units/kit-design/machine/check-output.txt`
(last line `ALL PASS 23 cases, 130837 states`, exit 0), which `check-design.mjs` runs again. The machine's own property
lines are also numbered S1 to S12; they are not the repairs S1 to S7, so the repair rows below name them in words, with
the machine's number in brackets.

| id | property that removes it | shown by |
|---|---|---|
| S1 | The promise is stated per class of codebase (section 0) and each part of it is either an invariant of the machine (what reaches the line, the spend bound) or a measured quantity (the gain); the regime test is computed before any split and says when the kit runs as one session (D13); the check's level is one parameter of one table (D23) | the machine's run takes worlds at C0, C1 and C2 through the same table: head decisions equal one-at-a-time testing (machine S3) and at C0 no run starts and nothing is met (machine S12), all passing; the promise on codebases the design never saw is not showable before a run: held-out repositories (D51) |
| S2 | One account per job with `B = alpha·U + E − charged − open reservations` kept `≥ 0` after every event; every parallel-only action reserved in full or not at all; credit only from published item work and the holder's own; the holder never stopped by the account (D1 to D6, D17, D27) | the machine's account property (machine S4: B ≥ 0, spend ≤ (1 + alpha)·U + E, every chain within its step bound, no start paid without its first claim) holds in every reachable state of its 15 worlds; rows X10, X11, X14 and X22 below |
| S3 | One commit point: results ahead are observations keyed by exact tree; only rows of the head change the tip, an obligation, a met item, a redo or the delivery; the verdict is computed at the head against the current obligations (D20 to D22) | the machine's properties "lasting changes only by rows of the commit point" and "every head decision equals one-at-a-time testing" (machine S2, S3) in every reachable state; rows X04 to X09 below |
| S4 | Items with precedence, batches sized to pay for a start, one landing per item queued at once; a claim per item, freed only at the session's acknowledgment; a session builds on its own queued landing (D9, D10, D26, D33) | the machine's property "one item never held by two sessions" (machine S6); rows X15, X16 and X19 below |
| S5 | The check is a parameter at levels C0 to C3; obligations are three-valued with a probe of the parent before a failure counts; item targets typed none, tests, new tests; no row names emptiness or flakiness (D23 to D25, D31, D46) | the C0, C1 and C2 worlds and the flaky world run through one table with one row reading the level (machine S12); rows X02, X03, X20 and X21 below; C3's pinned specifications are designed, not run (P2 Limits) |
| S6 | The dispatcher is one total table of rows over seven objects with keys and generations, replayable from one ordered event log, checked exhaustively on small worlds (D20, D35, D50) | the machine's properties "table total: 160 cells, every cell ends in an always row" and "every path ends in closed or stopped" (machine S1, S5); 23 named histories pass; five rows never fire (J05, J27, S23, S29, R05), listed in P2 Limits |
| S7 | Constants are cautious priors that change speed only and are replaced by the job's own measurements; generality is shown on repositories the design never saw, never on one person's history (D16, D51, M5, M8) | not showable before a run: held-out repositories (D51) |
| X01 | A free-text job is planned by a reserved plan call at P1's beat; the plan is a proposal admitted by the program's tests; admitted items join the list (D11, D12, P2 row J07) | checker case X01 |
| X02 | A `none` target is closed only by its own publication, published unverified, never met by another item's publication (D25) | checker case X02 |
| X03 | A `new` target is judged by presence and failure at registration; its obligation goes failed, then passed (D25) | checker case X03 |
| X04 | Nothing behind the head is judged; the queue re-forms without the removed landing (D21) | checker case X04 |
| X05 | An item is met only at a publication, its own queued landing discarded in that step (D25) | checker case X05 |
| X06 | A text conflict with a landing ahead gives no run and no verdict until that landing is published (D21) | checker case X06 |
| X07 | The verdict is computed once, at the head, against the obligations current then (D22) | checker case X07 |
| X08 | Only observations of published trees reach the obligations; a discarded trial run changes none (D21, D24) | checker case X08 |
| X09 | Results are keyed by their exact tree; a cancelled run's late result is dropped and could not be read as another tree's (D20, D33) | checker case X09 |
| X10 | A failed landing is a step of its item's chain; the price doubles against a bounded balance, so the item reaches the holder within log2((alpha·cap + E)/r0) + 1 steps and the holder's end of turn closes it (D3, D17, D18, D27) | checker case X10 |
| X11 | Parallel spend stays within alpha·U + E; every chain ends; the holder's ended attempt closes the item; the job closes when every item is published or closed; the cap bounds the holder (D5, D6, D17, D18, D28) | checker case X11 |
| X12 | The holder has no reservation and no stall clock; a window line hands its attempt to a successor (D5, D18, D28) | checker case X12 |
| X13 | `stopping`, `stopped`, `closing` and `closed` are states; only the owner's stop enters `stopping`; after it the only spend is one call in flight per session (D28, D34) | checker case X13 |
| X14 | A start is a charge reserved with its first claim; credit comes only from published item work and the holder's own (D2, D27) | checker case X14 |
| X15 | A claim is per item; a successor is released by its predecessor's publication, or built by the same session on its own queued landing (D10, D26) | checker case X15 |
| X16 | Each landing is one item, judged alone at the head; a regression goes back to the item that made it (D10, D21, D22) | checker case X16 |
| X17 | The base run is on demand; a job that ends first cancels it and drops its late result (D31) | checker case X17 |
| X18 | The job line is private; a foreign commit adds an integration item judged on the meet of both lines; one delivery at the close (D32, D34) | checker case X18 |
| X19 | A claim is freed only at the session's acknowledgment of a cancel, so no item is worked by two sessions (D33) | checker case X19 |
| X20 | Obligations are three-valued; a probe failure on the parent makes an obligation unknown and never strikes it; one confirmed failure removes the landing (D24) | checker case X20 |
| X21 | Outside the regime there is no base run and no added check; the lazy base run makes a one-item job pay the one run one session makes (D13, D14, D31) | checker case X21 |
| X22 | The spend bound has no width or wait in it; width changes and window waits are input events and named terms of the time bound (D6, D7, D27) | checker case X22 |
| X23 | The regime and the beat read the time clock; tokens only pay; known items split at once on time, one indivisible item is reported as such (D15) | not showable before a run: a replay count (D15); the machine has no clock (P2 Cases) |
| X24 | Stops are events with a reason; no row reads a failure signature; only the owner's stop, the cap and the close end the job (D18, D28) | checker case X24 |
