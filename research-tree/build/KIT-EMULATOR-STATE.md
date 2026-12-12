Session e39cdd82
Cap 30 M tokens

# Kit emulator: state

Brief: `research-tree/build/briefs/KIT-EMULATOR-2026-12-11.md`. Facts: `research-tree/build/KIT-CURRENT-FACTS.md`.
Started 11 December 2026, 12:33 UTC. Model Opus, kind orchestrate. Token limit 30 M (expected about 22 M).

## Steps
1. State file: done 12:33 UTC.
2. Learn the method: done 12:40 UTC. Read by this session in full: Jain ch. 24 and 25 slides (WUSTL CSE 567, 132,843 and 232,650 bytes), Sargent WSC 2011 V&V tutorial (319,914 bytes, body), Law WSC 2009 valid-model tutorial (343,471 bytes). Scope: event simulation, trace-driven inputs, V&V, output analysis, as wide as the task (rule 9: teaching material, no yes needed). Notes `docs/program/learning/MECHANISMS-SIMULATION.md`.
3. Spec: done 12:50 UTC, `research-tree/build/units/kit-emulator/SPEC.md` (bar in section 10). The rounds-from-cause design did not exist at writing: measured failure left in.
4. Build: two helpers started 12:55 UTC (Sonnet: the input extractor, limit 2.5 M; Opus: the engine, policies, tests and validation, limit 8 M). Usage meter before the wave: weekly all models 57 %, Fable 69 %.
5. Validate: version 1 run 13:00 UTC (`kit-sandbox/runs2/emulator/validation.md`): own counts within 1.3 on all four runs (0.84 to 0.89); phases miss on f1 writing (0.65: redone writes, slow retries not in the inputs) and f3-1 rounds (tail); left out 2.46 against 1.8: MISS; waves 3 against 4 to 11: MISS; in flight pass; failed whole checks f1 pass, f2 miss (left places undercounted by the extractor). Spec 4.6 corrected 12:58 UTC before any comparison (rounds fail on a left place: KIT-ROUNDS-REDO-STATE.md). Version 2 (three mechanism repairs: left-place count, redone writes and try-dependent writes, size-scaled front and whole check) ordered 13:02 UTC; its left-out score is not a clean held-out test.
6. Emulate: done 13:40 UTC (`kit-sandbox/runs2/emulator/results.md`). PREDICTION.md written before any timed result of the test by hand was read; SHA-256 bfc59333c41d06159751719eda57428c204b6f5943f4223dd7cd15d4211d12bc (checked by this session).
7. Deliverable and page: done 13:50 UTC. `research-tree/build/units/kit-emulator/EMULATION.md` (ends DONE; the left-out bar missed, 2.36 against 1.8, said with why). Page published privately https://claude.ai/artifact/BZ7CKnWysjUb8k32dBtXsv, looked at once as rendered. Prediction set beside the test by hand (Hono): units 13.5 min real vs 16.5 predicted (held); plain 4.5 vs 17.6 (refuted).

Follow-ups not done (not asked): a cleaner left-out test needs more logged jobs; the plain session's pace by kind of job is the largest input; the rounds-from-cause design, when written, can be run as a configuration.

## Tokens (counted from transcripts after each step)
- 13:50 UTC: own 12.57 M messages 61 largest window 310 K helpers 2 9.09 M all 21.66 M 2026-12-11T12:33 to 2026-12-11T13:09
- 12:33 UTC: start.
- 13:00 UTC: 14.49 M (own 9.10, helpers 5.39: extractor 0.42, emulator 4.97).
- 12:41 UTC: 5.73 M (own; largest window 233 K: every turn of this session costs about 0.2 M, so the build goes to helpers and this session keeps few turns).
