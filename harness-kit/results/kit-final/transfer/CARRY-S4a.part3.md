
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
