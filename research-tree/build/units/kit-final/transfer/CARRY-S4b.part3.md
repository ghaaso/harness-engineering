
### S4b-17. Effort and thinking: output that is not the answer
- From: `ACC-O7c`: O7c-59 (`sub-agents.md` lines 421 to 439). `ACC-O7d`: O7d-34 (`costs.md` lines 347 to 353).
- In the field: "Thinking tokens are billed as output tokens, and the default budget can be tens of thousands of
  tokens per request depending on the model"; it is lowered by the effort level; "You can't turn off thinking on
  Opus 5.5, Sonnet 5.5, Haiku 5.5, or the Fable models, which always use extended thinking"; "Adaptive-reasoning
  models ignore nonzero budgets, so use effort levels there instead" (`costs.md` lines 349 to 353) [opened]. A
  subagent has an `effort` field and a parameter on the call, both under one environment variable; "There is no
  per-subagent thinking setting" (O7c-59) [account]. Five levels: "`low`, `medium`, `high`, `xhigh`, `max`;
  available levels depend on the model" (`sub-agents.md` line 312) [opened]. A bare completion takes `effort`
  (`api.md` line 121) [opened]. Changing effort inside a conversation breaks the cache on most models and keeps it
  on the newest ones with a subscription or an API key (`prompt-caching.md` lines 97 to 99) [opened].
- In the kit: the o in every cost above. R3's illustration of a small worker ("writing 2 K in half a minute")
  names the answer only.
- Law carried: o = thinking + answer; thinking is up to "tens of thousands" a request by default and is set by
  effort, in five steps, per worker or per bare request.
- Condition carried: met: effort is settable where the kit would set it. Cannot be known yet: the thinking tokens
  of a place-sized request at each level on each model, and the time they add (Q13): list (e), 8.
- Size carried: for illustration, thinking of 10 K on an answer of 2 K makes o six times the record's figure
  [mine].
- Group: 6. Effort is a second scale of strength beside the model (1 (b)).
- Competes with, depends on: S4b-16.
- Opened: `costs.md` lines 347 to 353; `sub-agents.md` line 312; `api.md` line 121; `prompt-caching.md` lines 95
  to 101.

---

## State, loss, copies, messages and waiting

### S4b-18. The record on disk: transcripts, the same id on resuming, a copy, a memory per kind of worker
- From: `ACC-O7c`: O7c-6 (`how-claude-code-works.md` lines 93 to 97), O7c-8 (lines 107 to 113), O7c-66
  (`sub-agents.md` lines 668 to 711), O7c-80 (lines 1151 to 1187), O7c-81 (lines 1189 to 1205). `ACC-O7d`: O7d-56
  (`headless.md` lines 400 to 422).
- In the field: "Each message, tool use, and result is written to a plaintext JSONL file"; "Sessions are
  independent. Each new session starts with a fresh context window, without the conversation history from previous
  sessions" (O7c-6). Resuming "reopens it under the same session ID and appends new messages"; a fork "copies the
  history into a new session ID, leaving the original unchanged" (O7c-8). Subagents' transcripts are separate
  files, "unaffected" when the main conversation compacts, kept "30 days by default" (O7c-81). A session is found
  "by its ID in any project on this machine" (O7d-56). A subagent's `memory` directory "survives across
  conversations"; the first 200 lines or 25 KB of its index load at its start "with instructions to curate
  `MEMORY.md` if it exceeds that limit" (O7c-66). All [account]. "Each subagent invocation creates a new instance
  rather than continuing an earlier one"; "Resumed subagents retain their full conversation history, including all
  previous tool calls, results, and reasoning"; "Resuming starts a new run of the agent under the same ID"
  (`sub-agents.md` lines 1153 to 1181) [opened].
- In the kit: group 8, state outside the worker. The platform keeps two records: the whole transcript (complete,
  large, readable by a program) and a curated memory (small, written by the model).
