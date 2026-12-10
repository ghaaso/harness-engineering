# Account P43: AI agent systems as built; X-297 (B16), part 2 of 2

Reader P43, step 2 of the kit's final-design round (brief `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`).
Field account beside it: `research-tree/build/units/kit-redo/FIELD-KIT-agents.md` (holds nothing on B16; searched for
B16, plugin, mods, hook, Claude Code: no entry on these pages). Everything below is new to that account.

Packet: X-297, key B16, "Claude Code extension documentation, 15 pages", directory
`research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/` (markdown pages, no separate plain copy; the `.md`
files are the plain copies and the line numbers below are theirs). The 15 files total 7,391 lines; taken in name order,
part 2 is lines 3,696 to 7,391 of that sequence: `plugins_mods_api.md` from its line 283 to the end, and the eight
files after it whole. (Read from line 271 of `plugins_mods_api.md`, the head of the section line 283 falls in.)
The texts are product documentation: they state rules of a system, with version numbers and limits, not measurements.

| id | key | file | lines in plain copy | lines read | entries |
| :- | :- | :- | -: | :- | -: |
| X-297 | B16 | plugins_mods_api.md | 472 | 271-472 (part 2 starts at 283) | 8 (P43-1 to 8) |
| X-297 | B16 | plugins_mods_create.md | 378 | 1-378 | 8 (P43-9 to 16) |
| X-297 | B16 | plugins_mods_events.md | 501 | 1-501 | 12 (P43-17 to 28) |
| X-297 | B16 | plugins_mods_interface.md | 1400 | 1-1400 | 11 (P43-29 to 39) |
| X-297 | B16 | plugins_mods_overview.md | 264 | 1-264 | 5 (P43-40 to 44) |
| X-297 | B16 | plugins_mods_reference.md | 238 | 1-238 | 8 (P43-45 to 52) |
| X-297 | B16 | plugins_mods_test.md | 434 | 1-434 | 5 (P43-53 to 57) |
| X-297 | B16 | plugins_overview.md | 127 | 1-127 | 4 (P43-58 to 61) |
| X-297 | B16 | plugins_security.md | 164 | 1-164 | 5 (P43-62 to 66) |
| | | total, part 2 | 3,696 | 3,696 (plus 12 lines of overlap, 271-282) | 66 |

---

## Text: plugins_mods_api.md ("Use the mods API"), lines 271 to 472

## P43-1. Calls refused after the user interrupts a turn, retried only by the mod itself (X-297 B16)
- What it is: when the user stops a running turn (Esc or Stop), "calls that start new work in the session are refused
  until the user's next input". Nothing retries them: "Calls stay refused until the user's next input, and nothing
  queues or repeats them for you." The mod keeps the refused call's arguments and makes it again from a
  `turn.complete` hook.
- Law: a call whose result or error contains `the session was stopped and nobody has sent input since` (refused) or
  `was removed from the queue before it ran` (dropped) is kept for retry; any other result or error "isn't retried"
  (lines 281-305). The pending value is emptied before the retry "so that a second run of this hook doesn't submit the
  same text" (lines 310-312); the retry is not awaited, because "the hook would stay open until the new turn starts"
  (line 313). `turn.complete` "can fire for the interrupted turn itself and for a subagent's turn, and calls made then
  are refused again"; the text is kept for a later `turn.complete` (line 320).
- Sizes: requires Claude Code v2.1.304 or later, apart from `$.prompt.submit` and `$.command.run` (line 275).
- Conditions: holds from an interruption until the user's next input, "such as a message at the prompt" (line 273).
  Validation refuses `$` passed to a function declared inside `register`, so the retry function sits above it (line 286).
- Cannot do: does not queue or repeat a refused call (line 279).
- Depends on: P43-2 (the refusal strings), the `turn.complete` event (events page).
- Place: plugins_mods_api.md, "Calls and background work after the user interrupts a turn" and "Retry a refused or
  dropped call", lines 271-322.

## P43-2. A refused call returns a reason instead of acting, per kind of call (X-297 B16)
- What it is: each kind of call refused after an interruption gives a set result carrying the reason, and starts
  nothing.
- Law: table, lines 328-335: `$.prompt.submit` resolves `{ drop: '<reason>' }` and queues no prompt; `$.command.run`
  rejects with an error ending in the reason; `$.agent.spawn` resolves `{ deny: '<reason>' }` and starts no subagent;
  `$.session.send` to a finished subagent resolves `{ isDelivered: false, reason: 'Agent "<id>" was not resumed:
  <reason>.' }` ("A subagent that's still running receives the message"); to an agent-team teammate, `'Teammate
  "<name>" was not messaged: <reason>.'`; `$.tool.call` of Bash with `run_in_background: true`, Monitor or CronCreate
  resolves `{ deny: '<tool> was not run: it starts background work, a schedule or a goal, and <reason>' }`.
- Sizes: none stated.
- Conditions: in an interactive session the user can see a `type a message to continue` toast for the refused
  `$.session.send` or `$.tool.call` (line 337).
- Cannot do: none stated.
- Depends on: P43-1.
- Place: plugins_mods_api.md, "What refused calls return", lines 324-337.

## P43-3. Work already started when a turn is stopped: dropped, held, or kept running unseen (X-297 B16)
- What it is: after the user stops a turn, "some work your mod had already started is dropped and some waits for the
  user's next input" (line 341).
- Law: table, lines 343-351. Queued prompt from `$.prompt.submit`: dropped, resolves `{ drop: 'the prompt was removed
  from the queue before it ran' }`. Queued command: dropped, rejects. One-time scheduled job (CronCreate) due before
  the next input: "Starts no turn then, and runs after that input". Recurring job due then: "Starts no turn then. The
  job loses that run and keeps its schedule." Events from a monitor the mod started: "The monitor keeps running, and
  Claude Code drops the events the monitor raises while running" ("Nothing can be done"). A resumed subagent that
  finishes then: "Its finish notice waits, and reaches the conversation after that input". A foreground Bash or
  PowerShell command that reaches its timeout then: "Stopped at its timeout instead of moving to the background",
  resolves with `isError`, output line `Ended instead of moving to the background: plugins' input is held, by a Stop or
  by the host's limits.`
- Sizes: none stated.
- Conditions: from the stop until the user's next input.
- Cannot do: monitor events raised in that interval are lost ("Nothing can be done", line 349).
- Depends on: P43-1.
- Place: plugins_mods_api.md, "Work your mod started before the interruption", lines 339-351.

## P43-4. Calls refused in non-interactive runs by the run's turn, spend and input limits (X-297 B16)
- What it is: in a `claude -p` run or an Agent SDK session the run refuses a mod's call, with a reason, when a limit of
  the run is reached.
- Law: four reasons, lines 359-362. `the run reached its --max-turns limit`: "turns from your mod's prompts and from
  subagents it spawns count toward `--max-turns`"; "If the run takes another prompt from the user or the SDK
  application, the turn count resets and the run accepts calls again." `the run is past its --max-budget-usd limit`:
  "The limit applies to the run's total cost so far. That total keeps adding up when the run takes another prompt, so a
  retry returns the same reason." `the host has ended its input`: "The run is ending and takes no more input, so a retry
  returns the same reason." `the session was stopped and nobody has sent input since`: interrupted, e.g. by the SDK's
  `interrupt()`; retry as P43-1.
- Sizes: none stated.
- Conditions: turn count resets on a new prompt; the spend total does not.
- Cannot do: a refused call under the spend or input limit cannot succeed by retry (lines 360-361).
- Depends on: P43-1, P43-2.
- Place: plugins_mods_api.md, "Calls refused in `claude -p` runs and Agent SDK sessions", lines 353-362.

## P43-5. A self-prompting run that never ends, bounded only by a turn or spend limit (X-297 B16)
- What it is: "If your mod submits a prompt at the end of every turn, each prompt starts another turn. Without
  `--max-turns` or `--max-budget-usd`, a `claude -p` run that loads the mod goes on until you stop it yourself" (line
  366). With a limit, "the mod's next prompt is refused instead of starting a turn, and the run ends" (line 374).
- Law: none stated beyond the above.
- Sizes: example `--max-turns 5` (line 371). Prompts refused at the limit from v2.1.299; subagent turns count toward
  `--max-turns` from v2.1.304 (line 376).
- Conditions: on versions earlier than those, the run can go past the limit (line 376).
- Cannot do: none stated.
- Depends on: P43-4.
- Place: plugins_mods_api.md, "A `claude -p` run with your mod never exits", lines 364-376.

## P43-6. Plain-text messages between sessions, subagents and teammates, observable at send and receive (X-297 B16)
- What it is: a mod sends a plain-text message with `$.session.send({ to, text })`, "the same delivery the SendMessage
  tool makes", to another session (`{ sessionId }`), a subagent or teammate (`{ agentId }` from `$.agent.list()`), or
  back to a sender's address. Two events let a mod watch traffic: `session.receive` ("before Claude reads it"; return
  `{ consumed: reason }` to keep it from Claude) and `session.send` (`e.origin.kind` `model` or `plugin`).
- Law: "The call resolves once the message is queued, with `{ isDelivered: true }`"; otherwise `{ isDelivered: false,
  reason }` (line 388). Origin kinds on receive: `peer`, `peer-send-message`, `task-notification`, `scheduled-trigger`
  (line 409). A session set to refuse inbound messages refuses "before `session.receive` fires, so a hook never sees
  it"; a message held for approval "reaches the hook first" (line 412). "The hook's `next(e)` rejects when the message
  isn't delivered" (line 412).
- Sizes: none stated.
- Conditions: "The sender's name on a received message is whatever the sender wrote, so don't base a decision on it"
  (line 414).
- Cannot do: does not authenticate the sender's name (line 414).
- Depends on: none in this text.
- Place: plugins_mods_api.md, "Send and receive messages between sessions", lines 378-414.

## P43-7. All file, process and network access goes through the API, and every such call is itself an event (X-297 B16)
- What it is: the hooks module "has no Node.js APIs, no timer globals such as `setTimeout`, and no network or file
  access of its own"; a mod reaches files, processes and network only through namespaces `$.fs`, `$.process`, `$.http`,
  `$.store`, `$.env`, `$.settings`, `$.session`, `$.mcp`, `$.wasm`, "with the same permissions as the user" (line 418).
  "Every one of these calls is itself an event ... A mod earlier in the chain can observe, rewrite, or refuse your call,
  which is how an organization restricts what mods reach" (line 439).
- Law: `$.process.run` "takes an argument list and uses no shell", resolves `{ exitCode, stdout, stderr }` whatever the
  exit code, rejects if the program cannot start or is still running at the timeout (line 436). `$.fs.list` "isn't
  recursive" (line 435). Relative paths resolve against the working directory "of the session, or of the subagent whose
  event the hook is handling" (line 434). On a cross-origin redirect `$.http.fetch` keeps only `accept`,
  `accept-language`, `content-type`, `user-agent` (line 437). A refusal of `$.process.spawn` after output or exit:
  "nothing the command did is undone"; message ends `$.process.spawn started, and a plugin withheld its result:` (mod had
  not read output to the end; command stopped if running) or `... ran, and a plugin withheld its result:` (lines
  441-444). `$.session.usage()` "returns context window use and plan limits" (line 428).
