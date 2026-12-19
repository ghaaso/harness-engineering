# CARRY-S4b: the platform's documentation on agents, tasks, projects, the interface, costs, messages and events, carried into the kit's terms

Session S4b of step 3 of the kit's final-design round (Fable), 10 December 2026, on the brief
`research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. His words (`KIT-FINAL-DESIGN-STATE.md` lines 7 to 21;
`KIT-REDO-STATE.md`, "His words for this round") outrank this file.

**Standing. Nothing here was run, built, simulated, fetched or tried. Nothing is designed, chosen, ranked or judged.**
Every size given for the kit is arithmetic on a law of the documentation with numbers named in the line, and is
marked. Where a line says "for illustration" the numbers were chosen to show a law's shape and are not estimates of
the kit.

**What kind of source this is.** The product's own documentation pages, in the copy of 1 December 2026 under
`C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\B\cc-docs\`. A page says what the product is
documented to do. In the record's own words for such facts, everything below is "read, not exercised". Most rules
carry a version floor (v2.1.n), kept in the accounts; which version runs on this machine was not looked up, so for
every rule with a floor the condition "the installed version is at or above it" cannot be known yet.

**Accounts carried** (237 entries, all new; this group has no old account, so the brief's command for dropped
old-account rows has nothing to run on): `ACC-O7b-agents.md` (O7b-1 to O7b-59: `scheduled-tasks.md`,
`agent-view.md`); `ACC-O7c-agents.md` (O7c-1 to O7c-84: `how-claude-code-works.md`, `claude-projects.md`,
`sub-agents.md`); `ACC-O7d-agents.md` (O7d-1 to O7d-94: `api.md`, `costs.md`, `headless.md`, `worktrees.md`,
`cross-session-messaging.md`, `events.md`). A "From" line gives the entry ids; places are line numbers of the page.

**One page outside the group was opened.** The accounts' entries on the cache's life disagree with one another
(O7b-10: five minutes; O7d-18: an example with one hour; O7d-3 and O7c-54: settable) and each points into
`prompt-caching.md`, which belongs to session S4a's account `ACC-O7a-agents.md`. By the brief's rule 3 I opened its
lines 60 to 344. S4a's carry of that page is the whole; what is quoted from it here is only what these entries lean
on. Its lines 1 to 59 (the table of layers) were not opened.

**Marks.** [opened] I opened the page at the lines named, in this session. [account] taken from the account entry;
the place was not opened by me. [mine] my own arithmetic or inference, which no text states.

**The kit's quantities** are those of `TRANSFER.md` section 2: Q1 to Q14 and R1 to R3. Symbols used below: P the
tokens of a shared start (a prefix); r and w the weight on the plan's meter of a token read from the cache and of
one written to it, each against a fresh input token (Q3: not measured; S7's symbols); T_L the time after which a
cache entry lapses without a use; W the window of a conversation at one request; S the tokens a worker takes in at
its start; o the output of one request, thinking included; n a count of requests or places.

**The groups** are the ten of `TRANSFER.md` section 3. Two new ones are named here: *the platform's forms of a
worker* (S4b-1 to S4b-6: what each form starts with, what it costs, what it returns) and *enforcement outside the
model* (S4b-31 to S4b-34: where a rule is held by a program and which way it fails). Two names of earlier sessions
are reused so that the join puts like with like: S7's *measuring the result* (S4b-38) and S1's *locating*
(S4b-13).

Contents: part 1 the forms of a worker and the width, S4b-1 to S4b-7 · part 2 the cache and what a worker is given
to see, S4b-8 to S4b-16 · part 3 state, loss, copies, messages and waiting, S4b-17 to S4b-25 · part 4 the centre,
the brief, enforcement, stops and meters, S4b-26 to S4b-38 · part 5 the five lists (a) to (e).

---

## The forms of a worker, and the width

### S4b-1. A conversation's cost: every request sends the whole conversation again
- From: `ACC-O7c`: O7c-1 (`how-claude-code-works.md` lines 13 to 23), O7c-3 (lines 33 to 60). `ACC-O7d`: O7d-28
  (`costs.md` lines 255 to 274), O7d-37 (lines 378 to 398).
- In the field: a session works a task in a loop of three phases, gather context, act, verify, "chaining dozens of
  actions together and course-correcting along the way" (O7c-1); each tool use "returns information that feeds back
  into the loop" (O7c-3) [account]. **Law:** "Claude Code sends your full conversation with every request, and each
  time Claude uses tools it sends another request carrying that batch of tool results. With prompt caching, Claude
  Code re-reads that history at the cached token rate, so a one-line question in a session that has been open all
  day still draws usage for the whole conversation" (`costs.md` line 388) [opened]. "Token costs scale with context
  size" (line 257) [opened]. **What starts a full-context turn while nobody types** (lines 389 to 396) [opened]: the
  first message after a break longer than the cache's life "misses the cache and reprocesses your full context"; a
  scheduled task; a check-in on a background command; a message from another session; a goal check-in ("at most
  three idle check-ins per goal between your prompts"; uncapped before v2.1.246); every subagent and workflow agent
  "sends its own requests on top of the main conversation's"; each teammate; and compaction, which "is itself a
  large request", while "`/clear` costs nothing". **Sizes:** the page's example of one session's counters: "1.2k
  input, 5.3k output, 940.0k cache read, 50.0k cache write", 6 m 20 s of API time in 6 h 33 m of wall time (lines
  28 to 33); and a cache line of "14 requests · 91% of input tokens from cache · 2 misses (... 310.2k tokens
  re-cached)" (line 45) [opened]. **Condition:** holds for anything that keeps a conversation: a session, a
  subagent, a thread, a teammate.
- In the kit: this is R1 ("what a worker costs") in the platform's own words. As a rule the kit could follow: a
  worker's cost is counted as the sum over its requests of the window at that request, by kind of token, and every
  wake of an idle worker is counted as one more window.
- Law carried: tokens through the window of a worker of n requests = W_1 + ... + W_n, with W_i = W_(i-1) + what
  step i-1 added. With a start S and a constant a added per request: n S + a n (n - 1) / 2: the second term grows
  with the square of n [mine]. A wake after an idle time adds one W, at weight r if the idle time was under T_L and
  written again (weight w) if over. Nothing of the law lacks a counterpart: it is the platform's own.
- Condition carried: met by every kit worker that is a conversation of more than one request (a chain kept in one
  hand, a planner, a merger). For a worker of one request the law gives one window, once.
- Size carried: from the page's example [mine]: tokens read from the cache per token taken in (input plus cache
  write) = 940.0 / (1.2 + 50.0) = 18.4. It is one example the page chose, not a measurement here; it lies inside
  the record's measured 13 to 39 (Q6). For illustration of the square law: S = 20 K, a = 5 K, n = 30 gives
  600 K + 2,175 K = 2.8 M tokens through the window to take in 165 K: 17 for each token taken in.
- Group: new: the platform's forms of a worker. It is R1 of the record's section 2.2 and sizes group 7, point 3
  (where a pass ends).
- Competes with, depends on: S4b-2 (the worker of one request); S4b-8 (the weights r and w); S4b-14 (compaction,
  the platform's own reducer); S4b-25 (what each wake costs).
- Opened: `costs.md` lines 15 to 56, 255 to 257, 378 to 398.

### S4b-2. One request with no conversation around it: a bare completion sent by a program
- From: `ACC-O7d`: O7d-2 (`api.md` lines 76 to 121), O7d-3 (lines 123 to 163).
- In the field: a mod (a plugin's hooks module: a program loaded into a session) "can send its own requests to a
  model for a small job such as classifying or summarizing text. `$.model.complete` sends your prompt on its own".
  What the request contains: the model the caller passes; "A short attribution block, then your `system` if you
  pass one"; "One user message, your `prompt`"; CLAUDE.md and other project context "Not included"; tools "None"
  (lines 78 to 88) [opened]. Options `maxTokens`, `timeoutMs`, and others "such as `effort`"; the result carries
  `isAnswered`, `text`, `reason` and a `usage` object with the cache counters (lines 107 to 121, 167) [opened].
  "Both calls use the session's credentials, so they bill to the user's plan, API key, or cloud provider" (line 92)
  [opened]. **Law:** the request holds exactly what the caller puts in it; nothing is discovered and nothing is
  loaded. **Conditions:** it needs a mod running inside a session; "A Claude API failure doesn't reject the call,
  so check `r.isAnswered`"; a model the organisation blocks rejects (line 119) [opened]. **Sizes:** the example's
  `maxTokens: 20` and a time-out of 15 seconds (lines 108 to 109); the default of `maxTokens` is on a reference page
  that is not in these accounts (line 121).
- In the kit: the worker that R1 and R3 ask for, "one request on a shared, cached prefix". The record's Q14 asked
  "whether work can be sent as single requests with no session around them": the documentation says yes, from a
  program inside a session, on the session's own credentials (the plan). As a rule the kit could follow: a place
  whose whole input a program can prepare (its text, its margins, its instruction) is sent as one bare completion,
  and what comes back is text that a program applies as a proposal.
- Law carried: cost of one place = the shared start P (written once per T_L at weight w, read at weight r by each
  later call) + the place's own text p + the output o [mine, from S4b-8]. **What has no counterpart: tools.** The
  model in a bare completion can read nothing and run nothing. Whatever the place needs to see is in the request or
  is not seen. Group 1's kit's side 1 ("a piece all of whose inputs are fixed before it starts") is, for this form,
  a property and not an option.
- Condition carried: met: a program composes the request (group 2, point 1 (a)). Broken: a place that has to look
  something up while it is written (the record's "a change in code can need to read anything": the problem's).
  Cannot be known yet: the default and the ceiling of `maxTokens`, and the time limit of the hook that makes the
  call (both on the reference page); the rate at which such calls are accepted (Q14's second half); whether they
  count against the limit on running subagents (S4b-7). A slower, cheaper class of request is named nowhere in
  these pages; they name a faster one, fast mode, which keeps a separate cache (`prompt-caching.md` line 105)
  [opened].
- Size carried: with the record's own illustration (P = 20 K): the first call writes 20 K, each later call inside
  T_L reads 20 K; n places cost w x 20 K + (n - 1) x r x 20 K + the sum of (p + o) [mine]. Elapsed time per call
  is Q13 and is not in these pages.
- Group: new: the platform's forms of a worker. It answers Q14 in part and is the unit of group 1 (point 1) and of
  section 5, row 7.
- Competes with, depends on: S4b-3 (the fork), S4b-4 (the fresh subagent) and S4b-5 (the headless run) for the
  place "what a worker is" (list (d), 1). Depends on S4b-8 (the cache), S4b-17 (thinking is part of o) and S4b-26
  (a program that makes the calls).
- Opened: `api.md` lines 76 to 176; `prompt-caching.md` lines 103 to 110.

### S4b-3. The fork: a worker that starts from the whole conversation and reads its cache
- From: `ACC-O7c`: O7c-83 (`sub-agents.md` lines 1249 to 1312), O7c-13 (`how-claude-code-works.md` lines 148 to
  150). `ACC-O7d`: O7d-2 (`api.md` lines 78 to 90, the fork call). `ACC-O7b`: O7b-32 (`agent-view.md` lines 441 to
  484, the copy of a session).
- In the field: three things carry the name. (i) **A fork subagent** "inherits the entire conversation so far
  instead of starting fresh"; it "sees the same system prompt, tools, model, and message history as its parent
  conversation"; "the fork's own tool calls stay out of its parent conversation and only its final result comes
  back" (lines 1255 to 1258) [opened]. **Law:** "Because a fork's system prompt and tool definitions are identical
  to the parent, its first request reuses the parent's prompt cache. Because of that reuse, a fork costs less than
  a fresh subagent for tasks that need the same context" (line 1301) [opened]. The page's two uses: "when any other
  subagent would need too much background to be useful, or when you want to try several approaches in parallel
  from the same starting point" (line 1255). Limits: "A fork can't spawn further forks" (line 1303); its model is
  the parent's (line 1298); while fork mode is on, Claude "can't wait for a subagent" in interactive sessions
  (line 1312) [opened]; a fork skips both tool filters and has the parent's exact tools (O7c-60) [account].
  (ii) **A fork request from a mod**, `$.model.fork({ prompt })`, "sends the current conversation with your prompt
  at the end ... A fork repeats the conversation's last request, so the Claude API serves most of it from the
  prompt cache while the conversation is still cached"; it is shown "Claude's tools, which the model can't call"
  (`api.md` lines 78 to 90) [opened]. (iii) **A copy of a session**, `/fork`: "nothing the copy does enters the
  original conversation on its own"; there is no partial copy: a session whose launch flags the copy would not
  inherit "can't be forked" (O7b-32) [account].
- In the kit: group 4's variant ("a variant is one request over a shared prefix"; the page's own second use is
  variants) with group 6, 1 (a)'s shared text. Here the shared text is the parent's conversation itself.
- Law carried: M forks of a parent whose window is W cost M x r x W on their first requests; a fork subagent that
  makes k requests re-reads W at each, k x r x W, plus its own growth (S4b-1); a fork request from a mod is one
  request, r x W + its prompt + o [mine]. **The parent's window is the prefix, and its size is the price of every
  fork request.** What has no counterpart: the independence group 4 asks of variants (its point 3: "other prefixes
  (islands)"): every fork shares all the parent has read, by construction.
- Condition carried: met: parent and forks on one model. Broken: group 6, 1 (b), a weaker model for an easier
  place: a fork cannot be sent to another model, and "Each model has its own cache" (`prompt-caching.md` line 79)
  [opened]. Broken: nesting (no fork of a fork). Cannot be known yet: how long a fork goes on reading the parent's
  cache: forks are in the bucket "Everything else", five minutes by default, while the parent's main conversation
  may hold one hour (`prompt-caching.md` lines 273 to 281) [opened]; the pages do not say which life governs a
  fork's read of the parent's entry.
- Size carried: for illustration, W = 100 K and M = 5 one-request forks: 5 x r x 100 K read, against one fresh
  subagent that would take the same 100 K in as written or fresh tokens. Per start the fork is cheaper on the
  shared part by the factor w / r; per later request it is dearer by r x W.
- Group: new: the platform's forms of a worker. It touches group 4 (point 1) and group 6 (1 (a)).
- Competes with, depends on: S4b-2 (a bare completion on chosen text: the prefix is a text a program made, not a
  conversation): list (d), 2. S4b-4. Depends on S4b-8.
- Opened: `sub-agents.md` lines 1249 to 1312; `api.md` lines 76 to 92; `prompt-caching.md` lines 77 to 80, 269
  to 283.

### S4b-4. The fresh subagent: its own window, a start made of six parts, one summary back
- From: `ACC-O7c`: O7c-46 (`sub-agents.md` lines 5 to 27), O7c-13, O7c-49 (lines 241 to 268), O7c-79 (lines 1124
  to 1149), O7c-65 (lines 642 to 666), O7c-47 (lines 29 to 80), O7c-54 (lines 287 to 327), O7c-60 (lines 445 to
  473), O7c-77 (lines 1067 to 1084). `ACC-O7d`: O7d-35 (`costs.md` lines 355 to 359).
- In the field: a subagent "runs in its own context window with a custom system prompt, specific tool access, and
  independent permissions. It also sends its own requests, which count toward the same usage limits as your main
  conversation" (O7c-46) [account]. **Law of its start** (lines 1128 to 1137) [opened]: it "starts with a fresh,
  isolated context window. It doesn't see your conversation history, the skills you've already invoked, or the
  files Claude has already read. Claude composes a delegation message"; its first window holds six parts: the
  system prompt ("the agent's own prompt plus environment details that Claude Code appends, not the Claude Code
  system prompt"); the task message; "every level of the CLAUDE.md hierarchy the main conversation loads"; a git
  status snapshot; the full text of preloaded skills; a roster of named siblings. **What is left out on purpose:**
  the built-in searcher and planner "start without your CLAUDE.md files and the git status snapshot to keep
  research fast and inexpensive" (O7c-47) [account]; `omitClaudeMd` is "for subagents that take everything they
  need from the delegation prompt" (line 311) [opened]. Its window "is sized by its own model, not the parent's"
  (line 1149) [opened]. Its tools are the parent's narrowed by two filters, the second for background runs, which
  are the default (O7c-60) [account]. **Cache:** "Separate cache" (line 1299); "Its first request doesn't read the
  parent's cache, because the two prefixes differ, and it warms a cache of its own across its turns"
  (`prompt-caching.md` line 343) [opened]. **Return:** "the verbose output stays in the subagent's context while
  only a summary returns to your main conversation. The subagent's own requests still draw on your usage"
  (`costs.md` lines 357 to 359) [opened]. **When it fits, in the page's words:** "The work is self-contained and
  can return a summary"; when not: "Multiple phases share significant context"; "Latency matters. A subagent that
  isn't a fork starts fresh and may need time to gather context" (O7c-77) [account]. **Sizes:** skills preloaded
  "up to the first 32 distinct names" (O7c-65); a warning when all custom subagents' descriptions pass 15,000
  tokens (O7c-46); the searcher's thoroughness in three levels, quick, medium, very thorough (O7c-47) [account].
- In the kit: the helper of kit v1 and v2: R1's worker of many requests, with its start S itemised by the platform.
- Law carried: S = definition body + task message + CLAUDE.md levels (unless omitted) + git snapshot + preloaded
  skills + roster; then S4b-1's law on its own requests; the parent pays the returned summary on arrival and again
  at each of its own later requests (S4b-37). Nothing lacks a counterpart.
- Condition carried: met: work that is self-contained. Broken where a place needs what the parent has read (the
  page's "too much background": then S4b-3). Cannot be known yet: whether two fresh subagents of one definition
  read one another's cache. The rule read is "two requests share a cache only when their model, speed, and prefix
  match" (`prompt-caching.md` line 320) [opened]; where Claude Code sets breakpoints inside a subagent's request is
  not in the lines opened; and the git snapshot "Claude Code reads ... when the subagent starts" (line 1135) is
  part of the start and differs after any commit.
- Size carried: with `omitClaudeMd` and no skills, S falls to body + task message + snapshot. The tokens of each
  part are not in the pages; they can be read off one real start (list (e), 13).
- Group: new: the platform's forms of a worker.
- Competes with, depends on: S4b-2 and S4b-3 (list (d), 1). Depends on S4b-10 (what stands in every start),
  S4b-16 (its model), S4b-37 (what it returns).
- Opened: `sub-agents.md` lines 300 to 316, 1111 to 1149, 1249 to 1312; `costs.md` lines 355 to 359;
  `prompt-caching.md` lines 313 to 344.

### S4b-5. A whole session as one command: the headless run, and its bare form
- From: `ACC-O7d`: O7d-38 (`headless.md` lines 9 to 33), O7d-39 (lines 35 to 73), O7d-45 (lines 126 to 158),
  O7d-55 (lines 386 to 398).
- In the field: `claude -p` runs the same loop without a person; exit code 0 on success and non-zero on failure; a
  failure inside the run is printed "as the result on stdout" (O7d-38) [account]. Without `--bare` it "discovers
  and loads" hooks, skills, commands, subagents, plugins, MCP servers, auto memory and CLAUDE.md "as an interactive
  session would", and runs a project's hooks "even in a folder you've never trusted" (lines 37 to 41) [opened].
  With `--bare`, all of that is skipped "to reduce startup time"; Claude has "the Bash, file read, and file edit
  tools"; context comes by flag; it receives "your prompts and the tool results without the system reminders", so
  it "isn't told when a file it edited earlier changes on disk"; it "can't run background commands or background
  subagents"; hooks do not run even when passed with `--settings` (lines 51 to 67) [opened]. **Condition on
  credentials:** "bare mode doesn't use your subscription login"; it "never reads OAuth credentials or the system
  keychain" and needs an API key or an `apiKeyHelper` (lines 43, 49) [opened]. "`--bare` is the recommended mode
  for scripted and SDK calls that don't need hooks, and will become the default for `-p` in a future release"
  (line 73) [opened]. Input by pipe "capped at 10MB"; the JSON result carries a total cost and a breakdown by
  model, "client-side estimates" (O7d-45) [account]. `--system-prompt` replaces the default prompt, and the run
  then "also starts without the git status snapshot" (O7d-55) [account]. A `-p` run is in the cache's "main
  conversation" bucket (`prompt-caching.md` line 273) [opened].
- In the kit: a worker started by a program from outside (Q1's "start n one-request workers from an outside
  process"). It has two forms: with everything the directory configures, or bare.
- Law carried: the start S of a `-p` run is what an interactive session loads; of a bare run, the system prompt and
  what the flags pass. Either is still a loop with tools (S4b-1 applies), not one request.
- Condition carried: **broken on this plan for the bare form:** it does not use the subscription login, so a bare
  run is billed to an API key and is outside the plan's meter (Q2) [mine, from lines 43 and 49]. The non-bare form
  is on the plan and loads the directory's hooks: every such worker started in a repository runs that repository's
  hooks [mine]. If bare becomes the default for `-p`, as line 73 says it will, the second form needs a flag that
  the page does not name.
- Size carried: 10 MB of piped input. Nothing else can be computed.
- Group: new: the platform's forms of a worker. It bears on Q1 and Q14.
- Competes with, depends on: S4b-2 (a bare completion inside a session is on the plan and is one request); S4b-27
  (a program outside that starts sessions).
- Opened: `headless.md` lines 35 to 98; `prompt-caching.md` lines 269 to 283.

### S4b-6. Whole sessions as workers: background sessions, cloud threads, teammates
- From: `ACC-O7b`: O7b-16 (`agent-view.md` lines 5 to 45). `ACC-O7c`: O7c-5 (`how-claude-code-works.md` lines 75
  to 91), O7c-18 (`claude-projects.md` lines 5 to 21, 57 to 74), O7c-19 (lines 23 to 55), O7c-31 (lines 264 to
  300), O7c-42 (lines 523 to 542). `ACC-O7d`: O7d-27 (`costs.md` lines 243 to 253, 361 to 363).
- In the field: **A background session** is "a full Claude Code conversation that keeps running without a terminal
  attached"; "Every prompt you enter here starts its own new session"; "Each session uses your subscription quota
  independently" (O7b-16) [account]. **A cloud thread** is "a separate session with its own context window that
  does one piece of work and reports back"; it works in a cloud sandbox on its own branch; a thread on the user's
  own computer runs with that machine's hooks and permission rules and "not with its memory files loaded" (O7c-18,
  O7c-31) [account]. **A teammate:** "Agent teams spawn multiple Claude Code instances, each with its own context
  window. Token usage scales with the number of active teammates and how long each one runs"; "token usage is
  roughly proportional to team size"; "everything in the spawn prompt adds to their context from the start";
  "approximately 7x more tokens than standard sessions when teammates run in plan mode" (`costs.md` lines 245 to
  251, 363) [opened]. **Where each fits, in the pages' words:** a project "when the work has a goal that outlasts
  one session and keeps producing tasks"; a subagent "inside one session, does a side task in its own context
  window, and returns a summary"; agent teams "one session that starts teammate sessions for a single task";
  agent view, where "you still start each one and give it its task yourself" (O7c-19, O7c-42) [account]. "A
  project uses your plan faster than a single session does" (O7c-19). The loop is the same in three environments:
  the user's machine, a cloud machine, the user's machine steered from elsewhere (O7c-5) [account].
- In the kit: the forms R3 measured ("a reading session of the kind measured in this round spends about six times
  what a five-hour window sustains"). They are the largest units the platform offers; each is S4b-1's law with a
  full start.
- Law carried: tokens = (number of sessions) x (S4b-1's sum for each). Between two of them nothing is shared but
  the cache, and that only where their prefixes match: "Sessions you run in parallel in the same directory build
  matching prefixes and can read each other's cache" (`prompt-caching.md` line 317) [opened].
- Condition carried: R3's condition for width (a worker smaller than a session "by one to two orders") is broken
  by all three. They remain the forms in which the platform runs a chain kept in one hand or a spanning piece.
- Size carried: the page's 7 for a team in plan mode against one session; the team's size is not given with it,
  so no figure per teammate follows.
- Group: new: the platform's forms of a worker. It is R3's subject.
- Competes with, depends on: S4b-2 to S4b-5 (list (d), 1). Depends on S4b-7.
- Opened: `costs.md` lines 243 to 253, 361 to 363; `prompt-caching.md` lines 313 to 320.

### S4b-7. Width is a rate: the limits that count workers and the limits that count tokens
- From: `ACC-O7c`: O7c-78 (`sub-agents.md` lines 1111 to 1122), O7c-72 (lines 1086 to 1109), O7c-41
  (`claude-projects.md` lines 497 to 521, 582 to 590). `ACC-O7b`: O7b-58 (`agent-view.md` lines 1036 to 1042).
  `ACC-O7d`: O7d-24 (`costs.md` lines 129 to 229), O7d-25 (lines 200 to 219), O7d-26 (lines 231 to 241).
- In the field: **Counts.** "By default, when 20 subagents are running in a session, spawning another with the
  Agent tool fails with `Concurrent subagent limit reached`, and the error tells Claude not to retry. Spawning
  succeeds again when the running count drops below the limit"; the limit is settable "to any positive whole
  number"; sessions with ultracode are exempt; a `/subtask` fork "takes a slot while it runs and is never blocked
  by the limit"; a resume "takes a fresh slot without checking the limit, so resumes can push the running count
  past it"; workflow agents and teammates "follow their own limits"; "There's no limit on the total number of
  subagents Claude can spawn over a session" (lines 1113 to 1122) [opened]. Depth: "up to three layers below the
  main conversation"; at the limit a subagent "does its delegated work itself and returns one summary"; settable,
  `1` turns nesting off (lines 1088 to 1105) [opened]. **Tokens.** "running ten agents in parallel uses quota
  roughly ten times as fast as running one" (O7b-58) [account]. The allowance "resets on a rolling five-hour window
  and a weekly window", is shared with the chat products and is sized by seat tier (O7d-24) [account]. The session
  or weekly limit is "shared across all models, so the developer can't restore access by switching models"; after
  a model-specific limit ("Opus limit", "Sonnet limit") "switching to a model outside that family ... does keep
  the developer working" (`costs.md` line 235) [opened]. At the limit: "A thread that stops at your plan's limit
  waits and by default continues on its own when the limit resets. Its work then counts against your next usage
  window" (`claude-projects.md` line 499) [opened]. **For organisations on the API:** recommended tokens a minute
  per user fall with size, from 200k to 300k at 1 to 5 users down to 10k to 15k at 500 and more, "because fewer
  users tend to use Claude Code concurrently in larger organizations"; the limit is the organisation's, so one user
  "can temporarily consume more than their calculated share when others aren't actively using the service";
  "unusually high concurrent usage ... may need more TPM per user" (O7d-25) [account].
- In the kit: R3, Q1 and Q2 in the documentation's words, and group 5, point 3 (the rate is set at the
  bottleneck).
- Law carried: workers at once <= the smaller of (the count limit) and (the token rate / the tokens one worker
  spends a minute). The count limits (20 at once, 3 deep) are settings: a choice. The token rate is the plan's.
  There are two meters of it, one shared by all models and one per model family: group 6, 1 (b)'s "each strength
  has its supply of tokens in a window" is confirmed in structure. The sizing table's law rests on users who are
  seldom active together; the kit's workers are all active together, so the table's premise is reversed for it
  [mine].
- Condition carried: met: at the default the count does not bind before tokens (R3 concluded the same; the page's
  "ten times as fast" is the same law). Cannot be known yet: the size of either window and of the family limits
  (these pages publish none); whether a bare completion (S4b-2) counts against the 20, being no spawn by the Agent
  tool [mine].
- Size carried: 20 at once, per session, and 3 layers, both by default. The table's highest figure, 200k to 300k
  tokens a minute for one user, is of the order of R3's 0.17 M a minute sustained by one window; one is a
  recommendation for API organisations and the other a bound measured on a plan here, and no text ties them.
- Group: 5.
- Competes with, depends on: the platform's default at the limit (wait, then continue into the next window)
  against the record's group 5, point 6 (a list of what is given up before the limit): list (d), 13. Depends on
  S4b-38 (reading the meter).
- Opened: `sub-agents.md` lines 1086 to 1122; `costs.md` lines 231 to 241; `claude-projects.md` lines 497 to 521.

---

## The cache, and what a worker is given to see

### S4b-8. The cache: an exact start up to a breakpoint, a life that restarts at each use
- From: `ACC-O7d`: O7d-3 (`api.md` lines 123 to 163), O7d-4 (lines 165 to 176), O7d-5 (lines 178 to 186), O7d-18
  (`costs.md` lines 40 to 56). `ACC-O7c`: O7c-54 (`sub-agents.md` line 316, `cacheTtl`), O7c-80 (line 1173, the
  resumed run), O7c-83 (lines 1299 to 1301).
- In the field: "The API caches the start of a request, called the prefix, up to a cache breakpoint that you set
  ... Later calls then read it from the cache instead of paying the full input price for it" (`api.md` line 125)
  [opened]. **Its laws.**
  1. *Order.* "`system` comes before `prompt` in the prefix, so a breakpoint in `prompt` covers `system` too, and a
     call with a different `system` misses the cache" (line 163) [opened]. "Tool definitions sit in the system
     prompt layer, so the cache invalidates when the set of tool definitions in the request changes"
     (`prompt-caching.md` line 114) [opened].
  2. *Match.* "two requests share a cache only when their model, speed, and prefix match"; caches are isolated
     between organisations. In Claude Code "the cache is effectively scoped to one machine and directory", because
     the system prompt embeds memory paths and the conversation opens with the directory; "Sessions you run in
     parallel in the same directory build matching prefixes and can read each other's cache"; sequential sessions
     share "only when the git status snapshot taken at startup matches" (`prompt-caching.md` lines 315 to 320)
     [opened]. "Each model has its own cache" (line 79) [opened].
  3. *Life.* "Cached prefixes expire after a period of inactivity. Each request that hits the cache resets the
     timer" (line 265); and of an earlier, shorter prefix: "Every turn since then has read through that prefix,
     which kept the entry warm even if the original turn was longer ago than the TTL" (line 253) [opened].
  4. *Which life* (lines 271 to 301) [opened]. Two buckets. Main conversation ("your interactive turns,
     non-interactive `-p` runs, and Agent SDK turns"): one hour on a subscription "within your plan's included
     usage", five minutes on usage credits, an API key or a cloud provider. Everything else ("subagents, workflows,
     in-process teammates, forks, compaction, and session titles"): five minutes. Each bucket can be set to `5m` or
     `1h`; a subagent's own `cacheTtl` comes fourth in the order of precedence and "Claude Code ignores a `1h`
     there while your Claude subscription is using usage credits". The one-hour life "charges a higher rate for
     cache writes" (line 267). A mod's completion takes its life "from the user's Claude Code settings, not from
     the call" (`api.md` line 152) [opened].
  5. *Count.* "Breakpoints per request: the API accepts up to four, and one more comes back as an `api-error`"
     (`api.md` line 153) [opened].
  6. *Floor.* "the API doesn't cache a prefix under the model's minimum length, and it returns no error" (line
     173) [opened].
  7. *What breaks it and what keeps it* (`prompt-caching.md` lines 63 to 255) [opened]. Breaks: a change of model;
     of effort on most models (kept "on Fable 5.1 and later, Opus 5.5, Sonnet 5.5, and Haiku 5.5" with an API key
     or a subscription); of speed; of the tool definitions when tools load upfront; compaction (the conversation
     layer); an upgrade. Keeps: appending; editing files; a subagent's spawn; a rewind to an earlier turn.
  8. *A program that rewrites.* A hook that changes the start of another's request removes its breakpoints;
     appending keeps them (O7d-5) [account].
  9. *Reading it.* "Expect a write on the first call and reads on later calls within the TTL. If every call writes
     and none reads, the prefix differs between calls or the calls are further apart than the TTL" (`api.md` lines
     167 to 169) [opened]. A resumed subagent "can keep reading the prompt cache the original run warmed"
     (`sub-agents.md` line 1173) [opened].
- In the kit: group 6, 1 (a) ("text already paid for"; the tree of prefixes) and Q4, Q5. As a rule the kit could
  follow: every request is ordered from the most shared text to the least, with a breakpoint where a level of
  sharing ends; all workers that are to share run on one model, at one speed, with one tool set, in one directory.
- Law carried: a prefix P read by n requests, none further than T_L after the one before, costs w x P + (n - 1) x
  r x P [mine, from laws 1 to 3]. The tree of prefixes has at most four levels with a breakpoint on any one request
  (law 5): for example root, area, sub-area, the place's neighbours. A read through root and area resets both
  timers (law 3): the root stays alive while any area is being worked. **The record's two cascades cross:** a
  prefix written for one model is not read by another (law 2), so a job spread over k models writes its shared text
  k times [mine]. Nothing lacks a counterpart; the law is the platform's.
- Condition carried: met: the exact match is a program's to keep. Broken: sharing between workers on different
  models, speeds or tool sets; a background subagent's tools are filtered and a fork's are not (S4b-4), so those
  two do not share. Cannot be known yet: the model's minimum length (on a page not in these accounts); how the
  plan's meter weighs a one-hour write against a five-minute write (Q3 is then at least five numbers a model: fresh,
  two writes, read, output); where Claude Code itself puts breakpoints in a session's or a subagent's request (the
  page's table of layers, lines 1 to 59, not opened; S4a's).
- Size carried: Q4 as the record has it ("5 minutes ... for helpers, forks and workflow agents, after an hour for a
  main conversation") holds on a subscription inside the plan's included usage; past it the main conversation drops
  to five minutes. Q5 is now read, with its conditions (law 2), and still not exercised. Keeping a prefix alive by
  idle reads against letting it lapse and writing it again: reads every t < T_L through an idle time T cost
  (T / t) x r x P; one rewrite costs w x P; so the reads are the cheaper while T < t x w / r [mine]. For
  illustration, t = 4.75 minutes and w / r = 10: about 48 minutes. The ratio w / r on the plan's meter is Q3.
- Group: 6.
- Competes with, depends on: group 9 (b)'s allocation with a cut-off (which prefixes are kept alive): list (d), 4
  and 5. S4b-16 (a model per place) wants the same tokens: list (d), 3. Depends on Q3.
- Opened: `api.md` lines 123 to 176; `prompt-caching.md` lines 60 to 344; `sub-agents.md` lines 316, 1173, 1292 to
  1301; `costs.md` lines 40 to 56.

### S4b-9. Starts shifted so that many do not arrive together; the one interval that follows the cache's life
- From: `ACC-O7b`: O7b-10 (`scheduled-tasks.md` lines 182 to 209).
- In the field: "If every session's tasks ran exactly on schedule, many of them would call the API at the same
  moment, so Claude Code shifts each task's run time" (line 184) [opened]. **Law:** "Unless it runs every five
  minutes, a recurring task starts each run late by up to half the gap to the next run, and by at most 30
  minutes"; a task with equal gaps "runs the same number of minutes late every time"; a one-shot on the hour or
  half hour "runs up to 90 seconds early", and one at any other minute is not shifted (lines 190 to 209) [opened].
  **The exception:** "a task written `*/5 * * * *` isn't delayed. A run exactly five minutes after the last one
  would start after a five-minute prompt cache had expired, so each run starts 15 seconds sooner": "4 minutes 45
  seconds after the previous run" (lines 194 to 200) [opened]. **Sizes:** late by 0 to 5 minutes at a period of
  10, 0 to 15 at 30, 0 to 30 at an hour or more.
- In the kit: two rules. (a) The record's C3 ("arrivals are spread by a random 3 to 10 seconds"): the platform
  does the same to its own clocks, with a spread in proportion to the period. (b) A repeat interval set from the
  cache's life: T_L less a margin.
- Law carried: (a) each of N tasks of one period gets a fixed shift between 0 and the smaller of half the gap and
  30 minutes; N arrivals at one instant become N spread over that span; the price is a mean delay of half the
  span. In the kit: N starts released together are spread over a span, at the same price. (b) the interval is T_L
  less a margin; the platform's margin is 15 seconds in 300, 5 %.
- Condition carried: (a) matters only where arrivals together are refused or slowed; whether the plan refuses a
  burst is not in these pages (S4b-7's table gives requests a minute for API organisations only): cannot be known
  yet. (b) is met wherever a prefix is to be kept alive by reads (S4b-8).
- Size carried: for a prefix on the five-minute life, one read every 285 seconds is 12.6 reads an hour, each
  r x P [mine].
- Group: 5.
- Competes with, depends on: group 2's lap rule, which also sets when a start is released; S4b-8's break-even.
- Opened: `scheduled-tasks.md` lines 176 to 215.

### S4b-10. A standing context set once: what every worker of a project starts with
- From: `ACC-O7c`: O7c-4 (`how-claude-code-works.md` lines 62 to 73), O7c-20 (`claude-projects.md` lines 63 to
  70, 358 to 369), O7c-32 (lines 302 to 314), O7c-34 (lines 339 to 348), O7c-37 (lines 379 to 394), O7c-66
  (`sub-agents.md` lines 668 to 711).
- In the field: a session starts with the directory's files in reach, the git state, CLAUDE.md, auto memory and
  the configured extensions (O7c-4). In a project "Project memory, project instructions, and the project's
  repositories, files, and environment carry context across threads. You set each one once"; instructions are
  "Text sent to each new thread"; of the memory, "Every cloud thread reads the index file `MEMORY.md` when it
  starts and opens the other files when it needs them" (O7c-32). **The price of the root:** of a repository added
  to the project, "Every cloud thread from then on clones it and starts with its `CLAUDE.md` loaded, whether or
  not the task touches it"; the page's rule: "add the one or two repositories nearly every task touches and name
  the others in project instructions ... Cloud threads then start small and pull in the other repositories only
  for the tasks that need them"; the price of pulling in late: "that repository's `CLAUDE.md` wasn't there when
  the thread started" (O7c-34). The environment's set-up script runs "before Claude starts" (O7c-37). What a cloud
  thread does not get from a repository: its hooks, its permission rules, its MCP servers, its `env` (O7c-20).
  **Sizes:** instructions "up to 16,000 characters" (O7c-32); of a memory index, "The first 200 lines or 25KB ...
  whichever comes first" (O7c-4, O7c-66). All [account].
- In the kit: the root of group 6's tree of prefixes, and group 9 (b)'s allocation: what most need is loaded for
  all; what few need is named and fetched on need.
- Law carried: the root's tokens are paid by every worker whether or not its place uses them: after the first
  write, (workers) x r x P_root. An item belongs in the root when (the share f of workers that need it) x (what it
  costs to fetch on need) is more than (its size) x r [mine]. The page's cut-off is in words: "nearly every task".
- Condition carried: met, and better than for the platform's user: after group 1's cut a program knows each
  place's needs before the round, so f is counted per item, not guessed. The late-fetch penalty has a counterpart:
  a margin fetched during the work was not in the worker's start.
- Size carried: 16,000 characters; 200 lines or 25 KB. Nothing else before f is counted on a real job.
- Group: 6. It is also group 9 (b) and group 2, point 1.
- Competes with, depends on: group 2, point 2 (prepare every place, three to five times over): free for what a
  program prepares and nobody reads, not for what stands in a start. S4b-11.
- Opened: account only.

### S4b-11. A name first, the body on use
- From: `ACC-O7c`: O7c-11 (`how-claude-code-works.md` line 140), O7c-12 (lines 142 to 146), O7c-46 (`sub-agents.md`
  line 27), O7c-63 (lines 556 to 613), O7c-70 (lines 869 to 938). `ACC-O7d`: O7d-1 (`api.md` lines 13 to 74),
  O7d-30 (`costs.md` lines 280 to 285), O7d-33 (lines 341 to 345).
- In the field: "MCP tool definitions are deferred by default and loaded on demand via tool search, so only tool
  names and server instructions consume context until Claude uses a specific tool" (O7c-11); "Claude sees skill
  descriptions at session start, but the full content only loads when a skill is used" (O7c-12); a subagent's
  system prompt "only loads when that subagent runs" (O7c-46); a tool a mod registers may be deferred: "Claude sees
  its name but not its description until it searches for it" (O7d-1) [account]. **Law:** text that is always
  loaded is paid "even when you're doing unrelated work"; text loaded on demand is paid from the request that
  opens it (`costs.md` line 345) [opened]. Command-line tools "don't add any per-tool listing" at all (O7d-30). A
  server defined inside one subagent keeps "its tool descriptions" out of the main conversation (O7c-63). **Sizes:**
  "Aim to keep CLAUDE.md under 200 lines" (line 345) [opened]; subagent descriptions over 15,000 tokens together
  raise a warning, and Claude Code "still loads every subagent" (O7c-70). **Against the cache:** with tools
  deferred, "Claude Code keeps the tool list from the conversation's first request for the whole conversation"
  (`prompt-caching.md` line 116) [opened]; skills "inject their instructions as user messages at the point of
  invocation. Nothing earlier in the conversation changes" (line 245) [opened].
- In the kit: group 9 (a): a summary stands for a node and is opened by a rule. The platform's form has two levels
  (a name or description; the body) and its opening rule is the model's own choice.
- Law carried: a closed item costs its description at every request; an opened item costs its body from that
  request on, appended, so that the start before it stays cached. **What has no counterpart on the platform's
  side:** a count of the rule's errors. An item the model did not open when it was needed is recorded nowhere. The
  record's rule has one ("a registered read of something not given is a miss").
- Condition carried: met: opening by appending keeps the shared start (S4b-8, law 7). Broken for a worker of one
  request: it can open nothing; what is open is settled before the request by a program (S4b-12). Cannot be known
  yet: how often the model leaves closed what it needs; for delegation a tool exists that "runs each prompt with
  and without the plugin and scores the results" (O7c-70), not exercised.
- Size carried: 15,000 tokens of descriptions is the platform's own line for too much closed text. Against the
  record's derivation (about 40 summaries for 10,000 symbols) that line would be 375 tokens a summary [mine].
- Group: 9.
- Competes with, depends on: S4b-10 (in the start, for all) and S4b-12 (settled by a program).
- Opened: `costs.md` line 345; `prompt-caching.md` lines 112 to 140, 243 to 245.

### S4b-12. A program between a tool and the window: output cut before it enters, context added by a rule
- From: `ACC-O7d`: O7d-32 (`costs.md` lines 291 to 339), O7d-89 (`events.md` lines 263 to 309).
- In the field: "Custom hooks can preprocess data before Claude sees it. Instead of Claude reading a 10,000-line
  log file to find errors, a hook can grep for `ERROR` and return only matching lines, reducing context from tens
  of thousands of tokens to hundreds"; the example rewrites a test command so that only its last 100 lines come
  back (O7d-32). A hook on the prompt can add `context` that only Claude reads, by a rule on the prompt's text: the
  example adds the current branch only when the prompt mentions a pull request; otherwise the lookup does not run
  (O7d-89). All [account].
- In the kit: group 9 (a)'s opening rule held by a program, at both doors of a request: what is added going in,
  and what a tool's result may bring in.
- Law carried: tokens entering = the filtered result, not the result; and since what enters is re-read at every
  later request of that worker (S4b-1), the saving is (size - filtered size) x (1 + r x requests remaining)
  [mine].
- Condition carried: the filter's own miss: a line the worker needed and did not get. The example keeps the last
  100 lines whatever the rest holds, and gives no rate of miss. Of a text pattern the pages say elsewhere that it
  misses other spellings (O7d-86).
- Size carried: 10,000 lines to "hundreds" of tokens; 100 lines.
- Group: 9.
- Competes with, depends on: S4b-11 (the model opens) for the same door.
- Opened: account only.

### S4b-13. Finding by the language server in place of search and read
- From: `ACC-O7d`: O7d-31 (`costs.md` lines 287 to 289).
- In the field: "A single 'go to definition' call replaces what might otherwise be a grep followed by reading
  multiple candidate files"; installed language servers "report type errors automatically after edits, so Claude
  catches mistakes without running a compiler". Condition: typed languages; the plugin installed. [account]
- In the kit: the locating step done by a program that answers exactly (S1's new group), and a check by a program
  after each edit (group 3, point 2: "a check by a program misses nothing of the kinds of fault it tests").
- Law carried: reads per symbol located: 1 call, against 1 search and k candidate files; k is not given.
- Condition carried: typed code. For dynamic code nothing is said: the record's section 9, question 3.
- Size carried: none in the page.
- Group: new: locating.
- Competes with, depends on: S1's blocks on locating.
- Opened: account only.

### S4b-14. The window summarised when it fills: what the summary loses, what it costs, when it stops
- From: `ACC-O7c`: O7c-9 (`how-claude-code-works.md` lines 115 to 138), O7c-28 (`claude-projects.md` lines 234 to
  241), O7c-82 (`sub-agents.md` lines 1207 to 1247).
- In the field: near the window's limit Claude Code "compacts the conversation into a summary. The summary keeps
  your requests and key code snippets, but detailed instructions from early in the conversation may be lost"; the
  remedy given: "Put persistent rules in CLAUDE.md" (O7c-9). **The stop:** "If a single file or tool output is so
  large that context refills immediately after each summary, Claude Code stops auto-compacting after a few
  attempts and shows an error instead of looping" (O7c-9). In a subagent the window that triggers it is the lowest
  of its own setting (at least 100,000 tokens), the model's window and the environment's value (O7c-82). In a
  project "Threads compact automatically, and the conversation works from recent messages, recent threads, and
  project memory rather than its full history" (O7c-28). All [account]. **Its cost:** "To produce the summary,
  Claude Code sends a separate request. The request repeats your conversation's system prompt, tools, and the
  history being summarized ... While the cache is warm, that request reads your prefix from the cache"; after a
  break longer than the cache's life it "reprocesses that history as uncached input"; afterwards "the next request
  has a new, shorter history that doesn't share a prefix with the old one" (`prompt-caching.md` lines 179 to 186)
  [opened]; "`/clear` costs nothing" (`costs.md` line 396) [opened].
- In the kit: group 8's law of the record ("a record that is too coarse errs in one direction. The slow things
  are lost"). The platform names the same direction for its own summary: what was said early and holds throughout
  is what goes. And group 9 (b)'s admission and thrashing (Denning): the stop after a few attempts.
- Law carried: compaction at a window W costs r x W when warm, about W fresh when cold, plus the summary's output,
  then a write of the shorter history. Ending the worker and starting another from the record costs the new start
  S. Compaction is the dearer wherever r x W + the summary's output is more than S [mine]. What is lost is not
  random: the early, standing instructions.
- Condition carried: a worker of one request never compacts. A chain kept in one hand does.
- Size carried: the floor of a settable window, 100,000 tokens; one logged event at 167,189 tokens (O7c-82). "a
  few attempts": no number.
- Group: 8.
- Competes with, depends on: group 7, point 3 (a pass ends at its best point, before the window fills): list (d),
  6.
- Opened: `prompt-caching.md` lines 177 to 192; `costs.md` line 396.

### S4b-15. A worker's givens are a snapshot taken at its start
- From: `ACC-O7c`: O7c-10 (`how-claude-code-works.md` lines 121 to 130), O7c-38 (`claude-projects.md` lines 396 to
  415), O7c-52 (`sub-agents.md` lines 245 to 252), O7c-79 (lines 1135 to 1137).
- In the field: "Changes to instructions, repositories, and environment in Project settings reach new threads, not
  threads already running" (O7c-38); of an edited definition, "the next delegation uses the updated definition"
  (O7c-52) [account]. The git status in a subagent's start is "a snapshot Claude Code reads from your repository
  when the subagent starts"; the roster of siblings "is a snapshot taken when the subagent starts, so agents named
  later don't appear" (`sub-agents.md` lines 1135 to 1137) [opened]. CLAUDE.md: "Claude Code reads these files at
  session start and holds them in memory" (`prompt-caching.md` line 229) [opened]. The one thing pushed into a
  running worker: "A note that a file Claude edited earlier has since changed on disk" (O7c-10) [account]; in bare
  mode not that either (`headless.md` line 66) [opened].
- In the kit: group 1, kit's side 1 ("a piece all of whose inputs are fixed before it starts") and group 2, point
  5 (preparation closed while a round runs). The platform already runs its instruction side so.
- Law carried: a change made at a time t reaches the workers started after t and no others; a running worker's
  givens are stale by at most its own running time.
- Condition carried: met for instructions, definitions and settings. Broken for the files themselves: a worker
  reads a file when it reads it, not at its start, and two workers in one directory see each other's writes
  (S4b-22). In the kit a place's text given inside the request is a snapshot by construction.
- Size carried: none.
- Group: 2. It is also group 1, point 1.
- Competes with, depends on: the record's section 5, row 3 (work found while working, added at once or held).
- Opened: `sub-agents.md` lines 1124 to 1149; `prompt-caching.md` lines 227 to 231; `headless.md` lines 63 to 67.

### S4b-16. A model by kind of work: per session, per worker, per request, in a fixed order of who decides
- From: `ACC-O7c`: O7c-2 (`how-claude-code-works.md` lines 25 to 31), O7c-28, O7c-47, O7c-56 (`sub-agents.md`
  lines 347 to 364), O7c-57 (lines 366 to 402), O7c-58 (lines 404 to 419). `ACC-O7d`: O7d-29 (`costs.md` lines 276
  to 278), O7d-90 (`events.md` lines 311 to 347). `ACC-O7b`: O7b-22 (`agent-view.md` lines 164 to 174), O7b-41
  (lines 663 to 688).
- In the field: the pages' advice: "Sonnet handles most coding tasks well ... Reserve Opus for complex
  architectural decisions or multi-step reasoning"; for simple subagent tasks, `model: haiku` (O7c-2, O7d-29).
  **Who decides a subagent's model, the first that applies:** the parameter on the call; the definition's `model`;
  an environment variable; the parent's model (O7c-56). A nested subagent defaults to the model of the subagent
  that spawned it; one pair of variables forces one model on "every subagent, teammate, and workflow agent"
  (O7c-57). Where an allowlist blocks a model another is substituted by a three-step rule, with a warning (O7c-58).
  "Each background session can run on a different model" (O7b-41); a project has one model for threads and one
  for its coordinator (O7c-28). **Small-model jobs the platform runs itself:** a row's status text "updates at
  most once every 15 seconds from the session's own recent output without sending a model request", and "a
  Haiku-class model" writes a summary at each turn's end, "one short request" (O7b-22); under a Fable parent the
  built-in searcher runs on Opus (O7c-47). All [account]. **Per request:** a hook on `turn.step` can "send it to a
  different model with `next({ ...e, model })`, or answer without calling the model" (`events.md` line 318)
  [opened]. **Against the cache:** "Each model has its own cache. Switching ... means the next request reads the
  entire conversation history with no cache hits, even though the content is identical" (`prompt-caching.md` line
  79) [opened].
- In the kit: group 6, 1 (b): the least strength that passes each place. The platform offers the assignment at
  three grains.
- Law carried: no law of which model passes which kind of place is in these pages, only the advice quoted. What
  carries is the price of the assignment itself: a change of model inside one conversation rewrites its whole
  window; a model per worker costs nothing extra where the worker starts fresh; a model per request, by hook,
  inside one conversation pays the rewrite at each change [mine, from line 79].
- Condition carried: met for workers that start fresh on their own model. Broken for "send this one request of a
  long conversation to a weaker model" at no loss: the weaker model holds no cache of that conversation.
- Size carried: none for strength. The platform's figures for a watching load: one status text per 15 seconds at no
  tokens, one short request a turn.
- Group: 6.
- Competes with, depends on: S4b-8 (one model for all that share a start): list (d), 3. S4b-17 (effort, the second
  scale of strength).
- Opened: `events.md` lines 311 to 347; `prompt-caching.md` lines 77 to 93.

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

---

## (a) Entries not carried

Thirty-seven entries, in seven groups, each with its reason. Cross-references here are to blocks, not to entries.

1. **The screen and keys of a person at a terminal.** O7b-17, O7b-18, O7b-23, O7b-25, O7b-27, O7b-28, O7b-29,
   O7b-31, O7d-20, O7d-23: the footer's count of waiting sessions; the grouping, order and age of the list; the
   label and colour of a pull request; attaching and detaching; deleting from the list and bringing a past session
   back; filters; the keyboard; choosing a directory by hand; a key that applies the usage page's
   recommendations; a report on past sessions. The kit's quantities hold no person at a terminal. What these
   pages hold of mechanism (state read by a program, restart, a copy per writer, the meters) is carried from the
   entries that state it: S4b-19, S4b-22, S4b-27, S4b-38.
2. **The spelling of commands and options.** O7b-2, O7b-12, O7d-54, O7d-66, O7d-84: the loop command's forms, the
   five cron fields, which commands work in a headless run, a worktree made at a pull request's head, the
   matchers of a hook. Syntax; the laws of timing, of the copy's base and of the hook chain that they serve are
   in S4b-9, S4b-22, S4b-25 and S4b-31. One rule among them is kept here as a note and not as a mechanism: a
   scheduled fire runs only what the model may invoke on its own.
3. **Where settings, credentials and transports come from.** O7b-42, O7b-44, O7b-46, O7b-56, O7c-50, O7d-15,
   O7d-68, O7d-76, O7d-91, O7d-92: the sources of a background session's settings and their order; defaults and
   flags passed through; a gateway withheld; the scopes and priority of definitions; reading and intercepting
   settings from a mod; settings hooks under their old names; a hook that replaces git for other version control;
   the transport of a message by socket or by server. Plumbing of configuration: no law of cost, width, accuracy
   or state. The one fact that bears on this machine is in list (b) (a container and its host cannot message each
   other).
4. **Switches that turn a feature off.** O7b-13, O7c-48, O7c-68: the scheduler, the built-in subagents, one named
   subagent. A switch is not a mechanism.
5. **Access and administration.** O7c-21, O7c-22, O7c-35, O7c-36, O7c-40: plans and GitHub set-up; creating a
   project; upload limits; which threads skip a repository's skills; an organisation's switches. Conditions of
   having the product. The limits' values are in list (b).
6. **Repair by a person.** O7b-55, O7b-57, O7d-82: a stalled supervisor; the operating system's permissions for the
   host process; telling a missing feature from a narrower block. Procedures, not mechanisms.
7. **Money per developer.** O7d-16: averages in dollars across enterprise deployments. The repository reports
   tokens, and the page gives no token figure with them. The values are in list (b) as facts.

## (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| subagents running at once in one session | 20 by default; settable to any positive whole number; ultracode exempt; resumes and `/subtask` forks pass it | `sub-agents.md` lines 1113 to 1118 [opened] |
| total subagents over a session | no limit | `sub-agents.md` line 1122 [opened] |
| layers of subagents below the main conversation | 3 by default; settable; `1` turns nesting off | `sub-agents.md` lines 1088 to 1105 [opened] |
| a fork | cannot spawn a fork; runs on the parent's model | `sub-agents.md` lines 1298, 1303 [opened] |
| fork mode on by default | from v2.1.302 (interactive terminal from v2.1.232) | `sub-agents.md` line 1312 [opened] |
| descriptions of all custom subagents | a warning above 15,000 tokens; all still load | O7c-46, O7c-70 |
| skills preloaded into a subagent | the first 32 names | O7c-65 |
| a subagent's name | at most 256 characters | O7c-54 |
| a subagent's own compaction window | at least 100,000 tokens | `sub-agents.md` line 305 [opened] |
| effort levels | low, medium, high, xhigh, max; by model | `sub-agents.md` line 312 [opened] |
| a memory index loaded at a start | the first 200 lines or 25 KB | O7c-4, O7c-66 |
| CLAUDE.md, the page's aim | under 200 lines | `costs.md` line 345 [opened] |
| project instructions | up to 16,000 characters | O7c-32 |
| project uploads | 1,000 files and 2 GB at a time; one file up to 480 MB; 10 folders | O7c-35 |
| a loop's default prompt file | cut at 25,000 bytes | O7b-5 |
| scheduled tasks in one session | 50; ids of 8 characters | O7b-8 |
| shortest schedule | 1 minute in a session; 1 hour in the cloud | O7b-1 |
| the scheduler's check | every second; fires between turns only | `scheduled-tasks.md` line 178 [opened] |
| a recurring task's life | 30 days (7 before v2.1.330) | `scheduled-tasks.md` line 213 [opened] |
| a self-paced loop's wait | 1 minute to 1 hour; the loop ends after 30 days | O7b-4 |
| shift of a scheduled run | late by up to half the gap, 30 minutes at most; a one-shot on the hour or half hour up to 90 seconds early; every five minutes: 4 m 45 s after the last | `scheduled-tasks.md` lines 190 to 209 [opened] |
| the cache's life | 5 minutes or 1 hour; main conversation 1 hour on a subscription inside included usage, else 5 minutes; everything else 5 minutes; both settable | `prompt-caching.md` lines 271 to 301 [opened] |
| breakpoints on one request | 4 | `api.md` line 153 [opened] |
| what shares a cache | same organisation, model, speed and prefix; in Claude Code in effect one machine and one directory | `prompt-caching.md` lines 315 to 320 [opened] |
| thinking | billed as output; "tens of thousands of tokens per request" by default; cannot be turned off on Opus 5.5, Sonnet 5.5, Haiku 5.5 and Fable | `costs.md` lines 349 to 351 [opened] |
| an agent team in plan mode | about 7 times a standard session's tokens | `costs.md` line 363 [opened] |
| the plan's allowance | a rolling five-hour window and a weekly window; shared by all models and with the chat products; model-family limits beside it | O7d-24; `costs.md` line 235 [opened] |
| at the plan's limit | a thread waits and continues at the reset by default; the work counts against the next window | `claude-projects.md` line 499 [opened] |
| API organisations, recommended rate per user | 200k to 300k tokens a minute (1 to 5 users) down to 10k to 15k (500 and more); 5 to 7 requests a minute down to 0.25 to 0.35 | O7d-25 |
| goal check-ins while idle | at most 3 per goal between prompts | `costs.md` line 393 [opened] |
| the usage page | rows for behaviours at 10 % or more of recent use; windows of 24 hours or 7 days; local history only | `costs.md` lines 63 to 70 [opened] |
| last-known plan reading | shown if loaded within 60 minutes; the endpoint is rate limited | O7d-21 |
| the session cost figure | list price times tokens, computed locally; times 1.1 for data-residency responses; counts toward the spend cap | `costs.md` lines 25, 38 [opened] |
| dollars per developer (enterprise deployments) | about 13 a day on average, 150 to 250 a month, under 30 a day for 90 % | O7d-16 |
| a row's status text | at most once every 15 seconds, no request; a summary by a small model at each turn's end | O7b-22 |
| an idle session's process | stopped after about an hour unattached; the conversation stays on disk | `agent-view.md` line 852 [opened] |
| sessions without a supervisor | stop after about a minute (macOS, Linux) | `agent-view.md` line 855 [opened] |
| after a shutdown | failed if last progress within 48 hours, stopped if older | O7b-52 |
| a shell job's output | in memory only; gone about 5 minutes after exit | O7b-37 |
| moving a session to the background | waits about 10 seconds for a running tool | O7b-26 |
| transcripts kept | 30 days by default | O7c-81 |
| a headless run's wait for background work | 10 minutes of idle waiting, then partial results dropped; a monitor's watch 5 minutes | `headless.md` lines 79 to 85 [opened] |
| a headless run, other limits | piped input 10 MB; MCP wait 30 seconds; stream drain 30 seconds; exit code 143 on a terminate signal | O7d-45, O7d-51, O7d-47, O7d-43 |
| bare mode | no subscription login: an API key or a helper | `headless.md` lines 43, 49 [opened] |
| headless runs with no mode set | start in Manual mode from v2.1.302 | O7d-52 |
| a mod's calls | a process 30 seconds by default; 5 redirects; a wasm file up to 64 MiB | `api.md` lines 426 to 433 [opened] |
| messages between sessions | about a million characters; 50 queued; 100 held; a default hold lapses after 5 minutes; an idle-notice subscription after 12 hours; an inbox line within 30 seconds | O7d-78, O7d-79, O7d-80; `cross-session-messaging.md` line 100 [opened] |
| a container and its host | sessions cannot message each other; nor WSL 2 and native Windows on one computer | O7d-76 |
| a new worktree's base | the remote default branch, fetched if older than 24 hours with a 5-second cap; or the local head | O7d-65 |
| a thread on the user's own computer | needs v2.1.302; does not load the project's memory files | O7c-31 |
| a project's thread | marked resolved by itself after a week without activity | O7c-26 |
| Projects | not in the terminal program, the editor extensions or the cloud providers | O7c-43 |

## (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

| # | `TRANSFER.md` | what these accounts say | block |
|---|---|---|---|
| 1 | line 203 (Q1): "20 helpers per session by default, settable ... read in the documentation ..., not exercised" | Confirmed as read. Sharpened: at the limit the spawn fails and "the error tells Claude not to retry"; resumes and `/subtask` forks pass the limit; ultracode is exempt; depth is 3 layers; no limit on the total. The 16 for workflow agents is not in these accounts. | S4b-7 |
| 2 | line 204 (Q2): the meter is "not a published size" | Still not published here. Sharpened in structure: two windows (rolling five-hour, weekly), shared by all models and with the chat products; model-family limits beside them; at the limit the default is to wait and continue into the next window. | S4b-7 |
| 3 | line 205 (Q3) and lines 746 to 748: "If a cached read weighs nothing on the meter ... if it weighs like a fresh token" | Both ends are excluded by the pages' wording: a cached read "still draws usage for the whole conversation" (in the section on plan limits), at a rate "below the standard input rate". The ratio on the plan's meter is still not given. The write has two rates: the one-hour life "charges a higher rate for cache writes". | S4b-1, S4b-8 |
| 4 | line 206 (Q4), and lines 385, 724: "lapses after 5 minutes ... for helpers, forks and workflow agents, after an hour for a main conversation; one machine, one directory" | The hour holds "only on a Claude subscription within your plan's included usage"; past it the main conversation drops to five minutes. Both buckets are settable to one hour; a `-p` run is in the main bucket. "One machine, one directory" is an effect of what Claude Code puts in the prompt; the API's rule is model, speed and prefix. | S4b-8 |
| 5 | line 207 (Q5): "assumed yes" | Now read, with conditions: yes for a fork against its parent, for parallel sessions in one directory, for a mod's calls that share a static start; no for a fresh subagent against its parent. Not exercised. | S4b-3, S4b-4, S4b-8 |
| 6 | line 208 (Q6): 13 on Fable, 32 to 39 on Opus | The page's own example of a session's counters gives 18.4 by the same ratio. An example, not a measurement. | S4b-1 |
| 7 | line 216 (Q14): "not known here. Nothing was looked up" | A single request with no session around it exists: a bare completion sent by a mod, on the session's credentials. No slower, cheaper class is named in these pages. A bare headless run does not use the subscription login. | S4b-2, S4b-5 |
| 8 | lines 230 to 238 (R3): "the count of sessions (Q1) never binds first" | Agrees: "running ten agents in parallel uses quota roughly ten times as fast as running one". | S4b-7 |
| 9 | lines 316 to 317: "a worker of one request reading a cached prefix of 20 K and writing 2 K in half a minute" | Output includes thinking, by default up to "tens of thousands of tokens per request", not switchable off on the current models; set by effort. | S4b-17 |
| 10 | lines 388 to 389 and 557 to 562: the excess costs nothing extra if the prefix is shared | Sharing has conditions the record does not list: one model, one speed, one set of tool definitions, and for sessions one directory. A fork shares with its parent; a fresh subagent does not. | S4b-3, S4b-8 |
| 11 | lines 716 to 729 (group 6, 1 (a) and 1 (b)): the tree of prefixes; the cascade by model strength | At most four breakpoints on a request; a read through a prefix keeps it alive. The two cascades cross: "Each model has its own cache", so text shared across k models is written k times. "Each strength has its supply of tokens in a window" is confirmed in structure by the model-family limits. | S4b-8, S4b-16, S4b-7 |
| 12 | lines 654 to 656 (group 5, point 4): "a hard limit read with delay" | The delay has a documented bound for the stored reading, 60 minutes, and the endpoint is rate limited; a program inside a session can read the plan's limits. | S4b-38, S4b-26 |
| 13 | lines 994 to 995 (group 10, point 2): "Talk between running workers does not carry" | The rule of delivery gives the mechanism: a message is read between tool calls, and an idle receiver pays a whole turn for it. | S4b-24 |
| 14 | lines 1232 to 1233 (A9: waiting is by event) | The platform's events and their reach: a subagent's end, a session going idle (same machine, main conversation), a script's output line, a message; none for the meter. | S4b-25 |
| 15 | lines 1094 to 1096 (K4: waits the harness imposes) | More such waits: a scheduled prompt fires between turns; shifts of up to 30 minutes; a prompt submitted by a program waits for idle; about 10 seconds to move a session; 10 minutes at a headless run's end. | S4b-9, S4b-25; list (b) |
| 16 | lines 1317 to 1324 (section 6, items 3, 4 and 6) | Item 3's "read the product's pages first" is done for these pages. Item 4: the outside process's commands are `claude --bg` and `claude -p`. Item 6: a program can read the plan's limits; how late the reading is has one documented figure. | S4b-5, S4b-27, S4b-38 |
| 17 | line 863 (group 8, point 3) and lines 848 to 850 (K7) | The platform's own table of what a hand-over carries, restarts and loses. | S4b-20 |
| 18 | lines 999 to 1000 (v2's "never two writers on one text") | The platform's copy per writer is checked by path and command text; "None of them tracks which files a shell command writes". By default the copy starts from the remote default branch, not from the parent's head. | S4b-22 |
| 19 | lines 1159 to 1160 (C3: a holder silent for 300 seconds is taken as dead) | The platform's figure for sessions without a supervisor is about a minute; an idle process is stopped after about an hour. | S4b-19, S4b-21 |
| 20 | lines 856 to 859 (group 8, point 1: a record too coarse loses the slow things) | The platform states the same direction for its own summary: "detailed instructions from early in the conversation may be lost". | S4b-14 |

## (d) New places where two mechanisms compete

Each: the place; the mechanisms; what would settle it. Nothing is settled here.

1. **What a worker is.** A bare completion (S4b-2), a fork (S4b-3), a fresh subagent (S4b-4), a headless run
   (S4b-5), a whole session (S4b-6). Settled by: tokens by kind per landed place for each form on the same places,
   read per request (S4b-38); and whether the place has to read while it is written.
2. **The shared start.** The parent's conversation (a fork) or a text a program made, with breakpoints (a bare
   completion). Settled by: the parent's window against the chosen text; whether variants are wanted independent
   (group 4, point 3).
3. **One model for all that share a start, or a model per place.** S4b-8 against S4b-16 and group 6, 1 (b).
   Settled by: the write weight (Q3) times the shared text times the number of models, against the strong-model
   tokens saved; Q8 per model.
4. **Keep a prefix alive by idle reads, or let it lapse and write it again.** S4b-8 and S4b-9; it sharpens the
   record's row 2. Settled by: w / r on the plan's meter; the spread of idle gaps per prefix.
5. **The five-minute life or the one-hour life for workers' prefixes.** S4b-8. Settled by: the two write weights
   (Q3); the same spread of gaps; whether the plan is inside its included usage.
6. **At a full window: compact, or end the worker and start another from the record.** S4b-14 against group 7,
   point 3, and group 8. Settled by: r x W plus the summary against S; faults after each.
7. **Revive an idle worker, or start a fresh one.** S4b-19. Settled by: the old window against S; whether the
   idle time passed T_L.
8. **Wait by event, or by clock.** S4b-25. Settled by: whether an event exists for the awaited thing; W.
9. **The centre: a model's conversation, a program inside the session, a program outside.** S4b-28, S4b-26,
   S4b-27. The record sets the first against "one program". New is inside against outside: inside has the model
   call, the clock and the meter, and runs only where mods run and inside a hook's limits; outside starts only
   whole sessions and reads state by polling. Settled by: the limits on the reference page (not read); the rate
   at which bare completions are accepted.
10. **Where a rule sits.** Words to the model, a tool list, a hook, a hook with a handler; before the action or
    after it (S4b-31, S4b-32). Settled by: a planted failure of each guard.
11. **A copy's base.** The remote default branch (one base for all) or the local head (the spanning piece
    included) (S4b-22). Settled by: where the spanning piece is landed before the round.
12. **Isolation by checked text, or no write by the worker at all.** The platform's worktree against v2's
    proposals applied by a program (S4b-22). Settled by: the share of writes that escape the four checks (a planted
    `cp`), against the cost of applying proposals.
13. **At the limit.** Wait and continue into the next window (the platform's default, S4b-7) or give up in order
    before the limit (group 5, point 6). Settled by: the owner's rule on waiting at a limit, which is in the
    repository's own instructions, and the reading error of S4b-38.
14. **A missing permission.** Wait for an answer, deny and go on, or check before the start (S4b-34; group 8,
    point 4). Settled by: the share of starts that meet one.
15. **What comes back.** A summary by the worker, a schema checked by a program, the whole stream (S4b-37).
    Settled by: faults found later per form of return; the tokens each adds to the reader's window.
16. **One piece first, or the whole width at once.** S4b-29 against group 2's closed round. Settled by: the share
    of failures that are common to workers on one start (Q9).

## (e) What would have to be measured, cheapest first

Nothing here was tried. Each needs the owner's word before it is tried.

1. **Read off, no run:** the usage page of sessions already open: the four kinds per model and the cache line. A
   figure of Q6 for each such session.
2. **One request:** `claude -p "hello" --output-format json`, the page's own test (`prompt-caching.md` line 305):
   which life the main bucket gets on this plan.
3. **Read, not run:** the reference page for mods (the default of `maxTokens`, a hook's time limit, sizes) and
   the API's pages for the minimum cacheable length and for the cached and the two write rates. None is in these
   accounts.
4. **The instrument:** one mod whose hook on each request writes the four counts, the model and the agent id to a
   file. After it every later run is measured at no further cost.
5. **Q5:** two bare completions with one static start above the minimum length and a breakpoint, seconds apart:
   does the second read? Then from a second session in the same directory, in another directory, on another model:
   where sharing stops.
6. The minimum cacheable length: one call under it, one over.
7. **Q3:** with 4 in place, runs of bare completions each almost all of one kind (reads; writes, by a new start
   each call; output), the plan's reading taken before and after, nothing else running.
8. Thinking tokens and elapsed time of a place-sized request at each effort level on each model (Q13; S4b-17).
9. Two fresh subagents of one definition, seconds apart: the second's first-request read (S4b-4).
10. A fork from a parent of known window: its first request's read; again after the fork has idled six minutes
    while the parent kept working (S4b-3).
11. How stale the plan's reading is: the program's reading against the tokens summed by 4 through a steady run.
12. More than 20 at once: the refusals; whether bare completions count against the 20 (Q1).
13. The tokens of each part of a fresh subagent's start in this repository, with and without `omitClaudeMd`.
14. Compaction against a restart from the record at one window size: tokens first, faults later.
15. The share of failures common to workers on one start (Q9), from any round's records.
16. Whether a burst of starts is refused or slowed on the plan (S4b-9).
