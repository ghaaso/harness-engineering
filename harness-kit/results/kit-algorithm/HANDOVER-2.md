# Hand-over 2: the kit's decision layer by algorithm design and analysis (1 December 2026)

From the designer session (kit-algorithm-design, Opus, kind analyse), which downloaded the ten approved items and read
seven and a half of them in full, then reached its window checkpoint (260 K; hard line 306 K). For one fresh designer
session (Opus, kind analyse). Everything in HANDOVER.md still holds (the owner's words, the order, the rules); read its
sections 1 and 3 first. Nothing committed. This session spent about 6 M of the 10 M cap (estimate: about 40 calls at an
average window of about 150 K); about 4 M remains for the successor and its small record-keeping successor.

## 1. Done

- Downloaded all ten items to `C:\Users\User\Documents\projects\research-runs\kit-algorithm-2026-12-01\sources\`
  (`%PDF-` checked; item 8 came by a plain GET with curl's own user agent: nothing got round). Text in `..\text\`:
  `*.sq.txt` (layout, squeezed, page markers), `07-hb.txt` and `08.txt` (reading order, for two-column pages);
  Graham from `05-graham-ocr.txt`.
- Read in full, notes with exact quotes and pages in `docs/program/hypotheses/KIT-ALGORITHM-2026-12-01.notes.md`:
  01 (4.1, 4.2), 02 (11.1), 03 (all), 04 Sgall (all), 05 Graham (all), 06 Pinedo slides (notation, flow shops p134-167),
  07 heartbeat (sections 1 to 4), 08 Bernstein, Hadzilacos and Goodman chapter 1, sections 1.1 and 1.2 (pages 1 to 11).

## 2. Left to read, in full, by the successor itself (rule 9)

- 08: sections 1.3 and 1.4 (`text\08.txt` from line 123; pages 11 to 20): serialisability and the system model.
- 09: Zuul gating (`text\09-zuul.txt`, about 4,300 words): the dependent pipeline, testing ahead, what happens behind a
  failed change.
- 10: Luby, Sinclair and Zuckerman (`text\10-luby.sq.txt`, 8 pages, two columns: re-extract with `pdftotext` without
  `-layout` as was done for 07 and 08): the universal restart sequence, its O(ℓ log ℓ) bound and the lower bound.
- Before writing a proof, open at the page each passage it rests on (Graham p1567-1571; Sgall p7-8 and p20; heartbeat
  p3 and p6-7; Pinedo p165-168): the notes quote them, but the designer checks the argument itself.

## 3. The design the reading points to so far (this session's reasoning; not yet checked against 08 rest, 09, 10)

**Formal model.** A job is a set of units with precedence (a DAG released over time: new units appear when facts
arrive, such as the failing set after a landing), run on a two-stage flexible flow shop FF2(Pm, 1) (Pinedo p10): m
identical workers (sessions in own copies) at stage 1 with **unknown** durations (Sgall's non-clairvoyant paradigm, p3),
one serial landing check at stage 2 (time S per landing, measured). A unit that fails the check returns to stage 1 as a
new release. Two costs: time (makespan) and work (tokens). The split decision is granularity control (heartbeat, 07).

**Invariants.**
- I1 obligations (answers Codex 1): K(M) = every test that passed on an audited main line; every published main line
  passes all of K; a unit's targets join K when its landing is audited. Judged against K, not a batch-start failing set.
- I2 recoverable landings (answers Fable F10, Codex 1's integration ref): BHG 1.2, "T cannot commit until all
  transactions that wrote values read by T are ... themselves committed" (recoverable) and "every transaction reads only
  those values that were written by committed transactions" (cascadeless, p9). Kit form: a unit's work base is only an
  audited, published main line (cascadeless); speculation lives only inside the check queue (Zuul, to be read), where a
  reset costs check time, never model work; publish the exact tested tree only after its audit.
- I3 completeness (answers Codex 3, Fable F2 in part): every requested outcome is either attached to an acceptance
  condition or listed as unverified in the job's report; the job is closed only when every unit is closed and every
  outcome is in one of the two states. A fact cannot prove a plan complete; the invariant makes the gap visible.
- I4 the unit list follows the facts (Fable F2): after each audited landing, rerun remaining targets on the new main;
  close units whose target passes; a landing is accepted only if its target fails on main without it.

**Class and algorithm (event-driven; events: unit finished, check finished, save point, budget crossing).**
- Split = heartbeat promotion: the job starts as one session holding the latent units (list items or plan parts); its
  credit is the work it has done since its last promotion; when credit ≥ N = kτ and a latent unit exists, the oldest
  latent unit goes to a new worker, credit to 0. τ = the measured fixed cost of one helper (time: start 4.2 s plus its
  reading plus one landing S; tokens: about 59,000, hc1-0104). Bounds (07 Theorems 2, 3): work ≤ (1 + 1/k)·w, span ≤
  (1 + k)·s. A job that never earns N with a latent unit present is never split: cost exactly one session (step 1's six
  in ten requests). Needs: oldest promoted first; τ measured to include the helper's re-reading.
- Placement = list scheduling (Graham; Sgall p7): no worker idle while a unit is available; list order = oldest first;
  **no holds by forecast** (drop the first design's D4 soft layer and reservations: they break the chain step, Fable
  F5, F15). Sgall Theorem 5 (p20): no deterministic algorithm with unknown durations beats 2 - 1/m, so list scheduling is
  the best possible in that model: this is "near the best possible" made exact.
- Check = never idle while a landing waits (Pinedo p168; source 01 Observation 1); FIFO; testing ahead per Zuul.
- Derived here, to verify: by Graham's chain argument with the check as one more resource, the last landing ends at
  C ≤ W/m + (1 - 1/m)D + (sum of S over the check's last busy period) ≤ 3·max(W/m, D, kS) (each term a lower bound on
  any schedule). Width: past Z/S + 1 workers (a worker freed when its unit ends) the kS term dominates (Fable F6's form).
  Pinedo p166: longest first starves the single second stage, so no LPT at stage 1.
- Stop/restart: Luby's sequence for a unit whose run length is random (to be read; F7); progress facts at save points.
- Constants: k (work overhead 1/k; span factor 1 + k) set from the owner's tolerance for added cost on jobs that do
  split and from the measured slackness w/s of his large jobs (step 1's jobs.jsonl); τ, S, s measured
  (`constants.json`); no sweep.

## 4. Then

Write `docs/program/hypotheses/KIT-ALGORITHM-2026-12-01.md`: the model, the invariants, the class, the one algorithm
as event handlers with a total order of events, the proofs (quoted parts cited by page, derived parts marked), the
day-one constants with their measured basis, and a table of every finding of `REVIEW-FABLE.md` (F1 to F19, W1 to W8) and
`REVIEW-CODEX.md` (1 to 4) saying answered, partly answered or cannot be answered, and why. Carry the line
`Not reached by a graph of thoughts: ...` near its top. Append progress to `research-tree/build/KIT-RESEARCH-STATE.md`.
Report to local_61714ab8 in five lines at most. Records through `node tools/journal.mjs` can go to a small successor.
