# What to log, field by field, and where to push it

Every record is one JSON line, times in UTC milliseconds (`Date.now()` or the stream's own clock), tokens as the
provider reports them. Files are appended to while a stage runs and pushed when it ends. Nothing is edited after it is
written, except a secret typed by mistake (removed, and noted in `NOTES.md`).

## Where

Your own branch `work/kit-packet-2-runs`, made from `main`; one folder `packet-2-runs/`, with `NOTES.md` (machine:
model, chip, memory, system; `claude --version`; model ids; your build's commit; anything odd) and the files below.
Before each commit run `git check-ignore -v` on every file to be added; it must print nothing (add an exception line
for `packet-2-runs/` if an ignore rule hides one). Commit message: `Packet 2 stage <A|B|C|D>: <what is done>`.

## Every model request (all stages): `requests.jsonl`

    stage, measurement, place (or job), arm (main | effort-low | short-shared | topup | stronger), role
    (write | remake | widen | look-open | look-witness | look-plant-open | look-plant-witness | scan | scan-packed |
    plan-standard | plan-fast | plan-standard-2), model, effort, speed (standard | fast), try (1, 2, ...),
    in_flight_at_start, t_spawn, t_sent, t_first_token, t_end, input_tokens, cache_read_tokens,
    cache_write_tokens, output_tokens, thinking_tokens (or null if the stream does not separate them),
    shared_part_tokens (the shared part's size as sent), outcome (answer | need | refusal | timeout | error),
    refusal_code and stated_wait (if any), answer_sha256

`t_spawn` is the start of the process or call; `t_sent` when the request leaves; the four parts of F5 are
t_sent - t_spawn, t_first_token - t_sent, the output (t_end - t_first_token), and the tokens.

## Every check (stages A, C, D): `checks.jsonl`

    stage, measurement, place, try, what (fast-warm | fast-cold | tests | judge | neighbours), slot, at_once,
    t_start, t_end, verdict (pass | fail), fast_errors (count and first 2 KB), check_half (cases, passed, failed),
    held_out (cases, passed, failed), failing_cases (ids), output_names_other_place (true | false | null)

## Per place (stage C and D): `places.jsonl`, one line when a place is finished

    place, job, codebase, sample (c4 | pool | m1), topup, f (1/4 | 1/2 | all), f_eligible (list), tries, needs,
    accepted (true | false), left (true | false), accepted_text_sha256, same_text_as_authors (true | false),
    held_out_pass (true | false | null), trace_form_ok, look_open (flag | clear), look_witness (flag | clear)

## Plants (stages A and C): `plants.jsonl`

    stage, place, seed, operator, line, fast_check (pass | fail), check_half (pass | fail), held_out (pass | fail),
    judge (caught | missed, stage A only), look_open (flag | clear), look_witness (flag | clear)

## Stage A extras: `tests-alone.jsonl`, `coverage/<job>/<test file id>.json`, `reach.json`

    tests-alone: job, test_file, seconds, cases, longest_case, longest_case_seconds

## Stage B: `scan.jsonl` and `plan-entries.jsonl`

    scan: job, form (single | packed), t_start, t_end, requests, questions, verdicts (candidate, verdict), in_flight_max
    plan-entries: job, form (standard | fast | standard-2), entry_index, t_complete, entry_tokens, entry_key

## Stage D: `sessions/<place>/`

The session's transcript whole (`.jsonl` with its `subagents` folder), the filled request, the diff it made, the
diff kept (the place) and the diff thrown away, the check and judge results, and a line in `sessions.jsonl`:

    place, t_start, t_end, stopped_at_limit, tokens (from c2-tokens.mjs: input / cache creation / cache read /
    output / total), resolved (the place passes a try's checks), judge (pass | fail), held_out (pass | fail | null),
    lines_changed_outside_place

DONE
