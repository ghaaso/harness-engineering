# Account O7b: AI agent systems as built (kit final design, step 2)

Reader O7b (Opus), 10 December 2026, under `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`. Each text read whole,
first line to last, by line ranges of the file itself (both are Markdown; the Markdown file is the plain copy). In the
texts' own terms; no judgment, no design. The field's existing account `kit-redo/FIELD-KIT-agents.md` holds no entry
for either page (searched for `agent-view`, `scheduled-tasks`, `agent view`, `scheduled task`, `/loop`, `cron`, `B15`:
no match), so every entry below is new.

| id | key | lines in the plain copy | lines read | entries written |
| :- | :- | :- | :- | :- |
| X-296 | B15 (scheduled-tasks.md) | 254 | 1-254 | 15 (O7b-1 to O7b-15) |
| X-289 | B15 (agent-view.md) | 1145 | 1-1145 | 44 (O7b-16 to O7b-59) |

Line numbers are those of `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\B\cc-docs\<file>`.
"v2.1.n" figures are Claude Code version floors as the page states them.

---

# X-296. Claude Code docs: "Run prompts on a schedule" (scheduled-tasks.md)

## O7b-1. Three places a scheduled prompt can run: cloud, Desktop, /loop (X-296, B15 scheduled-tasks.md)
- What it is: Claude Code offers "three ways to schedule recurring or one-off work"; they differ in where the run
  happens, whether the machine and an open session must be up, and what the run can reach. Session-scoped tasks
  (`/loop`) live inside one session; "For scheduling that survives independently of any session" the page names cloud
  scheduled tasks (routines), Desktop scheduled tasks, or GitHub Actions (l.18).
- Law: comparison table (l.24-34): Cloud runs on "Cloud, Anthropic-managed by default", needs no machine and no open
  session, persists across restarts, has no access to local files ("fresh clone"), MCP "Connectors configured per
  task", permission prompts "Auto mode by default". Desktop runs on "Your machine", needs the machine on, no open
  session, persists, has local files, MCP from "Config files and connectors", permission prompts "Configurable per
  task". `/loop` runs on "Your machine", needs machine on and open session, persistence "Restored on `--resume`, with
  exceptions", local files yes, MCP "Inherits from session", permission prompts "Inherits from session". All three:
  customizable schedule. Tip (l.38): cloud "for work that should run reliably without your machine", Desktop "when you
  need access to local files and tools", `/loop` "for quick polling during a session".
- Sizes: minimum interval: Cloud 1 hour; Desktop "1 minute when Claude sets it, 1 hour in the forms"; `/loop` 1 minute
  (l.34).
