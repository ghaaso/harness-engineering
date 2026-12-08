# F3: where the Hooks row comes from (read only; 2026-12-08)

Code read: the landing copy `C:/rust-work/units/_landing/docs/program/monitor/round9/rust/` (RL below). Data: `data.json` of port 7461, saved in the scratch area.

## 1. The cause
The row is tied to no session and no project. `picture/src/layout/wall.rs:486-495` pushes all ten boxes from the fixed table `GROUPS` (wall.rs:26-52) whenever the level is All, Hooks or Session, whatever sessions are on show. Names, files and the log folder are this repository's: the ten parts come from `monitor/build/round3/harness-parts.json` (embedded, `reader/src/embedded.rs:10`; group "Hooks", path `<repo>/.claude/hooks/<name>.mjs`), the logs from `<repo>/.claude/logs/*.jsonl`. A session of Cure_Found (its folder `C:\Users\User\OneDrive\Documents\Cure_Found` has no `.claude` at all) gets the same ten boxes, each "not fired today" or "quiet now" (wall.rs:888, 896). Nothing reads what hooks the session's own project sets up. His question's answer: yes, the page misleads; those hooks are not set up there.

## 2. What rests on this repository's set-up (RL paths)
Reader crate:
- `reader/src/snapshot.rs:47-58` `HOOKS`: ten names, the only logs read.
- `snapshot.rs:61-72` `HOOK_STEP`: each hook mapped to a map place (C.0, C.1, E.2 ...).
- `snapshot.rs:699-705` `read_hook_logs_of`: `<sources.repo>/<claude folder>/logs/<name>.jsonl`, one repository only; "installed" = first `t` in the log (install time guessed from the log).
- `snapshot.rs:742` `log_labels` loops `HOOKS`; `snapshot.rs:864-876, 903-907` use `hooks_on` and the name "tier-hook" (marks `noton`, `unchecked`).
- `snapshot.rs:134-147` `hooks_in_settings`: reads only `<session cwd>/.claude/settings.json`, names by regex.
- `embedded.rs:152` regex `hooks/([a-z-]+)\.mjs` (a hook is a `.mjs` under `hooks/`); used at `transcript.rs:944` (which hook denied a call) and `snapshot.rs:141`. Test at `embedded.rs:250` names `record-guard`.
- `hooks.rs:24-25` special case `window-ceiling`; `hooks.rs:57-` and `lib.rs:142` read every `*.jsonl` of ONE folder (`args.logs`).
- `convert.rs:510-512, 579-581`: marks `window` and `unchecked` forced to `hook:window-ceiling`, `hook:tier-hook`.
Server crate:
- `server/src/app.rs:13-14, 125-137`: repo default five folders above the front folder, logs `<repo>/.claude/logs`; `app.rs:205-240` else the newest session's repo.
- `server/src/guard.rs:41` `HOOK_SCRIPT_EXT = "mjs"`; `guard.rs:438-439, 508` `/fail` takes `hook:<name>`, reads `<logs>/<name>.jsonl`, finds transcript errors by the text `hooks/<name>.mjs`.
- `server/src/tail.rs:1, 199-235`: live tail of `<logs>/*.jsonl`, part `hook:<file stem>`.
Picture crate:
- `wall.rs:26-52` the ten ids and five group words: "when a session starts" (library-start); "the session's window" (window-ceiling); "when a helper starts" (tier, plan, count, fan-out, creep); "writes to the record" (record-guard, journal-watch); "what reaches you" (owner-report). `wall.rs:723` heading "Hooks"; `wall.rs:888/896` "not fired today"/"quiet now". `layout/mod.rs:1040` test sums the group sizes; `layout/helpers.rs:2` comment; `lines.rs:1383` and `cards.rs:1606` fixtures naming "Tier hook", "Owner report".
- `layout/parts.rs:25`, `shapes.rs:357`: `group == "Hooks"` means a hook with a file.
Glue crate: `glue/src/lib.rs:1243-1250` fixture marks `hook:window-ceiling` passed and every `hook:` part fired.
Page: `front/index.html` lines 297, 311, 331, 453-456, 645-683, 785-798 test `'hook:'` prefix and `group === 'Hooks'`; line 241 holds the 18-24 Nov replay parts (same ten hooks); line 323 `TOOL_EXTRA` links by hook id with paths of this repository's hook folder.
Seen in data but with no box: events for `hook:migration-gate` (544), `hook:unit-gate` (24), `hook:design-gate` (177), from this repository's logs; no part, so dropped (data.json events).

