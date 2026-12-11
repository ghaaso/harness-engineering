# What to keep from each run, and where to push it

Earlier runs' raw logs were lost on the machine they ran on; nothing done so far depended on them. So each run's
record is pushed as soon as its judge has run, before the next run starts.

## Where

Your own branch of this repository, `work/formula-c2-runs`, made from `main` (the name is yours to change; the run
sheets then give the name you used). One folder per run:

    c2-runs/<NN>-<job id>-<first|second>/

`NN` is the run's number in `JOBS.md` (01 to 12).

## What the folder holds

- The session's transcript, whole, unedited: the `.jsonl` file or files under
  `$CLAUDE_CONFIG_DIR/projects/<the entry for the run folder>/`, with the `subagents` folder if there is one.
- The request file used (`<run name>.request-final.md`).
- The run sheet, `RUN-SHEET.md`, from the template below.
- The snapshot log folder: `snapshots.log` and `snapshots.bundle`.
- The judge folder's result files (the test reporter's output and the printed verdict).
- `known-failing.txt` of the job.

## Times

All in UTC, to the second: `date -u +%Y-%m-%dT%H:%M:%SZ`. The transcript's times are already UTC.

## Pushing

Before the commit, run `git check-ignore -v` on every file to be added; it must print nothing. If an ignore rule
hides a file, add an exception line for `c2-runs/` to the ignore file and check again; leave nothing behind. Nothing is
edited, except that a secret typed into the session (a key or token) is removed and noted in the run sheet. Then:

    git checkout -b work/formula-c2-runs main     # first time only
    git add c2-runs/<folder>
    git commit -m "C2 run <NN> <job id> <first|second>: <outcome>"
    git push -u origin work/formula-c2-runs       # later runs: git push

## Why snapshots every 60 seconds

The time each place reaches its final text shows whether the seconds a place takes stay level along a run. At 60
seconds, the time of a third of an hour's run (about 20 minutes) is known to within about 5 percent.

## Run sheet template (RUN-SHEET.md)

    Job:
    Run: (number, first or second)
    Branch used:
    Machine: (model, chip, memory, operating system version)
    claude --version:
    Model id:
    Runtime version:
    Start (UTC):
    Each stop (UTC) and each message sent (UTC):
    End (UTC):
    Outcome: (finished / unfinished)
    Judge result: (FINISHED, or NOT FINISHED and the failing tests)
    Tokens (from c2-tokens.mjs): input / cache creation / cache read / output / total
    First and last transcript timestamps:
    uptime at start:
    uptime at end:
    Secret removed from the record: (none, or what and where)
    Anything odd:

DONE
