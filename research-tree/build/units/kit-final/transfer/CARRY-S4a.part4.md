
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
