
---

## Part 5. The five lists

## (a) Entries not carried

Fifteen entries, in five groups, each with its reason. Every other entry of the three accounts, and all fifteen
items O7a-T1 to O7a-T15, are in the "From" line of at least one mechanism above.

1. **Drawing in the application's interface** (8): P43-29, P43-30, P43-32, P43-33, P43-34, P43-35, P43-51, P43-56.
   How an extension draws panes, themes and trees of elements, takes keys, fits a drawing to its place, and how a
   drawing is tested. No quantity or part of the kit's side is touched. The two entries of those pages that bear on
   telling the owner (P43-31, P43-36) are carried in S4a-43.
2. **Display only** (2): O7a-25 (escape sequences the host writes for a hook: titles, bells, desktop notices),
   O7a-36 (text replaced on the screen as it streams; "Claude never sees the replacement"). Nothing a worker reads
   or does changes.
3. **Marketplaces and accounts** (3): P42-54 (a plugin that is only a list of dependencies), P42-60 (the
   dependencies of a plugin synced from an account), P42-71 (a marketplace's entry against a plugin's own
   manifest). How a catalog or an account delivers a unit; the rules of the unit itself are carried in S4a-41 and
   S4a-42.
4. **A detail inside the mods API** (1): P43-49 (a namespace one mod adds runs in its caller's context, with a
   10-second limit). Nothing in the kit's side as the record describes it calls another extension's namespace.
5. **An event the kit's work does not raise** (1): O7a-67 (a directory added to a session by command: a hook runs
   in the background after the fact and decides nothing).

**Not in this group's texts at all** (named by these pages, not opened by me; some belong to group S4b): the pages
on workflows, on subagents, on prompt caching (the minimum prefix length, the lifetimes), on headless runs and
permission hosts, on the precedence among rules, hooks and mods, on the built-in guard (the mods admin page), on
the Agent SDK's callback hooks, on the token and cost counters, on Code Mode, and the settings reference.

## (b) Plain facts and limits that are not mechanisms

All read, none exercised. H = `hooks.md`; the other files are in the folder E of the head.

