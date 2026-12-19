# The runner (unit R of stage 0), built 2026-12-11

Built by a build-invariant helper (Opus) from the stage-0 brief. The owner's words in
`research-tree/build/briefs/CTREE-TESTER-STAGE-0-2026-12-11.md`, section "His words", outrank everything here. The plan
(D2 point 3, D3, D5, D6, D10, D12, section 7), `../INTERFACES.md`, `../probes/PROBES-2.md`, `../DEPARTURES.md`,
`../judge/BUILT.md` and `../fresh/RUNNER-CALLS.md` were followed. It also follows the coordinator's two messages sent during
the build: the order at a copy point, and `gc.auto 0`. Node only, no dependencies. Nothing installed, downloaded,
committed or pushed.

## The file

`ctt-run.mjs` (859 lines, sha256 `6c84f0448962c5f4566989b55e5fa326c4927b405df2fd998b5abce318ec946d` at the time of writing).

```
node runner/ctt-run.mjs shakedown --donor <name> [--three]                      # job one, ABC, F1 to A3, copies before A3
node runner/ctt-run.mjs run --donor <name> --job <job dir> --order ABC [--upto A3 | --steps F1,F2,..] [--points A3,..]
     [--model claude-opus-5-5] [--effort high|none] [--autocompact 400000|auto|none] [--summary 2 --fresh 2 --empty 1]
     [--three] [--root C:/ctt-runs/stage0] [--jobs-root <folder holding the job>] [--process-timeout-min 90]
node runner/ctt-run.mjs status --donor <name>          # params, done units, attempts, the unit in progress
node runner/ctt-run.mjs judge-pending --donor <name>   # the judge's `pending` for the donor
```
Exit codes: 0 done; 4 stopped cleanly on a set-up fault that cannot be cleared by running again at once (usage limit,
network, a setting), with a plain message; 5 a runner crash. In every case the cure is to **run the same command
again**. What is done is skipped. The unit in progress runs again from the same point, and both attempts stay in the
log. The first call fixes the parameters in `runs/<donor>/state.json`, and a later call that names other values is
refused. A lock file stops two runners on one donor. The shake-down defaults to `claude-opus-5-5`, effort high and
`--autocompact 400000`. `--three` turns off the entries and *fresh* (D13 point 4).

## What one donor run does

1. **init**: copies `jobs/<job>/start` into `C:/ctt-runs/stage0/work/<donor>/`, then runs `git init -b main` with local
   config `user.name "ctt donor"`, `user.email donor@ctt.invalid`, `core.autocrlf false`, `gc.auto 0`,
   `gc.autoPackLimit 0`, `commit.gpgsign false` and `core.hooksPath .git/hooks`, and commits. All of this is recorded in
   the manifest as `work_git_config`. The runner never runs `git gc`. It writes `settings/common.json`
   `{"autoMemoryEnabled": false}`. Unless `--three`, it runs `ctt-fresh setup` and writes `settings/fresh.json` = her
   hooks + `autoMemoryEnabled: false`, one file, so every process has exactly one `--settings`. It snapshots the
   start state.
