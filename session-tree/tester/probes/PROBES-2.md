# Probes of the platform facts, second attempt (unit P, stage 0), 11 December 2026

Result: **all six probes ran after the 03:45 login. Copies work: new id, the donor's window and cache, donor untouched.**
Program `.../claude-code/2.1.337/898e4a1935ae/claude.exe`, model `claude-opus-5-5`, effort high, all in
`C:/ctt-runs/probe/` (set-up of the first attempt; `run.sh` gained one line: `KEEPENV="VAR=1"` re-exports a variable after the
strip, because the strip removes every `CLAUDE*` variable). Logs: `C:/ctt-runs/probe/logs/<label>.{jsonl,err,time}`. Figures come
from the transcripts (`~/.claude/projects/C--ctt-runs-probe-work/<id>.jsonl`, one line per message id, last record kept) and from
the result line's `model_usage_since_last_result`. "window" = input + cache_creation + cache_read of one call.
`claude auth status`: loggedIn true, claude.ai, max_20x.

Wall time of every call (rc=0 for all): d1 10 s, d2 7, d3 6, f1 4, f2 5, f3 4, c1 6 (invalid, see 3a), c2 19, c3 5, a1 17,
p4a 15, p4b 11, i1 4, i2 3, i3 3, m0 3, m1 3, m2 3, p6a 9, p6b 7. Wall times are on the `.time` files.

## 1. Donor

