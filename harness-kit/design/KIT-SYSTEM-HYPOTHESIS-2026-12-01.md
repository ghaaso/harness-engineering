# The Harness Kit as one system: the algorithm, the facts from the code, the adviser, its place in the kit, its test (1 December 2026)

Status: **hypothesis**, not passed. Nothing in it has been built or run on the kit. Designer session 8e44d724 (Opus
5.5, kind analyse), finished by its successor 13fe10f2, from the brief `research-tree/build/briefs/KIT-DESIGN.md` (the owner's words in its section 1
outrank this file) and the frame `research-tree/build/units/kit-design/FRAME.md`. Four parts were designed by helpers
that read their own sources in full; their decisions are carried here word for word from their files in
`research-tree/build/units/kit-design/` (P1-ACCOUNT-SPLIT.md, P2-PROTOCOL.md, P3-CODE-FACTS.md, P4-MODEL.md), each
with a notes file quoting page and passage. Sections 0, 1 and 6 and the closing tables are the designer's.

Not reached by a graph of thoughts: a frame fixed the interfaces first; four part designers (and three successors after
window lines: P1b, P2b, P2c) each weighed every decision of their part once against sources they read in full; the designer read the
four part files in full and settled the points where they meet (section "Consistency"); no thoughts were scored as
records.

## 0. The answer first

**The design.** A job always runs as one session, the holder, which never stops on a budget and takes back any work a
helper has not finished. Parallel work is speculation added beside it: paid from one account per job that the program
enforces, and taking effect only at one commit point, the head of a queue of per-item landings. Work whose parts are
known (a list, a plan that passes the program's admission tests, items the code facts show separate) is split at once
to the width the check, the windows and the workers allow; work of unknown shape is split only after a plan is
admitted. Facts read from the code (a symbol graph per published tree) decide which items can run side by side, check
every landing for a read-write overlap with what was published since its base (in both directions), select the tests a
change can reach, and hand each helper a map of its code. An open pre-trained model advises on the one question code
cannot answer, from plain words to files; it can move order, batches and briefs and nothing that lands or is spent.

**The promise per class of codebase** (frame section 1; the weakest cell is no tests, no parser, no model).

| class | does it split | what reaches the line | spend | time |
|---|---|---|---|---|
| C0 (no check), F0 (no parser) | no: one session (D49) | what one session writes; nothing reported verified | one session's | one session's |
| C0, F1 or F2 | items whose actual read and write sets do not meet land without a check; others land in sequence after a re-read (D49) | unverified, and reported so | at most (1 + alpha)·U + E (D6) | at most the holder's path plus named waits (D7) |
| C1 (one pass-or-fail command) | yes, by knowledge; with F0 the width is 1 (D49) | only trees the command passed on that exact tree | as above | as above |
| C2 (per-test results) | yes; selected tests per landing with F2, the full suite on the head when free and always at the close (D46) | every obligation passed on the exact published tree; observations three-valued | as above | as above |
| C3 (pinned specifications) | as C2; a change to a test is a declared landing of its own | as C2, on pinned specifications | as above | as above |
| any, with or without the model | the model moves width only under a ceiling computed without it (D4, M6) | unchanged | unchanged: E has an advice-free bound | only shorter |

**The predicted gain** (best-case arithmetic with no redo, from P1's time model, `P1.notes.md` section "Predicted gain";
not a measurement). Against one session doing the same work and the same check, and against stock Claude Code as he
uses it (2.2 threads busy by hand in his large jobs, measured on his transcripts).

| job | against one session | against stock |
|---|---|---|
| small, outside the regime (D13) | 1.0, no added run | 1.0 |
| no check and no parser | 1.0 | 1.0 |
| 40-minute list job, check 596 s | 2.7 | 0.98 |
| 40-minute list job, check 120 s | 4.0 | 1.7 |
| 40-minute list job with code facts (60 s selected check, 30 s start) | 6.3 | 2.8 |
| 40-minute free-text job, check 120 s | 2.9 | 1.25 |
| 4-hour job, check 596 s, 8 workers | 5.7 | 2.5 |
| 4-hour job with code facts, 16 workers | 14.6 | 6.6 |

Terms: the start (214 s) and the 596 s and 120 s checks are measured on this owner's helpers and this repository's
suite and enter only as priors replaced by the job's own measurements (D16); the 60 s selected check and the 30 s start
with a map are targets, `count first` (D46, D48); redo is `count first`. The two terms that do not shrink with workers
are the start and the check; layer 2 is what lowers both, so the gain over stock rests on those two counts.

**The largest risk.** That the start map and the advice do not cut a helper's reading before its first write, and the
selected check does not cut the check, on other repositories. Then the kit beats one session but only matches stock
on suites of ten minutes (0.98). The first counts of D51 settle this before any run of the kit.

**What needs his word next.** The counts of D51 step 1, which read his held transcripts and this repository only
(no run, no download); then about 0.8 GB of model weights for the adviser's as-is test (M8 step 2); then a cap for the
three-arm test on held-out repositories (D51 step 3), as a plan only.

## 1. The graph of decisions

Each part's decisions depend on the frame's interfaces and on the earlier parts as listed in their **Depends on.**
paragraphs. In dependency order: the account and the split (P1, D1 to D18) rest on the frame alone; the commit protocol
and the machine (P2, D20 onwards) encode P1's account and take P3's overlap answer as an input event; the code facts
(P3, D40 to D49) serve P1's split and P2's head; the adviser (P4, M1 to M9) fills only what P3 cannot answer and enters
through P1's ceiling and P2's `AdviceReady`; D50 (the kit) and D51 (the test) rest on all four.

P1's **Depends on.** lines form a loop (D4, D13, D7, D10, D8 and back to D4): each refers to another's definition. The
values are computed in one order at the job's start, which has no loop: priors (D16); the advice-free ceiling w_ceil
from the list's count, the check's capacity, the windows and the workers (D4); the regime test with the time model at
that ceiling (D13, D7, D14); the opening width w0 (D8); the allowance E from w0 (D4); batches (D9); one landing per
item (D10, P2). D7 needs only the form of a landing (one per item), not its value.

## 2. Part 1: the account, the split rule, the time model (designers P1 and P1b)

Carried word for word from `research-tree/build/units/kit-design/P1-ACCOUNT-SPLIT.md`; its section "Hands to the others" gives the interfaces.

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

## 3. Part 2: the commit protocol, the check as a parameter, the machine (designers P2, P2b and P2c)

Carried word for word from `research-tree/build/units/kit-design/P2-PROTOCOL.md`; its section "Hands to the others" gives the interfaces.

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

## 4. Part 3: facts read from the code (designer P3)

Carried word for word from `research-tree/build/units/kit-design/P3-CODE-FACTS.md`; its section "Hands to the others" gives the interfaces.

### D40. The fact model: a symbol graph per published tree, built in two stages

**Depends on.** FRAME sections 1 and 3.
**Alternatives.** (a) Text search on the diff only. (b) A program dependence graph per tree (statements, flow and
control edges). (c) A symbol graph: definitions, references with role (read, write, call, import), import edges and the
enclosing definition of each reference, built per file, references resolved by a separate language-independent stage.
**Ruled out.** (a): names without binding; text merge gives "no guarantees" about behaviour (item 10 p346). (b): its
theory covers "scalar variables only ... We ignore procedure calls" (item 08 slide 3, item 10 p345); no builder exists
across languages, and the kit's units of change are definitions, not statements.
**Choice.** (c). Scopes, declarations, references and imports as in scope graphs; a reference is attributed to its
enclosing definition by range containment; edges definition to definition by reference role.
**Why.** Neron et al. split resolution into a language-specific construction and a language-independent resolution
(item 18 p205), and construction "should be syntactic" (p208); stack graphs keep each file's subgraph isolated so
it can be built from that file alone (item 15 p8:1). SCIP's occurrence roles (Definition, Import, WriteAccess,
ReadAccess, Generated, Test) and enclosing ranges (item 30) are the same data in exchange form. The graph keeps
ambiguous and missing bindings as data (item 18 p206), which is what a tree under edit holds.
**Rests on.** record: research-tree/build/units/kit-design/P3.notes.md
**Refuted if.** On replayed landings the symbol graph misses a dependence that a statement-level graph of the same
files shows and that the merged-tree check then fails on.