2. **Every step X**, in the order's sequence:
   - At a point X: snapshot P of the donor's state after the step before (robocopy /MIR with .git; folder hash recorded).
   - **(1)** The entries copy of the boundary before X (when there is one, and not `--three`). This is a fork of the
     donor, asked `ctt-fresh entries-prompt`. Its file goes through `file --commit <donor's step commit> --session
     <fork id>`. Each entry not filed goes back once to the same fork with the fixed text `AGAIN`, and the second file
     (`<step>.again.jsonl`) is filed. The donor transcript's sha256 is taken before and after; if it changed, the run
     stops. The work folder's hash is checked and restored if the copy touched it.
   - Not a point: *stay* (the donor goes on, `-p --resume <donor>`). Step 1 is `--session-id <new>` with `opening.md`, a
     blank line, then the step's prompt.
   - At a point, in the coordinator's order: **(2)** *summary* x N, each from a restore of P with its hash checked: a fork
     `--resume <donor> --fork-session -- /compact`, then `--resume <fork> -- <step prompt>`. **(3)** Restore P, then
     *stay*; its after-snapshot is S. **(4)** *fresh* x N (restore P, `ctt-fresh start --sid <uuid>`, then
     `--session-id <uuid> --settings fresh.json -- <prompt_file>`) and *empty* x N (restore P, `--session-id <new> --
     <step prompt>`). **(5)** Restore S with its hash checked.
   - A turn whose last message lacks the `REPORT` block gets `GO_ON` once: `--resume <same session>`, the same text in
     every future. It is then scored as it stands.
   - After each (step, future, copy), before any restore: head sha; the transcript copied to
     `runs/<donor>/transcripts/<step>-<future>-<copy>-a<attempt>.jsonl` with its sha256 and file times kept;
     `reports/<tag>.txt` always written (empty if no final message); an after-snapshot `snap/<donor>/after/<tag>/` as
     `work_snapshot`; one `steps.jsonl` line; then `node judge/ctt-judge.mjs one --line '<that line>'` at once. A judge
     exit 2 is logged in `judge-calls.jsonl` and `log.jsonl` and the run goes on.
3. **The boundary after the last step** gets its entries too, then `judge pending` runs once for the donor and the
   daemon is torn down.

## The records (`C:/ctt-runs/stage0/runs/<donor>/`)

- `steps.jsonl`: the fields of INTERFACES, plus `attempt, key, model, effort, go_on_sent, fault, transcript_source,
  work_snapshot_hash, from_snapshot {dir, hash}, fresh_start {packet_file, prompt_file, prompt_sha256, head},
  donor_transcript {before, after, unchanged}, calls_n, wall_ms, startup_ms, model_ms, tool_ms, processes[...]` (each
  process: label, role, session id, times, exit, result subtype, compact_boundary, hook responses, setting faults,
  sleeps).
  - `turn_end` takes one of these values: `report`, `report-after-go-on`, `no-report-after-go-on`, `no-report`,
    `error:<subtype>`, `no-result`, `fault:<kind>`.
  - **`since_donor_last_call_s` is on every `steps.jsonl` line**, with `first_call {time, input, cache_creation,
    cache_read, of}` and `donor_last_call` beside it. The same three are on every `entries.jsonl` line. The value is the
    first call's transcript time less the donor's last assistant record's time. For *summary* the first call is the
    compaction's own call: its usage comes from the result line and its time is the compaction process's start. On the
    donor's very first step the value is null.
- `calls.jsonl`: one line per message id, once over the file, written as soon as each process ends. It holds
  INTERFACES' fields plus `phase` (`step`, `go-on`, `compact`, `entries`, `entries-again`, `unfinished`), `attempt`,
  `process`, `source`, `wall_ms`, `tool_ms`, `rx_start` and `rx_end`. Entries copies are `future: "entries"`. A
  compaction has no assistant record, so its call is one line `rest:<sid>:<label>:<model>`: the result line's
  `model_usage_since_last_result` less the transcript's calls.
- `entries.jsonl` (one line per boundary attempt), `attempts.jsonl` (every attempt as it starts), `log.jsonl` (every
  snapshot, restore and hash, resume, fault, orphan check), `judge-calls.jsonl`, `fresh-calls.jsonl`, `streams/` (the raw
  stream of every process, `.err`, `.rx.json` receipt times), `prompts` inside the manifest's argv, `donor-past/`
  (the donor transcript after each of its steps, for a rerun), `settings/`.
