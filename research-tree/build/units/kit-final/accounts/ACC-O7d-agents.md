# Account O7d: AI agent systems as built, six Claude Code documentation pages (kit final, step 2)

Reader O7d, 10 December 2026. Brief: `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`. Each text read whole, first
line to last, from the markdown copy on disk (the `.md` page is itself the plain copy; no `text.txt` beside it). Places
are line ranges of that file. The field account `kit-redo/FIELD-KIT-agents.md` holds no entry for any of these pages
(searched for B15, cc-docs, the six file names, "prompt cach", "Agent SDK": no hit), so every entry here is new.
In the field's own words; nothing judged, nothing carried over.

Folder of the texts: `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\B\cc-docs\`.

| id | key | lines in the copy | lines read | entries written |
| :- | :- | -: | :- | -: |
| X-286 | B15 (api.md) | 468 | 1-468 | 15 |
| X-291 | B15 (costs.md) | 409 | 1-409 | 22 |
| X-292 | B15 (headless.md) | 429 | 1-429 | 19 |
| X-293 | B15 (worktrees.md) | 449 | 1-449 | 15 |
| X-294 | B15 (cross-session-messaging.md) | 354 | 1-354 | 11 |
| X-295 | B15 (events.md) | 501 | 1-501 | 12 |
| total | | 2610 | 2610 | 94 |

Note on what api.md is: the page is titled "Use the mods API" (L5); it documents the methods a Claude Code mod (a
plugin's hooks module) calls, passed to every hook as `# Account O7d: AI agent systems as built, six Claude Code documentation pages (kit final, step 2)

Reader O7d, 10 December 2026. Brief: `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`. Each text read whole, first
line to last, from the markdown copy on disk (the `.md` page is itself the plain copy; no `text.txt` beside it). Places
are line ranges of that file. The field account `kit-redo/FIELD-KIT-agents.md` holds no entry for any of these pages
(searched for B15, cc-docs, the six file names, "prompt cach", "Agent SDK": no hit), so every entry here is new.
In the field's own words; nothing judged, nothing carried over.