### D41. Builders: tree-sitter for every language with a grammar, a compiler-backed SCIP indexer where one exists

**Depends on.** D40.
**Alternatives.** (a) tree-sitter tags only. (b) Stack graphs. (c) Compiler-backed indexers only. (d) Tier A always:
tree-sitter tags plus import and assignment queries, resolved per file with file-level scopes (local definitions over
imported ones over the rest, item 18's ordering D < I < P); tier B where a language has a compiler-backed SCIP
indexer, replacing tier A's answers for that language on trees where it has run.
**Ruled out.** (a): tags give role and name but no binding (item 19). (b): "no longer supported or updated by GitHub"
(item 29); used as the model, not as a dependency. (c): runs the project's build and needs per-project setup (item 15
p8:10-8:11); no indexer for most languages.
**Choice.** (d). Attribute calls `x.m()` bind to every definition named `m` (reachability by name, item 24: sound but
not precise where every call names its target); overrides join through SCIP's `is_implementation` where tier B runs.
Tier B runs in a container with the network off.
**Why.** Search-based navigation is "fast and always available" with false positives and negatives; precise needs
configuration but is "compiler-accurate" (item 23). Over-approximation costs re-reads (speed); tier B buys precision
where a language offers it.
**Rests on.** record: research-tree/build/units/kit-design/P3.notes.md
**Refuted if.** Tier A on a replayed job flags overlap on so many landing pairs that the regime (P1 D13) never splits
where tier B would have.

### D42. Soundness flags and what makes an answer unknown

**Depends on.** D40, D41.
**Alternatives.** (a) Trust every answer. (b) Mark the whole repository unsound if any dynamic feature exists. (c)
Defensive: an answer is `unknown` when its region holds what the model cannot see; otherwise `approximate`.
**Ruled out.** (a): reflection, dynamic loading, native code and eval defeat static call graphs (item 03 slides 33-36).
(b): every real program has such a site; the kit would never split.
**Choice.** (c). `unknown` when a changed region: is in a language with no parser (F0); parsed with ERROR or MISSING
nodes (item 20); is not code (configuration, data, build script, lockfile) or is generated; contains a site from the
language's list of dynamic features (eval, exec, reflection by string, dynamic import or loading, native calls),
found by a tree-sitter query.
**Why.** Defensive analysis treats "unknown" and "all values" as one (item 27 slides 23-26); "be explicit about
unsupported language features" (item 03 slide 38). The cut is per region, so one `eval` stops overlap claims only
where it sits.
**Rests on.** record: research-tree/build/units/kit-design/P3.notes.md
**Refuted if.** A replayed clash that the merged-tree check found came through a region marked `approximate` by a
mechanism absent from the language's site list (then the list is incomplete for that language: count the misses).