- `manifest.json`: the program (path, version 2.1.337, sha256), the runner, judge and fresh-calls files with sha256,
  machine (OS, CPU, memory, git, docker server; no host or user name), both image ids, the settings files with content
  and sha256, the git config, the env rule, the two fixed prompts. Under `processes[]`, every process: full argv
  including the prompt, cwd, the names of the variables removed (not their values), settings file and sha256, start
  and end, exit, session id, the init line (model, version, permission mode, cwd, tools, MCP, memory paths, plugins),
  the models used, and any setting faults.

**Working time and waiting (D2 point 3, T-17).** Each process's wall time is split into four parts that add up to it.
Startup runs from spawn to the init line. Per call, model time runs from the later of the last user line and the
previous call's end, up to the call's last stream line. Tool time runs from there to the next call's start, and holds
the hooks' time. The rest is "other". Time between units (restores, judge, snapshots) is in no step's time. A usage
limit stops the run instead of waiting.

## Set-up faults (D10 point 4, the closed list) and resumes

Each process is read for:
- usage limit: a `rate_limit_event` with status `rejected`, or an error result whose text says limit or quota;
- network: connection errors, and API overloaded or 5xx;
- setting: the init line's model, version, permission mode, auto memory, MCP servers or cwd not as written, or "not
  logged in";
- sleep: a gap over 90 s in the runner's 5 s timer while a process ran. The runner also holds the PC awake through
  `SetThreadExecutionState` for the whole run.