| fact | value | place |
|---|---|---|
| hook events; of them stoppable by exit code 2 | 34; 17 | H:33-66, 1038-1071 (rows counted by program) |
| events by handler kinds | 12 take all five; 1 takes four; 19 take command, http, mcp_tool; Setup command only; SessionStart command and mcp_tool | H:4080-4119 |
| default timeout of a command, http or mcp_tool hook | 600 s; 30 s before a prompt and around a model switch; 10 s on MessageDisplay | H:427 |
| default timeout of a prompt hook; of an agent hook | 30 s; 60 s (the guide adds "or 30 on `UserPromptSubmit`"; the reference does not) | H:427, 4159, 4237; `hooks-guide.md`:957-958 |
| all SessionEnd hooks together | 1.5 s; raised to the longest per-hook timeout in settings, at most 60 s | H:3789-3791 |
| prompt or agent hooks running at once on one event | 12, the rest wait | H:411 |
| turns of an agent hook's subagent | up to 50 | H:4230 |
| refusals of a finish in a row before the host overrides | 8, counted anew after each tool call; `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP` raises it | H:2945; `hooks-guide.md`:1024 [account] |
| times a subagent is told its hand-back was refused | up to 3 | H:2144 |
| text a hook puts before the model | 10,000 characters a string; over it a file path and the first 2,000; no setting raises it | H:1098-1102 |
| a hook's note to the auto-mode classifier | 2,000 characters a tool call, shared by all hooks | H:2460 [account] |
| frontmatter hooks of one source of skills in a session | 1,024 hooks; 16,384 matcher characters | H:716 [account] |
| a non-async hook whose child keeps its output open | up to 10 s more | H:919 |
| hooks on a result after the turn was ended | 10 s | H:2365-2369 [account] |
| a late PostModelSwitch output | waits 5 s, then goes with the request after | H:3755 |
| files listed for a shell command | 200 paths; diffs of 5 files | H:1934-1935 [account] |
| entries of work in flight given to a finish hook | each text cut at 1,000 characters | H:2958-2972 [account] |
| questions in one AskUserQuestion call | 1 to 4 | H:2066 [account] |
| a deferred session kept on disk | `cleanupPeriodDays`, 30 days by default; no limit on resumes | H:2215 |
| a cache entry's life | 5 minutes after its last use; 1 hour with `subagentPromptCacheTtl` = `1h`; a main conversation reports `"5m"` or `"1h"` | `plugins_mods_api.md`:156; H:3645 |
| cache breakpoints in one request | 4 | `plugins_mods_api.md`:157 |
| the page's case of a resume or a model switch | 182,340 tokens sent again after 90 minutes (the page prices the write in dollars; this repository reports tokens) | H:1343-1346, 3661-3664 |
| `$.model.complete` output | 1,024 tokens by default; up to 64,000 or the model's limit | `plugins_mods_reference.md`:192 |
| a mod hook's own time for one event; a catch handler | 10 s (50 ms for `prompt.edit`); 1 s | :185-187 |
| a process a mod runs | 30 s by default, 10 minutes at most; 4 MiB each of stdout and stderr | :190-191 |
| a file read or written by a mod; an HTTP body; the store | 4 MiB; 4 MiB, 30 s, 5 redirects; 4 MiB of JSON in all | :193-197, 213 |
| transcript entries a mod can read | the newest 4,096 | :214 |
| a drop or deny reason | 4,096 characters | :198 |
| redraws; a toast; placed rows | 10 a second, 30 in the terminal; 4 s; 500 a mod | :216, 222, 224 |
| names of commands, tools, subagent types | letters, digits, `_`, `-`, up to 64 characters | :229 |
| one off-line test | 5 s unless set | :230 |
| the platform's notices to a waiting person | a permission prompt after about 6 s; idle after about 60 s; sleep over about 30 minutes; a reset more than 24 hours away | `hooks-guide.md`:184-196 [account] |
| the always-loaded instruction file | "under 200 lines" | `features-overview.md`:110 [account] |
| a language server's messages; an unanswered request | headers 64 KiB, bodies 32 MiB; fails after 60 s | `plugins_components.md`:457; `plugins_manifest-reference.md`:339 [account] |
| cached files of a removed plugin | kept 14 days | `plugins_security.md`:112 [account] |
| version floors the mechanisms above lean on | mods v2.1.287; blocks for cache breakpoints v2.1.292; `onFailure` v2.1.295 (v2.1.328 for mcp_tool); `Hooks:` duration lines v2.1.296; a mod's prompts refused at the turn cap v2.1.299, subagent turns counted v2.1.304; the model-switch events and the resume cost fields v2.1.251; `SubagentHandback` v2.1.271; `breakPromptCache` v2.1.321; `PreSkillShellCommand` v2.1.332 | at the entries named in the mechanisms |

## (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

Line numbers are those of `research-tree/build/units/kit-redo/TRANSFER.md`. Nothing here was exercised: a sharpening
is a statement of the documentation where the record had an assumption or a blank.