Commands: `run.sh d1 work --permission-mode acceptEdits "Read data1.txt and data2.txt completely ..."`; then
`run.sh d2 work --permission-mode acceptEdits --resume <id> "Read data3.txt lines 1 to 250 ..."`; then `d3` (a one-sentence question).
Donor id `f5e3f0e1-e35f-4d74-93af-198aa22cafb2`.
- **`-p --resume <id>` keeps the same id (`session_id` in every stream line of d2 and d3 is the donor's) and appends to the same
  transcript**: 64 lines after d1, 93 after d2, 106 after d3.
- Calls (in/cache_creation/cache_read/out, window): d1: 2/18478/17588/131 (36068); 2/45544/36066/294 (81612); 2/17156/81610/84
  (98768). d2: 2/4004/98766/111 (102772); 2/9090/102770/53 (111862). d3: 4/77/111860/125 (**111941**, the donor's last window).
- Cache creation is 1-hour class (`cacheCreationEphemeral1hInputTokens`).
- sha256 of the donor transcript after d3: `43807c9d6b78...b697b021e` (full: 43807c9d6b78cf186e0f05ae3581d0b45fa62ec10396409753fd9f52697b021e).

## 2. Copy at a turn boundary

Command: `run.sh f1 work --permission-mode acceptEdits --resume <donor> --fork-session "<question>"`.
- **New id** each time (f1 `f9bc2eed-...`, f2 `98db0a23-...`, f3 `4cecb799-...`, a1 `09ab95ab-...`). The copy's transcript carries a
  `derived-from` line: `{"id":"<donor id>","via":"fork"}`, and holds all of the donor's message records again (63 lines for f1).
- **First call carries the donor's window**: f1 first call 4/153/111937/33 (window 112094; donor last 111941).
- **Donor transcript byte-identical**: sha256 equal before f1 and after f1, after f2, after f3, after a1 (same
  43807c9d...). The copy's cache hit is read-only for the donor.
- **Cache read at once (4 s after the donor's last call)**: cache_read 111937, cache_creation 153 (f1).
- **Second fork 6 min 19 s after the donor's last call (6 min 14 s after f1's call)**: f2 4/0/112090/33: cache_read 112090,
  cache_creation 0. The 1-hour cache class held. Not tried: past one hour; a fork 6 min after the donor's call with no
  intermediate fork (f1 had touched the cache 6 min before).
- Cost of a copy's step: the whole window is read from cache (0.1 price class), with 0 to 153 tokens created.

## 3. Compaction of a copy

(a) **`-p "/compact" --resume <fork>`**. First try (c1, on f2) was a fault of mine: Git Bash rewrote `/compact` to
`C:/Program Files/Git/compact`, the model answered about a path, no compaction (6 s, 4/50/112090/226). Run again, as T-19 asks,
with `MSYS_NO_PATHCONV=1` (**the runner must set it, or start the program from a path-safe launcher**), on a fresh fork f3:
- f3 itself: 2/37/112090/40 (window 112129), 4 s.
- `/compact` call c2 (19 s): stream shows `compact_boundary` `{"trigger":"manual","pre_tokens":112169,"post_tokens":13113,
  "cumulative_dropped_tokens":99056,"duration_ms":16595}`; the transcript has the summary as a user message ("This session is
  being continued from a previous conversation...") and "Compacted". **Cost of the compaction itself**: in 2160, cache_read
  112127, cache_creation 40, out 1863.
- **Next call after it (c3, 5 s)**: 2/20847/19630/149 = **window 40479** (system prompt and tools about 20 K sit outside
  post_tokens 13113; the compaction's cache was not reused: 20847 created).
- Donor sha unchanged.

(b) **`--autocompact 100000` on a fork** (a1, `--resume <donor> --fork-session --autocompact 100000 "<question>"`, window 112 K
> 100 K): compaction ran **before the call**, `compact_boundary` `{"trigger":"auto","pre_tokens":112156,"post_tokens":13026,
"duration_ms":12625}`, wall 17 s. Totals of the process: in 2162, cache_read 131567, cache_creation 19948, out 1612. Minus the
step's own call (2/19821/19630/129, **window 39453**) the compaction call was about in 2160, cache_read 111937, cache_creation
127, out 1483. Donor sha unchanged. The step's answer was right ("token1347").
Not tried: `--autocompact` at a window below 100 K (the parser refuses below 100K, from attempt 1).

## 4. Unattended work and the init line

- `--permission-mode acceptEdits` alone (p4a): file written, but **`node hello.mjs` and `git add/commit` were denied**
  (permission_denials lists two PowerShell calls). In this program the shell tool is **PowerShell** (the tool list has both
  Bash and PowerShell; the model used PowerShell).
- **`--permission-mode acceptEdits --allowedTools "Bash" "PowerShell" "Edit" "Write"` (p4b)**: wrote the file, ran node, committed
  (commit `436955f add hello`), `permission_denials` empty, 11 s. Place `--` before the prompt, because `--allowedTools` takes
  several values. I reset the work folder to `4cdc837` afterwards. Not tried: `bypassPermissions`, `dontAsk`.
- **Init line** (`type system, subtype init`; plain = i1, `--strict-mcp-config --setting-sources user` = i2, and
  `--strict-mcp-config --setting-sources project` = i3), cwd `C:\ctt-runs\probe\work`, model claude-opus-5-5, permissionMode
  default, apiKeySource none, version 2.1.337, `memory_paths.auto` set:
  | | tools | mcp_servers | skills | slash commands | agents | plugins | SessionStart hooks |
  | i1 plain | 3836 chars of names, incl. mcp__claude_ai_* (Atlassian ...) | plugin and connector servers (needs-auth/failed) | 77 | 114 | 13 | 10 | 1 |
  | i2 strict, user | 28 | 0 | 77 | 114 | 13 | 10 (onrecord, engineering, product-management, data, cowork-plugin-management, 5 cc-plugin-*) | 1 |
  | i3 strict, project | 28 | 0 | 20 | 56 | 6 | 5 (the cc-plugin-* only) | 0 |
  The 28 tools of i2/i3: Task, Bash, CronCreate/Delete/List, DesignSync, Edit, EnterWorktree, ExitWorktree, Glob, Grep, ListAgents,
  McpTaskCheck, Monitor, NotebookEdit, PowerShell, PushNotification, Read, RemoteTrigger, ReportFindings, ScheduleWakeup,
  SendMessage, Skill, TaskStop, ToolSearch, WebSearch, Workflow, Write.
  Per-call effect (i1 vs i3, "say ok"): cache creation 18971 vs 4509 (cache_read 19630 in both): the user-scope load costs about
  14 K tokens of window on every fresh session.
- **Are the user settings read? Yes, by evidence**: `--setting-sources user` loads 77 skills, 10 plugins and a SessionStart hook,
  `project` loads 20, 5 and none. `strict-mcp-config` empties the MCP list and drops the connector tools. For a clean manifest the
  one that names least is `--strict-mcp-config --setting-sources project` (with `--settings` for what is wanted).
  **Not shown**: that `modelSettings.claude-opus-5-5.autoCompactWindow = 400000` is applied (every result line says
  `contextWindow 1000000`; no process ran near 400 K).

## 5. Auto memory

Question put to the session (m0, m1, m2, all `--setting-sources project`): "Does your system prompt contain a section about a
persistent file-based memory directory? YES/NO and the path".
- Default (m0): init has `memory_paths.auto = C:\Users\User\.claude\projects\C--ctt-runs-probe-work\memory\`; answer YES with that path.
- **`--settings '{"autoMemoryEnabled": false}'` (m1): `memory_paths` absent from init; answer NO. Off.** (cache creation 6380 in
  the call, against 5134, a different prefix.)
- **`CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` (m2)**: the first run (via `run.sh` without `KEEPENV`) had the variable stripped by the
  runner's `CLAUDE*` strip, so it showed YES; invalid. Run again with `KEEPENV=CLAUDE_CODE_DISABLE_AUTO_MEMORY=1`: `memory_paths`
  absent, answer NO. **Off.** Both are evidence by init line plus the session's own answer. Not tried: a memory file written or
  not under a task that would write one. Note: the runner's own strip of `CLAUDE*` variables must not remove this variable.

## 6. A copy resumed after the work folder was replaced

f1 (a copy) resumed (p6a): wrote `note.txt` and changed line 1 of `data4.txt` (the folder showed both). Then
`cp -a work snap` (made before p6a) was restored with `robocopy snap work /MIR` (rc 3 = extra file removed, files copied; note.txt
gone, data4 line 1 back to the original). Resumed by id again (p6b, 7 s): **it ran, kept the same id and cwd, and by tool calls
saw the restored files** (no note.txt, data4 line 1 original; it guessed a git reset because `.git/ORIG_HEAD` was there).
Not tried: restoring while no process is running AND with the copy's own earlier reads in the window (a past read of a file that
the restore changed stays in the window as it was; the model was told to use a tool to look).

## What was not tried, in one place

`bypassPermissions`/`dontAsk`; fork older than 1 hour; autoCompactWindow of 400000 applied; memory file written; a donor above
120 K; parallel forks of one donor at the same moment (f1/f2/f3/a1 were one after the other); the effect of a hook in the user's
settings on the copy; a fork of a fork. The first-attempt facts (the `--autocompact` floor 100000, flag list) stand.

DONE