## 3. How a box is tied to a session today
- Boxes: not tied (section 1). A line from a session to a box exists only where an event `{session, part:"hook:<n>", result}` exists, made from a log line whose `session` field starts with the session's 8 characters (`hooks.rs:14-22`). A session of another project has no such line, so it sees the whole row, empty.
- `hooks_on` (from the session's own cwd settings) exists but only makes the `noton` mark (snapshot.rs:864-876); it does not choose boxes. No settings file in cwd gives `None`, which `snapshot.rs:905` treats as "on".
- The session record in the data has no project, cwd or hooks field (keys: id, tag, name, starter, status, model, start, end, segs, waits, steps, plan, tokens, tokensTotal, owner, helpers, wrote); 32 sessions, none with `hooksOn`.

## 4. What the data holds
Top keys: generated, timeUnit, baseMs, live, madeMs, replayStart, replayEnd, parts, sessions, events, failures, owner, week, waiting, skipped, firstPage, statusTimes, scope. Hooks: 10 `parts` `{file, group:"Hooks", id, name}`; `events` 7051 (6831 with `hook:*` parts; `{t, ms, session, helper, part, result passed|refused|failed, n}`); `failures` 59 (`{id, session, part, kind, t, ms, from}`; one has part `hook:` with no name). `scope`: 80 project folders, 489 files, notRead empty. Hook-log folders read: ONE, `<repo>/.claude/logs` (here 15 entries: count-gate, creep-gate, design-gate, fanout-gate, library-start, migration-gate, owner-guard, owner-report, plan-gate, record-guard, tier-hook, unit-gate, window-ceiling jsonl, plus floor-gate and window-ceiling-state folders, builds-last-good.json). `tr-U3.md` line 9: not done: CLAUDE_CONFIG_DIR, other repositories' hook logs; "Hook logs ... rest on his set-up". `tr-U5.md`: one failure rule (`hooks::call_of`) done; page and glue side not done. Hooks named only from `.mjs` paths: `embedded.rs:152`.

## 5. Where Claude Code says which hooks a session has (files on this PC)
Shape of an entry, the same wherever it sits: `"hooks": { "<Event>": [ { "matcher": "<tool pattern, optional>", "hooks": [ { "type": "command", "command": "<line>" } ] } ] }`. Events seen here: SessionStart, PreToolUse, PostToolUse, UserPromptSubmit, Stop, SubagentStart, SubagentStop.

| Source | File | On this PC |
|---|---|---|
| user | `~/.claude/settings.json` (moved by `CLAUDE_CONFIG_DIR`; unset here) | keys permissions, enableWorkflows, extraKnownMarketplaces, modelSettings ...: no `hooks`; no user `settings.local.json` |
| project | `<project>/.claude/settings.json` | this repository: 7 events; e.g. PreToolUse, matcher `Agent\|Task\|SendMessage`, command `node "C:/.../hooks/plan-gate.mjs"` |
| project local | `<project>/.claude/settings.local.json` | none here |
| plugin | `~/.claude/plugins/cache/<market>/<plugin>/<ver>/hooks/hooks.json`; which are on: `~/.claude/plugins/installed_plugins.json` (scope, `projectPath`) | one plugin, relay-probe, scope project for `C:\rust-work\probe\relay`; its hooks.json holds `{"modules":["./register.mjs"]}`, not the entry shape |
| managed | `C:\ProgramData\ClaudeCode`, `C:\Program Files\ClaudeCode` | neither exists |

Per project, from files: this repository: 7 events with 26 entries (settings.json); Cure_Found: no `.claude` folder, user settings no hooks, no plugin tied to it, so none (confirmed).

What a transcript records (attachment records in `~/.claude/projects/<p>/<id>.jsonl`; counts from this repository's sessions): `hook_success` 2355 (hookName e.g. "SessionStart:startup", hookEvent, command, stdout), `hook_additional_context` 2399, `hook_blocking_error` 28 (`blockingError.command`, `blockingError.blockingError` text), `hook_non_blocking_error` 1 (command, exitCode, stderr), `hook_cancelled` 23. Each carries the command line, so hooks that fired or blocked can be shown with no log of this harness. A denied call: `toolDenialKind` with `permissionDecision.source == "hook"` (read at transcript.rs:936).

## 6. The repair (files, line guesses)
Data side:
- new `reader/src/settings_hooks.rs` (~150): per project (cwd of its sessions) read user settings (home or `CLAUDE_CONFIG_DIR`), project settings, local settings, enabled plugins' hooks files by `projectPath`, managed files; output entries `{event, matcher, command, name, source: user|project|local|plugin|managed, file}`, each known by its file.
- `reader/src/snapshot.rs` (~80): `HOOKS`/`HOOK_STEP` become optional labels, not the list of what exists; `project` and `hooksSet` per session; logs from the log folder of that project; fired hooks also from transcript attachments by `command`.
- `reader/src/model.rs`, `server/src/app.rs`, `glue/src/lib.rs` (~60): export per-project hooks; no default repository logs for another project.
- `embedded.rs:152`, `guard.rs:41,508`, `tail.rs` (~40): name a hook from its command, not only `hooks/<x>.mjs`.
Page side:
- `picture/src/layout/wall.rs` (~120): boxes from the data's per-project list, not `GROUPS`; group words from Claude Code's own event names (session start, before a tool, after a tool, turn end), not "writes to the record"; a project with none draws one plain line "No hooks are set up for this project" with how that is known; source shown (yours / this project).
- `layout/mod.rs`, `hits.rs`, fixtures, `index.html` lines above (~60): no `hook:` assumptions.
About 500 lines with fixtures.

## 7. Fail-first tests
1. A project with no hooks: its session draws no ten boxes; the row says plainly none are set up (today: ten boxes).
2. A project whose hooks have other names (`lint.sh`, `node guard.js`): boxes carry those names, grouped by event (today dropped by the `.mjs` regex and `HOOKS`).
3. A user-level hook in user settings, also through `CLAUDE_CONFIG_DIR`: shown under every project, marked as the user's (today never read).
4. A hook that fired only in the transcript (`hook_success`, no log): shown as fired.
5. This repository's hooks do not appear under another project's session.

## 8. Not established
- Plugin hook file shape (the one plugin here holds a modules file); hooks in skill or agent frontmatter; managed-settings shape (no file); merge order among sources.
- Whether the screenshot's row came from the `--repo` default or the newest-session rule (`app.rs:225-240`); the row is the same either way.
- The running program's `--repo` flag was not checked (its data holds this repository's events).