- Conditions: event-driven reaction instead of polling is covered by "Channels" ("Your CI can push the failure into
  the session directly"); work "turn after turn toward a condition rather than on an interval" is covered by `/goal`
  (l.15-16).
- Cannot do: session-scoped tasks do not survive independently of a session (l.18); the cloud form has no local files
  (l.30).
- Depends on: O7b-14 (the limits of session scope).
- Place: intro and "Compare scheduling options", l.5-38.

## O7b-2. /loop: interval and prompt decide the loop's mode (X-296, B15 scheduled-tasks.md)
- What it is: `/loop` is a "bundled skill"; "Both the interval and the prompt are optional, and what you provide
  determines how the loop behaves" (l.42). A skill can be the prompt (`/loop 20m /review-pr 1234`) and is re-run each
  iteration.
- Law: table l.44-48: interval and prompt -> "Your prompt runs on a fixed schedule"; prompt only -> "Your prompt runs
  at an interval Claude chooses each iteration"; interval only, or nothing -> "The built-in maintenance prompt runs, or
  your `loop.md` if one exists". "A scheduled fire only runs skills that Claude is allowed to invoke on its own" (l.50);
  these reach Claude "as plain text instead of executing": built-in commands (`/permissions`, `/model`, `/clear`);
  skills marked `disable-model-invocation: true` "including the bundled `/verify` skill"; skills withheld by a
  `skillOverrides` setting or a `Skill` deny rule; MCP prompts such as `/mcp__github__list_prs` (l.50-55).
- Sizes: example intervals 5m, 20m (l.46, l.50).
- Conditions: see above.
- Cannot do: a scheduled fire cannot execute the four kinds of command listed (l.51-55).
- Depends on: O7b-3, O7b-4, O7b-5.
- Place: "Run a prompt repeatedly with /loop", l.40-55.

## O7b-3. Fixed-interval loop: the interval is turned into a cron step (X-296, B15 scheduled-tasks.md)
- What it is: "When you supply an interval, Claude converts it to a cron expression, schedules the job, and confirms
  the cadence and job ID" (l.59).
- Law: the interval may lead as a bare token (`30m`) or trail as a clause (`every 2 hours`) (l.65). "Seconds are
  rounded up to the nearest minute since cron has one-minute granularity. Intervals that don't map to a clean cron
  step, such as `7m` or `90m`, are rounded to the nearest interval that does and Claude tells you what it picked"
  (l.67).
- Sizes: units `s`, `m`, `h`, `d` (l.65); cron granularity one minute (l.67); examples `5m`, `30m`, `every 2 hours`,
  `7m`, `90m`.
- Conditions: holds when an interval is given (l.59).
- Cannot do: sub-minute intervals (rounded up, l.67); intervals off a clean cron step are not kept exactly (l.67).
- Depends on: O7b-8 (CronCreate), O7b-12 (cron syntax).
- Place: "Run on a fixed interval", l.57-67.

## O7b-4. Self-paced loop: Claude picks each wait from what it saw (X-296, B15 scheduled-tasks.md)
- What it is: with no interval, "Claude chooses one dynamically instead of running on a fixed cron schedule. After
  each iteration it picks a delay ... based on what it observed: short waits while a build is finishing or a PR is
  active, longer waits when nothing is pending. The chosen delay and the reason for it are printed at the end of each
  iteration" (l.71). Where the Monitor tool is available, Claude "may use it directly when you ask for a dynamic
  `/loop` schedule": Monitor "runs a background script and streams each output line back, which avoids polling
  altogether and is often more token-efficient and responsive than re-running a prompt on an interval" (l.79).
- Law: delay chosen per iteration within [one minute, one hour] (l.71). The loop shows in the scheduled task list; "The
  list shows its pending wakeup as a one-shot task", so a wakeup at `:00` or `:30` "can run a little early" (l.81).
- Sizes: delay between one minute and one hour (l.71); "The loop expires 30 days after it starts" (l.81). Version
  floor: dynamic intervals and the built-in maintenance prompt "work on every provider, and with feature-flag fetching
  turned off"; on Amazon Bedrock, Claude Platform on AWS, Google Cloud's Agent Platform, Microsoft Foundry, or with
  fetching off, both "require Claude Code v2.1.248 or later" (l.85).
- Conditions: Monitor only "In a session where the Monitor tool is available" (l.79).
- Cannot do: none stated beyond the expiry.
- Depends on: O7b-10 (one-shot early run), O7b-11 (expiry), O7b-6 (stopping).
- Place: "Let Claude choose the interval", l.69-85.

## O7b-5. Built-in maintenance prompt and its replacement loop.md (X-296, B15 scheduled-tasks.md)
- What it is: with no prompt, each iteration works through, in order: "continue any unfinished work from the
  conversation"; "tend to the current branch's pull request: review comments, failed CI runs, merge conflicts"; "run
  cleanup passes such as bug hunts or simplification when nothing else is pending" (l.89-93). "Each run goes through
  your session's permission checks before it pushes or deletes anything" (l.95). A bare `/loop` runs it at a
  dynamic interval; `/loop 15m` on a fixed one (l.97-103). A `loop.md` file replaces the built-in prompt: "It defines a
  single default prompt for bare `/loop`, not a list of separate scheduled tasks, and Claude Code ignores it whenever
  you supply a prompt on the command line" (l.107).
- Law: lookup "uses the first one it finds": `.claude/loop.md` (project-level, "Takes precedence when both files
  exist"), then `~/.claude/loop.md` (user-level, "Applies in any project that does not define its own") (l.109-114).
  No file in either place -> built-in prompt (l.125). "Edits to `loop.md` take effect on the next iteration" (l.125).
- Sizes: "content beyond 25,000 bytes is truncated" (l.125); example `/loop 15m` (l.103).
- Conditions: loop.md used only for bare `/loop` (l.107).
- Cannot do: loop.md does not define several tasks; for more, use `/loop <prompt>` or ask Claude (l.107).
- Depends on: O7b-2.
- Place: "Run the built-in maintenance prompt" and "Customize the default prompt with loop.md", l.87-125.

## O7b-6. Stopping a loop, and detaching without stopping it (X-296, B15 scheduled-tasks.md)
- What it is: the two loop kinds stop differently. Self-paced: while waiting, `Esc` on an empty prompt, or `Ctrl+C`
  while Claude is idle (except in an attached background session); notice "Pending wakeup cancelled" (l.129).
  Fixed-interval: only by asking Claude to cancel it; "`Esc` and `Ctrl+C` don't stop it, or any task you scheduled by
  asking Claude directly" (l.130). In self-paced mode Claude can end the loop itself: it calls the `ScheduleWakeup`
  tool with `stop: true`, "which cancels the pending wakeup immediately" (l.132). "A self-paced loop can also stop when
  an iteration ends without Claude scheduling the next one" (l.134). Detach: attached to a background session with
  Claude idle, `Ctrl+C` twice on an empty prompt detaches; a self-paced loop waiting there "keeps running, and that
  iteration starts on schedule"; `Esc` before detaching stops it instead (l.138).
- Law: as above.
- Sizes: an uncancelled loop ends "30 days after you start it" (l.130); `CLAUDE_CODE_LOOP_KEEPALIVE` gives "one extra
  iteration about 20 minutes later" (l.134); detaching with `Ctrl+C` without stopping the loop "requires Claude Code
  v2.1.295 or later" (l.138).
- Conditions: see above.
- Cannot do: Esc and Ctrl+C cannot stop a fixed-interval loop (l.130).
- Depends on: O7b-4, O7b-11; the background session of X-289.
- Place: "Stop a loop" and "Detach without stopping a loop", l.127-138.

## O7b-7. One-time reminder: a single-fire task that deletes itself (X-296, B15 scheduled-tasks.md)
- What it is: "describe what you want in natural language instead of using `/loop`. Claude schedules a single-fire
  task that deletes itself after running" (l.142). "Claude pins the fire time to a specific minute and hour using a
  cron expression and confirms when it will fire" (l.152).
- Law: none stated beyond the above.
- Sizes: examples "at 3pm", "in 45 minutes" (l.145, l.149).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7b-8, O7b-10 (one-shot early run).
- Place: "Set a one-time reminder", l.140-152.

## O7b-8. Task management tools and the per-session cap (X-296, B15 scheduled-tasks.md)
- What it is: tasks are listed or cancelled in natural language or through three tools (l.156-172): `CronCreate`
  "Accepts a 5-field cron expression, the prompt to run, and whether it recurs or fires once"; `CronList` "List
  scheduled tasks with their IDs, schedules, next run times, and prompts"; `CronDelete` "Cancel a task by ID".
- Law: none stated.
- Sizes: "Each scheduled task has an 8-character ID"; "A session can hold up to 50 scheduled tasks at once" (l.174).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7b-12.
- Place: "Manage session-scoped scheduled tasks", l.154-174.

## O7b-9. How a due task fires: one-second poll, low priority, between turns (X-296, B15 scheduled-tasks.md)
- What it is: "The scheduler checks every second for due tasks and enqueues them at low priority. A scheduled prompt
  fires between your turns, not while Claude is mid-response. If Claude is busy when a task comes due, the prompt waits
  until the current turn ends" (l.178).
- Law: times in local timezone: "`0 9 * * *` means 9am wherever you're running Claude Code" (l.180).
- Sizes: check period one second (l.178).
- Conditions: fires only between turns (l.178).
- Cannot do: does not interrupt a turn (l.178).
- Depends on: O7b-14 (no catch-up).
- Place: "How session-scoped scheduled tasks run", l.176-180.

## O7b-10. Jitter: run times are shifted so sessions do not call the API together (X-296, B15 scheduled-tasks.md)
- What it is: "If every session's tasks ran exactly on schedule, many of them would call the API at the same moment,
  so Claude Code shifts each task's run time. Recurring tasks run late, except a task that runs every five minutes ...
  One-shot tasks scheduled on the hour or half hour run a little early" (l.184).
- Law: "Unless it runs every five minutes, a recurring task starts each run late by up to half the gap to the next
  run, and by at most 30 minutes" (l.190). Evenly spaced runs run "the same number of minutes late every time,
  including when the session is idle"; unevenly spaced runs "can run a different number of minutes late at each"
  (l.192-193). `*/5 * * * *` is not delayed: "A run exactly five minutes after the last one would start after a
  five-minute prompt cache had expired, so each run starts 15 seconds sooner" (l.194). Worked example: `7,37 * * * *`,
  30 minutes apart, delay 0 to 15 minutes; with a delay of 14 minutes it runs at `:21` and `:51` (l.205). One-shot at
  `:00` or `:30` "runs up to 90 seconds early"; at any other minute not shifted; advice "`3 9 * * *` instead of
  `0 9 * * *`" (l.209).
- Sizes: table l.198-203: every 5 minutes (`/loop 5m` creates `*/5 * * * *`) -> "4 minutes 45 seconds after the
  previous run"; every 10 minutes -> 0 to 5 minutes late; every 30 minutes -> 0 to 15 minutes late; every hour or less
  often (daily) -> 0 to 30 minutes late. Cap 30 minutes (l.190); 15 seconds sooner (l.194); five-minute prompt cache
  (l.194); one-shot up to 90 seconds early (l.209). Next run time shown under `CronCreate` and `CronList` rows ("next
  run 10:21 AM"); these "require Claude Code v2.1.299 or later" (l.186).
- Conditions: as in the law.
- Cannot do: a changed minute still gets a delay on top (l.205).
- Depends on: O7b-8 (CronList), O7b-9.
- Place: "Jitter", "How late a recurring task runs", "When a one-shot task runs early", l.182-209.

## O7b-11. Recurring task expiry (X-296, B15 scheduled-tasks.md)
- What it is: "Recurring tasks automatically expire 30 days after creation. The task fires one final time, then
  deletes itself. This bounds how long a forgotten loop can run" (l.213).
- Law: as quoted.
- Sizes: 30 days; "Before v2.1.330, the limit was 7 days, and recurring tasks created with `CronCreate` on those
  versions keep it" (l.213). (The Limitations list still links its expiry as `#seven-day-expiry`, l.245.)
- Conditions: to last longer, "cancel and recreate it before it expires", or use cloud or Desktop scheduled tasks
  (l.215).
- Cannot do: no session-scoped recurring task outlives the limit (l.213-215).
- Depends on: O7b-1.
- Place: "Recurring task expiry", l.211-215.

## O7b-12. Cron expression accepted by CronCreate (X-296, B15 scheduled-tasks.md)
- What it is: the schedule language of session tasks.
- Law: "standard 5-field cron expressions: `minute hour day-of-month month day-of-week`. All fields support wildcards
  (`*`), single values (`5`), steps (`*/15`), ranges (`1-5`), and comma-separated lists (`1,15,30`)" (l.219).
  "Day-of-week uses `0` or `7` for Sunday through `6` for Saturday" (l.230). "When both day-of-month and day-of-week
  are constrained, a date matches if either field matches. This follows standard vixie-cron semantics" (l.232).
- Sizes: examples table l.221-228 (`*/5 * * * *` every 5 minutes; `0 * * * *` hourly on the hour; `7 * * * *` hourly at
  :07; `0 9 * * *` daily 9am local; `0 9 * * 1-5` weekdays 9am; `30 14 15 3 *` March 15 2:30pm local).
- Conditions: none stated.
- Cannot do: "Extended syntax like `L`, `W`, `?`, and name aliases such as `MON` or `JAN` is not supported" (l.230).
- Depends on: none.
- Place: "Cron expression reference", l.217-232.

## O7b-13. Switching the scheduler off (X-296, B15 scheduled-tasks.md)
- What it is: "Set `CLAUDE_CODE_DISABLE_CRON=1` in your environment to disable the scheduler entirely. `CronCreate`
  and `/loop` become unavailable, and any already-scheduled tasks stop firing" (l.236).
- Law: "While the project's `.claude/scheduled_tasks.json` file holds tasks, `CronList` and `CronDelete` stay
  available" (l.236).
- Sizes: none stated.
- Conditions: as quoted.
- Cannot do: none stated.
- Depends on: O7b-8.
- Place: "Disable session-scoped scheduled tasks", l.234-236.

## O7b-14. Limits of session scope: fire only while running and idle, no catch-up (X-296, B15 scheduled-tasks.md)
- What it is: "Session-scoped scheduling has inherent constraints" (l.240), listed l.242-248.
- Law: (1) "Tasks only fire while Claude Code is running and idle. Closing the terminal or letting the session exit
  stops them firing"; backgrounding the session "carries `/loop` tasks over to a background session, which keeps
  running without a terminal" (l.242). (2) "No catch-up for missed fires. If a task's scheduled time passes while
  Claude is busy on a long-running request, it fires once when Claude becomes idle, not once per missed interval"
  (l.243). (3) In a background session a self-paced loop "stops if its next wakeup comes due while the session's
  process isn't running, such as after a crash"; on restart the transcript shows a notice that the wakeup won't fire;
  to continue, reply to the session and ask (l.244). (4) `--resume` / `--continue` restores `CronCreate` tasks "except
  expired recurring tasks and one-shot tasks whose time has passed"; tasks are also lost on exit between turns by
  choosing `Exit and stop tasks`; after resume, rerun `/loop` to restart a self-paced loop or other lost loop (l.245).
  (5) "A restored recurring task doesn't fire for the runs it missed while the session wasn't running. Its next run is
  the first one due after you resume, and jitter applies to that run" (l.246). (6) Resume "doesn't restart the
  background Bash commands and monitors that were running when the session ended" (l.247). (7) With feature-flag
  fetching off, a task kept across sessions is stored in `.claude/scheduled_tasks.json`; "When the `.claude` directory
  or that file is a symlink, Claude Code returns an error"; to run a saved task in another folder such as a new
  worktree, "create it again in that folder" (l.248). For unattended cron automation: cloud scheduled tasks ("on a
  schedule, via API call, or on GitHub events"), GitHub Actions `schedule` trigger, Desktop scheduled tasks
  (l.250-254).
- Sizes: none stated beyond those in O7b-10 and O7b-11.
- Conditions: as in the law.
- Cannot do: as in the law: no firing while closed, no catch-up of missed fires, no restart of background commands
  and monitors on resume, no symlinked `.claude` store.
- Depends on: O7b-9, O7b-10, O7b-11; the background session of X-289.
- Place: "Limitations", l.238-254.

## O7b-15. Session-scoped tasks restored on resume (X-296, B15 scheduled-tasks.md)
- What it is: "Tasks are session-scoped. When you resume with `--resume` or `--continue`, Claude Code restores tasks
  that haven't expired, except those listed under Limitations" (l.18).
- Law: as quoted; detail in O7b-14 (4) and (5).
- Sizes: none stated.
- Conditions: not expired (l.18).
- Cannot do: see O7b-14.
- Depends on: O7b-11, O7b-14.
- Place: intro, l.18; Limitations l.245-246.

---

# X-289. Claude Code docs: "Manage multiple agents with agent view" (agent-view.md)

Research preview: "The interface and keyboard shortcuts may change as the feature evolves" (l.21).

## O7b-16. Agent view: one screen over many background sessions, one prompt one session (X-289, B15 agent-view.md)
- What it is: `claude agents` opens "one screen for all your background sessions: what's running, what needs your
  input, and what's done". "Each background session is a full Claude Code conversation that keeps running without a
  terminal attached" (l.9). Use case: "several independent tasks Claude can work on without you watching every step
  ... check back when a row shows it needs you or has a result" (l.13). Dispatch: "Every prompt you enter here starts
  its own new session. Typing another prompt and pressing `Enter` launches a second session alongside the first rather
  than sending a follow-up to it" (l.43). The new session "uses the model shown in the agent view header"; its
  permission mode "depends on how you opened agent view" (l.41).
- Law: as quoted. Sessions run on the user's machine and the user dispatches each one; for Claude starting and tracking
  parallel sessions in the cloud from one conversation the page points to "Projects" (l.17).
- Sizes: none stated here. "Each session uses your subscription quota independently" (l.45).
- Conditions: the workspace trust dialog must be accepted, else "Claude Code exits without opening agent view" (l.35).
  Sessions keep running after agent view is closed (l.25, l.37).
- Cannot do: subagents and teammates a session spawns "aren't listed as separate rows"; interactive sessions in other
  terminals do not appear until backgrounded (l.107).
- Depends on: O7b-21 and O7b-49 (supervisor), O7b-58 (limitations).
- Place: intro and "Quick start" steps 1-2, l.5-45.

## O7b-17. Bringing a foreground session in, and the footer count of waiting sessions (X-289, B15 agent-view.md)
- What it is: `/bg` inside a running session, or `←` on an empty prompt, backgrounds it and opens agent view; "In a
  fresh session with no messages yet, `/bg` asks you to send a message first, while `←` works right away" (l.59). In a
  regular session the footer reports on background sessions (l.61-65).
- Law: footer shows `← for agents` "for ten seconds after the session opens"; while background sessions wait on input
  it counts them (`← 2 agents`, or `← 99+ agents` "when more than 99 wait"); "The count refreshes about every ten
  seconds while the terminal is focused and immediately when focus returns"; on successful finishes with none waiting it
  briefly shows `← 2 done` (l.63-65). `defaultToAgentsView` makes bare `claude` open agent view; a prompt argument
  starts a regular session (l.71-91).
- Sizes: 10 seconds hint; refresh about every 10 seconds; cap display 99+ (l.63-64).
- Conditions: `prefersReducedMotion` removes the colour change and the `done` count; screen reader mode hides the hint
  and counts (l.67).
- Cannot do: none stated.
- Depends on: O7b-16.
- Place: "Quick start" step 5 and "Open agent view by default", l.55-91.

## O7b-18. Session list: scope, grouping, ordering, age (X-289, B15 agent-view.md)
- What it is: the list shows "every session grouped by state, with pinned sessions and the ones that need you at the
  top. Each row shows the session's name, current activity, and its age, counted from when the session was created; a
  finished session's age freezes at how long the run took" (l.95). By default it lists "every background session
  you've started, across all your projects"; `--cwd <dir>` shows only sessions started under that directory, still
  including one moved into a worktree under `<dir>/.claude/worktrees/` (l.99-105).
- Law: groups (l.307): `Ready for review` and `Needs input` above `Working` and `Completed`; groups "don't map
  one-to-one to the states": a session moves to `Ready for review` "when it has an open pull request that needs review
  or has failing checks", and `Completed` "collects finished, failed, and stopped sessions together". `Ctrl+S` groups
  by directory, choice persists (l.309). Within a group: `Ctrl+T` pins "and keep[s] its process running while idle";
  `Shift+↑/↓` reorders; `Ctrl+R` renames; `Enter` on a header collapses (not while a filter is active) (l.313-316).
  Completed sessions that do not fit fold into `… N more`; "The `Completed` group fills the vertical space left after
  the live groups"; on a short terminal the header compacts to one line "so sessions that are working or need input
  stay visible" (l.321). Tab title shows the awaiting-input count (`2 awaiting input · claude agents`) (l.152).
- Sizes: none beyond the example.
- Conditions: as above.
- Cannot do: see O7b-16 (subagents not listed).
- Depends on: O7b-19.
- Place: "Monitor sessions with agent view" l.93-127; "Organize the list" l.305-321.

## O7b-19. Session state: six states by icon colour, three process facts by icon shape (X-289, B15 agent-view.md)
- What it is: each row's icon shows state by colour and animation, and the process condition by shape (l.131-148).
- Law: states (l.133-140): Working (animated) "Claude is actively running tools or generating a response"; Needs input
  (yellow) "waiting on something only you can provide: an answer to a question, a permission decision, or another
  prompt only you can answer", including a sandbox prompt to allow a network host, an MCP server's request for input,
  and a command needing an attached terminal (`/install-github-app`, the `/mcp` settings list); Idle (dimmed) "nothing
  to do and is ready for your next prompt"; Completed (green) "finished successfully"; Failed (red) "ended with an
  error"; Stopped (grey) stopped with `Ctrl+X` or `claude stop`, process ended from outside Claude Code, or ended while
  the background service was off. Shapes (l.144-148): `✻` or animated `✽` "The session process is running, or the
  session needs your input"; `∙` "The process has exited. You can still peek at the row, and when you reply or press
  `Enter`, Claude restarts it from its saved conversation"; `✢` "A `/loop` session sleeping between iterations. The row
  shows its run count and a countdown". To read state from a program use `claude agents --json` "rather than the files
  under `~/.claude/jobs/`" (l.154).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: none stated.
- Depends on: O7b-49 (supervisor), O7b-48 (JSON state).
- Place: "Read session state", l.129-154.

## O7b-20. Notifications when a background session needs input, finishes or fails (X-289, B15 agent-view.md)
- What it is: "While agent view is open, Claude Code also sends a notification through your configured terminal
  notification channel when a local background session starts needing your input, finishes, or fails" (l.156).
- Law: "Sessions that run on a schedule, such as `/loop` sessions, notify only when they need your input". Uses the
  `preferredNotifChannel` setting and fires the `Notification` hook "with the `agent_needs_input` or
  `agent_completed` type" (l.156).
- Sizes: none stated.
- Conditions: only "While agent view is open" (l.156).
- Cannot do: none stated.
- Depends on: O7b-19.
- Place: l.156.

## O7b-21. Supervisor process: sessions run with no terminal, persist through updates, restarts and sleep (X-289, B15 agent-view.md)
- What it is: "Background sessions don't need any terminal open to keep working. A separate supervisor process runs
  them, so you can close agent view, close your shell, or start a new interactive session and your dispatched work
  keeps going" (l.158).
- Law: "Session state persists on disk through auto-updates and supervisor restarts. Sessions are also preserved when
  your machine sleeps. Their processes resume on wake and the supervisor reconnects to them instead of treating the
  time gap as idle. Shutting down still stops running sessions" (l.160). "A session that was mid-response when the
  machine slept can come back unresponsive. When you open a session that has stopped responding, the supervisor
  restarts its process and the session continues the interrupted response from where it left off" (l.162).
- Sizes: none stated here.
- Conditions: shutdown stops running sessions (l.160).
- Cannot do: does not keep sessions running through shutdown (l.160).
- Depends on: O7b-49.
- Place: l.158-162.

## O7b-22. Row summaries written by a small model, throttled (X-289, B15 agent-view.md)
- What it is: "The one-line summary in each row is generated by a Haiku-class model so the row can tell you what the
  session is doing, what it needs, or what it produced without opening the transcript" (l.166). A working row shows
  what the session says it is doing; a blocked row "the question it's asking" (l.168).
- Law: "While a session is actively working, the row text updates at most once every 15 seconds from the session's own
  recent output without sending a model request, and the model writes a fresh summary when each turn ends" (l.166).
  "During a long turn, the model also rewrites the summary every few minutes so a busy row doesn't keep showing an
  outdated one" (l.168). Cost: "The end-of-turn summary and each mid-turn rewrite are one short request through your
  normal provider", billed like the session; on a third-party provider or gateway they use `ANTHROPIC_DEFAULT_HAIKU_MODEL`,
  else the provider's model for background tasks (l.174). Directory grouping prefixes the state as a coloured word
  (l.170).
- Sizes: at most once every 15 seconds (l.166); mid-turn rewrite "every few minutes" (l.168).
- Conditions: as above.
- Cannot do: the row clips at the terminal edge; the peek panel shows the full sentence (l.168).
- Depends on: O7b-19.
- Place: "Row summaries" and "Cost of row summaries", l.164-174.

## O7b-23. Linking a session to its pull request and colouring by PR status (X-289, B15 agent-view.md)
- What it is: when a session opens or works on a pull request, a label at the row's right edge links to it (`#1234`
  pull request, `!1234` GitLab merge request) (l.178-182). "For a task that ends in a pull request, check this label for
  the result: review and merge the pull request when its number turns green" (l.201).
- Law: how the PR is found (l.186-188): after `gh` edit/comment/close/ready, "links the pull request that the command's
  own output names"; a `gh` command whose captured output names no PR links nothing ("`gh pr merge` is the common case,
  because it prints its result only to an interactive terminal"); after `gh pr checkout` or a push, looks the branch up
  with `gh pr view` and links its open PR; "Claude Code retries the branch lookup after up to five later `git`, `gh`,
  `glab`, or `curl` commands run in the same directory", so a PR created after the push links when a retry finds it.
  Several PRs: label shows a count (`3 PRs`), "colored by the open pull request that most needs attention" (l.190).
  Colours (l.194-199): yellow "Waiting on checks or review, or checks failed"; green "Checks passed and no review is
  blocking"; purple merged; grey draft or closed. After a follow-up the label stays while the row returns to live
  progress (l.182). `FORCE_HYPERLINK=0` renders it as plain text (l.181).
- Sizes: up to five later commands for the retry (l.188).
- Conditions: lookup in the same directory (l.188).
- Cannot do: no link from a `gh` command whose captured output names no PR (l.186).
- Depends on: O7b-18 (`Ready for review` group).
- Place: "Pull request status", l.176-201.

## O7b-24. Peek and reply: answering a session without attaching, and what a reply does (X-289, B15 agent-view.md)
- What it is: `Space` opens the peek panel: "the session's most recent output, or the question it's waiting on, rather
  than the full transcript" (l.49). It opens with: for a waiting session "the exact question it's asking"; for a
  finished session "its result"; for a working one "its full status sentence"; then linked PRs; then for a waiting
  session `waiting 3m` (time waiting, distinct from the row age counted from start) or `safe mode · customizations are
  off` (l.205-214). "Most of the time the peek panel is enough" (l.216).
- Law: reply routing (l.218-222): to a working session, `/model`, `/effort`, `/rename`, `/usage` run at once; "Other
  replies join the session's message queue instead of interrupting the response"; other commands wait for the turn to
  end; a reply exactly `/stop` "stops the session at once instead of being delivered to it"; for a shell job the reply,
  `/stop` included, goes to the command's terminal. `!` prefix sends a Bash command. Waiting sessions (l.226-228):
  numbered choices; free answer with `Tab` for a suggested reply; "A permission prompt or another dialog ... replying
  doesn't answer it. To answer the dialog, attach". Invalid hook output from `PermissionRequest` or `PreToolUse` shows
  `hook output invalid:` with the validation error; "The session still waits on the same request" (l.230).
  Undeliverable reply: "the error message says whether it was saved. A reply prefixed with `!` or `/` is never saved.
  Claude Code sends a saved reply as the session's next prompt the next time you restart the session" (l.232).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: a reply cannot answer a permission or sandbox or MCP dialog (l.228).
- Depends on: O7b-19, O7b-25.
- Place: "Quick start" step 3 l.47-49; "Peek and reply" l.203-236.

## O7b-25. Attach and detach: a background session taken over by the terminal and left running (X-289, B15 agent-view.md)
- What it is: `Enter` or `→` attaches; "Agent view is replaced by the full interactive session. When you attach,
  Claude posts a short recap of what happened while you were away" (l.240). Commands that need a human at the terminal
  (`/install-github-app`, `/mcp` settings list) work when attached; unattended they put the session under `Needs input`
  with a row such as `open this session to manage MCP servers` (l.244). "Detaching never stops a background session":
  `←`, `Ctrl+Z`, `/exit`, double `Ctrl+C` or double `Ctrl+D`; a `/loop` waiting for its next iteration "keeps running
  and that iteration starts on schedule without you"; `/stop` ends a session from inside it (l.260).
- Law: a `/ship` or `/steward` watch "doesn't start in a background session" (l.242). `/mcp reconnect`, `enable`,
  `disable` work without attaching (l.244). Attached sessions always render fullscreen "because a background session
  has no terminal scrollback to append to" (l.246); an attached session does not report its status to the terminal
  (l.248). On Windows a `←` within "about half a second of attaching" shows `Ambiguous ←, press again to detach`
  (l.254). `Ctrl+C` while attached interrupts, it does not detach; twice on an empty prompt detaches (l.258). A `/btw`
  side question still answering "keeps running while you're away" and the overlay reopens on the next attach (l.252).
- Sizes: about half a second (l.254). Version floor: `←` detaching while `/btw` is open "Requires Claude Code v2.1.257
  or later" (l.252).
- Conditions: as above.
- Cannot do: an unattended session cannot open the dialogs of `/install-github-app` or the `/mcp` list (l.244).
- Depends on: O7b-21.
- Place: "Quick start" step 4 l.51-53; "Attach to a session" l.238-260.

## O7b-26. Backgrounding a foreground session with ←: wait for the tool, ten-second limit, cancellation cases (X-289, B15 agent-view.md)
- What it is: in a foreground session, `←` on an empty prompt backgrounds it and opens agent view with its row
  selected (l.264). After that, `Enter` reopens, `Esc` undoes (`Still starting — try again in a moment` if not ready),
  double `Ctrl+C` exits (l.270-272); if the conversation cannot be reopened Claude Code exits and prints a
  `claude --resume` command (l.274). The task list moves with the conversation (l.276).
- Law: "If a tool is running when you press `←`, Claude Code waits for it to finish before backgrounding, and Claude
  continues the response in the background session. Press `←` again to background immediately" (l.280). "After about
  ten seconds, Claude Code backgrounds the session without waiting any longer", except (l.282-288): foreground subagents
  running (keeps waiting; a second `←` backgrounds now "which restarts those subagents from the beginning"); a permission
  prompt or question waiting (keeps waiting; backgrounds when the current tool finishes if the answer lets the turn
  continue); the user types into the input (switch cancelled, "unsent text ... wouldn't move"); the turn is stopped
  (switch cancelled); a queued message cannot move (session stays in the foreground: `Cannot open agents — 1 queued
  message can't move to the background`). On backgrounding, "it stops a shell command that Claude is still running in
  the foreground ... In the background session, Claude has no record that the command started, so Claude may run the
  command again"; `Ctrl+B` turns it into a background command to keep it (l.290). A prompt entered at the moment of the
  move is stopped (if sent as the conversation closes) or not sent "and nothing on screen says so" (if still waiting on
  hooks, including `SessionStart` hooks); the text stays in prompt history (l.298-303). `←` creates the row even with
  no messages (l.292). `leftArrowOpensAgents` turns the shortcut off (l.294).
- Sizes: about ten seconds (l.282).
- Conditions: as listed.
- Cannot do: a foreground shell command does not survive the move unless made a background command (l.290); a prompt
  typed during hooks is silently not sent (l.301).
- Depends on: O7b-34 (what carries over).
- Place: "Switch sessions without leaving the terminal" and "Prompts sent as the session moves to the background",
  l.262-303.

## O7b-27. Delete, stop, and bring back past sessions (X-289, B15 agent-view.md)
- What it is: `Ctrl+X` stops a session; again within two seconds deletes it from the list; "The second press deletes the
  session even when the stop attempt fails, for example because the background service isn't responding. In that case
  the confirmation stays active for another two seconds, and the delete ends the session's process itself" (l.317).
  `Ctrl+X` on a group header deletes every session in the group after confirmation, except those Claude Code refuses to
  delete; "The conversation transcript stays on your local machine, available through `claude --resume`" (l.319). A
  bare `/resume` (alias `/continue`) in the dispatch input opens a picker of past sessions of the repository, "newest
  first, including sessions you deleted from the list. Sessions that already have a row aren't listed"; `Enter`
  resumes it as a background session (l.325).
- Law: `/resume` fails with `isn't available in agent view` when it names an id or search term, the view is scoped
  with `--cwd`, started with `--safe-mode`, or opened with a flag such as `--permission-mode` or `--settings`
  (l.327-332).
- Sizes: two seconds; another two seconds (l.317).
- Conditions: as above.
- Cannot do: as in the law.
- Depends on: O7b-40 (worktree removal on delete).
- Place: "Organize the list" l.317-319; "Bring back a past session" l.323-334.

## O7b-28. Filters over the session list (X-289, B15 agent-view.md)
- What it is: starting the dispatch input with a filter narrows the list as one types (l.338).
- Law: `a:<name>` sessions running that agent; `s:<state>` state or group (`s:working`, `s:ready`; "`s:blocked` lists
  everything waiting on you"); `n:<text>` name or first prompt contains text; `o:<text>` result contains text, bare
  `o:` "lists every session that has reported a result"; a PR/MR number or URL -> the session on it; any other URL ->
  the session whose first prompt contained it (l.340-347). Combining: "The list shows the sessions that match all of
  them", e.g. `s:blocked a:reviewer` (l.349). While a filter is active collapsed groups expand and a match is selected
  (l.351).
- Sizes: version floor: `n:` "Requires Claude Code v2.1.287 or later" (l.344).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7b-19.
- Place: "Filter sessions", l.336-351.

## O7b-29. Keyboard map of agent view, with its version floors (X-289, B15 agent-view.md)
- What it is: a table of shortcuts (l.357-382); shortcuts in the `Agents` context follow `keybindings.json` (l.384).
- Law: the table; items with conditions: `Ctrl+Enter` dispatch and attach "in terminals where the `?` overlay lists
  `ctrl+enter to start and open`" (l.365); `Alt+1`..`Alt+9` "Attach to session 1–9 in the focused session's directory"
  (l.367); `Tab` on empty input browses all subagents (l.368); `Ctrl+Y` restores cleared text, gone when agent view
  exits (l.379).
- Sizes: version floors: "On Claude Code v2.1.323 or later, clearing a prompt takes two presses" (`Esc`, l.378); `Ctrl+D`
  "On Claude Code v2.1.311 or later, press twice on an empty dispatch input to exit" (l.381). Sessions 1-9 by `Alt`
  (l.367).
- Conditions: vim editor mode changes `Esc` (l.378).
- Cannot do: none stated.
- Depends on: none.
- Place: "Keyboard shortcuts", l.353-384.

## O7b-30. Dispatch syntax: which agent, which repository, which command, or a shell job (X-289, B15 agent-view.md)
- What it is: a prompt plus `Enter` starts a new background session "named automatically from the prompt" by a
  Haiku-class model; later names (including the title generated when a plan is accepted) replace it on the row
  (l.392-394). Images can be pasted (l.396).
- Law: table l.402-409: `<agent-name> <prompt>` (first word matches a custom subagent: "that subagent runs as the
  session's main agent with the configuration from its frontmatter"); `@<agent-name>` anywhere; `@<repo>` runs the
  session there; `/<command>` suggests skills and commands; `! <command>` "Run a shell command as a background job
  instead of starting a Claude session. The job appears as a row"; `#<number>` or PR/MR URL "If a session is already
  working on that pull request ..., Claude Code selects its row instead of dispatching a new session". Commands run in
  agent view itself: `/exit`, `/quit`, `/logout`, `/login`, `/model`, `/effort`, `/fast` (what the next dispatched
  sessions start with), bare `/resume` or `/continue` (l.413-417). "Skills, your own commands, and prompt-expanding
  built-ins such as `/init` are sent to a new background session as its first prompt"; other built-ins show `isn't
  available in agent view` (l.419). "When the same `@name` matches both a subagent and a sibling repository, the
  subagent takes precedence"; the bare first-word match also applies (l.423). Packaging a recurring task as a skill
  lets it be started repeatedly without retyping (l.421).
- Sizes: "Pasted text longer than 800 characters or more than three lines collapses to a `[Pasted text #N]`
  placeholder"; full text sent on dispatch (l.398). Version floor: `/effort` and `/fast` "require Claude Code v2.1.299
  or later" (l.415).
- Conditions: as above.
- Cannot do: built-in commands other than those listed do not run in agent view (l.419).
- Depends on: O7b-31.
- Place: "Dispatch an agent from agent view", l.390-423.

## O7b-31. Choosing the directory a dispatched session runs in (X-289, B15 agent-view.md)
- What it is: "A new session runs in the directory you opened agent view from" (l.427).
- Law: other targets (l.429-437): open `claude agents` in that directory; from a parent directory mention `@<repo>`,
  where `@` lists "Git repositories one level below the launch directory", "The registered git worktrees of the
  repository you launched from that live inside its directory tree, such as the ones Claude creates under
  `.claude/worktrees/`, labeled with their checked-out branch", and "Any directory that already has a session in the
  list"; or `cd` and `claude --bg "<prompt>"`. Grouped by directory, dispatch goes to the selected row's directory
  (l.439).
- Sizes: one level below (l.432).
- Conditions: "A directory whose name contains a space isn't listed" (l.436).
- Cannot do: as above.
- Depends on: O7b-30.
- Place: "Dispatch to a specific directory", l.425-439.

## O7b-32. /background and /fork: move the conversation, or copy it into an independent session (X-289, B15 agent-view.md)
- What it is: "`/background` sends the current conversation there and frees your terminal, and `/fork` sends a copy
  while you keep working where you are" (l.443). `/bg <prompt>` gives one more instruction first; a running response
  continues in the background session (l.447). The fork "starts with everything in the conversation up to that point"
  and carries "the model, permission mode, effort level, and any directories or 'don't ask again' permission grants"
  (l.459).
- Law: "After the fork, the two conversations are independent: nothing the copy does enters the original conversation
  on its own", except that with cross-session messaging enabled "either session's Claude can explicitly message the
  other" (l.461). With agent view turned off, `/fork` starts a forked subagent instead (l.463). A fork without a prompt
  waits for its first instruction (l.467). Duplicate names get numbered (`my-session (2)`) (l.455). Exiting while
  subagents or workflows run shows `Background work is running`; `Move to background and exit` backgrounds as
  `/background` does (l.453). While a `/ship` or `/steward` watch is on, `/bg` leaves the session in the foreground
  (l.451). "Sessions started with launch flags the copy wouldn't inherit, such as a replaced system prompt or a `--tools`
  allowlist, can't be forked; Claude Code says so instead of making a partial copy"; a session dispatched from agent
  view forks with the same agent definition and appended instructions (l.484).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: no partial fork (l.484).
- Depends on: O7b-33, O7b-38 (worktree isolation).
- Place: "Send or copy a session to the background", l.441-484.

## O7b-33. Where a fork runs: its own worktree, the origin tree, or this checkout (X-289, B15 agent-view.md)
- What it is: "Except when the copy edits in place, Claude Code instructs it to create a worktree of its own before
  making code changes" (l.473).
- Law: outside a git repository "only a copy moved out of a hook-created worktree gets the instruction; with no
  `WorktreeCreate` hook, the copy edits in place"; "A copy moved out of your worktree is also told never to edit, run
  commands in, or enter that worktree, whatever the isolation setting" (l.473). Cases (l.477-480): ordinary -> moves
  into its own worktree before editing; session moved into a linked worktree after start -> copy starts back where the
  session was before the move, edits in a worktree of its own there, and if the session's worktree is on a branch "a
  copy whose task builds on your work [is told] to base its new branch on yours" (`runs in the origin tree`); session
  launched inside a linked worktree of a repository with a main working tree -> copy starts in the main working tree,
  no branch instruction (`runs in the origin tree`); bare-repository layout -> "no main working tree to return to, so
  the copy stays where it is" (`edits this checkout`), the same note when isolation is off outside a linked worktree.
- Sizes: none stated.
- Conditions: as above.
- Cannot do: none stated.
- Depends on: O7b-38.
- Place: "Where the copy runs", l.471-480.

## O7b-34. What carries over when a session is backgrounded (X-289, B15 agent-view.md)
- What it is: "each kind of in-flight background work either carries over to the background session, continues only
  when Claude relaunches it there, or stops" (l.488).
- Law: carries over: "running background shell commands, backgrounded subagents, and scheduled tasks you created with
  `/loop`"; "A subagent moves together with everything it started, so it carries over only when all of that work can
  move too" (l.490). Continues only when relaunched: "a running dynamic workflow" (l.491). Stops: "work that can't move
  to the background session, such as a running monitor"; the `Background this session?` dialog asks first; "A
  backgrounded subagent that owns a monitor stops along with the monitor" (l.492). Once in the background the session
  can start new subagents, monitors and background commands, "and those keep running across later detach and
  reattach" (l.494). Launch configuration flags carry through so "its MCP servers, settings, and fallback model remain
  in effect": `--mcp-config`, `--strict-mcp-config`, `--settings`, `--setting-sources` (list continues past l.500).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: a running monitor cannot move (l.492).
- Depends on: O7b-26.
- Place: "What carries over when you background", l.486-500 (continued below).
  The flag list continues (l.501-504): `--add-dir`, `--plugin-dir`, `--fallback-model`,
  `--allow-dangerously-skip-permissions`; directories added with `/add-dir` also carry; carrying the skip flag "keeps
  `bypassPermissions` reachable ... but it doesn't grant anything new" without the disclaimer acceptance on record
  (l.506). Place extended: l.486-506.

## O7b-35. Dynamic workflow after backgrounding: relaunch, and running subagents start over (X-289, B15 agent-view.md)
- What it is: a dynamic workflow does not move by itself; "The run continues only when Claude relaunches it in the
  background session, and Claude Code can ask you to approve that relaunch first"; the conversation shows `could not be
  resumed` (l.510).
- Law: "When Claude relaunches the workflow, any of its subagents that were still running when you backgrounded the
  session start over and spend their tokens again" (l.512). The `Background this session?` dialog says how many are
  still running; `Stay` lets them finish first (l.512).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: in-flight subagents of a workflow are not carried; their work is redone (l.512).
- Depends on: O7b-34.
- Place: "Dynamic workflows when you background", l.508-512.

## O7b-36. Dispatch from the shell with --bg: prompt, agent, resume, name, flag parsing (X-289, B15 agent-view.md)
- What it is: `--bg` / `--background` starts a session that goes straight to the background; "The prompt is the
  positional argument, not a `-p` value" (l.516-522).
- Law: `--bg` with `-p`/`--print` is rejected "before any session is created, because `--print` never starts the
  interactive session that `claude agents` attaches to" (l.522). Untrusted directory: trust dialog first; declined ->
  exit; "Where no dialog can appear, such as in a script, the command exits with a `Workspace not trusted` error"
  (l.524). `--agent <name> --bg` runs a defined subagent as main agent; an unknown name prints `no agent named`,
  "still reports the session as backgrounded, but the session exits immediately with an `--agent '<name>' not found`
  error" (l.526-532). On resume or restart the agent and its tool restrictions are restored; the agent is searched in
  the session's own directory first (if trusted); if it no longer exists the session "continues with the default tools"
  with a warning (l.534). `--resume <full id> --bg`: on v2.1.257+ "either continues that session under the same ID, or
  starts a copy under a new ID and prints a `note:` line" (l.542); with `--continue`, bare `--resume`, or `--resume` by
  name or path, "Claude Code always starts such a copy"; `--fork-session` copies on purpose (l.544). `--name` sets the
  display name (l.546). Output: short ID and `claude agents`, `attach`, `logs`, `stop` commands; possibly `Starting
  background service…` first (l.552-560). Flag parsing: a whole argument is the flag "only where a flag can stand:
  before any bare `--` separator and not where another flag expects its value"; where ambiguous (after combined short
  flags) "Claude Code starts nothing" and exits with `Couldn't tell whether --bg is a flag or text here` (l.564-572).
- Sizes: short ID example 8 hex characters (`7c5dcf5d`, l.555); full session ID a UUID (l.539). Version floor v2.1.257
  (l.542).
- Conditions: as above.
- Cannot do: `--bg` cannot combine with `-p`/`--print` (l.522).
- Depends on: O7b-21 (background service).
- Place: "Dispatch an agent from your shell", l.514-572.

## O7b-37. Shell job: a command run as a background row with no model (X-289, B15 agent-view.md)
- What it is: `claude --bg --exec '<cmd>'` or `!` in the dispatch input runs "a PTY-backed job" that appears as a row
  "with the most recent line of output as its status. A shell job runs the command in place of Claude, so no model is
  invoked and the output isn't sent to any session" (l.576-584).
- Law: output seen by attach, peek, or `claude logs <id>`; "The captured output stays in memory and isn't written to
  disk. The row and its output clean up automatically about five minutes after the command exits" (l.586).
- Sizes: about five minutes after exit (l.586).
- Conditions: none stated.
- Cannot do: output not on disk; gone after cleanup (l.586).
- Depends on: O7b-24 (replies go to the command's terminal).
- Place: "Run a shell command", l.574-586.

## O7b-38. Worktree isolation of file edits for dispatched sessions (X-289, B15 agent-view.md)
- What it is: a dispatched session "starts in your working directory. Before editing files, Claude moves the session
  into an isolated git worktree under `.claude/worktrees/`, so parallel sessions can read the same checkout but each
  writes to its own"; Claude Code then enforces worktree isolation for the session and its subagents (l.590).
- Law: the worktree is skipped when (l.594-598): the session was moved to the background from an open session (`←` or
  `/background`), which "keeps editing files where it was already working"; the session is already inside a linked
  worktree; the edited file is inside a linked worktree (e.g. made with `git worktree add`); the directory is not a git
  repository and no `WorktreeCreate` hook is configured; the write is outside the working directory.
  `worktree.bgIsolation: "none"` in `.claude/settings.json` turns isolation off, sessions edit the working copy directly
  (l.600-608). "Outside a git repository, sessions write to the working directory directly and aren't isolated from
  each other, so avoid dispatching parallel sessions that edit the same files"; other version control: a
  `WorktreeCreate` hook isolates "the same way" (l.610). Hook failure outside git -> edits in place; "Inside a git
  repository, a session that Claude moves into a worktree before editing can't use the `Edit`, `Write`, or
  `NotebookEdit` tools on the shared checkout until that move happens" (l.612). A subagent inherits the session's
  working directory, so its edits land in the session's worktree; `isolation: worktree` in its frontmatter (or at spawn)
  gives it its own (l.616).
- Sizes: none stated.
- Conditions: as listed.
- Cannot do: no isolation between sessions outside git without a hook (l.610).
- Depends on: O7b-39.
- Place: "How file edits are isolated", l.588-616.

## O7b-39. Preserving the work before finishing, and the closing report (X-289, B15 agent-view.md)
- What it is: "When a background session has made code changes in a worktree Claude entered, Claude Code instructs
  Claude to preserve the work before finishing, so it survives if you delete the session and its worktree" (l.618).
- Law: (l.620-623) "Commit and push: Claude commits without asking, and pushes the branch when the repository has a
  remote"; "Draft pull request: Claude opens one when the task calls for it"; "Never: pushing to `main` or `master`,
  force-pushing, and merging"; "Your git instructions take precedence" if the task, `CLAUDE.md` or memory says the user
  handles committing or pushing. A session editing a checkout it did not isolate itself "still asks before committing or
  switching branches" (isolation `"none"`, failed move, or a pre-existing worktree) (l.625). "Whatever the task, Claude
  ends the job with a report saying what it did and where the work is: a path, a branch, a pull request, or the answer
  itself" (l.627).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: none stated.
- Depends on: O7b-38, O7b-23.
- Place: l.618-627.

## O7b-40. Deleting a session and what happens to its worktree (X-289, B15 agent-view.md)
- What it is: deletion by `Ctrl+X` twice or `claude rm`; the transcript stays, available through `claude --resume`
  (l.631).
- Law: agent view removes a Claude-created worktree "including uncommitted changes"; `claude rm` keeps it, with the
  session row, when it has uncommitted changes (l.635-636). Deletion is refused for "unpushed commits in its worktree"
  (l.638). Worktrees that stay on disk either way: one the user created and started the session in; a Claude-created
  worktree directory that "no longer has its `.git` file" (its branch stays, so the commits are kept) (l.642-643).
  `Worktree not removed`: Claude Code or the `WorktreeRemove` hook did not finish removing it (l.651). `files that
  weren't checked against a repository` from `claude rm`: files remain in a worktree directory outside any repository or
  managed by a `WorktreeCreate` hook; table of what to do with or without the hooks (l.655-661).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: agent view's delete does not keep uncommitted changes (l.635).
- Depends on: O7b-38, O7b-27.
- Place: "What deleting a session removes" and its subsections, l.629-661.

## O7b-41. Model, effort and fast mode for the next dispatched sessions (X-289, B15 agent-view.md)
- What it is: `/model`, `/effort`, `/fast` in the dispatch input set what sessions dispatched afterwards start with;
  "Your choice stays with that agent view window and isn't saved to a settings file" (l.665).
- Law: `/model <name>`; `/effort` with `low`, `medium`, `high`, `xhigh`, or `max`; ultracode only via `claude agents
  --effort ultracode` ("the dispatch input doesn't accept `/effort ultracode`"); `/fast on|off` only on models that
  support it and if available; `default` undoes (l.669-673). "Each background session can run on a different model"
  (l.684): per-session override by `claude --bg --model`, by `/model` when attached (a picker pick or typed name "saves
  as your default for new sessions unless you press `s` in the picker for a session-only switch", which persists if the
  session is respawned), or by dispatching a subagent whose frontmatter sets `model`; while a `/model` choice in the
  dispatch input applies, or with `claude agents --model`, "the subagent's `model` isn't used" (l.686-688).
- Sizes: five effort levels (l.670). Version floor: `/effort`, `/fast`, and bare `/model` "require Claude Code v2.1.299
  or later" (l.665).
- Conditions: as above.
- Cannot do: as above.
- Depends on: O7b-44 (dispatch defaults).
- Place: "Set the model, effort, and fast mode", l.663-688.

## O7b-42. Where a background session takes settings, provider, environment and gateway from (X-289, B15 agent-view.md)
- What it is: "A background session takes its settings, provider, permission mode, model, and effort from where and how
  you dispatched it" (l.692).
- Law: settings are read "from the directory it runs in", including project `env` values, so an `ANTHROPIC_MODEL` set
  there "applies to every background session in that directory" (l.696). It runs with the dispatching shell's `PATH`
  and keeps that shell's provider selection (`CLAUDE_CODE_USE_BEDROCK`, `CLAUDE_CODE_USE_VERTEX`),
  `ANTHROPIC_DEFAULT_*_MODEL` aliases and `CLAUDE_CODE_EXTRA_BODY` (l.698). Gateway variables belong in a settings file
  `env` block (l.702). A gateway `ANTHROPIC_BASE_URL` exported only in the shell reaches a background session (with
  `ANTHROPIC_CUSTOM_HEADERS` and credential) "only when the supervisor was itself started from a shell that exported the
  same gateway", and only when: backgrounding one's own session; dispatching into the current directory; waking a
  stopped session in the current directory by attach or reply; `claude respawn` in the current directory (l.704-709).
  Cloud-provider gateway endpoint plus auth-bypass flag forwarded under the same conditions (l.711). "Claude Code
  applies a forwarded gateway to that session's running process only and never writes it to disk" (l.713).
- Sizes: none stated.
- Conditions: as listed.
- Cannot do: a shell-only gateway does not reach sessions outside the four cases (l.704-709).
- Depends on: O7b-21 (supervisor).
- Place: "Permission mode, model, and effort", "Settings and provider", "LLM gateway", l.690-713.

## O7b-43. Permission mode of a background session, by source order and permissiveness (X-289, B15 agent-view.md)
- What it is: the mode a background session starts in depends on how it was made (l.717-718).
- Law: backgrounded with `/bg` or `←`: keeps its mode (`acceptEdits` or `auto` stays) (l.717). Dispatched from `claude
  agents` started in a shell, or with `claude --bg`: starts as a new `claude` session in that directory would, unless
  dispatch defaults apply (l.718). Dispatched from an agent view opened with `←`: "the first of these that applies":
  (1) the target directory's `permissions.defaultMode`, where "`auto` and `bypassPermissions` take effect only from
  managed settings, a `--settings` file, or `~/.claude/settings.json`" and "Claude Code refuses a `defaultMode` from the
  project's `.claude/settings.json` or `.claude/settings.local.json` that selects a more permissive mode than the
  session you came from was in"; (2) the mode of the session it came from, except that `bypassPermissions` can become
  Manual with `Bypass permissions was requested at launch and ignored` when the disclaimer acceptance is only in
  `.claude/settings.local.json` or a `--settings` file (l.720-725). "When Claude Code refuses a source's mode as too
  permissive, the next source in the list decides" (example: plan-mode origin, checked-in `acceptEdits` -> plan mode)
  (l.727). Order: "Permissiveness runs plan, then Manual and `dontAsk`, then `acceptEdits` and auto, which each count as
  more permissive than the other, then `bypassPermissions`" (l.729).
- Sizes: two sources in order (l.722-723).
- Conditions: as above.
- Cannot do: a project-file `defaultMode` cannot raise permissiveness above the origin session (l.722).
- Depends on: O7b-42.
- Place: "Permission mode", l.715-729 (continues below).

## O7b-44. Dispatch defaults set when opening agent view (X-289, B15 agent-view.md)
- What it is: `claude agents` with `--permission-mode`, `--model`, `--effort`, or `--agent` sets defaults "for every
  session you dispatch from agent view" (l.733-737).
- Law: `--effort` accepts the top-level flag's values "including `ultracode`" (l.739). `--agent` sets the subagent
  "used when a dispatch prompt doesn't name one"; default is the `agent` setting, "otherwise the built-in catch-all
  `claude` agent"; naming a subagent in the prompt overrides both (l.741). `--dangerously-skip-permissions` is shorthand
  for `--permission-mode bypassPermissions`; `--allow-dangerously-skip-permissions` makes `bypassPermissions` available
  in each session's `Shift+Tab` cycle without starting in it (l.743). `--restricted` starts every dispatched session in
  restricted mode (l.745). A session started in `bypassPermissions` "needs your acceptance of the bypass disclaimer on
  record, since that mode lets a session you aren't watching act without approval"; the flags show the disclaimer if not
  accepted before (l.747).
- Sizes: version floor: `--restricted` "Requires Claude Code v2.1.248 or later" (l.745).
- Conditions: as above.
- Cannot do: none stated.
- Depends on: O7b-43.
- Place: "Dispatch defaults", l.731-747.

## O7b-45. What persists when the supervisor restarts a session's process (X-289, B15 agent-view.md)
- What it is: "The permission mode, model, and effort you chose for a background session, along with the configuration
  flags it carries, all persist when the supervisor later stops and restarts its process. A model or effort you changed
  mid-session with `/model` or `/effort` is kept too" (l.751).
- Law: effort taken from settings (not `--effort` or `/effort`) is re-read "each time it starts a process for the
  session"; edits to `effortLevel` or a `modelSettings` entry reach `←`/`/bg` sessions and their later restarts (l.753).
  A name set by `/rename` or `Ctrl+R` is kept, so `claude --resume <name>` still works (l.755). A prompt stashed with
  `Ctrl+S` while attached is kept; "Pasted content in the stash doesn't survive the restart" (l.757).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: pasted stash content is lost (l.757).
- Depends on: O7b-46.
- Place: "What persists across restarts", l.749-757.

## O7b-46. Configuration flags passed through agent view to dispatched sessions (X-289, B15 agent-view.md)
- What it is: agent view "applies `--settings`, `--setting-sources`, and `--plugin-dir` to itself and passes every
  configuration flag through to the sessions you dispatch from it, so a plugin or MCP server you load this way is
  available in those sessions" (l.761).
- Law: table l.763-770 (`--settings`, `--setting-sources`, `--add-dir`, `--plugin-dir`, `--mcp-config`,
  `--strict-mcp-config` "Skip the MCP servers configured in places such as `.mcp.json`, and load the ones you pass").
  Repeat `--add-dir`, `--plugin-dir`, `--mcp-config` once per value; space-separated form not supported (l.772).
  `--add-dir` and `--mcp-config` must come after `agents`, else `claude agents --json` fails with `unknown option`
  (l.774). A `--settings` path must exist, else `Settings file not found` (l.782).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: as above.
- Depends on: O7b-34.
- Place: "Settings, plugins, and MCP servers", l.759-782.

## O7b-47. Managing sessions from the shell by short ID (X-289, B15 agent-view.md)
- What it is: "Every background session has a short ID ... each session's ID is its directory name under
  `~/.claude/jobs/`. These commands are useful for scripting or when you don't want to open agent view" (l.786).
- Law: table l.788-803: `claude agents`, `--cwd`, `--json`; `claude attach <id|name>`; `claude logs <id|name>`;
  `claude stop <id>` (also `claude kill`); `claude respawn <id>` "Restart a session, running or stopped, for example to
  pick up an updated Claude Code binary. A session that has a saved conversation resumes it"; `claude respawn --all`
  "Restart every running session"; `claude rm <id>` removes the row "along with a worktree Claude created for it when
  that's safe to delete"; `claude rm <id> --discard-unpushed <commit>@<worktree-id>` after refusal for unpushed commits;
  `claude rm <id> --force-remove-worktree <worktree-id>` after refusal because the worktree could not be removed;
  `claude daemon status` (state, version, socket directory, worker count); `claude daemon logs` (follows
  `~/.claude/daemon.log`); `claude daemon stop --any` stops the supervisor and its sessions, `--keep-workers` leaves
  sessions running "for the next supervisor to reconnect to". `claude attach` by name works "only while its process is
  running" (l.805).
- Sizes: version floors: `--discard-unpushed` "Requires v2.1.260 or later" (l.799); `--force-remove-worktree` "Requires
  v2.1.268 or later" (l.800); passing a name to `attach`/`logs` "requires Claude Code v2.1.290 or later" (l.805).
- Conditions: as above.
- Cannot do: attach by name to a stopped session (l.805).
- Depends on: O7b-48, O7b-50.
- Place: "Manage sessions from the shell", l.784-805.

## O7b-48. Session state as JSON, the supported interface for a supervising program (X-289, B15 agent-view.md)
- What it is: "`claude agents --json` is the supported way to read session state from outside Claude Code, for example
  from a status bar, a scheduler, or another Claude session that supervises background work. Poll `claude agents --json
  --all`, which keeps listing sessions whose process has exited, and read each entry's `state`, `status`, and
  `waitingFor`" (l.824).
- Law: without `--all`: "every live session, plus background sessions that are still working or blocked even when their
  process has exited"; `--all` adds completed background sessions; `--cwd` limits (l.809). Fields (l.813-820): `cwd`,
  `kind` (`interactive` or `background`), `startedAt` (Unix milliseconds) always; `id` (short ID) and `state` (`working`,
  `blocked`, `done`, `failed`, `stopped`) for background sessions; `pid`, `status` (`busy`, `waiting`, `idle`) while the
  process is alive; `waitingFor` when `status` is `waiting`: `permission prompt`, `input needed`, `sandbox request`,
  `worker request`, or `dialog open`; `sessionId` (full UUID, for `claude --resume`) and `name` when set. State meanings
  (l.826-831): `working` "A turn is running, or the session is between steps of work it drives on its own, such as a
  `/loop` iteration or a wait on CI"; `blocked` "waiting on you: a question it asked, a permission or sandbox decision,
  an error only you can clear such as an expired login, or its first prompt if you started it without one"; `done` "The
  last turn finished what you asked for and the session is ready for your next prompt, whether or not its process is
  still alive"; `failed`, `stopped`. "A session that finished its turn and is waiting for your next instruction reads
  `done`, not `blocked`. `blocked` always means the session needs something from you before it can continue" (l.833).
  "The files under `~/.claude/jobs/<id>/` are not a stable interface. Values that a session or another program writes to
  `state`, `detail`, `tempo`, or `needs` are replaced on the next update" (l.835); a session should report progress in
  its own file, e.g. under `$CLAUDE_JOB_DIR/tmp`, "instead of editing `state.json`" (l.837).
- Sizes: five `state` values, three `status` values, five `waitingFor` values (l.817-819).
- Conditions: as above.
- Cannot do: the job files are not a stable interface (l.835).
- Depends on: O7b-19, O7b-50.
- Place: "List sessions as JSON" and "Read session state from a script", l.807-837.

## O7b-49. The supervisor: one process per session, kept, stopped or restarted by state (X-289, B15 agent-view.md)
- What it is: "Claude Code treats every session listed in agent view as a background session, whether or not you're
  currently attached to it"; a session started by `claude` directly "is tied to that terminal and ends when it closes"
  (l.841). `/status` shows `Session kind` as `background job · attached`, `background job · unattended`, or
  `interactive` (l.843). "The supervisor is a background service that runs your background sessions"; started "the first
  time you background a session or open agent view" (l.847). "Each session is its own Claude Code process under the
  supervisor" (l.849).
- Law: by state (l.851-855): working, paused on a permission prompt or dialog, or attached -> "the process keeps
  running" ("A running subagent, workflow, or monitor counts as working, and so does a pending session-scoped scheduled
  task, such as a `/loop` wakeup"); "Finished or waiting for your next message, and unattached for about an hour: the
  supervisor stops the process to free resources" (a question asked at turn end counts as waiting); "The conversation
  stays on disk, and the next time you attach or reply, the session resumes where it left off"; `Ctrl+T` pin keeps it
  running; exited unexpectedly while the supervisor runs -> "the supervisor can restart the process", but a session
  backgrounded by the user and ended with e.g. `kill` is marked stopped; after an auto-update "the supervisor restarts
  itself onto the new version and moves idle sessions over in the background. Sessions that are working, waiting on you,
  or attached aren't interrupted"; the supervisor itself stops -> "on macOS and Linux, your sessions stop unless a new
  supervisor connects within about a minute". Process stop or restart: background shell commands and background
  subagents carry over to the next process; a dynamic workflow continues only when relaunched; running monitors and
  shell commands a subagent started stop; deleting the session stops everything carried over;
  `CLAUDE_CODE_DISABLE_BG_EXIT_HANDOFF=1` stops all of it with the process instead (l.857). Same stored credentials as
  interactive sessions (l.859). Notice `Background sessions still running will stop in about a minute. Run 'claude
  agents' to keep them.`; after the minute, sessions stop but "their saved conversations stay on disk" and restart on
  attach or reply (l.863-871).
- Sizes: about an hour unattended before the process is stopped (l.852); about a minute for a new supervisor (l.855,
  l.866-869).
- Conditions: the one-minute rule stated "on macOS and Linux" (l.855).
- Cannot do: monitors and subagent-started shell commands do not survive a process restart (l.857).
- Depends on: O7b-50, O7b-21.
- Place: "How background sessions are hosted", "The supervisor process", "Keep sessions running after the supervisor
  stops", l.839-871.

## O7b-50. Where background-session state is stored, and the per-session scratch directory (X-289, B15 agent-view.md)
- What it is: session state lives under the Claude Code config directory; with `CLAUDE_CONFIG_DIR` set "the supervisor
  uses that directory instead of `~/.claude` and runs as a separate instance with its own sessions" (l.875).
- Law: paths (l.877-882): `~/.claude/daemon.log` supervisor log; `~/.claude/daemon/roster.json` "List of running
  background sessions, used to reconnect after a restart"; `~/.claude/jobs/<id>/state.json` per-session state (read via
  `--json`); `~/.claude/jobs/<id>/tmp/` "Per-session scratch directory. Claude's `Write` and `Edit` calls here don't
  prompt for permission. Removed when the session is deleted". `CLAUDE_JOB_DIR` is set to the session's jobs directory
  "so shell commands the session runs can write temporary files to `$CLAUDE_JOB_DIR/tmp` without colliding with
  parallel sessions" (l.884). `claude daemon status` reports reachability, PID, version, socket directory, number of live
  sessions, and warns when the supervisor's version differs from the invoked `claude` ("run `claude daemon stop --any`
  to pick up the new version") (l.886-888). `disableAgentView: true` or `CLAUDE_CODE_DISABLE_AGENT_VIEW` turns off
  background agents and agent view; enforceable through managed settings (l.892).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: none stated.
- Depends on: O7b-49.
- Place: "Where state is stored" and "Turn off agent view", l.873-892.

## O7b-51. Troubleshooting cases that state rules: backgrounding dialog, carried subagent notice, short prompts (X-289, B15 agent-view.md)
- What it is: rules stated in troubleshooting entries.
- Law: if `claude agents` prints a count of subagents and exits, agent view is unavailable; `claude update` (l.898-900).
  Empty view shows section headers with descriptions (l.904). `Background this session?` appears for: work that cannot
  move (e.g. a running monitor; the dialog names what would stop and "separately, counts the tasks that carry over"); a
  dynamic workflow with running subagents ("Those subagents stop if you background anyway ... They start over from the
  beginning when Claude relaunches the workflow"); automatic artifact replies, which stop (l.908-912); `/tasks` shows
  everything running, `Stay` lets it finish (l.914). `was carried into this session and not resumed` names a background
  subagent not running in this session; "Claude sees the notice and replies on its own" (l.918-920). "A prompt shorter
  than four characters is rejected with a `Too short` hint so a stray keystroke doesn't start a session" (l.924).
- Sizes: four characters (l.924).
- Conditions: as above.
- Cannot do: none stated.
- Depends on: O7b-34, O7b-35.
- Place: "Troubleshooting" first five subsections, l.894-924.

## O7b-52. Sessions after shutdown: failed within 48 hours, stopped after (X-289, B15 agent-view.md)
- What it is: "Shutting down or restarting your machine stops running background sessions. A session that was waiting on
  your input stays under `Needs input` when you come back. For any other running session, what agent view shows depends
  on how long ago it last made progress" (l.928).
- Law: "Within 48 hours, the session shows as failed. Attach or reply to it and it restarts from its saved conversation.
  To pick the interrupted work back up, send it a reply asking it to continue" (l.930). "Past 48 hours ... the session
  shows as stopped with `ended while the background service was off`"; `Enter` twice resumes it; a reply or `claude
  attach <id>` resumes without the footer prompt (l.931-933). When transcript cleanup (`cleanupPeriodDays`) has removed
  the saved conversation, the row cannot be opened; `claude rm <id>` deletes it; "`claude respawn <id>` runs its
  original prompt again" (l.935). "Sessions are preserved across sleep and the supervisor reconnects to them on wake"
  (l.937).
- Sizes: 48 hours (l.930-931).
- Conditions: as above.
- Cannot do: a session whose transcript was cleaned up cannot be resumed, only re-run from its first prompt (l.935).
- Depends on: O7b-49.
- Place: "Sessions show as failed or stopped after shutdown", l.926-937.

## O7b-53. One process per conversation: a second opener is refused (X-289, B15 agent-view.md)
- What it is: when another Claude Code process on the machine has a stopped session's conversation open, agent view and
  `claude attach` will not open the session (l.941).
- Law: `Can't open — this session is running in another terminal` (another process such as a `claude -p` run or a
  resumed terminal); `This conversation is already open in another running Claude session` (another background
  session) (l.943-944). "Claude Code saves a reply you typed with the refused attempt, except one prefixed with `!` or
  `/`, and sends it the next time the session starts" (l.946). Version history: before v2.1.248, "opening the row started
  a second process writing to the same conversation" (l.1098).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: none stated.
- Depends on: O7b-24 (saved replies).
- Place: l.939-946; l.1098.

## O7b-54. Restart rules for failed hosts, missing transcripts, shell jobs and low memory (X-289, B15 agent-view.md)
- What it is: what is and is not restarted when a session's process or host fails.
- Law: a session backgrounded from another conversation that stopped before its own first turn: if the conversation is
  not found, open is refused (`This session has no saved transcript`; agent view `Press enter again to restart this
  session fresh`); `Enter` again or `claude respawn <id>` restarts it with an empty conversation (l.950-955). "The
  supervisor runs each background session's terminal in its own host process. When that process dies or stops
  responding, Claude Code shows the reason and offers a restart; in both cases the conversation is saved and the restart
  resumes it" (l.961). "Claude Code never restarts a row running a shell command, from `Enter` or from `claude attach`,
  because that would run the command again" (l.963). Low memory: when a process "exits before it finishes starting and
  the host is low on memory", the row adds `possibly low memory — free some up and retry`; "The note is a hypothesis,
  not a confirmed cause. Claude Code adds it only when the process exited silently, without writing an error and without
  being stopped by a signal, and the host reported low memory at that moment" (l.967-971). "When memory stays low, the
  supervisor also stops idle sessions to free resources on its own, and stops idle pinned sessions too if stopping the
  others freed nothing" (l.973).
- Sizes: Linux/WSL dead host "fails within seconds"; an open producing no output ends "after about ten seconds with a
  restart offer" (v2.1.247, l.1101).
- Conditions: as above.
- Cannot do: shell jobs are never re-run (l.963).
- Depends on: O7b-49.
- Place: "Opening a session says it has no saved transcript", "The terminal host died", "possibly low memory",
  l.948-973.

## O7b-55. Recovering a stalled supervisor without losing sessions (X-289, B15 agent-view.md)
- What it is: if attach, peek or `claude logs` report that the background service did not respond, "the supervisor
  process has likely stalled"; stop it and let the next `claude agents` start a fresh one; `--keep-workers` keeps
  sessions running through the restart (l.977-981).
- Law: run `claude agents` "within about a minute of the old one ending" on macOS and Linux, "or the sessions stop
  without a supervisor" (l.983). If `stopped` but the error returns on macOS/Linux older than v2.1.300, `claude update`
  (l.983). Four messages mean the old process was not stopped, with actions (l.987-992): `could not be verified as the
  daemon, so it was not signalled` (all; check the PID's program; delete `~/.claude/daemon.lock`); `is still running
  after SIGKILL` (macOS, Linux; wait or reboot); `was not sent SIGKILL` (macOS, Linux; check `ps -ww -o args= -p <pid>`,
  `kill -9` only a supervisor); `supervisor (pid=<pid>) is still running` (Windows; `taskkill /PID <pid>`). `Not logged
  in` in a background session: stop the supervisor with `--keep-workers`, within about a minute run `claude agents` from
  a shell where any auth variable such as `CLAUDE_CODE_OAUTH_TOKEN` is set, then `claude respawn <id>` and resend
  (l.996-1002).
- Sizes: about a minute (l.983, l.1002); version floor v2.1.300 (l.983).
- Conditions: platform as listed.
- Cannot do: none stated.
- Depends on: O7b-49.
- Place: "Agent view says the background service did not respond" and "A background session shows `Not logged in`",
  l.975-1002.

## O7b-56. Gateway withheld when a session is woken from another folder (X-289, B15 agent-view.md)
- What it is: `No LLM gateway`: the session "didn't get your gateway `ANTHROPIC_BASE_URL`, so its requests fail. Claude
  Code withheld it because you dispatched, woke, or restarted the session from a directory other than the folder the
  message names" (l.1006), e.g. after `@<repo>` dispatch or `claude attach` from another directory (l.1008).
- Law: fixes (l.1010-1012): shell-exported gateway -> `cd` to the named folder and run the message's `claude respawn
  <id>`, with the supervisor itself started from a shell exporting the same gateway; settings-based gateway -> put
  `ANTHROPIC_BASE_URL` and credential in `~/.claude/settings.json` or the project's `.claude/settings.local.json` `env`
  block, then `claude respawn <id>` from any directory.
- Sizes: none stated.
- Conditions: as above.
- Cannot do: none stated.
- Depends on: O7b-42.
- Place: "A background session shows `No LLM gateway`", l.1004-1012.

## O7b-57. Host-level permissions and idle-stop latency seen by background sessions (X-289, B15 agent-view.md)
- What it is: the background session host is its own process, so OS permissions and idle stops apply to it separately.
- Law: macOS: the host "requests access to protected folders separately from your terminal"; `Operation not permitted`
  on `~/Desktop`, `~/Documents`, `~/Downloads` -> grant Files and Folders or Full Disk Access to the Claude Code entry,
  which can be named for a version such as `2.1.316`, and may need re-granting after an update (l.1016-1018). macOS 15
  and later block local-network access until Local Network permission is granted; first LAN connect triggers the prompt
  (l.1022). Slow after attach: a finished or waiting session unattached "for about an hour" has its process stopped;
  "Attaching starts a fresh process from where it left off and switches to the session immediately while the process
  restarts"; working, paused-on-dialog, and pinned sessions are not stopped this way (l.1026); while starting, the
  transcript tail is shown above a dimmed `Session is starting` note (l.1028). `.claude/worktrees/` filling up: some
  worktree directories stay; "Directories git no longer recognizes don't appear in `git worktree list`, so remove those
  yourself"; otherwise `git worktree remove <path>` (l.1032-1034).
- Sizes: about an hour (l.1026); macOS 15 (l.1022).
- Conditions: platform as stated.
- Cannot do: none stated.
- Depends on: O7b-49, O7b-40.
- Place: l.1014-1034.

## O7b-58. Limitations of agent view (X-289, B15 agent-view.md)
- What it is: the page's own list of limits (l.1038-1042).
- Law: "Rate limits apply: background sessions consume your subscription usage the same as interactive sessions, so
  running ten agents in parallel uses quota roughly ten times as fast as running one" (l.1040). "Sessions are local:
  background sessions run on your machine. They are preserved across sleep but stop if the machine shuts down" (l.1041).
  "Claude-created worktrees are deleted with the session in agent view: commit changes before deleting a session that
  edited files in its own worktree" (l.1042).
- Sizes: ten agents -> roughly ten times the quota rate (l.1040).
- Conditions: research preview (l.1038).
- Cannot do: as stated.
- Depends on: O7b-49, O7b-40.
- Place: "Limitations", l.1036-1042. Related resources (l.1044-1052) name other parallel forms only by link: run agents
  in parallel (subagents, agent teams, worktrees), cross-session messaging ("have your sessions pass findings to each
  other"), agent teams ("coordinate multiple sessions that message each other"), cloud sessions, Projects.

## O7b-59. Version history: when each rule entered, with the failure it replaced (X-289, B15 agent-view.md)
- What it is: "`claude agents` rejects flags it doesn't yet support with an `unknown option` error. The table below lists
  when each flag and behavior was added" (l.1056). Rows that change a mechanism (not only a key), each with its place:
- Law and sizes, by version:
  - v2.1.331: a `/ship` or `/steward` watch does not start in a background session; `/background` does not move a
    session while a watch is on (before, "the session moves and the watch ends") (l.1060-1061).
  - v2.1.299: `--bg` read as a flag only before a bare `--` and outside another flag's value; before, a prompt or reply
    of `--bg` "could start new background sessions over and over instead of delivering the text" (l.1064). `/effort`,
    `/fast` in the dispatch input (l.1063).
  - v2.1.296: a prompt entered as the session moves is stopped or left unsent and kept in history; before, it "kept
    running where you could no longer see it, and a prompt sent right after `←` could run a second time unseen"; a
    prompt typed during `SessionStart` hooks was lost entirely (l.1065).
  - v2.1.295: `Ctrl+C` leaves a self-paced loop's pending wakeup alone, `Esc` stops it; before, "the first `Ctrl+C` could
    end a self-paced loop without saying so" (l.1066). On macOS/Linux an exiting `claude agents` with no supervisor does
    not start one; sessions stop "about a minute later" (l.1067). macOS native installer host path (l.1068).
  - v2.1.290: attach/logs by name; `/model`, `/effort`, `/rename`, `/usage` peek replies run at once; an undeliverable
    `/` reply, or one answering a predefined-choice question while the process runs, is no longer saved (l.1069-1071).
  - v2.1.287: `n:` filter; a command sent as a peek reply runs when the turn ends; exact `/stop` stops at once
    (l.1073-1074).
  - v2.1.281: a `--setting-sources` restriction carries over (before, "the spawned session loaded every settings
    source"); `claude --bg` and restart commands check workspace trust first (l.1075-1076).
  - v2.1.274: an agent view away "for about an hour" can relaunch itself onto a new build after an auto-update, keeping
    dispatch defaults (before, sessions dispatched afterwards "started without those defaults"); a submodule with no
    uncommitted changes does not block a forced worktree removal (l.1077-1078).
  - v2.1.268: refused worktree removal names the cause (hook end, start of stderr); a clean linked worktree under
    `.claude/worktrees/` with "no nested repository inside it, and no other session's record naming it" can be removed
    on a second delete; `←` switches on "the first press that comes at least a second later" (l.1079-1080).
  - v2.1.260: a backgrounded conversation is listed once to other sessions' cross-session agent listing and their
    messages reach the background session, not the old terminal; refusal over unpushed commits names the branch and
    count, and a second delete discards them (l.1081-1082).
  - v2.1.257: `/btw` detach; `--resume <id> --bg` continues in place or copies with a `note:`; dispatch from a `←` view
    takes the target directory's `permissions.defaultMode` first; keybindings; service start recovers from a macOS npm
    self-update and a stale Windows `daemon.lock` "written before the machine last booted, or whose recorded process ID
    now belongs to a different process"; waits "up to two minutes" for an npm update (before "the wait stopped at ten
    seconds"); a pending cross-session message for approval shows `approve message from` on a `Needs input` row; the
    `Ctrl+S` stash is kept with the session (l.1083-1090).
  - v2.1.251: a session not yet in a worktree, and its subagents, can edit inside a linked worktree; a cloud-provider
    gateway is forwarded; a marketplace refresh by another process no longer leaves a starting session "without any of
    that marketplace's skills, agents, hooks, and MCP servers ... for its whole run" (l.1091-1093).
  - v2.1.248: `Shift+Enter` newline, `Ctrl+Enter` dispatch-and-attach; delete succeeds when the worktree's commits are
    already on the local copy of `origin`'s default branch checked out in the main checkout; a session backgrounded with
    `←`/`/background` "holds the `git worktree lock` on its worktree while it runs" (before, "cleanup or `git worktree
    remove` could remove the worktree under the running session"); a session dead "more than 48 hours after its last
    activity" shows as stopped and asks before resuming (before, it "reappeared as a fresh failure sorted to the top" and
    one `Enter` "pulled the weeks-old conversation into the foreground"); a second opener refused; invalid hook output
    named on the row; Windows win32-input-mode keys (l.1094-1100).
  - v2.1.247: Linux/WSL dead host fails "within seconds"; no-output open ends after "about ten seconds" (before, it
    waited "indefinitely") (l.1101).
  - v2.1.246: npm install wait "up to ten seconds" then retry before `EACCES`; quotes the service's first error line;
    one retry if the machine sleeps during service start; "waits about two minutes instead of 45 seconds" for a slow
    new service; service starts from the home directory; `/fork` of a session that itself started as a copy copies the
    full conversation (before, "started the copy with an empty conversation"); opening a just-dispatched session waits
    for its worker; backgrounding the same conversation again numbers the new row (l.1102-1109).
  - v2.1.239: vim `Esc` keeps text (l.1110). v2.1.233: GitLab `!1234` labels; MR URL selects the session (l.1111).
  - v2.1.227: deleting a session "keeps the session and its worktree while another live Claude Code session is running
    inside that worktree directory"; `claude rm` prints `kept <id>` naming the other session's process ID; before,
    deletion "removed the worktree while the other session was still working in it" (l.1112).
  - v2.1.225: `claude agents` shows the workspace trust dialog (before, dispatched sessions "ran in a directory you'd
    never been asked to trust"); mouse hover no longer changes the dispatch target (before it "silently changed the
    directory the next dispatched session started in") (l.1113).
  - v2.1.221: `/status` session kind; `/fork` copy instructed to isolate (own worktree, stay out of the original's,
    branch from the original's when building on it); before, the copy "could end up editing the worktree or checkout the
    original session was still working in" (l.1114).
  - v2.1.219, v2.1.218: `←` confirmation within "two seconds of a deletion that emptied the prompt" and switch only on a
    second press "at least a second later"; `←` inside pasted or scripted input no longer switches; typed draft cancels
    backgrounding; Windows half-second ambiguity (l.1115-1116).
  - v2.1.217: PR badge as hyperlink over SSH/tmux (l.1117).
  - v2.1.216: one-line `/fork` confirmation; unattended `/install-github-app` and `/mcp` list go to `Needs input` (from
    v2.1.208 through v2.1.215 "refused outright"); `--agent` restore with visible warning; `Ctrl+X` twice deletes even
    when the stop fails; a worktree directory that belongs to no git repository can be deleted; agent view double-press
    removes a directory with files (running `WorktreeRemove` for hook-created ones) "unless another session's records
    also name it"; `claude rm` keeps it whenever files remain (l.1118).
  - v2.1.214: an idle `←`/`/background` session with nothing running has its process stopped like any idle session
    (before, it kept "its process and the background service running indefinitely"); cleanup resolved from the worktree,
    not the dispatch directory; reopening restores the conversation even when a transcript-store folder cannot be read
    (l.1119).
  - v2.1.213: terminal-needing commands refused only when nobody is attached (l.1120).
  - v2.1.212: `/fork` copies into a new background session; the forked-subagent behaviour moved to `/subtask`; bare
    `/resume` picker (l.1121-1122).
  - v2.1.211: waking from the session's directory forwards the gateway again; attach to a session with no transcript is
    refused rather than "silently starting a blank conversation under the same session id"; ending a `←`/`/background`
    session's process from outside marks it stopped; "a stop already recorded on disk is honored unless a reply you sent
    is still waiting to be delivered"; "a session restarted after a crash is told it was restarted"; "a restarted `←` or
    `/background` session doesn't resume an interrupted response older than about an hour"; a naming reply that answers
    instead of labelling is discarded; deleting a session whose worktree git no longer recognizes succeeds, leaving the
    directory; a refused delete shows the reason on the row (l.1123).
  - v2.1.210: `claude attach` waits while the service starts or reconnects; footer count on every provider; task list
    carried on `←`; `--effort ultracode` accepted (l.1124).
  - v2.1.208: transcript tail shown while a stopped process starts; an undeliverable reply when the service is
    unreachable "is saved and sent as the session's next prompt"; a replaced binary can still start the supervisor; "A
    supervisor running an older version never restarts an idle session started by a newer version onto its own older
    binary"; deleting keeps the worktree with the row when it has unpushed commits "or another session claims it"
    (l.1125).
  - v2.1.207: peek opens with the truncated sentence, `waiting 3m`; pasted placeholder expands; plan-accept name on the
    row; a session in a worktree keeps its conversation on restart (l.1126).
  - v2.1.206: row summaries no longer truncated "at 64 columns"; after a supervisor version restart idle sessions are
    moved "in the background instead of a few per minute"; deleted sessions cleared from the supervisor's list;
    `CLAUDE_CODE_EXTRA_BODY` reaches sessions (l.1127).
  - v2.1.205: footer counts waiting agents; summaries are the session's own one-line report "instead of a raw tool
    invocation or a `done/total` count"; PR linking extended to `gh` edit/comment/close/ready, to pushes whose local
    branch name does not match, and to output "exceeded the inline limit"; "A turn with no readable text keeps the
    session's previous state instead of flipping it back to `Working`"; `claude attach` "waits up to about 60 seconds for
    a session that's restarting" (l.1128).
  - v2.1.203: gateway forwarded into the same directory when the supervisor shares it; shell `PATH` applied to workers;
    "Pressing `←` while subagents are running waits for them instead of restarting them after ten seconds"; `@` lists
    registered worktrees; effort from `effortLevel` follows later edits; opening a conversation open elsewhere refused;
    a failing `WorktreeCreate` hook outside git no longer blocks edits (l.1129).
  - v2.1.202: `/rename` persists across process restarts (l.1130).
  - v2.1.200: an older version rewriting `roster.json` "preserves fields written by a newer version, matching the
    existing `state.json` guarantee"; unresponsive session restarted and continues the interrupted response;
    `--plugin-dir` after `agents` applies to autocomplete (l.1131).
  - v2.1.199: low-memory note; `/color` carried (l.1132).
  - v2.1.198: notifications and `Notification` hook types; a worktree-isolated session "commits, pushes its own isolated
    branch, never `main` or `master`, and opens a draft pull request when it finishes instead of asking first"; exit
    handoff covers background subagents, "which resume from their transcript on the next wake instead of being reported
    as failed"; `--bg` with `-p` rejected; macOS Local Network prompt (l.1133).
  - v2.1.196: single `←` press backgrounds; bypass disclaimer for `--dangerously-skip-permissions`; default names such as
    `my-app-3f`; "Background shell commands survive the session's process being stopped, restarted, or updated,
    including on Windows", off with `CLAUDE_CODE_DISABLE_BG_EXIT_HANDOFF=1`; "A transcript misread as empty on restart is
    renamed with an `.orphaned-` suffix instead of deleted" (l.1134).
  - v2.1.195: in-flight work carries over on Windows; an older version no longer drops newer `state.json` fields;
    attaching to a stopped session no longer shows a blank screen "for up to five seconds"; "A supervisor that can't
    accept connections exits and releases its lock on its own" (l.1135).
  - v2.1.191: unknown `--agent` name fails the launch "instead of running with the default agent" (l.1136).
  - v2.1.174: sessions "no longer inherit gateway endpoint variables such as `ANTHROPIC_BASE_URL` from the supervisor's
    launch shell; the supervisor supplies a fresh credential snapshot to pre-warmed workers" (l.1137).
  - v2.1.172: `/model` in the dispatch input as a dispatch override (l.1138). v2.1.161: row summaries showed a
    `done/total` count for parallel work items and the peek panel named "the longest-running parallel work item"
    (l.1139; replaced in v2.1.205, l.1128). v2.1.157: `--agent` and the `agent` setting (l.1140). v2.1.145: voice
    dictation (l.1141). v2.1.143: `worktree.bgIsolation` and `--allow-dangerously-skip-permissions` (l.1142). v2.1.142:
    dispatch-default and configuration flags (l.1143). v2.1.141: `--cwd` (l.1144). v2.1.139: "Agent view introduced as
    a research preview" (l.1145).
- Conditions: "If you are on an older Claude Code version, some behavior on this page may differ" (l.1056).
- Cannot do: none stated.
- Depends on: the entries above.
- Place: "Version history", l.1054-1145.
