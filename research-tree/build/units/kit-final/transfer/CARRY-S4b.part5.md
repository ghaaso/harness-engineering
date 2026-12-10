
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
