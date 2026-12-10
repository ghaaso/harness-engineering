
---

## The centre, the brief, enforcement, stops and meters

### S4b-26. A program inside the session that spends no tokens: timers, surfaces, a prompt when idle
- From: `ACC-O7d`: O7d-6 (`api.md` lines 188 to 209, 263 to 265), O7d-7 (lines 211 to 257), O7d-8 (lines 259 to
  261), O7d-13 (lines 412 to 433).
- In the field: "The timer's callback runs outside any event, so it keeps running between turns and doesn't start
  one" (O7d-6). Four surfaces show a result "without starting a turn", one of them a transcript line "that Claude
  doesn't read" (O7d-7). `$.prompt.submit` "waits until the session is idle and then starts a new turn" (O7d-8).
  All [account]. What such a program can reach: files; processes ("uses no shell"; a time-out "30 seconds by
  default"); HTTP; "A JSON key-value store of your plugin's own, kept between local sessions on the same machine";
  the transcript; and `usage()`, which "returns context window use and plan limits" (`api.md` lines 414 to 433)
  [opened]. It can send requests to a model (S4b-2).
- In the kit: group 5, point 1: "One dispatcher program holds at any width the meter allows." The mods interface
  is a place inside the platform where such a program can live: it has a clock, a store, the meter's reading, the
  model call, and a way to start a model's turn only when one is wanted.
- Law carried: what the program decides costs no tokens; only the completions it sends and the turns it starts
  do.
- Condition carried: the module has "no Node.js APIs, no timer globals such as `setTimeout`, and no network or
  file access of its own"; each of its calls "is itself an event" that an earlier mod "can observe, rewrite, or
  refuse" (lines 414, 435) [opened]; "Timers stop after the module reloads" (O7d-6). Cannot be known yet: the time
  limit of a hook and the limits of each call (a reference page not in these accounts); whether the built-in guard
  lets an own mod do all of this (S4a's pages).
- Size carried: 30 seconds for a process call. Nothing else.
- Group: 5.
- Competes with, depends on: S4b-27 and S4b-28 for the place of the centre: list (d), 9.
- Opened: `api.md` lines 412 to 440.

### S4b-27. A program outside: starting, reading and stopping whole sessions
- From: `ACC-O7b`: O7b-19 (`agent-view.md` lines 129 to 154), O7b-36 (lines 514 to 572), O7b-37 (lines 574 to
  586), O7b-47 (lines 784 to 805), O7b-48 (lines 807 to 837), O7b-50 (lines 873 to 892). `ACC-O7c`: O7c-26
  (`claude-projects.md` lines 203 to 223), O7c-51 (`sub-agents.md` lines 181 to 227).
- In the field: `claude --bg "<prompt>"` starts a background session and prints its id; with `--agent`, `--model`,
  `--name`; refused together with `-p` (O7b-36). By id: stop, restart, remove, read the log (O7b-47). "`claude
  agents --json` is the supported way to read session state from outside Claude Code, for example from a status
  bar, a scheduler, or another Claude session that supervises background work. Poll `claude agents --json
  --all`"; states `working`, `blocked`, `done`, `failed`, `stopped`; "`blocked` always means the session needs
  something from you before it can continue"; "The files under `~/.claude/jobs/<id>/` are not a stable
  interface"; a session that reports progress in its own words writes "a file of its own, for example under
  `$CLAUDE_JOB_DIR/tmp`" (`agent-view.md` lines 824 to 837) [opened]. Six states by colour and three facts of the
  process by shape for a person (O7b-19); the scratch directory is per session, so that commands write there
  "without colliding with parallel sessions" (O7b-50). A shell job runs "the command in place of Claude, so no
  model is invoked"; its output is kept in memory about five minutes after it exits (O7b-37). Kinds of worker can
  be passed as JSON for one run and "aren't saved to disk" (O7c-51). A project's own states: ready for review,
  waiting on you, working, landing, idle, resolved (by itself "after a week with no activity") (O7c-26).
  Unmarked statements [account].
- In the kit: v2's dispatcher (part 5) as a process outside the platform, and Q1's test ("start n one-request
  workers from an outside process and count refusals").
- Law carried: an outside program reads state by polling a command. No event reaches it except through hooks
  (S4b-25).
- Condition carried: what is started this way is a whole session (S4b-6), not a request. The states are five, and
  one of them (`blocked`) is the line's stop.
- Size carried: about five minutes of kept output for a shell job.
- Group: 5.
- Competes with, depends on: S4b-26: list (d), 9.
- Opened: `agent-view.md` lines 824 to 859.

### S4b-28. A centre made of model turns: what it sees, how it routes, what it cannot hold
- From: `ACC-O7c`: O7c-18 (`claude-projects.md` lines 57 to 74), O7c-19, O7c-24 (lines 179 to 191), O7c-28 (line
  241), O7c-29 (lines 243 to 256), O7c-70 (`sub-agents.md` lines 869 to 938), O7c-72 (lines 1086 to 1109).
- In the field: the project's conversation "takes what you send, decides what becomes a thread, and keeps track
  of every thread it started. It sees what threads report back, not every step they take" (O7c-18); it works "from
  recent messages, recent threads, and project memory rather than its full history" (O7c-28). Routing is its
  judgment: "New work goes to a new thread or to a thread already working in that area" (O7c-24). Its limits are
  instructions: "They're instructions Claude keeps to, not enforced settings, so a thread limit you give this way
  isn't a hard cap" (O7c-29). Delegation to a subagent is a match the model makes between a task and a
  `description`; naming a subagent in words leaves it to Claude "whether to delegate" (O7c-70). All [account]. Its
  own cost: "Claude uses tokens of its own reading what threads report and deciding what to do next"
  (`claude-projects.md` line 510) [opened]. A subagent that spawns others "waits for each nested subagent's
  report", and "only the top-level subagent's summary returns" (`sub-agents.md` lines 1090 to 1092) [opened].
- In the kit: group 5, point 2: "The centre that does bind is one made of model turns".
- Law carried: every decision of such a centre costs a turn over its window; every report it reads is added to
  that window (S4b-37); a rule given to it holds as far as the model keeps it.
- Condition carried: the record takes this centre off the default path; the platform's product keeps it on. Its
  share of a project's tokens is shown per project (S4b-38); no figure is in the pages.
- Size carried: none.
- Group: 5.
- Competes with, depends on: S4b-26, S4b-27: list (d), 9. S4b-32 (the strengths of a rule).
- Opened: `claude-projects.md` lines 503 to 513; `sub-agents.md` lines 1086 to 1109.

### S4b-29. One small real piece before the width; like failures point at the shared set-up
- From: `ACC-O7c`: O7c-23 (`claude-projects.md` lines 170 to 177), O7c-44 (lines 557 to 567).
- In the field: before a batch: write the brief; "Send one small piece of the real work ... to see how it reports
  back and what it did on its branch"; then "run a few at a time, and drop those limits once a few threads come
  back the way you want" (O7c-23). "When several threads come back having assumed something wrong, worked around
  missing access, or stopped with 'blocked', the cause is usually the same gap in the project's setup rather than
  a problem with each task"; "Fix the gap once, in project instructions or the environment, then send one thread
  before sending the rest" (O7c-44). [account]
- In the kit: K7's first check early in a transfer (the record: "an early look at a round's first results before
  the width is spent"), and Q9, how alike attempts fail.
- Law carried: workers that share a start share its gaps, so their failures depend on one another through the
  start. In group 3's terms M variants on one prefix are not M independent looks at what that prefix lacks; in
  group 4's, this is the ground for "other prefixes (islands)".
- Condition carried: what is lost when the first piece is skipped and the gap is in the shared part: (width) x
  (tokens of one worker).
- Size carried: one piece; "a few". No rate of common failure is given.
- Group: 3.
- Competes with, depends on: group 2 (every place started in a round that is closed): list (d), 16.
- Opened: account only.

### S4b-30. The brief: how a worker checks itself, what it does when something is missing, where it stops
- From: `ACC-O7c`: O7c-17 (`how-claude-code-works.md` lines 175 to 222), O7c-33 (`claude-projects.md` lines 316 to
  337), O7c-84 (`sub-agents.md` lines 1314 to 1502). `ACC-O7d`: O7d-36 (`costs.md` lines 365 to 376).
- In the field: a brief covers "How a thread checks its own work before calling it done", "What to do when
  something it needs is missing", "What needs your go-ahead first"; the page's example: "If you can't reach
  something you need ... say exactly what's missing in your first message and stop. Don't substitute, mock, or
  guess" (O7c-33). Against it, for a session with a person: "Give context and direction, then trust Claude to
  figure out the details" (O7c-17). "each subagent should excel at one specific task" (O7c-84; the page's words).
  All [account]. "Vague requests like 'improve this codebase' trigger broad scanning. Specific requests ... let
  Claude work efficiently with minimal file reads"; a plan first, "preventing expensive re-work when the initial
  direction is wrong"; "Give verification targets ... When Claude can verify its own work, it catches issues
  before you need to request fixes"; "Write one file, test it, then continue" (`costs.md` lines 367 to 376)
  [opened].
- In the kit: group 7, point 1 (a worker does "only what it does right" and hands "the rest back untouched and
  named") and group 3, point 5 (a writer does not build on its own output faster than the first look can reject
  it).
- Law carried: scanning grows with what the brief leaves open. No figure is given.
- Condition carried: a place prepared whole by a program is the limit of "specific": no reads at all.
- Size carried: none.
- Group: 7.
- Competes with, depends on: S4b-2.
- Opened: `costs.md` lines 365 to 376.

### S4b-31. A hook in front of every action: observe, rewrite or answer; the order in which hooks run
- From: `ACC-O7c`: O7c-67 (`sub-agents.md` lines 713 to 759), O7c-69 (lines 781 to 865). `ACC-O7d`: O7d-14
  (`api.md` lines 435 to 440), O7d-83 (`events.md` lines 13 to 73), O7d-85 (lines 110 to 155), O7d-87 (lines 198
  to 232), O7d-93 (lines 437 to 457).
- In the field: "Claude Code fires an event at each point where it's about to act ... Your hook runs before Claude
  Code acts, so it can observe the event, rewrite it, or answer it in Claude Code's place" (O7d-83). A hook on a
  tool call fires for "calls a subagent makes" too; when it denies without passing on, "the command doesn't run
  and no permission prompt appears ... Claude reads the deny text as the tool's result, so write it as an
  instruction Claude can act on" (O7d-85). The permission decision is itself an event, fired "after the PreToolUse
  hooks run, and before the permission prompt, auto mode's classifier, or a PermissionRequest hook" (O7d-87).
  Settings hooks "also fire inside subagents"; a script's exit code 2 blocks the call (O7c-67, O7c-69). All
  [account]. **Order:** "The first mod is outermost: it sees the event before the others and the result after
  them, and it decides whether the others run at all"; hooks from managed settings run before any mod, and "When a
  managed hook blocks the call, no mod's `tool.call` hook runs"; other settings hooks "run after the last mod
  calls `next`" (`events.md` lines 439 to 455) [opened]. A result withheld after the tool ran "undoes nothing the
  tool did" (O7d-85, O7d-14).
- In the kit: the place where a rule is held by a program in front of the model's action: v2's gates.
- Law carried: a rule placed here acts before the write (group 10, point 1: "Every remedy that was measured to
  work acts before the write"). A rule placed after can only withhold the result.
- Condition carried: a rule that matches text: "The hook matches the text of the command, so treat it as a
  reminder for Claude" (O7d-87).
- Size carried: four tiers of order. No other figure.
- Group: new: enforcement outside the model.
- Competes with, depends on: S4b-32. S4a's blocks on hooks hold the wider account.
- Opened: `events.md` lines 437 to 457.

### S4b-32. A guard that fails is skipped unless it answers for itself; a self-report is not a guard
- From: `ACC-O7c`: O7c-29, O7c-61 (`sub-agents.md` lines 475 to 526), O7c-62 (lines 528 to 554), O7c-67, O7c-84.
  `ACC-O7d`: O7d-86 (`events.md` lines 157 to 196), O7d-88 (lines 234 to 261), O7d-94 (lines 459 to 494).
- In the field: "When a hook with no `.catch` handler throws, times out, or returns a result of the wrong shape
  ...: Claude Code skips it, and the next handler runs in its place"; a handler makes it "fail closed"; but "The
  handler has a shorter time limit of its own. If the handler itself throws or times out, Claude Code skips the
  hook as if it had no handler" (`events.md` lines 461 to 485) [opened]. A hook script that is not executable
  "fails instead of blocking anything" (O7c-67). A held question in the page's example "starts from the safe
  answer", so that an unanswered one refuses (O7d-86). Of a tool's read-only flag: "The value is the tool's own
  report, so don't approve a call on this field alone" (O7d-88). A tool list without the edit tools "can still
  change files through Bash" (O7c-61); a list of child kinds inside a subagent's own tools "is ignored" (O7c-62);
  a limit given in words "isn't a hard cap" (O7c-29); "The system prompt tells the subagent to refuse write
  requests, so the hook is a backstop" (O7c-84). Unmarked statements [account].
- In the kit: group 3, point 6 ("A layer that has not fired is taken as dead until tested") and K13 (a layer's
  "effectiveness and independence ... must be auditable").
- Law carried: the platform's direction of failure for a guard is open. A guard counts as a layer only with a
  handler that denies on failure and a test that it fires. A rule has four strengths by who holds it: words to
  the model; a list of tools; a hook; a hook with a handler.
- Condition carried: the handler's time limit is shorter than the hook's: a slow guard is an absent guard. A
  report by the checked party (the read-only flag) is no layer: the record's point 3 on independence.
- Size carried: none; the limits are on a page not in these accounts.
- Group: new: enforcement outside the model. It touches group 3, point 6.
- Competes with, depends on: list (d), 10.
- Opened: `events.md` lines 459 to 494.

### S4b-33. Authority does not travel with text: reports, messages, modes
- From: `ACC-O7b`: O7b-43 (`agent-view.md` lines 715 to 729). `ACC-O7c`: O7c-15 (`how-claude-code-works.md` lines
  162 to 171), O7c-30 (`claude-projects.md` lines 258 to 262), O7c-64 (`sub-agents.md` lines 615 to 640), O7c-75
  (lines 1020 to 1031). `ACC-O7d`: O7d-73, O7d-77 (`cross-session-messaging.md` lines 161 to 193).
- In the field: a subagent's report arrives "under a header marking it as subagent output. The header states that
  instructions or approval claims inside the report are the subagent's words and carry no authority from you";
  the scan before it "never removes or rewords anything" and "doesn't judge whether content is malicious"
  (O7c-75). A message from another session "never counts as your consent"; it "can't change configuration"; a
  command in it "arrives as plain text" (O7d-77). Modes set what runs without asking (O7c-15); a subagent runs no
  more permissively than the conversation that started it, and under auto mode a classifier "reviews its work and
  its final report before the report is delivered" (O7c-64); a checked-in setting cannot lift a dispatched
  session above the session it came from (O7b-43). Approval "is inside that thread ... If you tell Claude in the
  project conversation to proceed, the thread keeps waiting" (O7c-30). All [account]. Claude "is instructed never
  to ask another session for an action that was denied or blocked in its own session" (`cross-session-messaging.md`
  line 78) [opened].
- In the kit: group 8, point 6 ("The record's facts come from programs") and this round's own rule that text
  inside a record is data.
- Law carried: what a worker returns is data to its reader; permission passes downward only and never widens on
  the way.
- Condition carried: the marking is a header and a scan, not a filter: "It isn't a substitute for restricting
  what a subagent can reach" (O7c-75).
- Size carried: none.
- Group: new: enforcement outside the model.
- Competes with, depends on: S4b-37.
- Opened: `cross-session-messaging.md` lines 57 to 78.

### S4b-34. Nobody to ask: an unattended worker's prompts become denials
- From: `ACC-O7c`: O7c-60, O7c-71. `ACC-O7d`: O7d-52 (`headless.md` lines 315 to 338, 364 to 373), O7d-53 (lines
  340 to 362).
- In the field: in an unattended run a call that needs approval "is denied unless something approves it"; with
  the flag for runs where nobody can answer, "Anything that would prompt is denied unless a `PermissionRequest`
  hook allows it, Claude is told that nobody can approve the request and not to retry it, and the run continues";
  tools that need a person are removed; denials are listed in the result (O7d-52, O7d-53). Without the flag, a
  run with a permission host "waits for that host to answer each permission request" (O7d-53). A subagent has no
  tool for asking the user (O7c-60); a background subagent's prompt surfaces in the main session (O7c-71).
  [account]
- In the kit: group 8, point 4: "A program checks every precondition before a start ...; the worker does not find
  them out." The platform's other way: the worker finds out, is denied, and goes on without.
- Law carried: a worker that meets a missing permission either waits (a stop of unknown length) or goes on without
  the denied action (a result made by another path). Which happened is in the result's list of denials.
- Condition carried: a worker of one request with no tools asks for nothing.
- Size carried: none.
- Group: new: enforcement outside the model. It touches group 8, point 4.
- Competes with, depends on: list (d), 14.
- Opened: account only.

### S4b-35. Hard stops: turns, spend, waiting time, a life for every loop
- From: `ACC-O7b`: O7b-11 (`scheduled-tasks.md` lines 211 to 215). `ACC-O7c`: O7c-39 (`claude-projects.md` lines
  417 to 425), O7c-45 (lines 569 to 612), O7c-54. `ACC-O7d`: O7d-9 (`api.md` lines 267 to 347), O7d-10 (lines 349
  to 358), O7d-11 (lines 360 to 372), O7d-40, O7d-43 (`headless.md` lines 107 to 116).
- In the field: of a subagent's cap on turns: "When the subagent reaches the limit, Claude Code returns its output
  marked as partial, and Claude can resume it to continue" (`sub-agents.md` line 304) [opened]. In a headless run
  the turn cap counts a mod's prompts and its subagents' turns and resets when a new prompt comes; the spend cap
  "applies to the run's total cost so far ... so a retry returns the same reason" (O7d-10); without either, a run
  that prompts itself "goes on until you stop it yourself" (O7d-11). A thread at its turn cap says so and goes on
  when sent a message (O7c-45). "Recurring tasks automatically expire 30 days after creation ... This bounds how
  long a forgotten loop can run" (`scheduled-tasks.md` line 213) [opened]. After a person's interrupt, "calls that
  start new work in the session are refused until the user's next input", and "nothing queues or repeats them"
  (O7d-9). A terminate signal leaves the turn unfinished with no result; an interrupt ends it (O7d-43). A pause
  "interrupts the project conversation and every running cloud thread, and blocks new threads, scheduled task
  runs, and messages" (O7c-39). At the spend cap background work is stopped, not waited for (`headless.md` line
  90) [opened]. Unmarked statements [account].
- In the kit: group 3, point 4 (few tries, then discard); group 5, point 6 (what is given up, in order) and point
  7 (under overload, stop starting first).
- Law carried: a cap on turns turns "finish" into "hand back what is done, marked partial": group 7, point 1, by
  enforcement. A cap that resets (turns) bounds one pass; a cap that adds up (spend) bounds the job.
- Condition carried: the spend cap is in money at list price (S4b-38), not in the plan's meter. No default cap on
  turns is stated.
- Size carried: 30 days; ten minutes of idle waiting (S4b-25).
- Group: 5. It is also group 3, point 4, and group 7, point 1.
- Competes with, depends on: section 5, row 4 (a place that fails its check); list (d), 13.
- Opened: `sub-agents.md` line 304; `scheduled-tasks.md` lines 211 to 215; `headless.md` lines 75 to 92.

### S4b-36. What fails without a sign
- From: `ACC-O7c`: O7c-54, O7c-55 (`sub-agents.md` lines 329 to 345), O7c-60. `ACC-O7d`: O7d-1 (`api.md` line
  39), O7d-4, O7d-41 (`headless.md` lines 94 to 98), O7d-42 (lines 100 to 105), O7d-44 (lines 118 to 120), O7d-50
  (lines 268 to 275), O7d-51 (lines 277 to 299).
- In the field: places where the platform goes on and the outcome reads as success. A field it does not know in a
  worker's definition is ignored "without reporting an error" (O7c-54); a definition file without a name is taken
  for documentation and skipped (O7c-55); tools removed from a background subagent: "The removal reports no error
  unless it leaves the `tools` list resolving to nothing" (O7c-60); a hook at session start that throws: the rest
  of it does not run (O7d-1); a backgrounded MCP call's "result is lost" (O7d-42); a server entry that fails
  validation is skipped and "The run continues and exits cleanly, so check these fields" (O7d-51); with the working
  directory deleted "the session keeps running" (O7d-44). All [account]. A start too short for the cache is not
  cached "and it returns no error"; a gateway can remove the cache field "and still return success" (`api.md`
  lines 173 to 175) [opened]. "a `claude -p` run can exit with code 0 before the command finishes" (`headless.md`
  line 96) [opened]. The remedy each page gives is a field to read: the first event's lists of load errors and of
  capabilities (O7d-50, O7d-51), the cache counters (O7d-4), the debug log.
- In the kit: group 8, point 4 (every precondition checked by a program before a start: "What many small workers
  multiply is the incident share per start") and K6.
- Law carried: for each precondition of a worker a named field says whether it held; the exit status and "it
  answered" do not.
- Condition carried: the fields exist for the cases listed. For a bare completion the only ones are `isAnswered`,
  `reason` and the usage counters (S4b-2).
- Size carried: ten cases; no rates.
- Group: 8.
- Competes with, depends on: S4b-32 (a guard skipped on failure is one more of these).
- Opened: `api.md` lines 165 to 176; `headless.md` lines 94 to 98.

### S4b-37. What a worker gives back: a summary, a schema, a stream
- From: `ACC-O7b`: O7b-39. `ACC-O7c`: O7c-13, O7c-76 (`sub-agents.md` lines 1033 to 1065). `ACC-O7d`: O7d-35,
  O7d-46 (`headless.md` lines 160 to 201), O7d-47 (lines 203 to 222), O7d-48 (lines 224 to 249).
- In the field: a subagent's "tool calls stay out of your context, and Claude gets back a summary" (O7c-13);
  "Running many subagents that each return detailed results can consume significant context" (O7c-76); a session
  ends "with a report saying what it did and where the work is" (O7b-39). A headless run can return output against
  a JSON Schema; "If a run ends without valid structured output ... the response has no `structured_output`
  field" (O7d-46). In a stream "a message such as a task notification can follow a result and start another turn"
  (O7d-47); each subagent message carries the id of the call that started it, "so you can rebuild the full nesting
  tree by following those IDs" (O7d-48). [account]
- In the kit: what crosses from a worker to the record (group 8) and what the centre's window pays for it.
- Law carried: a return of size s to a parent that makes n more requests costs s x (1 + r x n); N workers
  returning s each add N x s to that window [mine]. A schema makes the return checkable by a program; a summary
  does not.
- Condition carried: the summary is written by the worker about its own work: a self-report (S4b-32).
- Size carried: none in the pages.
- Group: 8.
- Competes with, depends on: list (d), 15. S4b-28.
- Opened: account only.

### S4b-38. The platform's meters: what each counts and what it leaves out
- From: `ACC-O7d`: O7d-13 (`api.md` line 424), O7d-17 (`costs.md` lines 15 to 38), O7d-18 (lines 40 to 56), O7d-19
  (lines 58 to 72), O7d-21 (lines 93 to 106), O7d-22 (lines 108 to 117), O7d-24 (line 157), O7d-45 (`headless.md`
  line 136), O7d-48, O7d-49 (lines 251 to 266), O7d-90 (`events.md` lines 311 to 347).
- In the field: **Per request:** `result.usage` "holds the token counts the Claude API reports for a request,
  plus the `model` that answered: `input_tokens`, `output_tokens`, `cache_read_input_tokens`, and
  `cache_creation_input_tokens`. The hook runs for subagents' requests too" (`events.md` line 339) [opened].
  **Per session:** the four kinds per model, and a dollar figure computed "locally from token counts at list
  price", which for subscribers "isn't relevant for billing purposes" (`costs.md` lines 21 to 25); a cache line
  with requests, share from cache, misses and their likely cause, covering "the main conversation only, not
  subagents" (line 54) [opened]. **Per plan:** bars; shares by skill, subagent, plugin and server that "can add up
  to more than 100%"; "approximate and computed from local session history on this machine" (lines 62 to 70)
  [opened]; from a program, `usage()` "returns context window use and plan limits" (`api.md` line 424) [opened].
  When the limits request fails, "most often because the usage endpoint is rate limited", the last reading
  "within the past 60 minutes" is shown (O7d-21). The count beside the spinner is "the output the current turn
  has produced so far" and nothing sent to the model (O7d-22). A headless result carries a total and a breakdown
  by model, "client-side estimates" (O7d-45); one-hour and five-minute cache writes are reported apart
  (`prompt-caching.md` line 305) [opened]. A retry is an event with its cause, `rate_limit` and `overloaded`
  among them (O7d-49). An export "streams per-user token and cost metrics into your own observability stack in
  near real time" (O7d-24). The tree of workers can be rebuilt from ids in the stream (O7d-48). Unmarked
  statements [account].
- In the kit: the instruments for Q2, Q3, Q6 and Q7, and for group 5, point 4 (the set point is "the limit less
  the reading error and less the largest rise between two readings").
- Law carried: tokens by kind are exact per request and can be had for every worker through one hook; the plan's
  meter is a reading that may be up to 60 minutes old, from an endpoint that refuses frequent reads. Q3 is (the
  rise of the plan's reading) over (the tokens of one kind spent between two readings); both sides now have a
  named source.
- Condition carried: the per-request hook runs only where mods run (not in bare mode, S4b-5). Shares in the plan's
  breakdown are of local history only.
- Size carried: a reading 60 minutes old at R3's 1.1 M tokens a minute for one reader is 66 M tokens behind, more
  than the record's lower bound of 50 M for the whole window [mine]: at that rate a stale reading is no reading.
- Group: new: measuring the result.
- Competes with, depends on: S4b-7; list (e), 1, 4, 7 and 11.
- Opened: `costs.md` lines 15 to 72; `events.md` lines 311 to 347; `api.md` lines 412 to 440; `prompt-caching.md`
  lines 305, 324 to 339.
