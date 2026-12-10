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