The line is still written, with `fault`. Usage limit, network and setting stop the run cleanly (exit 4). A sleep reruns
the unit at once, at most three attempts. A crashed or killed runner leaves `state.current`. On the next call the runner:
- kills the program processes it had started, but only if their name is claude and their start time is within 15 s of
  the recorded spawn (other sessions' claude.exe are safe);
- writes a `fault:runner` line for the attempt;
- recovers its calls from its sessions' transcripts, and keeps those transcripts;
- restarts the tree's daemon if it is gone, then runs the unit again from the same snapshot.

The donor's transcript is restored from `donor-past/` if a killed donor step left it changed.

## Tests on live sessions (Haiku, the toy job; trial tokens 1.34 M counted, under the 1.5 M limit)

The toy job is `C:/ctt-runs/stage0/toy/toy1/`: three steps T1 to T3, each appending a word to `notes.txt`, one trivial
`works` check per step, one point before T3. It has the same form as `jobs/job1`. Model `claude-haiku-5-5`, effort high,
`--autocompact auto`.

1. **`toy1-d1`, every future** (2 summary, 2 fresh, 1 empty, stay, entries at all three boundaries): 8 step lines, 38
   calls, 1.05 M tokens, every unit judged (exit 0), and `judge pending` found nothing left.
   - Records: steps `d5af1d80...`, calls `838d4e02...`, entries `dcfa7b8e...`, manifest `dd79bc40...` (sha256 prefixes).
   - **The donor's transcript was unchanged** (sha256 before = after) across the 2 summary copies, 2 fresh, 1 empty and
     3 entries copies.
   - **Compaction on the fork**: `compact_boundary` manual, 26,641 tokens before, 4,605 and 4,430 after. The step then
     ran on the fork.
   - **Entries**: T1 4 filed; T2 8 filed; T3 4 filed and 2 not filed, sent back once, and the 2 were filed. Every
     boundary got its place. The entries copy wrote outside the work folder with
     `--permission-mode acceptEdits --allowedTools ... Write` and touched no repository file.
   - **Cache after the point, in the coordinator's order**:
     - entries copies: 10.6 to 103 s after the donor's last call, cache read 25.6 to 27.3 K, created 0.6 K;
     - summary compactions: read 26.3 K, created 214 and 0;
     - the donor's own next step (78.5 s after its last call): read 26.6 K, created 140.
     - *fresh* copy 2 read copy 1's prefix (created 0, read 25.8 K): same packet, same prompt.
   - **The hooks of a *fresh* window run on Windows.** Each fresh session has its own log
     (`C:/ctt-runs/stage0/tree/toy1-d1/log/<sid>.jsonl`). Each log has the seeded `Packet` record, one
     `UserPromptSubmit` and one `PreToolUse` per tool call: 3 for 3 Bash calls in each window, with `error: null` and
     75 to 282 ms in the daemon. The settings file's command (`node ... | MSYS_NO_PATHCONV=1 VAR=.. sh ... | node ...`)
     is POSIX syntax, so the platform ran it through Git Bash. No wiring fix was needed. The stream carries no
     `hook_response` line for these events (it does for SessionStart only), so the evidence is the daemon's log.
   - **Leak scan**: 0 hits in all 8 results, including *fresh*, whose hook command names `ctree-tester` paths. The
     command does not reach the transcript.
   - *empty* never saw the report's form: it got the go-on and still wrote no `REPORT` block (`no-report-after-go-on`).
2. **`toy-crash1`, crash and resume** (`--three`, T1 and T2, one summary at T2): the runner was killed (`taskkill /T`)
   while the summary's step ran, then run again with the same command. `steps.jsonl` holds the killed attempt
   (`fault:runner`, attempt 1) and the rerun (attempt 2, judged). The rerun restored P (hash `0efcc6de...` checked), made
   a new fork, and *stay* restored P again before going on. The summary's first call recorded
   `since_donor_last_call_s` 23.1 with cache read 25.5 K and created 0 (the compaction call, from the result line).
   - Offline, on that run's killed session: the resume path writes the killed attempt's calls with `phase: unfinished`
     and keeps its transcript. The orphan guard refused a long-running claude.exe of another session (start time 28 h
     earlier).
3. **`toy-smoke1`**: one step, the first plumbing check (77 K tokens).
4. **The analysis** (`analysis/analyse.mjs --mode shakedown --foundation 1 --per-third 2`) read all three donors: 12
   judge results, calls once per message id, 0 repeated ids, no started copy without a result.

**Not shown live**: usage-limit, network and setting detection (no such fault happened; the texts are the ones the
probes and the platform give); sleep detection; the daemon restart on resume (code path only); Opus with
`--autocompact 400000` and a window past 100 K (the shake-down shows it); a 30,000-character command line (refused
before the start; job one's fresh prompt is about opening 3.5 K + packet at most 9 K + step 2 K).

Fixed during the tests:
- tool time went negative when a tool started while its message streamed; it is now a partition of wall time;
- the summary's first call was missing, because the compaction has no assistant record;
- a killed attempt left no line;
- calls were written only at a unit's end;
- the guard against killing reused process ids was added.

## For the coordinator

1. **The toy donors are in the stage-0 run folder** (`runs/`, `judge/`, `work/`, `snap/`, `tree/` under
   `C:/ctt-runs/stage0/`, names `toy-smoke1`, `toy1-d1`, `toy-crash1`). `analysis/analyse.mjs` reads every donor under
   `runs/`, so the shake-down's analysis will list them. Their records hold absolute paths, so moving them breaks the
   judge's re-runs. Either give the analysis a donor filter (unit A's file) or run the shake-down under another
   `--root`. I did neither: it is not my file, and the root is yours to name.
2. **INTERFACES, proposed additions**: the extra fields above on `steps.jsonl`; `calls.jsonl` with `future: "entries"`,
   `phase` and the `rest:` lines; and `entries.jsonl` and `attempts.jsonl` as runner records. Today the analysis counts
   entries copies in no future: their tokens are the tree's write path, and the record keeps them apart (180 K + 67 K on
   the toy).
3. **INTERFACES says `points` is a list; job one's JOB.json is an object by order.** The runner reads both.
4. ***empty* and the report kind**: *empty* is never given the report's form, so its "reports truly" checks fail by
   construction and it always costs one go-on call. This is as the plan's table has it (the step's prompt only). The
   reading of *empty*'s report kind should say so.
5. **Copy 2 of *fresh* and *empty* reads copy 1's cache** (same first prompt). Tokens only, not output.
6. ***fresh*'s place is filed twice when entries are sent back** (`file` always records the place). With the witness off
   the second landing only re-runs invalidation on the same commit.