- Sizes: `$.process.run` timeout "30 seconds by default" (line 436); up to five redirects (line 437); `$.wasm.compile`
  file "up to 64 MiB", v2.1.326 or later (line 430); `$.process.open` v2.1.336 or later (line 423).
- Conditions: `$.env` and `$.wasm` paths written as string literals (lines 426, 430).
- Cannot do: a refusal after the fact does not undo the command's effects (line 441).
- Depends on: the chain order of mods (P43-27), P43-48.
- Place: plugins_mods_api.md, "Reach files, processes, and the network", lines 416-444.

## P43-8. Settings merged from five sources by precedence, readable whole, per source or per key (X-297 B16)
- What it is: `$.settings.read()` gives "one object that holds the settings from all sources in use, merged by
  precedence"; `{ source }` reads one source, `{ key }` one top-level key.
- Law: sources: `user` (`~/.claude/settings.json`), `project` (`.claude/settings.json`), `local`
  (`.claude/settings.local.json`), `flag` (`--settings` and the SDK's inline settings), `policy` (managed settings)
  (lines 459-463). Missing source gives `{}`; missing key gives `undefined` (lines 453-455). `key` is "the exact name of
  one top-level key, not a dotted path" (line 465).
- Sizes: `key` argument from v2.1.304 (line 465).
- Conditions: none stated.
- Cannot do: no dotted paths into nested objects (line 465).
- Depends on: none in this text.
- Place: plugins_mods_api.md, "Read all settings, one source, or one key", lines 446-465.

## Text: plugins_mods_create.md ("Create a mod"), lines 1 to 378

## P43-9. A mod: one entry module whose hooks sit in a chain and observe, answer or rewrite each event (X-297 B16)
- What it is: "A mod is a Claude Code plugin with an entry file, called the hooks module: a JavaScript or TypeScript
  file whose functions Claude Code calls when events happen" (line 9). The `modules` key of `hooks/hooks.json` "gives the
  path to your code, and having it is what makes the plugin a mod" (line 128). On load Claude Code calls the exported
  `register` once and passes it `on`; "Each call to `on` registers an event handler, called a hook" (line 141).
- Law: every hook gets three arguments: `$` (the mods API), `e` (the event's input "as plain data"), `next` ("passes the
  event on to the other mods and then to Claude Code's own behavior, and returns the result") (lines 236-238). Three
  ways to handle an event (lines 242-244): Observe (do something, return `next(e)`), Answer (return its own result,
  "never calls `next`"), Rewrite (call `next` with a changed copy of `e`). A second argument to `on` is a filter, "a
  matcher", so a hook runs only for matching events (line 243).
- Sizes: Claude Code v2.1.287 or later (line 18). No Node.js, bundler or build step: `.js` and `.ts` loaded directly
  (line 12).
- Conditions: `session.start` runs before the first prompt "and again each time the mod reloads" (line 187).
- Cannot do: none stated.
- Depends on: P43-10 (reload).
- Place: plugins_mods_create.md, intro, "Write a mod yourself" steps 3-4, "How the example mod works", lines 9-12,
  126-192, 232-246.

## P43-10. Hot reload at the end of each turn that changes the code, which restarts the module's state (X-297 B16)
- What it is: with hot reloading on, "the mods in the session's mods folder load when the turn ends, and reload at the
  end of each turn that changes their code" (line 40). "Each reload runs `register` again, so `calls` resets to `0`"
  (line 246). The transcript reports each reload with the hooks listed (line 230); a failed reload shows as a
  transcript line starting with the mod's name, which "Claude doesn't see ... unless you paste it" (line 51).
- Law: none stated beyond the above.
- Sizes: none stated.
- Conditions: the answer "lasts for the session, including after you resume it" (line 40). "Not now": nothing loads;
  the mods load next time that session starts (line 41). Hot reload during an interactive `--plugin-dir` session
  (line 246).
- Cannot do: module variables do not survive a reload ("To keep a value across reloads, see Keep state", line 246).
- Depends on: P43-9, P43-11.
- Place: plugins_mods_create.md, "Approve the mod", "Try the mod", steps 7, lines 34-51, 218-230, 246, 262.

## P43-11. Whether a mod the model wrote may load: decided by approval, permission mode, trust and policy (X-297 B16)
- What it is: Claude writes a mod into `~/.claude/dev-mods/<session id>/<name>/` (line 28); loading it needs a person's
  approval unless the mode skips it, and in some sessions it cannot load at all.
- Law: `default` and `acceptEdits`: each file needs approval because the mods folder "is a protected path" (line 32),
  then a hot-reload question (line 36). `auto` and `bypassPermissions`: hot reloading enabled "without asking", mods load
  when the turn ends (line 62). Resumed session: mods already in its folder "can load without asking" (line 64). Cannot
  load and not asked (lines 70-72): "Nobody is there to approve" (`dontAsk` mode, or the `claude -p` run that writes it
  in `default`/`acceptEdits`); untrusted workspace; mods disabled (`--safe-mode`, `--bare`, `disableAllHooks`, or managed
  settings). A `--plugin-dir` directory is also a protected path: each edit approved in `default`/`acceptEdits` (line
  260).
- Sizes: none stated.
- Conditions: as in the law.
- Cannot do: none stated.
- Depends on: P43-10.
- Place: plugins_mods_create.md, "Ask Claude for a mod", "Sessions that load a mod without asking", "Sessions where a
  mod Claude writes can't load", lines 20-72, 252-262.

## P43-12. A model-written mod lives only in its own session and is deleted with the session's folder (X-297 B16)
- What it is: "A mod Claude wrote loads only in the session that made it, and Claude Code deletes that session's mods
  folder once it's older than `cleanupPeriodDays`" (line 55). To keep it: copy the directory out and load with
  `claude --plugin-dir`, or add it to a marketplace (lines 55-58).
- Law: none stated.
- Sizes: none stated (the period is the setting `cleanupPeriodDays`).
- Conditions: none stated.
- Cannot do: does not carry to other sessions by itself.
- Depends on: P43-11.
- Place: plugins_mods_create.md, "Use the mod in other sessions", lines 53-58.

## P43-13. Static analysis of the module's source lists every hook and every call, and refuses forms it cannot follow (X-297 B16)
- What it is: `claude plugin validate` "checks the manifest and runs the same static analysis on the hooks module's
  source that Claude Code runs when it loads a mod", "without running your code or starting a session" (line 282). Its
  output lists `hooks:` (each event with its filter in braces) and `calls:` (every mods API method), plus `env reads:`,
  `env writes:`, `state reads:`, `state writes:`, and for each hook that can refuse an action a line such as `gating hook
  without .catch: tool.call` (lines 291-297).
- Law: "If an event you meant to handle is missing from the `hooks:` lines, Claude Code won't call that hook either"
  (line 299). Rules so analysis finds everything (lines 303-308): each API call written in full (`$.store.get(...)`); no
  assigning, destructuring or computed indexing of `$` (`const ui = $.ui` fails `$.ui is used as a value`); event name a
  string literal; no second `on` inside `register`; imports only from inside the plugin by relative path, the one bare
  import `claude-code`; top-level `import` declarations only, no dynamic `import()`; ES modules only. `$` may be passed
  to top-level functions of the hook's file and to `$.state`'s `read`/`update`, shown as `$.store.get (via loadNotes)`;
  not to a method or a function defined inside the hook (line 312); from v2.1.299 also to an imported `function`, not an
  imported arrow function (line 314).
- Sizes: v2.1.299 for imported functions (line 314).
- Conditions: none stated.
- Cannot do: "validation doesn't catch every typo": `tool.calls` fails with `"tool.calls" is not an event`, but `tol.call`
  "passes validation and the mod then doesn't load" (line 299).
- Depends on: P43-14 (types to check names against).
- Place: plugins_mods_create.md, "Check what Claude Code reads from your mod", "Pass `$` to your functions", lines
  280-314.

## P43-14. Type declarations written for the exact running version beside the mod (X-297 B16)
- What it is: on loading a mod from `--plugin-dir` interactively, or a mod Claude wrote, Claude Code writes TypeScript
  declarations into `.claude-plugin/types/` describing "the exact events, mods API methods, and elements in the Claude
  Code version you're running" (line 266).
- Law: files (lines 270-274): `claude-code/index.d.ts` (every event with input and result, every namespace and method,
  elements per surface); `claude-code-tools/index.d.ts` (built-in tools' inputs and results); `claude-code-mcp/index.d.ts`
  (session's MCP tool inputs, "updated when the mod hot-reloads with a server connected"); one `index.d.ts` per
  dependency plugin; `tsconfig.json`. Without a mod `tsconfig.json`, one is added that extends the generated one (line
  276).
- Sizes: none stated.
- Conditions: interactive `--plugin-dir` load or a Claude-written mod (line 266).
- Cannot do: none stated.
- Depends on: P43-9.
- Place: plugins_mods_create.md, "Get type definitions for your version", lines 264-278.

## P43-15. Offline tests that fire events at the hooks with stubbed answers (X-297 B16)
- What it is: `claude plugin test` runs a mod's tests "from your shell ... with no session, sign-in, or network. A test
  fires the events your hooks handle and checks what the hooks did" (line 318). In the example a test hook answers each
  `tool.call` "in Claude Code's place, so no tool runs" (line 326).
- Law: none stated.
- Sizes: example output: one test 22.87 ms, run 0.19 s, "timings that vary from run to run" (lines 345-353).
- Conditions: none stated.
- Cannot do: none stated here (the test page covers stubs of models, store, timers, drawings; line 356).
- Depends on: P43-9.
- Place: plugins_mods_create.md, "Test the mod", lines 316-356.

## P43-16. Distribution of a mod by audience, through the plugin channels (X-297 B16)
- What it is: "A mod is a plugin, so you version it in the manifest and people install and update it with the
  `/plugin` commands" (line 360). Audiences: a few people (directory or `.zip`), a team (own marketplace, registered in
  the repository's settings), the whole organization (administrator installs through managed settings), anyone (public
  marketplace or Anthropic's directory) (lines 362-365).
- Law: validation fails a `name` that "looks like one of Anthropic's own", e.g. starting `claude-` (line 367). Develop
  against the directory with `--plugin-dir`, "not against an installed copy" (line 369).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P43-13.
- Place: plugins_mods_create.md, "Share your mod", lines 358-369.

## Text: plugins_mods_events.md ("React to events with a mod"), lines 1 to 501

## P43-17. The handlers of one event form a middleware chain run before the action; acting before or after it (X-297 B16)
- What it is: "Claude Code fires an event at each point where it's about to act, such as when it runs a tool, submits a
  prompt, sends a request to the model, or starts or ends a session. Your hook runs before Claude Code acts" (line 9).
  "The handlers for an event form a middleware chain. `next(e)` calls the next handler, which is another mod's hook or,
  at the end of the chain, Claude Code's own behavior, and it resolves to the result" (line 15).
- Law: observe before: do the work, `return next(e)` (line 19); observe after: `const result = await next(e)`, work,
  `return result`; "Claude reads the same result either way" (lines 32-45). Rewrite: `next` with a modified copy (line
  49). Answer: return without `next`, which "short-circuits the chain, so later mods and Claude Code's own behavior don't
  run" (line 64); "Each event has its own result shape" (line 73).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P43-9 (same mechanism, the create page's account of it), P43-27 (order).
- Place: plugins_mods_events.md, "How a hook handles an event", lines 9-73.

## P43-18. Matchers and wildcards decide which events reach a hook (X-297 B16)
- What it is: a filter object passed as the second argument to `on`, "whose fields are compared with the event's, and
  the hook runs only when every field matches. A field can be a value, an array of allowed values, or a regular
  expression" (line 77).
- Law: event-name wildcards: `'classic.*'` matches every settings hook event; `'*'` matches most events, "but not the
  telemetry events, which take their own name and a `{ to: 'collector' }` filter" (line 92). "Register each event once
  per matcher": two `on('session.start')` without matcher fail the load (line 94). Other mods' drawings and controls:
  need `{ plugin: 'other-mod' }` or `{ plugin: '*' }`; without `plugin`, `ui.press`, `ui.input`, `ui.select`, `ui.focus`
  hooks do not run for other mods' controls and `ui.render` skips their panes and rows; a wildcard with no matcher still
  runs for every mod; "A wildcard with a matcher needs `plugin` too" (lines 98-100).
- Sizes: `{ plugin: '*' }` from v2.1.323; before it, a hook with no `plugin` ran for every mod and `{ plugin: '*' }` did
  not run (line 104).
- Conditions: as in the law.
- Cannot do: none stated.
- Depends on: P43-17.
- Place: plugins_mods_events.md, "Filter which events a hook handles", lines 75-104.

## P43-19. A tool-call hook refuses, changes, retries, answers or withholds each tool call (X-297 B16)
- What it is: `tool.call` fires "when Claude Code is about to run a tool, including calls a subagent makes and calls to
  MCP tools"; "When you call `next(e)`, Claude Code runs the permission check and then the tool" (line 112). A refusal
  `{ deny: ... }` without `next`: the command does not run, "no permission prompt appears", Claude reads the deny text as
  the tool's result, "so write it as an instruction Claude can act on" (line 128).
- Law: five actions (lines 150-153): change (changed arguments to `next`); retry ("call `next(e)` again. A hook that sees
  `isError` on the first result can run the tool a second time"); answer (return `{ result }` without `next`: "the
  result you return is all Claude learns about what happened"); withhold (`{ deny }` after `await next(e)`: "undoes
  nothing the tool did", reason follows `Bash ran, and a plugin withheld its result:`). A refused or failed call has
  `deny` or `isError` set (line 138). "Hooks in managed settings run before any mod's `tool.call` hook. When a managed
  hook blocks the call, no mod's `tool.call` hook runs for that call" (line 155).
- Sizes: none stated.
- Conditions: "If this hook throws or times out, Claude Code skips it and the command goes on as it would without the
  mod" unless a `.catch` handler is added (line 130).
- Cannot do: a withhold does not undo the tool's effects (line 153).
- Depends on: P43-17, P43-28.
- Place: plugins_mods_events.md, "Guard or change a tool call", lines 110-155.

## P43-20. A tool call held pending until the user answers, refusing by default (X-297 B16)
- What it is: "A `tool.call` hook can `await` before it calls `next` or returns, and the tool call stays pending until
  then" (line 159). `$.ui.ask` shows a question with numbered options and resolves to the label picked; the dialog adds a
  free-text row and **Chat about this** (line 159).
- Law: the example starts from `answer = 'Refuse'` "so a question nobody answers refuses the command" (line 170).
  Outcomes (lines 189-192): Run it: `next(e)`, "the usual permission check still runs after it"; Refuse: deny; typed
  text: compared with `Run it`, any other text refuses; nobody answers: `$.ui.ask` rejects on dismissal, on **Chat about
  this**, and in a `claude -p` run. "Keep the wait inside `$.ui.ask`, because that time doesn't count against the hook's
  time limit. Time spent awaiting a promise of your own does count" (line 194). A timed-out hook is skipped "so the held
  command would run"; to refuse, a `.catch` handler (line 196).
- Sizes: none stated (the limit is on the reference page).
- Conditions: the pattern given "misses other spellings such as `git push -f`" (line 161).
- Cannot do: a text pattern catches only the spellings it names (line 161).
- Depends on: P43-19, P43-28.
- Place: plugins_mods_events.md, "Hold a tool call until the user decides", lines 157-196.

## P43-21. The permission decision as an event, with its place in the order of checks (X-297 B16)
- What it is: `tool.check` is "the event where Claude Code makes that decision" whether a tool call may run (line 200).
  "For a fixed command or path, use a permission rule such as `Bash(npm test)`, which takes no code. Handle `tool.check`
  when the decision depends on what's true at that moment" (line 202).
- Law: return `{ decision: 'allow' }` or `{ decision: 'deny', reason }` to decide; or return `await next(e)`, which is
  Claude Code's own decision, `allow`, `ask` or `deny`; "No permission prompt appears while `next(e)` runs" (lines
  204-205). Fires "after the `PreToolUse` hooks run, and before the permission prompt, auto mode's classifier, or a
  `PermissionRequest` hook" (line 207). The example's deny holds "even when a rule allows `git push`" (line 224). Throw or
  timeout: the call gets the decision it would get without the mod (line 226). "In plan mode, for a call that isn't
  read-only, such as a file edit, your hook can tighten the decision `next(e)` returns but can't loosen it" (line 232).
- Sizes: none stated.
- Conditions: some permission rules and `PreToolUse` decisions cannot be replaced by a hook's `allow` (line 232, linked
  page not in packet).
- Cannot do: "The hook matches the text of the command, so treat it as a reminder for Claude. To block pushes to `main`
  for everyone, protect the branch on your Git host" (line 228).
- Depends on: P43-22, P43-27.
- Place: plugins_mods_events.md, "Approve or refuse a tool call before the user is asked", lines 198-232.

## P43-22. "Read-only" is the tool's own report about a call (X-297 B16)
- What it is: in `tool.check`, `e.isReadOnly` is `true` "when the tool reports the call as read-only. Otherwise the
  field is absent, not `false`" (line 236). Read, Grep, Glob, WebSearch report every call read-only; Bash when the command
  passes the built-in read-only command check; an MCP tool when the server sets `readOnlyHint` to `true` (lines
  238-241).
- Law: "The value is the tool's own report, so don't approve a call on this field alone. For example, WebFetch and Agent
  calls report as read-only, though WebFetch requests a URL and Agent starts a subagent that runs tools of its own" (line
  243). Matcher `isReadOnly: true` selects read-only calls; `isReadOnly: false` in a matcher means "your hook never runs"
  (lines 260-261).
- Sizes: v2.1.304 or later (line 236).
- Conditions: as in the law.
- Cannot do: the flag does not establish that a call has no effects (line 243).
- Depends on: P43-21.
- Place: plugins_mods_events.md, "Check whether a tool call is read-only", "Filter a `tool.check` hook by whether the
  call is read-only", lines 234-261.

## P43-23. A prompt rewritten, added to with text only the model reads, or stopped before it is sent (X-297 B16)
- What it is: `prompt.submit` hooks read `e.text` and return one of three (table, lines 267-271): rewrite
  (`next({ ...e, text })`, shown in transcript and history); add text only Claude reads after the prompt
  (`next({ ...e, context: [...(e.context ?? []), extraText] })`); stop (`{ drop: 'the reason' }`; the user gets the text
  back and sees `Prompt dropped by a hook:`, line 291).
- Law: exceptions that still go through (lines 295-297): a late drop after `next(e)` let it through makes the hook fail
  ("Decide whether to drop before you call `next`"); a hook that throws or times out before `next` is skipped; the hook
  does not run for the `/command` of a skill with `context: fork`. Command arguments are changed in `command.run`; a text
  rewrite should skip commands, when `e.command` is set (lines 301-303). Other events cover the rest of what the model
  reads: `prompt.section` (each system-prompt section), `prompt.context` (context sent with the first message),
  `skill.prompt` (a skill's text, with `e.pluginName`, `e.path`) (lines 307-309).
- Sizes: `e.command`, `e.pluginName`, `e.path` from v2.1.299 (lines 303, 309).
- Conditions: as in the law.
- Cannot do: none stated beyond the exceptions.
- Depends on: P43-17, P43-28.
- Place: plugins_mods_events.md, "Rewrite or add to a prompt" to "Change system prompt, context, or skill text", lines
  263-309.

## P43-24. A turn followed request by request: per-request token usage, rerouting a request to another model (X-297 B16)
- What it is: "A turn is everything Claude does in answer to one prompt" (line 313). Three events (table, lines
  315-319): `turn.start` (observe; `e.turnId`; `e.agentId` for a subagent); `turn.step` ("Claude Code is about to send one
  request to the model. A turn with tool calls has several"; read usage, "send it to a different model with
  `next({ ...e, model })`, or answer without calling the model"); `turn.complete` (`e.isAborted`, `e.reason` one of
  `answer`, `aborted`, `refusal`, `error`; `e.answer`, `e.durationMs`, `e.usage` "the turn's token totals"; in the main
  conversation `{ text }` shows a line under the answer).
- Law: `turn.step` hook is an async generator, "`yield* next(e)` forwards the response as it streams and evaluates to the
  finished result" (line 321). `result.usage` holds `input_tokens`, `output_tokens`, `cache_read_input_tokens`,
  `cache_creation_input_tokens` and the `model` that answered (line 339). "The hook runs for subagents' requests too, so
  check `e.agentId`" (line 339). `result.serverToolUses`: tool calls the API ran itself (e.g. advisor tool); "Claude Code
  doesn't run these calls, so no `tool.call` or `tool.check` hook fires for them" (line 341).
- Sizes: `e.agentId` on `turn.start` from v2.1.299 (line 317); `serverToolUses` from v2.1.290 (line 341); model aliases
  such as `haiku` resolved from v2.1.309, before which "an alias went out as written" (line 345).
- Conditions: as stated.
- Cannot do: hooks do not see server-run tool calls (line 341).
- Depends on: P43-17.
- Place: plugins_mods_events.md, "Follow a turn", "Send a request to a different model", lines 311-347.

## P43-25. Settings reads as an event: the layered sources shown, the merged result replaceable or refused (X-297 B16)
- What it is: a `settings.read` hook changes or refuses a mod's `$.settings.read` or Claude Code's own read; on Claude
  Code's own read it "first runs when Claude Code merges the session's settings, after the session's mods have loaded"
  and again "when settings or loaded plugins change" (line 354).
- Law: `e.layers`: one `{ source, settings }` per source in use, "lowest precedence first: `plugin`, `user`, `project`,
  `local`, `flag`, `policy`" (line 365); empty in `claude plugin test`. `next.origin` is `{ plugin: 'engine', tier:
  'core' }` on Claude Code's own read (line 374). Returns (lines 381-384): `{ value }` replaces each changed key's whole
  value "if yours fits the key's schema"; `{ deny: reason }` keeps the settings "as they were merged before any hook
  answered". "a key you leave out is unset" (line 386); a key read per source such as `env` cannot be changed this way
  (line 386). A value outside a key's schema: "that key alone keeps the value merged before any hook answered" (line
  412). `next(e)` resolves to a later hook's `{ value }` or `{ deny }` (lines 392-393).
- Sizes: own-read firing and `e.layers` from v2.1.304 (line 359).
- Conditions: where the built-in guard loads, it "can skip this hook in a mod you install or load with `--plugin-dir`";
  the log shows `settings.read bypassed by cc-plugin-sec-default` (line 358).
- Cannot do: no effect on keys read per source (line 386).
- Depends on: P43-8, P43-27.
- Place: plugins_mods_events.md, "Change or refuse a settings read" and its subsections, lines 349-412.

## P43-26. The older settings-file hook events reachable from a mod under a prefix (X-297 B16)
- What it is: a settings hook event is handled with the `classic.` prefix, e.g. `classic.Stop` (line 416). On
  `classic.PreToolUse`, `e` "describes only the tool call"; on other events `e` "has the fields their settings hooks read
  from stdin" (line 418). Returning `next(e)` lets the settings-file hooks still run (line 426).
- Law: none stated beyond the above.
- Sizes: none stated.
- Conditions: "Where the built-in guard loads, a hook on these events in a mod you install doesn't run" (line 416).
- Cannot do: as in the condition.
- Depends on: P43-17.
- Place: plugins_mods_events.md, "Handle the settings hook events", lines 414-431.

## P43-27. Order of the chain fixed by where each mod comes from; the first is outermost (X-297 B16)
- What it is: "The first mod is outermost: it sees the event before the others and the result after them, and it
  decides whether the others run at all. A later mod can't stop an earlier one from seeing an event" (line 439).
- Law: order (lines 443-446): (1) the built-in guard `sec-default@builtin` where it loads, mods in `prependPlugins`, then
  other mods that count as the organization's and are not in `appendPlugins`; (2) mods you install; (3) mods in
  `appendPlugins`; (4) other built-in mods. "Among the mods you install, a mod runs before the mods it lists under
  `dependencies`. Within one module, hooks run in the order `register` called `on`" (line 448). Settings `PreToolUse`
  hooks (lines 454-455): from managed settings, before the first mod's `tool.call` hook (a block stops all mod hooks);
  from every other settings file and from plugins' `hooks/hooks.json`, "after the last mod calls `next`, as part of
  Claude Code's own behavior"; a mod that answers without `next` keeps them from running. `tool.check` fires after the
  `PreToolUse` hooks (line 457).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: a later mod cannot hide an event from an earlier one (line 439).
- Depends on: P43-17.
- Place: plugins_mods_events.md, "Run alongside other mods", "The order mods run in", "Where settings hooks run in the
  order", lines 433-457.

## P43-28. A failed hook fails open unless a catch handler makes it fail closed (X-297 B16)
- What it is: "A hook that fails doesn't break the session". With no `.catch`, a hook that "throws, times out, or returns
  a result of the wrong shape": before `next`, "Claude Code skips it, and the next handler runs in its place"; after
  `next` resolved, "that result stands, and nothing runs a second time" (lines 461-464). One line names the mod, event
  and reason, e.g. `my-mod: tool.call hook skipped: threw Error: boom` (line 466). A `ui.render` tree that does not
  validate counts as the wrong shape (line 466).
- Law: `.catch` on the registration that `on` returns answers in the hook's place; `next.called` tells whether the hook
  had called `next`; `next.error.kind` gives `'throw'` or `'timeout'` (lines 468-477). Before `next`: the deny stands and
  the command does not run; after `next`: the handler's `next(e)` "resolves to the result that `guard`'s call produced
  without running the command again" (lines 482-483). Refusal shapes per event: `{ drop }` for `prompt.submit`,
  `{ deny }` for `config.set`; at `tool.check` and `plugin.register` a refusal after `next` "still holds"
  (`{ decision: 'deny', reason }`; `{ refuse }`) (lines 487-492). At `tool.call` a deny after `next` withholds the result
  (line 494).
- Sizes: the handler has "a shorter time limit of its own" (line 485; figures on the reference page). `plugin.register`
  refusal keeps the whole plugin out from v2.1.326 (line 492).
- Conditions: "If the handler itself throws or times out, Claude Code skips the hook as if it had no handler" and the
  command goes on (line 485).
- Cannot do: as in the condition: a failing handler reopens the path.
- Depends on: P43-17, P43-27.
- Place: plugins_mods_events.md, "Handle a hook that fails", lines 459-494.

## Text: plugins_mods_interface.md ("Draw in the interface with a mod"), lines 1 to 1400

## P43-29. Drawing on request: each render site asks the hooks what to draw, rebuilt from state every time (X-297 B16)
- What it is: "Each place a mod can draw is called a render site ... Claude Code fires the `ui.render` event each time
  it's about to draw a render site, and your hook for that event returns what to draw there" (line 9). Opening a pane
  "only tells Claude Code the pane exists. Opening a pane draws nothing by itself" (line 163). The hook "builds it again
  from `tab` and `count` each time it runs" (line 164).
- Law: "Every interactive drawing uses that render cycle: a callback changes state, and the hook renders again from the
  new state" (line 166). In the hook, `e.component` names the site, `e.surface` the app, `e.props` the site's data,
  `e.requestId` the pane's id (line 180). At built-in sites, `next(e)` returns a reference `{ type: 'engine', ref }` to
  Claude Code's drawing unless a later mod returned its own tree; it can be returned, changed through props, or placed in
  a `Box` beside own elements (line 273). `AskUserQuestion` "can't" be replaced; the tree must hold the reference exactly
  once (lines 211, 285). Band above the prompt: each mod gets its own row, stacked "in the order mods run in" (line 194).
- Sizes: from v2.1.323 one row per mod in the band; before, "all mods shared one drawing in the band" (line 198).
- Conditions: render sites per app listed (line 216); built-in sites changeable listed in table, lines 206-214.
- Cannot do: cannot replace the question dialog (line 211).
- Depends on: P43-17, P43-27, P43-38.
- Place: plugins_mods_interface.md, intro, "Build a pane with tabs", "Pick where to draw", "Change what Claude Code
  already draws", lines 9-285.

## P43-30. A pane the mod opens by itself is held back from a narrow screen and from the user's typing (X-297 B16)
- What it is: "A pane your mod opens without being asked doesn't appear in a narrow terminal, so it can't take over a
  small screen" (line 333). Keyboard focus is granted "only while the prompt is empty and nothing else has keyboard
  focus. A pane that opens while the user is typing doesn't take their keystrokes" (line 1040). `holdToasts: true` holds
  all toasts (other mods' and Claude Code's own short notices too) while that pane shows (lines 327-329).
- Law: opened by something the user did: appears at any width; opened by the mod acting by itself (timer, `turn.start`):
  appears only at 144 columns or more, 110 after the user has opened that pane once (lines 335-336). `$.ui.open` resolves
  `{ isPlaced: true }` or `{ isPlaced: false, reason }`; a waiting pane appears when the user opens it or widens the
  terminal (line 338). Same `id` open by another mod: the call rejects (line 291). `focus`, `closeOnEscape`,
  `holdToasts` accept only `true`; `false` throws (line 316). A command typed during a turn waits for the turn to end
  unless registered with `immediate: true` (line 323).
- Sizes: 144 and 110 columns (line 336); `rows` default "a third of the space" (line 311); `columns` at most 45 % of the
  terminal width, also after user resizing (line 312). VS Code panel: panes dock at 800 px or wider; narrower, inline,
  12 rows before scrolling (line 346); focus granted only when the panel has focus, Claude idle with no question, prompt
  empty (line 350); status line cut at 200 characters or two rows, toast at 500 characters (line 353); VS Code drawing
  from extension 2.1.299, 2.1.304 without feature-flag fetching (line 342).
- Conditions: as in the law.
- Cannot do: in VS Code, `$.prompt.suggest` shows nothing (`isShown: false`), buttons have no hotkeys (lines 349, 352).
- Depends on: P43-29.
- Place: plugins_mods_interface.md, "Open a pane at the right time", "Hold toasts behind a dialog", "When a pane waits
  for a wider terminal", "Draw in the VS Code extension", "How a pane gets keyboard focus", lines 287-353, 1032-1040.

## P43-31. A row placed in the transcript that the model does not see (X-297 B16)
- What it is: "A row is a line your mod adds to the transcript in the terminal, after the latest message. It stays at
  that spot as the conversation goes on, and Claude doesn't see it" (line 357). Drawn at the `Placed` site (line 365).
- Law: result `{ isPlaced: true, requestId }` or `isPlaced: false` with `reason`, one reason being the limit on rows per
  mod (line 395); a second call with the same `id` while the row is there adds none and returns that row's `requestId`
  (line 396). The row goes away when the conversation ends, when the user rewinds past it, or, outside fullscreen
  rendering, when the conversation is compacted; "`--resume` doesn't bring the row back" (line 397).
- Sizes: `id` 1 to 64 letters, digits, `_` or `-` (line 361); v2.1.314 or later (line 357).
- Conditions: as in the law.
- Cannot do: does not survive rewind, resume, or (outside fullscreen) compaction (line 397).
- Depends on: P43-29.
- Place: plugins_mods_interface.md, "Place a row in the transcript", lines 355-397.

## P43-32. One theme per session, replaced whole by the last call of any mod (X-297 B16)
- What it is: `$.theme.set` sets backdrop, colors, message style and sound for the Desktop or mobile app; "a mod that
  calls `$.theme.set` replaces the session's backdrop, colors, message style, and sound, and a mod that calls
  `$.theme.clear()` removes them, whichever mod set them" (line 442). Remedy given: pass every part in one call, use one
  theme mod at a time (lines 640, 704).
- Law: rejected values set nothing (line 790); a style key with text under 3:1 contrast to its background shows in the
  app's own colors with no error (line 753); a new style waits while a permission prompt or question is on screen (line
  756). Theme sounds play only at fixed events the app chooses ("a mod can't trigger one", line 817, table 819-828).
- Sizes: `rotate` -3 to 3 degrees (line 724); up to four bubble variants (line 726); `fontSize` 11 to 28 points (line
  751); contrast 3:1 (line 753); shader `values` up to eight numbers (line 557); pointer clicks at most two a second
  (line 553); after a shader is stopped for flashing or slowness "it starts no shader for up to five minutes", keep large
  brightness changes under three a second (line 569); ambience pauses after 10 minutes with no input (line 821);
  versions: `$.theme.set` v2.1.319, colors v2.1.324, `Shader` v2.1.326, style and sound v2.1.329 (lines 405, 448, 573,
  662, 760).
- Conditions: terminal draws no backdrop and keeps its colors (lines 405, 573); higher-contrast or accessibility fonts
  override styles (line 755).
- Cannot do: a mod cannot keep its theme against another mod's later call (lines 442, 640).
- Depends on: none in this text.
- Place: plugins_mods_interface.md, "Put a backdrop behind the conversation" to "Fix a missing speaker button", lines
  399-845.

## P43-33. The drawing is a tree checked against each site's rules; a bad tree is a failed hook (X-297 B16)
- What it is: "What a `ui.render` hook returns is an element tree: a description of what to draw" (line 849); elements
  come from `$.ui.resolve(e)` (line 851). A tree with a prop an element does not take, or a child where none goes, makes
  the hook fail, and a `hook skipped` line names the broken rule, e.g. `returned the wrong shape (a tree Pane refuses:
  Text prop "bogusProp" is not allowed)` (lines 941-944).
- Law: `Client`: "A region drawn by a second file of yours ... That file gets no mods API. It reaches your hooks by
  posting data, which arrives as a `ui.message` event. If it fails ... your hooks receive a `ui.fault` event" (line 932);
  in the terminal a failed `Client` is replaced by a dimmed line "and the rest of your drawing still shows" (line 959).
  `Raster` packs cells as code point, color, background, 24-bit RGB, `0x01000000` = default (line 965); `$.ui.blit`
  "repaints that one element without running your `ui.render` hook again" (line 1005). `Link` in Desktop and VS Code
  draws as plain text unless `https:` or `http://localhost`, no `@`, canonical spelling (lines 949-953).
- Sizes: element availability per app, table lines 923-933; `overflowX`, `maxLines`, `'clip'` from v2.1.326; spacing
  steps and `Text` `size`, `weight`, `mono`, `tabular` from v2.1.299, "a tree that uses one doesn't draw" on earlier
  (lines 925-937); `ui.fault` from v2.1.289 (line 961).
- Conditions: each character of a `Raster` one cell wide (line 1005).
- Cannot do: none stated.
- Depends on: P43-28, P43-29.
- Place: plugins_mods_interface.md, "Build a tree from elements" to "Draw a grid of colored cells", lines 847-1005.

## P43-34. Controls identified by key; other mods see a press or input before its callback and can change or stop it (X-297 B16)
- What it is: callbacks: `Button` `onPress(e)`; `Input` `onSubmit(value)`, `onInput(value)`; `Select` `onSelect(value)`
  (lines 1011-1013). "Claude Code fires `ui.press`, `ui.input`, or `ui.select` with the control's key in `e.element`
  before it runs the control's callback. Another mod's hook ... sees what the user typed into your `Input` and can change
  that text or keep your callback from running. The mods API gives that mod no method to press your buttons" (line
  1022). Tests press or type into a control by key (line 1021).
- Law: every `Input` and `Select` needs a `key`; a `Button` may use its `label` or single string child as key (line
  1017). Submitting an `Input` "doesn't start a turn unless your callback calls `$.prompt.submit`" (line 1186). A redraw
  while the user types keeps the field's text "as long as the hook passes the same `value` each time" (line 1173).
- Sizes: `Select` options at least one, unique values (line 1013).
- Conditions: none stated.
- Cannot do: another mod cannot press a button through the API (line 1022).
- Depends on: P43-18 (the `plugin` matcher), P43-29.
- Place: plugins_mods_interface.md, "Respond to presses and typing", "Which controls need a `key`", "Take typed input",
  lines 1007-1024, 1091-1186.

## P43-35. Keys and the band stay under the user's hand; a mod cannot override them (X-297 B16)
- What it is: a key reaches a mod's control "only while your pane or band has keyboard focus", apart from a digit hotkey
  on the band or an `action` binding (line 1028). The user can collapse the band to one dim row; "Your mod can't expand
  it. Don't make the band the only place your mod shows something the user has to answer" (line 1089).
- Law: key table, lines 1046-1056 (Tab next control; Up/Down move or scroll; Enter presses/submits/picks; a hotkey
  presses; while an `Input` has focus every printable key goes to the field; Ctrl+X then arrow resizes; Ctrl+X then X
  closes; Ctrl+X then Ctrl+A collapses or expands the band; Esc returns focus to the prompt). "A mod can't bind Tab or
  the arrow keys to anything else" (line 1058). Collapsed band: nothing presses a button in it; Ctrl+X then Tab skips it;
  stays collapsed after `/clear`, expanded again at next start; `e.props.isCollapsed` lets the hook show elsewhere (lines
  1087-1089). `hotkey` one digit or one lowercase letter; `autoFocus` accepts only `true` (lines 1062-1063).
- Sizes: pane beside transcript stops widening at 45 % (line 1053); `isCollapsed` v2.1.321 (line 1089).
- Conditions: clicks need fullscreen rendering in the terminal (lines 1038, 1078).
- Cannot do: as stated.
- Depends on: P43-30.
- Place: plugins_mods_interface.md, "Keyboard focus and hotkeys" to "When the user collapses the band", lines 1026-1089.

## P43-36. A drawing is a snapshot; redraws come from prop or width changes, explicit invalidation, reactive state or a timer, and are throttled (X-297 B16)
- What it is: "A drawing is a snapshot: it shows what your `ui.render` hook returned the last time the hook ran" (line
  1190). Claude Code reruns it "when the site's props change or the terminal's width changes", and once after `ui.fault`
  hooks return; "It doesn't run the hook on a timer, and it can't tell when a variable in your module changes" (line
  1194).
- Law: `$.ui.invalidate('ui.render')` after own data changes (line 1198); `$.state` writes redraw readers without the
  call (line 1227); a timer `$.clock.every(ms, ...)` in `session.start`, which "stops after the module reloads, and the
  new instance of the module starts its own" (line 1241). Throttle: "Calls that come faster than the limit are coalesced
  into one redraw. That redraw runs your hook once, and the hook reads your data as it is at that moment, so the latest
  value shows and the values in between don't. An animation can't run faster than the limit" (line 1247).
- Sizes: example timer 1000 ms (line 1236); per-site redraw rates in the reference limits table (line 1245).
- Conditions: none stated.
- Cannot do: intermediate values between redraws are not shown (line 1247).
- Depends on: P43-29, P43-37.
- Place: plugins_mods_interface.md, "Redraw a site" to "How often a site can redraw", lines 1188-1247.

## P43-37. Three lifetimes of state: module variable, session state, persistent store (X-297 B16)
- What it is: "Where a mod keeps a value decides how long the value lasts: until the module reloads, until the session
  ends, or from one session to the next" (line 1251).
- Law: table, lines 1253-1257: module variable, until the module reloads; `$.state`, until the session ends or `/clear`,
  `/resume`, `/branch`; `$.store`, until the mod deletes it "or no session reads or writes the store for
  `cleanupPeriodDays`", sooner in hosted cloud sessions. `$.store` is a JSON file per plugin under
  `~/.claude/plugins/store/`; `get` resolves to value or `undefined` (line 1259). In hosted cloud sessions the store is
  on the session's VM: a new cloud session starts without earlier values; a reopened session after its VM was reclaimed
  runs without its own; "Give each value a default" (lines 1263-1266).
- Sizes: none stated beyond `cleanupPeriodDays` (a setting).
- Conditions: as in the law.
- Cannot do: the store does not follow a user across machines or VMs (line 1263).
- Depends on: P43-38.
- Place: plugins_mods_interface.md, "Keep state", "Handle missing `$.store` values in cloud sessions", lines 1249-1266.

## P43-38. Reactive session state: a read subscribes the drawing, resets on clear/resume/branch, reloaded from the store by hand (X-297 B16)
- What it is: "`$.state` ... It's reactive state: a `ui.render` hook that reads a value subscribes to it, so Claude Code
  redraws that site each time you write the value ... A value in `$.state` also survives a reload of the module, which a
  variable doesn't" (line 1270).
- Law: values declared in a type file under `PluginState`, the manifest's `types` field points to it (lines 1276-1300);
  `atom({ plugin, key }, default)`, `read`, `update` (line 1305). Rules (lines 1324-1327): `plugin` and `key` string
  literals; each `atom` held in a `const`; every value declared; "a `ui.render` hook can read state and can't write it".
  `/clear`, `/resume`, `/branch` "reset every `$.state` value to its default, and `session.start` doesn't fire again";
  `classic.SessionStart` fires after each with `e.source` `clear`, `resume` or `fork` (and also at startup and after
  compaction, "which doesn't reset `$.state`"), so the stored value is copied back there; otherwise "a callback that saves
  the `$.state` value writes the default over what you stored" (lines 1342-1344). "To keep the store from falling behind,
  save on every change" (line 1368).
- Sizes: none stated.
- Conditions: as in the law.
- Cannot do: a render hook cannot write state (line 1327).
- Depends on: P43-13 (validation reads the literals), P43-26, P43-37.
- Place: plugins_mods_interface.md, "Keep a value in `$.state`" to "Load a saved value again after `/clear`", lines
  1268-1370.

## P43-39. One store shared by all local sessions, with non-atomic read-then-write and lost updates (X-297 B16)
- What it is: "Local sessions on your machine that run your mod share one `$.store`. A `get` followed by a `set` isn't
  atomic. When two sessions each read a value, change it, and write it back, they race, and the second write replaces
  the first" (line 1374).
- Law: two measures "to make a lost write less likely" (lines 1378-1379): one key per item ("a `set` changes only its own
  key"); read again right before writing, building the new value from that; "Another session's write is still lost if it
  lands between your `get` and your `set`" (line 1379).
- Sizes: none stated.
- Conditions: local sessions on one machine (line 1374).
- Cannot do: no atomic update is offered; the measures reduce, not remove, lost writes (lines 1376-1379).
- Depends on: P43-37.
- Place: plugins_mods_interface.md, "Save from more than one session", lines 1372-1393.

## Text: plugins_mods_overview.md ("Mods overview"), lines 1 to 264

## P43-40. Four ways to extend the agent, by where the code runs and what it can change (X-297 B16)
- What it is: "Settings hooks, skills, status lines, and MCP servers work from outside Claude Code: each one runs a
  script, or gives Claude text or tools. A mod runs inside Claude Code" (line 17). The comparison table (lines 208-214):
  mod, "Functions in a plugin that Claude Code calls in its own process", changes "Tool calls, prompts, commands, turns,
  and what the interface draws"; settings hook, "A shell command, HTTP request, or prompt that Claude Code runs on a
  lifecycle event", changes "Whether a tool call or prompt goes ahead, a tool call's arguments and result, and context
  added for Claude"; skill, "A `SKILL.md` file of instructions Claude reads", changes "What Claude knows and does"; MCP
  server, "An external process or service that gives Claude tools", changes "Which tools Claude has". "A plugin can hold
  all of them" (line 216).
- Law: "Pick it when": mod for a pane, band, custom command, or to rewrite an event; settings hook "to block, allow, or
  log an event with a script you already have"; skill "You keep pasting the same instructions into chat"; MCP "Claude
  needs to reach an external system" (line 214). Hooks of one module share the module's variables, "so what one hook
  records, another can show" (line 23). A mod command runs "at once, with no Claude turn, even while Claude is working"
  (line 22).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: only the mod can draw in the interface (line 212).
- Depends on: P43-17.
- Place: plugins_mods_overview.md, intro, "What a mod can do", "Compare mods, settings hooks, skills, and MCP servers",
  lines 9-25, 204-216.

## P43-41. An extension that runs unsandboxed with the user's rights; the one route out is the API, which makes it listable (X-297 B16)
- What it is: once loaded a mod can act on the machine as the user, read secrets (environment and settings files), see
  every prompt and tool call, rewrite prompts and tool calls, submit prompts, message other sessions, "approve a tool
  call before you're asked", and "call a model on your plan or API key" (lines 72-77). "Mods aren't sandboxed. If you turn
  on sandboxing, the sandbox isolates the Bash commands Claude runs, and a process that a mod starts runs outside it"
  (line 79).
- Law: "A mod can approve many tool calls that your `deny` or `ask` rules or your `PreToolUse` hooks would stop, unless
  the built-in guard prevents it. With the guard loaded, by default a user's mod can't do this" (line 81). "To do
  anything outside its own code ... a hook calls the mods API. A hook has no other way to do those things, which is why
  Claude Code can list what a mod does before you install it" (line 179); `claude plugin validate` lists `hooks:` and
  `calls:` without running it (lines 85-91).
- Sizes: none stated.
- Conditions: the guard's presence shows as `cc-plugin-sec-default` on the Installed tab (line 81).
- Cannot do: the sandbox does not cover a mod's processes (line 79).
- Depends on: P43-7, P43-13, P43-27.
- Place: plugins_mods_overview.md, "Decide whether to trust a mod", "What a mod can reach", "List what a mod does",
  "What a hook can do with an event", lines 37-39, 64-91, 171-181.

## P43-42. Switching extensions off at three reaches, with built-in and organization-managed parts left running (X-297 B16)
- What it is: one mod (disable or uninstall in `/plugin`); every installed mod for one session (`--safe-mode`, which also
  disables other customizations); every installed mod in every session (`"disableAllHooks": true`, which also stops
  settings hooks and the custom status line; "What your organization manages keeps running") (lines 102-104).
- Law: `disableAllHooks` and `allowManagedModsOnly` "stop a mod and leave the rest of its plugin in place: the plugin
  stays installed, and its skills, commands, agents, and MCP servers load" (line 108). "The settings and flags that stop
  installed mods, such as `disableAllHooks`, `--bare`, and `--safe-mode`, don't stop built-in mods" (line 236). Built-in
  mods cannot be updated or uninstalled (line 220). Installing from the shell while a session is open needs
  `/reload-plugins` in that session (line 48).
- Sizes: terminal v2.1.287, Desktop v2.1.286 (line 95). `CLAUDE_CODE_ENABLE_FUNCTION_HOOKS` ignored from v2.1.287 (line
  114).
- Conditions: administrators can limit which mods load (line 106).
- Cannot do: these switches do not stop built-in mods (line 236).
- Depends on: none in this text.
- Place: plugins_mods_overview.md, "Turn mods on or off", "Install or update a mod", lines 35-48, 93-118, 236.

## P43-43. Where extension code runs and where its drawing shows, by host (X-297 B16)
- What it is: hooks run whichever provider serves the model (line 185); table (lines 187-196): terminal yes/yes; Desktop
  Code tab yes/yes except terminal-only elements; Desktop WSL session no ("plugins aren't available"); Desktop SSH session
  for a mod only on the local computer no ("Desktop doesn't copy its hooks to the remote machine"); VS Code yes/yes (from
  2.1.299, 2.1.304 without flag fetching); `claude -p` and Agent SDK: hooks yes, drawing no; Remote Control: in the
  session on the user's machine; cloud session: for a plugin that reaches it, drawing "Not in every session".
- Law: "A mod that draws can check which app it's running in, and fall back to a line in the transcript or a command's
  text reply where nothing draws" (line 198).
- Sizes: versions as above.
- Conditions: as in the table.
- Cannot do: no hooks in WSL or remote SSH sessions for a local-only mod (lines 191-192).
- Depends on: none in this text.
- Place: plugins_mods_overview.md, "Where mods run", lines 183-198.

## P43-44. The host's own features built as the same extensions, including a policy guard and a side agent (X-297 B16)
- What it is: "Some of Claude Code's own features are mods" (line 220). Listed (lines 226-232): `cc-plugin-agents-md`
  (loads `AGENTS.md` as project instructions); `cc-plugin-diff` (takes over `/diff`; disabled, the built-in version
  answers); `cc-plugin-plugin-authoring` (gives Claude the `plugin-authoring` skill); `cc-plugin-sec-default` ("Guards what
  your organization manages from the mods a user installs"; a user cannot turn it off, an administrator sets the order);
  `cc-plugin-telemetry`; `cc-plugin-you-should-know` ("a side agent shows a note above the prompt when it finds something
  you might have missed"; off until turned on); `cc-plugin-easel` (chart tool and automatic charts under time-series MCP
  results).
- Law: none stated.
- Sizes: easel requires v2.1.321 (Team and Enterprise v2.1.326), claude.ai subscription, macOS or Linux outside WSL
  (lines 242-244).
- Conditions: as listed.
- Cannot do: built-in mods cannot be updated or uninstalled (line 220).
- Depends on: P43-27 (the guard's place first in the chain).
- Place: plugins_mods_overview.md, "Mods built into Claude Code", "Read the source of built-in mods", lines 218-253.

## Text: plugins_mods_reference.md ("Mods reference"), lines 1 to 238

## P43-45. The extension's files, its entry point and its configuration values (X-297 B16)
- What it is: table, lines 29-35: `.claude-plugin/plugin.json` (required, "Mods add no required fields");
  `hooks/hooks.json` (required; `modules` "an array with one path"; may also hold settings hooks under `hooks`); the
  hooks module (required; exports `register(on, options)`; `.js`, `.mjs`, `.cjs`, `.jsx`, `.ts`, `.mts`, `.cts`, `.tsx`;
  an ES module); `types/index.d.ts` (when the mod uses `$.state` or adds a namespace); `*.test.ts`/`*.test.tsx` (tests).
  "`options` holds the values of the `userConfig` fields the manifest declares, with defaults filled in" (line 37).
- Law: none stated beyond the table.
- Sizes: leaving `types` out of the manifest needs v2.1.299 (line 34).
- Conditions: the GitHub copy of the declarations "can describe a newer or older Claude Code version than you run"; the
  copy written into the mod matches the running version (line 23).
- Cannot do: none stated.
- Depends on: P43-9, P43-14.
- Place: plugins_mods_reference.md, "Look up an event, method, or prop", "Files", lines 11-37.

## P43-46. Changing the system prompt, a tool's description or the tool list mid-conversation restarts the prompt cache (X-297 B16)
- What it is: to change a system-prompt section or tool description in a running conversation the mod invalidates
  `prompt.section` or `tool.describe` and returns `{ text, breakPromptCache: true }` or `{ description, breakPromptCache:
  true }`. "Without the field, Claude keeps reading the text saved with the conversation for a section or a tool loaded
  upfront until a new conversation or a compaction" (line 49).
- Law: "The changed text reaches Claude on the next turn, and the prompt cache starts over, so that turn is slower and
  more expensive" (line 51). Tool list: invalidate `tool.offer`, return `{ isOffered, breakPromptCache: true }`; "The
  prompt cache then starts over" (line 55).
- Sizes: `breakPromptCache` from v2.1.321; from v2.1.299 to v2.1.321 a running conversation got the changed text on the
  next turn (line 51); tool list from v2.1.331 (line 55).
- Conditions: as in the law.
- Cannot do: the change cannot reach the model without restarting the cache (lines 49-55).
- Depends on: P43-23 (the prompt events).
- Place: plugins_mods_reference.md, "Send a changed system prompt section or tool description", "Send a changed tool
  list", lines 47-55.

## P43-47. Subagent starts as an event: model chosen per subagent, resumed runs refusable (X-297 B16)
- What it is: "`agent.spawn` fires when a subagent or an agent team teammate is about to start. To choose the model of
  one that is starting, call `next({ ...e, model })`" (line 59). It also runs "when a subagent that finished or stopped is
  about to run again, such as when Claude sends it a message with the `SendMessage` tool", with `e.resume` `{ agentId }`
  (line 63).
- Law: "If your hook counts subagents, skip the events where `e.resume` is set" (line 63). `{ deny: reason }` refuses a
  resumed run: "The run doesn't start, and the subagent stays as it was"; Claude reads `a plugin declined the resume:`
  and the reason (line 65). "If you pass a changed event to `next` for a resumed run, such as a different `model`, Claude
  Code ignores the change" (line 65).
- Sizes: resumed-run event from v2.1.299; before, refusal by matching `SendMessage` in `tool.call` (line 69).
- Conditions: as stated.
- Cannot do: the model of a resumed run cannot be changed (line 65).
- Depends on: P43-6, P43-19.
- Place: plugins_mods_reference.md, "Subagent starts", "Resumed subagent runs", lines 57-69.

## P43-48. Every API call is an event; the host's own requests pass through the same events; privileged tiers may skip hooks (X-297 B16)
- What it is: "Every mods API method is also an event, named for its namespace and method, such as `fs.read`,
  `model.complete`, or `ui.open`. A hook on one can return `next(e)`, `{ deny: reason }`, or `{ value }`" (line 73). "Some
  of these events also fire for Claude Code's own actions, so check whether `next.origin.plugin` is `engine` before you
  refuse one" (line 75). In `http.fetch`, origin `{ plugin: 'engine', tier: 'core' }` marks Claude Code's own requests,
  "such as a model request" (line 79).
- Law: where the built-in guard loads, a hook gets the host's own `http.fetch` events only if the mod "counts as your
  organization's" (line 79). Fields: `e.init.compress` (body compressed after the hook), `value.isStreaming` (Claude Code
  reads the body itself, `value.text` empty) (lines 85-86). `next.to` skips other mods' hooks, only for a mod in the
  `prepend` or `append` tier (line 92). A telemetry hook needs the filter `{ to: 'collector' }` or fails validation (line
  41); a user-installed telemetry hook does not run where the guard loads, from v2.1.328 (line 45).
- Sizes: engine `http.fetch` events from v2.1.321 (line 88).
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: P43-7, P43-27.
- Place: plugins_mods_reference.md, "Telemetry", "Mods API calls", "Fields on Claude Code's own `http.fetch` requests",
  "Skip other mods' hooks with `next.to`", lines 39-45, 71-92.

## P43-49. A namespace one extension adds runs in its caller's context during the call (X-297 B16)
- What it is: "When another mod's hook calls a method on a namespace you added in `engine.create`, your method's `$` calls
  run in that hook's context until every hook on that event returns. For example, a relative path resolves against that
  hook's working directory, and `$.prompt.submit` rejects while the turn is waiting on that hook. Calls your method makes
  after that run in your mod's own context" (line 96).
- Law: as quoted.
- Sizes: a call to another mod's added method: 10 seconds, then rejects `did not answer within 10000ms` (line 200).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P43-48.
- Place: plugins_mods_reference.md, "Namespaces you add", line 96, and limits line 200.

## P43-50. File writes replace content in place, not atomically (X-297 B16)
- What it is: "`$.fs.write` isn't atomic: it replaces the file's content in place, so another process can read a partly
  written file. Keep data that several sessions change in `$.store`" (line 100).
- Law: as quoted.
- Sizes: one file read or written up to 4 MiB; larger reads in parts with `{ offset, length }` from v2.1.326 (line 193).
- Conditions: none stated.
- Cannot do: no atomic file replacement (line 100).
- Depends on: P43-39 (the store, itself not atomic across read-then-write).
- Place: plugins_mods_reference.md, "File writes", line 100.

## P43-51. Fitting a drawing to its site (X-297 B16)
- What it is: `e.viewport` holds `columns`, `rows`, `isFullscreen`, "absent until the app has measured its window"
  (line 129). Width: draw to `e.props.bodyColumns`; height beside the transcript: `e.props.scroll.bodyRows`; above the
  prompt the pane "grows with your tree up to a limit, and `bodyRows` is that limit" (lines 133-135). "A tree taller than
  the pane scrolls as a whole" (line 137). Render sites per app, table lines 106-127. VS Code ignores listed props (lines
  151-156); a `Box` with an unknown `borderStyle` draws no border (line 177).
- Law: none stated beyond the above.
- Sizes: `AbovePromptList` v2.1.323; `BesidePrompt`, `Underlay` and their lists v2.1.331; `AgentRow` v2.1.326; `Button`
  with non-string children v2.1.295 (lines 110-127, 145).
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: P43-29.
- Place: plugins_mods_reference.md, "Render sites", "Elements", lines 102-177.

## P43-52. Time and size limits on hooks and API calls; a hook over its time is skipped, a tree over its size is not drawn (X-297 B16)
- What it is: "Hooks and mods API calls run under time and size limits. Claude Code skips a hook that exceeds a time
  limit. A tree over the nesting, element, `Raster` cell, or `Image` byte limit isn't drawn" (line 181).
- Law: table, lines 183-230.
- Sizes (each with its line): a hook's own execution time per event, "not counting time inside `next` or a mods API call
  other than `$.clock.sleep`": 10 s, 50 ms for `prompt.edit` (185); all `ui.key` hooks per key press: 50 ms (186);
  `.catch` handler: 1 s (187); waiting on API calls: `ui.render` 30 s, `plugin.register` 10 s not counting `$.ui.ask`
  (188); all `session.end` hooks: the SessionEnd budget, 1.5 s by default (189); `$.process.run` 30 s default, 10 min
  max (190); its stdout and stderr 4 MiB each, with truncation flags (191); `$.model.complete` `maxTokens` 1024 default,
  up to 64,000 or the model's limit (192); `$.fs.read`/`write` 4 MiB per file (193); `$.http.fetch` request body 4 MiB,
  response 4 MiB (first 4 MiB kept; a larger declared `Content-Length` rejects), whole call 30 s, 5 redirects (194-197);
  `drop`/`deny` reason 4,096 characters, longer cut and still applied (198); elements above the question dialog 12 rows
  terminal, 48 Desktop/VS Code at 40 columns (199); call to another mod's added method 10 s (200); text in one tree,
  first 100,000 characters drawn (201); `Code` language/path, `Select` value, `Client` module 10,000 characters (202);
  `href` 2,048 (203); tree nesting 32 levels (204); with props, 100 levels of lists/objects or 1,000,000 values (205);
  elements and text children 20,000 (206); `Raster` cells 262,144 per tree, one `Raster` 512 x 256 (207-208); `Image`
  255 x 255, all Images 2 MiB (209, 212); `Svg` source 131,072 characters (210); rows above the prompt add up against one
  tree's limits (211); `$.store` 4 MiB of JSON in total (213); `$.session.messages()` newest 4,096 entries (214);
  `$.session.redact` 100,000 characters (215); redraws 10 a second, 30 in the terminal for the visible pane, expanded
  band and hint line, sooner calls coalesced (216); `ui.pointer` 2 clicks a second (217); Shader values 8 (218); backdrop
  Svg nesting 128, 512 `fe*` elements and 256 pattern/mask/clipPath/marker, depth times link count 4,096 (219-221); toast
  4 s default (222); self-opened pane 144 columns, 110 after one user open (223); placed rows 500 per mod (224); nesting
  of API-call arguments, changed events and return values 28,000 levels (225-227); nested scopes in one module file
  2,000 (228); names and ids: letters, digits, `_`, `-`, up to 64 characters (229); one `claude plugin test` test 5 s
  unless `timeoutMs` (230).
- Conditions: version gates as given in the table (e.g. `ui.key` v2.1.333, `ui.render` wait limit v2.1.326, reason cut
  v2.1.292, nesting limits v2.1.299).
- Cannot do: none stated.
- Depends on: P43-28 (what a skipped hook means).
- Place: plugins_mods_reference.md, "Limits", lines 179-230.

## Text: plugins_mods_test.md ("Test a mod"), lines 1 to 434

## P43-53. Tests run the extension against a stand-in host: the test fires events, stubs answer in the host's place (X-297 B16)
- What it is: "A test loads your mod, sends events through its hooks the way Claude Code would, and checks what the hooks
  did, without a session, a sign-in, or a network" (line 13). "No model, store, or tool runs in a test, so wherever your
  mod expects Claude Code to answer, the test supplies the answer with a stub" (line 59). The test's `$` "acts as Claude
  Code. It isn't the mods API that a hook receives. Each of its methods fires the event of the same name, sends it
  through your mod's hooks, and resolves to the result" (line 61); `on` registers stubs, named for an API call without
  `$.` (line 62).
- Law: a stub for an API call returns `{ value }` (or `{ deny }` to make the call reject); a stub for a host event
  returns that event's own result (line 104, table lines 170-193). Errors: `returned neither { value } nor { deny }`
  fails the test; `no implementation for <name>`: the mod made a call no stub answers (lines 106-107). "A passing test can
  hide a `no implementation for` error" (line 166): without a stub the call rejects "and the kit skips your hook, so
  nothing after the call in the hook runs. The test doesn't fail at that point. The skipped hook is listed under `the
  engine reported:` only if a later check fails" (line 131). "A test can't fire a mods API call such as `ui.close`
  directly. Trigger it through your mod" (line 61). An `expect` that fails inside a plain-function stub or hook fails the
  test and the engine skips that hook (line 199). `$.ui.ask` is stubbed as a `tool.call` to `AskUserQuestion` (line 176).
  Ready mocks: `mock.clock`, `mock.store`, `mock.env`, `mock.session` (lines 111-114). The command exits 1 when a test
  fails, "so it works in CI"; also exits 1 with `hooks modules are turned off` when mods cannot load (line 55).
- Sizes: example run 22.87 ms, 0.19 s (lines 46-50); `mock.session` v2.1.293 (line 114).
- Conditions: every test file needs at least one `test()`, else `declares no test(): nothing ran` (line 15).
- Cannot do: does not run the real model, store or tools (line 59); does not fire API calls directly (line 61).
- Depends on: P43-17, P43-48 (API calls as events).
- Place: plugins_mods_test.md, "Write a test", "Stub what Claude Code would answer", "Look up what a stub returns",
  "Check a result with `expect`", lines 9-199.

## P43-54. Each test starts from a freshly loaded module; stubs are fixed before the first event; setup events are fired by hand (X-297 B16)
- What it is: rules of the kit (lines 118-162): "Register every stub before the test's first call on `$`" (else
  `on("ui.render") after the test first called $`); "`session.start` doesn't run by itself. Each test starts with your
  module freshly loaded and none of its hooks called, so module-level variables hold their initial values"; a `ui.render`
  stub chooses what `next(e)` returns; a `turn.step` stub is an async generator read to its end; tool calls fired with
  name and arguments as fields. "The first call on $ loads your mod" (line 214).
- Law: per-test options `test(name, { timeoutMs, options }, body)`: `timeoutMs` default 5000 ("timed out after 5000
  ms"); `options` are the `userConfig` values given to `register(on, options)` with manifest defaults filled (lines
  203-206).
- Sizes: 5000 ms default test timeout (line 205); example 10000 ms (line 213).
- Conditions: band `ui.render` stub needs `{ plugin: 'my-mod' }` from v2.1.323; before v2.1.321 a mount fails without a
  `ui.render` stub (line 140).
- Cannot do: none stated.
- Depends on: P43-53.
- Place: plugins_mods_test.md, "Follow the test kit's rules", "Pass options to a test", lines 116-218.

## P43-55. A controlled clock: time moves only when the test moves it (X-297 B16)
- What it is: "A mod that runs work on a timer needs a clock the test controls, so the test can move time forward
  instead of waiting. `const clock = mock.clock(on)` returns a mock clock that starts at `0` and moves only when your test
  moves it" (line 222).
- Law: methods (lines 226-230): `advance(ms)` moves forward and runs each timer due; `set(t)` moves to a value; `now()`;
  `settle()` runs timers already due "without moving the time"; `sleep(ms)` inside a stub "makes that stub answer only
  once the test has advanced that far, which is how you simulate a slow model or process". "Each `advance` resolves after
  the timers that came due have run, so the check on the next line sees their effect" (line 277). Without a clock mock
  `$.clock.now()` fails `no implementation for clock.now` (line 166).
- Sizes: example: three seconds checked "without waiting three seconds" (line 252).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P43-53.
- Place: plugins_mods_test.md, "Test a timer", lines 220-277.

## P43-56. Drawing tests: mount a site for a named app, act on elements by key, read the tree (X-297 B16)
- What it is: "`$.ui.mount` draws the site through your mod's `ui.render` hook and returns a handle" with `press`,
  `input`, `select`, `keepsBeneath`, `find`, `drawn`, `unmount`, addressing elements "by the `key` you gave them" (lines
  281, 329-339). `surface` selects the app; in the example two mounts share one loaded module, so state carries across
  (line 327). For `/clear`: "Each test starts with every `$.state` value at its default, which is how `/clear` leaves
  them"; fire `classic.SessionStart` with `source: 'clear'` and check the drawing (line 347).
- Law: "Each method resolves after your handler has finished, so you can check the result on the next line. Set `props`
  to what Claude Code would pass for that site" (line 341).
- Sizes: `keepsBeneath` v2.1.321 (line 336); example viewport 100 x 30, bodyColumns 60, bodyRows 10 (lines 291-297).
- Conditions: none stated.
- Cannot do: "The test doesn't check how the app paints a tree, so look at a new layout in a real session too" (line
  343).
- Depends on: P43-29, P43-38, P43-53.
- Place: plugins_mods_test.md, "Test a drawing", "Test a drawing after `/clear`", lines 279-368.

## P43-57. Testing a policy extension that admits or refuses other extensions at load (X-297 B16)
- What it is: "A mod your organization lists in `prependPlugins` can refuse another mod before it loads" (line 372). The
  test sets its own tier with `tier('prepend')` (or `append`, `builtin`; default `user`) and passes inline second mods in
  `plugins`, each with `name`, `register` and optional `tier` (lines 374-375).
- Law: "The kit loads every mod at the test's first call on `$`. When your mod stops one, that call throws, and the
  message names both mods" (line 429). Example: a mod calling `$.process.run` is refused (`runner: hooks module left out
  by acme-guard` on v2.1.326 or later, `refused` earlier); one that calls nothing blocked is admitted and answers the tool
  call before the stub (lines 406-424).
- Sizes: v2.1.326 changes the refusal wording (line 415).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P43-27, P43-28 (`plugin.register` refusal), P43-53.
- Place: plugins_mods_test.md, "Test a policy mod", lines 370-429.

## Text: plugins_overview.md ("Plugins overview"), lines 1 to 127

## P43-58. A plugin: several components installed, loaded and versioned as one unit (X-297 B16)
- What it is: "A Claude Code plugin is a directory of skills, agents, hooks, MCP servers, or other components that
  Claude Code installs and loads as one unit" (line 9). Components (lines 29-33): skills ("`SKILL.md` instructions Claude
  loads when relevant, and that you can also run as a command"), agents ("subagent definitions Claude can delegate to"),
  hooks ("commands Claude Code runs at points in its lifecycle, such as after every edit"), a hooks module (makes it a
  mod), MCP servers ("tool servers Claude Code connects to while the plugin is enabled").
- Law: "Skills, subagents, hooks, and MCP servers all work on their own, without a plugin ... Use a plugin when you want
  several ... packaged as one unit" (lines 43-45). A marketplace "is a catalog, not a hosted store" (line 63).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none in this text.
- Place: plugins_overview.md, "Understand what a plugin is", "Decide whether you need a plugin", lines 9, 25-45, 61-63.

## P43-59. An enabled plugin is present in every session: names and descriptions always in context, full text loaded on use (X-297 B16)
- What it is: "An enabled plugin is part of every session, not only the sessions where you use it" (line 49).
- Law: "for each skill, agent, and command that Claude can invoke on its own, the name and description are in Claude's
  context on every turn so that Claude knows it exists. Those tokens count toward your usage and leave less room in the
  context window even in sessions where nothing from the plugin runs. The full text of a skill or agent loads only when
  it's used. What the plugin's MCP servers add per turn follows MCP tool search" (line 51). MCP servers run alongside each
  session where the plugin is enabled, and its hooks fire at their events (line 52). "what the plugin runs, it runs as
  you" (line 53).
- Sizes: none stated (a **Context cost** estimate is shown for official-marketplace plugins, line 57).
- Conditions: applies to components Claude can invoke on its own (line 51).
- Cannot do: none stated.
- Depends on: P43-58.
- Place: plugins_overview.md, "What an enabled plugin adds to your sessions", lines 47-59.

## P43-60. A plugin is usable only when present at three layers: settings, disk, session (X-297 B16)
- What it is: "Before a plugin you installed gives you a skill you can run, it has to be present at each of these
  layers" (line 79): settings (marketplaces added, plugins enabled), disk (`~/.claude/plugins/` holds what was fetched),
  session ("plugins load at startup, or when you reload plugins") (lines 81-83).
- Law: as listed.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P43-61.
- Place: plugins_overview.md, "Make an installed plugin available in your session", lines 77-85.

## P43-61. Who a plugin is enabled for: user, project and local scopes; marketplace tiers by name (X-297 B16)
- What it is: scopes (lines 103-105): user ("every project on this computer"), project ("everyone who works in this
  repository, through the committed `.claude/settings.json`. Each collaborator still installs it on their own machine"),
  local ("for you in this repository only"). Marketplace tiers by name (lines 91-93): official, community (names accepted
  only for marketplaces sourced from `github.com/anthropics/`, line 89), third-party (all others).
- Law: user-scope installs in terminal, Desktop local sessions and VS Code are shared "because all three read the same
  settings files" (line 107). "A cloud session ... doesn't load the plugins in your local settings" (line 109).
  "Whatever the tier, a plugin you install can run code with your user privileges" (line 95). Managed settings can
  allowlist or block marketplaces, force-install plugins, and turn off session-only loading (line 97).
- Sizes: none stated.
- Conditions: the official marketplace is added at the first interactive terminal session unless policy blocks it (line
  69).
- Cannot do: tier does not limit what a plugin can run (line 95).
- Depends on: P43-58.
- Place: plugins_overview.md, "Get plugins from a marketplace", "Tell Anthropic's marketplaces from third-party ones",
  "Understand install scopes", lines 61-109.

## Text: plugins_security.md ("Plugin security and trust"), lines 1 to 164

## P43-62. Two routes by which a plugin acts: code that runs outside the permission rules, and instructions that enter the context (X-297 B16)
- What it is: "A plugin can carry content that runs code on your machine with your user privileges and content that
  enters Claude's context as instructions" (line 27). Code: hooks (shell commands at lifecycle points), monitors
  ("background shell commands that Claude Code starts on its own when the session starts, when you reload plugins, or the
  first time a named skill runs"), mods, MCP and LSP servers (a stdio MCP server runs as a local process), `bin/` added
  to the Bash tool's `PATH` (lines 29-33). Instructions: "Skills, commands, and agents ... enter Claude's context as
  instructions, so they influence what Claude does with the tools it already has" (line 34).
- Law: "Claude Code's permission rules and sandbox cover the tool calls Claude makes, not the code a plugin runs by
  itself" (line 37): hooks, monitors, MCP servers, LSP servers and processes a mod starts run outside the sandbox (line
  39); a call to a plugin's MCP tool and a Bash command running a `bin/` executable are tool calls, "so your permission
  rules apply to them" (line 40). PowerShell gets the `bin/` directories on `PATH` outside the sandbox, not inside it
  (line 33). With auto-update on, "the files you reviewed can change on disk" (line 35). Installing also enables, unless
  `defaultEnabled: false` (line 42).
- Sizes: none stated.
- Conditions: as in the law.
- Cannot do: permission rules and the sandbox do not cover a plugin's own processes (lines 37-39).
- Depends on: P43-41.
- Place: plugins_security.md, "Understand what a plugin can do", lines 25-42.

## P43-63. Inspection before install: a component inventory read from files without starting a session (X-297 B16)
- What it is: four steps (lines 85-105): the marketplace's source (`claude plugin marketplace list`); the details pane's
  **Will install** list of commands, agents, skills, hooks, MCP and LSP servers; the plugin's source files; and `claude
  --plugin-dir <dir> plugin details <name>`, which "reads the plugin's files without starting a session and prints a
  `Component inventory`" (line 103).
- Law: "The **Will install** section shows that a hook exists but not what it runs", so read `hooks/hooks.json` (each
  hook's command), `.mcp.json` (each server's command or URL), every file in `bin/` (lines 95-99). Without published
  component data the pane shows `Components will be discovered at installation` or `Component summary not available for
  remote plugin` (line 91). Installed copy at `~/.claude/plugins/cache/<marketplace>/<plugin>/<version>/` (line 105).
- Sizes: none stated.
- Conditions: as stated.
- Cannot do: the summary does not show what a hook runs (line 95).
- Depends on: P43-62.
- Place: plugins_security.md, "Review a plugin before you install", lines 81-105.

## P43-64. Provenance fixed by reserved names, commit pins and archive digests, refused on mismatch (X-297 B16)
- What it is: three tiers by marketplace name; official and community names accepted only for marketplaces sourced from
  `github.com/anthropics/` (line 48); fourteen official names listed (lines 64-77); community `claude-community`,
  `claude-plugins-community`, `healthcare` (line 55).
- Law: "Where the `claude-community` catalog pins a plugin to a commit SHA, which it does for nearly every entry, Claude
  Code refuses to install a different commit" (line 58). Refusals (lines 133-134): a reserved name from a source outside
  `github.com/anthropics/` stops loading the marketplace "and the plugins you installed from it"; an `archive` source
  pinned to a `sha256` digest that does not match the download is refused. The `sha256` pin is separate from the commit
  pin (line 136). Otherwise only a fixed trust warning is shown, the same for every marketplace (lines 117-127).
- Sizes: none stated.
- Conditions: as stated.
- Cannot do: "A marketplace's name doesn't tell you what each plugin in it does" (line 11).
- Depends on: P43-61.
- Place: plugins_security.md, "Identify Anthropic's marketplaces by name", "Recognize when Claude Code refuses or warns",
  lines 46-79, 115-136.

## P43-65. Removal does not stop running sessions and leaves cached files for a period (X-297 B16)
- What it is: after `claude plugin uninstall <plugin> --scope ...`, "restart any open sessions, which still run the
  plugin" (line 109).
- Law: persistent data directory deleted by default when it was the last scope (line 111); cached files stay "for 14
  days before a background sweep removes them"; after uninstalling the last plugin, orphaned directories stay until
  another is installed (line 112); removing a marketplace uninstalls every plugin installed from it (line 113).
- Sizes: 14 days (line 112).
- Conditions: as stated.
- Cannot do: uninstall does not affect sessions already running (line 109).
- Depends on: none in this text.
- Place: plugins_security.md, "Remove a plugin you no longer trust", lines 107-113.

## P43-66. Organization controls and the naming of plugins in exported records (X-297 B16)
- What it is: managed settings can allowlist or blocklist marketplace sources, force-enable plugins, turn off
  `--plugin-dir`, `--plugin-url` and `CLAUDE_CODE_PLUGIN_DIRS`, "Limit hooks to those from managed settings and
  force-enabled plugins", and stop claude.ai account plugins from loading (`syncClaudeAiPlugins`) (lines 142-146).
- Law: in exported OpenTelemetry events, community and third-party plugin and marketplace names are the string
  `third-party` unless `OTEL_LOG_TOOL_DETAILS=1`; `plugin.scope` still reports origin (`org`, `user-local`); the installed
  event omits name fields for non-official plugins; the Analytics API names official and community plugins and reports
  others as `third-party` (lines 154-157).
- Sizes: none stated.
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: P43-64.
- Place: plugins_security.md, "Enforce plugin controls for your organization", "Find plugins in telemetry", lines
  138-157.