- Law carried: a worker revived from its transcript pays its whole history again (S4b-19); a worker started from a
  record pays the record. The transcript holds everything that happened and is a history, not a state.
- Condition carried: group 8's requirement (what a successor does depends on the recorded state only, not on how
  it was reached) is met by neither record as the platform gives them: the transcript is the path, and the memory
  is what a model chose to keep.
- Size carried: 30 days; 200 lines or 25 KB.
- Group: 8.
- Competes with, depends on: group 4, point 9 (what is remembered grows less the more of its kind is held): the
  platform's rule is a cut at a fixed size with "curate".
- Opened: `sub-agents.md` lines 1151 to 1187.

### S4b-19. A worker's process may stop at any time: what returns by itself, and what is done again
- From: `ACC-O7b`: O7b-15 (`scheduled-tasks.md` lines 18, 245 to 246), O7b-21 (`agent-view.md` lines 158 to 162),
  O7b-45 (lines 749 to 757), O7b-49 (lines 839 to 871), O7b-52 (lines 926 to 937), O7b-54 (lines 948 to 973).
  `ACC-O7c`: O7c-43 (`claude-projects.md` lines 544 to 551), O7c-74 (`sub-agents.md` lines 1003 to 1018).
- In the field: "Each session is its own Claude Code process under the supervisor"; a session finished or waiting
  and "unattached for about an hour: the supervisor stops the process to free resources ... The conversation stays
  on disk, and the next time you attach or reply, the session resumes where it left off"; after an unexpected exit
  "the supervisor can restart the process"; "When a session's process stops or restarts, the background shell
  commands and background subagents Claude started in it carry over to its next process ... Running monitors and
  shell commands a subagent started stop with the process" (`agent-view.md` lines 849 to 857) [opened]. Through
  sleep, processes "resume on wake and the supervisor reconnects to them"; a shutdown stops them (O7b-21). After a
  shutdown a session whose last progress was within 48 hours shows as failed and restarts from its saved
  conversation on a reply; an older one shows as stopped and asks first (O7b-52). Model, effort, mode and name
  persist across a restart; pasted content in a stash does not (O7b-45). "Claude Code never restarts a row running
  a shell command ... because that would run the command again" (O7b-54). Under low memory the supervisor "stops
  idle sessions to free resources on its own, and stops idle pinned sessions too if stopping the others freed
  nothing"; its low-memory note "is a hypothesis, not a confirmed cause" (O7b-54). Scheduled tasks come back on a
  resume unless expired, and do not fire for what they missed (O7b-15). In the cloud: "If the sandbox can't be
  resumed, the thread continues from a fresh clone, so uncommitted changes can be lost. On long tasks, ask Claude
  to commit and push work in progress" (O7c-43). On an API error a foreground subagent that had produced text
  returns "that partial output with a note"; with a fallback chain it "keeps working" on "the first model in the
  chain that accepts the request" (O7c-74). All [account] but the first. **The price of coming back:** "The idle
  thread re-reads its whole conversation when a follow-up reaches it, so a fresh thread can use less"
  (`claude-projects.md` line 519) [opened].
- In the kit: group 8, point 5 ("any worker may be lost at any time and the work goes on": C5, C6) and group 2's
  worker that stays (A1).
