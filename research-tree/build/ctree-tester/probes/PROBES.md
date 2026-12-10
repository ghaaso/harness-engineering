# Probes of the platform facts (unit P, stage 0), 2026-12-11

Result: **blocked. No probe that needs a model call could run: the program outside the host session is not logged in.**
No tokens were spent (no model call was made). Probes 1 to 6 are all untried except the two flag facts below.

## What was done (commands, exit codes, wall time)

Program: `.../claude-code/2.1.337/898e4a1935ae/claude.exe`, `--version` prints `2.1.337 (Claude Code)`.

- Made `C:/ctt-runs/probe/work` (git repo, `data1..4.txt`, 60 KB each, one commit) and `C:/ctt-runs/probe/run.sh`
  (starts one print-mode call with `--model claude-opus-5-5 --effort high --output-format stream-json --verbose`,
  logs to `C:/ctt-runs/probe/logs/<label>.{jsonl,err,time}`, writes wall time).
- Donor turn 1, `run.sh d1 work --permission-mode acceptEdits "Read data1.txt and data2.txt ..."`: **exit 1, wall 4 s**.
  The result line says `"api_error":"no_credential","result":"Not logged in · Please run /login"`, 0 turns of model work.
- Run again, as T-19 asks: the same, **exit 1, wall 4 s**. Run a third time with every `CLAUDE*`, `ANTHROPIC_*`, `AI_AGENT`
  variable of the host session removed (so the process is clean, as the runner's would be): the same, exit 1, wall 4 s.
- `claude auth status` -> `{"loggedIn": false, "authMethod": "none", "apiProvider": "firstParty", ...}`.
- `~/.claude/.credentials.json` exists (14 KB, 10 Dec 18:58) but holds only `mcpOAuth` entries, no account login.
  The host session has no token variable in its environment (only `ANTHROPIC_BASE_URL=https://api.anthropic.com`,
  `CLAUDE_CODE_SDK_HAS_HOST_AUTH_REFRESH`, `CLAUDE_CODE_MESSAGING_TOKEN`): its login is held by the host app and is not
  handed to a process started from the shell. I did not look for, copy or use any token of the host: that is not mine to do.

## Facts that did not need a model call

- `--autocompact 20000` is **refused at once** (exit 1, 0 s): `argument '20000' is invalid. It must be 'auto', or at least
  100k (e.g. 500k, 200000, or 200 as shorthand)`. So probe 3(b) cannot use 20000; the smallest value is 100000
  (`--autocompact 100000` was accepted by the parser, the call then stopped at the login). A copy therefore reaches the
  forced compaction only if its window is over 100 K, or by `/compact` (3a).
- `--help` of 2.1.337 lists: `--fork-session` ("create a new session ID instead of reusing the original", with
  `--resume`/`--continue`), `--permission-mode` choices `acceptEdits, auto, bypassPermissions, manual, dontAsk, plan`,
  `--setting-sources user,project,local`, `--settings <file-or-json>`, `--bare` (skips hooks, auto-memory, plugin sync,
  and more; but then only an API key or `apiKeyHelper` via `--settings` logs in, not the account login),
  `--no-session-persistence`, `--strict-mcp-config`, `--allowedTools`.
- Auto memory: the strings `autoMemoryEnabled` (10 hits) and `CLAUDE_CODE_DISABLE_AUTO_MEMORY` (7 hits) are in the
  program file. That shows both names exist; it does **not** show that either turns memory off for one process. Evidence
  by init line, memory file or the session's own answer: not obtained.

## Not tried (all need a logged-in process)

1. Donor, 3 turns by `--resume`; same id and same transcript appended: not tried.
2. Fork at a turn boundary: new id, first-call window, donor sha256 before/after, cache read at 1 min and 6 min: not tried.
3. Compaction of a copy, (a) `/compact` on a fork, (b) `--autocompact` (floor now known, 100000): not tried.
4. Unattended permissions, the init line (tools, MCP servers, plugins, slash commands, model): not tried.
5. Auto memory off by `--settings '{"autoMemoryEnabled": false}'` or `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1`: not tried.
6. A copy resumed after the work folder was replaced (robocopy /MIR): not tried.

## What unblocks it

One of: (a) the owner runs `claude auth login` once for the program at the path above (or `claude setup-token` and gives
the runner `CLAUDE_CODE_OAUTH_TOKEN`), which also settles how every stage-0 runner process will log in; or (b) the probes
are run from a session whose host can pass its login on. This is a fact the runner (unit R) rests on too: **every
trial process started outside the host session needs its own login.** The scripts are ready: `run.sh` needs only the login.

DONE
