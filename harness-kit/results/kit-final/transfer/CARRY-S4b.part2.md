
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
