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