### D43. `rw(diff, tree)`: the read and write sets of a change

**Depends on.** D40 to D42.
**Alternatives.** (a) Changed files. (b) Changed definitions only. (c) `W` = definitions changed, added or deleted
plus non-local write targets inside changed definitions; `R` = non-local symbols referenced by changed or added code.
**Ruled out.** (a): two changes to different functions of one file are not in conflict; two changes in different
files can be. (b): two functions that communicate through a shared variable would be missed: `L` changes `f`, which
writes `G`, `P` changes `g`, which reads `G`.
**Choice.** (c). Field accesses by name (`x.count` writes `*.count`); a rename is a deletion plus an addition.
**Why.** Data dependence is a definition reaching a use (item 09 slide 13); the write targets carry it at symbol level.
Field-insensitive merging by name over-approximates as Steensgaard does (item 02 section 1.3): speed, not safety.
**Rests on.** record: research-tree/build/units/kit-design/P3.notes.md
**Refuted if.** A replayed pair whose merged tree fails a test has disjoint `R` and `W` while both are `approximate`.

### D44. The interference check at the commit point

**Depends on.** D43; P2's head-only commit; P1's `Sync` charge.
**Alternatives.** (a) git's textual merge alone. (b) Backward validation of optimistic concurrency control:
`R(L) ∩ W(Δ) = ∅`. (c) Symmetric overlap `I` plus a resolution diff on the merged tree. (d) Integration by dependence
graphs (Horwitz's Integrate) or a merge verifier.
**Ruled out.** (a): diff3 returned variant B unchanged as the merge with no conflict (item 10 p351); git reads no
dependences. (b): one direction misses a published caller of what L rewrites (Hands). (d): theory and tools exist for
restricted languages only (item 10 p345; w1-0347: Java, one method at a time); no general form across languages.
**Choice.** (c), at the head, against Δ = everything published since L's base. `I ≠ ∅` or `unknown`: re-read and the
full check (remedy above). `resdiff ≠ ∅` (a reference that resolves in its own tree and is unresolved, or bound to
another definition, in the merged tree: a deleted, renamed or shadowing definition): reject to the session.
**Why.** Interference as Horwitz defines it is undecidable, so integration computes "a safe approximation (i.e., a
superset)" (item 10 p345, p349) and tests both variants' affected points (p363); the test is linear in the graphs
(p377). Item 10 names optimistic concurrency control as what integration enables for long transactions (p379). The
resolution diff is Neron's equivalence of resolutions applied to a merge (item 18 p226-227), exact where resolution
is. What each guarantees: Integrate, on its toy language, preserves both changed behaviours (p377); validation in a
database guarantees serialisability when read sets are exact (`assumption`); this check guarantees neither: it sends
every pair with a seen dependence to a re-read and the full check, and nothing more.
**Rests on.** record: research-tree/build/units/kit-design/P3.notes.md; assumption; count first: share of landing pairs with I non-empty on replayed jobs, per tier
**Refuted if.** Replays show clashes (merged-tree failures, or owner-found defects) between landings whose `I` was
empty and not unknown, at a rate that the re-read rule would have caught.

### D45. `reach`: measured file dependences as the sound source, static reach as approximate

**Depends on.** D40; P2's base run and observation key.
**Alternatives.** (a) Static reach over the symbol graph (class-level static selection). (b) Per-test file
dependences recorded while the base run executes, by tracing file opens at the process boundary. (c) Method- or
statement-level dependences.
**Ruled out.** (c): "Can be unsafe!" and costlier (item 11 slide 30); a naive method intersection misses an added
override (item 26 section 2). (a) as a gate: "May miss dependencies (reflection!)" (item 11 slide 28); safety
violations from reflection and library exclusion (item 12).
**Choice.** (b) as the source of `sound`; (a) as `approximate`, used for ordering and before the base run ends. A test
with no record is always selected (item 26). Premises of `sound`: the test is deterministic under the observation's
environment; the tracer recorded every file read; no file was added or renamed in a directory the test searched (a new
file shadowing one on a lookup path is never read by the old run; if the tracer cannot record lookups, an addition is
`unknown`).
**Why.** "RTS is safe if ... the subset of selected tests includes all tests whose behavior may be affected"; files,
not classes, because tests read external files (item 26, lines 27-33, 190-193). Tracing files is the same for every
language. Ekstazi's safety is argued, not proven (item 26 line 141): stated as premises here.
**Rests on.** record: research-tree/build/units/kit-design/P3.notes.md; count first: tracer overhead on the base run, per suite
**Refuted if.** The closing full run (D46) fails a test that a measured selection had skipped while its premises held.

### D46. What selection does to the check levels

