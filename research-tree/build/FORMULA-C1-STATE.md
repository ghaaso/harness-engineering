Session 14a0d777
Cap 10 M tokens

# Formula paper, stage C1: the speed-up formula's inputs measured from the teammate's raw logs of kit v3

Started 11 December 2026. Kind analyse, Opus, no helper, no session, no model run. Brief: measure the inputs from the
four raw runs (f1-r1, f2-r1, f3-r1, f3-r2), sort them into (a) carries over to any design and (b) this build only,
then refit the formula. The owner's caution (verbatim): "Also, by the way, before you do anything, the thing is that
her run logs are based on what v2 v3 not the final redesign with the genome postioning etc".

Deliverable: `research-tree/build/units/formula-paper/C1-LOGS.md` (ends DONE).
Programs: `kit-sandbox/scripts/v2/formula/logs/`; outputs `kit-sandbox/runs2/formula/logs/`.

## Log format, as found (read only)

- `kit/facts.jsonl`: one record a request (role scan, head, second start, write, look) with `request.ms` = spawn to
  end of the CLI process, `request.begun_ms` = spawn to first output token (checked on one write against its stream:
  end - ms + begun = the first text delta, to the millisecond). A write record carries the program's check of the
  place in its field `look` (steps parse, format, imports, build, tests; `ms`; no start time). The record's own `t` is
  when it was written (end of the wave), not when the request ran.
- `kit/streams/<name>.stream`: epoch-ms timestamped lines of the request's CLI stream; first line = CLI init, last =
  result. So spawn = last - ms; in-flight counts over time are exact from these.

## Progress

- [x] layout read; formula, FIT.md, rivals-v2 read
- [x] plain session: logs/session.mjs -> runs2/formula/logs/session.md
- [x] kit: logs/kit.mjs, logs/timeline.mjs -> kit.md, timeline.md
- [x] tables (a) and (b) in C1-LOGS.md; note C1-TABLE-A.md left in the shared notes folder
- [x] refit: logs/refit.mjs -> refit.md. Old reproduced exactly (in sample 1.75; left out median 1.48, largest 2.81,
  rms 1.80). Writing measured: left-out rms 1.78, median 1.65; all measured: 1.92, 1.85. Look fitted 30.1 (means)
  against 7.6 measured; lambda 30.3 against 84.0; u 12.9 against 11.4; phi 0.33 % against 0.5 %; Fomi C 43.4 against 139.
- [x] C1-LOGS.md finished (refit, design figures with kind (a) only, limits, DONE). Nothing committed.
