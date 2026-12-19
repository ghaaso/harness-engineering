# CARRY-S4a: the platform's documentation on extensions and hooks, carried into the kit's terms

Session S4a of step 3 of the kit's final-design round (Fable), 10 December 2026, on the brief
`research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. His words (`KIT-FINAL-DESIGN-STATE.md` lines 7 to 21;
`KIT-REDO-STATE.md`, "His words for this round") outrank this file.

**Standing. Nothing here was run, built, simulated, fetched or tried. Nothing is designed, chosen, ranked or judged.**
Every statement about the platform is **read in its documentation and not exercised**. Every size given for the kit
is arithmetic on a stated rule with numbers named in the line, and is marked. "For illustration" means the numbers
were chosen to show a rule's shape and are not estimates of the kit.

**What kind of group this is.** The other groups carry a foreign field's law into the kit. This group's texts are the
documentation of the platform the kit runs on (Claude Code: fifteen pages on extensions, fetched 2026-12-07, and the
hooks reference). They state the rules of one product, with limits, timeouts and version floors; they report no
measurement. By the record's method (`TRANSFER.md` 1.3, part 3) a feature held by the platform is "a number to be
found: read, measured here, or not known". So below a "law" is a rule the pages state, a "size" is a limit they give,
and carrying is saying which quantity of the kit's side (Q1 to Q14, R1 to R3) or which group the rule fixes, sharpens
or leaves open, and under what condition it stops holding. The pages name version floors up to v2.1.336; which
version runs on this machine was not looked at.

**Accounts carried** (217 entries; there is no old account): `ACC-P42-agents.md` (P42-1 to P42-82),
`ACC-P43-agents.md` (P43-1 to P43-66), `ACC-O7a-agents.md` (O7a-1 to O7a-69). **And fifteen items of my own reading**,
O7a-T1 to O7a-T15: what lines 3417 to 4452 of `hooks.md` hold, which the reader of O7a left at a window line. They
are listed below with their places and are carried like entries. 232 in all.

**Texts.** E = `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\kit\B-agents\cc-docs-extension\`
(the fifteen pages); H = `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\B\cc-docs\hooks.md`.
Places are `<file>:<lines>`; "H:" alone is `hooks.md`.

**Marks.** [opened] I opened the page at the lines named, in this session. [account] taken from the account entry;
the place was not opened by me. [record] a file of this repository. [mine] my own arithmetic or inference, which no
page states.

**Symbols** (those of `TRANSFER.md` section 2 and of `CARRY-S7.md`): P the tokens of a prefix; r and w the weight on
the plan's meter of a token read from the cache and of a token written to it, each against a fresh input token (Q3:
not measured); n the requests one worker makes; T_L the time after which a cache entry lapses; q the share of first
attempts that pass; m the share of faults a look misses.

**Two corrections to the accounts, found on opening.** (1) P42-20 gives "33 events" for the guide's table. A count
by program over `E\hooks-guide.md` lines 474 to 507 gives 34 rows, the same 34 names as the reference's table
(H:33-66). (2) The guide gives an agent hook's default timeout as "60 seconds, or 30 on `UserPromptSubmit`"
(`E\hooks-guide.md`:958); the reference gives 60 for `agent` and states the lowering to 30 for `command`, `http` and
`mcp_tool` only (H:427) [both opened]. Two pages of one documentation differ here; both are kept.

**The groups** are the ten of `TRANSFER.md` section 3. Four new ones are named here: *enforcement by the platform*
(what a program can hold a model to, and where it cannot: S4a-20, S4a-21, S4a-22, S4a-24, S4a-25, S4a-26, S4a-38,
S4a-39, S4a-40); *running unattended* (S4a-34, S4a-35, S4a-43); *packaging the kit as one unit* (S4a-41, S4a-42);
and *measuring the result* (S4a-7; the name `CARRY-S7.md` already uses).

Contents: part 1 the request, the cache, the models, the limits of a run, measuring (S4a-1 to S4a-7) · part 2 what a
worker holds and sees, copies, messages (S4a-8 to S4a-19) · part 3 gates: what they are, what they miss, how they
fail, their order, looks by a model, loops (S4a-20 to S4a-31) · part 4 work between events, interrupts, running
unattended, proving a gate, packaging (S4a-32 to S4a-43) · part 5 the five lists (a) to (e).

---

## What lines 3417 to 4452 of `hooks.md` hold (read whole in this session; no account entry existed)

- **O7a-T1. WorktreeRemove** (H:3417-3483). Fires when a worktree made by a WorktreeCreate hook is cleaned up (six
  cases: exit of a worktree session, deletion of a background session, `ExitWorktree`, `claude remote-control`).
  "When a subagent or a workflow agent finishes, Claude Code keeps the worktree your WorktreeCreate hook made for it
  and doesn't run your WorktreeRemove hook. Remove those worktrees yourself". No hook: git removal at exit, kept under
  remote-control. Hook exits 0: no git fallback. Non-zero: removal fails if the directory still exists. A branch is
  never deleted. Changed files are looked for with git, "so it finds none in a worktree that isn't a git checkout".
  Input `worktree_path`; JSON output discarded.
- **O7a-T2. PreCompact** (H:3485-3519). Matcher `manual` or `auto` (the auto-compact window; idle compaction). Exit 2
  or `decision: "block"` blocks: "If compaction was triggered proactively before the context limit, Claude Code skips
  it and the conversation continues uncompacted. If compaction was triggered to recover from a context-limit error
  already returned by the API, the underlying error surfaces and the current request fails." Exit-0 stdout becomes
  "instructions for the compaction summary", under 10,000 characters per hook, cut at the cap with a marker.
- **O7a-T3. PostCompact** (H:3521-3547). After a compaction; input `compact_summary`, "the conversation summary
  generated by the compact operation"; no decision control.
- **O7a-T4. PreModelSwitch** (H:3549-3702; v2.1.251). Runs before a switch "that you or a client requested"; not for
  "an automatic model fallback or restoring the model when you resume a session". Matcher against the target's
  canonical name; when none can be determined every hook runs. Input: `from_model`, `to_model`, `requested_model`,
  `source`, `context_tokens` ("Tokens the next request re-sends as its prompt: the input, cache read, cache creation,
  and output tokens of the last response in the main conversation, combined"), `prompt_cache_warm` ("Whether the
  current model's prompt cache is likely still warm, meaning the switch forfeits it"), `cache_ttl` ("`"5m"` or
  `"1h"`"), `estimated_cache_write_usd` (at the `cache_ttl` rate; "The server may not need to re-cache the whole
  context"), `pricing`. Decision: exit 2 or block cancels; `allow`, `deny`, `ask` (`ask` is a refusal everywhere but
  interactive `/model`); precedence "`deny` > `ask` > `allow`". A hook that times out blocks the switch; default 30 s.
- **O7a-T5. PostModelSwitch** (H:3704-3755; v2.1.251). After any change of the session's model: a requested switch,
  an automatic fallback, `opusplan` entering or leaving plan mode, a restore on resume. Not when "a model from a
  fallback model chain serves a turn, because that substitution lasts one turn". Cannot block. Stdout or
  `additionalContext` goes to Claude with the next request; "If the hook hasn't finished within five seconds after
  you send the next prompt", it is attached to the request after; of several switches only the last target's output
  is delivered.
- **O7a-T6. SessionEnd** (H:3757-3800). Reasons `clear`, `resume`, `logout`, `prompt_input_exit`, `other`. No
  decision control; output fields discarded. Default budget 1.5 seconds for all hooks; raised to the highest per-hook
  `timeout` in the settings files, up to 60 seconds ("Timeouts set on plugin-provided hooks don't raise the budget"),
  or by `CLAUDE_CODE_SESSIONEND_HOOKS_TIMEOUT_MS`.
- **O7a-T7. Elicitation** (H:3802-3996). When an MCP server asks for user input mid-task, a hook can answer in the
  user's place: `action` `accept` with `content`, `decline`, `cancel`, or no output (the dialog). "When several hooks
  match the same request, a decline from one of them overrides an `accept` or `cancel` from another." Exit 2 and a
  top-level block decline; "Neither the user nor the server sees why". A top-level `decision` was ignored from
  v2.1.105 until v2.1.284.
- **O7a-T8. ElicitationResult** (H:3998-4074). After a user answers; a hook can change the values (`content` replaces
  the whole object), block or cancel. Not run when an Elicitation hook answered. It also runs when the user declined,
  "and your `action` replaces theirs": a hook that returns `accept` without testing the input "turns a declined
  request into an accepted one".
- **O7a-T9. Which handler types each event takes** (H:4076-4119). All five (`command`, `http`, `mcp_tool`, `prompt`,
  `agent`): twelve events (`PermissionDenied`, `PostToolBatch`, `PostToolUse`, `PostToolUseFailure`, `PreToolUse`,
  `Stop`, `SubagentStop`, `TaskCompleted`, `TaskCreated`, `TeammateIdle`, `UserPromptExpansion`, `UserPromptSubmit`).
  `PermissionRequest`: four, no `agent` (it is skipped). `command`, `http`, `mcp_tool` only: nineteen events. `Setup`:
  `command` only. `SessionStart`: `command` and `mcp_tool`.
- **O7a-T10. Prompt hooks, the reference's account** (H:4121-4214). The hook input and the prompt go "to a Claude
  model, by default the one Claude Code uses for background functionality"; `$ARGUMENTS` or, absent, the input is
  appended; `timeout` default 30; `continueOnBlock` default false. Answer `{ok, reason, impossible}`. On `ok: false`,
  per event: `Stop`, `SubagentStop`: the reason is "its next instruction", unless `impossible: true`; `PreToolUse`:
  denied and by default the turn ends; `PostToolUse`: by default the turn ends; `PostToolBatch`, `UserPromptSubmit`,
  `UserPromptExpansion`: the turn ends; `PostToolUseFailure`, `TaskCreated`, `TaskCompleted` on a `TaskUpdate` call:
  the reason returns as the tool's error or result and the turn continues; `TeammateIdle` and `TaskCompleted` at the
  end of a teammate's turn: by default the teammate goes idle; `PermissionRequest`: "`ok: false` doesn't deny the
  request"; `PermissionDenied`: output discarded.
- **O7a-T11. Agent hooks, the reference's account** (H:4216-4259). "Experimental." A subagent with the prompt and
  the hook's input "can use tools like Read, Grep, and Glob"; "After up to 50 turns" it returns `{ok}`; `ok: false`
  is handled as a prompt hook with `continueOnBlock: true`. Default timeout 60 seconds; no `continueOnBlock` field;
  the same events as prompt hooks except `PermissionRequest`.
- **O7a-T12. Hooks in the background** (H:4261-4369). `"async": true`, on `command` hooks only: "Async hooks can't
  block or control Claude's behavior". No `timeout` is enforced on it (it is on `asyncRewake`). "Claude Code delivers
  an async hook's results only while the session runs"; in a `-p` run a hook still running at teardown is killed
  (`cancelled`). Its `additionalContext` and `systemMessage` reach Claude "on the next conversation turn. If the
  session is idle, the response waits until the next user interaction. Exception: an `asyncRewake` hook that exits
  with code 2 wakes Claude immediately even when the session is idle." "Each execution creates a separate background
  process." An async `SessionStart` hook's output is skipped when it equals what Claude last received from that hook.
- **O7a-T13. Whose rights a hook has, and workspace trust** (H:4371-4396). "Command hooks execute shell commands with
  your full user permissions." Interactive: hooks of every settings file are held back until the trust dialog is
  accepted. "`-p` or SDK session: Claude Code never shows the dialog and treats the folder as trusted, so hooks
  committed in a repository's `.claude/settings.json` run in a folder you've never trusted". To turn them off for one
  run: `--bare`, or `--settings '{"disableAllHooks": true}'`.
- **O7a-T14. PowerShell hooks** (H:4398-4435). `"shell": "powershell"` (`pwsh.exe`, else `powershell.exe`). The
  `${CLAUDE_PROJECT_DIR}` placeholders are rewritten to `${env:NAME}`; they work in double-quoted strings, not
  single-quoted. A bare `$CLAUDE_PROJECT_DIR` is "an undefined local variable" and resolves to `$null`, "which leaves
  the script path without its project-root prefix"; only a debug-log warning.
- **O7a-T15. The debug log of hooks** (H:4437-4452). `claude --debug-file <path>`, or `--debug` and
  `~/.claude/debug/<session-id>.txt`. From v2.1.296 each command hook on a tool event, `UserPromptSubmit`,
  `SessionStart`, `Stop` and others leaves a `Hooks:` line: the event and matched value, the command, the plugin, how
  the run ended and how long it took, as `Hooks: PostToolUse:Write [.claude/hooks/log-write.sh] finished with status
  0 (31ms)`; other endings `timed out after <N>ms`, `cancelled`, `moved to the background`, `failed to start`.

---

## Part 1. The request, the cache, the models, the limits of a run, measuring

### S4a-1. A single model request sent by a program from inside a session
- From: `ACC-P42`: P42-76 (`E\plugins_mods_api.md`:80-125). `ACC-P43`: P43-52 (`E\plugins_mods_reference.md`:179-230),
  P43-48 (:71-92).
- In the field: "A mod can send its own requests to a model for a small job"; `$.model.complete` "sends your prompt
  on its own". What the request holds: the model "you pass"; as system prompt "a short attribution block, then your
  `system`"; as messages "One user message, your `prompt`"; CLAUDE.md and project context "Not included"; tools
  "None" (:86-92). It bills to "the user's plan, API key, or cloud provider" (:96). "A Claude API failure doesn't
  reject the call, so check `r.isAnswered`"; it rejects for "a model your organization blocks" (:123). Options
  `maxTokens`, `timeoutMs`, `effort` (:111-125) [opened]. Sizes: `maxTokens` "1024 by default, up to 64,000 or the
  model's output limit"; a hook's own execution time is 10 seconds an event, "not counting time inside `next` or a
  mods API call" (reference:185, 192) [opened]. The call is itself an event (`model.complete`) that an earlier mod
  can read, change or refuse (P43-48) [account]. The pages read state no limit on how many such calls run at once or
  in a minute [mine: an absence in these pages, not a statement of the platform].
- In the kit: the worker of R1 and R3 ("a worker has to be one request on a shared, cached prefix") and of group 1,
  point 1 (the unit) and group 4, point 1 (a variant). As a rule the kit could follow: a place whose inputs are all
  fixed text is sent by a program as one such request, on a prefix the kit wrote, to a model the program names, and
  what comes back is text (a proposal), never an action.
- Law carried: the request's tokens are P (the `system` and the static blocks of `prompt`) + the place's text + the
  output, once (R1). Nothing of the session rides along: the always-loaded set of S4a-4 is zero here. **The request
  has no tools, so it cannot read what it was not given**: group 1's requirement that a piece's inputs be "fixed
  before it starts" is here a property of the request and not a discipline. What a place needed and did not get
  cannot be fetched by a second step; it shows as a wrong or an unanswered proposal. No counterpart: the session's
  conventions (CLAUDE.md, skills) are absent, so whatever a place needs of them has to be in the prefix (group 8,
  point 1: the record must be sufficient).
- Condition carried: met by choice: a program decides each send (group 5, point 1). The platform's: a session has to
  host the mod (v2.1.287 or later; S4a-35 for the hosts); "with no session around them" (Q14) stays open. Not known:
  the rate and the number at once (Q14, Q1); how such a call weighs on the meter (Q3); whether a program may issue
  several at once from one hook or timer (not stated).
- Size carried: output at most 64,000 tokens or the model's limit, 1,024 unless set: a proposal longer than 1,024
  tokens needs the option. `timeoutMs` is a lap per request set by the program (group 2, point 4, has a place to
  live). TRANSFER's illustrative worker (a 20 K prefix, 2 K written) fits these limits [mine].
- Group: 1 (the unit; also 4, point 1, and 6, point 1a).
- Competes with, depends on: S4a-2 (the same request on the session's own conversation); S4a-8 (a subagent, which
  can read and pays n requests); depends on S4a-3 (the cache) and Q3. Row 7 of the record's section 5 (what one
  request carries) is a choice made per call here.
- Opened: `E\plugins_mods_api.md`:80-125; `E\plugins_mods_reference.md`:179-230.

### S4a-2. The same single request, made on a session's whole conversation as its prefix (the fork)
- From: `ACC-P42`: P42-76 (`E\plugins_mods_api.md`:80-96), P42-11 (`E\features-overview.md`:295-312), P42-3 (:75-93).
- In the field: `$.model.fork({ prompt })` "sends the current conversation with your prompt at the end": the model is
  "The session's model"; the system prompt the session's; the messages "The conversation so far, then your `prompt`
  as a user message"; CLAUDE.md and project context "Included, as in the conversation's last request"; tools
  "Claude's tools, which the model can't call". "A fork repeats the conversation's last request, so the Claude API
  serves most of it from the prompt cache while the conversation is still cached" (:86-94) [opened]. A forked
  subagent likewise loads "the parent's conversation so far, system prompt, and tools", and a skill can run so with
  `context: fork` (P42-11, P42-3) [account].
- In the kit: group 4, point 1: "A variant is one request over a shared prefix". Here the shared prefix is everything
  one session has already read of an area. As a rule: M variants of a place, or M places of one area, are M forks of
  the session that read the area.
- Law carried: M forks of a conversation of W tokens cost about M x (r W + prompt + output), against the sum of the
  re-read windows of one worker of many requests (R1) [mine]. Each fork is a separate request on the same text, so
  no fork sees another's answer: independence of sight within a round (group 4, point 3) holds by construction;
  whether their failures are alike is still Q9. No counterpart: the model cannot be chosen (the session's), and
  nothing can be read or run (text out only).
- Condition carried: "while the conversation is still cached": within T_L of its last request, and with nothing
  changed at its start (S4a-3). Not stated: whether forks issued together all read the cache or some write it again;
  how many at once.
- Size carried: none stated. For illustration only: at W = 100 K and r = 0.1 a fork weighs like 10 K fresh tokens
  plus its prompt and output [mine; r is Q3, not measured].
- Group: 4.
- Competes with, depends on: S4a-1 (a prefix the kit wrote, any model, none of the session's text) against this (the
  session's text and model, nothing to write first); group 6, point 1b (the fork cannot go to a weaker model).
- Opened: `E\plugins_mods_api.md`:80-96.

### S4a-3. The prompt cache's rules as the platform states them: prefix, breakpoint, lifetime, what restarts it
- From: `ACC-P42`: P42-77 (`E\plugins_mods_api.md`:127-180), P42-78 (:182-190), P42-48 (`E\plugins_create.md`:160-221),
  P42-37 (`E\plugins_components.md`:284-318). `ACC-P43`: P43-46 (`E\plugins_mods_reference.md`:47-55). `ACC-O7a`:
  O7a-28 (H:1287-1348), O7a-T4 (H:3633-3667).
- In the field: "The API caches the start of a request, called the prefix, up to a cache breakpoint that you set ...
  Later calls then read it from the cache instead of paying the full input price for it" (:129). Static text first,
  changing text after the breakpoint. "`system` comes before `prompt` in the prefix, so a breakpoint in `prompt`
  covers `system` too, and a call with a different `system` misses the cache" (:167). **Lifetime:** "a cache entry
  lasts five minutes after its last use. The TTL comes from the user's Claude Code settings, not from the call. For
  one hour, set `subagentPromptCacheTtl` to `1h`" (:156). **Breakpoints:** "up to four" a request; one more returns
  an `api-error` (:157). **The check:** `usage.cache_creation_input_tokens` and `usage.cache_read_input_tokens`;
  "the first call writes tokens and later calls within the TTL read them"; every call writing and none reading means
  "the prefix differs between calls or the calls are further apart than the TTL" (:171-173). **Silent misses**, both
  fields at zero: "The prefix is too short: the API doesn't cache a prefix under the model's minimum length, and it
  returns no error"; caching disabled by a variable; a gateway strips the field "and still return[s] success";
  another mod rewrote the start (:175-180). A hook that appends to another's prompt keeps the breakpoints; one that
  "changes the start of `prompt` removes them" (:190) [all opened]. **In a running conversation:** a changed
  system-prompt section, tool description or tool list reaches the model only with `breakPromptCache: true`, and then
  "the prompt cache starts over, so that turn is slower and more expensive" (reference:49-55) [opened]; a plugin
  whose loading mid-conversation "would invalidate the prompt cache" is held (P42-48) [account]. **The cache belongs
  to the model:** `prompt_cache_warm` is "Whether the current model's prompt cache is likely still warm, meaning the
  switch forfeits it"; a main conversation's lifetime is `"5m"` or `"1h"` (H:3644-3645) [opened]. **On resume:**
  `prompt_cache_likely_expired` is true "when the last response is older than the session's prompt cache lifetime or
  a later compaction replaced the cached conversation"; the example is 182,340 tokens re-sent after 90 minutes
  (H:1328-1346) [opened]. An agent file may carry `experimental.cacheTtl` (P42-37) [account].
- In the kit: Q4 and Q5, and group 6, point 1a (text already paid for; the tree of prefixes).
- Law carried: a request reads at weight r every token of its start that equals, block for block, a start written
  for the same model with the same system text and last used less than T_L ago; from the first difference on,
  everything is fresh or written. T_L runs from the last use, not from the write, so a prefix read at least once
  every T_L does not lapse [mine, from "after its last use"]. Keeping a prefix of P tokens alive through an idle
  stretch T costs about (T / T_L) r P; letting it lapse costs w P at the next start: keeping it is the cheaper while
  T < T_L w / r [mine; w and r are Q3]. In the record's tree of prefixes each cached level needs a breakpoint, so
  one request can mark at most four levels (root, area, sub-area, the place's own static text) [mine].
- Condition carried: a choice: the order of text and where the breakpoints sit. The platform's: T_L (five minutes,
  or an hour by a user setting that the call cannot set); four breakpoints; a minimum length whose value is not in
  these pages; one cache per model. Breaks without an error in the four ways listed: whether a write and a read
  happened is known only from the two usage fields.
- Size carried: T_L = 5 minutes or 1 hour; four levels; the page's case of a resumed conversation (182,340 tokens
  written again after 90 minutes). No weight is stated: the size of group 6 still hangs on Q3.
- Group: 6.
- Competes with, depends on: S4a-5 (a prefix written for one model serves no other: list (d), 1); S4a-14 (text put in
  after the prefix against text put into it); group 9 (b) (which prefixes are kept alive is a spending of r P a
  lapse-time each); group 2's split of preparation into program-made and model-read.
- Opened: `E\plugins_mods_api.md`:127-190; `E\plugins_mods_reference.md`:47-55; H:1324-1347, 3633-3667.

### S4a-4. What a worker of the session kind carries on every request before any work
- From: `ACC-P42`: P42-9 (`E\features-overview.md`:215-233), P42-4 (:95-142, 247-251), P42-10 (:253-269), P42-75
  (`E\plugins_mods_api.md`:49-78). `ACC-P43`: P43-59 (`E\plugins_overview.md`:47-59). `ACC-O7a`: O7a-32 (H:1486-1521).
- In the field: the table of what loads and how often it is paid: CLAUDE.md, at session start, "Every request"; the
  output style, "Every request"; skills, "Descriptions at start, full content when used", "Low (descriptions every
  request)"; MCP servers, "Tool names; full schemas on demand", "Low until a tool is used"; code intelligence, "Low;
  reduces file reads elsewhere"; subagents, "Isolated from main session"; hooks, "Zero, unless hook returns
  additional context" (:223-231). "Too much can fill up your context window, but it can also add noise that makes
  Claude less effective; skills may not trigger correctly, or Claude may lose track of your conventions" (:217)
  [opened]. The rule of thumb: "Keep CLAUDE.md under 200 lines"; rules with `paths` frontmatter "only load when
  Claude works with matching files" (P42-4). An enabled plugin puts each invocable skill's and agent's name and
  description "in Claude's context on every turn ... even in sessions where nothing from the plugin runs" (P43-59).
  A skill is chosen by matching the task to descriptions, and "If descriptions are vague or overlap, Claude may load
  the wrong skill or miss one" (P42-10). A deferred tool shows "its name but not its description until it searches
  for it" (P42-75). `InstructionsLoaded` reports every instruction file loaded, with the reason (`session_start`,
  `nested_traversal`, `path_glob_match`, `include`, `compact`) (O7a-32) [account].
- In the kit: R1 and Q6: the part of every window of a session-kind worker that is there before the place's own
  text. As a rule: what every worker needs sits once in the cached prefix; what some need is opened by a rule on the
  files in hand or on demand.
- Law carried: over n requests a session-kind worker pays its always-loaded set n times (at weight r while the start
  is unchanged), where the single request of S4a-1 pays none of it [mine, from the table and R1]. `paths` rules are
  an opening rule by file match made by a program (group 9 (a)'s opening rule in the platform's form); the on-demand
  skill is an opening by the model's judgment of a description, whose error (the wrong one, or none) the page names
  and does not size.
- Condition carried: the set is the kit's to keep small (a choice); the description match is the model's. To be
  measured: the always-loaded tokens of a worker in this repository (the first request's usage, S4a-7).
- Size carried: 200 lines for the always-loaded file. No token figure is on the page.
- Group: 9.
- Competes with, depends on: S4a-3; S4a-14; group 9 (b) (a fixed budget spread over what is kept loaded).
- Opened: `E\features-overview.md`:215-233.

### S4a-5. The model chosen by a program: per request, per worker at its start, and what a change costs
- From: `ACC-P43`: P43-24 (`E\plugins_mods_events.md`:311-347), P43-47 (`E\plugins_mods_reference.md`:57-69).
  `ACC-P42`: P42-37 (`E\plugins_components.md`:284-318). `ACC-O7a`: O7a-10 (H:601-608), O7a-42 (H:2033-2062), O7a-T4
  (H:3549-3702), O7a-T5 (H:3704-3755), O7a-T10 (H:4121-4160).
- In the field: `turn.step` fires when "Claude Code is about to send one request to the model. A turn with tool calls
  has several"; a hook can "send it to a different model with `next({ ...e, model })`, or answer without calling the
  model"; it "runs for subagents' requests too" (events:318, 339, 347). `agent.spawn`: "To choose the model of one
  that is starting, call `next({ ...e, model })`"; for a resumed run, "Claude Code ignores the change" (reference:59-65).
  An agent file names `model`, `effort`, `maxTurns` (P42-37) [account]. What ran can differ from what was asked:
  `resolvedModel` "may differ from the requested model"; `modelsUsed` is set "only when the model was swapped
  mid-run" (H:2051-2052). A requested switch of a session's model passes PreModelSwitch, whose input says what it
  costs (`context_tokens` re-sent, the warm cache forfeited); an automatic fallback does not pass it and is seen only
  afterwards (O7a-T4, O7a-T5). Prompt and agent hooks run by default on "the one Claude Code uses for background
  functionality" (H:4125) [all opened but P42-37].
- In the kit: group 6, point 1b (the cascade of model strength; v2's D100, a model per part). The platform's three
  places where a program sets the model: a mod's own request (S4a-1), each request of a turn, each worker's start.
- Law carried: because the cache is per model (S4a-3), a request sent to another model in the middle of a worker
  reads nothing the first model wrote: it costs the whole context again as a write, w x `context_tokens`, on the new
  model [mine, from H:3643-3646]. So the cascade costs nothing extra where the model is fixed at a worker's start,
  and a full write of the window where it changes inside one.
- Condition carried: per-request routing needs a mod; a resumed worker keeps its model; a fallback can change a
  worker's model without the kit's leave, and shows in `resolvedModel`, `modelsUsed` and the per-request `model` of
  S4a-7. Assumed by the record and not stated here: that a stronger model passes every place a weaker one passes.
- Size carried: the page's case of 182,340 tokens re-sent on a switch; 30 seconds for the gate; 5 seconds before a
  late PostModelSwitch output is put off to the request after.
- Group: 6.
- Competes with, depends on: S4a-3 and the tree of prefixes, which wants one model for all places under a shared
  prefix (list (d), 1). This repository's tier routes are its present form [record, CLAUDE.md rule 5].
- Opened: `E\plugins_mods_events.md`:311-347; `E\plugins_mods_reference.md`:57-69; H:2044-2062, 3549-3755, 4121-4160.

### S4a-6. The limits a run carries, and what happens at them
- From: `ACC-P43`: P43-4 (`E\plugins_mods_api.md`:353-362), P43-5 (:364-376). `ACC-P42`: P42-13
  (`E\hooks-guide.md`:84-207). `ACC-O7a`: O7a-63 (H:3035-3061), O7a-57 (H:2644-2735).
- In the field: in a `claude -p` run or an Agent SDK session a mod's call is refused with a reason at a limit.
  `--max-turns`: "turns from your mod's prompts and from subagents it spawns count"; "If the run takes another prompt
  ... the turn count resets". `--max-budget-usd`: "The limit applies to the run's total cost so far. That total keeps
  adding up when the run takes another prompt, so a retry returns the same reason". "the host has ended its input":
  final (:359-361). A mod that submits a prompt at the end of every turn runs "until you stop it yourself"; with a
  limit "the mod's next prompt is refused instead of starting a turn, and the run ends" (:366-374) [opened]. A turn
  ended by an API error fires `StopFailure` with `error` `rate_limit`, `billing_error`, `server_error` (also for an
  HTTP 529) and others; nothing can be decided there (O7a-63). At a usage limit the notifications are
  `quota_auto_resume_fired` (the task continues "at the reset or sooner"), `quota_auto_resume_stale` (the computer
  slept more than about 30 minutes: it waits for a key press) and `quota_auto_resume_disabled` (the reset "more than
  24 hours away", or "the continued task kept hitting the limit") (P42-13, O7a-57) [account].
- In the kit: group 5, points 4 and 6 (the back-off from a hard limit; what is given up in order), and this
  repository's rule of an agreed cap [record, CLAUDE.md rule 5]. As a rule: a headless run carries a cap the platform
  itself holds, in turns; the cap in tokens is the kit's own to count (S4a-7).
- Law carried: the platform's caps are in turns and in money, not in tokens or meter points. At a cap, new work is
  refused with a named reason and the run ends; the turn cap is renewed by every outside prompt and the money cap
  never. The plan's own limit has no cap in front of it: it is signalled after it is crossed (`rate_limit`, the
  quota notices).
- Condition carried: `-p` and SDK runs only. Floors: a mod's prompts refused at the limit from v2.1.299, subagent
  turns counted from v2.1.304; on earlier versions "the run can go past the limit". For group 5's back-off the
  signals exist; how late they are is not stated.
- Size carried: the example `--max-turns 5`; about 30 minutes; 24 hours.
- Group: 5.
- Competes with, depends on: S4a-30 (a loop held open by a Stop hook has no cap of its own once tools are called);
  S4a-33 (what is refused after a person's stop).
- Opened: `E\plugins_mods_api.md`:353-376.

### S4a-7. Where each of the kit's numbers can be read by a program
- From: `ACC-P43`: P43-24 (`E\plugins_mods_events.md`:311-347), P43-7 (`E\plugins_mods_api.md`:416-444), P43-48
  (`E\plugins_mods_reference.md`:71-92). `ACC-O7a`: O7a-42 (H:2033-2062), O7a-14 (H:751-801), O7a-52 (H:2373-2436),
  O7a-54 (H:2469-2529), O7a-28 (H:1287-1348), O7a-T15 (H:4437-4452).
- In the field: per request, to a `turn.step` hook: "`result.usage` holds the token counts the Claude API reports
  for a request, plus the `model` that answered: `input_tokens`, `output_tokens`, `cache_read_input_tokens`, and
  `cache_creation_input_tokens`", for subagents' requests too (`e.agentId`); per turn, `turn.complete` gives
  `e.usage` ("the turn's token totals"), `e.durationMs` and the reason (`answer`, `aborted`, `refusal`, `error`)
  (events:317-339) [opened]. `$.session.usage()` "returns context window use and plan limits" (api:428) [opened].
  **A trap:** the Agent tool's `totalTokens` is the "Token count from the subagent's final API request ... This
  isn't a total across the whole run", and `usage` the same; whole-run rollups come from "the token and cost
  counters filtered to `query_source` `"subagent"`"; a background launch returns no usage at all (H:2044-2060)
  [opened]. Time: `totalDurationMs` of a subagent; a tool's `duration_ms`, which "Excludes time spent in permission
  prompts and PreToolUse hooks" (O7a-52, O7a-54) [account]; each gate's own run time in the debug log's `Hooks:`
  lines (H:4448) [opened]. Ties: `prompt_id` equals the telemetry `prompt.id`; `transcript_path` "may lag the
  in-memory conversation" (O7a-14) [account]. On resume, `context_tokens` and `seconds_since_last_response`
  (O7a-28). Where the built-in guard is loaded, only an organisation's mod sees the host's own model requests as
  `http.fetch` events (P43-48).
- In the kit: Q2, Q3, Q6, Q7 and Q13, and the record's section 6, items 6 and 7.
- Law carried: Q6 for a worker is the sum over its requests of (input + cache read + cache written) over the tokens
  it took in; all terms are reported per request, with the model, to a program in the session. Q7 needs the kit's
  own tie from a place to a turn or agent id. The Agent tool's `totalTokens` is one request of n, so it understates
  a worker's spend by about the factor Q6 itself [mine]. The record's item 6, "whether a program can read" the
  meter, is answered by the page for a program inside a session (`$.session.usage()`); how late that reading is, and
  in what unit the "plan limits" come, is in the type declarations and not in these pages.
- Condition carried: `turn.step`, `turn.complete` and `$.session.usage()` need a mod (S4a-38); the debug lines need
  v2.1.296 and a debug run.
- Size carried: none stated.
- Group: new: measuring the result.
- Competes with, depends on: counting from transcripts per message id, this repository's present way [record]; the
  transcript "may lag", the per-request event does not.
- Opened: `E\plugins_mods_events.md`:311-347; `E\plugins_mods_api.md`:416-428; H:2044-2062, 4437-4450.

---

## Part 2. What a worker holds and sees; copies; messages

### S4a-8. The subagent: its own window, a summary back, and what it starts with
- From: `ACC-P42`: P42-3 (`E\features-overview.md`:75-93), P42-11 (:295-312), P42-37 (`E\plugins_components.md`:78-88,
  284-318). `ACC-O7a`: O7a-58 (H:2737-2777), O7a-42 (H:2033-2062), O7a-59 (H:2779-2816).
- In the field: a subagent is an "isolated worker with its own context" that "Uses a separate window with its own
  input and output tokens"; "Work happens separately, only summary returns"; it "might read dozens of files ... but
  your main conversation only receives a summary" (P42-3). It starts with: its own system prompt ("not the Claude
  Code system prompt"), the full content of the skills its file lists, CLAUDE.md and git status, and "Whatever
  context the lead agent passes in the prompt"; the built-in Explore and Plan agents start with neither CLAUDE.md nor
  git status, and `omitClaudeMd` drops the instruction files (P42-11). An agent file's body "is its system prompt";
  its fields include `model`, `effort`, `maxTurns`, `autoCompactWindow`, `tools`, `disallowedTools`, `skills`,
  `background`, `isolation` (only `"worktree"`); a plugin's agent file "can't add hooks or MCP servers on its own"
  (P42-37). A `SubagentStart` hook "can't block subagent creation, but [it] can inject context" at the start of the
  conversation, again "only when the subagent's context doesn't already hold the copy" (O7a-58). What comes back is
  the final text blocks, or with `SubagentHandback` the `message` of that call; to add to the parent after a return,
  "a `PostToolUse` hook on the `Agent` tool" (O7a-42, O7a-59) [all account; H:2044-2062 opened].
- In the kit: group 9 (what a worker is given to see) and group 8 (D92: the worker holds nothing afterwards). The
  start text of a session-kind worker has three writers: files (the system prompt, the skills), a program (the
  start hook), and the lead (the prompt).
- Law carried: the lead's window grows by the summary only; the subagent's own spend is separate and is the sum of
  its n windows (R1). The parts written by files and by a program are the same for every worker of one type, so
  they can form a shared start; the lead's prompt is the part that differs per place [mine]. The summary is written
  by a model: by group 8, point 6, the weakest kind of statement in a record.
- Condition carried: `maxTurns` bounds n (a choice). Not stated here: whether two subagents of one type read one
  cached start (S4b's pages, or a measurement by S4a-7's fields).
- Size carried: none stated (a `name` over 256 characters is ignored).
- Group: 9.
- Competes with, depends on: S4a-1 (no tools, one request) against this (tools, n requests): list (d), 2; S4a-14.
- Opened: H:2044-2062.

### S4a-9. Who decides what runs next: a model turn by turn, or a script
- From: `ACC-P42`: P42-6 (`E\features-overview.md`:44-45, 144-155), P42-41 (`E\plugins_components.md`:147-164).
- In the field: "With subagents, Claude decides turn by turn what runs next. In a workflow, the script decides."
  Dynamic workflows "are scripts Claude writes that run many subagents in the background and return one result";
  they are for a job that "outgrows a handful of subagents" or where "you want the findings cross-checked before
  you see them" (features-overview:146-153). A workflow file is "a `meta` block, then a script body that orchestrates
  several subagents": in the example one `agent(...)` call with a JSON `schema` returns a list of files, then
  `pipeline(found.files, file => agent(..., { label: file }))` runs one agent per file, and the script returns
  `audits.filter(Boolean)` (components:147-164) [both opened].
- In the kit: group 5, point 2 ("The centre that does bind is one made of model turns") and group 1, point 2 (a
  program's cut). The platform's form in which a program hands out the pieces: one call lists them in a fixed
  schema, and a loop starts one worker for each.
- Law carried: inside a workflow no model turn is spent on deciding what runs next, where a lead that starts
  subagents spends one turn per decision, each re-reading the lead's window (R1) [mine]. A `schema` makes a worker's
  return a fixed form that a program reads: the record's facts "come from programs" (group 8, point 6).
- Condition carried: a workflow's agent is a subagent (session kind, n requests each). The page on workflows itself
  (their width, their limits, how a result returns) is not in this group's texts: the record's "16 workflow agents
  by default" (Q1) is not from these accounts.
- Size carried: none ("a handful" is not a number).
- Group: 5.
- Competes with, depends on: S4a-1 (a program that sends single requests itself) for the same place, the hand-out;
  S4a-32 (a timer in a mod as the program that decides).
- Opened: `E\features-overview.md`:144-155; `E\plugins_components.md`:147-164.

### S4a-10. Several tool calls in one request, and the batch as the boundary between two requests
- From: `ACC-O7a`: O7a-55 (H:2531-2586), O7a-22 (H:1030-1073). `ACC-P42`: P42-20 (`E\hooks-guide.md`:468-507).
- In the field: PostToolBatch "Runs once after every tool call in a batch has resolved, before Claude Code sends the
  next request to the model. `PostToolUse` fires once per tool, which means it fires concurrently when Claude makes
  parallel tool calls." Its input lists every call with a `tool_response` that is "the same content the model
  receives". It can add context "injected once before the next model call", and "Returning `decision: "block"` or
  `continue: false` stops the agentic loop before the next model call"; the message "stays in the conversation"
  (H:2533-2586) [opened].
- In the kit: R1 and group 7, point 3 (the end of a pass): the boundary between two requests of a worker is a place
  where a program sees everything the next request will add to the window, and can end the pass there.
- Law carried: a worker's requests number its batches plus one, so k reads issued as one batch cost one more
  request and k reads issued one at a time cost k more, each re-reading the window (R1) [mine]. At each boundary the
  tokens about to enter are known to a program (the sizes of the `tool_response` values), which is what group 7's
  rule for the end of a pass needs in order to be applied by a program and not by the worker.
- Condition carried: whether a model issues its reads together is the model's doing; these pages state no rule for
  it. Stopping at the boundary leaves the worker's window as it is (the record's state is the kit's to write).
- Size carried: none.
- Group: 7.
- Competes with, depends on: S4a-30 (the gate at a worker's finish) for where a pass is ended; S4a-15, S4a-16.
- Opened: H:2531-2586.

### S4a-11. Where a value lives decides how long it lasts
- From: `ACC-P43`: P43-37 (`E\plugins_mods_interface.md`:1249-1266), P43-38 (:1268-1370), P43-10
  (`E\plugins_mods_create.md`:34-51, 218-262), P43-12 (:53-58). `ACC-P42`: P42-46 (`E\plugins_components.md`:606-639),
  P42-70 (`E\plugins_manifest-reference.md`:551-608), P42-18 (`E\hooks-guide.md`:367-422), P42-31 (:948-963).
  `ACC-O7a`: O7a-30 (H:1395-1445), O7a-66 (H:3189-3222), O7a-11 (H:610-679), O7a-T6 (H:3757-3800).
- In the field: "Where a mod keeps a value decides how long the value lasts": a module variable, until "The module
  reloads"; `$.state`, until "The session ends, or the user runs `/clear`, `/resume`, or `/branch`"; `$.store`, until
  the mod deletes it "or no session reads or writes the store for `cleanupPeriodDays`", a JSON file per plugin under
  `~/.claude/plugins/store/`, and in a hosted cloud session on that session's own machine (interface:1253-1266)
  [opened]. A reload reruns `register` and resets module variables (P43-10). After `/clear`, `/resume`, `/branch`
  every `$.state` value is at its default and `session.start` does not fire again; unless the stored value is copied
  back, "a callback that saves the `$.state` value writes the default over what you stored" (P43-38). A plugin's
  install folder changes with each version ("Don't write state there"); its data folder "survives updates" (P42-46,
  P42-70, O7a-11). `CLAUDE_ENV_FILE` keeps exported variables "for the shell commands Claude runs later", until the
  next change of directory clears them; PowerShell commands get them only when every line is a plain assignment
  (O7a-30, O7a-66, P42-18). A mod a model wrote is deleted with its session's folder after `cleanupPeriodDays`
  (P43-12) [account]. What runs at a session's end has 1.5 seconds for all hooks together unless raised, to at most
  60 (H:3789-3791) [opened].
- In the kit: group 8 (D92: "The state of the work is kept with the work"). Each store of the platform, with what
  ends it, so that the place of the record can be read off.
- Law carried: a value outlasts exactly the events its store outlasts: a reload ends module variables; a clear, a
  resume or a branch ends session state; idleness of `cleanupPeriodDays` and a change of machine end the store;
  a file in the work folder is ended by none of these [the last mine]. A record a later worker needs cannot sit
  in a store that ends before the job does. What is written only at a session's end has 1.5 seconds.
- Condition carried: the store is per machine and shared by all local sessions (S4a-12).
- Size carried: 1.5 seconds, up to 60; the store 4 MiB in all; `cleanupPeriodDays` 30 days by default (H:2215
  [opened]).
- Group: 8.
- Competes with, depends on: S4a-12; S4a-13 (the window itself as the place of state).
- Opened: `E\plugins_mods_interface.md`:1249-1266; H:3757-3800.

### S4a-12. One store, several sessions: an update is lost between a read and a write
- From: `ACC-P43`: P43-39 (`E\plugins_mods_interface.md`:1372-1393), P43-50 (`E\plugins_mods_reference.md`:98-100),
  P43-52 (:179-230).
- In the field: "Local sessions on your machine that run your mod share one `$.store`. A `get` followed by a `set`
  isn't atomic. When two sessions each read a value, change it, and write it back, they race, and the second write
  replaces the first." Two measures "To make a lost write less likely": "Give each item its own key: a `set` changes
  only its own key"; "Read again right before you write ... Another session's write is still lost if it lands
  between your `get` and your `set`" (interface:1374-1379). "`$.fs.write` isn't atomic: it replaces the file's
  content in place, so another process can read a partly written file" (reference:100) [both opened].
- In the kit: v2's part 5 (the ledger: claims, leases, generations) and group 10 (never two writers on one text).
  What the platform's own shared store gives a ledger and what it does not.
- Law carried: with several writers reading, changing and writing one key, an update is lost whenever two overlap;
  with a key per item and one writer per key none is lost (the page's first measure, read as a rule) [mine]. A claim
  ("this place is taken") needs a take that cannot be shared; the store has none. The record's own form of that
  take is a rename (C3) [record]; `$.fs` is listed with `read`, `write`, `exists`, `stat` and `list` only (P43-7).
- Condition carried: one writer per key is met where each place's entry is written only by the program that owns
  the place (a choice). Not in these pages: whether a program started with `$.process.run` gives the exclusive step.
- Size carried: 4 MiB of JSON for the store; 4 MiB a file.
- Group: 10.
- Competes with, depends on: the record's version checks on writes (DB-C; group 10) for the same place.
- Opened: `E\plugins_mods_interface.md`:1372-1393; `E\plugins_mods_reference.md`:98-100.

### S4a-13. Compaction: the platform's own summary of a worker's window, and what a program can do around it
- From: `ACC-P42`: P42-16 (`E\hooks-guide.md`:313-337). `ACC-O7a`: O7a-26 (H:1167-1206), O7a-32 (H:1486-1521), O7a-58
  (H:2737-2777), O7a-T2 (H:3485-3519), O7a-T3 (H:3521-3547).
- In the field: "When Claude's context window fills up, compaction summarizes the conversation to free space. This
  can lose important details"; a `SessionStart` hook with matcher `compact` puts chosen text back "after every
  compaction" (P42-16) [account]. Before it, a hook can block: a compaction started ahead of the limit is skipped
  "and the conversation continues uncompacted"; one started "to recover from a context-limit error" fails the
  request. A hook's stdout becomes "instructions for the compaction summary", up to 10,000 characters (H:3496-3519).
  After it, a hook receives `compact_summary` (H:3534) [opened]. Instruction files load again with the reason
  `compact` (O7a-32); a subagent's start text is injected again once auto-compaction has dropped it (O7a-58); "a
  later compaction replaced the cached conversation" (H:1330) [opened].
- In the kit: group 8, point 1 (a record that is too coarse loses "the slow things") and group 7, point 3 (a pass
  that ends before the window is full).
- Law carried: a compaction is a hand-over from a worker to itself through a summary a model wrote, and it gives up
  the cached conversation (the next request writes the new one at w) [mine]. What a program holds outside the
  window comes back exactly, up to 10,000 characters a string; what was only in the window comes back as
  summarised. The summary is given to a program afterwards, so what a compaction dropped can be compared with what
  later work needed: the record's test for coarseness (group 8, point 2) has its input here [mine].
- Condition carried: a worker that ends before its auto-compact window never meets this (a choice: `maxTurns`,
  `autoCompactWindow`, the end of a pass).
- Size carried: 10,000 characters for the steering text and for each re-injected string.
- Group: 8.
- Competes with, depends on: group 7, point 3, and the lot-sizing point of the record (a worker ended early) against
  a worker that runs on through compactions: list (d), 11.
- Opened: H:3485-3547, 1324-1331.

### S4a-14. Text a program puts into a window: where it lands, its cap, its wording, its staleness
- From: `ACC-O7a`: O7a-24 (H:1088-1124), O7a-26 (H:1167-1206), O7a-27 (H:1208-1281), O7a-33 (H:1523-1607), O7a-29
  (H:1350-1393), O7a-T12 (H:4261-4369). `ACC-P42`: P42-23 (`E\hooks-guide.md`:548-598, 954), P42-24 (:600-650).
  `ACC-P43`: P43-23 (`E\plugins_mods_events.md`:263-309).
- In the field: `additionalContext` is wrapped "in a system reminder" and inserted "at the point where the hook
  fired. Claude reads the reminder on the next model request" (H:1169). By event: at a session's or subagent's
  start, "before the first prompt"; "alongside the submitted prompt"; "next to the tool result"; "at the end of the
  turn" (H:1184-1188). "When several hooks return `additionalContext` for the same event, Claude receives all of the
  values" (H:1190). **The cap:** each string, and plain stdout, "capped at 10,000 characters", each "measured on its
  own"; over it the text goes to a file and the model gets the path "and a preview of up to the first 2,000
  characters"; "Claude Code doesn't ask Claude to read the file"; "this cap has no setting or environment variable
  to raise it" (H:1098-1102). **The wording:** "Write the text as factual statements rather than imperative system
  instructions ... Text framed as out-of-band system commands can trigger Claude's prompt-injection defenses"
  (H:1204). **Staleness:** the text is saved in the transcript; on resume, for mid-session events, it is replayed and
  the hook is not run again, "so values like timestamps or commit SHAs become stale" (H:1206) [all opened]. Plain
  stdout counts as context on four events only (P42-23); a field at the wrong level is ignored without an error
  (P42-24). A hook on a prompt cannot replace it (O7a-27); a mod can rewrite it, add text "only Claude reads", or
  drop it, and has events for each system-prompt section, the first message's context and a skill's text (P43-23).
  `initialUserMessage` is "the first user message of the session" in a `-p` run (O7a-29). A background hook's text
  arrives "on the next conversation turn" (O7a-T12) [account, T12 opened].
- In the kit: group 9 (what goes into a prefix and into the record) and group 1 (the neighbour's side "as fixed,
  read-only text"). The routes by which a program, not a model, puts text before a worker, each with where the text
  lands against the cached start.
- Law carried: text injected at a hook lands after everything already in the conversation, so it leaves the cached
  start as it was; it is fresh once and is then part of the conversation, re-read at every later request. For a
  string of c tokens in a worker with k requests still to come: about c + k r c [mine, from R1]. Text put into the
  system prompt or a tool's description in mid-conversation restarts the cache instead (S4a-3).
- Condition carried: 10,000 characters is the platform's and cannot be raised: a longer margin or place text does
  not arrive whole by this route, and the file route costs a read the model has to choose to make. The wording
  condition is the platform's too. Values that change (a commit, a time) are stale after a resume unless the
  session-start hook refreshes them.
- Size carried: 10,000 characters, about 2,500 tokens at four characters a token [mine; a rule of thumb]. The
  record's margin (a description "averaging about 130 tokens", B4) fits about nineteen times [mine].
- Group: 9.
- Competes with, depends on: S4a-3 and S4a-4 (the same text in the cached start): list (d), 7.
- Opened: H:1088-1124, 1167-1206, 4261-4369.

### S4a-15. A tool's result cut or replaced by a program before the model reads it
- From: `ACC-O7a`: O7a-52 (H:2373-2436), O7a-27 (H:1208-1281). `ACC-P43`: P43-19 (`E\plugins_mods_events.md`:110-155).
  `ACC-P42`: P42-31 (`E\hooks-guide.md`:948-963).
- In the field: a PostToolUse hook's `updatedToolOutput` "replaces the output before it is sent to Claude"; it "must
  match the tool's output shape", and a value that does not "is ignored and the original output is used". It "only
  changes what Claude sees. The tool has already run"; telemetry keeps the original. "Stripping error details that
  Claude needs can cause it to proceed on a false assumption" (O7a-52) [account]. In a mod, a `tool.call` hook that
  awaits `next(e)` can return a changed result, or `{ deny }` so that "Claude reads your reason in place of what
  `next` returned" (events:148-153) [opened]. Nothing done by the tool is undone (P42-31).
- In the kit: Q6 and group 9 (a). What enters a worker's window from a tool is a program's to cut: a file read
  reduced to the part a place needs, a test run reduced to its failures.
- Law carried: a token taken out of a result is saved once as fresh input and again at every later request of that
  worker, about (1 + k r) per token [mine, from R1]. The cut's error is the record's "miss": a needed line removed.
  It does not show at the cut; it shows as a later fault, in the direction the page names (a false assumption).
- Condition carried: the program has to know what the place needs (the map), and keep the tool's shape. Not known:
  the share of a coding worker's window that is tool results (S4a-7 with S4a-10 gives it).
- Size carried: none stated.
- Group: 9.
- Competes with, depends on: group 9 (a)'s summaries (the cut made before the read) against the cut made after it.
- Opened: `E\plugins_mods_events.md`:132-153.

### S4a-16. The reads and writes a program can register, and the ones it cannot
- From: `ACC-O7a`: O7a-41 (H:1960-2031), O7a-38 (H:1882-1907), O7a-37 (H:1861-1880), O7a-39 (H:1909-1940), O7a-51
  (H:2350-2371), O7a-68 (H:3270-3345). `ACC-P42`: P42-14 (`E\hooks-guide.md`:209-241), P42-25 (:652-769).
- In the field: a hook on a tool call receives the tool's input: for `Read` the `file_path` ("always absolute") with
  `offset` and `limit`; for `Grep` the `pattern`, `path`, `glob`; for `Glob` the `pattern`; for `Edit` and `Write` the
  path and the text (O7a-41, O7a-38). **Not seen as reads:** files named with `@` in a prompt, whose contents are
  inserted "while building the prompt, so no PreToolUse hook fires for them, including hooks matching `Read`"
  (O7a-37). **Writes:** a hook on `Edit|Write` "doesn't see" a file rewritten by a shell command (P42-14, O7a-51);
  for every change, "a `Stop` hook that scans the working tree once per turn", or `git status --porcelain` per call
  (P42-25); a `FileChanged` hook is "a filesystem watcher, not ... inspecting tool calls", for files named ahead
  (O7a-68). A shell command's changed files can be listed for the hook that follows it (`bashEditDiff`): at most 200
  paths, diffs of 5 files, "best effort ... Use the list to find what to review, not to enforce a policy", and
  marked `shared` when "another Bash tool call, such as a subagent's, ran in the same repository at the same time,
  so some listed changes may be that command's" (O7a-39) [all account].
- In the kit: v2's D98 and group 9 (a) ("a registered read of something not given is a miss"); group 1 (whether a
  margin was wide enough); group 10 (a write outside a worker's own text).
- Law carried: the misses a program registers are at most the true misses; the two are equal only where reads by
  shell command and by `@` are closed off or counted as well [mine]. For writes there are two routes with opposite
  faults: the tool-call route names the writer and misses shell writes; the file-system route sees every write and,
  where two workers share one tree, cannot say whose it was (`shared`).
- Condition carried: a tree per worker (S4a-18) makes the file-system route say whose a write was. The single
  request of S4a-1 makes no reads at all: its misses are not registered anywhere and have to be told from its
  answers.
- Size carried: 200 paths; 5 diffs.
- Group: 9.
- Competes with, depends on: S4a-18; S4a-24 (the same holes seen as a gate's cover).
- Opened: account only.

### S4a-17. A language server as the program that answers where a symbol is and whether an edit type-checks
- From: `ACC-P42`: P42-40 (`E\plugins_components.md`:193-205, 428-459), P42-66 (`E\plugins_manifest-reference.md`:319-358),
  P42-9 (`E\features-overview.md`:215-233), P42-2 (:53-69).
- In the field: code intelligence connects a language server "for symbol-level navigation and live type errors"; it
  loads "Diagnostics after edits; symbol locations on lookup", at a cost "Low; reduces file reads elsewhere"
  (features-overview:229) [opened]; "Symbol lookups often replace broad file reads, so net context use can go down"
  (P42-9); the page's trigger for adding it is "reading many files to find a symbol" (P42-2). One server per file
  extension ("the first registered handles those files"); the plugin "doesn't install the server binary"; pushing
  diagnostics into context after edits is on by default; "a request the server never answers fails after 60
  seconds"; a server writing anything but protocol messages is disconnected, which counts as a crash (P42-40, P42-66)
  [account].
- In the kit: group 9 (a), where distance "has to be counted along the map's edges (who uses what)", and group 3,
  point 2 (a check by a program placed directly behind the write).
- Law carried: no number is stated ("often", "can go down"). In the kit's terms: a lookup returns locations, a
  search with reads returns files [mine; the sizes of both are a measurement]. The diagnostics are a look by a
  program: by group 3, point 2, it misses nothing a type checker tests and everything else.
- Condition carried: a server exists for the language and its binary is installed; the code is typed enough for the
  checker to speak (the record's section 9, question 3, is this same condition).
- Size carried: 60 seconds a request; message headers up to 64 KiB and bodies up to 32 MiB.
- Group: 9.
- Competes with, depends on: the map made from syntax (v2, part 1) for the same question; the carry of the structure
  of code (`CARRY-S1.md`).
- Opened: `E\features-overview.md`:223-231.

### S4a-18. A copy of the work tree per worker, made by the platform or by a program of the kit
- From: `ACC-O7a`: O7a-69 (H:3347-3415), O7a-11 (H:610-679), O7a-T1 (H:3417-3483). `ACC-P42`: P42-37
  (`E\plugins_components.md`:284-318), P42-20 (`E\hooks-guide.md`:468-507).
- In the field: a worktree is made for a session started with `--worktree`, for "a subagent with `isolation:
  "worktree"`", for "a workflow agent in its own worktree", and for a background session (O7a-69). A WorktreeCreate
  hook "replaces that default git behavior" and returns the path; if it "fails or produces no path, worktree
  creation fails"; `.worktreeinclude` is then not processed. In a worktree "`${CLAUDE_PROJECT_DIR}` stays put", so
  a hook's script still runs from the main checkout, and "`cwd` follows Claude" (O7a-11) [account]. Afterwards:
  "When a subagent or a workflow agent finishes, Claude Code keeps the worktree your WorktreeCreate hook made for it
  and doesn't run your WorktreeRemove hook. Remove those worktrees yourself"; a branch of such a worktree is never
  deleted by the platform (H:3428, 3443) [opened].
- In the kit: v2's "proposals applied by a program in a copy", and group 10's separate copies merged through tests.
- Law carried: a copy per worker makes every write of that worker its own and undoable by deleting the copy; the
  merge is then the step every piece passes (the s of group 1; in the record's B2, "integration remains sequential
  and test-gated") [record]. On this platform the copies of finished workers stay until a program of the kit
  removes them: their number grows by one per worker [mine].
- Condition carried: the gates stay those of the main checkout (the project path does not move). Not known: what a
  copy costs to make and to remove on this repository and machine.
- Size carried: none stated.
- Group: 10.
- Competes with, depends on: S4a-28 (a write answered by a program, with no copy) and a plain refusal of writes:
  list (d), 6.
- Opened: H:3417-3445.

### S4a-19. Messages between sessions and agents: delivered means queued
- From: `ACC-P43`: P43-6 (`E\plugins_mods_api.md`:378-414), P43-47 (`E\plugins_mods_reference.md`:57-69), P43-2
  (`E\plugins_mods_api.md`:324-337). `ACC-P42`: P42-44 (`E\plugins_components.md`:500-532), P42-6
  (`E\features-overview.md`:144-155).
- In the field: `$.session.send` makes "the same delivery the SendMessage tool makes"; "The call resolves once the
  message is queued, with `{ isDelivered: true }`" (api:382-388). A hook sees a message "before Claude reads it" and
  can keep it from the model; a session set to refuse inbound messages refuses before any hook; "The sender's name
  on a received message is whatever the sender wrote, so don't base a decision on it" (api:409-414). A message to a
  finished subagent starts it again, and that start can be refused (reference:63-65). Named subagents "can also
  message each other" (features-overview:151) [all opened]. A channel lets "an outside system such as a chat app
  send messages into a session" (P42-44) [account].
- In the kit: group 10, point 2 ("Talk between running workers does not carry").
- Law carried: for the platform a message is delivered when it is queued; nothing is stated about when or whether
  it is read. The record's measured figures stand beside this (about a third never read; 21 to 23 % read before the
  recipient's first edit, B5) [record]. A message to a finished worker is a new run on its old window (R1's re-read).
- Condition carried: a program can see every message in and out, so their number and timing can be counted, and
  can consume them. The sender's name is not proof of the sender.
- Size carried: none.
- Group: 10.
- Competes with, depends on: the neighbour's side given as fixed text before the work (group 1; S4a-14): list (d), 8.
- Opened: `E\plugins_mods_api.md`:378-414; `E\plugins_mods_reference.md`:57-69; `E\features-overview.md`:144-155.

---

## Part 3. Gates: what they are, what they miss, how they fail, their order, looks by a model, loops

### S4a-20. An instruction is a request; a hook fires without the model deciding
- From: `ACC-P42`: P42-1 (`E\features-overview.md`:9-51), P42-2 (:53-69), P42-5 (:112-126, 173-191), P42-8 (:202-213),
  P42-12 (`E\hooks-guide.md`:9-74), P42-32 (:965-983), P42-36 (`E\plugins_components.md`:58-76, 211-282). `ACC-P43`:
  P43-40 (`E\plugins_mods_overview.md`:9-25, 204-216).
- In the field: the page's own comparison: a hook "Fires on its event without Claude deciding", a skill is
  "Instructions Claude reads and follows" where "Claude interprets the instructions; outcome can vary"; a hook's
  context cost is "Zero unless the hook returns output". "An instruction like "never edit `.env`" in CLAUDE.md or a
  skill is a request, not a guarantee. A `PreToolUse` hook that blocks the edit is enforcement. If a rule must hold
  every time, make it a hook rather than a prompt instruction." (features-overview:177-189). "CLAUDE.md handles
  always-on context, skills handle on-demand knowledge and workflows, MCP handles external connections, subagents
  handle isolation, and hooks handle automation" (:204) [opened]. Of CLAUDE.md and an output style: "neither is
  enforced" (P42-5). The page's triggers: a convention got wrong twice goes into CLAUDE.md; something to happen
  "every time without asking" is a hook (P42-2). Hooks are "user-defined shell commands" run "at specific points",
  which gives "deterministic control" (P42-12). By where the code runs: a mod, in the host's own process, changes
  "Tool calls, prompts, commands, turns, and what the interface draws"; a settings hook "Whether a tool call or
  prompt goes ahead, a tool call's arguments and result, and context added for Claude"; a skill "What Claude knows
  and does"; an MCP server "Which tools Claude has" (P43-40). A hook's "`"deny"` holds in every permission mode";
  "`PreToolUse` hooks fire before any permission-mode check" (P42-32) [account].
- In the kit: every rule of the kit that reads "never" or "always" (no worker writes the user's files; the gates; the
  give-up list's "never the window"), and the question of what carries it. As a rule the kit could follow: a rule
  that has to hold every time is carried by a program at an event; text in a prefix carries what a worker is to
  know.
- Law carried: a rule in text holds as often as the model follows it, a share no page states ("outcome can vary").
  A rule in a hook holds wherever its event fires before the action, its matcher sees the action, and its program
  reaches a decision: its share is its cover (S4a-24) times the share of its runs that decide (S4a-25) [mine]. A
  hook costs no tokens unless it returns text, where an instruction is paid at every request (S4a-4): moving a rule
  from text to a hook also takes it out of every window.
- Condition carried: there has to be an event at which the action can still be stopped (17 of 34: S4a-21). A rule
  about how to do something well, not about what may happen, has no such event: it stays text.
- Size carried: none ("twice", "the third time" are the page's triggers for people).
- Group: new: enforcement by the platform.
- Competes with, depends on: group 3's layers (a hook is one layer, with the m of S4a-24); S4a-26 for its place among
  other gates.
- Opened: `E\features-overview.md`:173-213.

### S4a-21. The events: where a program is called, which actions can still be stopped, which handlers each takes
- From: `ACC-P42`: P42-20 (`E\hooks-guide.md`:468-507), P42-21 (:509-514). `ACC-O7a`: O7a-1 (H:13-236), O7a-22
  (H:1030-1073), O7a-27 (H:1208-1281), O7a-54 (H:2469-2529), O7a-T9 (H:4076-4119). `ACC-P43`: P43-26
  (`E\plugins_mods_events.md`:414-431).
- In the field: events "fall into three cadences": once a session, once a turn, and "on every tool call inside the
  agentic loop" (O7a-1) [account]. Five kinds of handler: a shell command, an HTTP endpoint, an MCP tool, a single
  model call, a subagent (H:403-409) [opened]. "Exit code 2 is the way a hook signals "stop, don't do this." The
  effect depends on the event, because some events represent actions that can be blocked ... and others represent
  things that already happened or can't be prevented" (O7a-22). By count of the table's rows (a program over
  H:1038-1071): 34 events, 17 that can be stopped: before a tool call, a prompt, a typed command's expansion, a
  skill's injected command; at a worker's, a subagent's and a teammate's finish; at a task's creation and
  completion; a settings change; after a batch of tool calls; before a compaction and a model switch; the two
  elicitation events; the making and removing of a worktree. Rewrites: a tool's input before it runs, a tool's
  output after; a prompt cannot be replaced by a settings hook; nine events take no decision at all (O7a-27). By
  handler kind: twelve events take all five, one takes four, nineteen take only the three program kinds, `Setup`
  takes a command only and `SessionStart` a command or an MCP tool (H:4080-4119) [opened]. The failure event fires
  only for a tool that started: a call rejected before it ran fires nothing (O7a-54). A mod handles the same events
  under the prefix `classic.` (P43-26).
- In the kit: the list of places where a program of the kit can stand: before a turn, before and after a tool call,
  after a batch, at a worker's finish, at a task's opening and closing, at a subagent's start and stop, around a
  compaction, at a session's start and end.
- Law carried: a program can stop an action only at an event that fires before it and is one of the seventeen; at
  the others it learns and can add text, and the action has happened. This is the platform's form of the record's
  finding in group 10 ("Every remedy that was measured to work acts before the write"): before the tool call a
  refusal is possible; after it "the tool already ran".
- Condition carried: a look by a model can be the handler at twelve events only; at a session's start it cannot.
- Size carried: 34 events; 17 stoppable; 12, 1, 19, 1 and 1 by handler kinds.
- Group: new: enforcement by the platform.
- Competes with, depends on: S4a-38 (the mod's finer events: each request, each API call).
- Opened: H:401-411, 4076-4119; the row counts by program over H:33-66, H:1038-1071 and `E\hooks-guide.md`:474-507.

### S4a-22. One gate's contract: what it is given and how its answer is read
- From: `ACC-P42`: P42-23 (`E\hooks-guide.md`:548-598, 954), P42-24 (:600-650). `ACC-O7a`: O7a-14 (H:751-801), O7a-15
  (H:803-827), O7a-17 (H:846-902), O7a-44 (H:2085-2118), O7a-19 (H:914-938), O7a-6 (H:419-447), O7a-7 (H:449-501).
- In the field: the handler gets the event as JSON: the session, the working directory, the permission mode, the
  effort level, for a subagent its id and type, and the event's own fields (O7a-14). It answers by exit code or by
  one JSON object on stdout with exit 0: "Choose one approach per hook" (P42-24). Exit 0 with no output "means the
  hook has no decision to report ... staying silent doesn't approve it"; exit 2 blocks, and its stderr goes to the
  model "as feedback so it can adjust" (P42-23, O7a-1). "Exit code 1 without valid JSON output is a non-blocking
  error ... even though 1 is the conventional Unix failure code. If your hook is meant to enforce a policy, use
  `exit 2`" (O7a-17). Before a tool call the answers are `allow`, `deny`, `ask` and `defer`, and a rewrite
  "Replaces the entire input object"; the permission rules are then applied "against the input your hook returns,
  not the input Claude sent" (O7a-44) [account]. The `if` field "holds exactly one permission rule" and is read on
  six events only; elsewhere a hook with `if` "doesn't run" (H:426-431). A command runs through a shell or, with
  `args`, directly with no shell (O7a-7). A decision printed by a background process "after Claude Code has stopped
  reading doesn't block the tool call": "Print the decision before you start a background process" (H:921-923)
  [opened].
- In the kit: the form any gate of the kit takes when a settings hook carries it: v2's gates, the sorter's checks,
  the gate at a hand-back.
- Law carried: a gate's answers are: none, allow, ask, deny, put off; with them an optional rewrite and an optional
  text for the model. Silence is neither leave nor refusal. A refusal carries its reason to the model as its next
  input, so a gate that rejects also instructs: the record's look that sends a place back with the fault named
  (group 3; group 7, point 1) is this form.
- Condition carried: in the command form a gate is a new process at every action it matches; the `if` filter exists
  for "avoiding the process spawn overhead" (H:13-222, O7a-1). What that costs per gated action on this machine is
  a measurement (the `Hooks:` lines of S4a-7).
- Size carried: the timeouts of list (b).
- Group: new: enforcement by the platform.
- Competes with, depends on: S4a-38 (a handler inside the host: no process per action); S4a-25.
- Opened: H:419-447, 914-938.

### S4a-23. Several gates on one action: all run at once and the most restrictive answer holds
- From: `ACC-P42`: P42-22 (`E\hooks-guide.md`:516-546, 963), P42-7 (`E\features-overview.md`:51, 193-200), P42-52
  (`E\plugins_create.md`:287-375). `ACC-O7a`: O7a-5 (H:401-417), O7a-2 (H:238-267, 725-741), O7a-44 (H:2085-2118),
  O7a-T4 (H:3694), O7a-T7 (H:3896).
- In the field: "When an event fires, its matching hooks run in parallel. If more than 12 of them are prompt or
  agent hooks, 12 of those run at once and the rest start as running ones finish" (H:411) [opened]. "the most
  restrictive decision applies": "precedence is `deny` > `defer` > `ask` > `allow`" (O7a-44); for a model switch
  "`deny` > `ask` > `allow`"; for an elicitation "a decline from one of them overrides an `accept` or `cancel` from
  another" (H:3694, 3896) [opened]. "Don't rely on one hook's `deny` to suppress side effects in another hook": a
  logging hook has written by the time a guard denies (P42-22). When several hooks rewrite one input, "Claude Code
  doesn't merge the rewrites or guarantee which rewrite the tool runs with" (guide:963) [opened]. From every source
  "Hooks merge: all registered hooks fire for their matching events regardless of source" (features-overview:200)
  [opened]; the same handler in two settings files "runs once", while "A plugin's or skill's copy of the same
  handler stays separate" (H:413) [opened], so a hook present in settings and in a plugin "runs twice" (P42-52).
- In the kit: group 3 ("Layers multiply only if independent") and its order of looks (the earlier F16: the easy and
  plentiful first, the hard last on the least material).
- Law carried: with k gates on one action the action passes only if none refuses, so their misses multiply if they
  are independent (the record's law). The platform adds how they run: all k, every time, together, whatever the
  others answer. The record's order of looks (cheapest first, the dear one only on what is left) therefore has no
  counterpart among hooks on one event: each gate is paid on every action it matches, and the elapsed time is the
  slowest gate's, not the sum [mine].
- Condition carried: an order exists only inside one gate (one program that runs its checks in turn) or across
  events (before the call, after it, at the batch, at the finish), or in the mod chain (S4a-26). A gate's side
  effects cannot lean on another gate's verdict. At most one gate rewrites a given tool's input.
- Size carried: 12 looks by a model at once per event.
- Group: 3.
- Competes with, depends on: the order of looks of group 3 and v2's "cheap checks in order"; S4a-26.
- Opened: H:401-413, 3694, 3896; `E\hooks-guide.md`:963; `E\features-overview.md`:193-200.

### S4a-24. What a gate does not see: the cover of each kind of gate
- From: `ACC-P42`: P42-15 (`E\hooks-guide.md`:243-311), P42-25 (:652-769, 991), P42-26 (:771-820), P42-14 (:209-241).
  `ACC-O7a`: O7a-3 (H:276-361), O7a-4 (H:392-399), O7a-34 (H:1609-1657), O7a-35 (H:1659-1730), O7a-37 (H:1861-1880),
  O7a-38 (H:1882-1907), O7a-40 (H:1941-1958), O7a-54 (H:2469-2529). `ACC-P43`: P43-20 (`E\plugins_mods_events.md`:157-196),
  P43-21 (:198-232), P43-24 (:311-347).
- In the field: a block on the edit tools "covers only those tools": "Claude can still change the protected files
  with shell commands"; deny rules stop some of that, and "Even with those rules, Claude can change `.env` in other
  ways" (P42-15). "If your hook must see every file change ... add a `Stop` hook that scans the working tree once
  per turn" (P42-25). The `if` filter "is best-effort, use the permission system rather than a hook to enforce a
  hard allow or deny" (H:447) [opened]. **Matchers:** a matcher made only of letters, digits, `_`, `-`, spaces, `,`
  and `|` is an exact name, so `mcp__memory` "matches no tool"; any other character makes it an unanchored regular
  expression, so `Edit.*` also matches `NotebookEdit`; on an event without matcher support a matcher "is silently
  ignored" (O7a-3). A `Bash` matcher also sees Monitor commands and can refuse them, not allow or rewrite them
  (O7a-4). Where PowerShell is the shell, "A hook that matches only `Bash` never fires" (O7a-40). **Routes past the
  tool-call gate:** a skill typed as `/name` "bypasses `PreToolUse`" (O7a-34); shell commands a loading skill
  injects, for which a separate event exists that can block and cannot approve or change (O7a-35); files named with
  `@`; the conversation-ending tool (O7a-37). On Windows a path arrives with backslashes, and a check written with
  forward slashes "never matches ... and the tool call proceeds as if the hook had nothing to block" (O7a-38). A
  call rejected before it ran fires no event (O7a-54) [all account]. In a mod, a pattern on a command's text "misses
  other spellings such as `git push -f`" (P43-20) and is "a reminder for Claude" where a real block sits elsewhere
  (P43-21); tool calls the API runs itself fire no hook (events:341) [opened].
- In the kit: group 3, point 2: "a check by a program misses nothing of the kinds of fault it tests and everything
  else, so its m is its cover of the kinds". The platform's pages list, kind of gate by kind of gate, the routes
  around it.
- Law carried: a gate's miss share m is the share of the guarded actions that go by a route the gate does not see.
  For a gate on the edit tools that guards files the routes are shell writes and outside processes; for a gate on
  reads, `@` and shell reads; for a gate on a command's text, every other spelling. A route is closed by a second
  gate of another kind (a scan of the tree at the finish, the permission rules, the sandbox, a copy per worker),
  and such a pair is independent in the record's sense: the two do not share a matcher [mine].
- Condition carried: this machine is Windows [record], so the PowerShell and backslash routes are live here. Not
  known: how often a coding worker takes each route; planted actions count it (list (e)).
- Size carried: none stated.
- Group: new: enforcement by the platform.
- Competes with, depends on: S4a-18 (in a copy the file gate's holes land in the copy); S4a-16; S4a-28.
- Opened: H:435-447; `E\plugins_mods_events.md`:341.

### S4a-25. The direction a gate takes when it fails: open, unless it is told otherwise
- From: `ACC-O7a`: O7a-18 (H:904-912), O7a-20 (H:940-999), O7a-17 (H:846-902), O7a-16 (H:829-844), O7a-21 (H:1001-1028),
  O7a-23 (H:1075-1086), O7a-9 (H:543-599), O7a-8 (H:269-274, 503-541), O7a-7 (H:449-501), O7a-33 (H:1523-1607), O7a-T4
  (H:3698-3702), O7a-T14 (H:4398-4435). `ACC-P42`: P42-34 (`E\hooks-guide.md`:994-1010, 1037-1079), P42-31 (:948-963),
  P42-30 (:910-946). `ACC-P43`: P43-28 (`E\plugins_mods_events.md`:459-494), P43-52 (`E\plugins_mods_reference.md`:179-230).
- In the field: "On most events, when a hook fails or times out, Claude Code still carries out the action. A policy
  hook with a wrong path or a crashing script then lets everything through. To block the action instead, set
  `"onFailure": "block"`" (H:942). What counts as a failure: cannot start; an exit code other than 0 or 2 ("even if
  it printed JSON that allows the action"); an HTTP error; an MCP failure; a timeout; output that cannot be read
  (H:981-988). It has no effect on the four finishing events ("Claude can't repair a hook that won't run") and on
  background hooks (H:992-995). On a timeout "a timed-out hook renders no decision ... so don't count on a stalled
  hook to act as a gate"; the exceptions are a model switch (a timeout blocks it) and a callback of the Agent SDK
  (H:906-908) [all opened]. **Silent forms:** output that does not start with `{` is taken as plain text, "so your
  JSON is ignored. Because the hook exited 0, the transcript shows no error either"; a field at the wrong level is
  ignored (P42-34, O7a-16); "a mistyped path in `settings.json` means the hook never runs" (O7a-17). An HTTP gate's
  error or bad status lets the action through (O7a-23, P42-30, O7a-8); one case closes by itself: an MCP-tool gate
  whose answer cannot be read "gave no verdict", and before a tool call the call is refused (O7a-9). A gate before
  a prompt that times out lets the prompt on without its text (O7a-33) [account]. **On Windows:** without Git Bash a
  failing shell-form gate blocks (O7a-21); a script shim (`.cmd`) cannot be started without a shell (O7a-7); in a
  PowerShell hook a bare `$CLAUDE_PROJECT_DIR` "resolves to `$null`", leaving a script path that does not exist
  (H:4425) [opened]. **Mods:** a hook that "throws, times out, or returns a result of the wrong shape" before
  calling `next` is skipped "and the next handler runs in its place"; "To make a hook that blocks calls fail closed,
  add a `.catch` error handler"; "If the handler itself throws or times out, Claude Code skips the hook as if it
  had no handler" (events:461-485) [opened].
- In the kit: group 3, point 6 ("A layer that has not fired is taken as dead until tested") and its source's "may
  develop unrevealed faults". The platform states which way: a gate that does not reach a decision is an open gate,
  and on several routes nothing reports it.
- Law carried: the share of actions a gate guards is its cover times the share of its runs that reach a decision;
  the other runs pass [mine]. Set to block on failure, the failed runs stop the action instead: the gate's own
  faults are then paid in the pipeline's time and not in its accuracy. At the four finishing events the direction
  cannot be set: a broken gate there lets the worker finish.
- Condition carried: floors v2.1.295 (v2.1.328 for an MCP-tool gate). Whether this repository's own gates (node
  scripts as command hooks [record]) set the field was not looked at.
- Size carried: a stalled command gate holds an action for its timeout, 600 seconds by default, and then lets it
  through; a mod's hook has 10 seconds and its catch handler 1.
- Group: new: enforcement by the platform.
- Competes with, depends on: list (d), 4; S4a-37 (the test that shows a gate is alive).
- Opened: H:904-999, 4398-4425; `E\plugins_mods_events.md`:459-494.

### S4a-26. The order of checks on one tool call, and who can overrule whom
- From: `ACC-P43`: P43-27 (`E\plugins_mods_events.md`:433-457), P43-21 (:198-232), P43-19 (:110-155), P43-41
  (`E\plugins_mods_overview.md`:64-91, 171-181), P43-44 (:218-253), P43-48 (`E\plugins_mods_reference.md`:71-92), P43-57
  (`E\plugins_mods_test.md`:370-429). `ACC-P42`: P42-32 (`E\hooks-guide.md`:965-983). `ACC-O7a`: O7a-49 (H:2238-2280),
  O7a-50 (H:2282-2348), O7a-56 (H:2588-2642).
- In the field: on a tool call, in order: the pre-tool hooks of managed settings ("When a managed hook blocks the
  call, no mod's `tool.call` hook runs"); the mods' hooks as one chain (first the built-in guard and the
  organisation's mods, then "Mods you install", then appended and other built-in ones); then, "after the last mod
  calls `next`", the pre-tool hooks "from every other settings file and from plugins' `hooks/hooks.json`"; then the
  permission decision, itself an event; then the prompt, the classifier of auto mode or a permission hook; then the
  tool. "The first mod is outermost: it sees the event before the others and the result after them, and it decides
  whether the others run at all. A later mod can't stop an earlier one from seeing an event." "A mod that answers
  `tool.call` without calling `next` keeps them from running" (events:439-457) [opened]. A settings hook's refusal
  holds in every permission mode and its leave "can't loosen restrictions past what permission rules allow"
  (P42-32); yet "A mod can approve many tool calls that your `deny` or `ask` rules or your `PreToolUse` hooks would
  stop, unless the built-in guard prevents it" (P43-41). A permission hook and a permission host race: "whichever
  decides first applies" (O7a-49); such a hook "can't approve what a deny rule refuses" (O7a-50). After a denial by
  the classifier a hook may tell the model it may retry; "Claude Code doesn't reverse the denial itself" (O7a-56).
  The organisation's tiers can skip other mods' hooks and refuse another mod at load (P43-48, P43-57); one built-in
  mod "Guards what your organization manages from the mods a user installs" (P43-44) [account].
- In the kit: group 3's table of independence, and the record's rule from K7 that the receiving side holds the stop
  on what lands. Which of the kit's gates is outermost.
- Law carried: in a chain an earlier gate can hide an action from every later one, and a later one can hide nothing
  from an earlier one. A gate carried by a project's settings hook stands inside every mod: any installed mod can
  keep it from running by answering first. A gate that is to see everything has to stand first, and on this
  platform that place belongs to managed settings and the organisation's tier [mine, from the order].
- Condition carried: whether managed settings or the built-in guard load on this machine was not looked at.
- Size carried: none.
- Group: new: enforcement by the platform.
- Competes with, depends on: S4a-23 (hooks on one event: no order) against this (a chain: strict order); S4a-28.
- Opened: `E\plugins_mods_events.md`:433-457.

### S4a-27. A self-report is not a fact: what the platform itself treats as unverified
- From: `ACC-P43`: P43-22 (`E\plugins_mods_events.md`:234-261), P43-6 (`E\plugins_mods_api.md`:378-414). `ACC-O7a`:
  O7a-38 (H:1882-1907), O7a-53 (H:2438-2467), O7a-39 (H:1909-1940). `ACC-P42`: P42-63
  (`E\plugins_manifest-reference.md`:124-160, 191-203).
- In the field: whether a call is read-only "is the tool's own report, so don't approve a call on this field alone.
  For example, WebFetch and Agent calls report as read-only, though WebFetch requests a URL and Agent starts a
  subagent that runs tools of its own" (P43-22). "The sender's name on a received message is whatever the sender
  wrote, so don't base a decision on it" (api:414) [opened]. For a tool from an outside server: "Base trust
  decisions on `source` rather than on `name`" (O7a-38). A hook's note to the classifier of auto mode is
  "unverified, application-provided context. The note never establishes user intent, and if it claims you approved
  or requested something, the classifier checks that claim against your own messages" (O7a-53). The list of files a
  command changed: "Use the list to find what to review, not to enforce a policy" (O7a-39). A manifest's `network`
  field "doesn't allow or block any host" (P42-63) [account].
- In the kit: group 3, point 3 (independence listed pair by pair) and group 8, point 6 (the record's facts come
  from programs).
- Law carried: a statement counts for a look by who could make it false. A field set by the party being judged adds
  nothing to the look's independence; the platform weighs such a claim against a source the claimant does not
  control (the user's own messages, the scope a server was configured in). In the kit's terms a worker's "done",
  "tests pass" and "read-only" enter the record as claims, and become facts when a program has checked them [mine].
- Condition carried: a program can check (S4a-16, S4a-30).
- Size carried: a note to the classifier: 2,000 characters a call, shared by all hooks.
- Group: 3.
- Competes with, depends on: S4a-29 (a look by a model that is given the writer's last message).
- Opened: `E\plugins_mods_api.md`:412-414.

### S4a-28. A tool call answered by a program in the tool's place
- From: `ACC-P43`: P43-19 (`E\plugins_mods_events.md`:110-155), P43-17 (:9-73). `ACC-P42`: P42-75
  (`E\plugins_mods_api.md`:49-78), P42-22 (`E\hooks-guide.md`:516-546, 963). `ACC-O7a`: O7a-44 (H:2085-2118), O7a-45
  (H:2120-2135).
- In the field: a `tool.call` hook can "Answer the call yourself: return an object with a `result` field, without
  calling `next` ... No permission prompt appears and the tool doesn't run, so the result you return is all Claude
  learns about what happened"; it can also change the arguments, run the tool a second time on an error, or
  withhold a result (events:148-153) [opened]. Answering "short-circuits the chain, so later mods and Claude Code's
  own behavior don't run" (P43-17). A mod can give the model a tool of its own, every call of which a hook answers
  (P42-75). By settings hooks a call's input can be rewritten whole (O7a-44); in auto mode a rewrite with no
  decision can be refused, because "The server reviewed the input Claude wrote, not the input your hook returned"
  (O7a-45) [account].
- In the kit: v2's rule that workers propose and never write, with the landing side holding the stop. The
  platform's form: the worker calls its ordinary write tool; a program takes the call's arguments as the proposal,
  files or lands it, and returns a result.
- Law carried: the proposal is exact: it is the tool's own arguments (the path, the old text and the new, or the
  whole content), and no model restates it. What the worker then believes is what the program returned. A result
  that says "written" for a change that was only filed leaves the worker's later steps on text that is not on disk
  (a later read of that file shows the old text) [mine]; a worker of one place and one write has no later step.
- Condition carried: mods only; the hook is skipped if it fails (S4a-25), and then the write happens; it covers the
  tools it matches and no shell write (S4a-24); the result has to have the tool's own shape.
- Size carried: none.
- Group: 10.
- Competes with, depends on: S4a-18 (a copy per worker) and a refusal before the write: list (d), 6; S4a-1 (a
  request with no tools proposes by its text alone).
- Opened: `E\plugins_mods_events.md`:108-155.

### S4a-29. A look by a model as a gate: the single call, and the subagent with tools
- From: `ACC-P42`: P42-28 (`E\hooks-guide.md`:842-874, 906, 957), P42-29 (:876-908, 958), P42-21 (:509-514). `ACC-O7a`:
  O7a-10 (H:601-608), O7a-5 (H:401-417), O7a-T10 (H:4121-4214), O7a-T11 (H:4216-4259). `ACC-P43`: P43-44
  (`E\plugins_mods_overview.md`:218-253).
- In the field: a prompt hook sends "the hook input and your prompt to a Claude model, by default the one Claude
  Code uses for background functionality"; the prompt is "a rule about what to block or allow ... or ... a
  condition that must hold, such as "All unit tests pass""; the answer is `ok`, a `reason`, and `impossible` when
  the model "judges the condition can never be satisfied" (H:4125-4178) [opened]. "Use prompt hooks when the hook
  input data alone is enough to make a decision" (P42-28). An agent hook "spawns a subagent that can read files,
  search code, and inspect the codebase"; "After up to 50 turns" it answers; it is "experimental ... For production
  workflows, prefer command hooks" (H:4218-4237) [opened]. At most twelve run at once on one event (H:411). What a
  refusal does differs by event (O7a-T10). Among the host's own features is "a side agent" that "shows a note above
  the prompt when it finds something you might have missed" (P43-44) [account].
- In the kit: row 10 of the record's section 5 ("a look by a model": "never a gate" against "a layer, if it is made
  independent and proof-tested") and group 3, point 3.
- Law carried: the single call sees what the event's input holds and what the prompt quotes, and nothing else.
  Before a tool call that is the product (the call's arguments) and not the writer's window: the record's condition
  that a look "sees the product and the request and not the writer's history" holds for the product by
  construction, and for the request only if the prompt carries it. At a worker's finish the input holds the
  worker's own last message (S4a-27: a self-report). The subagent form reads the files themselves. Neither page
  gives a miss share; the record's ceiling (a person acting on an alarm, 1 in 10) stands unmeasured for a model.
- Condition carried: on a timeout the look gives no decision and the action passes; blocking on failure is offered
  for the three program kinds of handler only (H:942). A look can run on another model than the writer's (`model`).
  On a permission request `ok: false` "doesn't deny the request".
- Size carried: 30 seconds for the single call; 60 seconds and up to 50 turns for the subagent; 12 at once. One look
  costs one request of the prompt plus the event's input, or a subagent's n requests [mine].
- Group: 3.
- Competes with, depends on: a check by a program alone: list (d), 3; group 3's proof test (S4a-37) is what would
  give either form its m.
- Opened: H:401-411, 4076-4259.

### S4a-30. Gates at a finish: a worker, a task, a teammate, a hand-back; and what bounds the loop
- From: `ACC-P42`: P42-33 (`E\hooks-guide.md`:1020-1035). `ACC-O7a`: O7a-62 (H:2931-3033), O7a-59 (H:2779-2816), O7a-61
  (H:2873-2929), O7a-60 (H:2818-2871), O7a-64 (H:3063-3110), O7a-46 (H:2137-2144). `ACC-P43`: P43-5
  (`E\plugins_mods_api.md`:364-376).
- In the field: a blocked finish sends the model back to work with the reason "as its next instruction" (H:4182)
  [opened]. "Claude Code applies an 8-consecutive-continuation cap: after stop hooks have continued the turn eight
  times in a row, Claude Code overrides the next block and ends the turn. The count of consecutive continuations
  resets each time Claude calls a tool" (O7a-62); the guide: "after it blocks eight times in a row with no tool
  call from Claude in between" (P42-33). The finish event fires "whenever Claude finishes responding, not only at
  task completion"; its input says what is still in flight (`background_tasks`, `session_crons`), to tell "session
  is done" from "session is paused waiting for background work" (O7a-62). For a subagent a block "keeps the
  subagent running and delivers `reason` to the subagent as its next instruction" (O7a-59). A task: "enforce
  completion criteria like passing tests or lint checks before a task can close"; on a refusal "the task is not
  marked as completed and the stderr message is fed back to the model" (O7a-61); a refused creation deletes the
  task (O7a-60); a teammate about to idle is sent back the same way (O7a-64) [account]. A hand-back: on a refusal
  "Claude Code then tells the subagent, up to three times, that its report wasn't delivered and to call the tool
  again. If your hook keeps denying, the subagent ends without delivering a report" (H:2144) [opened]. A model gate
  may answer `impossible`, and the finish is then let through (H:4178).
- In the kit: group 3, point 8 ("The gate is held at each place") and point 4 (few tries), and row 4 of the
  record's section 5 (back to its worker, or discard and make again).
- Law carried: the platform's loop is "back to the same worker with the reason", in the same window, each pass
  re-reading it (R1). Its one built-in bound counts refusals in a row with no tool call between them: a worker that
  calls a tool between two refusals is never stopped by it. So the platform does not bound the tries at a check;
  the record's "one or two tries, then discard" needs a count kept by a program of the kit, or the turn cap of
  S4a-6. The hand-back alone has a fixed bound, three.
- Condition carried: on these events a gate that fails cannot be made to block (S4a-25): they are open when broken.
  A self-prompting loop without a cap runs "until you stop it yourself" (P43-5).
- Size carried: 8 (raised by `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP`); 3.
- Group: 3.
- Competes with, depends on: list (d), 5; S4a-10 (ending a pass between two requests instead of at the finish).
- Opened: H:2137-2144, 4162-4190.

### S4a-31. The gate before every turn, including turns no person typed
- From: `ACC-O7a`: O7a-33 (H:1523-1607). `ACC-P43`: P43-23 (`E\plugins_mods_events.md`:263-309). `ACC-P42`: P42-81
  (`E\plugins_mods_api.md`:263-265).
- In the field: the event before a prompt also fires for "a session-scoped scheduled task firing, including a
  `/loop` iteration", "a background subagent reporting back to the session that started it" and "a message another
  session sends to your main conversation". "Because this hook runs before every prompt and blocks model processing
  until it completes, a stuck hook stalls the session"; its default timeout is 30 seconds, after which "The prompt
  still reaches Claude without that context". A block's reason is "shown to the user" and "Not added to context"
  (O7a-33). In a mod the same point can rewrite, add to or drop a prompt (P43-23), and a prompt a background job
  submits passes it too (P42-81) [account].
- In the kit: group 5, point 7 ("Under overload, stop starting first") and point 3 (starts pulled by the free
  capacity of the bottleneck): the place where a program can refuse to start a turn of a session-kind worker,
  whoever asked for it.
- Law carried: a turn that starts is at least one request that re-reads the window (R1); a turn refused here costs
  no tokens. The gate sees wake-ups as well as prompts: the returns of background workers, timers, messages.
- Condition carried: it opens on a timeout; a refused wake-up is not told to the model.
- Size carried: 30 seconds.
- Group: 5.
- Competes with, depends on: row 8 of the record's section 5 (the first move under overload); S4a-32, S4a-33.
- Opened: account only.

---

## Part 4. Work between events, interrupts, running unattended, proving a gate, packaging

### S4a-32. Work between events: timers, a prompt held until the session is idle, background commands that wake the model
- From: `ACC-P42`: P42-79 (`E\plugins_mods_api.md`:192-213, 267-269), P42-81 (:263-265), P42-43
  (`E\plugins_components.md`:110-120, 534-559), P42-67 (`E\plugins_manifest-reference.md`:360-390), P42-13
  (`E\hooks-guide.md`:84-207). `ACC-O7a`: O7a-7 (H:449-501), O7a-57 (H:2644-2735), O7a-T12 (H:4261-4369).
- In the field: "Work that outlives one event ... runs on a timer you start from `session.start`"; "The timer's
  callback runs outside any event, so it keeps running between turns and doesn't start one. If the callback throws,
  the error goes to the debug log and the timer runs again at the next interval"; "Timers stop after the module
  reloads" (P42-79). A submitted prompt "waits until the session is idle and then starts a new turn" (P42-81). "A
  monitor is a shell command that runs in the background for the whole session. What it prints reaches Claude as
  notifications, so Claude can react to a log or a status change without being asked to watch it"; it starts at
  session start or the first time a named skill runs, and not in a `-p` run (P42-43, P42-67) [account]. A
  background hook's result waits for the next turn; "an `asyncRewake` hook that exits with code 2 wakes Claude
  immediately even when the session is idle" (H:4367) [opened]. The platform's own idle marks: about 60 seconds
  after the model finished with nothing typed; about 6 seconds for an unanswered permission prompt (P42-13, O7a-57).
- In the kit: group 5 (the record's A9: "a parent waits by events, not polling"; the dispatcher is a program) and
  group 2, point 4 (a reserve that "fires by itself").
- Law carried: a watch kept by a program costs no tokens; a watch kept by a model costs a turn per look, each
  re-reading its window (R1) [mine]. With these forms a session is woken only when the watched thing has happened:
  a line printed, an exit code of 2, a timer's test turned true. The lap rule of group 2 (a second start when the
  first has not delivered within its lap) can be a timer's callback: no model decides it.
- Condition carried: a timer dies with a reload of its module and its errors go only to the debug log; a monitor
  does not run headless; after a person's stop all of these are held or dropped (S4a-33).
- Size carried: the page's interval of 60,000 ms; about 60 and about 6 seconds.
- Group: 5.
- Competes with, depends on: a session that looks again by itself at intervals: list (d), 9; S4a-31.
- Opened: H:4261-4369.

### S4a-33. After a person stops a turn: new work is refused until the next input, and nothing queues it
- From: `ACC-P42`: P42-82 (`E\plugins_mods_api.md`:271-282), P42-31 (`E\hooks-guide.md`:948-963). `ACC-P43`: P43-1
  (`E\plugins_mods_api.md`:271-322), P43-2 (:324-337), P43-3 (:339-351). `ACC-O7a`: O7a-51 (H:2350-2371).
- In the field: after a stop, "calls that start new work in the session are refused until the user's next input ...
  nothing queues or repeats them for you" (P43-1, P42-82). By kind: a submitted prompt is dropped; a subagent start
  "starts no subagent"; a message to a finished subagent is not delivered, while "A subagent that's still running
  receives the message"; a background command, a monitor, a schedule are not started (P43-2). Of what was already
  under way: a queued prompt is dropped; a one-time job due in the gap "runs after that input"; a recurring one
  "loses that run and keeps its schedule"; a monitor "keeps running, and Claude Code drops the events the monitor
  raises"; a resumed subagent's finish notice waits (P43-3). A refused call is made again by the mod itself, from
  the turn-complete hook, and only for the two named reasons; the pending value is emptied first "so that a second
  run of this hook doesn't submit the same text" (P43-1). The finish hooks "don't fire on user interrupts" (P42-31);
  hooks on a result that finished as the turn was ended "have 10 seconds to finish" (O7a-51) [all account].
- In the kit: group 5, point 7 (stop starting first) and group 2's "once and only once": the platform's own rule for
  a person's stop, applied to everything a program of the kit starts in that session.
- Law carried: after a stop a session accepts no start from a program until a person speaks; what runs goes on;
  signals raised in the gap are lost (a monitor's) or held (a finish notice); nothing is replayed. A program that
  keeps its own list of what was refused loses nothing; one that leans on the platform's queue loses the dropped
  prompts and one run of each recurring job [mine].
- Condition carried: v2.1.304 or later; stated for the session that was stopped.
- Size carried: 10 seconds.
- Group: 5.
- Competes with, depends on: row 3 of the record's section 5 (work found while working: added at once, or held);
  S4a-32.
- Opened: account only.

### S4a-34. Questions and permissions answered by a program in a person's place
- From: `ACC-P42`: P42-19 (`E\hooks-guide.md`:424-466). `ACC-O7a`: O7a-43 (H:2064-2083), O7a-47 (H:2146-2180), O7a-49
  (H:2238-2280), O7a-50 (H:2282-2348), O7a-56 (H:2588-2642), O7a-T7 (H:3802-3996), O7a-T8 (H:3998-4074). `ACC-P43`:
  P43-20 (`E\plugins_mods_events.md`:157-196).
- In the field: a permission hook that returns `allow` "answers the request on your behalf"; "Keep the matcher as
  narrow as possible. Matching on `.*` or leaving the matcher empty would auto-approve every tool permission
  prompt" (P42-19). It "can't approve what a deny rule refuses"; it can add rules or set a mode for the session
  (O7a-50). In a `-p` run with no permission host, "A call that would prompt you is denied there unless something
  approves it" (O7a-49) [account]. The two tools that need a person (a question of one to four choices; leaving
  plan mode) are satisfied by a pre-tool hook that returns leave together with the answer in the rewritten input:
  "Returning `"allow"` alone is not sufficient"; a tool an outside server marks as needing interaction cannot be
  passed this way, "because Claude Code can't confirm the hook collected the interaction" (H:2148-2180) [opened]. A
  server's request for input can be answered, declined or cancelled by a hook, and a hook on the person's own
  answer can replace it, a decline included (O7a-T7, O7a-T8) [opened]. In a mod a question to the user holds a tool
  call, refuses by default, and is rejected at once in a `-p` run (P43-20). After a denial by the classifier a
  retry can be suggested, not granted (O7a-56).
- In the kit: every stop of the platform that waits for a person is a stop of the pipeline when none is there (the
  record's K4: the first class of slack is "waits written into the control logic itself").
- Law carried: each stop shaped for a person has an answer a program can give, with a stated bound: a deny rule and
  a tool marked as needing interaction cannot be answered by a program; the rest can, and how much is answered is
  the matcher's width (an empty one answers everything).
- Condition carried: a question the model asks, answered by a program, is answered by a rule; what the rule is
  belongs to the kit.
- Size carried: one to four questions; about six seconds before the platform's own notice of a waiting prompt.
- Group: new: running unattended.
- Competes with, depends on: S4a-26 (the order in which these answers are asked for); S4a-35.
- Opened: H:2146-2180, 3802-4074.

### S4a-35. A run with no terminal: how it starts, what it trusts, how it is paused at a tool call and taken up again
- From: `ACC-O7a`: O7a-48 (H:2182-2236), O7a-29 (H:1350-1393), O7a-31 (H:1447-1484), O7a-28 (H:1287-1348), O7a-T13
  (H:4371-4396). `ACC-P43`: P43-43 (`E\plugins_mods_overview.md`:183-198). `ACC-P42`: P42-31 (`E\hooks-guide.md`:948-963).
- In the field: in a `-p` run and an Agent SDK session hooks run and nothing is drawn; in a Desktop session under
  WSL no plugin runs at all (P43-43) [account]. "`-p` or SDK session: Claude Code never shows the dialog and treats
  the folder as trusted, so hooks committed in a repository's `.claude/settings.json` run in a folder you've never
  trusted" (H:4384) [opened]. A session-start hook can give "the first user message of the session", which "becomes
  the first turn even if you pass no prompt" (O7a-29). A one-time preparation event fires only on explicit flags
  and cannot block, so "a plugin that needs a dependency installed can't rely on Setup alone" (O7a-31). At a
  session's start only command and MCP-tool hooks run; "keep these hooks fast"; "Claude's first response still
  waits for the hooks to finish" (H:1291-1303) [opened]. **The pause:** `defer` is honoured "only in non-interactive
  mode with the `-p` flag, and only when Claude makes a single tool call in the turn". "The tool doesn't execute.
  The turn ends with a result carrying `stop_reason: "tool_deferred"`, and the pending tool call stays in the
  transcript"; the caller resumes with `claude -p --resume <session-id>` and the same hook fires again. "There is
  no timeout or retry limit. The session stays on disk until the `cleanupPeriodDays` retention sweep deletes it,
  after 30 days by default." A resumed run does not get its stored permission mode back (H:2186-2223) [opened].
- In the kit: the session-kind worker that a program starts (a helper, a child session). Group 8 (a worker's state
  kept outside it, so that another process can take the work up) and group 2 (preparation done before the start).
- Law carried: a headless worker can be stopped at one tool call with its whole state on disk, for any time up to
  the retention period, and continued by any process that knows its id. This is the platform's own form of the
  record's "any worker may be lost at any time and the work goes on", for a pause that is planned. The price is at
  the resume: the conversation is sent again, and after T_L it is written again (S4a-3) [mine].
- Condition carried: a single tool call in the turn; headless only. A `-p` run inside a repository runs that
  repository's committed hooks with no question asked.
- Size carried: 30 days; no limit on the number of resumes.
- Group: new: running unattended.
- Competes with, depends on: S4a-1 (a request with nothing to pause); S4a-11 (what else outlasts the pause).
- Opened: H:2182-2236, 1287-1309, 4379-4386.

### S4a-36. A gate or a tool written by a model during a session and loaded at the end of the turn
- From: `ACC-P43`: P43-11 (`E\plugins_mods_create.md`:20-72, 252-262), P43-12 (:53-58), P43-10 (:34-51, 218-262), P43-14
  (:264-278).
- In the field: the model writes a mod into the session's own mods folder. In the `default` and `acceptEdits` modes
  each file needs approval, the folder being "a protected path"; in `auto` and `bypassPermissions` hot reloading is
  on "without asking" and the mod loads "when the turn ends"; it cannot load where "Nobody is there to approve"
  (`dontAsk`, or a `-p` run in the first two modes), in an untrusted folder, or where mods are switched off
  (P43-11). It "loads only in the session that made it" and is deleted with that session's folder (P43-12). It
  reloads "at the end of each turn that changes [its] code", and each reload starts its state again (P43-10). Type
  declarations for "the exact events, mods API methods, and elements in the Claude Code version you're running" are
  written beside it (P43-14) [all account].
- In the kit: group 3, point 7 ("A kind of fault seen once in a job is written into every later look of that job").
- Law carried: within one session a rule learned in one turn can be a running gate from the next turn on, at no
  token cost per action (a hook costs nothing unless it returns text: S4a-20), where the same rule added to the
  window is re-read at every request after it (R1) [mine].
- Condition carried: a gate written by the party it gates is not independent of it (S4a-27; group 3, point 3). Its
  life is the session's. It loads only in a mode that lets it.
- Size carried: none.
- Group: 3.
- Competes with, depends on: S4a-37 (the same rule added to a tested gate of the kit, between jobs).
- Opened: account only.

### S4a-37. Proving a gate: its listing without running it, events fired at it off line, runs with and without it
- From: `ACC-P43`: P43-13 (`E\plugins_mods_create.md`:280-314), P43-15 (:316-356), P43-41
  (`E\plugins_mods_overview.md`:64-91, 171-181), P43-53 (`E\plugins_mods_test.md`:9-199), P43-54 (:116-218), P43-55
  (:220-277), P43-57 (:370-429), P43-63 (`E\plugins_security.md`:81-105). `ACC-P42`: P42-50
  (`E\plugins_create.md`:101-109, 251-281), P42-51 (:283-285, 380), P42-61 (`E\plugins_manifest-reference.md`:28-34,
  92-116), P42-27 (`E\hooks-guide.md`:822-840, 985-1019). `ACC-O7a`: O7a-2 (H:238-267, 725-741), O7a-T15 (H:4437-4452).
- In the field: **The listing.** `claude plugin validate` "runs the same static analysis on the hooks module's
  source that Claude Code runs when it loads a mod", "without running your code": every hook with its filter, every
  API call, and for a hook that can refuse an action a line such as `gating hook without .catch: tool.call`. "If an
  event you meant to handle is missing from the `hooks:` lines, Claude Code won't call that hook either." The
  listing is complete because the source is held to rules (each call written in full, no other name for `$`, event
  names as literals, no dynamic import) (P43-13), and because "A hook has no other way to do those things" (P43-41).
  Its hole: `tol.call` "passes validation and the mod then doesn't load" (P43-13). For settings hooks: `/hooks`, "a
  read-only browser" that labels each hook with its source and shows what it runs (O7a-2, P42-27); before an
  install the summary "shows that a hook exists but not what it runs" (P43-63). **The off-line test.** `claude
  plugin test` "fires the events your hooks handle and checks what the hooks did", "with no session, sign-in, or
  network"; stubs answer in the host's place; each test starts from a freshly loaded module; a mock clock "moves
  only when your test moves it"; the command exits 1 on a failure, "so it works in CI". Its hole: "A passing test
  can hide a `no implementation for` error" (P43-15, P43-53, P43-54, P43-55); a gate that refuses other extensions
  at load is tested the same way (P43-57). **The run with and without.** "A plugin that loads without errors can
  still fail to steer Claude the way you intend. `claude plugin eval` ... runs your test cases with and without the
  plugin and scores the difference" (P42-51). Also: ordered checks of what was loaded (P42-50); validation's three
  results, with `--strict` for CI (P42-61) [all account]; and each real run's ending and time in the debug log
  (H:4448) [opened].
- In the kit: group 3, point 6 (every layer proof-tested with planted faults, at two to five times the rate of real
  ones) and its source's requirement that a layer's "effectiveness and independence ... must be auditable".
- Law carried: three proofs, each with what it cannot show. The listing shows what a gate can touch, not that it
  decides rightly. The off-line test shows its decision on the events the tester thought of, with stand-ins for the
  host. The run with and without shows its effect on the model's work as a difference of two scored runs (the
  paired form the record and `CARRY-S7.md` both carry). The record's law of testing (a layer's worth falls with the
  time since its last test) asks for a rate; on this platform the count of real demands on each gate is in the
  debug log's lines, so the rate can be set against it [mine].
- Condition carried: the listing and the test kit are for mods. For settings hooks the platform gives the browser
  and the log; their tests are the kit's own (this repository keeps such tests beside its hooks [record]).
- Size carried: 5 seconds a test unless set; the page's run of 22.87 ms.
- Group: 3.
- Competes with, depends on: S4a-25 (what the tests are to find); list (e), 6 and 7.
- Opened: H:4437-4450.

### S4a-38. The chain of handlers inside the host: observe, answer, rewrite; every call a program makes is an event
- From: `ACC-P42`: P42-73 (`E\plugins_mods_api.md`:9-35), P42-74 (:13-47). `ACC-P43`: P43-9
  (`E\plugins_mods_create.md`:9-12, 126-192, 232-246), P43-17 (`E\plugins_mods_events.md`:9-73), P43-18 (:75-104), P43-26
  (:414-431), P43-7 (`E\plugins_mods_api.md`:416-444), P43-48 (`E\plugins_mods_reference.md`:71-92).
- In the field: a mod is "a plugin with an entry file ... whose functions Claude Code calls when events happen";
  each handler gets the API, the event's data and `next`, and does one of three things: observe (pass the event
  on), answer (return its own result and never call `next`), rewrite (call `next` with a changed copy); it can act
  before or after the action (P43-9, P43-17). A filter limits a handler to matching events; each event is
  registered once per filter (P43-18). What is registered at session start is in place before the first prompt,
  since the host "waits for that hook"; "A hook that throws is skipped, so the rest of your `session.start` hook
  doesn't run either" (P42-74) [account]. The module "has no Node.js APIs, no timer globals such as `setTimeout`,
  and no network or file access of its own"; all of it goes through the API, and "Every one of these calls is
  itself an event ... A mod earlier in the chain can observe, rewrite, or refuse your call" (api:418-439) [opened].
  The host's own actions pass the same events, marked as the engine's (reference:73-79) [opened]. The older events
  are reachable under a prefix (P43-26).
- In the kit: the second carrier of the kit's programs beside the settings hook: functions in the host's own
  process. Group 5 (one dispatcher program) and the enforcement of S4a-20.
- Law carried: a handler in the host starts no process per event (the cost of S4a-22) and keeps its state in memory
  between events (S4a-11), and it can do what a settings hook cannot: answer a tool call (S4a-28), send model
  requests (S4a-1, S4a-2), send a request to another model (S4a-5), read each request's tokens (S4a-7), run timers
  (S4a-32). Its own time for an event is bounded, waits on the API not counted; past the bound it is skipped, which
  is the open direction (S4a-25).
- Condition carried: v2.1.287 or later; the hosts of S4a-35; the switches of S4a-40.
- Size carried: 10 seconds a hook; 1 second a catch handler; 30 seconds by default for a process it starts.
- Group: new: enforcement by the platform.
- Competes with, depends on: the settings hook as the carrier: list (d), 10.
- Opened: `E\plugins_mods_api.md`:416-444; `E\plugins_mods_reference.md`:71-79.

### S4a-39. What the kit's own programs can reach, and what the permission rules and the sandbox do not cover
- From: `ACC-P43`: P43-41 (`E\plugins_mods_overview.md`:64-91), P43-62 (`E\plugins_security.md`:25-42), P43-7
  (`E\plugins_mods_api.md`:416-444), P43-61 (`E\plugins_overview.md`:61-109). `ACC-P42`: P42-42
  (`E\plugins_components.md`:166-171, 461-474), P42-43 (:110-120, 534-559). `ACC-O7a`: O7a-13 (H:743-749, 773-777),
  O7a-T13 (H:4371-4396).
- In the field: "Claude Code's permission rules and sandbox cover the tool calls Claude makes, not the code a
  plugin runs by itself": hooks, monitors, servers and the processes a mod starts run outside the sandbox, while a
  call to a plugin's MCP tool and a shell command that runs one of its executables are tool calls, "so your
  permission rules apply to them" (P43-62). "Mods aren't sandboxed" (P43-41); a mod acts "with the same permissions
  as the user running Claude Code" (api:418) [opened]. "Command hooks execute shell commands with your full user
  permissions" (H:4377) [opened]. A monitor runs "with your full user permissions and outside the sandbox"
  (P42-43). A plugin's executables come after the user's own on the path, so "a plugin can't shadow `git`"
  (P42-42). A hook's process has no terminal and inherits the environment (O7a-13). "Whatever the tier, a plugin
  you install can run code with your user privileges" (P43-61) [account].
- In the kit: v2's rule that no worker writes the user's files, and the record's "programs" that cut, check and
  land.
- Law carried: the platform's guards stand between the model and the machine, not between the kit's programs and
  the machine. A fault in a program of the kit (a lander, a hook that clears a copy) is held by nothing on this
  platform; its guard is the kit's own tests (S4a-37). The other way round, something given to the model as a tool
  or a command stays under the permission rules.
- Condition carried: none to meet; it is a fact of the platform.
- Size carried: none.
- Group: new: enforcement by the platform.
- Competes with, depends on: S4a-24 (the model's own routes); S4a-40.
- Opened: `E\plugins_mods_api.md`:416-418; H:4371-4386.

### S4a-40. Where a gate is defined decides whom it binds, and who can switch it off
- From: `ACC-P42`: P42-27 (`E\hooks-guide.md`:822-840, 985-1019), P42-17 (:339-365), P42-7 (`E\features-overview.md`:51,
  193-200), P42-38 (`E\plugins_components.md`:90-108, 320-366). `ACC-P43`: P43-8 (`E\plugins_mods_api.md`:446-465), P43-25
  (`E\plugins_mods_events.md`:349-412), P43-42 (`E\plugins_mods_overview.md`:35-48, 93-118, 236), P43-61
  (`E\plugins_overview.md`:61-109), P43-66 (`E\plugins_security.md`:138-157). `ACC-O7a`: O7a-2 (H:238-267, 725-741),
  O7a-12 (H:681-723), O7a-65 (H:3112-3187).
- In the field: a hook can be defined in the user's, the project's (committed) or the local settings, in managed
  policy, in a plugin, in a skill's frontmatter and in a subagent's frontmatter ("While that subagent is running")
  (P42-27). "Hooks from settings files, managed policy settings, and plugins also run inside subagents", with the
  subagent's id and type in the input (O7a-2). Frontmatter hooks of a subagent run "only while that subagent is
  running", and a finish hook there becomes the subagent's finish; one source of skills can register at most 1,024
  hooks with 16,384 characters of matchers in a session, and a skill past that "runs without any of its frontmatter
  hooks" (O7a-12). **Switches:** `disableAllHooks` is read "after settings precedence applies, so a project's
  settings file can override yours"; "There is no way to disable an individual hook while keeping it in the
  configuration"; managed hooks stop only from the managed level (O7a-2, P42-27, P43-42); the organisation can limit
  hooks to its own (P43-66); the built-in mods are stopped by none of the flags (P43-42). A plugin's hooks register
  when a session loads it and "fire on their events from then on" (P42-38). Settings come from five sources merged
  by precedence (P43-8), and a mod can change or refuse what a settings read returns (P43-25). A hook can keep a
  changed settings or skill file from applying to the running session, except managed policy, and "A blocked
  change surfaces no message to you or to Claude" (O7a-65, P42-17). Instruction files are additive and their
  conflicts are settled by the model's judgment; skills and subagents override by name; "Hooks merge" (P42-7). A
  project-scope plugin is enabled for everyone through the committed settings, and "Each collaborator still
  installs it" (P43-61) [all account].
- In the kit: which gates bind every worker (those of settings and plugins: they also run inside subagents) and
  which bind one kind of worker (those in its own definition, only while it runs); and what a worker, or a
  repository's own settings, can do to them.
- Law carried: one definition at the project level binds the main session and each of its subagents and tells them
  apart by the type in the input; a gate in a worker's definition binds that worker alone. A gate is removed by any
  settings source that outranks the one where the switch is read, and in mid-session by a change to a settings
  file unless a gate on configuration changes refuses it. A worker that can write the project's settings file can
  therefore reach the gates [mine].
- Condition carried: subagents of the Agent tool inherit by the page; a child session is a session of its own and
  loads its own settings.
- Size carried: 1,024 hooks; 16,384 characters.
- Group: new: enforcement by the platform.
- Competes with, depends on: S4a-26; S4a-41 (a packaged kit's agents cannot carry their own hooks).
- Opened: account only.

### S4a-41. The kit as one installable unit: its components, its names, how each merges, where its files and data live
- From: `ACC-P42`: P42-35 (`E\plugins_components.md`:9-56), P42-36 (:58-76, 211-282), P42-38 (:90-108, 320-366), P42-39
  (:180-191, 368-426), P42-42 (:166-171, 461-474), P42-45 (:561-604), P42-46 (:606-639), P42-47
  (`E\plugins_create.md`:9-35, 55-77, 131-158), P42-48 (:160-221), P42-49 (:223-249), P42-52 (:287-375), P42-62
  (`E\plugins_manifest-reference.md`:118-128, 164-185), P42-65 (:217-317, 410-420), P42-68 (:392-408), P42-69 (:422-549),
  P42-70 (:551-608), P42-72 (:610-662). `ACC-P43`: P43-16 (`E\plugins_mods_create.md`:358-369), P43-45
  (`E\plugins_mods_reference.md`:11-37), P43-58 (`E\plugins_overview.md`:9-63), P43-60 (:77-85).
- In the field: "A plugin is a directory of skills, agents, hooks, and MCP servers, plus a `plugin.json` ... Claude
  Code loads the directory as one unit" (P42-47, P43-58). Each component has a default folder; the manifest is
  optional and needs only a name (P42-35, P42-72). Every skill and agent carries the plugin's name as a prefix, "so
  two plugins can each provide a `hello` skill without colliding" (P42-47, P42-62). "Claude Code doesn't load a
  `CLAUDE.md` at the plugin root ... To include instructions in a plugin, write them as a skill" (P42-36). A
  manifest key replaces its default folder (`commands`, `agents`), adds to it (`skills`) or merges with it (`hooks`,
  the servers; "A server name declared later replaces an earlier one") (P42-65). Paths are relative, inside the
  root and existing, or the component "doesn't load" (P42-68). The install folder "changes when the plugin
  updates"; a data folder "survives updates"; neither variable is "present in the environment of commands Claude
  runs through the Bash tool" (P42-46, P42-70). Values the unit needs from its user are declared; secret ones are
  kept out of the settings file; a field that a shell would parse again rejects them (P42-45, P42-69). It loads for
  one session by a flag, or in every session from the personal skills folder (P42-48, P42-49), and is usable only
  when present in settings, on disk and in the session (P43-60). While a `.claude/` set-up and its plugin copy both
  exist, a hook in both "runs twice each time its event fires" (P42-52). It can hold servers and executables
  (P42-39, P42-42) and a mod's module (P43-45); it reaches a few people as a folder or an archive and a team
  through a marketplace of its own (P43-16); its hooks register at load (P42-38) [all account].
- In the kit: the kit is to be general and to run for a second person on a second machine [record: CLAUDE.md,
  `harness-kit/README.md`]. This is the platform's unit of installation.
- Law carried: the unit can hold gates (hooks, a mod), definitions of workers (agents), text opened on demand
  (skills), scripts that decide (workflows) and tools (servers, executables). It cannot hold always-loaded text for
  the project (no instruction file), and its agents cannot hold hooks, a permission mode or servers of their own
  (S4a-8). Its place on disk is not fixed: two variables name it, and state goes to the data folder (S4a-11).
- Condition carried: the per-worker gates of a packaged kit sit in the unit's one hooks file and tell the workers
  apart by type (S4a-40).
- Size carried: none.
- Group: new: packaging the kit as one unit.
- Competes with, depends on: the set-up kept in the repository's own `.claude/` folder, the present form [record];
  S4a-42.
- Opened: account only.

### S4a-42. Versions and provenance of the unit: pins, ranges, digests, and what an update or a removal leaves
- From: `ACC-P42`: P42-53 (`E\plugins_dependencies.md`:9, 23-54), P42-55 (:85-115), P42-56 (:117-135), P42-57 (:137-167),
  P42-58 (:169-185), P42-59 (:187-222), P42-63 (`E\plugins_manifest-reference.md`:124-160, 191-203), P42-64 (:187-211).
  `ACC-P43`: P43-14 (`E\plugins_mods_create.md`:264-278), P43-64 (`E\plugins_security.md`:46-79, 115-136), P43-65
  (:107-113).
- In the field: a set `version` "pins the plugin to that version until you change it" (P42-64). "Without a version
  constraint, your plugin accepts any new release of a dependency. If that release renames an MCP tool your plugin
  calls, your plugin breaks for everyone who updates" (P42-53). A range resolves to "the highest tag that satisfies
  all of their ranges"; ranges that do not meet fail the install and leave what was there (P42-59). Releases are
  tags named for the plugin; the tagging command wants a clean tree and refuses an existing tag (P42-57). For
  sources that are not git the range is checked at load and the dependent is disabled when it is not met (P42-58);
  a local copy meets a dependency with no check of its version (P42-56); a dependency from another marketplace is
  refused unless listed (P42-55). `engines` gives the range of host versions the unit accepts, and several declared
  fields are acted on by nothing (P42-63). Where a catalog pins a plugin to a commit, "Claude Code refuses to
  install a different commit"; an archive pinned by a digest is refused when the digest differs (P43-64). After a
  removal, open sessions "still run the plugin" and cached files stay "for 14 days" (P43-65). Type declarations are
  written for the version that runs (P43-14) [all account].
- In the kit: group 6, point 6 (keys made from content), applied to the kit's own parts; and the condition that a
  result on one machine can be had again on another.
- Law carried: a unit is the same on two machines only when it is pinned by content (a commit, a digest). A name or
  a range is not such a pin: "the highest that satisfies" changes with time. The host moves too: many rules in this
  file hold from a version floor (list (b)); `engines` is where a unit states the host versions it was made for.
- Condition carried: which host version runs here was not looked at.
- Size carried: 14 days; a commit suffix of 12 characters on a resolved version.
- Group: new: packaging the kit as one unit.
- Competes with, depends on: S4a-41.
- Opened: account only.

### S4a-43. Telling the owner without spending the model's tokens
- From: `ACC-P42`: P42-80 (`E\plugins_mods_api.md`:215-261). `ACC-P43`: P43-31 (`E\plugins_mods_interface.md`:355-397),
  P43-36 (:1188-1247). `ACC-O7a`: O7a-24 (H:1088-1124).
- In the field: four calls of a mod, each to a different place: a status line "kept until changed"; a toast; a dim
  line in the transcript that "Claude doesn't read"; a notification, which answers whether it was sent and, if not,
  why (`no-surface`: no terminal, as in a `-p` run, the SDK, the desktop app, a cloud session). "`isSent: true`
  means it was sent, not that the user saw it" (P42-80). A placed row "stays at that spot as the conversation goes
  on, and Claude doesn't see it"; it is gone after a rewind, a resume, and outside full-screen rendering a
  compaction (P43-31). A drawing is a snapshot made again when asked; "Calls that come faster than the limit are
  coalesced into one redraw ... the latest value shows and the values in between don't" (P43-36) [account]. From a
  settings hook, `systemMessage` is a "Warning message shown to the user" (H:1115) [opened].
- In the kit: this repository's rules that a session never waits silently on a limit and that the owner is shown
  results [record: CLAUDE.md rules 5 and 6], and group 5, point 9 (use, queue and errors of every resource, on
  view).
- Law carried: text shown by these routes is in no window: it costs nothing at any later request, where a status
  written into the conversation is re-read at every request after it (R1) [mine].
- Condition carried: a headless worker has none of these places; its way to the owner is a file or its parent.
- Size carried: a toast 4 seconds; 500 placed rows a mod; redraws 10 a second, 30 in the terminal.
- Group: new: running unattended.
- Competes with, depends on: S4a-14 (the same words put before the model).
- Opened: H:1110-1116.

---

## Part 5. The five lists

## (a) Entries not carried

Fifteen entries, in five groups, each with its reason. Every other entry of the three accounts, and all fifteen
items O7a-T1 to O7a-T15, are in the "From" line of at least one mechanism above.

1. **Drawing in the application's interface** (8): P43-29, P43-30, P43-32, P43-33, P43-34, P43-35, P43-51, P43-56.
   How an extension draws panes, themes and trees of elements, takes keys, fits a drawing to its place, and how a
   drawing is tested. No quantity or part of the kit's side is touched. The two entries of those pages that bear on
   telling the owner (P43-31, P43-36) are carried in S4a-43.
2. **Display only** (2): O7a-25 (escape sequences the host writes for a hook: titles, bells, desktop notices),
   O7a-36 (text replaced on the screen as it streams; "Claude never sees the replacement"). Nothing a worker reads
   or does changes.
3. **Marketplaces and accounts** (3): P42-54 (a plugin that is only a list of dependencies), P42-60 (the
   dependencies of a plugin synced from an account), P42-71 (a marketplace's entry against a plugin's own
   manifest). How a catalog or an account delivers a unit; the rules of the unit itself are carried in S4a-41 and
   S4a-42.
4. **A detail inside the mods API** (1): P43-49 (a namespace one mod adds runs in its caller's context, with a
   10-second limit). Nothing in the kit's side as the record describes it calls another extension's namespace.
5. **An event the kit's work does not raise** (1): O7a-67 (a directory added to a session by command: a hook runs
   in the background after the fact and decides nothing).

**Not in this group's texts at all** (named by these pages, not opened by me; some belong to group S4b): the pages
on workflows, on subagents, on prompt caching (the minimum prefix length, the lifetimes), on headless runs and
permission hosts, on the precedence among rules, hooks and mods, on the built-in guard (the mods admin page), on
the Agent SDK's callback hooks, on the token and cost counters, on Code Mode, and the settings reference.

## (b) Plain facts and limits that are not mechanisms

All read, none exercised. H = `hooks.md`; the other files are in the folder E of the head.

| fact | value | place |
|---|---|---|
| hook events; of them stoppable by exit code 2 | 34; 17 | H:33-66, 1038-1071 (rows counted by program) |
| events by handler kinds | 12 take all five; 1 takes four; 19 take command, http, mcp_tool; Setup command only; SessionStart command and mcp_tool | H:4080-4119 |
| default timeout of a command, http or mcp_tool hook | 600 s; 30 s before a prompt and around a model switch; 10 s on MessageDisplay | H:427 |
| default timeout of a prompt hook; of an agent hook | 30 s; 60 s (the guide adds "or 30 on `UserPromptSubmit`"; the reference does not) | H:427, 4159, 4237; `hooks-guide.md`:957-958 |
| all SessionEnd hooks together | 1.5 s; raised to the longest per-hook timeout in settings, at most 60 s | H:3789-3791 |
| prompt or agent hooks running at once on one event | 12, the rest wait | H:411 |
| turns of an agent hook's subagent | up to 50 | H:4230 |
| refusals of a finish in a row before the host overrides | 8, counted anew after each tool call; `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP` raises it | H:2945; `hooks-guide.md`:1024 [account] |
| times a subagent is told its hand-back was refused | up to 3 | H:2144 |
| text a hook puts before the model | 10,000 characters a string; over it a file path and the first 2,000; no setting raises it | H:1098-1102 |
| a hook's note to the auto-mode classifier | 2,000 characters a tool call, shared by all hooks | H:2460 [account] |
| frontmatter hooks of one source of skills in a session | 1,024 hooks; 16,384 matcher characters | H:716 [account] |
| a non-async hook whose child keeps its output open | up to 10 s more | H:919 |
| hooks on a result after the turn was ended | 10 s | H:2365-2369 [account] |
| a late PostModelSwitch output | waits 5 s, then goes with the request after | H:3755 |
| files listed for a shell command | 200 paths; diffs of 5 files | H:1934-1935 [account] |
| entries of work in flight given to a finish hook | each text cut at 1,000 characters | H:2958-2972 [account] |
| questions in one AskUserQuestion call | 1 to 4 | H:2066 [account] |
| a deferred session kept on disk | `cleanupPeriodDays`, 30 days by default; no limit on resumes | H:2215 |
| a cache entry's life | 5 minutes after its last use; 1 hour with `subagentPromptCacheTtl` = `1h`; a main conversation reports `"5m"` or `"1h"` | `plugins_mods_api.md`:156; H:3645 |
| cache breakpoints in one request | 4 | `plugins_mods_api.md`:157 |
| the page's case of a resume or a model switch | 182,340 tokens sent again after 90 minutes (the page prices the write in dollars; this repository reports tokens) | H:1343-1346, 3661-3664 |
| `$.model.complete` output | 1,024 tokens by default; up to 64,000 or the model's limit | `plugins_mods_reference.md`:192 |
| a mod hook's own time for one event; a catch handler | 10 s (50 ms for `prompt.edit`); 1 s | :185-187 |
| a process a mod runs | 30 s by default, 10 minutes at most; 4 MiB each of stdout and stderr | :190-191 |
| a file read or written by a mod; an HTTP body; the store | 4 MiB; 4 MiB, 30 s, 5 redirects; 4 MiB of JSON in all | :193-197, 213 |
| transcript entries a mod can read | the newest 4,096 | :214 |
| a drop or deny reason | 4,096 characters | :198 |
| redraws; a toast; placed rows | 10 a second, 30 in the terminal; 4 s; 500 a mod | :216, 222, 224 |
| names of commands, tools, subagent types | letters, digits, `_`, `-`, up to 64 characters | :229 |
| one off-line test | 5 s unless set | :230 |
| the platform's notices to a waiting person | a permission prompt after about 6 s; idle after about 60 s; sleep over about 30 minutes; a reset more than 24 hours away | `hooks-guide.md`:184-196 [account] |
| the always-loaded instruction file | "under 200 lines" | `features-overview.md`:110 [account] |
| a language server's messages; an unanswered request | headers 64 KiB, bodies 32 MiB; fails after 60 s | `plugins_components.md`:457; `plugins_manifest-reference.md`:339 [account] |
| cached files of a removed plugin | kept 14 days | `plugins_security.md`:112 [account] |
| version floors the mechanisms above lean on | mods v2.1.287; blocks for cache breakpoints v2.1.292; `onFailure` v2.1.295 (v2.1.328 for mcp_tool); `Hooks:` duration lines v2.1.296; a mod's prompts refused at the turn cap v2.1.299, subagent turns counted v2.1.304; the model-switch events and the resume cost fields v2.1.251; `SubagentHandback` v2.1.271; `breakPromptCache` v2.1.321; `PreSkillShellCommand` v2.1.332 | at the entries named in the mechanisms |

## (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

Line numbers are those of `research-tree/build/units/kit-redo/TRANSFER.md`. Nothing here was exercised: a sharpening
is a statement of the documentation where the record had an assumption or a blank.

1. **Q4, line 206** ("lapses after 5 minutes without a hit for helpers, forks and workflow agents, after an hour for
   a main conversation"). Sharpened and in part contradicted: the page gives "five minutes after its last use", and
   one hour by the user's setting `subagentPromptCacheTtl`, which "comes from the user's Claude Code settings, not
   from the call"; a main conversation's lifetime is reported as "`"5m"` or `"1h"`", so it is not always an hour
   (S4a-3). Added: four breakpoints a request; a minimum length below which nothing is cached and no error
   returns; one cache per model.
2. **Q5, line 207** ("whether a request can read a cached prefix that another request wrote: assumed yes"). The
   page states it for a mod's own requests ("the first call writes tokens and later calls within the TTL read
   them") and for a fork, and gives the check (the two usage fields) and four ways it fails without an error
   (S4a-3, S4a-2). Still read and not exercised.
3. **Q14, line 216, and section 6, item 3, lines 1317 to 1319** ("whether work can be sent as single requests with
   no session around them ... not known here"). Sharpened: from inside a session a program can send single requests
   with a model of its choice, no tools and none of the session's text (S4a-1); "no session around them" and the
   rate stay open; a cheaper class of request is not mentioned in these pages.
4. **Section 6, item 6, line 1324** ("How late the meter's reading is and whether a program can read it"). The page
   lists a call that "returns context window use and plan limits" (S4a-7): by the documentation a program inside a
   session can read them. How late, and in what unit, is not in these pages.
5. **Q6 and Q7, lines 208 and 209** ("count per message id on coding workers"). The platform hands a program the
   four token counts and the model of every request, subagents' included (S4a-7). And a trap for Q7: the Agent
   tool's `totalTokens` "isn't a total across the whole run".
6. **R1, lines 220 to 223** ("A worker of one request spends its prefix, its place and its output, once"). Sharpened:
   for the request of S4a-1 the prefix holds nothing the kit did not put there (no instruction files, no tools, no
   names of skills); a session-kind worker carries all of those on "Every request" (S4a-4).
7. **Group 6, point 1a, lines 716 to 724** (the tree of prefixes; "the match must be exact ... and it lapses in five
   minutes"). Added: the system text comes before the prompt in the prefix; one request marks at most four cached
   levels; a changed system-prompt section, tool description or tool list in mid-conversation restarts the cache;
   a hook that changes the start of another's prompt removes its breakpoints (S4a-3).
8. **Group 6, point 1b, lines 725 to 729** (the cascade of model strength). Not contradicted, but set against point
   1a: the cache belongs to the model, so a place sent to a weaker model reads nothing of a prefix a stronger one
   wrote (S4a-5; list (d), 1). The platform's places to set the model are named there.
9. **Group 3, "What it would change in v2", lines 496 to 499, and section 5, row 10, line 1301** (a look by a model:
   "never a gate" against "a layer"). The platform has the gate form built in, in two kinds, with limits (30 and 60
   seconds, 50 turns, 12 at once) and with the direction of its failure (open) (S4a-29). No miss share is given.
10. **Group 3, point 4, lines 477 to 483, and section 5, row 4, line 1295** (few tries, then discard). The
    platform's one bound on its own loop counts refusals with no tool call between them and starts again at each
    tool call; it does not bound tries at a check (S4a-30).
11. **Group 3, point 6, lines 486 to 487** ("A layer that has not fired is taken as dead until tested"). Sharpened
    with the direction: by default a gate that fails to decide lets the action through, on several routes without
    any report; at the four finishing events that cannot be changed (S4a-25).
12. **Group 3, point 2, lines 466 to 471** ("its m is its cover of the kinds"). The documentation lists the routes
    round each kind of gate (S4a-24): a gate's cover on this platform can be written down before it is measured.
13. **Group 5, point 1, lines 645 to 649** (one dispatcher program holds at any width). Supported in the platform's
    terms: a script decides what runs next in a workflow, and a mod's timer runs between turns at no tokens
    (S4a-9, S4a-32). Added: after a person's stop such a program's starts are refused and not queued (S4a-33).
14. **Group 5, point 4, lines 655 to 656** (the back-off from the window as "a hard limit read with delay"). The
    platform's own caps for a run are in turns and in money, not in tokens or meter points; the plan's limit is
    signalled after it is crossed (S4a-6).
15. **Section 4.5, lines 1230 to 1233** (A9: "waiting is by event"). The platform's forms of it are named: a
    monitor's output, a background hook that wakes the model on exit code 2, a prompt submitted when the session is
    idle (S4a-32).
16. **Group 8, point 1, lines 853 to 859** (the record must be sufficient). Added: the platform's own compaction is
    a hand-over through a model-written summary that "can lose important details", that a program can steer
    beforehand and read afterwards (S4a-13); and each store of the platform has a stated end (S4a-11).
17. **Group 9 (a), lines 897 to 902, and group 1, lines 325 to 326** ("a registered read of something not given is a
    miss"; "a registered read across a border"). The platform registers reads made with its read and search tools;
    reads by `@` and by shell command are not seen, so a count of misses is a lower bound unless those routes are
    closed (S4a-16).
18. **Group 10, point 2, lines 994 to 995** ("Talk between running workers does not carry"). Supported from the
    platform's side: a message is "delivered" when queued, and the sender's name is not verified (S4a-19).
19. **Group 5, point 6, lines 661 to 663** (never given up: "the rule that no worker writes the user's files").
    Sharpened: a gate on the edit tools does not see shell writes; the permission rules and the sandbox do not
    cover the kit's own programs; a project-level gate stands inside every installed mod (S4a-24, S4a-39, S4a-26).
20. **Q1, line 203** (helpers and workflow agents at once). Nothing in these accounts gives or changes those
    numbers; the page on workflows is not among this group's texts (S4a-9).

## (d) New places where two mechanisms compete

Each: the place; the mechanisms, with where each holds; what would settle it. Nothing is settled here.

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | which model a place goes to under a shared prefix | every place of an area on the model that wrote the prefix (the tree of prefixes; the cache is per model: S4a-3) | each place on the weakest model that passes it (the cascade: S4a-5; group 6, point 1b) | r and w per model (Q3); the share of places each model passes (Q8); the places per prefix |
| 2 | the form of a worker for one place | one request with no tools on a prefix the kit wrote (S4a-1): pays once, cannot read what it lacks | a subagent (S4a-8): can read, pays the always-loaded set and its window at each of n requests | the share of places whose needed text a program can list beforehand (misses counted: S4a-16); Q6 and Q7 for both |
| 3 | a look that gates | a program only (a command hook) | a model: the single call or the subagent with tools (S4a-29) | its measured miss share on planted faults of a kind no program covers (the record's row 10), and the time each adds per gated action |
| 4 | a gate that cannot decide | lets the action through (the platform's default; the work goes on with a broken gate) | stops the action (`onFailure`, a catch handler); not available at the four finishing events | how often each gate fails to decide (the debug log's endings) times what a missed refusal costs, against what a stopped pipeline costs |
| 5 | a place that fails at its worker's finish | back to the same worker with the reason, in the same window (the platform's built-in loop: S4a-30) | discard and make again from the work (group 3, point 4) | the record's row 4; here added: the platform bounds only refusals with no tool call between |
| 6 | how "no worker writes the user's files" is held | the write call answered by a program, the arguments taken as the proposal (S4a-28) | a copy of the tree per worker, merged afterwards (S4a-18) | and a third: writes refused before they run (S4a-20). Settled by the cover of shell writes (the copy covers them; the other two cover only the tools they match), the cost of a copy per worker, and what a worker does after being told a write happened that did not |
| 7 | where text a worker needs is put | into the cached start (paid at r from then on; changing it restarts the cache) | injected by a program at an event (S4a-14: fresh once, then re-read; 10,000 characters at most; the start untouched) | r and w (Q3); how often the text changes; its length against the cap |
| 8 | what a worker learns of its neighbour | the neighbour's side as fixed text before the work (group 1; S4a-14) | a message while both run (S4a-19: delivered means queued) | the record's finding stands; the platform adds that a program can count messages sent, queued and consumed |
| 9 | how a session waits | it is woken when the thing has happened (a monitor, a waking hook, a timer and a submitted prompt: S4a-32) | it looks again by itself at intervals | turns per wait times the window re-read at each (R1), against the forms' conditions (no monitor in a headless run; timers end with a reload) |
| 10 | the carrier of the kit's programs | settings hooks: a process per event, in every host, with `onFailure` (S4a-22) | functions in the host: no process per event, state in memory, model requests and timers, but skipped past 10 s and outranked or switched off by settings (S4a-38, S4a-40) | time per gated action from the debug log; which hosts the kit's workers run in; which abilities (S4a-1, S4a-5, S4a-28) the design uses |
| 11 | a worker whose window fills | it is ended before its auto-compact window and a fresh one takes over from the record (group 7, point 3) | it runs on through compactions steered by a program (S4a-13) | faults per place before and after a compaction, against the cost of a fresh worker's start (the write of its prefix) |

## (e) What would have to be measured, cheapest first

None was tried. Each needs the owner's word.

1. **The running version** against the floors of list (b). One command, no tokens. Until it is known every
   mechanism with a floor is conditional.
2. **Whether a second single request reads what the first wrote** (Q5 for S4a-1): two `$.model.complete` calls with
   one static block marked for the cache, the usage fields read; again after more than five idle minutes (Q4);
   again with the model changed (the per-model cache of list (d), 1). A few tens of thousands of tokens.
3. **How each kind of token weighs on the meter** (Q3): the same calls in runs of one kind each, with the plan's
   limits read by `$.session.usage()` before and after; this also shows whether a program can read the meter and
   how late its reading is.
4. **How many single requests run at once and in a minute before one is refused** (Q14, Q1).
5. **Tokens by kind per request of one ordinary coding worker** (Q6, Q7): a `turn.step` handler that only logs. No
   tokens beyond the job. The first request's input is the always-loaded set of S4a-4.
6. **How this repository's own gates end and how long they take**: the `Hooks:` lines of a debug run: time per
   gated action, and the count of `failed to start`, `timed out`, `cancelled` (how often a gate here is open).
7. **Each gate's cover, by planted actions**: a shell write to a guarded file, a file named with `@`, a PowerShell
   command, a missing script, a hook made to time out; count what passes (Q10 by kind; S4a-24, S4a-25).
8. **A look by a model on planted faults**: the miss share and the time of the single-call form and of the form
   with tools (Q10; list (d), 3).
9. **Reads a worker made against the text it was given** (the record's measurement 14): from the tool events,
   with the shell and `@` routes counted or closed (S4a-16).
10. **Tokens saved and faults added by cutting tool results** before the model reads them (S4a-15).
11. **Single requests against a subagent on the same places**, tokens by kind and faults per place (the record's
    measurement 13, with list (d), 2).
12. **What a copy of the tree costs to make and remove here**, and how many pile up in a job (S4a-18).

## What this file rests on

- **Opened by me:** `hooks.md` lines 3417 to 4452 whole (no reader had read them), and lines 401 to 447, 904 to 999,
  1088 to 1206, 1287 to 1348, 2033 to 2062, 2137 to 2236, 2531 to 2586; `plugins_mods_api.md` 80 to 190 and 353 to
  444; `plugins_mods_reference.md` 45 to 100 and 179 to 230; `plugins_mods_events.md` 108 to 155, 311 to 347 and 433 to
  494; `hooks-guide.md` 948 to 963; `features-overview.md` 144 to 233; `plugins_components.md` 145 to 166;
  `plugins_mods_interface.md` 1249 to 1266 and 1372 to 1393; and the rows of three tables counted by program. Each
  "Opened" line says which of these a mechanism leans on.
- **On the accounts only:** everything marked [account], among it S4a-16, S4a-31, S4a-33, S4a-36, S4a-40, S4a-41 and
  S4a-42 whole. No entry of the three accounts marks a law or size as doubtful; the two places where the accounts
  or the pages disagree were opened and are in the head of this file.
- **Read, not exercised:** every statement about the platform. A page of documentation can be behind or ahead of
  the program that runs here.
- **One head**, of the same model as the readers of the accounts.
