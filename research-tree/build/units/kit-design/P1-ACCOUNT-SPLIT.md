# P1: the account, the split rule, the time model and its regimes (repairs 1, 2, 4, 7; merged list section 8)

Part designers P1 and P1b, 1 December 2026, Opus. P1 read 01 to 06 in full (05 by OCR); P1b read 07 and 10 in full
and made or repaired the choices resting on them (D2 to D6, D11, D12, D15, D17, D18). Quotes: `P1.notes.md`.
Not reached by a graph of thoughts: one designer reasoning from the sources, the merged list and the two reviews.

## Hands to the others

**To P2 (the account as machine state; every number below is a parameter, none from one person's history).**
- State per job, per token unit k in {counted, fresh} (counted = input + cache creation + cache read + output, once
  per message id; fresh = without cache read): `U[k]` credited item work; `B[k]` balance; `res[a][k]`, `spent[a][k]`
  per attempt a; `alpha` (default 1); `E[k]` fixed at JobStart; `cap[k]` the owner's per-job cap; per helper
  `items_claimed` (at most one in progress); `held_by(item)`; per item `price[item]` (first the cautious r0) and
  `closed(item)`; `g_plan` (plans refused).
- Invariant after every event: `B[k] = alpha·U[k] + E[k] − charged[k] − Σ_open res[a][k]` and `B[k] ≥ 0`.
- `Reserve(a, kind, r)` (start, plan, sync, claim at `price[item]`): only if `B[k] ≥ r[k]` for both k; else the action
  does not happen and its items stay with, or go back to, the holder. `Meter(a, Δ)`: `spent[a] += Δ`; at
  `spent[a] ≥ res[a]`, `Extend(a)` reserves `res[a]` again only if `B` pays all of it, else `TakeBack(a)` at the next
  call boundary; `LandFail(item)` on a helper's landing does the same. Each doubling or ended attempt sets
  `price[item]` to twice the chain's last total. `Close(a)` of a start, plan, sync, redo or discarded attempt:
  `charged += spent[a]`, release `res[a]`. `Publish(item)` (head commit only): `U += item_work(item)`.
  `Discard`: charged. Holder spend: `U += Δ`, except from a
  `Sync` (a re-read after another's publication) to its next item commit, charged to its reservation.
- The holder (attempt 0) never reserves and is never refused or stopped by the account; only `OwnerStop`,
  `CapReached` and `JobClose` end it. `TakeBack(a)`: the helper stops at its next call boundary; its unclaimed items
  return at once, its in-progress item when its reservation is spent.
- Stops carry a reason (D18): `ceiling`, `crash`, `end_turn`, `take_back`, `owner_stop`, `cap`. `JobClose` when every
  item is published or `closed` and no attempt is open. Plan calls wait for the beat (D12).
- Cases for the checker: X10, X11, X12, X14, X21, X22, X24 (rows in "Cases").
- **Changed by P1b (07, 10 read).** `Extend` in full or not at all (was min(res, B)); `price[item]` carried to later
  claims; `LandFail`; stop reasons, `closed`, `JobClose`; the plan beat, `g_plan`.

**To P3.** I need `nbhd(item)` and `rw` only as "do two items' neighbourhoods meet" (an edge of the conflict graph,
D8), `size(item)` for order (D9), and `reach(symbols)` for the selected check S_sel (D14). `unknown` means an edge to
every item. **To P4.** `files(text)` and a size estimate, for batch order, briefs, separating free-text items and
W_est, moving the opening width only under D4's advice-free ceiling w_ceil (adopted from P4's M6); never for the
account's rules and constants or a stop.

### D1. The unit and clocks of the account

**Depends on.** Nothing.
**Alternatives.** (a) Counted tokens only. (b) Fresh tokens only. (c) Both token units, each enforced; elapsed time
kept as a separate bound, not in the account. (d) One unit weighting cache reads at the plan meter's rate.
**Ruled out.** (a) and (b): Fa C5 shows a split can lower counted tokens while fresh tokens rise; a bound in one unit
leaves the other free. (d): the weight is one plan's meter, a constant of one vendor and one person (repair 7).
**Choice.** (c). Two balances, one per token unit; an action happens only if both can pay. Time is not traded against
tokens inside the account; it has its own bound (D7).
**Why.** A bound that holds by enforcement must hold in the unit the reader judges; the seven measures name token
count, and both readings of "count" occur in the record. Enforcing both costs nothing but a second comparison.
**Rests on.** record: research-tree/build/units/kit-algorithm/REVIEW-FABLE-2.md; record: research-tree/build/units/kit-algorithm/REVIEW-CODEX.md
**Refuted if.** A replayed job satisfies both balances and still exceeds (1 + alpha)·U + E in either unit.

### D2. What earns credit

**Depends on.** D1.
**Alternatives.** (a) Every tick of every session (the replaced design). (b) Credit from a session's first write.
(c) The holder's own spend as metered, plus a helper item's work credited only when that item is published.
**Ruled out.** (a): start-up earns the next start (Fa B1, Cx 6: W = 3.1 > 2.2). (b): a helper whose item is later
discarded keeps credit it did not earn, so a charge-back is needed and can lag.
**Choice.** (c). A helper's spend from its spawn to its first item commit is a start, charged; its spend on an item,
from claim to that item's landing commit, is credited at the item's publication; never before.
**Why.** Credit given only at the commit point cannot be undone, so discarded work is charged with no reversal. The
holder is the one session: its spend, first reading included, is the baseline's, except re-reads caused by others'
publications (charged, D3). This is heartbeat's credit (07 p5-6: only sequential transitions earn it; machines restart
at 0 at a promotion) summed over sessions, Karger's potential (03). There it is the same computation's by
construction; here a helper's item work equalling one session's is assumed.
**Rests on.** record: research-tree/build/units/kit-design/P1.notes.md; record: research-tree/build/units/kit-algorithm/REVIEW-FABLE-2.md; assumption
**Refuted if.** A job's replay shows a start, a reading, a plan or a discarded attempt raising `U`, or a helper's
credited item work above one session's on the same item beyond the spread of two runs.