**Depends on.** D45; P2 decides the obligations; P1 D14.
**Alternatives.** (a) The full suite per landing. (b) A selected check as the publication gate, with no audit. (c) A
selected check per landing, the full suite on the published head when a context is free and always at the close.
**Ruled out.** (a): the cost P1 D14 removes. (b): selection is safe only under premises a run can break (D45).
**Choice.** (c) at C2 and C3, with the selection `reach(W(L) ∪ W(Δ))`; when `I` is non-empty or unknown, the full suite
(D44). At C1 no selection: one command cannot run a subset. At C0 nothing to select. Selection pays only when the
suite is long: the regime uses measured analysis plus selected-run time against the full run (item 25 slide 3).
**Why.** Exactly what it guarantees: under D45's premises, every test not selected would give on the landing's tree
the verdict it gave on the tree where it last ran. Not guaranteed: tests whose inputs are not files (time, network,
order), additions the tracer cannot see. The close keeps C2's promise on the final tree; a miss there names a broken
premise, not a guess. Ekstazi was slower than running all on some short suites (c1-0329).
**Rests on.** record: research-tree/build/units/kit-design/P3.notes.md; count first: selected share of the suite per landing, and its run time against the full run
**Refuted if.** On replayed jobs, selected checks plus the closing run take longer than the full check per landing.

### D47. `nbhd` and `size` for P1

**Depends on.** D40, D43; P4's `files(text)`.
**Alternatives.** (a) The files a test reaches. (b) The predicted or seen write set plus one hop in the symbol graph.
**Ruled out.** (a): reach sets share utilities, so every pair meets and nothing splits.
**Choice.** (b). The write set comes from the item's origin: named files or symbols in a given list; for a failing
test, the repository frames of its failure trace on the base run; for free text, P4's ranked files; once the session
writes, its diff. Edge iff neighbourhoods meet or either is `unknown`. `size` = lines of the definitions in the
neighbourhood, replaced by the job's own measured item work as items finish.
**Why.** Whether two neighbourhoods overlap depends on how they were recorded (D 2.5); a predicted write set is the
recording that matches what conflicts. A wrong edge or size costs speed: the commit check (D44) still runs.
**Rests on.** D 2.5; record: research-tree/build/units/kit-design/P1-ACCOUNT-SPLIT.md; count first: share of item pairs whose neighbourhoods meet, and share of items whose actual write set lies inside the neighbourhood, on replayed list jobs
**Refuted if.** On replayed jobs, items judged separate clash at the commit point more often than items judged joined.

### D48. The start map handed to a helper

**Depends on.** D47; P1's start charge.
**Alternatives.** (a) The item text only (today). (b) Whole files of the neighbourhood. (c) A map built by program:
definitions of the predicted write set in full, one-line signatures with file and line of callers and callees, the ids
and locations of tests that reach them, the import edges of those files.
**Ruled out.** (b): pays reading for code the item does not touch.
**Choice.** (c), built from the published tree the helper starts on, the same for the same tree and item; charged as
part of the start. The helper may read beyond it.
**Why.** The start is the largest fixed term (210 s and 1.26 M tokens before the first write, merged list sections 3
and 6). The map gives the facts a helper first searches for. A wrong map costs its own size plus the search done
today.
**Rests on.** record: research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md; count first: tokens and seconds from spawn to first write, with and without the map, on replayed items
**Refuted if.** Replays show no fall in reading before the first write, or more redo.

### D49. F0 and C0: what the kit does with no facts and no tests

**Depends on.** D42, D44, D46; FRAME section 2.
**Alternatives.** (a) Guess facts from file names. (b) Every query `unknown`, and the uniform rules apply.
**Ruled out.** (a): a guess presented as a fact.
**Choice.** (b). F0: `nbhd` is `unknown`, so the conflict graph is complete and the width of a split by knowledge is 1;
`rw` is `unknown`, so every landing with Δ non-empty re-reads Δ and takes the full check; no selection. C0: `reach` is
empty; landings with empty `I` land without a check; others serialise with a re-read. C0 with F0: no check and no fact
bounds interference, so one session (FRAME).
**Why.** R7: layer 1 keeps safety and the spending bound alone; every extra cost here is a charged `Sync` or check, so
P1's regime sees it and stops splitting when it does not pay. No rule names the level: the levels only change which
remedies exist.
**Rests on.** record: research-tree/build/units/kit-design/FRAME.md; record: research-tree/build/units/kit-design/P1-ACCOUNT-SPLIT.md
**Refuted if.** An F0 or C0 replay publishes a tree that one session would not have, without the report saying so.

## 5. Part 4: the trained model as an adviser (designer P4)

Carried word for word from `research-tree/build/units/kit-design/P4-MODEL.md`; its section "Hands to the others" gives the interfaces.

### M1. Which questions the adviser answers, and which layer 2 answers exactly