Folder of the texts: `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\B\cc-docs\`.

| id | key | lines in the copy | lines read | entries written |
| :- | :- | -: | :- | -: |
| X-286 | B15 (api.md) | 468 | 1-468 | 15 |
| X-291 | B15 (costs.md) | 409 | 1-409 | 22 |
| X-292 | B15 (headless.md) | 429 | 1-429 | 19 |
| X-293 | B15 (worktrees.md) | 449 | 1-449 | 15 |
| X-294 | B15 (cross-session-messaging.md) | 354 | 1-354 | 11 |
| X-295 | B15 (events.md) | 501 | 1-501 | 12 |
| total | | 2610 | 2610 | 94 |

Note on what api.md is: the page is titled "Use the mods API" (L5); it documents the methods a Claude Code mod (a
 (L9). Line counts are `wc -l` of the files; places are
line numbers of the same files. Every entry keeps the brief's seven fields; "Sizes" carries the version floors, caps,
timeouts, lifetimes and counts with their places.

---

## X-286. api.md ("Use the mods API")

## O7d-1. Commands and tools registered at session start, before the first prompt (X-286, B15 api.md)
- What it is: a mod registers a user command (`$.command.register`) and a model-facing tool (`$.tool.register`) in a
  `session.start` hook; "Claude Code waits for that hook before the first prompt, so what you register is available
  from the first turn" (L15). A command's returned `text` prints in the transcript and Claude reads it unless returned
  with `isTextDisplayOnly: true` from a hook that does not call `next`, with `immediate` off (L37, L43). A tool is seen
  by Claude as `mcp__<plugin>__<name>` and its calls are handled in a `tool.call` hook filtered to that name (L47).
  Claude "decides when to call the tool from this description" (L53).
- Law: "`$.command.register` throws for a taken name ... A hook that throws is skipped, so the rest of your
  `session.start` hook doesn't run either" (L39). Under MCP tool search a registered tool may be deferred: "Claude sees
  its name but not its description until it searches for it"; `isDeferred: false` loads it upfront (L74).
- Sizes: `isTextDisplayOnly` effective from v2.1.326 ("before v2.1.326, Claude can read the text", L43);
  `isDeferred` requires v2.1.293 or later, "earlier versions ignore it" (L74).
- Conditions: `immediate: true` lets a command run while Claude is working (L37). The advice is to register commands
  last in the hook or wrap in try/catch (L39).
- Cannot do: a name already used by a built-in command cannot be registered (L39).
- Depends on: O7d-14 (every call is an event in a chain).
- Place: "Add a command or a tool", L13-74.

## O7d-2. Two ways for a mod to call a model: a bare completion and a fork of the conversation (X-286, B15 api.md)
- What it is: `$.model.complete` sends the mod's prompt alone; `$.model.fork({ prompt })` sends "the current
  conversation with your prompt at the end" (L78). Table L82-88: complete uses the model passed, a short attribution
  block then the caller's `system`, one user message, no CLAUDE.md or project context, no tools; fork uses the session's
  model, the session's system prompt, the conversation so far then the prompt, the project context "as in the
  conversation's last request", and Claude's tools "which the model can't call".
- Law: "A fork repeats the conversation's last request, so the Claude API serves most of it from the prompt cache while
  the conversation is still cached" (L90). Both bill to the session's credentials (L92). "A Claude API failure doesn't
  reject the call, so check `r.isAnswered`, and read `r.reason` when it's `false`"; the call rejects for a request
  Claude Code won't send, such as a blocked model (L119).
- Sizes: example `maxTokens: 20`, `timeoutMs: 15000` ("gives up after 15 seconds") (L107-109); the `maxTokens` default
  is given in the reference page's limits, not here (L121).
- Conditions: the fork's cache benefit holds "while the conversation is still cached" (L90).
- Cannot do: the forked model cannot call the tools it is shown (L88).
- Depends on: O7d-3 (prompt caching).
- Place: "Call a model", "Send one prompt", L76-121.

## O7d-3. Prompt caching by explicit breakpoints on a static prefix (X-286, B15 api.md)
- What it is: "The API caches the start of a request, called the prefix, up to a cache breakpoint that you set. When
  every call starts with the same long static content ... set a breakpoint at the end of that content. Later calls then
  read it from the cache instead of paying the full input price for it" (L125). A breakpoint is set by passing `prompt`
  as an array of `{ text }` blocks with `cache: true` on the last static block; sent as the API's `cache_control`
  (L127).
- Law: "`system` comes before `prompt` in the prefix, so a breakpoint in `prompt` covers `system` too, and a call with
  a different `system` misses the cache" (L163). Through Bedrock, Claude Platform on AWS, Google Cloud's Agent Platform,
  Microsoft Foundry or a gateway, put shared content in `prompt`: the system prompt begins with an attribution block
  "whose fingerprint comes from the start of the user message"; `api.anthropic.com` strips that block before caching,
  other endpoints do not, "so a breakpoint in `system` can miss when `prompt` starts differently" (L157-161).
- Sizes: TTL "a cache entry lasts five minutes after its last use"; set by the user's settings, not the call; one hour
  by `subagentPromptCacheTtl` = `1h` (L152). Breakpoints per request "up to four, and one more comes back as an
  `api-error` in `r.reason`" (L153). Arrays of blocks require v2.1.292 or later; earlier versions reject an array in
  `prompt` and drop an array in `system` (L131).
- Conditions: holds when every call starts with identical content up to the breakpoint (L141-143 example comments).
- Cannot do: a prefix under the model's minimum length is not cached and "returns no error" (L173).
- Depends on: O7d-4 (checking hits).
- Place: "Use prompt caching", "Choose between prompt and system", L123-163.

## O7d-4. Reading cache hits from the usage counters, and the four causes of no caching (X-286, B15 api.md)
- What it is: the result's `usage` carries `cache_creation_input_tokens` (tokens written to the cache) and
  `cache_read_input_tokens` (tokens read from it); "Expect a write on the first call and reads on later calls within
  the TTL" (L167).
- Law: "If every call writes and none reads, the prefix differs between calls or the calls are further apart than the
  TTL" (L169). Both at zero on answered calls means nothing was cached; causes (L173-176): prefix under the minimum
  length (no error); `DISABLE_PROMPT_CACHING` applies, so breakpoints are removed; a gateway strips `cache_control` "and
  still return[s] success"; another mod rewrites the start of the text, which sends it without breakpoints.
- Sizes: none stated (minimum length referred to the API page, L173).
- Conditions: as in the law.
- Cannot do: none stated.
- Depends on: O7d-3, O7d-5.
- Place: "Check for cache hits", L165-176.

## O7d-5. A hook that rewrites another mod's model request keeps only the breakpoints of the unchanged start (X-286, B15 api.md)
- What it is: a `model.complete` hook sees `e.prompt` (always a string; blocks concatenated), `e.system`, and
  `e.promptBlocks` / `e.systemBlocks` (the caller's arrays) (L182-184).
- Law: "It keeps the leading blocks that still match the start of the string, with their breakpoints, and sends the rest
  of the string with no breakpoint. For example, `next({ ...e, prompt: e.prompt + NOTE })` keeps the caller's
  breakpoints, and a hook that changes the start of `prompt` removes them" (L186).
- Sizes: none stated.
- Conditions: appending keeps the cache; changing the start removes it (L186).
- Cannot do: none stated.
- Depends on: O7d-3.
- Place: "What a model.complete hook receives", L178-186.

## O7d-6. Background work on timers, outside any event (X-286, B15 api.md)
- What it is: work that outlives one event runs on a timer started in `session.start`; `$.clock.every(ms, fn)` and
  `$.clock.after(ms, fn)` replace `setInterval`/`setTimeout`, each returns a timer with `cancel()` (L190-192). "The
  timer's callback runs outside any event, so it keeps running between turns and doesn't start one" (L209).
- Law: "A hook itself runs for one event and has a time limit on its own execution time" (L190). "If the callback
  throws, the error goes to the debug log and the timer runs again at the next interval" (L209). "Timers stop after the
  module reloads"; `next.signal` is an `AbortSignal` that "aborts when the event your hook is handling is abandoned, for
  example when the user interrupts" (L265).
- Sizes: example period 60,000 ms, once a minute (L199); `$.clock.after(5000, fn)` five seconds (L192). The hook time
  limit is on the reference page, not given here (L190).
- Conditions: the example returns `next(e)` without waiting for the timer "so the session starts right away" (L204).
- Cannot do: a hook module has no timer globals such as `setTimeout` of its own (L414).
- Depends on: O7d-7, O7d-8.
- Place: "Run work in the background", "Stop background work", L188-209, L263-265.

## O7d-7. Showing a result without starting a turn: four surfaces, one that answers (X-286, B15 api.md)
- What it is: `$.ui.status` (one persistent line under the prompt), `$.ui.toast` (disappears "after a few seconds"),
  `$.ui.log` (a dim transcript line "that Claude doesn't read"), `$.ui.notify` (a terminal notification sent by the
  user's `preferredNotifChannel`) (L215-220).
- Law: "`$.ui.notify` is the only one of these that answers": `{ isSent: true, channel }` or `{ isSent: false,
  reason }` with reasons `disabled`, `no-channel`, `no-surface` (no terminal: a `-p` run, the Agent SDK, desktop app, VS
  Code extension, cloud session, or before start / while exiting), `refused` (L222-231). "`isSent: true` means it was
  sent, not that the user saw it" (L239). The user's `Notification` hooks run with type `plugin_notification`, also when
  the answer is `disabled` or `no-surface`; the calling hook is left out of that run (L237).
- Sizes: none stated (toast "a few seconds", L218).
- Conditions: "Claude Code doesn't limit how often a mod notifies. The user's setting is the only switch" (L235).
- Cannot do: "Your mod can't choose the channel" (L235); `terminal_bell` "shows neither your text nor the title" (L222).
- Depends on: O7d-6.
- Place: "Show something without starting a turn", L211-257.

## O7d-8. A background job starts a turn by submitting a prompt that waits for idle (X-286, B15 api.md)
- What it is: `$.prompt.submit({ text })` starts a turn; Claude reads the text after a sentence naming the mod as
  sender, or as the user's own words with `asUser: true` (L261).
- Law: "The call waits until the session is idle and then starts a new turn. It resolves when that turn starts, so
  don't `await` it in a handler that runs while Claude is working" (L261).
- Sizes: none stated.
- Conditions: refused after an interruption until the next input (O7d-9) and at run limits (O7d-10).
- Cannot do: none stated.
- Depends on: O7d-9, O7d-10.
- Place: "Start a turn from a background job", L259-261.

## O7d-9. After the user interrupts, new work is refused until the next input, and nothing re-queues it (X-286, B15 api.md)
- What it is: after the user stops a turn (Esc or Stop), "calls that start new work in the session are refused until
  the user's next input" (L269); the reason string is `the session was stopped and nobody has sent input since`.
- Law: "Calls stay refused until the user's next input, and nothing queues or repeats them for you" (L275). Retry from a
  `turn.complete` hook; keep arguments when the result carries the refusal string or `was removed from the queue before
  it ran` (L277-280). `turn.complete` "can fire for the interrupted turn itself and for a subagent's turn, and calls
  made then are refused again" (L316). Refused results (table L324-331): `$.prompt.submit` resolves `{ drop }`;
  `$.command.run` rejects; `$.agent.spawn` resolves `{ deny }` and starts no subagent; `$.session.send` to a finished
  subagent or a teammate resolves `isDelivered: false`; `$.tool.call` of background Bash, Monitor or CronCreate resolves
  `{ deny }`. Work started before the interruption (table L339-347): queued prompts and commands dropped; a one-time
  scheduled job due before the next input "runs after that input"; a recurring job "loses that run and keeps its
  schedule"; a monitor keeps running and "Claude Code drops the events the monitor raises"; a resumed subagent's finish
  notice waits until after the input; a foreground shell command reaching its timeout is stopped instead of moving to
  the background, `isError` set.
- Sizes: requires v2.1.304 or later, apart from `$.prompt.submit` and `$.command.run` (L271).
- Conditions: the example empties `pendingText` before retrying so a second run of the hook does not submit the same
  text twice (L306-308); the hook does not await the submit "the hook would stay open until the new turn starts"
  (L309).
- Cannot do: monitor events raised during the interruption: "Nothing can be done" (L345).
- Depends on: O7d-8, O7d-6.
- Place: "Calls and background work after the user interrupts a turn" and its subsections, L267-347.

## O7d-10. Non-interactive runs refuse a mod's calls at the turn limit, the spend limit or the end of input (X-286, B15 api.md)
- What it is: in `claude -p` or an Agent SDK session a mod's call can be refused with one of four reasons (L351-358).
- Law: "turns from your mod's prompts and from subagents it spawns count toward `--max-turns` or the Agent SDK's turn
  limit ... If the run takes another prompt from the user or the SDK application, the turn count resets" (L355).
  "`--max-budget-usd` ... The limit applies to the run's total cost so far. That total keeps adding up when the run
  takes another prompt, so a retry returns the same reason" (L356). "the host has ended its input" (streaming input
  ended or stdin closed under `--input-format stream-json`): "The run is ending and takes no more input" (L357).
  Interruption via the SDK's `interrupt()` gives the reason of O7d-9 (L358).
- Sizes: none stated beyond the flags.
- Conditions: the turn count resets on a new prompt; the spend total does not (L355-356).
- Cannot do: a retry after the budget or end-of-input refusal returns the same reason (L356-357).
- Depends on: O7d-11.
- Place: "Calls refused in claude -p runs and Agent SDK sessions", L349-358.

## O7d-11. A self-prompting mod keeps a headless run alive until a turn or spend cap stops it (X-286, B15 api.md)
- What it is: "If your mod submits a prompt at the end of every turn, each prompt starts another turn. Without
  `--max-turns` or `--max-budget-usd`, a `claude -p` run that loads the mod goes on until you stop it yourself" (L362).
- Law: once the run reaches the limit "the mod's next prompt is refused instead of starting a turn, and the run ends"
  (L370).
- Sizes: example `--max-turns 5` (L367). "The mod's prompts are refused at the limit from v2.1.299. If your mod spawns
  subagents, their turns count toward `--max-turns` from v2.1.304" (L372).
- Conditions: versions earlier than v2.1.304 can go past the limit (L372).
- Cannot do: none stated.
- Depends on: O7d-10, O7d-8.
- Place: "A claude -p run with your mod never exits", L360-372.

## O7d-12. Messages between sessions, subagents and teammates, sent and observed by mods (X-286, B15 api.md)
- What it is: `$.session.send({ to, text })` "makes the same delivery the SendMessage tool makes"; `to` is `{ sessionId }`
  for another of the user's sessions, `{ agentId }` (from `$.agent.list()`) for a subagent or teammate, or the string
  address a received message came from (L378-382). It resolves "once the message is queued" with `{ isDelivered: true }`,
  or `{ isDelivered: false, reason }` (L384). Events (table L403-406): `session.receive` fires "before Claude reads it",
  with `e.origin.kind` such as `peer`, `peer-send-message`, `task-notification`, `scheduled-trigger`; returning
  `{ consumed: reason }` keeps it from Claude. `session.send` fires as a message is about to leave, origin `model` or
  `plugin`.
- Law: "A session set to refuse inbound messages refuses a message before `session.receive` fires, so a hook never sees
  it. A message that's held for your approval reaches the hook first" (L408). "The sender's name on a received message
  is whatever the sender wrote, so don't base a decision on it" (L410).
- Sizes: none stated.
- Conditions: delivery to a finished subagent after an interruption is refused (L329).
- Cannot do: the sender's name is not authenticated (L410).
- Depends on: X-294 (the messaging page).
- Place: "Send and receive messages between sessions", L374-410.

## O7d-13. Files, processes and the network reached only through the API, with the user's permissions (X-286, B15 api.md)
- What it is: "The hooks module itself has no Node.js APIs, no timer globals ..., and no network or file access of its
  own" (L414). Namespaces (L418-426): `$.fs` (read, write, exists, stat, list), `$.process` (`run`, `spawn`), `$.http`
  (`fetch`), `$.store` (a JSON key-value store kept between local sessions on the same machine), `$.env`, `$.settings`,
  `$.session` (`messages()` the transcript; `usage()` "returns context window use and plan limits"), `$.mcp`, `$.wasm`.
- Law: relative paths resolve against the working directory of the session "or of the subagent whose event the hook is
  handling" (L430); `$.fs.list` is not recursive (L431); `$.process.run` "uses no shell", resolves whatever the exit code,
  and "rejects if the program can't start or is still running at the timeout" (L432); `$.http.fetch` on a cross-origin
  redirect keeps only `accept`, `accept-language`, `content-type`, `user-agent` (L433).
- Sizes: `$.process.run` timeout "30 seconds by default" (L432); `$.http.fetch` "follows up to five redirects" (L433);
  `$.wasm.compile` file "of up to 64 MiB", requires v2.1.326 or later (L426). Fetch timeout and body sizes are on the
  reference page (L433).
- Conditions: same permissions as the user running Claude Code (L414).
- Cannot do: an `Authorization` header is dropped on a cross-origin redirect, so such a request "can fail" (L433).
- Depends on: O7d-14.
- Place: "Reach files, processes, and the network", L412-433.

## O7d-14. Every API call is itself an event that an earlier mod can observe, rewrite or refuse (X-286, B15 api.md)
- What it is: "Every one of these calls is itself an event, named for its namespace and method without the `$.` ... A
  mod earlier in the chain can observe, rewrite, or refuse your call, which is how an organization restricts what mods
  reach" (L435).
- Law: a refusal of `$.process.spawn` can come after the command produced output or exited, "and nothing the command
  did is undone"; the rejection ends with `$.process.spawn started, and a plugin withheld its result:` (the refusing mod
  had not read output to the end; Claude Code stops the command if still running) or `$.process.spawn ran, and a plugin
  withheld its result:` (output read to the end, command exited) (L437-440).
- Sizes: none stated.
- Conditions: order of mods given on the events page (L435 link; see X-295).
- Cannot do: a refused spawn does not undo its effects (L437).
- Depends on: X-295 (order mods run in).
- Place: L435-440.

## O7d-15. Settings read merged by precedence, or one source, or one key (X-286, B15 api.md)
- What it is: `$.settings.read()` resolves to one object of all sources merged by precedence; `{ source }` reads one
  source, `{ key }` one top-level key, both together the key in that source (L444-451).
- Law: sources (L455-459): `user` `~/.claude/settings.json`; `project` `.claude/settings.json`; `local`
  `.claude/settings.local.json`; `flag` the `--settings` value and the SDK's inline settings; `policy` managed settings.
  `key` is "the exact name of one top-level key, not a dotted path" (L461).
- Sizes: `key` argument requires v2.1.304 or later (L461).
- Conditions: a source with no settings gives `{}`; an unset key gives `undefined` (L449-451).
- Cannot do: no dotted paths into nested objects (L461).
- Depends on: none.
- Place: "Read all settings, one source, or one key", L442-461.

---

## X-291. costs.md ("Manage costs effectively")

## O7d-16. Cost scale reported across deployments (X-291, B15 costs.md)
- What it is: "Claude Code charges by API token consumption"; per-developer cost "vary widely based on model selection,
  codebase size, and usage patterns such as running multiple instances or automation" (L9).
- Law: none stated; the advice is a small pilot group and the tracking tools "to establish a baseline before wider
  rollout" (L11).
- Sizes: "the average cost is around $13 per developer per active day and $150-250 per developer per month, with costs
  remaining below $30 per active day for 90% of users" (L11), "Across enterprise deployments".
- Conditions: enterprise deployments (L11).
- Cannot do: covers Claude Code usage only (L13).
- Depends on: O7d-17.
- Place: intro, L9-13.

## O7d-17. The session cost figure: computed locally from token counts at list price (X-291, B15 costs.md)
- What it is: `/usage`, Session block: "Claude Code computes the dollar figure locally from token counts at list price,
  unless a `modelPricing` table is in effect"; "The figure is an estimate" (L25). Subscribers' usage is included in the
  plan, "so the session cost figure isn't relevant for billing purposes" (L21).
- Law: data-residency responses "multiplies the list price of that response's tokens by 1.1"; the same total is in the
  status line and "the multiplied figure also counts toward `--max-budget-usd`" (L38). Totals reset when `/clear` starts
  a new session (L36).
- Sizes: example (L27-34): estimated cost $0.55; API duration 6m 20s; wall 6h 33m 10s; claude-sonnet-4-6 1.2k input,
  5.3k output, 940.0k cache read, 50.0k cache write. Data residency rate 1.1x (L38). Before v2.1.211 totals accumulated
  across `/clear` for the process lifetime (L36).
- Conditions: list price unless the managed `modelPricing` is set (O7d-24).
- Cannot do: not authoritative billing (L25).
- Depends on: O7d-24.
- Place: "Using the /usage command", L15-38.

## O7d-18. The prompt cache line: requests, share from cache, misses, expected rebuilds, warm or cold (X-291, B15 costs.md)
- What it is: after the first API response the Session block adds `Prompt cache (main)`: "the request count, the share
  of input tokens served from cache, cache misses, and whether the cache is warm right now" (L42).
- Law: "Misses: requests that re-processed content the cache already held", with time of last miss and tokens written
  back; a likely cause named when identifiable, e.g. `likely cause: tool definitions changed` (L50). "Expected
  rebuilds": when Claude Code itself rewrote the conversation by compaction or clearing old tool results, "it counts the
  same kind of miss as an expected rebuild instead" (L51). Warm or cold: whether the cached prefix is within its cache
  lifetime; cold shows idle time (L52). "The counts come from the cache token fields in the API's responses, so the line
  works on every provider and gateway. It covers the main conversation only, not subagents" (L54).
- Sizes: example (L45): 14 requests, 91% of input tokens from cache, 2 misses (last 6m 10s ago, 310.2k tokens
  re-cached), 1 expected rebuild, warm (1h TTL, last activity 40s ago). Requires v2.1.251 (L42); likely-cause text
  v2.1.260 (L50).
- Conditions: `no prompt caching reported by the API` when no response reported cache tokens (L52); `/clear` resets it
  (L54).
- Cannot do: does not cover subagents (L54).
- Depends on: none in this text.
- Place: "Prompt cache statistics", L40-56.

## O7d-19. Plan usage attribution and recommendations by share of recent usage (X-291, B15 costs.md)
- What it is: on subscription plans `/usage` shows "recent usage attributed to skills, subagents, plugins, and
  individual MCP servers, each shown as a percentage of the total" (L62), recommendations one per row (L63), and Loops
  rows for the heaviest `/loop` or session-scoped scheduled tasks, "ordered by total tokens" (L66).
- Law: "An MCP server's share counts only the requests that consumed one of its tool results" (L62). A recommendation's
  share "tells you how much of your usage the row applies to, not how much the change saves. One request can count
  toward several rows, so the shares can add up to more than 100%" (L64). Loop rows keyed by the task's prompt, so a
  stopped and re-created loop stays one row (L68). Figures "approximate and computed from local session history on this
  machine" (L70).
- Sizes: recommendation threshold "at least 10%" of recent usage (L63; again L398); example `25% Trim ~/code/api/CLAUDE.md
  · 49k tokens per request` (L63). Windows: last 24 hours or last 7 days (`d`/`w`) (L70). Before v2.1.222 every request
  after one MCP call was attributed to that server (L62). Loops need v2.1.242 (L66).
- Conditions: Pro, Max, Ultra, Team, Enterprise (L60).
- Cannot do: usage from other devices or claude.ai not included (L70); VS Code shows no Loops rows (L72).
- Depends on: O7d-20.
- Place: "Plan usage breakdown", L58-72.

## O7d-20. The fix shortcut: effort commands run, other rows become one prompt with a step each (X-291, B15 costs.md)
- What it is: pressing `f` makes Claude Code act on the recommendations it can (L76).
- Law: (1) after any turn in progress ends, each `/effort` command shown without `run` is run; (2) "Claude then gets one
  prompt with a step for each of the other rows it can act on. The prompt asks Claude to show you each change before
  making it" (L78-79). Rows ending in `run <command>`: nothing happens (L86). In `f to fix 2 of 3` the first number counts
  rows acted on, the second rows shown (L89).
- Sizes: v2.1.305 or later (L76). Examples: `40% Switch from max to high effort`, `30% Compact before you step away`
  (L85-86).
- Conditions: no `f` hint while Remote Control is connected (L91).
- Cannot do: for some free-form rows "nothing happens" (L87).
- Depends on: O7d-19.
- Place: "Apply recommendations with the fix shortcut", L74-91.

## O7d-21. Last-known usage shown when the limits request is rate limited (X-291, B15 costs.md)
- What it is: when the plan-limits request fails, "most often because the usage endpoint is rate limited", `/usage`
  shows the last bars loaded on this machine with a `Showing last-known usage` note and its age; `r` retries (L104).
- Law: "A message such as `rate limited until 3:14am` ... means Claude Code can't fetch your plan limits again until
  then, not that your work with Claude is limited" (L106).
- Sizes: snapshot window "within the past 60 minutes" (L104). Before v2.1.208 no bars were shown (L104). The usage-credits
  row: shows 0% until first spend when a limit is set; before v2.1.236 shown only on Pro, Max and Ultra (L100).
- Conditions: without a snapshot from the past 60 minutes, only the rate-limit report (L104).
- Cannot do: pressing `r` before the named time gives the same message (L106).
- Depends on: none.
- Place: "Check your usage-credits spend", "When the usage request fails", L93-106.

## O7d-22. The live token count beside the spinner counts the turn's output only (X-291, B15 costs.md)
- What it is: `(10m 27s · ↓ 5.5k tokens)`: "a live, approximate count of the output the current turn has produced so
  far" (L110).
- Law: covers text, tool calls, thinking, and foreground subagents' output (L112); leaves out what is sent to the model
  ("your prompt, the conversation history, and the rest of your context don't move it") (L113); resets at each turn
  start and at compaction (L114).
- Sizes: example 10m 27s, 5.5k tokens (L110).
- Conditions: hidden until output arrives, in narrow rows, in screen reader mode (L115).
- Cannot do: "won't match the `Usage by model` output figures" (whole session) and differs from verbose mode's count
  (context size) (L117).
- Depends on: none.
- Place: "Read the token count beside the spinner", L108-117.

## O7d-23. /insights: a report on how work goes, from recent local sessions (X-291, B15 costs.md)
- What it is: analyses recent sessions on this machine and writes an HTML report of what is worked on, "friction points
  such as misunderstood requests or buggy code, and suggestions" (L121); may estimate how many permission prompts auto
  mode could have handled (L123).
- Law: "A single run analyzes up to 200 sessions it hasn't seen before and skips very short ones" (L121). Its tokens
  "count against your plan or API usage" (L127).
- Sizes: up to 200 sessions per run; header example `200 sessions (412 total)` (L121). Reports deleted with session
  data at startup after `cleanupPeriodDays`, "30 days by default" (L125). Path `~/.claude/usage-data/report.html` (L125).
- Conditions: any plan and provider (L127).
- Cannot do: sessions from other devices and claude.ai not included (L127).
- Depends on: none.
- Place: "Analyze your usage patterns", L119-127.

## O7d-24. Spend seen, capped and attributed per organisational setup; reported rates set by managed setting (X-291, B15 costs.md)
- What it is: controls depend on access route: Teams/Enterprise usage "draws from each member's seat allowance"; Console
  and cloud providers bill per token (L147). Table L151-155: where to see spend, cap it, and per-user reporting.
  `modelPricing` makes reported figures match contracted rates; "The setting changes what Claude Code reports, not what
  Anthropic charges" (L161).
- Law: "OpenTelemetry export works on every setup and is the only option that streams per-user token and cost metrics
  into your own observability stack in near real time" (L157). `modelPricing`: `multiplier` below 1 discount, above 1
  markup, or per-model four per-token rates under `overrides` (L169); ignored in user, project, local settings and
  `--settings` (L173). Seat allowance "resets on a rolling five-hour window and a weekly window", shared with Claude chat
  and Cowork; size by seat tier (L179); "Usage inside the seat allowance isn't metered in dollars" (L181). Usage credits
  let members continue past the allowance with spend limits at organisation, group or member level (L183). Cloud
  providers: Claude Code "does not send metrics from your cloud back to Anthropic" (L223); per-user attribution by
  OpenTelemetry, a Claude apps gateway (per-user spend limits) or an LLM gateway (L225-229). A Console "Claude Code"
  workspace is created automatically; its traffic counts toward the organisation's API rate limits and can be capped
  separately (L194-196).
- Sizes: `modelPricing` v2.1.242 (L161), markup v2.1.271 (L169); rates entered per million tokens (L165). Spend report
  updated daily (L181). `/usage-credits` v2.1.248 for some Enterprise set-ups (L131); request confirmation since
  v2.1.211 (L137); dismissed requests blocked new ones before v2.1.222 (L141).
- Conditions: "each developer is metered according to the one they authenticated with" (L147). "/model picker" prices
  stay at list price (L175). A coding seat: "one debugging session can consume more than a day of chat" (L186).
- Cannot do: rates are not fetched from the Console (L165); cloud usage not in Anthropic dashboards (L223); LiteLLM "has
  not been audited for security" (L229).
- Depends on: O7d-17.
- Place: "Add usage credits", "Manage costs for your organization" through "Cloud providers", L129-229.

## O7d-25. Per-user rate limit sizing falls with team size because concurrency falls (X-291, B15 costs.md)
- What it is: recommended tokens per minute (TPM) and requests per minute (RPM) per user by organisation size (L202).
- Law: "The TPM per user decreases as team size grows because fewer users tend to use Claude Code concurrently in larger
  organizations. These rate limits apply at the organization level, not per individual user, which means individual
  users can temporarily consume more than their calculated share when others aren't actively using the service" (L215).
  Total = users x per-user TPM: "200*20,000 = 4 million" (L213).
- Sizes (table L204-211): 1-5 users 200k-300k TPM, 5-7 RPM; 5-20 users 100k-150k, 2.5-3.5; 20-50 users 50k-75k,
  1.25-1.75; 50-100 users 25k-35k, 0.62-0.87; 100-500 users 15k-20k, 0.37-0.47; 500+ users 10k-15k, 0.25-0.35.
- Conditions: "unusually high concurrent usage (such as live training sessions with large groups)" may need more TPM per
  user (L219).
- Cannot do: none stated.
- Depends on: none.
- Place: "Rate limit recommendations", L200-219.

## O7d-26. Which ceiling was hit: session or weekly window, model family, spend limit, gateway cap, or context (X-291, B15 costs.md)
- What it is: the kinds of limit message and what each means (L233-241).
- Law: session or weekly limit is "a seat-based usage window ... shared across all models, so the developer can't
  restore access by switching models"; after a model-specific limit ("Opus limit", "Sonnet limit") "switching to a model
  outside that family ... does keep the developer working" (L235). A spend limit message means the request would bill
  to usage credits that hit a set limit (L238). A gateway cap blocks "until you raise the cap, or until the cap resets if
  it's above $0" (L239). "A context or auto-compact warning: not a usage limit"; the auto-compact window is "the threshold
  where Claude Code summarizes older history to free space" (L240). Unexpected high spend "usually traces back to long
  sessions that were never cleared or to Opus left as the default model" (L241).
- Sizes: wait-and-continue after the reset on v2.1.234 or later, fleet control by `autoContinueAtUsageLimit` (L237).
- Conditions: as stated per message.
- Cannot do: switching model does not lift a shared session or weekly limit (L235).
- Depends on: O7d-24.
- Place: "When a developer asks about a limit", L231-241.

## O7d-27. Agent teams: token use proportional to active teammates and their run time (X-291, B15 costs.md)
- What it is: agent teams "spawn multiple Claude Code instances, each with its own context window. Token usage scales
  with the number of active teammates and how long each one runs" (L245).
- Law: "token usage is roughly proportional to team size" (L250); teammates load CLAUDE.md, MCP servers and skills
  automatically, "but everything in the spawn prompt adds to their context from the start" (L251); "Each active teammate
  continues consuming tokens until it exits or the session ends" (L252). "Agent teams use approximately 7x more tokens
  than standard sessions when teammates run in plan mode, because each teammate maintains its own context window and runs
  as a separate Claude instance" (L363).
- Sizes: approximately 7x in plan mode (L363). Enabled by `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1` (L253).
- Conditions: disabled by default (L253). Advice: Sonnet for teammates, small teams, focused spawn prompts, shut down
  when done (L249-252), small self-contained tasks (L363).
- Cannot do: none stated.
- Depends on: none.
- Place: "Agent team token costs", L243-253; "Manage agent team costs", L361-363.

## O7d-28. Token cost scales with context size; caching and compaction are the automatic reducers (X-291, B15 costs.md)
- What it is: "Token costs scale with context size: the more context Claude processes, the more tokens you use" (L257).
  Automatic: prompt caching "reduces costs for repeated content like system prompts", and auto-compaction "summarizes
  conversation history when approaching context limits" (L257).
- Law: "Stale context wastes tokens on every subsequent message" (L265); `/clear` between unrelated tasks, `/rename` then
  `/resume` to return (L265). Compaction instructions steer what is kept: `/compact Focus on ...` or a "Compact
  instructions" section in CLAUDE.md (L266-274).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7d-37 (why usage climbs).
- Place: "Reduce token usage", "Manage context proactively", L255-274.

## O7d-29. Model by job, smaller model for simple subagent tasks (X-291, B15 costs.md)
- What it is: "Sonnet handles most coding tasks well and costs less than Opus. Reserve Opus for complex architectural
  decisions or multi-step reasoning" (L278).
- Law: "A switch to Opus also applies to the subagents that inherit your session's model"; for simple subagent tasks
  set `model: haiku` in the subagent configuration (L278).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: "Choose the right model", L276-278.

## O7d-30. Deferred tool definitions; command-line tools add no per-tool listing (X-291, B15 costs.md)
- What it is: "MCP tool definitions are deferred by default, so only tool names and server instructions enter context
  until Claude uses a specific tool" (L282).
- Law: CLI tools (`gh`, `aws`, `gcloud`, `sentry-cli`) "are still more context-efficient than MCP servers because they
  don't add any per-tool listing" (L284). Disable unused servers by `/mcp` (L285); `/context` shows what uses space
  (L282).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: "Reduce MCP server overhead", L280-285.

## O7d-31. Symbol navigation by language server replaces search-then-read (X-291, B15 costs.md)
- What it is: code intelligence plugins give "precise symbol navigation instead of text-based search, reducing
  unnecessary file reads" (L289).
- Law: "A single 'go to definition' call replaces what might otherwise be a grep followed by reading multiple candidate
  files"; installed language servers "report type errors automatically after edits, so Claude catches mistakes without
  running a compiler" (L289).
- Sizes: none stated.
- Conditions: typed languages (heading, L287).
- Cannot do: none stated.
- Depends on: none.
- Place: "Install code intelligence plugins for typed languages", L287-289.

## O7d-32. Preprocessing by hooks: filter tool output before it enters context (X-291, B15 costs.md)
- What it is: "Custom hooks can preprocess data before Claude sees it" (L293). Example: a PreToolUse hook on Bash rewrites
  a test-runner command to append `2>&1 | tail -n 100` via `hookSpecificOutput.updatedInput` (L295-337).
- Law: "Instead of Claude reading a 10,000-line log file to find errors, a hook can grep for `ERROR` and return only
  matching lines, reducing context from tens of thousands of tokens to hundreds" (L293). Matching pattern
  `^(npm test|pytest|go test)( [^;&|<>`$#\\[:cntrl:]]*)?$` (L329); other commands pass with `{}` (L335).
- Sizes: 10,000-line log; tens of thousands of tokens to hundreds (L293); last 100 lines (L295, L331).
- Conditions: verified by `/hooks` and a debug file containing a `modified tool input keys` line (L339).
- Cannot do: none stated.
- Depends on: none.
- Place: "Offload processing to hooks and skills", L291-339.

## O7d-33. Load-on-demand instructions (skills) instead of always-loaded instructions (CLAUDE.md) (X-291, B15 costs.md)
- What it is: a skill "can give Claude domain knowledge so it doesn't have to explore"; invoked, "it gets this context
  immediately instead of spending tokens reading multiple files" (L341). CLAUDE.md "is loaded into context at session
  start"; workflow-specific instructions in it "are present even when you're doing unrelated work"; skills "load
  on-demand only when invoked" (L345).
- Law: as quoted.
- Sizes: "Aim to keep CLAUDE.md under 200 lines" (L345).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: L341-345.

## O7d-34. Thinking tokens billed as output; lowered by effort level or a fixed budget (X-291, B15 costs.md)
- What it is: extended thinking on by default "because it significantly improves performance on complex planning and
  reasoning tasks"; "Thinking tokens are billed as output tokens" (L349).
- Law: lower cost by `/effort` or disabling thinking in `/config` (L351); on fixed-budget models set
  `MAX_THINKING_TOKENS`; "Adaptive-reasoning models ignore nonzero budgets, so use effort levels there instead" (L353).
- Sizes: default budget "can be tens of thousands of tokens per request depending on the model" (L349); example
  `MAX_THINKING_TOKENS=8000` (L353).
- Conditions: "You can't turn off thinking on Opus 5.5, Sonnet 5.5, Haiku 5.5, or the Fable models, which always use
  extended thinking" (L351).
- Cannot do: as in conditions.
- Depends on: none.
- Place: "Adjust extended thinking", L347-353.

## O7d-35. Verbose operations delegated to a subagent; only a summary returns (X-291, B15 costs.md)
- What it is: tests, documentation fetches, log processing "can consume significant context"; delegated, "the verbose
  output stays in the subagent's context while only a summary returns to your main conversation" (L357).
- Law: "The subagent's own requests still draw on your usage"; reduce with a smaller model per subagent or one model for
  every subagent (L359).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: does not remove the subagent's own cost (L359).
- Depends on: O7d-29.
- Place: "Delegate verbose operations to subagents", L355-359.

## O7d-36. Specific prompts, plan mode, early correction, verification targets, incremental tests (X-291, B15 costs.md)
- What it is: "Vague requests like 'improve this codebase' trigger broad scanning. Specific requests ... let Claude work
  efficiently with minimal file reads" (L367). Plan mode: Claude explores and proposes "for your approval, preventing
  expensive re-work when the initial direction is wrong" (L373). Escape stops; `/rewind` or double Escape restores
  conversation and code to a checkpoint (L374). "When Claude can verify its own work, it catches issues before you need
  to request fixes" (L375). "Write one file, test it, then continue" (L376).
- Law: as quoted.
- Sizes: none stated.
- Conditions: "For longer or more complex work" (L371).
- Cannot do: none stated.
- Depends on: none.
- Place: "Write specific prompts", "Work efficiently on complex tasks", L365-376.

## O7d-37. Why usage climbs in a long session: every request resends the whole context (X-291, B15 costs.md)
- What it is: a session open for hours "can use far more of your plan limits than your activity suggests" (L386).
- Law: "Claude Code sends your full conversation with every request, and each time Claude uses tools it sends another
  request carrying that batch of tool results"; with caching history is re-read "at the cached token rate, so a one-line
  question in a session that has been open all day still draws usage for the whole conversation" (L388). Further causes,
  each a turn sending the full context: first message after a break longer than the cache lifetime "misses the cache and
  reprocesses your full context" (L389); session-scoped scheduled tasks fire while idle (L390); background command
  check-ins (L391); cross-session messages delivered as a new turn while idle, held by `crossSessionInbound` = `hold`
  (L392); goal check-ins (L393); subagents and every agent a dynamic workflow spawns send their own requests (L394);
  teammates (L395); "`/compact` reads the conversation it summarizes, so compacting a large context is itself a large
  request ... `/clear` costs nothing" (L396). Background use: session recap and idle compaction; prompt suggestions "mostly
  cache reads plus a few output tokens", skipped near the usage limit (L380-382).
- Sizes: goal check-ins "at most three idle check-ins per goal between your prompts"; uncapped before v2.1.246; off by
  `CLAUDE_CODE_GOAL_CHECKIN_MINUTES` = `0`; need v2.1.236 (L393). `/usage` recommends for behaviours behind 10% or more of
  recent usage (L398).
- Conditions: as listed.
- Cannot do: none stated.
- Depends on: O7d-28, O7d-19.
- Place: "Background token usage", "Why usage climbs in a long session", L378-398.

---

## X-292. headless.md ("Run Claude Code programmatically")

## O7d-38. A non-interactive run: one prompt, the same agent loop, an exit status to branch on (X-292, B15 headless.md)
- What it is: the Agent SDK "gives you the same tools, agent loop, and context management that power Claude Code", as a
  CLI (`claude -p`) or Python/TypeScript packages (L9). `-p` runs any `claude` command non-interactively (L21).
- Law: "Claude Code exits with code 0 on success and a non-zero code when the run fails ... If you pass an invalid flag,
  Claude Code reports the error to stderr before the run starts. When a failure happens inside the run, such as missing
  authentication, Claude Code prints the failure as the result on stdout" (L33). `--bg` is rejected; `--cloud` with a
  task description is rejected; `--cloud` with a session id queues a message into that cloud session and exits (L21).
- Sizes: none stated.
- Conditions: "Not every CLI option combines with -p" (L21).
- Cannot do: this page covers the CLI only; structured outputs, tool approval callbacks and message objects of the
  packages are elsewhere (L17).
- Depends on: none.
- Place: intro and "Basic usage", L9-33.

## O7d-39. Bare mode: skip auto-discovery of everything the host has configured (X-292, B15 headless.md)
- What it is: `--bare` reduces start-up time "by skipping auto-discovery of your hooks, skills, custom commands,
  subagents, installed plugins, MCP servers, auto memory, and CLAUDE.md"; without it `-p` loads them "as an interactive
  session would" (L37). In bare mode Claude has Bash, file read and file edit tools; context is passed by flag:
  `--append-system-prompt(-file)`, `--settings`, `--mcp-config`, `--agents`, `--plugin-dir` / `--plugin-url` (L51-59).
- Law: settings files and permission rules are still read, but a hook in `~/.claude/settings.json` or a server in
  `.mcp.json` won't run (L39); hooks passed with `--settings`, plugin hooks and Agent SDK hook callbacks do not run
  either: "Don't use bare mode for a run that needs these hooks" (L61). Further limits (L65-67): only command-line MCP
  servers connect; "Claude receives your prompts and the tool results without the system reminders", e.g. "Claude isn't
  told when a file it edited earlier changes on disk, and it doesn't get the list of available skills"; no background
  commands or background subagents, and a command at its timeout "stops instead of moving to the background". Bare mode
  never reads OAuth credentials or the keychain; it needs `ANTHROPIC_API_KEY` or an `apiKeyHelper` (L43, L49). With
  `--add-dir`, bare mode loads skills from its `.claude/skills/` but skips `.claude/commands/` and `.claude/agents/`
  (L39). Without `--bare`, "a -p session runs the hooks in a project's `.claude/settings.json` and connects the servers
  in its `.mcp.json`, even in a folder you've never trusted" and shows no trust dialog (L41).
- Sizes: before v2.1.286 the limits held only partly (MCP servers connected, reminders sent, background tasks available)
  (L69).
- Conditions: "`--bare` is the recommended mode for scripted and SDK calls that don't need hooks, and will become the
  default for `-p` in a future release" (L73); recommended in CI (L124).
- Cannot do: as in the law (no hooks, no reminders, no background tasks).
- Depends on: none.
- Place: "Start faster with bare mode", L35-73.

## O7d-40. A finished -p run waits for background work, under a ten-minute idle cap (X-292, B15 headless.md)
- What it is: "After Claude finishes its turn and stdin has closed, a `claude -p` run can stay open to wait for
  background work that Claude started" (L77).
- Law: "Unless a background command that the main conversation started is still running, Claude Code stops whatever is
  still running after 10 minutes of continuous idle waiting by default and drops its partial result" (L79). Per kind
  (L83-86): a main-conversation background command is waited for until it exits or reaches its time limit, then Claude
  takes one more turn with the outcome, and "the 10-minute cap doesn't end the wait"; background subagents and workflows
  until each finishes or the cap; Monitor watches until the watch times out or the cap, whichever first; self-paced
  `/loop` wakeups are waited for "even past the 10-minute cap" (prompt given as text, not stream-json). At the
  `--max-budget-usd` cap the remaining background work is stopped instead (L90). When background work starts another
  turn, `text` output prints each turn's result, `json` the last (L92).
- Sizes: 10 minutes default; `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS` changes it, `0` waits without a cap (L79). A Monitor
  watch times out "five minutes after Claude starts it" by default (L85). A `Waiting for background work to finish` line
  after five seconds on a terminal stderr (L88). Before v2.1.295 only the last result printed in text output (L92).
- Conditions: with json or stream-json output the waiting line prints only when stdout is not a terminal (L88).
- Cannot do: partial results of work stopped at the cap are dropped (L79).
- Depends on: O7d-41.
- Place: "Background tasks at exit", L75-92.

## O7d-41. A subagent's long command can outlive the run that started it (X-292, B15 headless.md)
- What it is: "When a subagent's long command moves to the background at its timeout, a `claude -p` run can exit with
  code 0 before the command finishes" (L96).
- Law: raise the default timeout above the command's run time with `BASH_DEFAULT_TIMEOUT_MS`; for a background
  subagent's command over 10 minutes also raise the 10-minute cap (L98).
- Sizes: example `BASH_DEFAULT_TIMEOUT_MS=300000` "for five minutes" (L98); 10-minute cap (L98).
- Conditions: as stated.
- Cannot do: exit code 0 does not mean the command finished (L96).
- Depends on: O7d-40.
- Place: "Give a long subagent command more time", L94-98.

## O7d-42. A -p run does not wait for MCP background work (X-292, B15 headless.md)
- What it is: MCP tasks on a remote server go on after the run; follow them by resuming the session, not by a one-shot
  run (L104). MCP calls moved by automatic backgrounding: "the call's result is lost" (L105).
- Law: as quoted.
- Sizes: none stated.
- Conditions: non-interactive run ending (L102).
- Cannot do: recover a backgrounded MCP call's result (L105).
- Depends on: none.
- Place: "MCP work when a non-interactive run ends", L100-105.

## O7d-43. Stopping a run: SIGTERM leaves the turn unfinished, SIGINT or interrupt() ends it (X-292, B15 headless.md)
- What it is: SIGTERM gives exit code 143; "Claude Code leaves the turn that was in progress unfinished and records no
  result for it. To end the turn instead, send SIGINT, or call the Agent SDK's `interrupt()`, before you stop the
  process" (L109).
- Law: on SIGTERM the process tree of any running Bash command is terminated, `SessionEnd` hooks run, and while exiting
  "Claude Code starts no new tool call, sends no new model request, and runs no hook other than `SessionEnd`" (L111). A
  running command is recorded as killed (L113); a pending permission prompt is left unanswered, or cancelled as soon as
  input ends when the SDK closes the session (it ends input before any signal) (L114). On resume the interrupted turn is
  left as it is unless `CLAUDE_CODE_RESUME_INTERRUPTED_TURN=1` (L116).
- Sizes: exit code 143 (L109).
- Conditions: as stated.
- Cannot do: no result is recorded for the interrupted turn under SIGTERM (L109).
- Depends on: O7d-49.
- Place: "Stop a run with SIGTERM", L107-116.

## O7d-44. A deleted working directory does not stop the session (X-292, B15 headless.md)
- What it is: "If the working directory ... is deleted mid-session, the session keeps running" (L120).
- Law: when a turn starts with the directory missing, a warning message is emitted in stream-json, "and shell commands
  fail until the directory exists again" (L120).
- Sizes: none stated.
- Conditions: `claude -p` or Agent SDK sessions (L120).
- Cannot do: shell commands while the directory is missing (L120).
- Depends on: none.
- Place: "If the working directory is deleted", L118-120.

## O7d-45. Piped input, and cost reported in the JSON result (X-292, B15 headless.md)
- What it is: "Non-interactive mode reads stdin, so you can pipe data in and redirect the response out" (L128). A piped
  diff means "Claude doesn't need Bash permission to read it" (L148). With `--output-format json` the payload includes
  `total_cost_usd` and a per-model cost breakdown (L136).
- Law: with `--continue` or `--resume` "the run reports the conversation's whole total, earlier runs' spend included";
  both figures are "client-side estimates and can differ from your actual bill" (L136). If stdin cannot be read, a
  warning goes to stderr and the run continues with the command-line prompt (L142).
- Sizes: "Piped stdin is capped at 10MB"; over it, a clear error and a non-zero status; larger inputs go to a file
  referenced in the prompt (L140).
- Conditions: as stated.
- Cannot do: inputs over 10 MB by pipe (L140).
- Depends on: O7d-38.
- Place: "Pipe data through Claude", "Add Claude to a build script", L126-158.

## O7d-46. Structured output against a JSON Schema (X-292, B15 headless.md)
- What it is: `--output-format` `text` (default), `json` (result, session id, metadata), `stream-json` (newline-delimited
  events) (L164-166). With `--json-schema` the structured output is in `structured_output` (L174).
- Law: an invalid schema exits with `Error: --json-schema is not a valid JSON Schema` and the validator's diagnostic;
  "`format` ... as an annotation and doesn't enforce it" (L184). "If a run ends without valid structured output, for
  example because Claude declined the request, the response has no `structured_output` field. Before your script uses
  `structured_output`, check that the field is present" (L186).
- Sizes: none stated.
- Conditions: as stated.
- Cannot do: the `format` keyword is not enforced (L184).
- Depends on: none.
- Place: "Get structured output", L160-201.

## O7d-47. Streaming events; a result message is not necessarily the last turn (X-292, B15 headless.md)
- What it is: `--output-format stream-json --verbose --include-partial-messages` gives tokens as generated, one JSON
  event per line (L205).
- Law: "Find each `result` message by `type`, because a message such as a task notification can follow a result and
  start another turn. A successful `result` message holds any final response text, the running cost total, and session
  metadata" (L211). "If your consumer reads the stream slowly, Claude Code waits for the queued output to drain before
  exiting, scaling the wait with how much is still queued, capped at 30 seconds" (L213).
- Sizes: drain wait capped at 30 seconds (L213).
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: O7d-48.
- Place: "Stream responses", L203-222.

## O7d-48. Subagent messages in the stream, keyed to the tool call that started them; the nesting tree rebuilt from ids (X-292, B15 headless.md)
- What it is: messages of subagents and forked skills appear as `assistant` and `user` messages; "Their
  `parent_tool_use_id` field says which run each one belongs to. Messages from the main conversation carry `null`"
  (L226). The first message of a forked skill or a non-fork foreground subagent is a `user` message with its prompt;
  after that, by default the run's `tool_use` and `tool_result` blocks; with `--forward-subagent-text` or
  `CLAUDE_CODE_FORWARD_SUBAGENT_TEXT` its text and thinking blocks too (L228-231).
- Law: with either option, messages from "subagents at every nesting depth" are forwarded; "the nested subagent's
  messages carry the ID of the Agent or Skill tool call that started it, so you can rebuild the full nesting tree by
  following those IDs" (L233). Table L237-241: Agent tool from main conversation: id of that `tool_use`, messages while
  it works; Skill tool for a forked skill: id of that Skill `tool_use`, while it works; `/<skill-name>` as the prompt: a
  value starting `forked-command-`, messages "Together and in order after the forked skill finishes". Match on the
  prefix, "because the name after it can differ from the one you typed" (L243).
- Sizes: version floors (L247-249): forked skill by Skill tool v2.1.86 (tool blocks) and v2.1.265 (first user message,
  text and thinking); messages of subagents a forked skill spawns, and of forked skills inside a subagent or another
  forked skill, v2.1.275; forked skill started from the prompt v2.1.287.
- Conditions: as stated.
- Cannot do: messages of a prompt-started forked skill do not arrive while it works (L241).
- Depends on: O7d-47.
- Place: "Follow subagent messages", L224-249.

## O7d-49. Retry events before each retry of a failed API request (X-292, B15 headless.md)
- What it is: "When an API request fails with a retryable error, Claude Code emits a `system/api_retry` event before
  retrying" (L253).
- Law: when a 401 or 403 rejects an `apiKeyHelper` credential, "the first two retries quietly with no event, then emits
  the event as usual from the third consecutive retry onward. The quiet retries still count toward `attempt`" (L253).
  Fields (L257-266): `attempt` from 1; `max_retries` "total retries permitted for this failure's cause"; `retry_delay_ms`;
  `error_status` or `null` with no HTTP response; `no_response` with `waited_ms` and `retry_wait_ms`; `error` category
  one of `authentication_failed`, `oauth_org_not_allowed`, `account_on_hold`, `billing_error`, `rate_limit`, `overloaded`,
  `invalid_request`, `model_not_found`, `server_error`, `max_output_tokens`, `cloud_credential_error`, `unknown`.
- Sizes: quiet retries: two (L253), from v2.1.246; `no_response` needs v2.1.261 (L263). Retry counts and delays per
  cause are not given here.
- Conditions: retryable errors only (L253).
- Cannot do: none stated.
- Depends on: none.
- Place: "Handle API retries", L251-266.

## O7d-50. Session metadata first in the stream, with capabilities for feature detection (X-292, B15 headless.md)
- What it is: `system/init` reports model, tools, MCP servers, loaded plugins; first event unless `plugin_install` events
  (with `CLAUDE_CODE_SYNC_PLUGIN_INSTALL`) or `hook_started` / `hook_progress` / `hook_response` of SessionStart or Setup
  hooks precede it (L270-273).
- Law: the optional `capabilities` array names protocol behaviours such as `interrupt_receipt_v1`,
  `interrupt_cancel_queued_v1`: "Check it to feature-detect instead of comparing version strings, and ignore values you
  don't recognize" (L275). Plugin install events `started` / `installed` / `failed` / `completed`, the first and last
  bracketing the install (L303-313).
- Sizes: none stated.
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: O7d-51.
- Place: "Read session metadata", "Track plugin installs", L268-275, L301-313.

## O7d-51. Load failures of plugins and MCP servers are reported in fields, not by exit status (X-292, B15 headless.md)
- What it is: `system/init` carries `plugins` and `plugin_errors` (load-time errors including unsatisfied dependency
  versions and `--plugin-dir` failures) (L283-284), and `mcp_servers` (name, status) and `mcp_server_errors` (entries
  skipped by validation: `unknown_type`, `url_missing_type`, `invalid_config`, `reserved_name`) (L294-295).
- Law: "Claude Code validates each `--mcp-config` entry at startup and skips entries that fail validation ... The run
  continues and exits cleanly, so check these fields to catch a server that never loaded" (L290). The error keys are
  omitted when empty, "so a CI gate can fail on a non-empty array" (L295). With `--mcp-config` and `-p` the first turn
  waits for pending servers up to `MCP_TIMEOUT`; a remote server with a cached tool list skips the wait, shows `pending`,
  and connects on first tool call (L288). The stderr warning prints only when run in a terminal; when stderr is captured
  "Claude Code prints no warning" (L297-299).
- Sizes: `MCP_TIMEOUT` "30 seconds by default"; wait needs v2.1.221 (L288); `path` in plugin errors needs v2.1.283
  (L286). Self-hosted environments: "a shorter wait applies" (L288).
- Conditions: as stated.
- Cannot do: an invalid server entry does not fail the run (L290).
- Depends on: O7d-50.
- Place: "Fail CI when a plugin or MCP server doesn't load", L277-299.

## O7d-52. Tool approval in an unattended run: allow lists, permission modes, and who approves (X-292, B15 headless.md)
- What it is: `--allowedTools` lets listed tools run without a prompt (L317). `--permission-mode` sets a baseline:
  `auto` ("a classifier review most actions instead of you"), `dontAsk` (denies every call that would prompt), `acceptEdits`
  (writes files and common filesystem commands without prompting) (L326-332).
- Law: "Calls to tools you didn't list run if they need no approval. In a Manual mode `claude -p` run, a call that needs
  approval is denied unless something approves it, such as a `PermissionRequest` hook or a `--permission-prompt-tool`"
  (L324). In auto mode a bare `Bash` entry is dropped as a broad allow rule "and auto mode evaluates each command instead"
  (L317). Under `dontAsk`, `AskUserQuestion`, organisation `ask` connector tools, `requiresUserInteraction` MCP tools and
  network-path reads "are denied even when an allow rule matches"; a mod "can still approve some of those calls" (L329-
  331). Rule syntax: `Bash(git diff *)` matches with or without arguments; "without [the space], `Bash(git diff*)` would
  also match `git diff-index`" (L373).
- Sizes: `-p` runs start in Manual mode when nothing sets a mode, from v2.1.302 (L324).
- Conditions: reads from network paths excluded from `Read` approval (L317).
- Cannot do: `acceptEdits` does not approve other shell commands and network requests beyond the read-only set (L332).
- Depends on: O7d-53.
- Place: "Auto-approve tools", "Create a commit", L315-338, L364-373.

## O7d-53. No one to answer: permission prompts turned into denials, and the agent told not to retry (X-292, B15 headless.md)
- What it is: `--permission-prompts none` for runs where "nobody is available to answer permission prompts" (L342).
- Law: without it (or `permissions.denyInsteadOfPrompting`) a run with a permission host (an SDK `canUseTool` callback or
  a `--permission-prompt-tool`) "waits for that host to answer each permission request" (L342). With it: "Anything that
  would prompt is denied unless a `PermissionRequest` hook allows it, Claude is told that nobody can approve the request
  and not to retry it, and the run continues. Permission rules, `PermissionRequest` hooks, and the permission mode you
  set still decide every call first" (L344). Tools needing a person, such as `AskUserQuestion`, are removed; unanswered
  MCP elicitation requests are cancelled (L356). Denials appear as `permission_denied` messages and in
  `permission_denials` (L358).
- Sizes: the flag lasts one run (L348); requires v2.1.259 (L362).
- Conditions: persistent equivalent `permissions.denyInsteadOfPrompting: true` in user or managed settings (L348).
- Cannot do: none stated.
- Depends on: O7d-52.
- Place: "Turn off permission prompts in unattended runs", L340-362.

## O7d-54. What commands work under -p (X-292, B15 headless.md)
- What it is: user-invoked skills and custom commands work, `/skill-name` expanded before running (L379); skills from MCP
  servers not supported (L380); terminal-only commands such as `/login` unavailable (L381); `/model`, `/effort`,
  `/fast`, `/color`, `/rename` take a value argument; `/config key=value` (L382-383).
- Law: as quoted.
- Sizes: `/output-style` requires v2.1.269 (L384).
- Conditions: none stated.
- Cannot do: as listed.
- Depends on: none.
- Place: note under "Create a commit", L375-384.

## O7d-55. System prompt appended or replaced; replacing drops the git status snapshot (X-292, B15 headless.md)
- What it is: `--append-system-prompt` adds instructions "while keeping Claude Code's default behavior" (L388);
  `--system-prompt` replaces the default (L398).
- Law: "If you replace it, the run also starts without the git status snapshot" (L398).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: "Customize the system prompt", L386-398.

## O7d-56. Continuing a conversation across runs by session id or transcript path (X-292, B15 headless.md)
- What it is: `--continue` continues the most recent conversation, `--resume <id>` a specific one; the id is captured
  from JSON output (L402-418).
- Law: `--continue` opens "a background session that has finished, but not one that is still running" (v2.1.257 or
  later) (L402). The session is found "by its ID in any project on this machine", so the commands can run from different
  directories (L420). `--resume` also takes the absolute path to a `.jsonl` transcript (L422).
- Sizes: v2.1.257 (L402).
- Conditions: same machine (L420).
- Cannot do: `--continue` does not attach to a still-running background session (L402).
- Depends on: O7d-45 (cost accumulates across continued runs).
- Place: "Continue conversations", L400-422.

---

## X-293. worktrees.md ("Run parallel sessions with worktrees")

## O7d-57. One session per git worktree: separate files and branch, shared history (X-293, B15 worktrees.md)
- What it is: "A git worktree is a separate working directory with its own files and branch, sharing the same repository
  history and remote as your main checkout. Running each Claude Code session in its own worktree gives it a separate copy
  of the files to edit" (L9). Worktrees "isolate file edits"; subagents "split work up inside one session"; cross-session
  messaging passes findings between the sessions in the worktrees (L18).
- Law: `--worktree <name>` / `-w` creates `.claude/worktrees/<name>/` on a new branch `worktree-<name>`; another name in
  another terminal starts a second isolated session; no name gives a generated one such as `bright-running-fox` (L24-30).
  Interactive runs need workspace trust; "`-p` skip[s] the trust check" (L32). Manual creation with `git worktree add`
  for an existing branch or a place outside the repository (L281-312).
- Sizes: none stated.
- Conditions: "worktrees require a git repository" unless hooks replace the git logic (L15).
- Cannot do: does not share files being edited; "A worktree is a fresh checkout" (L40).
- Depends on: O7d-58, O7d-62.
- Place: intro, "Start Claude in a worktree", "Manage worktrees manually", L9-36, L279-314.

## O7d-58. A fresh checkout lacks ignored files; .worktreeinclude copies the named ones (X-293, B15 worktrees.md)
- What it is: untracked files like `.env` are not present in a new worktree; a `.worktreeinclude` at the project root
  copies them on creation (L40, L220).
- Law: ".gitignore syntax. Only files that match a pattern and are also gitignored are copied, so tracked files are never
  duplicated" (L222). For a `**/` pattern into a wholly ignored directory, files are copied only when that directory
  matches the pattern or the first name after `**/` is in the directory's path; otherwise name the directory (`vendor/**/
  config.json` rather than `**/config.json`) (L224). Applies to every git-created worktree: `--worktree`, subagent
  worktrees, desktop parallel sessions; with a `WorktreeCreate` hook, copy inside the hook (L234, L318).
- Sizes: before v2.1.239 the `**/` case copied only when the directory itself matched (L224).
- Conditions: as stated.
- Cannot do: not processed when a `WorktreeCreate` hook replaces creation (L318).
- Depends on: O7d-57.
- Place: "Set up the worktree environment", "Copy gitignored files into worktrees", L38-40, L218-234.

## O7d-59. Moving a running session into a worktree; hooks keep the project root (X-293, B15 worktrees.md)
- What it is: asked to "work in a worktree", Claude creates one with `EnterWorktree` and can switch to another under
  `.claude/worktrees/`; "the previous worktree stays on disk untouched" (L44).
- Law: entering a path outside `.claude/worktrees/` asks for approval; "The move takes the session's working directory,
  write access, and project configuration such as CLAUDE.md and settings to that location"; only `bypassPermissions`
  skips the prompt (L46). Hooks: `${CLAUDE_PROJECT_DIR}` "still points at the project root where the session started";
  "the `cwd` field in the hook's input JSON is the worktree root, and it moves again when Claude runs `cd`" (L50-53). With
  `permissions.blockWritesOutsideWorkingDirectories` on, both worktree tools are removed or refused; a background session
  then has its edits in the main checkout refused "until the session calls `EnterWorktree`, which it doesn't have";
  remedies: `claude --bg --worktree`, `worktree.bgIsolation` = `"none"`, or a `git worktree add` worktree under the start
  directory (L57-65).
- Sizes: none stated.
- Conditions: as stated.
- Cannot do: a permission rule or "don't ask again" does not suppress the outside-path prompt (L46).
- Depends on: O7d-62.
- Place: "Ask Claude to create a worktree", "Claude has no EnterWorktree tool", L42-67.

## O7d-60. Clean-up at exit: keep what holds work, remove what is clean (X-293, B15 worktrees.md)
- What it is: on exit from an interactive session in a git worktree Claude created, Claude "checks for work: changed or
  untracked files, uncommitted work inside checked-out submodules, and new commits" (L71).
- Law (L73-77): another session found in the worktree: kept even if removal is chosen; clean: an unnamed session's
  worktree and branch removed automatically, a named session prompts; with work: prompt keep or remove (remove "deletes
  the worktree directory and its branch, along with all the work in them"); another branch checked out with commits past
  the start: prompt, the other branch kept either way; state unverifiable: prompt naming what could not be checked.
  "Your gitignored files, such as .env, don't count, so you can lose them at exit" (L71). `-p` runs: no exit prompt, no
  clean-up, and the lock taken at creation stays until a later session's stale-lock sweep (L79).
- Sizes: none stated.
- Conditions: on Windows, removal deletes only a link (junction or directory symlink) inside the worktree, not its target
  (L81).
- Cannot do: gitignored files are not protected (L71).
- Depends on: O7d-64.
- Place: "Clean up worktrees", L69-81.

## O7d-61. Resuming into a worktree after verifying it is still a separate checkout (X-293, B15 worktrees.md)
- What it is: `claude --worktree <name> --resume <session-id>` returns to a kept worktree (L85). A session that ended
  isolated and was not exited is returned to its worktree on resume, interactive, `-p` `--continue`/`--resume`, and SDK
  (L89).
- Law: "Before returning the session to its worktree, Claude Code verifies that the worktree is still a checkout separate
  from the main one, and declines to re-enter a worktree that fails the check" (L91). Launch directory: re-enters a
  `.claude/worktrees/` worktree even when launched inside it; any other worktree "only if it can vouch for it from there"
  (L95). `--continue` picks the most recent session under the launch directory (L96); `--fork-session` starts in the
  launch directory, original worktree untouched (L97); deleted worktree: resume in the launch directory, binding cleared
  (L98). The transcript follows entry and exit of a git worktree, recorded under the new working directory; a hook-made
  worktree keeps its transcript at the launch directory (L106).
- Sizes: before v2.1.212 a non-interactive resume stayed in the start directory (L102).
- Conditions: as stated.
- Cannot do: see O7d-70 for refusals.
- Depends on: O7d-70.
- Place: "Resume a worktree session", "Transcript location", L83-106.

## O7d-62. Isolation enforced by four checks on paths and command text, not on what a command writes (X-293, B15 worktrees.md)
- What it is: while a session is isolated (started with `--worktree` but not `--tmux`, or moved by `EnterWorktree`),
  Claude Code blocks tool calls by four checks; the same covers every subagent spawned from it, interactive or background
  (L110-112).
- Law (L116-119): file edits: `Edit`, `Write`, `NotebookEdit` targeting the main checkout blocked; command working
  directory: Bash, PowerShell or Monitor command whose directory resolves to the main checkout "or whose working directory
  it can't verify stays outside it" blocked; git redirects: `git -C`, `--git-dir`, `GIT_DIR`, `GIT_WORK_TREE`, or `cd`
  into the main checkout before git blocked; command shape: blocked "when it can't verify from the command text that any
  git the command runs stays inside the worktree", e.g. computed command names, unparseable syntax, `${!name}` or
  `${ command; }`; "You can't turn this check off". Claude sees each refusal as a tool error naming the worktree and how
  to proceed (L125).
- Sizes: four checks (L114). PowerShell: only the working-directory check (L123).
- Conditions: the checks cover the launch repository and the main checkout a linked worktree is linked from (L123).
- Cannot do: "None of them tracks which files a shell command writes, so a command that writes into the main checkout
  without running git there, such as `cp` or a shell redirect, isn't refused by them"; such commands fall to permissions
  and sandboxing (L121).
- Depends on: O7d-57.
- Place: "How Claude Code enforces isolation", L108-125.

## O7d-63. Subagents in their own worktrees; removed at once when clean (X-293, B15 worktrees.md)
- What it is: "Subagents can run in their own worktrees so parallel edits don't conflict": ask Claude, or `isolation:
  worktree` in a custom subagent's frontmatter (L129).
- Law: on finish, Claude Code checks the worktree with git: changed or untracked files or new commits: kept until the
  periodic sweep; clean status and no new commits: "can remove the worktree right away" (L144-147). Same base branch as
  `--worktree` (default branch unless `worktree.baseRef` = `"head"`) (L149). "A subagent in its own worktree takes the
  instruction files it starts with from your main conversation, not from its worktree"; in the default location it also
  "doesn't load the CLAUDE.md file or .claude/rules/ directory at the worktree's root as it reads files there, even if
  those differ on the worktree's branch" (L151).
- Sizes: none stated.
- Conditions: a `WorktreeCreate` hook's worktree follows `WorktreeRemove` instead (L144).
- Cannot do: the subagent does not see branch-specific instruction files of its worktree (L151).
- Depends on: O7d-64, O7d-65.
- Place: "Isolate subagents with worktrees", L127-151.

## O7d-64. A periodic sweep removes old agent and background worktrees; locks protect a first run (X-293, B15 worktrees.md)
- What it is: a periodic sweep removes worktrees Claude created for subagents and background sessions "once they are
  older than your `cleanupPeriodDays` setting" (L155). A backgrounded `--worktree` session's worktree becomes sweepable
  (L157).
- Law: kept when (L159-163): it holds work (changed, untracked, unpushed commits; gitignored files don't count); a
  submodule holds changes or cannot be inspected; a git config error that blocks creation applies; it belongs to a
  non-backgrounded `--worktree` session "whatever its age"; it was made by `git worktree add` outside
  `.claude/worktrees/`. "Claude Code takes a `git worktree lock` on the worktree it creates for an agent, so that
  concurrent cleanup can't remove it during the agent's first run, before any resume"; same for a backgrounded session
  while it runs (L167). "The sweep also releases a lock Claude Code set for a session whose process has exited ... The
  sweep never releases a lock you set yourself" (L169).
- Sizes: `cleanupPeriodDays` (30 days by default per X-291 L125; not stated here). Submodule check v2.1.274 (L160).
- Conditions: manual removal `git worktree remove` (`--force` with uncommitted or untracked files), `git worktree unlock`
  first if locked (L171).
- Cannot do: none stated.
- Depends on: O7d-60.
- Place: "Clean up subagent and background-session worktrees", "Worktree locks and manual removal", L153-171.

## O7d-65. The base a new worktree branches from: the remote default, or the local HEAD (X-293, B15 worktrees.md)
- What it is: `worktree.baseRef`: `"fresh"` (default) branches from the remote default branch "so the worktree starts from
  a clean tree matching the remote"; `"head"` from the current local `HEAD` "so the worktree carries your unpushed commits
  and feature-branch state ... when isolating subagents that need to operate on in-progress work"; inside a worktree
  `"head"` is that worktree's `HEAD` (L179-182).
- Law: for `"fresh"`, "When the repository hasn't been fetched in the last 24 hours, it fetches the default branch,
  capped at five seconds, and uses the locally cached ref if the fetch fails"; the fetch never waits for input and counts
  as failed if git or ssh would ask for a password, passphrase or host confirmation; no remote or no cached `origin/HEAD`:
  falls back to local `HEAD` (L188-190).
- Sizes: 24 hours; five seconds (L188).
- Conditions: as stated.
- Cannot do: "You can't set `worktree.baseRef` to a branch name" (L184).
- Depends on: none.
- Place: "Choose the base branch", L177-200.

## O7d-66. A worktree at a pull request's head commit (X-293, B15 worktrees.md)
- What it is: `--worktree "#<n>"`, a GitHub PR URL or a GitLab MR URL fetches the change's head commit from `origin` and
  creates `.claude/worktrees/pr-<number>` (L204).
- Law: the host and repository in a URL are ignored; the fetch path is chosen by `origin`'s host: github.com
  `pull/<number>/head`, gitlab.com `merge-requests/<number>/head`, other hosts by URL kind or whichever exists for `#`;
  both existing at different commits gives `Cannot use PR/MR #<number>` (L210-214). The fetch never waits for input; it
  fails with `Error creating worktree: Failed to fetch PR/MR #<number>`; a key held by `ssh-agent` still works (L216).
- Sizes: none stated.
- Conditions: as stated.
- Cannot do: interactive credential prompts (L216).
- Depends on: none.
- Place: "Branch from a pull request", L202-216.

## O7d-67. Reusing a worktree name: reset to the default branch only when provably nothing is lost (X-293, B15 worktrees.md)
- What it is: an existing worktree of the given name is opened instead of created (L238).
- Law: with `"fresh"` a reopened worktree resets to the default branch when all hold (L242-245): the sandbox does not
  restrict writes and no `.claude` settings enable it; no uncommitted changes or untracked files; still on the branch
  Claude Code created; no commits of its own, or its PR/MR merged and remote branch deleted. "Claude Code detects the
  merged case from git state alone: the remote branch the worktree pushed to no longer exists, and every commit in the
  worktree is already on the default branch" (L247). Otherwise reopened at its old tip: any condition fails, state
  unverifiable, `baseRef` `"head"`, or a PR/MR name (L249-254).
- Sizes: none stated.
- Conditions: with the sandbox and `"fresh"`, `git fetch origin` then a new name (L256).
- Cannot do: none stated.
- Depends on: O7d-65.
- Place: "Reuse a worktree name", L236-256.

## O7d-68. Worktree creation replaced by a hook, for other version control systems (X-293, B15 worktrees.md)
- What it is: a `WorktreeCreate` hook "replace[s] the default git worktree logic entirely", including the location (L260);
  for SVN, Perforce, Mercurial and others, `WorktreeCreate` and `WorktreeRemove` hooks give creation and clean-up (L318).
- Law: the example hook reads the name from stdin JSON, checks out a working copy, "and prints the directory path so
  Claude Code can use it as the session's working directory" (L320-330). With such a hook `/batch` runs outside git: each
  `/batch` subagent "publishes its change with your project's version-control commands and, when it can't open a pull
  request, reports what it published instead" (L341). If the hook prints something other than the directory, start-up
  fails with exit code 1 (L349).
- Sizes: `/batch` outside git requires v2.1.281 (L341). Exit code 1 (L349).
- Conditions: `.worktreeinclude` not processed (L318); a hook directory inside any repository is refused (L400).
- Cannot do: none stated.
- Depends on: O7d-70.
- Place: "Replace worktree creation with a hook", "Non-git version control", L258-260, L316-341, L347-349.

## O7d-69. What a worktree shares with the main checkout (X-293, B15 worktrees.md)
- What it is: own files and branch, shared (L264-273): the `.git` directory (git commands write to the main repository's
  shared `.git`); project-scope plugins; permission approvals ("Yes, and don't ask again" saves to the main checkout's
  `.claude/settings.local.json` and applies in every worktree, surviving removal; on Windows and other non-root cases the
  rule stays with that worktree); untracked skills, agents and commands read through from the main checkout when the
  worktree has no `.claude/skills` at its root.
- Law: "All of these apply whether you create the worktree with --worktree or with git worktree add" (L275). With the
  sandbox, `git commit` works at the worktree root but fails with an `index.lock` error from a subdirectory by default
  (L266). Desktop worktree sessions read settings, hooks, skills, agents, commands and `.mcp.json` from the main checkout
  root; hooks run there; `CLAUDE.md` and `.claude/rules/` still load from the worktree (L277).
- Sizes: skills read-through needs v2.1.277 (L273).
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: none.
- Place: "What worktrees share with the main checkout", L262-277.

## O7d-70. Refusing a directory whose git identity resolves into the main checkout (X-293, B15 worktrees.md)
- What it is: before adopting a directory as an isolated checkout (create, enter, reuse), Claude Code checks its git
  identity and may refuse with `Refusing to use <path> as an isolation worktree` (L396).
- Law: refused when its git metadata resolves into the main checkout (a `.git` file pointing at the main `.git`, a
  `core.worktree` redirect): "From such a directory, an ordinary git command such as `git reset --hard` would act on the
  main checkout instead of the worktree"; also refused when a `.git` entry cannot be read, "rather than assuming the
  worktree is safe" (L398). A directory without git metadata passes "only when no git repository contains it" (L400).
  "Claude Code leaves the refused directory in place, since it may hold work" (L402). Endings and recoveries (L404-411):
  launched from inside; cannot be vouched for; contains the protected checkout (do not delete); the main checkout's
  metadata unreadable (repair the main checkout); `its recorded path` (no resume into a network path). Other creation
  safeguards: refuses when `.claude`, `.claude/worktrees` or the worktree directory is a symlink (L353); checks out with
  `GIT_NO_REPLACE_OBJECTS=1` (L357); skips the repository's own filter drivers "because a filter driver is a shell
  command, and anything that can write to the repository, including Claude, could have put one there" (L365), with
  errors for unreadable config, un-neutralisable driver names, `includeIf`, and repository-set LFS program keys (L371-374);
  partial clone error (L378); `--worktree` outside git with no hook (L382-386); `belongs to a different repository` /
  `is a leftover worktree` after copying or moving a project (L390-392).
- Sizes: symlink following fixed in v2.1.212 (L353); filter drivers ran before v2.1.247 (L365); stray `.git` false
  ending before v2.1.302 with git 2.56 or later (L409).
- Conditions: as stated.
- Cannot do: LFS files come as pointers when LFS is installed `--local`; `git lfs pull` inside the worktree (L363-367);
  replaced objects show original content (L357-359).
- Depends on: O7d-62.
- Place: "Troubleshooting", L343-411.

## O7d-71. A resume that cannot re-enter its worktree: continue unisolated interactively, stop in -p and the SDK (X-293, B15 worktrees.md)
- What it is: interactive resumes that cannot return to the worktree say so and continue; the clear of a binding is
  recorded in the transcript (L415).
- Law (table L419-422): `no longer exists`: continue without isolation, binding cleared; `Could not verify ... this time`
  (usually transient): binding kept, continue without isolation; `Did not re-enter`: refused as unsafe, binding cleared;
  `Could not re-enter`: cannot vouch from the launch place, binding kept. "In non-interactive mode with -p, and on resumes
  that the Agent SDK runs, Claude Code stops the resume with a stderr error for every refusal except a gone worktree,
  instead of continuing without isolation" (L424). With stream-json the refusal is a `result` with subtype
  `error_during_execution` and an `errors` array (L426); `startup_failure_reason` is `worktree_unverified` or
  `worktree_resume_refused` "An application can branch on it instead of matching the error text" (L439). After a
  `cannot resume into worktree` the binding is cleared before exit, so the next resume continues unisolated (L430);
  with transcript writes suppressed the clear cannot be saved and the same command will be refused again (L432).
- Sizes: before v2.1.260 no `result` message and retries failed identically (L426, L430); `startup_failure_reason` from
  v2.1.274 (L439).
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: O7d-61, O7d-70.
- Place: "The session resumes outside its worktree", L413-439.

---

## X-294. cross-session-messaging.md ("Message your other Claude Code sessions")

## O7d-72. A message between sessions is text one Claude writes to another, never history or files (X-294, B15 cross-session-messaging.md)
- What it is: messaging "lets Claude deliver a message from one of your Claude Code sessions to another. When a change in
  one session breaks what another is building on, Claude can warn that session ... When one session settles a question
  another is blocked on, Claude can send the answer across" (L13). Cases (L21-24): hand over a finding, coordinate
  parallel worktrees ("tell the other sessions what landed"), status from long-running work, across machines. Target found
  with `ListAgents`, sent with `SendMessage`; "Claude can decide to send a message without being asked" (L28). "Claude
  writes the actual message itself" (L36). Target named by `@` mention with typeahead (L42).
- Law: "A message is a piece of text one Claude writes to another, never the sender's conversation history or files. To
  move a whole conversation or its context, resume the session instead" (L15). A received message that `@`-mentions a
  file: "Claude sees the mention as written and Claude Code attaches nothing" (L61). Several live sessions answering to a
  mentioned name: Claude asks which (L53).
- Sizes: v2.1.224 on macOS and Linux (WSL 2 included), v2.1.234 on native Windows; on by default when met (L11); `@`
  mentions v2.1.232 (L42).
- Conditions: names with spaces or characters outside letters, digits, hyphens, underscores go in double quotes (L51); a
  session beyond the machine appears in the typeahead only after Claude listed or messaged such sessions (L50).
- Cannot do: does not carry history or files (L15).
- Depends on: O7d-73.
- Place: intro, "When to use", "Message another session", L9-55.

## O7d-73. Delivery: between tool calls in an active turn, or a new turn when idle; delivered, held or refused (X-294, B15 cross-session-messaging.md)
- What it is: "The receiving Claude reads the message between tool calls during an active turn. When the receiving
  session is idle, Claude Code starts a new turn with the message" (L59).
- Law: refused at the sender when (L65-68): over the size cap; a rapid burst has reached what the target's inbox accepts;
  the remote session is listed as unable to receive; the reply target fails a safety check such as a symlink. The
  receiver checks each message against its inbound controls with three outcomes: delivered, held ("reaches Claude only
  when you approve it or a later mode or settings change allows it"), refused (dropped) (L70-74). "Once delivered, the
  message counts toward usage like a prompt you type" (L76). "Permission boundaries stay per-session. Claude is
  instructed never to ask another session for an action that was denied or blocked in its own session ... and to route
  that work back to you instead" (L78).
- Sizes: none here (caps in O7d-80).
- Conditions: replies by `SendMessage` except the cross-machine and turned-off cases (L76).
- Cannot do: none stated.
- Depends on: O7d-77, O7d-80.
- Place: "Message delivery", L57-78.

## O7d-74. One notice when another session next goes idle or exits (X-294, B15 cross-session-messaging.md)
- What it is: Claude can ask a session on this machine "to send back one notice when that session next goes idle or
  exits. Idle here means the session finished a turn with nothing queued" (L82). Subscribed by `SendMessage`'s
  `notify_when_idle`, alone or attached to a message (L92).
- Law: on its own, "Claude Code subscribes without starting a turn or spending tokens in the watched session, and sends
  the notice right away if that session is already idle"; attached, the message is delivered first and the notice later
  (L92). The notice can carry the turn's finish time and a one-line status; an idle asking session gets a new turn
  (L96). Inbound controls apply: `refuse` on either side, nothing arrives (the watched side drops the request unanswered,
  an asking side with `refuse` never subscribes); `hold` on either side, the status is left out and the notice is shown
  but not delivered to Claude (L104-105). "Only the Claude in your main conversation can subscribe, and only to your
  sessions on this machine"; any other target refuses the whole call including an attached message (L107).
- Sizes: dropped after 12 hours with no notice, and Claude is told (L100, L104). v2.1.236 in both sessions (L82).
- Conditions: same machine, main conversation (L107).
- Cannot do: subscribe to a teammate, subagent or remote session (L107).
- Depends on: O7d-77.
- Place: "Get a notice when another session goes idle", L80-107.

## O7d-75. Which sessions can be reached, and how a name becomes an address (X-294, B15 cross-session-messaging.md)
- What it is: `/list-agents` (also `/peers`) lists this session's own name, then subagents, teammates, other local
  sessions (including background sessions; "A session appears only when it binds an inbox socket"), cloud sessions and
  other machines' Remote Control sessions while connected to Remote Control (`offline` when the connection dropped)
  (L111-117).
- Law: "One session answers to the name: Claude Code delivers the message on the name alone. Several sessions share the
  name, or Claude Code couldn't check everywhere your sessions run: Claude adds a short identifier to each row of its
  listing and uses the identifier in the address" (L131-132). A session answers to its `/rename` or `--name` name, else a
  name Claude Code gives it (L127). While connected to Remote Control the output withholds working directories,
  unattributable names, and the own-name line, "without changing what Claude itself sees" (L119-123). Older cloud or
  remote sessions: lists are read "newest first and stops after a bounded number of pages" (L329).
- Sizes: none stated (page bound not given, L329).
- Conditions: as stated.
- Cannot do: message by name a session fallen past the bounded pages (L329).
- Depends on: O7d-79.
- Place: "See which sessions Claude can reach", L109-132; L329.

## O7d-76. Transport by location: local socket or pipe, otherwise through Anthropic servers (X-294, B15 cross-session-messaging.md)
- What it is: table L138-142: on this machine "Over a per-session socket on macOS and Linux, or a per-session named pipe
  on native Windows, never through Anthropic servers"; another machine "Through Anthropic servers, arriving over that
  machine's Remote Control connection"; cloud "Through Anthropic servers, straight to the cloud session".
- Law: `offline`: "The message goes through, but arrives only after that session's machine reconnects" (L148). `can't
  receive cross-session messages`: refused before leaving this machine; `SendMessage` result begins `Not sent` (L149). "A
  session inside a container and a session on the host can't reach each other"; two in the same container can; WSL 2 and
  native Windows on one computer cannot (L151). A cloud session "can't use SendMessage to answer a message from another
  machine" (L157); without Remote Control connected before sending, a cross-machine message "carries no reply address"
  (L159). Remote sessions need a claude.ai sign-in for Remote Control; not found with an API key or on Bedrock, Claude
  Platform on AWS, Agent Platform, Foundry (L316).
- Sizes: starting a conversation with another machine's session needs v2.1.225 (L144). Same-machine messaging on other
  providers or with flag fetching off needs v2.1.248 (L312).
- Conditions: as stated.
- Cannot do: container to host; WSL 2 to native Windows; cloud replies across machines (L151, L157).
- Depends on: O7d-79.
- Place: "Message sessions on other machines", "Replies from other machines and cloud sessions", L134-159; L312-316.

## O7d-77. An incoming message can ask but cannot approve, configure or run commands (X-294, B15 cross-session-messaging.md)
- What it is: "Claude Code tells B's Claude that the message came from another session, not from you, and limits what
  the message can do" (L163).
- Law (L165-168): "It can't approve anything: a message from another session never counts as your consent, so it can't
  answer a pending permission prompt on your behalf"; "It can't change configuration: Claude Code instructs the
  receiving Claude never to change permission settings, CLAUDE.md, or other configuration because another session
  asked"; "Commands don't run: a command in the message's text, such as /compact, arrives as plain text"; "Permission
  prompts still fire". The preview shown to the user is shortened; "Claude reads the full message" with the sender's name
  and a reply address (none for a one-way cross-machine message) (L184-186).
- Sizes: full text in the transcript viewer's `Waiting to be delivered` list needs v2.1.309 (L178).
- Conditions: none stated.
- Cannot do: as in the law.
- Depends on: O7d-73.
- Place: "How a session treats an incoming message", "What a message looks like", L161-193.

## O7d-78. Inbound control: accept, hold or refuse, and a default decided by the two sessions' permission classes (X-294, B15 cross-session-messaging.md)
- What it is: `crossSessionInbound`: `accept` delivers; `hold` shows a notice and does not deliver, released when an
  `accept` later applies; `refuse` drops (L199-203).
- Law: with no value set, "Claude Code decides per message from the two sessions' permission modes": sessions bypassing
  permission prompts form one class, all others the other (plan mode counts as bypassing where bypass is available; auto,
  `acceptEdits`, `dontAsk` count as prompting) (L209). A prompting receiver delivers each message, holding one only when
  the sender identifies as bypassing; a bypassing receiver holds each message, delivering only when the sender also
  bypasses (L211-212). A default-held message in an interactive terminal opens an approval dialog: approve delivers that
  one, deny or dismiss drops (L214-217); unanswered past `dialogExpiry` the message is dropped; a background session with
  no terminal attached keeps the dialog open until a full deadline passes after attach (L218-219); a change of the
  session's class re-applies the rules (L220). VS Code and Desktop cannot show the dialog and keep until the deadline
  (L222). A `-p` session holds default-held messages for `dialogExpiry`, then "drops the message and reports it as expired
  to a sender it can reach"; an explicit `hold` never expires (L230-235).
- Sizes: `dialogExpiry` "defaults to five minutes" (L218, L230), or `"never"` (L235). "Claude Code holds at most 100
  messages, and past that drops the oldest" (L224). `/config` row needs v2.1.232 (L205).
- Conditions: precedence of the setting in the settings reference (L207); the `/config` shorthand rejected for this key
  (L205). An unattended `-p` worker takes messages with `crossSessionInbound` `accept` in its `--settings` (L237).
- Cannot do: none stated.
- Depends on: O7d-73.
- Place: "Control inbound messages", "Non-interactive sessions", L195-237.

## O7d-79. The inbox socket: bound per session, restricted to the user, with a token for own-child posts (X-294, B15 cross-session-messaging.md)
- What it is: each session with messaging binds an inbox (Unix domain socket on macOS/Linux/WSL 2, named pipe on native
  Windows) "where other sessions on the machine deliver messages" (L243). A `-p` session binds one like an interactive
  session "so a long-running -p worker can receive messages and appears in the listing"; a bare-mode session does not,
  so it "can't receive messages and doesn't appear in the agent list" (L228). Path in `/status` `Peer address` and in
  `CLAUDE_CODE_MESSAGING_SOCKET`, exported before any hook runs including `SessionStart` (L247-249).
- Law: on macOS and Linux the socket is restricted to the OS user; on native Windows each connection must first
  authenticate with a key only the user can read; "on a shared machine another user's sessions can't deliver to it"
  (L251). An unacceptable directory falls back to `/tmp/cc-socks-<uid>`; if none is acceptable the session runs without
  an inbox (`unavailable` in `/status`) (L253). `CLAUDE_CODE_MESSAGING_TOKEN` sent as `{"type":"auth","token":"<token>"}`
  first line: optional on macOS/Linux/WSL 2, required on native Windows (L255-258). Own-child messages (a hook or Bash
  command posting to its own session) are delivered when no `crossSessionInbound` value applies, verified by process
  evidence (Linux even after exit; macOS only while running; none in a container where Claude Code is PID 1, none on
  native Windows) or by the token; unverifiable, treated as asserting no permission class (L264-267). Sandboxed commands
  reach the socket per `sandbox.network.allowAllUnixSockets` / `allowUnixSockets` (L268).
- Sizes: "Claude Code closes a connection that hasn't sent a complete line within 30 seconds" (L260).
- Conditions: open the connection only when the message is ready (L260).
- Cannot do: other OS users cannot deliver (L251).
- Depends on: O7d-78.
- Place: "The session's inbox socket", L239-268; L228.

## O7d-80. Channel limits: plain text, a size cap, burst refusal, loop throttling, pauses after long exchanges (X-294, B15 cross-session-messaging.md)
- What it is: "properties of the messaging channel itself and apply wherever the feature runs" (L335).
- Law (L337-343): plain text only; "Structured agent team protocol messages stay within a team". Same-machine size cap:
  refused once the serialized form "passes about a million characters ... Nothing reaches the receiving session". A rapid
  burst reaching what the target inbox accepts: further sends refused at the sender, Claude told "to batch the rest into
  one message or wait". "Message loops are throttled: in the receiving session, Claude Code rate-limits repeated messages
  per sender, drops identical repeats arriving within a short window, and queues at most 50 accepted messages for Claude
  to read". "Slower loops on this machine can continue: two sessions that answer each other slowly enough not to be
  throttled can exchange thousands of messages without a prompt from you, and each delivered message counts toward
  usage". Sending can pause after a long exchange (`Not delivered: this session keeps answering other sessions`), resumed
  by typing a prompt. Long reply chains "can be cut off", e.g. one including a session beyond this machine.
- Sizes: about a million characters (L338); at most 50 accepted messages queued (L340); "thousands of messages" in slow
  loops (L341). The burst size, short window and repeat rate are not given here (L339-340).
- Conditions: as stated.
- Cannot do: the throttle does not stop slow loops (L341).
- Depends on: O7d-73.
- Place: "Limitations", L333-343.

## O7d-81. Restricting messaging: approval before leaving the machine; sending and receiving switched off separately (X-294, B15 cross-session-messaging.md)
- What it is: `isolatePeerMachines: true` requires explicit approval before a `SendMessage` reaches a session beyond this
  machine (L276); `crossSessionInbound: refuse` stops receiving; permission deny rules on `SendMessage` and `ListAgents`
  stop sending and listing (L288-291).
- Law: the cross-machine approval applies "even in bypassPermissions mode"; "A true from any settings scope applies, so a
  checked-in project file can turn the requirement on but not off"; no prompt between same-machine sessions (L284).
  `refuse` from project or local settings "applies over every other source", from user settings unless managed settings
  or `--settings` set a value (L290). With managed deny plus refuse, the socket is still bound but every message is
  dropped; "Denying SendMessage also removes messaging to subagents and agent-team teammates, since the same tool serves
  both"; a refusing session shows no visible change in `/status` or others' listings (L304).
- Sizes: none stated.
- Conditions: as stated.
- Cannot do: a refusing session cannot be recognised from its status (L304).
- Depends on: O7d-78.
- Place: "Restrict cross-session messaging", L270-304.

## O7d-82. Telling a missing feature from a narrower block (X-294, B15 cross-session-messaging.md)
- What it is: `/list-agents` not recognised: the session lacks the feature; recognised but a send did not arrive: deny
  rules, inbound controls, Remote Control not connected, `offline`, `can't receive`, a paused long exchange, or a session
  past the bounded list pages (L318-329).
- Law: as listed.
- Sizes: version floors as in O7d-72 and O7d-76 (L308-312).
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: O7d-75, O7d-80, O7d-81.
- Place: "Availability", L306-331.

---

## X-295. events.md ("React to events with a mod")

## O7d-83. A hook is middleware in front of each action: observe, rewrite or answer (X-295, B15 events.md)
- What it is: "Claude Code fires an event at each point where it's about to act, such as when it runs a tool, submits a
  prompt, sends a request to the model, or starts or ends a session. Your hook runs before Claude Code acts, so it can
  observe the event, rewrite it, or answer it in Claude Code's place" (L9). The hook receives `$`, the event `e`, and
  `next` (L15).
- Law: "The handlers for an event form a middleware chain. `next(e)` calls the next handler, which is another mod's hook
  or, at the end of the chain, Claude Code's own behavior, and it resolves to the result. What your hook does with `next`
  decides which of the three it does" (L15). Observe: return `next(e)` (before) or `await next(e)` then return it (after)
  (L19-45). Rewrite: call `next` with a modified copy (L49). Answer: "return a result without calling `next`. That
  short-circuits the chain, so later mods and Claude Code's own behavior don't run" (L64); Claude reads a `deny` text as
  the tool's result (L73).
- Sizes: none stated.
- Conditions: each event has its own result shape (L73).
- Cannot do: none stated.
- Depends on: O7d-93.
- Place: "How a hook handles an event", L13-73.

## O7d-84. Matchers select the events a hook handles (X-295, B15 events.md)
- What it is: a filter object as the second argument; "the hook runs only when every field matches. A field can be a
  value, an array of allowed values, or a regular expression" (L77).
- Law: `'classic.*'` matches every settings hook event; `'*'` matches most events but not telemetry events (L92).
  "Register each event once per matcher"; two `session.start` hooks without a matcher fail the module load (L94). Other
  mods' controls and panes are hooked only with a `plugin` matcher; a wildcard without a matcher still runs for every mod;
  a wildcard with a matcher needs `plugin` too (L98-100).
- Sizes: `{ plugin: '*' }` requires v2.1.323; before it, no `plugin` ran for every mod and `{ plugin: '*' }` did not run
  (L104).
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: O7d-83.
- Place: "Filter which events a hook handles", L75-104.

## O7d-85. Guarding a tool call: refuse, change, retry, answer, or withhold the result (X-295, B15 events.md)
- What it is: `tool.call` fires before any tool runs, "including calls a subagent makes and calls to MCP tools"; "When you
  call `next(e)`, Claude Code runs the permission check and then the tool" (L112).
- Law: a `deny` without `next` means "the command doesn't run and no permission prompt appears ... Claude reads the deny
  text as the tool's result, so write it as an instruction Claude can act on" (L128). "If this hook throws or times out,
  Claude Code skips it and the command goes on as it would without the mod" (L130). Options (L150-153): change the call
  (changed arguments to `next`); retry (call `next(e)` again, e.g. on `isError`); answer it ("No permission prompt
  appears and the tool doesn't run, so the result you return is all Claude learns about what happened"); withhold
  (`{ deny }` after `await next(e)`: "undoes nothing the tool did", reason follows `Bash ran, and a plugin withheld its
  result:`). A refused call comes back as `{ deny }`, a failed one with `isError` (L138). "Hooks in managed settings run
  before any mod's tool.call hook. When a managed hook blocks the call, no mod's tool.call hook runs" (L155).
- Sizes: none stated.
- Conditions: fail-open by default (L130); fail-closed by `.catch` (O7d-94).
- Cannot do: withholding does not undo the tool's effects (L153).
- Depends on: O7d-94, O7d-93.
- Place: "Guard or change a tool call", L110-155.

## O7d-86. Holding a tool call pending a person's answer (X-295, B15 events.md)
- What it is: "A tool.call hook can await before it calls next or returns, and the tool call stays pending until then";
  `$.ui.ask` shows a question with numbered options, a free-text row and a **Chat about this** row, and resolves to the
  label picked (L159).
- Law: the example starts from the safe answer "so a question nobody answers refuses the command" (L171); `$.ui.ask`
  rejects on dismissal, on **Chat about this**, "and in a claude -p run" (L192); after Run it, "the usual permission check
  still runs" (L189). "Keep the wait inside `$.ui.ask`, because that time doesn't count against the hook's time limit.
  Time spent awaiting a promise of your own does count" (L194). A timed-out hook is skipped "so the held command would
  run"; a `.catch` handler makes it refuse (L196).
- Sizes: none stated (time limit on the reference page, L194).
- Conditions: the example pattern misses other spellings such as `git push -f` (L161).
- Cannot do: a text pattern does not catch every spelling (L161).
- Depends on: O7d-85, O7d-94.
- Place: "Hold a tool call until the user decides", L157-196.

## O7d-87. The permission decision as an event: allow, ask or deny before anyone is asked (X-295, B15 events.md)
- What it is: `tool.check` is "the event where Claude Code makes that decision" (L200); for a fixed command or path a
  permission rule takes no code; `tool.check` is for decisions that depend "on what's true at that moment, such as the
  current Git branch or a value another hook recorded" (L202).
- Law: return `{ decision: 'allow' }` or `{ decision: 'deny', reason }` to decide; `await next(e)` gives Claude Code's own
  decision `allow`, `ask` or `deny`, with no prompt shown while it runs (L204-205). "When tool.check fires: after the
  PreToolUse hooks run, and before the permission prompt, auto mode's classifier, or a PermissionRequest hook" (L207). A
  throw or timeout gives the decision it would get without the mod (L226). "The hook matches the text of the command, so
  treat it as a reminder for Claude. To block pushes to main for everyone, protect the branch on your Git host" (L228).
  In plan mode, for a call that is not read-only, the hook "can tighten the decision next(e) returns but can't loosen it"
  (L232).
- Sizes: none stated.
- Conditions: some rule and `PreToolUse` decisions cannot be replaced by the hook's `allow` (L232).
- Cannot do: a text-matching check is not enforcement for everyone (L228).
- Depends on: O7d-88, O7d-93.
- Place: "Approve or refuse a tool call before the user is asked", L198-232.

## O7d-88. Read-only status is the tool's own report (X-295, B15 events.md)
- What it is: in `tool.check`, `e.isReadOnly` is `true` when the tool reports the call as read-only, else absent (L236).
  Read, Grep, Glob, WebSearch report every call read-only; Bash when the command passes the built-in read-only check; an
  MCP tool when its `readOnlyHint` is `true` (L238-241).
- Law: "The value is the tool's own report, so don't approve a call on this field alone. For example, WebFetch and Agent
  calls report as read-only, though WebFetch requests a URL and Agent starts a subagent that runs tools of its own"
  (L243). Matcher `isReadOnly: true` selects read-only calls; "If you put `isReadOnly: false` in a matcher, your hook never
  runs" (L260-261).
- Sizes: v2.1.304 (L236).
- Conditions: as stated.
- Cannot do: the flag does not establish that a call has no effect (L243).
- Depends on: O7d-87.
- Place: "Check whether a tool call is read-only", "Filter a tool.check hook ...", L234-261.

## O7d-89. Prompts rewritten, added to with text only Claude reads, or dropped (X-295, B15 events.md)
- What it is: `prompt.submit` with `e.text`; table L267-271: rewrite `next({ ...e, text })` (transcript and history show
  the new text); add context `next({ ...e, context: [...] })` that only Claude reads; stop `{ drop: reason }`.
- Law: the example adds `Current branch: ...` only when the prompt mentions a pull request, else `git` does not run
  (L287). Dropping returns the text to the input with `Prompt dropped by a hook:` (L291). Exceptions (L295-297): a drop
  after `next(e)` let the prompt through fails the hook (`a drop after its next() was answered`); a hook that throws or
  times out before `next` is skipped; the hook does not run for a forked skill's `/command` (stop it from `command.run`).
  Command arguments are changed in `command.run`; a `prompt.submit` text rewrite should skip commands (`e.command` set)
  (L301-303). `prompt.section`, `prompt.context`, `skill.prompt` cover the system prompt sections, first-message context
  and skill text (L307).
- Sizes: `e.command` v2.1.299 (L303); `e.pluginName` and `e.path` in `skill.prompt` v2.1.299 (L309).
- Conditions: decide to drop before calling `next` (L295).
- Cannot do: drop a forked skill's command from `prompt.submit` (L297).
- Depends on: O7d-94.
- Place: "Rewrite or add to a prompt" through "Change system prompt, context, or skill text", L263-309.

## O7d-90. A turn followed request by request; each model request can be measured or re-routed (X-295, B15 events.md)
- What it is: "A turn is everything Claude does in answer to one prompt" (L313). Events (table L315-319): `turn.start`
  (`e.turnId`; `e.agentId` for a subagent); `turn.step` "Claude Code is about to send one request to the model. A turn
  with tool calls has several"; a hook can "Read each request's token usage, send it to a different model with
  `next({ ...e, model })`, or answer without calling the model"; `turn.complete` (also for an interrupted turn,
  `e.isAborted` true) with `e.answer`, `e.durationMs`, `e.usage` totals.
- Law: `turn.step` hooks are async generators: "`yield* next(e)` forwards the response as it streams and evaluates to
  the finished result" (L321). `result.usage` holds `input_tokens`, `output_tokens`, `cache_read_input_tokens`,
  `cache_creation_input_tokens` and the answering `model`; "The hook runs for subagents' requests too, so check
  `e.agentId`" (L339). `result.serverToolUses` lists tool calls the API ran itself (such as the advisor tool); "Claude Code
  doesn't run these calls, so no tool.call or tool.check hook fires for them" (L341). Re-route: `yield* next({ ...e,
  model: 'haiku' })` (L347).
- Sizes: `e.agentId` on `turn.start` v2.1.299 (L317); `serverToolUses` v2.1.290 (L341); aliases resolved from v2.1.309,
  before which "an alias went out as written" (L345). Example `{ text: 'Done in 12 seconds' }` (L319).
- Conditions: a `turn.complete` `text` line shows only in the main conversation (L319).
- Cannot do: server-side tool calls cannot be guarded by tool hooks (L341).
- Depends on: O7d-83.
- Place: "Follow a turn", "Send a request to a different model", L311-347.

## O7d-91. Settings reads intercepted: layers by precedence, replace a key or refuse the read (X-295, B15 events.md)
- What it is: a `settings.read` hook changes or refuses a mod's `$.settings.read` or Claude Code's own merge of the
  session's settings, which first runs after the session's mods load and again when settings or plugins change
  (L351-354).
- Law: `e.layers` "One { source, settings } object for each source in use that holds settings, lowest precedence first:
  plugin, user, project, local, flag, policy" (L365). Own read has `next.origin` `{ plugin: 'engine', tier: 'core' }`
  (L374). Returns (L383-384): `{ value }` replaces each changed key's whole value if it fits the key's schema; `{ deny }`
  keeps the settings as merged before any hook answered (own read) or rejects the mod's call. On the own read "a key you
  leave out is unset"; where a key such as `env` is read per source, changing it "has no effect" (L386). A value outside
  the schema leaves that key at its pre-hook merged value (L412). `next(e)` gives a later hook's `value` if one answered,
  or its `{ deny }` (L392-393). The built-in guard can skip this hook in an installed or `--plugin-dir` mod (log line
  `settings.read bypassed by cc-plugin-sec-default`) (L358).
- Sizes: own-read firing and `e.layers` v2.1.304 (L359).
- Conditions: as stated.
- Cannot do: change per-source keys such as `env` through the merged value (L386).
- Depends on: O7d-93.
- Place: "Change or refuse a settings read", L349-412.

## O7d-92. Settings-file hook events handled from a mod under the classic. prefix (X-295, B15 events.md)
- What it is: a settings hook event is handled as `classic.<Name>`, e.g. `classic.Stop` (fires "when Claude finishes
  responding") (L416, L420).
- Law: on `classic.PreToolUse`, `e` holds only the tool call (`e.tool`, arguments as fields); on others, "the fields their
  settings hooks read from stdin" (L418). Returning `next(e)` lets the settings-file Stop hooks still run (L426). Where
  the built-in guard loads, a hook on these events in an installed mod does not run (L416).
- Sizes: none stated.
- Conditions: as stated.
- Cannot do: run in an installed mod where the built-in guard loads (L416).
- Depends on: O7d-93.
- Place: "Handle the settings hook events", L414-431.

## O7d-93. Several mods on one event: the first is outermost and decides whether the others run (X-295, B15 events.md)
- What it is: "Hooks on the same event form one middleware chain ... The first mod is outermost: it sees the event before
  the others and the result after them, and it decides whether the others run at all. A later mod can't stop an earlier
  one from seeing an event" (L439).
- Law: order by origin (L443-446): (1) the built-in guard `sec-default@builtin` where it loads, `prependPlugins`, other
  organisation mods not in `appendPlugins`; (2) mods the user installs; (3) `appendPlugins`; (4) other built-in mods.
  Among installed mods, a mod runs before the mods it lists under `dependencies`; within a module, in the order
  `register` called `on` (L448). Settings `PreToolUse` hooks: managed ones run before the first mod's `tool.call` hook and,
  if they block, no mod hook runs; all other settings and plugin `hooks/hooks.json` ones "run after the last mod calls
  next, as part of Claude Code's own behavior. A mod that answers tool.call without calling next keeps them from
  running" (L454-455). `tool.check` fires after the `PreToolUse` hooks (L457).
- Sizes: four tiers (L443-446).
- Conditions: as stated.
- Cannot do: a later mod cannot hide an event from an earlier one (L439).
- Depends on: O7d-83.
- Place: "The order mods run in", "Where settings hooks run in the order", L437-457.

## O7d-94. A failed hook is skipped (fail-open) unless a catch handler answers in its place (fail-closed) (X-295, B15 events.md)
- What it is: "A hook that fails doesn't break the session, and you can decide what happens instead" (L461).
- Law: with no `.catch`, a hook that throws, times out, or returns the wrong shape: "failed before calling next: Claude
  Code skips it, and the next handler runs in its place"; "failed after next resolved: that result stands, and nothing
  runs a second time" (L463-464). One line names mod, event and reason, e.g. `my-mod: tool.call hook skipped: threw Error:
  boom` (L466). A `.catch` on the registration answers in its place; it tests `next.called`; `next.error.kind` such as
  `'throw'` or `'timeout'` (L468-477): before `next`, the command does not run and Claude reads the deny; after `next`,
  the handler's `next(e)` resolves to the result already produced "without running the command again" (L482-483). "The
  handler has a shorter time limit of its own. If the handler itself throws or times out, Claude Code skips the hook as
  if it had no handler" (L485). Refusal shapes: `{ drop }` for `prompt.submit`, `{ deny }` for `config.set`; at
  `tool.check` and `plugin.register` a refusal after `next` still holds (L487-492); at `tool.call` a deny after `next`
  withholds the result (L494).
- Sizes: `plugin.register` refusal keeps the whole plugin out on v2.1.326 or later (L492). Handler time limit on the
  reference page, not given here (L485).
- Conditions: an invalid `ui.render` tree counts as wrong shape (L466).
- Cannot do: a handler that itself fails gives no protection (L485).
- Depends on: O7d-83, O7d-85.
- Place: "Handle a hook that fails", L459-494.

