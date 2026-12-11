# Brief: the predictions to be sealed, the packet's index for her, and the plan revised

Kind build, Sonnet. token limit 1.8 M (expected about 1.0 M, basis r57-0173). Stop at 40 tool calls.

The owner's words (the top of `research-tree/build/units/formula-paper/briefs/C2-PACKET.md`, and `OWNER-WORDS.md`)
outrank this brief. His standing word on a hand-over to his teammate: she is left nothing to ask; open points are hers.

P = `research-tree/build/units/formula-paper/c2-packet/`. Read: P/work/SELECTION.md, P/JOBS.md, P/PROTOCOL.md,
P/LOGGING.md; `research-tree/build/FORMULA-PAPER-PLAN.md` (all); the section "After the report" of
`research-tree/build/FORMULA-REPAIR-STATE.md`; the D179 section of
`docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md`.

## 1. P/PREDICTIONS.md, the file to be sealed (committed before any run; she need not read it)

Each prediction: the number, its band, what refutes it, its source. Settled:
- The measures, fixed now. T = from the request to the session's last answer at the finish, less the waits (run sheet,
  transcript). a = 150 s (the formula's start, assumed; the measured time to the first edit reported beside it). n_s =
  the job's places outside test files (JOB.md; a union's is counted by the count's programs before b is computed).
  b = (T - a)/n_s. Thirds: the run's own places, counted by the count's programs on its last snapshot against "tests
  given"; a place's time is the first snapshot from which its text stays as at the end; with the times sorted t_1 to
  t_m and k = floor(m/3), b_first = (t_k - t_1)/(k - 1) and b_last = (t_m - t_(m-k+1))/(k - 1).
- P1. b inside 1.5 to 10 s a place on every finished run (D179's range). By kind: like places 1.5 s, band 0.83 to 2.7
  (a factor 1.8 either side: D179's own measure of spread); linked places 4.2 s, band 2.3 to 7.6; places that need
  thought 4.4 to 10 s. Refuted for a kind if a finished run of it falls outside its band.
- P2. Two runs of one job: b within a factor 1.8 (D179). Refuted by any of the four pairs beyond it; it also stops C2.
- P3. b_last within a factor 1.5 of b_first (the plan's new prediction: b level along a long run). Refuted if outside on
  half or more of the finished runs; runs 1 and 2 give the first reading. If refuted, the formula's session term becomes
  a curve in n.
- P4. Jobs of one kind: b within a factor 1.8 of one another (D179's clause).
- P5. The gate after C: the repaired formula's speed-up per job at 4.2, 7 and 10 s and both widths (SELECTION's table,
  copied in); its median at the measured b expected under 1.5 if b is 4.2 s or less and about 1.5 at 7 s (the plan,
  section 5 (iv)); a median above 1.5 at 4.2 s would show the count's design settings too hard. Sealed so that the
  formula cannot be refitted after b is seen.
- Expected, not a test: tokens 18 to 48 M an hour of session (her plain runs of 10 December), and each run's minutes.
- Limits: what the eight cannot show (kinds or codebases with fewer than two jobs; tests given, so b is per place
  written apart from tests; the model may have seen these public codebases in training; one machine; the kind rule is
  an assumption).
Last line DONE.

## 2. P/README.md, the index for her (short)

What C2 is, in three sentences; the files in the order she uses them; the steps (set-up once; per job reference.sh; per
run prepare, snapshot tool, session, judge, collect, push); where she pushes; what she settles herself; one line "The
predictions file is sealed by a commit on the owner's line; its SHA-256 is <hash>" with the hash of the final
PREDICTIONS.md (`sha256sum`). Nothing in it asks her anything. Last line DONE.

## 3. FORMULA-PAPER-PLAN.md, revised in place (a plan, not evidence)

- C1 out wherever it stands (the answer, section 3 and its table, section 7), with one sentence in section 3 where it
  stood: her per-request logs of the eight kit runs are lost for good (her word, relayed by the owner on 11 December),
  so what C1 was to give (the look's 33 s, the wave's 29 s, per-request times) comes from new runs: the session's side
  from C2, the kit's side from C4 and C6; nothing done so far used those logs.
- C2 in section 3: its jobs, kinds, codebases and order (JOBS.md); tests given, and why (the job's tests judge it, so
  they must be in the tree for "finished" to be decidable; so b is per place written apart from tests); "packet
  prepared, 11 December: c2-packet/".
- Section 4: the C2 parts marked prepared; the logging for her build and the repair list marked as for C4 to C6 and the
  build, not prepared yet. Section 5's "Before C2" points to PREDICTIONS.md. Nothing else changed.

Return under 1.5 K tokens.
