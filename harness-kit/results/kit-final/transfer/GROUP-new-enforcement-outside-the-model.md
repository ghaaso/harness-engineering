# Group new: enforcement outside the model

7 blocks, from: S3b S4b S5a S6b

### S3b-30. A reply is checked by a program against a form and closed lists, a named error goes back, and each rejected reply takes a turn of a fixed budget
- From: `ACC-AR3` AR3-2 (X-100 `simple_implementation/tools.py` 1 to 55), AR3-4 and AR3-5 (the three recorded
  optimisation logs, columns `role` and `message`), AR3-25 (X-096 `biomni/agent/a1.py` 1444 to 1469), AR3-29
  (`biomni/tool/tool_registry.py` 1 to 89; `biomni/utils.py` 245 to 315); `ACC-AR5` AR5-3 (X-101
  `src/paperqa/agents/main.py` 263 to 327), AR5-10 (`src/paperqa/core.py` 19 to 124, 305 to 349), AR5-23 (X-102
  `src/aviary/tools/utils.py` 24 to 147).
- In the field: (a) A tool is a name, a usage text and a call from string to string; a tool's failure comes back as
  a string and not as an exception, and an added tool is wrapped to return a result or an error [account]. (b) In
  the recorded runs the reply is fixed to one object: a free-text field, and fields whose values have to come from
  closed lists given in the prompt. The harness checks every reply before acting on it: a reply not in the form gets
  the form back; a value outside its list gets "This <field> is not available. Please choose one of the following:
  <list>"; a combination that cannot be run gets a refusal. Every run has exactly 42 messages, 20 replies whatever
  they hold, so a rejected reply takes a turn of the budget; the order of the options in the prompt differs between
  runs (8, 12 and 14 different orders) [account]. (c) A reply without the required tags gets a fixed correcting
  message; the code means to end the run after two such corrections, but it counts model messages that contain
  "There are no tags", while the correction is added as a user message that reads "But there are no tags" [opened]:
  neither the kind nor the letter case matches, so that stop does not fire on the corrections and the graph's step
  limit is the stop that remains. (d) A malformed choice of tool is one named error: exactly one choice, an expected
  finish reason, a message that converts; the caller retries that error alone, up to five attempts [account]. (e)
  Before a reply is given up, a parser repairs common deviations: code fences, a score written as a fraction,
  missing or doubled commas, a key that only resembles the wanted one [account]. Sizes: the counts under "Size
  carried"; caps of 2, 5, 7 and 20 tries in four of these codes.
- In the kit: a worker's reply has a fixed form whose values come from lists the prompt gives (place ids, file
  names, symbol names), and a program checks it whole. A rule the kit could follow: repair by program first; then
  the named error with the valid list, and one more request; then a cap.
- Law carried: the order of remedies by cost: a program's repair (no tokens), a named error and another turn (one
  more request on the same window), a stop. With a share f of replies rejected and a budget fixed in turns, the
  accepted work per budget is (1 - f) and the requests per accepted reply are 1 / (1 - f): the record's law of a
  station to which work returns (group 7, point 4), at the level of single replies.
- Condition carried: met: the kit's values are closed lists a program holds. Where the platform enforces the form
  of a reply (S4a's and S4b's field, not read here) the form's share of f is zero by construction and the check of
  the lists remains. Not known: f for the kit's forms and models.
- Size carried: [mine, from the account's counts; each model's counts sum to 20 per run] accepted replies of the
  stronger model: 2,806 of 2,820, 3,289 of 3,300, 2,976 of 3,000, that is 99.5, 99.7 and 99.2 %. Of the weaker
  model: 702 of 860, 206 of 1,400, 428 of 1,560, that is 81.6, 14.7 and 27.4 %, or 1.2, 6.8 and 3.6 requests per
  accepted reply. These are models of 2023 on another task: they show that the share lost to form differs between
  two models by two orders and between two prompts for one model five-fold; they are not figures for the kit.