- Law carried: what a loss costs, by where the state was. A conversation: nothing of the record, and one full
  window W on revival, written again if idle past T_L. A command with no record of having started: it runs twice
  or not at all (the platform's rule is never to run it again). Uncommitted files in a sandbox: lost. A workflow's
  running agents: started over (S4b-20). A kept worker against a fresh one: reviving costs the old W, starting
  costs S; "a fresh thread can use less" wherever the old W is more than S [mine].
- Condition carried: C6's checkpoint inside the unit is, here, a commit and a push. For a worker of one request
  the unit is the request: a lost request is made again at the cost of one request.
- Size carried: about an hour idle before a process is stopped; about a minute without a supervisor (macOS and
  Linux); 48 hours.
- Group: 8.
- Competes with, depends on: group 2 (workers kept ready) against the supervisor's stop of idle processes: list
  (d), 7.
- Opened: `agent-view.md` lines 839 to 859; `claude-projects.md` lines 515 to 521.

### S4b-20. A hand-over in the middle of work: what carries, what restarts, what is lost
- From: `ACC-O7b`: O7b-26 (`agent-view.md` lines 262 to 303), O7b-32 (lines 441 to 484), O7b-34 (lines 486 to
  506), O7b-35 (lines 508 to 512), O7b-51 (lines 894 to 924).
- In the field: when a session is moved to the background, "each kind of in-flight background work either carries
  over to the background session, continues only when Claude relaunches it there, or stops". Carries: background
  shell commands, backgrounded subagents, `/loop` tasks; "A subagent moves together with everything it started, so
  it carries over only when all of that work can move too". Relaunch: a dynamic workflow, and "any of its
  subagents that were still running when you backgrounded the session start over and spend their tokens again".
  Stops: "work that can't move to the background session, such as a running monitor"; "A backgrounded subagent
  that owns a monitor stops along with the monitor" (`agent-view.md` lines 488 to 512) [opened]. A shell command
  running in the foreground is stopped at the move, and "Claude has no record that the command started, so Claude
  may run the command again"; the move waits for a running tool for about ten seconds and then goes, with listed
  exceptions (O7b-26). A dialog says first what would stop and how many would start over (O7b-51). A running
  response continues in the moved session (O7b-32). The last three [account].
- In the kit: K7 (a hand-over's risk is two pictures of one state; "plan maintenance work to be completed within
  one shift") and group 8, point 3 ("the unit is sized so that no hand-over falls inside it").
- Law carried: what is lost at a hand-over is the work whose state is held only in the process that hands over.
  The platform's three classes are a table of where state lives: in a separate process with its own record
  (carries); in a script that can be entered again (relaunch, with rework); in the handing process alone (stops).
- Condition carried: a unit of one request holds no state across a hand-over. A unit that is a workflow of many
  agents does: its rework on relaunch is every running agent's tokens so far.
- Size carried: about ten seconds of waiting; rework = the sum of the running agents' tokens.
- Group: 8.
- Competes with, depends on: S4b-19.
- Opened: `agent-view.md` lines 486 to 512.

### S4b-21. One worker per record: refusals, locks, and the fault that brought each rule
- From: `ACC-O7b`: O7b-30 (`agent-view.md` lines 390 to 423), O7b-53 (lines 939 to 946, 1098), O7b-59 (lines 1054
  to 1145). `ACC-O7c`: O7c-80 (`sub-agents.md` line 1183). `ACC-O7d`: O7d-64 (`worktrees.md` lines 153 to 171).
- In the field: a second process is refused a conversation that another has open ("This conversation is already
  open in another running Claude session"); before v2.1.248 "opening the row started a second process writing to
  the same conversation" (O7b-53). Claude Code "takes a `git worktree lock` on the worktree it creates for an
  agent, so that concurrent cleanup can't remove it during the agent's first run"; a sweep "releases a lock Claude
  Code set for a session whose process has exited ... The sweep never releases a lock you set yourself" (O7d-64).
  A dispatch that names a pull request already being worked "selects its row instead of dispatching a new
  session" (O7b-30). All [account]. A message by name is refused when "a newer agent has taken the name ... rather
  than delivering it to the wrong agent" (`sub-agents.md` line 1183) [opened]. **The faults the version history
  gives as the reason for a rule** (O7b-59) [account]: a worktree removed "while the other session was still
  working in it" (before v2.1.227); a prompt that "could run a second time unseen" at a move (before v2.1.296); a
  reply of `--bg` that "could start new background sessions over and over instead of delivering the text" (before
  v2.1.299); a blank conversation started "under the same session id" (before v2.1.211); an older program dropping
  fields a newer one had written to the state file (before v2.1.195 and v2.1.200); an older supervisor restarting
  a newer session "onto its own older binary" (before v2.1.208). Rules added on the way: "a session restarted
  after a crash is told it was restarted"; "a stop already recorded on disk is honored unless a reply you sent is
  still waiting to be delivered" (v2.1.211).
- In the kit: group 10's members C12 and C3 ("how one item is taken by one worker": an atomic take, a heartbeat,
  a rename as the only exclusion) and v2's claims, leases and generations.
- Law carried: each shared thing (a conversation, a directory, a name, an item of work) has one holder; a second
  taker is refused, not queued; a holder's lock is released only on evidence that its process has exited. The
  fault list is the set of ways the rule was found missing in a system of many sessions on one machine: a thing
  done twice, a thing removed under its holder, a delivery to a successor of the same name, one state written by
  two versions of the program.
- Condition carried: v2's ledger has the first three by design. The fourth, and "told it was restarted", have no
  entry in the record.
- Size carried: sessions without a supervisor stop after about a minute; the record's C3 takes a silent holder
  for dead after 300 seconds.
- Group: 10.
- Competes with, depends on: S4b-22.
- Opened: `sub-agents.md` lines 1151 to 1187.

### S4b-22. A copy per writer: the worktree, its base, and what its checks do not see
- From: `ACC-O7b`: O7b-33 (`agent-view.md` lines 471 to 480), O7b-38 (lines 588 to 616). `ACC-O7c`: O7c-7
  (`how-claude-code-works.md` lines 99 to 105), O7c-31 (`claude-projects.md` line 291), O7c-53 (`sub-agents.md`
  lines 270 to 285, 313). `ACC-O7d`: O7d-57 (`worktrees.md` lines 9 to 36), O7d-58 (lines 38 to 40, 218 to 234),
  O7d-59 (lines 42 to 67), O7d-61 (lines 83 to 106), O7d-62 (lines 108 to 125), O7d-63 (lines 127 to 151), O7d-65
  (lines 177 to 200), O7d-69 (lines 262 to 277), O7d-70 (lines 343 to 411), O7d-71 (lines 413 to 439).
- In the field: "parallel sessions can read the same checkout but each writes to its own" worktree (O7b-38);
  sessions are tied to directories, so parallel sessions need separate ones (O7c-7) [account]. **Its rules.**
  1. *Enforcement by four checks:* an edit that targets the main checkout; a command whose working directory is
     the main checkout or cannot be verified; git redirected into the main checkout; a command whose text does not
     show that its git stays inside ("You can't turn this check off"). "These checks read the path an edit
     targets, the directory a command runs in, and the text of the command. None of them tracks which files a
     shell command writes, so a command that writes into the main checkout without running git there, such as `cp`
     or a shell redirect, isn't refused by them" (`worktrees.md` lines 114 to 121) [opened].
  2. *The base:* "By default, the copy branches from your default branch rather than the parent session's `HEAD`"
     (`sub-agents.md` line 313) [opened]. `"fresh"` is the remote default branch, fetched if not fetched in 24
     hours, with a cap of five seconds; `"head"` is the local head, "when isolating subagents that need to operate
     on in-progress work"; a branch name cannot be given (O7d-65) [account].
  3. *What a fresh copy lacks:* ignored files such as `.env`, unless a list names them (O7d-58).
  4. *What it still shares:* the `.git` directory, and approvals saved with "don't ask again" (O7d-69).
  5. *Its instructions:* a subagent in its own worktree "takes the instruction files it starts with from your main
     conversation, not from its worktree" (O7d-63).
  6. *Doubt is refused:* a directory whose git identity cannot be read is not adopted, "rather than assuming the
     worktree is safe" (O7d-70); a resume that cannot re-enter its worktree goes on unisolated when a person is
     there and stops in `-p` and SDK runs (O7d-61, O7d-71). A copy made from a session is told "never to edit, run
     commands in, or enter" the original's worktree (O7b-33).
  7. *Without git and without a hook:* "sessions write to the working directory directly and aren't isolated from
     each other" (O7b-38); "Two threads working in one folder at the same time can overwrite each other's changes"
     (O7c-31).
  8. *Two rules can lock each other:* with writes outside the working directory blocked, a background session's
     edits are refused "until the session calls `EnterWorktree`, which it doesn't have" (O7d-59). Items 3 to 8
     [account].
- In the kit: group 10 ("never two writers on one text") and v2's "workers propose, never write". The worktree is
  the platform's copy.
- Law carried: the platform's form is the record's B2 (separate copies, joined afterwards), for which the record
  holds a measured 63.8 against 82.5 for one shared workspace with version checks, and "wall-clock runtime is not
  substantially reduced" because the join is serial (`TRANSFER.md` lines 970 to 979). The isolation is by path and
  by command text, so what it guarantees is "edits made with the edit tools and with git", not "all writes".
- Condition carried: for group 1's first device (the spanning piece done first, the rest against it): the default
  base `"fresh"` does not hold a spanning piece that is local and unpushed; `"head"` does. For "the same checks
  pass at any width": `"fresh"` gives every worker one base. Both hold together only if the spanning piece is on
  the remote default branch before the round [mine]: list (d), 11.
- Size carried: 24 hours; 5 seconds; four checks.
- Group: 10.
- Competes with, depends on: v2's proposals applied by a program (a worker's write cannot occur) against isolation
  checked by text (a write is caught if it has a looked-for form): list (d), 12.
- Opened: `worktrees.md` lines 108 to 125; `sub-agents.md` line 313.

### S4b-23. A writer's work kept and landed: commit, push, a pull request, never a merge; removal only on proof
- From: `ACC-O7b`: O7b-39 (`agent-view.md` lines 618 to 627), O7b-40 (lines 629 to 661). `ACC-O7c`: O7c-14
  (`how-claude-code-works.md` lines 152 to 160), O7c-25 (`claude-projects.md` lines 193 to 201). `ACC-O7d`: O7d-60
  (`worktrees.md` lines 69 to 81), O7d-67 (lines 236 to 256).
- In the field: a background session that changed code in its worktree is told "to preserve the work before
  finishing": "Claude commits without asking, and pushes the branch when the repository has a remote"; a draft
  pull request "when the task calls for it"; "Never: pushing to `main` or `master`, force-pushing, and merging";
  and it "ends the job with a report saying what it did and where the work is: a path, a branch, a pull request,
  or the answer itself" (O7b-39). A cloud thread watches its pull request: "It pushes fixes when CI fails,
  addresses review comments, and replies in the thread when checks pass" (O7c-25). **Removal:** a worktree with
  uncommitted or unpushed work is kept, or its deletion refused (O7b-40, O7d-60); a reused name is reset only when
  four conditions all hold, the merged case found "from git state alone: the remote branch the worktree pushed to
  no longer exists, and every commit in the worktree is already on the default branch"; in any doubt it is opened
  as it was (O7d-67); but "Your gitignored files, such as .env, don't count, so you can lose them at exit"
  (O7d-60). **Undo:** file snapshots "separate from git"; "Actions that affect remote systems (databases, APIs,
  deployments) can't be checkpointed" (O7c-14). All [account].
