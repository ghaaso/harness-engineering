# How every timed run goes

One protocol for the anchor, your jobs, the plans and the route's sessions, so that what you measure on your
machine is like with like with what was measured on the owner's PC. The tools are in `tools/run/` (usage:
`tools/run/README.md`); each prints its usage when started with no arguments.

## 1. The machine

- Every run of the road on one machine. Write once, in the first run sheet: model, chip, memory, operating system
  version, Docker version, node version.
- Quiet: nothing heavy beside a run, plugged in, sleep off. One timed run at a time, never two.
- The numbers here came from a Windows PC with Docker; yours will differ, which is why only the ratio R to your own
  anchor is compared across machines (`ROAD.md`).

## 2. Claude Code

- Claude Code as shipped, one version for the whole road. Turn automatic updates off before the first run
  (`DISABLE_AUTOUPDATER=1` in the environment of every run). Write `claude --version` in each run sheet.
- A configuration folder of its own, used only for these runs: set `CLAUDE_CONFIG_DIR` to a new empty folder and log
  in once there. Nothing of your own in it: no CLAUDE.md, settings, hooks, MCP servers, plugins, skills, output
  styles or memory. `run-session.mjs` passes its own settings that deny the web tools, reads no user settings and no
  MCP configuration.
- Before the first run, start one throwaway session with `run-session.mjs` and ask it to fetch a web page. It must
  be refused. If it is not, use a separate user account on the machine for these runs.

## 3. Model and settings

- The newest Opus model by its full id: `claude-opus-5-5` on 12 December 2026 (the default of `run-session.mjs`).
  If a newer Opus exists when you start, use its id for the whole road, the anchor included, and write it in every
  run sheet. Never change the model in the middle of the road: a change means the anchor is run again.
- Effort and every other setting at the shipped default.
- Permissions: `run-session.mjs` runs `claude -p` with edits accepted and Bash, Edit and Write allowed, so no run
  waits on a person. The session can then run any command: each run must be isolated from your own files and keys (a
  container, a virtual machine or a separate user account). How is yours to settle.

## 4. Once a job

1. Make the job folder (`jobs/TEMPLATE/README.md`; the anchor's is ready in `anchor/hono-w1-3/`).
2. Build its image: `node tools/run/image.mjs <job folder> --build`.
3. `node tools/run/reference.mjs <job folder> <work root>`: runs the end state's tests in the image with the network
   off and writes the job's `known-failing.txt`. For your jobs, one run on the base too (the template says how) proves
   the judge: the given tests fail on the base and pass at the end, apart from the known-failing ones.
4. Count its places: `node tools/count/count-job.mjs <repository> <base> <end>`; write the counted places and the
   whole check's seconds (from the reference run) into `job.mjs`.

The work root is a folder outside every repository and outside the packet folder. Nothing of the end state or of the
authors' history may lie where a timed session can reach it: `reference.mjs` deletes the end state's tree after its
run, and `prepare.mjs` makes run folders with two commits only (base, tests given) and no remote.

## 5. One run

1. `node tools/run/prepare.mjs <job folder> <work root> <run name>`: a fresh run folder and the request file (the
   job's request word for word, the known-failing tests, the note on how to run commands through the container).
2. `node tools/run/snap.mjs <run folder> <log folder>` in the background (a snapshot every 60 seconds, kept outside
   the run folder).
3. Note the UTC time, then `node tools/run/run-session.mjs <label> <run folder> <request file>`. The request goes in
   on standard input (a long request is over the command-line limit on some systems). Do not watch it turn by turn;
   it ends by itself.
4. When it ends, `node tools/run/judge.mjs <job folder> <run folder>`.
5. If the judge does not print FINISHED and the run limit (`ROAD.md`) is not reached, resume the same session once
   with exactly this text and nothing else (`run-session.mjs` with the session id as its fifth argument and a file
   holding the text):

   > Not finished yet: the test command still fails apart from the known-failing tests. Carry on until it passes; do not ask, decide for yourself.

   The time from the session's end to your resume is taken out of T. Then judge again. If the session declines the
   job outright (a safety stop, as happened here once on well-known code), do not press it: record "declined".
6. Stop the snapshots (`touch <log folder>/STOP`), then `node tools/run/numbers.mjs ...` (usage in its own help),
   fill in the run sheet (`LOGGING.md`) and push, before the next run starts.

No message to a session but the one text above; no `/clear`, `/compact` or other command; compaction as shipped.

## 6. The plans (step 3 of the road)

Three heads a job, one at a time. Each in its own folder made by `prepare.mjs` (as a run folder), given the prompt
made by `node tools/split/make-prompt.mjs`, run by `run-session.mjs`. A head writes `PLAN.json`;
`node tools/split/validate-plan.mjs` checks its form; a plan that does not pass by the head's end gets no second
session and is counted as it stands. Then `tools/formula/count-plan.mjs` and `count-authors.mjs` (their README).

## 7. Isolation checks after every run

Search the transcript (on your machine; it never leaves it) for: a web call; an install from the network; a read of
any path outside the run folder other than the container wrapper; a read of another run's folder or of the end
state. Write what you found in the run sheet. A run that read the end state or another run is not counted.

## 8. Spending, the machine, the seal

- Read your plan's usage before every run. Set each run's limit from a measured price for its kind of run
  (`ROAD.md`, "Price" under each step), never from a guess. A run starts only if what is left of your cap is at least
  1.25 times its middle price (the price band's top is about 1.2 times its middle: 0.71 against 0.60 M a minute);
  otherwise stop and push what is done.
- Keep the machine awake through a run and write any other load in the run sheet. After every run, `docker ps`: a
  container left by a stopped session is stopped before the next run.
- No route run (step 5 of the road) before that job's sealed figures are pushed.
- One judge for every arm of a job: `judge.mjs` with the same given tests and known-failing list for the plain runs
  and the route runs. What the judge cannot see (quality beyond the tests) is written in the job's file.

## 9. What you settle yourself

The isolation, the hours, your images and language runtimes, install problems with old dependencies, and anything
this page does not list.

DONE
