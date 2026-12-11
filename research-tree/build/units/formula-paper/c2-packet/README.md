# C2: the plain-session runs (index)

> **Not sent, and not to be run on her machine (note added 11 December 2026).** The owner: "we dont have her machine". What is written here for the teammate's machine is open again; a measurement from it runs on this PC or not at all. Current facts: `research-tree/build/KIT-CURRENT-FACTS.md`.

C2 measures how long and how many tokens a plain Claude Code session needs for a change that takes about an hour, on
eight jobs from three public codebases (Hono, Vue core, Black), twelve runs in all. The jobs' tests judge each run, and
the seconds a place the session takes is the number the speed-up formula needs. Everything you need is in this folder;
the points that are open are yours to settle.

## Files, in the order you use them

1. `JOBS.md`: the twelve runs in order, the eight jobs and their folders.
2. `PROTOCOL.md`: the machine, the Claude Code set-up, the model, isolation, one run step by step, when the stage stops.
3. `jobs/<job id>/`: `JOB.md` (all the facts), `REQUEST.md`, `prepare.sh`, `reference.sh`, `judge.sh`, `given.txt`,
   `removed.txt`.
4. `tools/`: `c2-snap.sh` (snapshots of the run folder every 60 seconds) and `c2-tokens.mjs` (tokens from the transcripts).
5. `LOGGING.md`: what to keep from each run, the run sheet template, where and how to push.
6. `work/SELECTION.md`: why these jobs and this order (for reference).
7. `PREDICTIONS.md`: the numbers written down before any run (for reference; you need not read it).

## Steps

1. Set up once: the machine, a Claude Code configuration folder of its own, the model id, isolation (`PROTOCOL.md`
   sections 1 to 4).
2. Per job, the first time it comes up: `sh reference.sh <work folder>` (writes `known-failing.txt`).
3. Per run: `sh prepare.sh <work folder> <run name>`; put the runtime on the PATH; start `tools/c2-snap.sh`; start the
   session with the request file; send nothing except the one text in `PROTOCOL.md` section 6; `sh judge.sh`; stop the
   snapshot tool; `node tools/c2-tokens.mjs`; fill in the run sheet; push, before the next run.

## Where you push

Your own branch of this repository, `work/formula-c2-runs`, made from `main`; one folder per run,
`c2-runs/<NN>-<job id>-<first|second>/` (`LOGGING.md`).

## What you settle yourself

The isolation, the hours at which runs go, the order of your set-up steps, the language runtime versions (Node for
core-w2-4, Python for Black's 2018 to 2019 code), install problems with old dependencies, and anything these pages do
not list.

The predictions file is sealed by a commit on the owner's line; its SHA-256 is 14676fed2adb907275682e53de3b68c6a24916764b3ca5637c4c10b7635dcf87

DONE