### D3. What is reserved and charged, and when

**Depends on.** D1, D2.
**Alternatives.** (a) Charge when an action ends (the replaced design's R). (b) Reserve a cautious estimate before
every chargeable action, extend by doubling, stop at the call boundary when the balance cannot pay. (c) A fixed count
per kind (redo cap, restart budget).
**Ruled out.** (a): charges lag the spending in flight (Fa B2, Cx 3). (c): one constant per kind is the pile of rules
repair 2 removes, and the next kind needs a new one.
**Choice.** (b) for every action that exists only because of parallel work: a helper's start and reading, a plan call,
a redo after a failed landing, a holder re-sync after another's publication, an extension. Real amounts are charged;
the most an action can overrun is one model call, bounded by the per-call ceiling `c_call`. An extension reserves the
action's total again, in full or not at all; a failed landing is a step of the same chain.
**Why.** Sgall's restart method (04 p21): guess, stop what outruns the guess, double; the reserved total stays within
twice the real amount, and `c_call` caps the last overrun. Taken in part, an endless extension lives on what others add
to B; taken in full, its demand doubles against a bounded B and it ends (D17). A failed check is a step of its chain.
**Rests on.** record: research-tree/build/units/kit-design/P1.notes.md; record: research-tree/build/units/kit-algorithm/REVIEW-CODEX.md
**Refuted if.** A replay finds a parallel-only action that ran without a reservation, an overrun larger than one call,
or an extension taken in part.

### D4. alpha and E

**Depends on.** D1 to D3, D13.
**Alternatives.** (a) alpha = 1/k from a minimax over m (replaced design). (b) alpha as an operator limit, E fixed at
JobStart from the regime's opening width. (c) E proportional to an estimate of the job's size.
**Ruled out.** (a): the minimax is wrong at m = 3 and below (Fa B5, Cx 10). (c): a wrong estimate moves the bound.
**Choice.** (b). alpha = 1 by default, an operator limit stated in the report, not an estimate. E = (w0 − 1)·r_start +
w0·c_call, computed once at JobStart from the opening width w0 (D13) and the cautious start reservation r_start, and
printed; with no split planned, E = c_call. Advice (P3 D47, P4 M6) moves w0 only under a ceiling computed without it,
w_ceil = min(the list's count, c·Z/S + 1, the window fit, workers), so E ≤ (w_ceil − 1)·r_start + w_ceil·c_call;
**Why.** The additive term is the standard form of competitiveness (03; 04 p3); E lets a split by knowledge start
before any credit exists. alpha is heartbeat's τ/N, a limit set as the source sets N (07 p3, p9: N = 20τ for 5 %);
with a start about 0.6 of a median item (merged list section 3) a small alpha forbids every split, so alpha bounds the
worst case, and the regime test and the windows (r57-0414) set the spending. The ceiling keeps the bound free of the
model: a wrong answer moves the width only (R7).
**Rests on.** record: research-tree/build/units/kit-design/P1.notes.md; record: research-tree/build/units/kit-design/P4-MODEL.md; assumption
**Refuted if.** The owner's measures show alpha = 1 lets a failing split spend more than its predicted gain is worth;
then alpha is lowered as a limit, never as a forecast.

### D5. The holder, and taking work back

**Depends on.** D2, D3.
**Alternatives.** (a) Every unit a peer, stopped by budget. (b) One holder that never stops on the account, takes back
any unclaimed item at any time and an in-progress item when its helper's reservation is spent.
**Ruled out.** (a): the budget cut a healthy holder (Fa D3d) and no one finished the stopped work (Fa D3f).
**Choice.** (b). Claims are per item and atomic; a helper holds at most one item in progress; its other items are
unclaimed and the holder takes them whenever it has no ready item of its own. The holder ends only on the owner's stop,
the per-job cap, or the close.
**Why.** The baseline always makes progress, so the job ends where one session would end plus named waits (D7); every
parallel loss is a charge, bounded by D6. The per-job cap is an operator limit (Cx 3: "an absolute cap bounds spend").
An item taken back stays claimable: no decision to run work in sequence is final (07 p12).
**Rests on.** record: research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md; record: research-tree/build/units/kit-algorithm/REVIEW-CODEX.md; record: research-tree/build/units/kit-design/P1.notes.md
**Refuted if.** The checker reaches a state where an item is held by no live session and not by the holder.

### D6. The spend bound, by enforcement

**Depends on.** D2 to D5.
**Alternatives.** (a) A theorem from another machine (heartbeat Theorem 2). (b) An invariant of the account, kept after
every event.
**Ruled out.** (a): Theorem 2 (07 p6) needs a fixed τ per fork (p4) and credit from the same computation (p5-6), and is
proved in Coq, not in the paper; the kit's starts vary and its credit is not that computation's (Fa B1, Cx 6).
**Choice.** (b). Derivation, per token unit: total spend = U + charged. Every charge was reserved from B or is an
overrun of at most one call while an attempt is open; at most w_max attempts are open. B ≥ 0 at every reservation, so
charged ≤ alpha·U + E − B_end + (open overruns, already inside E's w0·c_call term while w ≤ w0; each later start
reserves its own c_call). Hence spend ≤ (1 + alpha)·U + E on every job, for any start cost, clash rate or codebase. The holder's own spend is U.
**Why.** Kleinberg-Tardos's structural bound (01 p33): an invariant that holds after each step, not a comparison
with an optimum the program cannot see (03, "Lower Bound can be proven without knowing OPT").
**Rests on.** record: research-tree/build/units/kit-design/P1.notes.md
**Refuted if.** P2's checker finds an event that lowers B below zero or charges without a reservation.

### D7. The time model and bound, with every wait named

**Depends on.** D5, D10, D14.
**Alternatives.** (a) A ratio against an optimum (theorem C of the replaced design). (b) A bound against the holder's
own path plus named waits, and a prediction T = q + A + W/w + C_chk + waits for the gain.
**Ruled out.** (a): compared the kit with its own schedule (Fa B4) and needs a fixed m (Fa B3, Cx 8).
**Choice.** (b). Bound: T ≤ T_H + S_last + W_res + W_win + W_q, where T_H is the holder's own working time, S_last the closing check, W_res at most one
item's reservation, W_win the token-window
waits one session would not have had (at most the time to refill alpha·U + E of tokens), W_q the queue at the check
(finite: each item's failed landings are at most D17's count). Prediction: T = q + A + W/w + C_chk + W_win, q the time
before the split (0 by knowledge), A a helper's start, w the width, C_chk = S with batched landings and c ≥ 2 check
contexts, S + (bisection rounds) on a failure.
**Why.** A width that changes mid-job is Graham's anomaly (05 p1567: changing n to n' bounds the ratio by
1 + (n − 1)/n') and Pinedo's m(t) (06 p13); a bound against the holder does not depend on the width, so a change of
width or a window wait can only enter through the named terms (X22). The work/m and longest-item terms are the two
lower bounds of every schedule (02 p7; 06 p111).
**Rests on.** record: research-tree/build/units/kit-design/P1.notes.md; record: research-tree/build/units/kit-algorithm/REVIEW-FABLE-2.md
**Refuted if.** A run's time exceeds T_H + S_last + W_res + W_win + W_q with each term measured from its log.

### D8. Split by knowledge first, at once

**Depends on.** D4, D13; P3's facts, P2's admission.
**Alternatives.** (a) Blind always (the replaced design). (b) Knowledge first: a given list, an admitted plan, or
code facts showing items separate; split at once to the width the regime allows; the blind rule only for work of
unknown shape.
**Ruled out.** (a): it splits only after A + S and gives away half (merged list section 8); no deterministic blind rule
beats 2 − 1/m (04 p20).
**Choice.** (b). Items known at JobStart form a conflict graph (an edge where P3's neighbourhoods meet, or unknown);
the width is w0 = min(antichain of ready items, independent set of the conflict graph, w_ceil of D4); the conflict
graph may rest on advice for free text (P3 D47), w_ceil never does. Items joined by an edge go to one batch or land in
order.
**Why.** Conflicting jobs scheduled as an independent set at a time (04 p30); the depth of the items is the useful
width (01 p22); with all jobs known and m ≥ n, start everything without a predecessor at once (06 p103, CPM).
**Rests on.** record: research-tree/build/units/kit-design/P1.notes.md
**Refuted if.** On replayed list jobs a split at once does worse than the blind rule on the same items.

### D9. A batch sized to pay for its start, ordered by advised size

**Depends on.** D3, D8.
**Alternatives.** (a) Halves of a range. (b) Equal counts. (c) Batches whose expected item work is at least
r_start/alpha, items placed longest first where a size is advised, else in list order.
**Ruled out.** (a) and (b): one long item seen last doubles the time (02 p10-11; 04 p20).
**Choice.** (c). A batch is the items one helper may claim; it holds a queue, not a range, so the holder can take any
unclaimed item back. Order longest first (LPT, 02 p14: 4/3) when P3 or P4 advise sizes; critical path first when
predecessors are known (05 p1580; 06 p104).
**Why.** A start that cannot be paid back by its batch's work should not happen (06 p18: an optimal schedule need not
be nondelay). Sizes are advice: a wrong size costs speed only, because the holder takes back what is unclaimed.
**Rests on.** record: research-tree/build/units/kit-design/P1.notes.md; count first: item work distribution per class of job
**Refuted if.** Replays show batches below r_start/alpha gaining time net of their starts.

### D10. Task graph, batch and landing kept apart

**Depends on.** D8, D9; P2's landing.
**Alternatives.** (a) One unit for all three (replaced design). (b) Items with precedence; batches for starts; one
landing per item, queued at once; precedence met by an item's publication.
**Ruled out.** (a): the deadlock of Cx 1 and the late fault of Fa D5.
**Choice.** (b). A claim is per item; a predecessor's publication releases its successor to whoever holds the batch
or to the holder. More landings cost more check runs, so landings that wait are checked together (D14).
**Why.** List scheduling releases a job only when all its predecessors are finished (04 p7); here "finished" is
"published". The two-item chain of Cx 1 runs: A lands, is published, B is released.
**Rests on.** record: research-tree/build/units/kit-design/P1.notes.md; record: research-tree/build/units/kit-algorithm/REVIEW-CODEX.md
**Refuted if.** P2's checker finds a deadlock with acyclic items (X15).

### D11. The free-text plan: a proposal with admission tests

**Depends on.** D3, D8, D12; P2's tests on the plan.
**Alternatives.** (a) The holder's plan accepted as written. (b) A plan call reserved like a start, its output a
proposal admitted only if it passes the program's tests (items acyclic; each item typed `none`, test targets or
`new tests`; new tests run and fail as registered; items pairwise without conflict edges where facts exist); refused
means the holder goes on.
**Ruled out.** (a): Fa C4, Cx 14: a model's plan called a fact.
**Choice.** (b). At once for a free-text job whose regime test passes on a cautious size, else at the holder's first
beat (D12). A refused plan is charged and doubles the next beat; the report lists refused plans.
**Why.** A wrong plan costs one charged call, found at the step that made it (R6). A refusal is not final: work put in
sequence for good lands on the job's path (07 p12), and the holder knows more at each beat.
**Rests on.** record: research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md; record: research-tree/build/units/kit-design/P1.notes.md; count first: share of free-text plans admitted
**Refuted if.** Admitted plans lead to more discarded work than refused ones save.

### D12. The blind fall-back: the beat, what it pays for, which items a start takes

**Depends on.** D2, D3, D6, D9.
**Alternatives.** (a) The replaced design: at k·τ of tick credit the oldest session's range is halved into a new
session. (b) Heartbeat whole: per-session credit, reset at each start, a start every N = r_start/alpha. (c) Starts paid
by the pooled balance (D6) and placed by D9; a beat only for the plan call, at credited holder work since the last plan
call of 2^g·r_plan/alpha, g the plans refused.
**Ruled out.** (a): tick credit lets a start pay for the next (Fa B1, Cx 6), where the source credits only sequential
transitions, every machine restarting at 0 (07 p5-6); it splits the oldest frame, for a loop half the outermost loop's
range (p6, p8), and the oldest session's list is neither (Cx 9). (b): its bounds need τ fixed per fork (p4), an
environment inherited free (p6) and τ far below N (N = 20τ, p3, p9); a start here is about 0.6 of a median item
(merged list section 3), so k ≈ 1, a span counting τ at every fork is no lower bound (Fa B5 ii), and a reset per
session would bar E (D4).
**Choice.** (c). At a beat, on either clock (D15), the regime is re-tested and, if work remains with no admitted items,
a plan call is reserved (D11). A start beyond w0 needs the balance, a worker and the window, and takes the head of the
unclaimed pool in D9's order. No span bound is claimed; time is D7's.
**Why.** What carries is the credit: threads "only at a beat ... and make sure to do useful work in between" (07 p1);
pooling sums Theorem 2's per-machine credits and changes only when starts come (p6, p11). The oldest frame is promoted
"to minimize the span degradation" (p6); D9's critical-path head serves that end, and nothing is halved since a session
owns only what it claims. Nothing is final (p12). Doubling the beat holds refused plans to log2(alpha·U/r_plan) + 1;
assumption: a later plan is no less likely admitted. Waiting for a worker is p2-3's lazy splitting; with no span
claimed it costs speed only.
**Rests on.** record: research-tree/build/units/kit-design/P1.notes.md; record: research-tree/build/units/kit-algorithm/REVIEW-FABLE-2.md; assumption
**Refuted if.** Free-text jobs reach an admitted plan later under the doubling beat than under a beat of r_plan/alpha,
by more than the refused plans it saves; or a start, a reading or a redo moves a beat.

### D13. The regime: when a split can gain

**Depends on.** D7, D14; P3 (start cost, S_sel), P4 (sizes).
**Alternatives.** (a) Split whenever credit allows. (b) Before any split compute T_split = q + A + W_est/w + C_chk and
T_one = W_est + S; split only if T_split < T_one − margin and the opening starts fit E and every window.
**Ruled out.** (a): a small job paid two suite runs (Fa C2, Cx 7).
**Choice.** (b), with W_est the cautious estimate (the size advice, else the list's count times the prior item
length; advice may raise it, but the width it justifies stays under D4's w_ceil), A and S the job's own measurements
once they exist (D15). Outside the regime: one session, no base run, no added check, and the report says "ran as one
session: split predicted not to gain (A, S, W_est)". Re-evaluated at each publication and each beat.
**Why.** Repair 1(c): a computed statement of when a split gains. Layer 2 lowers A (the helper handed its
neighbourhood) and S (S_sel, the tests that reach the change); layer 3 lowers A (files for the item); both enter only
as inputs here.
**Rests on.** record: research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md; count first: A and S per repository
**Refuted if.** Jobs ruled outside the regime gain when split on replay, or jobs inside it lose.

### D14. Check terms: batched landings, a small job pays no added run

**Depends on.** D10; P2's check levels C0 to C3.
**Alternatives.** (a) A full check per landing in sequence. (b) Landings that wait are checked together on one tree,
c contexts testing ahead, a failing batch bisected; the base run only when the regime test passes.
**Ruled out.** (a): at S = 596 s eight landings take 4,768 s of check (Cx 12).
**Choice.** (b). C_chk = S per batch; a failure costs about log2(batch) more rounds. C0: no check term, no verified
outcome; splits only on F1 facts. A job that does not split pays exactly the closing check one session would run.
**Why.** A serial second stage fed long items first starves (06 p166); batching what waits amortises S (c1-0404 via
the merged list, repair 5).
**Rests on.** record: research-tree/build/units/kit-design/P1.notes.md; record: research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md; count first: c, the check contexts that do not slow each other
**Refuted if.** Batched landings in replay publish later than per-landing checks.

### D15. A long item with few tokens (X23)

**Depends on.** D2, D8, D13.
**Alternatives.** (a) Split only on token credit. (b) The regime and the beat read the time clock as well; the start
is paid in tokens from E.
**Ruled out.** (a): Cx 9's family never splits.
**Choice.** (b). Items known: split at once on time (D8) whatever their tokens. One indivisible item: not split, and the
report says "one item; no parts known".
**Why.** The time clock decides whether a split gains; the token account only decides whether it can be paid. The
source's beat counts cycles (07 p3, p7), one clock for work and for τ; the kit has two, each deciding what it measures.
**Rests on.** record: research-tree/build/units/kit-algorithm/REVIEW-CODEX.md; record: research-tree/build/units/kit-design/P1.notes.md
**Refuted if.** A job with known items and few tokens is held back by the account while E could pay its starts.

### D16. Constants as priors replaced by the job's own measurements (repair 7)

**Depends on.** D3, D4, D13.
**Alternatives.** (a) His medians in the promise. (b) Cautious priors that change speed only; each replaced by the
job's first measurement and logged.
**Ruled out.** (a): Fa B1, C5; Cx 12 to 14.
**Choice.** (b). r_start: a high quantile prior (count first), replaced by the job's first start's real spend. A: same.
S: the first check run of the job. Z (item length): the job's own first published items. c: one, until a second
context is shown not to slow the first. No constant enters D6: a wrong prior changes speed, never the bound.
**Why.** The bound is by enforcement of real charges; priors only size reservations and the regime test.
**Rests on.** record: research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md; count first: start spend quantiles on held-out repositories
**Refuted if.** A promise in the report depends on a prior that was not replaced.

### D17. No restart: an item's attempts are one chain whose price doubles

**Depends on.** D3, D5, D6.
**Alternatives.** (a) Luby's universal series: cut an attempt at 1, 1, 2, 1, 1, 2, 4 … times t0, start the item afresh.
(b) A backup attempt: a second session on a slow item. (c) The account alone: each redo a fresh reservation. (d) No
restart: an item's attempts are one chain whose price doubles at each overrun, failed landing or ended attempt,
reserved in full or not at all, carried to any later claim; unpaid, the item goes to the holder.
**Ruled out.** (a): its premises (10 p2, p4) fail: independent runs (a fresh session has the same brief and tree,
Cx 11); a correct answer whenever a run stops (a check is not one; C0 has none); restarts costing only their steps
(each pays a start, and the series runs most often at the shortest length, p10); p(∞) < 1 (an undoable item gives the
series no last term, Fa D3b). Its bound is an expectation with an unavoidable log factor (p9, p11). Counterexample: an
item needing 1.5·t0 every time costs 3.5·t0 and three starts, against 1.5·t0 and one start continued (remark (b), p6).
(b): breaks X19, pays a second start, gains only on independent attempts. (c): others' publications refill B, so a
landing that fails every time is paid again and again, each failure a check run and bisection rounds: W_q unbounded.
**Choice.** (d).
**Why.** A price doubling against a bounded balance ends: B ≤ alpha·cap + E, so a chain takes at most
log2((alpha·cap + E)/r0) + 1 steps whatever others publish. Only the price doubles: the session goes on with the
failing evidence, a run continued (the source's mixed strategy, p7), keeping its progress. One rule serves every chain,
so a new kind of parallel-only action needs none of its own (repair 2). The price is the item's, so an item cannot pass
between helpers at its first price.
**Rests on.** record: research-tree/build/units/kit-design/P1.notes.md; record: research-tree/build/units/kit-algorithm/REVIEW-CODEX.md; count first: share of failed landings that land at the next step
**Refuted if.** P2's checker finds a chain with more than log2((alpha·cap + E)/r0) + 1 steps or a claim below its
item's price; or replays show the doubling ending chains that would have landed, costing more time than it saves.

### D18. Stops, the stuck item and the end of a job

**Depends on.** D5, D17.
**Alternatives.** (a) The replaced design: job stop at two equal failure signatures; a cut at tokens since the last new
best. (b) A count of stops per item. (c) Stops as events with a reason, none read for a signature (Hands to P2): after
a window line or crash a successor continues the attempt; a helper's unlanded item returns at its doubled price; the
holder's end of turn closes as not done the items it claimed that turn and did not land, never prompted again; the job
closes when every item is published or closed and nothing is open.
**Ruled out.** (a): equal signatures show no common cause (Cx 11); hand-overs shared the stop handler (Fa D3c); the
stall clock cut a healthy holder (Fa D3d). (b): a constant per kind (repair 2).
**Choice.** (c). Only the owner's stop, the cap and the close end the job.
**Why.** The holder is the baseline's one session: its turn is one session's pass, where stock ends and reports;
prompting it again on an item it ended would restart the baseline, for which no premise of 10 holds (same brief, same
tree, a repeating cause). Every program loop has a variant: unprompted items fall each holder turn, chains end (D17),
the holder's attempt ends with the model's turn or the cap. So an undoable item costs its chain, one holder attempt, at
most the cap, and the job ends (X10, X11); no count cuts the holder, a window line does not end an attempt (X12); stops
with the same failing test are events of these kinds (X24).
**Rests on.** record: research-tree/build/units/kit-algorithm/REVIEW-FABLE-2.md; record: research-tree/build/units/kit-algorithm/REVIEW-CODEX.md; assumption
**Refuted if.** P2's checker reaches a state with nothing open, no promptable item and no close, or a close with an
item promptable; or replays show items closed at a turn's end that one more prompt would have landed, gaining more
than such prompts cost (count first).

## Predicted gain

The table and its terms are in `P1.notes.md`, section "Predicted gain" (moved for size, unchanged).

## Cases (each removed by a property of the structure)

- **X10.** A failed landing is a step of its item's chain; the price doubles against a bounded balance, so within
  log2((alpha·cap + E)/r0) + 1 steps the item is with the holder, whose end of turn closes it (D3, D17, D18).
- **X11.** Parallel spend ≤ alpha·U + E (D6); every chain ends (D17); the holder's ended attempt closes the item, the
  job closes when every item is published or closed, and the cap bounds the holder (D5, D18).
- **X12.** The holder has no reservation and no stall clock; a window line hands the attempt on (D5, D18).
- **X14.** Credit comes only from published item work and the holder's own; a start is a charge (D2).
- **X21.** Outside the regime there is no base run and no added check; the closing check is the one one session runs (D13, D14).
- **X22.** The spend bound has no width or wait in it; the time bound is against the holder's path, with width change
  and window waits as the named terms W_res, W_win (D6, D7).
- **X23.** The regime reads the time clock; tokens only pay (D15).
- **X24.** Stops are events with a reason; no transition reads a failure signature; only the owner's stop, the cap and
  the close end the job (D18).
- **X15 (with P2).** A claim is per item and a successor is released by its predecessor's publication (D10).

## Limits

07 and 10 read in full by P1b after P1's window line (ledger in `P1.notes.md`). Count first also: the holder's
re-sync spend (P2's Sync).

DONE
