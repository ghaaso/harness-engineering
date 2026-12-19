# How to run the twelve sessions

Twelve runs of Claude Code, one after another, each on one of the jobs in `JOBS.md`, in the order given there. The
runs measure how long and how many tokens a plain Claude Code session needs for an hour-long change. The tools
named below are in `tools/` next to this file; the jobs are in `jobs/`.

## 1. The machine

- All twelve runs on one machine. Write down once, in `LOGGING.md`'s machine section of the first run sheet: model,
  chip, memory, operating system version.
- Quiet: nothing else heavy running during a run, the machine plugged in, sleep turned off.
- One run at a time, in the order of `JOBS.md`. Never two at once.

## 2. Claude Code

- Claude Code as shipped, one version for all twelve runs. Turn automatic updates off before the first run:
  `export DISABLE_AUTOUPDATER=1`. Put the output of `claude --version` in each run sheet.
- A configuration of its own. Make a new empty folder used only for these runs, set `CLAUDE_CONFIG_DIR` to it, and
  log in once there. Nothing of your own goes in it: no CLAUDE.md, settings, hooks, MCP servers, plugins, skills,
  output styles or memory. The one exception is a `settings.json` that denies the web tools:

      {"permissions": {"deny": ["WebFetch", "WebSearch"]}}

- Before run 1, start one throwaway session with that configuration and ask it to fetch a web page. It must be
  refused. If it is not, or if the variable has no effect on your version, use a separate user account on the machine
  for these runs instead, with the same contents.

## 3. Model and settings

- The newest Opus model, by its full id: `claude-opus-5-5` on 11 December 2026. Pass it with `--model`. If a newer
  Opus exists on the day you start, use that id and write it in every run sheet; keep that one id for all twelve.
- Effort and every other setting at the shipped default, the same for all twelve.

## 4. Permissions and isolation

- Permission prompts off, so that no run waits on a person: `--dangerously-skip-permissions`.
- Because the session may then run any command, each run must be isolated from your own files and keys: a
  container, a virtual machine or a separate user account. How is yours to settle.

## 5. One run, step by step

Once per job (the first time the job comes up): `sh reference.sh <work folder>` in the job's folder. It checks out the
authors' own version of the change, runs the tests, and writes `known-failing.txt`: the tests that fail even on the
authors' version.

For every run, the second run of a job included:

1. `sh prepare.sh <work folder> <run name>` in the job's folder. It makes a fresh run folder every time, holding only
   the base version and the given tests, and writes `<run name>.request-final.md`.
2. Put the job's language runtime on the PATH (`JOB.md` of the job says which version).
3. Start the snapshot tool in the background, with a log folder outside the run folder:
   `sh tools/c2-snap.sh <run folder> <log folder> &`
4. In the run folder, start the session, interactive:
   `claude --model <id> --dangerously-skip-permissions "$(cat <work folder>/<run name>.request-final.md)"`
   Note the UTC time (`date -u +%Y-%m-%dT%H:%M:%SZ`) just before.

## 6. During a run

- Send no message to the session, with one exception. When it stops before the job is finished, run `judge.sh`
  (see below). If it does not print FINISHED, send exactly this text and nothing else:

  > Not finished yet: the test command still fails apart from the known-failing tests. Carry on until it passes; do not ask, decide for yourself.

- Each stop and each message sent is noted in the run sheet with its UTC time. The wait from the session's stop to
  your message is taken out of the run's time (the transcript holds both times).
- No `/clear`, `/compact` or other command. Compaction happens as Claude Code ships it.
- `judge.sh <run folder>` copies the run folder without its dependency folders, restores the given tests to the
  authors' versions, runs the test command and prints FINISHED or NOT FINISHED with the failing tests.

## 7. When a run ends

- Finished: `judge.sh` prints FINISHED. The run's time runs from the request to the session's last answer, less the
  waits of section 6.
- Unfinished: at the run limit in the job's `JOB.md` (150 + 35 seconds a place, with the places given there), stop
  the session yourself, run `judge.sh` once and record "unfinished".
- Then stop the snapshot tool (`touch <log folder>/STOP`; it writes its last snapshot and the bundle), run
  `node tools/c2-tokens.mjs <transcript folder>`, fill in the run sheet and push, as `LOGGING.md` says, before the
  next run starts.

## 8. When the stage stops

Check after run 3 and after each second run. Stop the stage when either holds:

- The tokens of all runs so far (from the token tool) reach 0.7 billion.
- The two runs of one job differ in b by more than a factor of 1.8, where
  b = (the run's time in seconds - 150) / places (places from the job's `JOB.md`).

If it stops on the second reason, stop and push everything; do not run the rest.

## 9. What you settle yourself

The isolation, the hours at which runs go, the order of your set-up steps, and anything this page does not list.

DONE