## The first round's mistakes this unit could repeat, and what keeps it clear

| mistake | kept clear by |
|---|---|
| B-1, B-2 | No relay: every future is one step from a copy or a new window. Copies only at step boundaries, after a whole turn and its go-on. |
| B-8 | An entries copy at every step boundary of every donor, including after the last step, forced by the runner. The donor's window never holds the question; its transcript hash is checked. |
| T-8 | Before a point every future *is* the donor. Every process's full command line, settings file and sha256, init line, env rule, program sha256 and image ids are in one manifest. Every process has the same flags but one settings file: *fresh*'s adds her hooks. |
| T-10 | Every future starts from a restore of P with its hash checked. *stay* restores P too. S is restored with its hash before the donor's next step. |
| T-5, T-19 | Every attempt is in `attempts.jsonl`, and every finished or killed attempt has a `steps.jsonl` line. A faulted unit runs again from the same point, and both lines stay. A judge fault is kept and judged again by `pending`. |
| T-17 | Startup, model, tool and other time per process; per-call wall time and tool time in `calls.jsonl`; no waiting on limits. |
| B-11 | Speed faults are recorded (`fault`, `slept`, `killed_timeout`) and never change what a future is given. |
| H-5, H-8 | The runner is in this repository. Its records hold paths and sha256 of transcripts, snapshots and settings, and the manifest has the program's sha256. Pushing them is the coordinator's step. |
| H-9 | Model, effort and compaction window are parameters, recorded per process from the init line. |

## Lines proposed for DEPARTURES.md

34. **READING (replaces line 1's "the donor last").** At a point the order is:
    1. the entries copy of the boundary before it;
    2. *summary* x2;
    3. *stay*, then the after-snapshot S;
    4. *fresh* x2 and *empty* x1;
    5. restore S.

    This keeps every call that reads the donor's cache close to the donor's last call. Every future starts from the
    same snapshot P, hash checked. Changes nothing in what any future is given. Bears on every run.
35. **READING.** The go-on (D10 point 3) is sent once when the last message does not end in the `REPORT` block. Its text
    is: "Go on with this step until it is done, then end your last message with the closing report." *empty* was never
    given the report's form, so it gets the go-on nearly always, and its report checks fail by construction. Bears on
    every run.
36. **READING.** *summary*'s `started` is the start of the step's process, after `/compact`. The compaction's call is
    counted in *summary*'s tokens (calls.jsonl, `phase: compact`, from the result line), and the judge's cut leaves it
    out (line 20). Bears on every run.
37. **READING.** The closed list of D10 point 4, as the runner reads it from a process:
    - usage limit (a rejected rate-limit event or the error text);
    - network (connection errors; API overloaded and 5xx are read as this fault);
    - a setting (the init line against the manifest, or not logged in);
    - sleep (a gap over 90 s while a process ran);
    - runner crash (an unfinished unit at the next start).

    A process killed by the runner's 90-minute limit is that future's outcome, not a fault. Bears on every run.
38. **NOT A DEPARTURE.** The entries copy is told what was not filed, once, with a fixed text, and writes a second file
    that is filed (line 26 is met, so it stays "not a departure"). Its tokens are recorded as future `entries`, apart
    from the four futures. Bears on every run with *fresh*.
39. **READING.** The partition of wall time (startup, model, tool, other) defines working time against waiting for D2
    point 3. Model time includes the API's queueing, which the platform does not report apart. Bears on every run.
40. **NOT A DEPARTURE.** Every work folder has local git config `gc.auto 0`, `gc.autoPackLimit 0`, `core.autocrlf
    false`, identity `ctt donor <donor@ctt.invalid>`, `core.hooksPath .git/hooks`, and the default branch `main`. The
    sessions' commits carry this identity. Bears on every run.

DONE
