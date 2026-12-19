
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
