# Brief: the run protocol, the logging and the two small tools of the C2 packet

Kind build, Sonnet. token limit 1.5 M (expected about 0.9 M, basis r57-0173). Stop at 40 tool calls; each shell call
under 240 s.

The owner's words (the quotes at the top of `research-tree/build/units/formula-paper/briefs/C2-PACKET.md`) outrank
this brief. His standing word on a hand-over to his teammate: she is left nothing to ask; sources public, each with a
fetch command; open points are hers to settle; nobody is named to ask.

P = `research-tree/build/units/formula-paper/c2-packet/`. Read: `briefs/C2-PACKET.md`; `research-tree/build/
FORMULA-PAPER-PLAN.md` sections 3 (C2) and 4; the job-folder contract in `briefs/C2-1-JOBS.md` (a sibling helper is
writing P/jobs/ and P/JOBS.md now: refer to them by those names, do not wait for them). Write for a reader who has not
seen this repository: plain words, no record ids, no internal labels.

## 1. P/PROTOCOL.md, settled as follows

a. One run at a time, in the order of JOBS.md, all twelve on one machine, quiet: nothing else heavy running, plugged in,
   sleep off. The machine (model, chip, memory, OS version) written once.
b. Claude Code as shipped, one version for all twelve: auto-update off (`DISABLE_AUTOUPDATER=1`); `claude --version` in
   each run sheet.
c. A configuration of its own: `CLAUDE_CONFIG_DIR` set to a new folder used only for these runs (log in once there);
   nothing of hers in it (no CLAUDE.md, settings, hooks, MCP servers, plugins, skills, output styles, memory) except one
   settings.json that denies the web tools: `{"permissions": {"deny": ["WebFetch", "WebSearch"]}}`. Before run 1, one
   throwaway session there checks that a web fetch is refused. If the variable does not take effect on her version, a
   separate user account on the machine serves.
d. The model: the newest Opus by its full id (`claude-opus-5-5` on 11 December 2026), passed with `--model`; effort and
   every other setting at the shipped default; the same for all twelve.
e. Permission prompts off (`--dangerously-skip-permissions`) so that no run waits on a person; so each run is isolated
   from her own files and keys (a container, a virtual machine or a separate account; how is hers).
f. Per job once: `sh reference.sh` (it writes known-failing.txt). Per run: `sh prepare.sh` (a fresh run folder every
   run, the second run of a job included); the job's runtime on the PATH (JOB.md says which); start the snapshot tool;
   then, in the run folder, `claude --model <id> --dangerously-skip-permissions "$(cat <run name>.request-final.md)"`,
   interactive.
g. No message to the session except one fixed text when it stops before the job is finished: "Not finished yet: the
   test command still fails apart from the known-failing tests. Carry on until it passes; do not ask, decide for
   yourself." After each stop she runs judge.sh; the wait from the stop to her message is taken out of the run's time
   (the transcript holds both times). No /clear, /compact or other command; compaction as shipped.
h. Finished: judge.sh prints FINISHED. The run's time runs from the request to the session's last answer, less the
   waits. Unfinished: at the run limit in JOB.md (150 + 35 places, in seconds) she stops the session, runs judge.sh once
   and records "unfinished".
i. The stage stops when the tokens of all runs reach 0.7 B (the plan's cap; the token tool after each run), or when the
   two runs of one job differ in b by more than a factor 1.8, where b = (the run's time in seconds - 150) / places
   (places from JOB.md): checked after run 3 and after each second run.
j. What she settles herself: the isolation, the hours at which runs go, the order of set-up steps, anything not listed.

## 2. P/LOGGING.md, settled as follows

- A folder per run in her branch: `c2-runs/<NN>-<job id>-<first|second>/` with: the session's transcript whole (the
  .jsonl file or files under `$CLAUDE_CONFIG_DIR/projects/<the run folder's entry>/`, with the subagents folder if
  any); the request-final file used; the run sheet (its template in LOGGING.md: job, run, machine, `claude --version`,
  model id, runtime version, start, each stop and each message sent, end, all in UTC to the second; outcome; judge
  result; tokens from the token tool; `uptime` at start and end; anything odd); the snapshot log and bundle; the judge
  folder's result files; known-failing.txt.
- Times in UTC (`date -u +%Y-%m-%dT%H:%M:%SZ`); the transcript's times are already UTC.
- Pushed as soon as the run's judge has run, before the next run starts; the commands in full. Before the commit,
  `git check-ignore -v` on every file prints nothing (if a rule hides one, add an exception line for `c2-runs/` to the
  ignore file; leave nothing behind). Nothing edited, except a secret she typed (a key or token), removed and noted in
  the run sheet.
- Her branch: `work/formula-c2-runs` in this repository, from `main` (the name is hers to change; the run sheets then
  name it).
- Why at once: her earlier runs' raw logs were lost on her machine; nothing done so far depended on them.
- Why snapshots every 60 s: the time each place reaches its final text is what shows whether the seconds a place stay
  level along a run; at 60 s the time of a third of an hour's run (about 20 minutes) is known to within about 5 %.

## 3. P/tools/c2-snap.sh (POSIX sh)

`sh c2-snap.sh <run folder> <log folder>`, the log folder outside the run folder. Every 60 s until stopped (a file
`<log folder>/STOP`, or kill), it takes the run folder's working tree into a commit without touching the session's
index or files: `GIT_INDEX_FILE=<log folder>/snap.index`; `git add -A` (the repository's own ignore rules apply, so
dependency folders stay out); `git write-tree`; if the tree differs from the last one, `git commit-tree` with the
previous snapshot as parent (the first with the "tests given" commit as parent) and the UTC time as message,
`git update-ref refs/c2/snap <commit>`, and a line `<UTC time> <commit> <tree>` in `<log folder>/snapshots.log`. On
stop: one last snapshot, then `git bundle create <log folder>/snapshots.bundle refs/c2/snap ^<the tests-given commit>`.
Check it once on a scratch repository in your scratchpad: three changes, stop, the bundle lists the snapshots, and
`git status` of the scratch repository is the same before and after.

## 4. P/tools/c2-tokens.mjs (Node, no packages)

`node c2-tokens.mjs <transcript folder>`: sums input, cache creation, cache read and output tokens over every .jsonl in
the folder and its subagents folder, once per message id (a transcript repeats a message's usage on each of its
content lines), and prints the four sums, their total, and the first and last timestamps. Check it once on a transcript
of this machine under 2 MB (in `C:/Users/User/.claude/projects/C--Users-User-Documents-projects-harness-engineering/`)
against three message ids counted by hand.

## Return

Every file ends with a line DONE, written last. Return under 1.5 K tokens: what was written, the two checks' results.
