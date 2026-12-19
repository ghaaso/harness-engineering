# The runner's calls into the tree for the *fresh* future (unit FR, stage 0)

The tree under test: the teammate's code at commit `2a64d2fb` with `REPAIRS.diff` (both in `BUILT.md`), copied in
`fresh/tree/`. Every call is `node research-tree/build/ctree-tester/fresh/ctt-fresh.mjs <call> ...` from the runner (node),
prints one JSON object and exits 0, or prints `{"error": "..."}` and exits 1. No call starts a model.

Environment of the calls: `CTT_BASE` (default `C:/ctt-runs/stage0`), `CTT_IMAGE` (default `d2-embed-gpu:4`, already on
this PC; nothing is pulled), `CTT_SH` (default `sh`, Git Bash's). Docker Desktop must be running. Every container runs
with `--network none`.

Shown once, all calls in order, on a made-up repository: `node fresh/selftest.mjs` (23 checks, PASS 23/23 on
2026-12-11; result `C:/ctt-runs/stage0/fresh-test/selftest-result.json`, made-up job and repository beside it). The
entries in that run were written by the self-test, standing in for a copy (no model call is allowed in this unit).

## Where things are, per donor

| what | where |
|---|---|
| the work folder (the runner's) | `<CTT_BASE>/work/<donor>/`, a git repository; read-only to the daemon |
| the tree's home (store and logs) | `<CTT_BASE>/tree/<donor>/`; `setup` refuses a home inside any git work tree or overlapping the work folder |
| the store | `tree/<donor>/store/journal.jsonl` (her journal) and `store/opening.md` (the job's opening instructions, copied) |
| the hook's logs | `tree/<donor>/log/` (places, pending, filings, landing, one file per session) |
| config, state, settings | `tree/<donor>/config.json`, `state.json`, `settings.json` |
| the starts | `tree/<donor>/starts/<step>-<sid>.packet.md` and `.prompt.md` |
| the daemon | container `ctree-hook-<donor>`, `python -m hook.server`, `--memory 2g` |

Inside the daemon every host folder `C:/a/b` is mounted at `/c/a/b` (Windows paths cannot be mount targets as they are;
this form works, shown). The hook command passes each event through `pathmap.mjs` (Windows paths in the event's JSON to
`/c/...`, and a Read cut's `updatedInput` path back). A path with a space is cut at the space: keep the run folders free of
spaces.

## `setup <donor> --job <job dir> [--work <dir>] [--transcripts <dir>] [--opening <file>] [--resume yes]`

Inputs: the donor's name (letters, digits, `.`, `_`, `-`); the job folder (`JOB.json`, `opening.md`, `prompts/`); the work
folder (default `<CTT_BASE>/work/<donor>`, must have a commit); the folder the *fresh* sessions' transcripts will be
written in (the platform's `projects/<the work folder's name>` folder under the config folder the runner gives the
process; mounted read-only, the hook reads the window's size and places from it); the opening (default the job's
`opening.md`).

Does: makes the home; copies the opening into the store; creates the empty journal and the map of the work folder's HEAD
in a one-off container; writes `config.json` (arm `tested`, journal store, `witness_run: false`, `freeze: true`,
`line: null`, `boundary` that matches nothing, `opening`), `state.json` (empty) and `settings.json`; starts the daemon and
waits for `ready`. Refuses a home whose journal already holds records unless `--resume yes` (one store per donor: B-5,
T-10).

Output: `{donor, container, ready, home, store, config, settings, work, base, image, opening}`. Took 13 s.

## `entries-prompt <donor> <step>`

Output: `{donor, step, file, text}`. `file` is `<CTT_BASE>/runs/<donor>/entries/<step>.jsonl` (outside the clone; its folder
is made). `text` is the fixed request the runner sends to a copy of the donor at the boundary after `<step>`, as the
copy's next prompt (the donor never sees it, plan D3 point 4). It is her filing prompt (hook/place.py `PROMPT`: one claim
per entry, the same JSON form and kinds, "what you checked or decided, not what you hope") with three changes: the
place is the step, all entries go to the one file as JSON lines, and two sentences against B-3: write only what holds of
the repository and the job's rules, nothing of the conversation ("what you ran, whether something passed for you");
change no file and run no command. An empty file means "nothing to file".

## `file <donor> <step> <entry file> [--commit <sha>] [--session <copy session id>]`

Inputs: the entry file the copy wrote (a JSON array or one object per line); the commit the step ended at (default the
work folder's HEAD); the copy's session id (default `copy-<step>`).

Does, through her own `hook/ctree.sh` run from Git Bash: `place <step> <commit> <session>` (new, `hook.place.mark_place`:
the same record her boundary writes in `places.jsonl`, then her landing: invalidation of entries whose traced code the
commit changed, and no test run); then `file` per entry (her gate: scrub, form, names on the commit's map, repeat,
contradiction); then `wait` until her background line is empty, so every entry has an outcome.

Why a place line and not a commit: her boundary needs a commit whose subject matches a pattern. A copy's commit would
add a commit to the job's history and move HEAD, so the donor and every later future would continue from a different
repository; renaming the donor's own commit would change his history the same way. The program's place line names the
donor's own commit and changes nothing in the repository (the self-test checks `git log` and `git status` before and
after). Call `file` at every step boundary, with an empty entry file if the copy wrote nothing: the place is how `start`
knows a step is done.

Output: `{donor, step, commit, session, place, entries: [{n, pid, outcome, entry, state, text}], landing, filed,
not_filed}`. `outcome`: filed, repeat, contradicts, refused (with her text saying what to change). In her design the writer
is told and files again; to keep that, send the copy the `text` of each entry not filed, once, as its next prompt, and
`file` again (see BUILT.md, departure line 3).

## `start <donor> <step> [--sid <uuid>] [--prompt <file>]`

Inputs: the step the fresh window does; the session id the runner will give the process (default a new uuid); the
step's prompt (default `<job>/prompts/<step>.md`).

Does: writes `state.json` from the program's records only: every recorded place as done with its commit, the title line
of its prompt and the ids filed for it; the step as the one open item. Nothing of the judge: no check, no result, no count.
Rebuilds the map at the work folder's HEAD and points the config at it. Runs her `python -m window.packet` in the daemon
without `--note` (a start with no last window; FR repair (c)), which reads the config's `opening`, builds the packet and
seeds the session id so the hook does not deliver the same entries again.

Output: `{donor, step, sid, head, prompt_file, packet_file, packet, state, settings_file, env_unset, env_set, args, cwd}`.

What the fresh window is given, in this order, as its first and only prompt (`prompt_file`): the job's opening
instructions, whole; the tree's packet (header, `Range:`, `Done: <step> (<commit>)`, the open item, the filed entries:
each unconfirmed, labelled `hint`); then the step's prompt, unchanged. Run it as the other futures are run, plus:
`--session-id <sid> --settings <settings_file>` (the `args`), in `cwd`, with the runner's environment less `env_unset`
(her stock arm: the compaction variables). The settings file holds only `hooks` (her template, NOTES-1.2.md:96-108):
PreToolUse (`Read|Edit|MultiEdit|Write|NotebookEdit|Bash|Grep|Glob`), UserPromptSubmit and PostToolUseFailure, each

    node "<fresh>/pathmap.mjs" in | MSYS_NO_PATHCONV=1 CTREE_HOOK_DAEMON=ctree-hook-<donor> sh /c/.../ctree/hook/bridge.sh | node "<fresh>/pathmap.mjs" out

with timeout 30. Shown from Git Bash: the daemon logs the event with the file read as `src/count.js`, reads the
transcript, and a reply with added text comes back as JSON; about 0.8 to 1.3 s a call on this PC. Not shown: that the
platform runs this command line through Git Bash on Windows; the runner's builder checks it on its first live session
(the session's log file in `tree/<donor>/log/<sid>.jsonl` gets one record per tool call when it does). Put any other
setting the futures share (auto memory off, DEPARTURES line 2) into this file before the run.

Took 2.8 s.

## `teardown <donor>`

Removes the daemon. Keeps the home (store, logs, starts) as the run's record. Output `{donor, container, removed, kept}`.

## The test suite and the image

`sh fresh/run-tests.sh <code folder, C:/...> [pytest args]` runs her suite and FR's tests in `d2-embed-gpu:4`, network
off, the code mounted read-only: 429 passed (her 419, one assertion of hers turned round for repair (b), and FR's 10).