**Depends on.** Merged list sections 6 and 7; P3's queries; P1's "To P4" line.
**Alternatives.** For each of five questions (task text to files; error to files; change to co-changing files; an
item's size; test order): (a) a trained model; (b) layer 2's exact answer; (c) a count over the repository's history;
(d) nothing.
**Ruled out.** A trained model for the change question: every learned model in the record ended near counting, and the
one published learned form (Java, per project) has the count as its strongest feature and decays after 60 days (notes,
co-change paper 4.3.3 and abstract). A trained model for errors: no open one exists, the record holds no error labels,
and the one fine-tune found learns one codebase's function names (notes, stack-trace paper III, V.B), an identity no
other repository shares. A size model: none exists and P1 charges real amounts, so a wrong size costs only order. A
model for test order: P3's reach is a fact and the full run decides anyway.
**Choice.** Task text to files: the model, the one question code cannot answer (from plain words to a place). Error:
P3 first (the trace's repository frames; the tests' reach), the same adviser with `kind = error` only where the trace
has no repository frame. Change: history counts (sum over joint commits of one over the commit's other files, decayed by
age) inside the same query, `kind = change`; at the commit point only P3's `rw` decides. Size: P3's lines over the
advised files, replaced by the job's measured items. Test order: P3's reach, then each test's recent failures (a count).
**Why.** A count must be a sum computed outside any network (a mean or attention cannot count), so history stays a
program; a model trained on one repository's identities says nothing about another. Where the item names its place,
the fact beats any guess. The model pays where it alone acts: a helper's start (210 s and 1.26 M tokens before its
first write) and items whose overlap is otherwise unknown.
**Rests on.** N 9.5; N 9.10; N 13.7; D 2.9; record: research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md; record: research-tree/build/units/kit-design/P3-CODE-FACTS.md; record: docs/program/hypotheses/search-model/FACTS-MODELS-SO-FAR.md; record: research-tree/build/units/kit-design/P4.notes.md
**Refuted if.** On replayed jobs, items whose failure trace has a repository frame are better placed by the adviser than
by the frames; or a trained change model beats counts on held-out repositories by more than their run-to-run spread.

### M2. One adviser, shared with the file-finding pipeline, run at three levels