- Group: new: enforcement outside the model. Also 3 (a check by a program) and 7 (point 4).
- Competes with, depends on: S3b-34 (the valid part kept); S3b-42 (a failed member dropped); S2-13 (errors raised
  at the earliest stage a program can see them); S3a-40; the record's section 5, row 4.
- Opened: `biomni/agent/a1.py` 1444 to 1469; `simple_implementation/coscientist.py` 62 to 91.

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

### S5a-45. A worker whose whole action space is a few named commands; code run in isolation; one hard output rule checked by a program
- From: `ACC-P07`: P07-1, P07-3, P07-9, P07-11 (ai-coscientist-2023 lines 51 to 140, 283 to 360, 649 to 687).
- In the field: [account] the planning model acts only by "four commands that define the action space"; each
  command's output returns to it as a message; some commands are served by models, some by programs (P07-1). Code
  is run "using an isolated Docker container to protect the users' machine from any unexpected actions requested by
  the Planner", and the planner's model repairs its own code on an error (P07-3). A fifth command was added for one
  study, which was solved only with one guiding message from a person (P07-9). "The only hard rule was for the
  player to provide its actions written in ... JSON format. If the JSON file could not be parsed, the player is
  alerted of its failure to follow the specified data format"; a model that could not keep the form got few usable
  turns inside the fixed budget (P07-11).
- In the kit: workers propose and a program applies (the record's part 6); the closed list of returned actions
  (S5a-17); a form rule checked by a program, with the failure told to the worker.
- Law carried: inside a fixed budget of turns a turn that fails the form is a turn lost: the usable budget is the
  budget times the share of outputs that parse.
- Condition carried: met by choice. The share of outputs that fail the form, per model, is a number to be counted.
- Size carried: none in the account (the weaker model's count of usable turns is not given).
- Group: new: enforcement outside the model; also 3.
- Competes with, depends on: S5a-39; S5a-43.
- Opened: account only.

### S6b-34. Overrides and changes: every bypass authorised, recorded and returned; whatever is not like-for-like goes through a review before the next start
- From: FIELD-CHEMISTRY: A2-047 (K6 item 4; csb lines 62 to 71, 81 to 93, 144 to 148), A3-032 (K7 added, item 6;
  report lines 2665 to 2689), A3-083, A3-085 (K5 added, items 8 and 10; comah lines 686 to 740, 811 to 815).
- In the field: procedures cover "Override management (authorisation, security, recording, monitoring and
  review of overrides, reset requirements)" (comah 689 to 690). Change control covers "all changes in plant,
  processes and process variables, materials, equipment, procedures, software", "permanent, temporary and urgent
  operational changes, including control of overrides/inhibits"; each site needs guidance on "the difference
  between like-for-like replacement and a change" (report 2668 to 2678). A review is made for whatever is not a
  replacement in kind (csb 88 to 92); "Newly installed computer controls need to be calibrated and tested for
  functionality before being used in a unit startup"; "Critical safety devices must not be bypassed during
  troubleshooting" (144 to 148). In one case a control system was replaced and the review, the calibration and
  the training were left out; remote access can start "unexpected operations"; a learning system in direct
  control "should be considered novel" [account for these three].
- In the kit, as rules it could follow: a guard switched off is switched off by a named rule, shown as off
  while it is off, and put back; a change to the harness that is not like-for-like has its guards proved again
  (planted faults) before the next job starts; guards are not bypassed while a fault is being looked for.
- Law carried: none numeric.
- Condition carried: a line between like-for-like and a change that a program can draw: not given by the texts
  ("Each site needs guidance").
- Size carried: none.
- Group: new: enforcement outside the model (touches 3, point 6, and 8, point 4).
- Competes with, depends on: competes with a session that may switch a hook off to get on; S6b-37 (the review
  before a start) is where it is applied.
- Opened: comah 666 to 709; report 2665 to 2689; csb 76 to 123, 144 to 148.