- In the kit: v2's part 8 (the landing line) and group 7 (the loop through the check). The platform lands by one
  branch and one pull request per worker; the join into the shared line is a person's merge.
- Law carried: a worker stays with its landed piece and goes round the check until it passes: a loop with the
  check per worker. The join of pieces lies outside the platform's rules. Removal: destroy only on proof that
  nothing is lost, where proof is a program's reading of state; what that program does not read is lost.
- Condition carried: group 1, point 3 (no step that every piece passes one at a time): the platform has none
  because it has no join; the merge it leaves to a person is that step.
- Size carried: none.
- Group: 10. It is also group 7.
- Competes with, depends on: section 5, row 6 (how passed places are joined). S4b-22.
- Opened: account only.

### S4b-24. A message to a running worker: when it is read, what it may do, what it costs
- From: `ACC-O7b`: O7b-24 (`agent-view.md` lines 203 to 236). `ACC-O7c`: O7c-16 (`how-claude-code-works.md` lines
  206 to 211), O7c-27 (`claude-projects.md` lines 225 to 232), O7c-73 (`sub-agents.md` lines 997 to 1001), O7c-80
  (lines 1161 to 1187). `ACC-O7d`: O7d-12 (`api.md` lines 374 to 410), O7d-72 (`cross-session-messaging.md` lines
  9 to 55), O7d-73 (lines 57 to 78), O7d-75 (lines 109 to 132), O7d-78 (lines 195 to 237), O7d-80 (lines 333 to
  343), O7d-81 (lines 270 to 304).
