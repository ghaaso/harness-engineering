# tools/run: the run tools

Node 18 or later, nothing to install. Docker is called through node; git and tar must be on the PATH. The Claude
program is `claude` on the PATH, or the file named by the variable `CLAUDE_BIN`; the config folder is
`CLAUDE_CONFIG_DIR` when it is set (otherwise `~/.claude`). `UNSEEN_CACHE` names the folder where a repository given as a
web address is cloned once (default: a folder in the system's temp folder). Each tool, started with no arguments or
`--help`, prints its usage and exits 0 and touches nothing. `lib.mjs` is the shared code, not a tool.

A job is the folder with its `job.mjs` (see `../../jobs/TEMPLATE/README.md`). `<job>` is that folder's path, or its name
under `jobs/` or `anchor/`. `<work root>` is a folder of yours outside every repository and outside this folder.

| tool | usage line | does |
|---|---|---|
| `image.mjs` | `node image.mjs <job> [--build]` | build context from `IMAGE.md` and the end commit; prints (or runs) `docker build` |
| `reference.mjs` | `node reference.mjs <job> <work root> [--force]` | once a job: tests on the end commit's own tree, writes `known-failing.txt`, removes the tree |
| `prepare.mjs` | `node prepare.mjs <job> <work root> <run name>` | `<work root>/<run name>/work` (two commits, no remote) and `request.md` |
| `in-container.mjs` | `node in-container.mjs <job> <folder> '<command>'` | the timed session's install, build and test commands, network off, logged |
| `judge.mjs` | `node judge.mjs <job> <run folder>` | FINISHED or NOT FINISHED with the failing tests that are not known-failing |
| `run-session.mjs` | `node run-session.mjs <label> <run folder> <request file> [timeout min] [session id to resume] [--model <id>]` | one unattended plain session; one record line |
| `snap.mjs` | `node snap.mjs <run folder> <log folder>` | a snapshot every 60 s until `<log folder>/STOP` exists |
| `tokens.mjs` | `node tokens.mjs <transcript file or folder>` | tokens by kind, once per message id |
| `numbers.mjs` | `node numbers.mjs <job> <run name> <record line or stream file> <transcript> [--judge f] [--wrapper f] [--out f]` | `numbers.md` |

## Order of use

1. Once a job: `image.mjs <job> --build`, then `reference.mjs <job> <work root>`. The reference run must produce a result
   file; if it says there is none, the image or the test command is wrong (see its logs in the work root). Check the
   list it wrote: tests that fail on the end commit's own tree are not the session's to fix.
2. Prove the judge before any session: `prepare.mjs <job> <work root> proof`, then `judge.mjs <job> <work root>/proof/work`.
   It must print NOT FINISHED and name exactly the given tests that fail on the base. Prove that the same tests pass at
   the end (`reference.mjs` passing them is that proof). A judge not proved by a run is a fault.
3. Each run: `prepare.mjs <job> <work root> <run name>` (a run name is used once); in a second terminal
   `snap.mjs <work root>/<run name>/work <work root>/<run name>/snap`; then
   `run-session.mjs <label> <work root>/<run name>/work <work root>/<run name>/request.md`; when it ends create the file
   `<work root>/<run name>/snap/STOP`; then `judge.mjs <job> <work root>/<run name>/work`; then `numbers.mjs`.
   Pushing the record is the job of `../../LOGGING.md`.
4. The session writes only in `work/`. Its install, build and test commands go through `in-container.mjs` (the request
   file tells it how, with the path filled in at `prepare.mjs`). Its logged time is `<run name>/wrapper.log`.

## What each tool takes care of

- Nothing of the end commit but the given tests is in the run folder, and the run folder has no remote and two commits.
  Your repository itself is outside the run folder but on your disk: use a clone made for the test, kept where the
  session is not started, and make sure no other run's folder is beside a run.
- `reference.mjs` removes the end commit's tree when it is done, and `judge.mjs` removes its copy of the run folder.
- Requests go on standard input (a long request is over the command-line limit).
- Counts come from the transcript, once per message id; never from the session's own words about its time or tokens.
- Result files: `jest-json` and `junit-xml` are read by node on the host (the container writes them to a mounted folder,
  `{OUT}` in the test command); `lines` is the command's own standard output, one failing test a line.
- Not run by the author on code of yours: these tools ran in an earlier form on a Windows PC; this node form was checked
  for syntax and usage and `prepare.mjs` on a toy repository, and not against Docker or a model. A fault in them is yours
  to repair; the spirit is in the files.

DONE