1. **Q4, line 206** ("lapses after 5 minutes without a hit for helpers, forks and workflow agents, after an hour for
   a main conversation"). Sharpened and in part contradicted: the page gives "five minutes after its last use", and
   one hour by the user's setting `subagentPromptCacheTtl`, which "comes from the user's Claude Code settings, not
   from the call"; a main conversation's lifetime is reported as "`"5m"` or `"1h"`", so it is not always an hour
   (S4a-3). Added: four breakpoints a request; a minimum length below which nothing is cached and no error
   returns; one cache per model.
2. **Q5, line 207** ("whether a request can read a cached prefix that another request wrote: assumed yes"). The
   page states it for a mod's own requests ("the first call writes tokens and later calls within the TTL read
   them") and for a fork, and gives the check (the two usage fields) and four ways it fails without an error
   (S4a-3, S4a-2). Still read and not exercised.
3. **Q14, line 216, and section 6, item 3, lines 1317 to 1319** ("whether work can be sent as single requests with
   no session around them ... not known here"). Sharpened: from inside a session a program can send single requests
   with a model of its choice, no tools and none of the session's text (S4a-1); "no session around them" and the
   rate stay open; a cheaper class of request is not mentioned in these pages.
4. **Section 6, item 6, line 1324** ("How late the meter's reading is and whether a program can read it"). The page
   lists a call that "returns context window use and plan limits" (S4a-7): by the documentation a program inside a
   session can read them. How late, and in what unit, is not in these pages.
5. **Q6 and Q7, lines 208 and 209** ("count per message id on coding workers"). The platform hands a program the
   four token counts and the model of every request, subagents' included (S4a-7). And a trap for Q7: the Agent
   tool's `totalTokens` "isn't a total across the whole run".
6. **R1, lines 220 to 223** ("A worker of one request spends its prefix, its place and its output, once"). Sharpened:
   for the request of S4a-1 the prefix holds nothing the kit did not put there (no instruction files, no tools, no
   names of skills); a session-kind worker carries all of those on "Every request" (S4a-4).
7. **Group 6, point 1a, lines 716 to 724** (the tree of prefixes; "the match must be exact ... and it lapses in five
   minutes"). Added: the system text comes before the prompt in the prefix; one request marks at most four cached
   levels; a changed system-prompt section, tool description or tool list in mid-conversation restarts the cache;
   a hook that changes the start of another's prompt removes its breakpoints (S4a-3).
8. **Group 6, point 1b, lines 725 to 729** (the cascade of model strength). Not contradicted, but set against point
   1a: the cache belongs to the model, so a place sent to a weaker model reads nothing of a prefix a stronger one
   wrote (S4a-5; list (d), 1). The platform's places to set the model are named there.
9. **Group 3, "What it would change in v2", lines 496 to 499, and section 5, row 10, line 1301** (a look by a model:
   "never a gate" against "a layer"). The platform has the gate form built in, in two kinds, with limits (30 and 60
   seconds, 50 turns, 12 at once) and with the direction of its failure (open) (S4a-29). No miss share is given.
10. **Group 3, point 4, lines 477 to 483, and section 5, row 4, line 1295** (few tries, then discard). The
    platform's one bound on its own loop counts refusals with no tool call between them and starts again at each
    tool call; it does not bound tries at a check (S4a-30).
11. **Group 3, point 6, lines 486 to 487** ("A layer that has not fired is taken as dead until tested"). Sharpened
    with the direction: by default a gate that fails to decide lets the action through, on several routes without
    any report; at the four finishing events that cannot be changed (S4a-25).
12. **Group 3, point 2, lines 466 to 471** ("its m is its cover of the kinds"). The documentation lists the routes
    round each kind of gate (S4a-24): a gate's cover on this platform can be written down before it is measured.
13. **Group 5, point 1, lines 645 to 649** (one dispatcher program holds at any width). Supported in the platform's
    terms: a script decides what runs next in a workflow, and a mod's timer runs between turns at no tokens
    (S4a-9, S4a-32). Added: after a person's stop such a program's starts are refused and not queued (S4a-33).
14. **Group 5, point 4, lines 655 to 656** (the back-off from the window as "a hard limit read with delay"). The
    platform's own caps for a run are in turns and in money, not in tokens or meter points; the plan's limit is
    signalled after it is crossed (S4a-6).
15. **Section 4.5, lines 1230 to 1233** (A9: "waiting is by event"). The platform's forms of it are named: a
    monitor's output, a background hook that wakes the model on exit code 2, a prompt submitted when the session is
    idle (S4a-32).
16. **Group 8, point 1, lines 853 to 859** (the record must be sufficient). Added: the platform's own compaction is
    a hand-over through a model-written summary that "can lose important details", that a program can steer
    beforehand and read afterwards (S4a-13); and each store of the platform has a stated end (S4a-11).
17. **Group 9 (a), lines 897 to 902, and group 1, lines 325 to 326** ("a registered read of something not given is a
    miss"; "a registered read across a border"). The platform registers reads made with its read and search tools;
    reads by `@` and by shell command are not seen, so a count of misses is a lower bound unless those routes are
    closed (S4a-16).
18. **Group 10, point 2, lines 994 to 995** ("Talk between running workers does not carry"). Supported from the
    platform's side: a message is "delivered" when queued, and the sender's name is not verified (S4a-19).
19. **Group 5, point 6, lines 661 to 663** (never given up: "the rule that no worker writes the user's files").
    Sharpened: a gate on the edit tools does not see shell writes; the permission rules and the sandbox do not
    cover the kit's own programs; a project-level gate stands inside every installed mod (S4a-24, S4a-39, S4a-26).
20. **Q1, line 203** (helpers and workflow agents at once). Nothing in these accounts gives or changes those
    numbers; the page on workflows is not among this group's texts (S4a-9).

## (d) New places where two mechanisms compete

Each: the place; the mechanisms, with where each holds; what would settle it. Nothing is settled here.

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | which model a place goes to under a shared prefix | every place of an area on the model that wrote the prefix (the tree of prefixes; the cache is per model: S4a-3) | each place on the weakest model that passes it (the cascade: S4a-5; group 6, point 1b) | r and w per model (Q3); the share of places each model passes (Q8); the places per prefix |
| 2 | the form of a worker for one place | one request with no tools on a prefix the kit wrote (S4a-1): pays once, cannot read what it lacks | a subagent (S4a-8): can read, pays the always-loaded set and its window at each of n requests | the share of places whose needed text a program can list beforehand (misses counted: S4a-16); Q6 and Q7 for both |
| 3 | a look that gates | a program only (a command hook) | a model: the single call or the subagent with tools (S4a-29) | its measured miss share on planted faults of a kind no program covers (the record's row 10), and the time each adds per gated action |
| 4 | a gate that cannot decide | lets the action through (the platform's default; the work goes on with a broken gate) | stops the action (`onFailure`, a catch handler); not available at the four finishing events | how often each gate fails to decide (the debug log's endings) times what a missed refusal costs, against what a stopped pipeline costs |
| 5 | a place that fails at its worker's finish | back to the same worker with the reason, in the same window (the platform's built-in loop: S4a-30) | discard and make again from the work (group 3, point 4) | the record's row 4; here added: the platform bounds only refusals with no tool call between |
| 6 | how "no worker writes the user's files" is held | the write call answered by a program, the arguments taken as the proposal (S4a-28) | a copy of the tree per worker, merged afterwards (S4a-18) | and a third: writes refused before they run (S4a-20). Settled by the cover of shell writes (the copy covers them; the other two cover only the tools they match), the cost of a copy per worker, and what a worker does after being told a write happened that did not |
| 7 | where text a worker needs is put | into the cached start (paid at r from then on; changing it restarts the cache) | injected by a program at an event (S4a-14: fresh once, then re-read; 10,000 characters at most; the start untouched) | r and w (Q3); how often the text changes; its length against the cap |
| 8 | what a worker learns of its neighbour | the neighbour's side as fixed text before the work (group 1; S4a-14) | a message while both run (S4a-19: delivered means queued) | the record's finding stands; the platform adds that a program can count messages sent, queued and consumed |
| 9 | how a session waits | it is woken when the thing has happened (a monitor, a waking hook, a timer and a submitted prompt: S4a-32) | it looks again by itself at intervals | turns per wait times the window re-read at each (R1), against the forms' conditions (no monitor in a headless run; timers end with a reload) |
| 10 | the carrier of the kit's programs | settings hooks: a process per event, in every host, with `onFailure` (S4a-22) | functions in the host: no process per event, state in memory, model requests and timers, but skipped past 10 s and outranked or switched off by settings (S4a-38, S4a-40) | time per gated action from the debug log; which hosts the kit's workers run in; which abilities (S4a-1, S4a-5, S4a-28) the design uses |
| 11 | a worker whose window fills | it is ended before its auto-compact window and a fresh one takes over from the record (group 7, point 3) | it runs on through compactions steered by a program (S4a-13) | faults per place before and after a compaction, against the cost of a fresh worker's start (the write of its prefix) |

## (e) What would have to be measured, cheapest first

None was tried. Each needs the owner's word.

1. **The running version** against the floors of list (b). One command, no tokens. Until it is known every
   mechanism with a floor is conditional.
2. **Whether a second single request reads what the first wrote** (Q5 for S4a-1): two `$.model.complete` calls with
   one static block marked for the cache, the usage fields read; again after more than five idle minutes (Q4);
   again with the model changed (the per-model cache of list (d), 1). A few tens of thousands of tokens.
3. **How each kind of token weighs on the meter** (Q3): the same calls in runs of one kind each, with the plan's
   limits read by `$.session.usage()` before and after; this also shows whether a program can read the meter and
   how late its reading is.
4. **How many single requests run at once and in a minute before one is refused** (Q14, Q1).
5. **Tokens by kind per request of one ordinary coding worker** (Q6, Q7): a `turn.step` handler that only logs. No
   tokens beyond the job. The first request's input is the always-loaded set of S4a-4.
6. **How this repository's own gates end and how long they take**: the `Hooks:` lines of a debug run: time per
   gated action, and the count of `failed to start`, `timed out`, `cancelled` (how often a gate here is open).
7. **Each gate's cover, by planted actions**: a shell write to a guarded file, a file named with `@`, a PowerShell
   command, a missing script, a hook made to time out; count what passes (Q10 by kind; S4a-24, S4a-25).
8. **A look by a model on planted faults**: the miss share and the time of the single-call form and of the form
   with tools (Q10; list (d), 3).
9. **Reads a worker made against the text it was given** (the record's measurement 14): from the tool events,
   with the shell and `@` routes counted or closed (S4a-16).
10. **Tokens saved and faults added by cutting tool results** before the model reads them (S4a-15).
11. **Single requests against a subagent on the same places**, tokens by kind and faults per place (the record's
    measurement 13, with list (d), 2).
12. **What a copy of the tree costs to make and remove here**, and how many pile up in a job (S4a-18).

## What this file rests on

- **Opened by me:** `hooks.md` lines 3417 to 4452 whole (no reader had read them), and lines 401 to 447, 904 to 999,
  1088 to 1206, 1287 to 1348, 2033 to 2062, 2137 to 2236, 2531 to 2586; `plugins_mods_api.md` 80 to 190 and 353 to
  444; `plugins_mods_reference.md` 45 to 100 and 179 to 230; `plugins_mods_events.md` 108 to 155, 311 to 347 and 433 to
  494; `hooks-guide.md` 948 to 963; `features-overview.md` 144 to 233; `plugins_components.md` 145 to 166;
  `plugins_mods_interface.md` 1249 to 1266 and 1372 to 1393; and the rows of three tables counted by program. Each
  "Opened" line says which of these a mechanism leans on.
- **On the accounts only:** everything marked [account], among it S4a-16, S4a-31, S4a-33, S4a-36, S4a-40, S4a-41 and
  S4a-42 whole. No entry of the three accounts marks a law or size as doubtful; the two places where the accounts
  or the pages disagree were opened and are in the head of this file.
- **Read, not exercised:** every statement about the platform. A page of documentation can be behind or ahead of
  the program that runs here.
- **One head**, of the same model as the readers of the accounts.