- In the field: **Law of delivery:** "The receiving Claude reads the message between tool calls during an active
  turn. When the receiving session is idle, Claude Code starts a new turn with the message"; "Once delivered, the
  message counts toward usage like a prompt you type" (`cross-session-messaging.md` lines 59, 76) [opened]. A
  person's correction typed while Claude works is read "as soon as those calls finish, within the same turn"
  (O7c-16); a reply to a working background session joins "the session's message queue instead of interrupting
  the response" (O7b-24). **What a message is:** "a piece of text one Claude writes to another, never the sender's
  conversation history or files" (O7d-72). **At the door:** accept, hold or refuse; at most 100 held, the oldest
  dropped; a message held by default lapses after five minutes unanswered (O7d-78). **Throttles:** about a million
  characters; a burst refused at the sender, who is told "to batch the rest into one message or wait"; at most 50
  accepted messages queued; identical repeats dropped; and yet "two sessions that answer each other slowly enough
  not to be throttled can exchange thousands of messages without a prompt from you, and each delivered message
  counts toward usage" (O7d-80). A program can see a message "before Claude reads it" and consume it; "The
  sender's name on a received message is whatever the sender wrote, so don't base a decision on it" (O7d-12). A
  name reaches one session; where several answer to it an identifier is added (O7d-75); a subagent given a name is
  addressable after it finishes (O7c-73). In a project a follow-up reaches a thread "only when Claude matches the
  follow-up to that thread" (O7c-27). Denying the send tool "also removes messaging to subagents and agent-team
  teammates, since the same tool serves both" (O7d-81). All [account] but the first. "A subagent treats messages
  from the agent that launched it as normal task direction, including mid-task course corrections"; a message to a
  finished subagent resumes it "without a new `Agent` invocation" (`sub-agents.md` lines 1173, 1187) [opened].