**Depends on.** M1.
**Alternatives.** (a) none (A0); (b) a kit-only model; (c) the record's pipeline (untrained channels, a tuned retriever,
a tuned reader, a merge on repository-relative features); (d) a generative file selector (SWE-Fixer-Retriever-7B); (e)
a search agent (LocAgent's 7B, CodeScout); (f) a network trained from scratch over the code graph or history.
**Ruled out.** (b): the kit's question is the pipeline's issue question with the item's text; a second model doubles
training and tests for no new input. (d): returns a file set, no score, and picks only among word search's top 30
files (its training kept only cases inside them, notes 5.2), so a file sharing no word with the item is out of reach.
(e): a loop of turns per item (234,197 prompt tokens per issue for LocAgent in SweRank's count, notes G.2); a list of a
few files, no scores; CodeScout states no licence. (f): one vector per file cannot depend on the pair asked about,
and every such model in the record plateaued near counting for that reason.
**Choice.** (c), at levels: A1.0 the untrained channels (exact names, words, history, links, similar past changes) fused
by rank, processor only; A1.1 adds the retriever (M3); A1.2 adds the reader (M4) where a card exists. Each level is
calibrated (M6) and enters only after M8 shows it pays.
**Why.** The record's count found the untrained union holding 62 to 88 % of right files in its top 64 and 87 to 99 % in
its top 200 on three repositories: a floor that needs no training and no card. A large coding model finds code without
tools; what tools add is mostly exposure (notes, small-agent study), so the adviser's worth to a Claude helper is fewer
search turns, which a ranked list gives without a loop.
**Rests on.** N 1.1; N 9.4; N 9.8; record: docs/program/learning/COMPARISON-WITH-OUR-WORK-2026-11-25.md; record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; record: research-tree/build/units/kit-design/P4.notes.md
**Refuted if.** On held-out repositories A1.0 alone moves start tokens and clashes as much as A1.2 (the trained parts
then do not earn their card hours), or A0 matches A1.0 (the adviser does not pay at all).

### M3. The retriever: an open pre-trained code embedder, transferred by a published recipe

**Depends on.** M2.
**Alternatives.** CodeRankEmbed (137 M, MIT); SweRankEmbed-Small (137 M, non-commercial; CodeRankEmbed tuned on
issues); Qwen3-Embedding-0.6B (596 M, Apache-2.0, 1,024 dimensions); gte-modernbert-base (149 M, Apache-2.0); C2LLM-0.5B
(497 M, Apache-2.0); bge-code-v1 (1.54 B, Apache-2.0); 7 B embedders (nomic-embed-code, SweRankEmbed-Large).
**Ruled out.** SweRankEmbed-Small as the kit's model: the kit is given to other people, some commercial. 7 B and 1.5 B:
every span of a repository is encoded once and again when it changes, 11 to 50 times the 137 M cost, on users' cards
or processors. C2LLM-0.5B: trained at 1,024 tokens on snippet tasks with no issue data and needs remote code (notes
4.1). gte-modernbert-base: no code pairs stated and the same width as CodeRankEmbed, so nothing it can represent that
the code-trained model cannot.
**Choice.** CodeRankEmbed, used as is at A1.1's first test, then fine-tuned (M5). Qwen3-Embedding-0.6B is the one
runner-up, entered only if the tuned 137 M model's write-set recall at the cut stays below SweRankEmbed-Small's on
held-out repositories. SweRankEmbed-Small is a measuring arm, never shipped.
**Why.** CodeRankEmbed learned docstring-to-function matching (notes, CoRNStack 2.1), not a failure description to the
code a fix changes; benchmarks of that kind miss "requirement-driven repository search" (notes, CORE-Bench). Hence the
record's swing of +23 and -14 points against word search for retrievers used as they come. SweRank shows the gap closed
by tuning this very model on issue-fix pairs (notes 3, A.1); width, not depth, was the limit it found (notes D), which
is why the runner-up is the wider model. The arm tells whether our tuning reached what the published tuning reached.
**Rests on.** N 1.1; N 8.4; D 1.2; record: docs/program/hypotheses/one-model/facts/retriever-cards.md; record: research-tree/build/units/kit-design/P4.notes.md; record: docs/program/hypotheses/search-model/FACTS-MODELS-SO-FAR.md; assumption (CC BY-NC 4.0 allows a measurement in this research repository)
**Refuted if.** After tuning, the 137 M model's write-set recall at the cut on held-out repositories is below the
measuring arm's by more than the spread between repositories; then the runner-up is tuned by the same recipe.

### M4. The reader and the merge

**Depends on.** M2, M3.
**Alternatives.** Reader: none; gte-reranker-modernbert-base (150 M, Apache-2.0, pointwise); Qwen3-Reranker-0.6B (596
M, Apache-2.0, pointwise yes/no); CodeRankLLM (7.6 B, MIT, listwise); SweRankLLM (non-commercial). Merge: rank fusion;
a learned ranker on repository-relative features.
**Ruled out.** CodeRankLLM and SweRankLLM at use: 7 B and more fit the 12 GB card only quantised and take about 12.5 s
an item on an 80 GB card (notes G.1); listwise reading in one causal context sees candidates in an order (notes A.2).
SweRankLLM also by licence. Raw-count features in a learned merge: trees cannot go past the range they saw.
**Choice.** gte-reranker-modernbert-base at A1.2, fine-tuned (M5); Qwen3-Reranker-0.6B runner-up, as the record ruled.
Merge: rank fusion at A1.0; a learned ranker on per-channel rank, share of the repository's best and z-score from A1.1.
**Why.** A score built from two vectors computed apart cannot prefer between two candidates that look alike from
outside; reading the item text beside the span lets the text decide which part of the span matters. The record measured
107,943 against 34,628 tokens a second on the 12 GB card (3.1 times); in the kit every item of a job is read before its
split, so speed weighs more than in the pipeline's per-turn use.
**Rests on.** N 9.8; N 12.6; D 8.1; record: docs/program/hypotheses/one-model/facts/reader-cards.md; record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; record: research-tree/build/units/kit-design/P4.notes.md
**Refuted if.** On held-out repositories A1.2's calibrated write sets give no fewer clashes or start tokens than A1.1's.

### M5. Tuning: what, on what data, how much, on which card

**Depends on.** M3, M4.
**Alternatives.** (a) none, models as they come; (b) per repository, on the user's own history; (c) once, across many
public repositories, whole repositories held out; data: SweRank's own set (no licence found), the published
SWE-Fixer-Train-110K (Python), a drawn multi-language set; with or without SweRank's consistency filter.
**Ruled out.** (b): a per-repository fit learns that repository's names (the stack-trace fine-tune's form), costs card
hours per user, and goes stale (60 days in the co-change paper). The consistency filter keeps only issues the base model
already finds (K = 20, notes 3.3), the cases least needing a model.
**Choice.** (c). Label: files and definitions the fix's diff wrote at its base commit, incidental files removed by rule;
query: the issue as first posted. Retriever: InfoNCE, 15 hard negatives from the same repository and snapshot (top of
words and of the base encoder) plus random ones from it, a second mining round with the tuned model, the file path
prefixed to each span, a negative masked when it scores above the positive plus 0.1 or changed with a right file soon
after. Reader: binary cross-entropy per span over its own shortlists. Data: SWE-Fixer-Train-110K first, then the drawn
multi-language set. Amount and card: the record's plan, about 150,000 examples twice for the retriever and 200,000
questions of 16 spans for the reader: about 13 h and 22 h on this PC's card at the measured 28,000 tokens a second, or
about 6 hours on three rented cards. Calibration per level and kind, on calibration repositories.
**Why.** Transfer needs the trained object to be coefficients that mean the same in any repository, learned across a
family; three repositories are no sample of it. Negatives must not be real answers (Qwen3's mask, notes 3.1). Same-
repository negatives and the path prefix are what moved CoRet's retrieval (notes 3.1, I); second-round negatives
SweRank's (notes E).
**Rests on.** N 8.1; N 8.4; N 13.6; D 2.7; D 6.1; D 9.1; record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; record: research-tree/build/units/kit-design/P4.notes.md; count first: bytes, licence and repositories of SWE-Fixer-Train-110K from its metadata; assumption (gradient caching fits the SweRank batch in 12 GB)
**Refuted if.** The tuned models gain on held-out Python repositories and not on held-out repositories in other
languages (then the drawn set must widen first), or tuned and untuned score alike on held-out data.

### M6. How advice enters the kit

**Depends on.** M2; P1 D8, D9, D13; P3 D47, D48; P2's commit point.
**Alternatives.** (a) top k files; (b) a calibrated probability per file, cut by a rule computed from two costs; (c)
advice may only join items, never separate them; (d) advice may separate, inside an advice-free width ceiling.
**Ruled out.** (a): a fixed k ignores what a wrong file costs; a raw score read as a probability gives false safety.
(c): free-text items would never split at F1 and above, which removes the place advice pays.
**Choice.** (b) and (d). A file joins an item's predicted write set when p ≥ k_f / (k_f + k_m): k_f the cost of a false
edge (the width lost, bounded by the shorter item's time), k_m of a missed edge (P3's re-read plus one full check), both
the job's measured values or P1's cautious priors. The brief holds the files with p ≥ t / (t + C) (t a file's map
tokens, C a helper's search tokens per needed file). May read advice: batching and order of unclaimed items, the brief,
test order inside a run, which failures form one item, W_est up to the ceiling. May not: `rw` and `interferes` at the
commit point (the actual diff only), obligations, publication, closing, alpha, r_start, c_call, the cap, a stop.
**Why.** Sending a file costs t whatever happens and missing it costs C, so the cut is a computed parameter, as in the
record's pipeline. A false separation is met at the head by P3's interference check and costs one charged re-read; a
false join costs width the holder's bound already covers. The ceiling keeps the spend bound's allowance free of the model.
**Rests on.** D 2.7; record: research-tree/build/units/kit-design/P1-ACCOUNT-SPLIT.md; record: research-tree/build/units/kit-design/P3-CODE-FACTS.md; record: docs/program/learning/MECHANISMS-REASONING.md; record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; count first: C for helpers, from helper transcripts held
**Refuted if.** P2's checker finds a state where `AdviceReady` changes a publication, an obligation or a balance; or
calibrated p on held-out repositories misses its share by more than twice.

### M7. How a wrong answer is found, and what it costs

**Depends on.** M6; P3's `rw`; P2's landing.
**Alternatives.** (a) trust advice for the job; (b) judge it at each landing against the item's own diff, log it, and let
the job's outcomes set the cut; (c) a human review of advice.
**Ruled out.** (a): a repository unlike the training family goes unnoticed. (c): a person in a loop the kit must run
without.
**Choice.** (b). At an item's first commit P3's diff replaces the advised write set (D47) and the program logs advised
against written: misses, extras, clashes the advice failed to predict, brief files read and not written. The job's own
outcomes join the calibration set with more weight and the cut is recomputed. Costs, each bounded: a false separation,
one re-read and one full check at the head; a false join, lost width, never past one session's path; a wrong brief, its
tokens plus the search a helper does today; late advice, nothing.
**Why.** A wrong guess is found at the first commit of the item that relied on it, the step that made it (R6), by a
fact. An aggregate hides the repositories it harms, so the log is kept per repository.
**Rests on.** D 7.3; D 7.4; record: research-tree/build/units/kit-design/P3-CODE-FACTS.md; record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md
**Refuted if.** On held-out repositories the per-job update leaves the miss share above twice its target after the
first twenty items of a repository.

### M8. How it is shown before it enters

**Depends on.** M1 to M7; the integrator's three-arm plan (R11).
**Alternatives.** (a) the model's own scores (recall at k); (b) what each level changes in the seven measures, kit with
and without advice on the same jobs, held-out repositories, in order of cost.
**Ruled out.** (a) as the verdict: a better rank is worth nothing unless start tokens, clashes or redo fall; public
repositories are in the base models' pretraining (notes, CoRNStack 4.3.2), so scores there are upper bounds.
**Choice.** (b), in this order, as a plan. 1. No run, processor, data held: the share of helpers' pre-first-write tokens
spent before touching files they wrote (the most a brief saves); A1.0's write-set recall at the cut on the item's own
diff; recorded clashes A1.0 would have joined. 2. Card, inference only, about 0.8 GB of weights to fetch with his word:
the same counts at A1.1 as is, with the measuring arm. 3. Kit runs on held-out repositories, A0 against the best level
passing step 2, same jobs: start tokens and seconds, clashes and re-read tokens, redo, wall time, published items
passing, invented paths (zero by construction), per repository. A level enters if start tokens fall, clashes do not
rise, and no repository is worse than its A0 by more than A0's spread between repeats. 4. Tuning (M5) only if step 3
shows advice pays and step 2 shows the retriever short of the arm.
**Why.** A test runs only if its result can change what is done next: step 1 can stop everything for no tokens, step 2
decides whether tuning is needed before any card hour.
**Rests on.** D 6.1; D 6.2; D 7.1; D 7.2; D 7.3; record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; record: research-tree/build/units/kit-design/P4.notes.md; count first: helper pre-first-write tokens on files later written, from held transcripts
**Refuted if.** Step 3 shows A1 lowering start tokens while raising redo by more than it saves.

### M9. Cost at use: processor, this PC's card, a rented card

**Depends on.** M2 to M4.
**Alternatives.** (a) one level for every machine; (b) the level set by the machine and a deadline computed per job.
**Ruled out.** (a): the reader on a processor would read about 215,000 tokens an item at an unmeasured, far lower rate;
a user with no card would wait, or get nothing.
**Choice.** (b). Processor: A1.0 at once (milliseconds a query); A1.1 once the span index exists (built in the
background; meanwhile A1.0). 12 GB card: A1.2; index at the measured 84 spans a second (about 2 minutes per 10,000 spans),
reader about 2 s an item, both models 2.2 GB peak; vectors 1.5 KB a span. Rented card: training only. No tokens at use;
the brief's tokens are charged to the helper's start. Deadline: advice not in when the split would start without it is
not used for that job's opening batches.
**Why.** The deadline adds nothing to the time before the split, so advice can only shorten a job's path.
**Rests on.** record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; count first: processor rates of the 137 M encoder and the 150 M reader on this PC; assumption (a 20-item job's advice fits inside its plan admission on the card)
**Refuted if.** Measured advice time on the card exceeds the plan admission's time on typical jobs, so the deadline drops it.

P4's candidates (from its section "Candidates"):

Sizes from the hub metadata (parameters); licences from the metadata and the cards. "Kept" means kept in the running.

| model | source | parameters, fp16 size | licence | trained on | questions | tuning it needs | kept or ruled out |
|---|---|---|---|---|---|---|---|
| CodeRankEmbed | huggingface.co/nomic-ai/CodeRankEmbed | 137 M, 0.27 GB | MIT | 21 M docstring-function pairs, Stack v2, six languages; from Arctic-Embed-M-Long | item, error (meaning) | SweRank's recipe, M5 | kept: the retriever |
| SweRankEmbed-Small | huggingface.co/Salesforce/SweRankEmbed-Small | 137 M, 0.27 GB | CC BY-NC 4.0 | CodeRankEmbed + issue-to-function pairs, 3,387 Python repositories | item | none | measuring arm only; not shipped (licence) |
| gte-reranker-modernbert-base | huggingface.co/Alibaba-NLP/gte-reranker-modernbert-base | 150 M, 0.30 GB | Apache-2.0 | ModernBERT-base, GTE scheme (data not on card) | item, error (reader) | BCE on own shortlists | kept: the reader |
| Qwen3-Reranker-0.6B | huggingface.co/Qwen/Qwen3-Reranker-0.6B | 596 M, 1.19 GB | Apache-2.0 | Qwen3-0.6B-Base, yes/no on labelled pairs | reader | as above | kept: runner-up (3.1 times slower, measured) |
| Qwen3-Embedding-0.6B | huggingface.co/Qwen/Qwen3-Embedding-0.6B | 596 M, 1.19 GB | Apache-2.0 | 150 M synthetic then 12 M filtered pairs | retriever | SweRank's recipe | kept: runner-up (width), M3's condition |
| gte-modernbert-base | huggingface.co/Alibaba-NLP/gte-modernbert-base | 149 M, 0.30 GB | Apache-2.0 | general text (card) | retriever | | ruled out: no code pairs, no more width |
| C2LLM-0.5B / 7B | huggingface.co/codefuse-ai/C2LLM-0.5B | 497 M / 7.67 B | Apache-2.0 | 3 M snippet pairs, 1,024 tokens, LoRA | retriever | | ruled out: no issue data, short inputs, remote code, cost |
| bge-code-v1 | huggingface.co/BAAI/bge-code-v1 | 1.54 B, 3.1 GB | Apache-2.0 | code retrieval, 20 languages | retriever | | ruled out: 11 times the encoding cost |
| nomic-embed-code; SweRankEmbed-Large | huggingface.co/nomic-ai/nomic-embed-code; .../Salesforce/SweRankEmbed-Large | 7.07 B, 14.1 GB | Apache-2.0; CC BY-NC 4.0 | CoRNStack; issue pairs | retriever | | ruled out: 50 times the encoding cost; the second also licence |
| CodeRankLLM; SweRankLLM-Small/-Large | huggingface.co/nomic-ai/CodeRankLLM; .../Salesforce/SweRankLLM-Small | 7.6 B; 7.6 B / 32.8 B | MIT; CC BY-NC 4.0 | listwise, teacher orderings; issue pairs | reader | | ruled out at use: size, order effect; the second also licence |
| Qwen3-Reranker-4B / 8B | huggingface.co/Qwen/Qwen3-Reranker-4B | 4.0 B / 8.2 B | Apache-2.0 | as the 0.6B | reader | | ruled out: 8 GB and more on a 12 GB card |
| jina-code-embeddings 0.5b/1.5b; SFR-Embedding-Code 400M/2B | huggingface.co/jinaai/...; .../Salesforce/SFR-Embedding-Code-400M_R | 0.49 to 2.6 B | CC BY-NC 4.0 | code retrieval | retriever | | ruled out: licence |
| UniXcoder | huggingface.co/microsoft/unixcoder-base | about 125 M (assumption: not in the metadata) | Apache-2.0 | CodeSearchNet era | retriever | | ruled out: no repository-level training; superseded |
| SWE-Fixer-Retriever-7B | huggingface.co/internlm/SWE-Fixer-Retriever-7B | 7.6 B, 15 GB | MIT | 80 K Python issue-fix cases inside word search's top 30 | item | | ruled out: no scores, ceiling of word search's top 30, 7 B per item |
| LocAgent Qwen2.5-Coder-7B-CL / 32B-CL | huggingface.co/czlll/Qwen2.5-Coder-7B-CL | 7.6 B / 32.8 B | MIT tag / none | agent traces | item | | ruled out: turn loop, no scores; 32B no licence |
| CodeScout 1.7B / 4B / 14B | huggingface.co/adityasoni17/CodeScout-4B | 1.7 / 4.0 / 14.8 B | not stated | RL terminal agent | item | | ruled out: no licence, turn loop |
| CodeFuse-CGM-72B | huggingface.co/codefuse-ai/CodeFuse-CGM-72B | 72.7 B | Apache-2.0 | graph-integrated LLM | item | | ruled out: size |
| CoRet; SweRank+ (Multi, Agent) | arXiv 2505.24715; 2512.20482 | | weights not found | | item | | ruled out as models; CoRet's negatives and path prefix borrowed (M5) |
| stack-trace fine-tune (SAP); AutoCrashFL | arXiv 2501.18005; 2510.22530 | | no weights | one codebase's mutation-made crashes; agent | error | | ruled out: per codebase or loop; mutation-made labels kept as a data path if error counts fall short |
| co-change learning to rank (CoRanker) | arXiv 2411.19099 | random forest | no model | 150 Java projects, per project | change | | ruled out as a model; counts answer (M1) |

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
