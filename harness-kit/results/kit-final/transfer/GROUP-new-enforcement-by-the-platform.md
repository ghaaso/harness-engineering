# Group new: enforcement by the platform

9 blocks, from: S4a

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