- In the kit: group 10, point 2 ("Talk between running workers does not carry"; measured on sessions: "about 1/3
  of messages are never read, and only 21-23% are read before the recipient's first edit").
- Law carried: a message is read at the receiver's next gap between tool calls, so whatever the receiver wrote
  before that gap was written without it: the platform's rule of delivery is the mechanism under the measured
  finding. Cost at the receiver: an idle one pays a whole turn, its window W at r or written again (S4b-1); a
  working one pays the message's tokens at each later request.
- Condition carried: a worker of one request has no gap: no message can reach it. For it the neighbour's side is
  in the request or it is absent (group 1's margin).
- Size carried: 50 queued; 100 held; five minutes; about a million characters.
- Group: 10.
- Competes with, depends on: group 1's margin as fixed text ("that is device (i), not a message").
- Opened: `cross-session-messaging.md` lines 57 to 107; `sub-agents.md` lines 1151 to 1187.

### S4b-25. Waiting by event, waking by clock: what each kind of wake costs
- From: `ACC-O7b`: O7b-1 (`scheduled-tasks.md` lines 5 to 38), O7b-3 (lines 57 to 67), O7b-4 (lines 69 to 85),
  O7b-5 (lines 87 to 125), O7b-6 (lines 127 to 138), O7b-7 (lines 140 to 152), O7b-8 (lines 154 to 174), O7b-9
  (lines 176 to 180), O7b-14 (lines 238 to 254), O7b-20 (`agent-view.md` line 156). `ACC-O7c`: O7c-69
  (`sub-agents.md` lines 781 to 865), O7c-71 (lines 940 to 995). `ACC-O7d`: O7d-40 (`headless.md` lines 75 to 92),
  O7d-74 (`cross-session-messaging.md` lines 80 to 107), O7d-79 (lines 239 to 268).
- In the field: **By clock.** "The scheduler checks every second for due tasks and enqueues them at low priority.
  A scheduled prompt fires between your turns, not while Claude is mid-response" (`scheduled-tasks.md` line 178)
  [opened]. "No catch-up for missed fires ... it fires once when Claude becomes idle, not once per missed
  interval" (O7b-14). Three places a clock can run (cloud, desktop, the session); the shortest interval in a
  session is one minute, with seconds rounded up and odd intervals rounded to a clean step (O7b-1, O7b-3). A
  self-paced loop picks each wait "between one minute and one hour" from what it saw, and "can also stop when an
  iteration ends without Claude scheduling the next one" (O7b-4, O7b-6). A one-off fire deletes itself (O7b-7). 50
  tasks a session (O7b-8). With no prompt, a loop works a fixed order: unfinished work, then the branch's pull
  request, then clean-up passes (O7b-5). Each firing is a turn "sending your full context each time" (`costs.md`
  line 390) [opened]. **By event.** A monitor "runs a background script and streams each output line back, which
  avoids polling altogether and is often more token-efficient and responsive than re-running a prompt on an
  interval" (O7b-4). "A background subagent's results reach Claude as a completion notification in a later turn"
  (O7c-71). A notice when another session next goes idle: "Claude Code subscribes without starting a turn or
  spending tokens in the watched session"; dropped after 12 hours; "Only the Claude in your main conversation can
  subscribe, and only to your sessions on this machine" (`cross-session-messaging.md` lines 92 to 107) [opened].
  Hook events at a subagent's start and stop (O7c-69); a notification hook when a background session needs input
  or finishes, only while agent view is open (O7b-20); a hook or command can post to its own session's inbox
  (O7d-79). **A bound on waiting:** a finished `-p` run stops what is still running "after 10 minutes of
  continuous idle waiting by default and drops its partial result"; a monitor's watch "times out five minutes
  after Claude starts it" (`headless.md` lines 79 to 85) [opened]. Unmarked statements [account].
- In the kit: the record's A9 ("a parent waits by events, not polling"; "a waiting session re-reads its window at
  each wake") and group 5.
- Law carried: waiting by clock, with period t, for a thing that comes after a time T costs (T / t) wakes of one
  window W each, at weight r while t < T_L and written again when t > T_L; waiting by event costs one wake
  [mine]. For a centre that is a program a wake costs no tokens (S4b-26).
- Condition carried: an event exists for: a subagent's end; a session going idle (same machine, main conversation
  only); a line of a script's output; a message. None exists for the plan's meter crossing a line: a program has
  to read it (S4b-38). A chain of self-set wakes ends without a sign if one iteration sets none.
- Size carried: for illustration, W = 200 K, T = 1 hour, t = 5 minutes: 12 wakes, 2.4 M tokens through the window,
  against 0.2 M for one event.
- Group: 5.
- Competes with, depends on: list (d), 8. S4b-9 (the period that follows the cache's life).
- Opened: `scheduled-tasks.md` lines 176 to 215; `headless.md` lines 75 to 92; `cross-session-messaging.md` lines
  80 to 107; `costs.md` lines 384 to 398.
