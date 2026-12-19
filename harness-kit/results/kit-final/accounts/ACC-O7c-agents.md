# Account O7c: AI agent systems as built (kit final design, step 2)

Reader O7c, 10 December 2026. Brief: `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`. Field account checked
first: `research-tree/build/units/kit-redo/FIELD-KIT-agents.md` (first 60 lines read; searched for `B15`,
`sub-agents`, `subagent`, `how-claude-code-works`, `claude-projects`, `cc-docs`: no match, so every entry here is
new to that account). The three texts are Markdown pages of the product documentation (Claude Code docs), read whole
from their own files; they are plain text already, so the line ranges below are those of the `.md` files under
`C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\B\cc-docs\`. Written in the documentation's own
terms; nothing judged or carried over.

| id | key | lines in the plain copy | lines read | entries written |
| - | - | - | - | - |
| X-287 | B15 (how-claude-code-works.md) | 232 | 1-232 (whole) | 17 (O7c-1 to O7c-17) |
| X-285 | B15 (sub-agents.md) | 1510 | 1-1510 (whole) | 39 (O7c-46 to O7c-84) |
| X-290 | B15 (claude-projects.md) | 620 | 1-620 (whole) | 28 (O7c-18 to O7c-45) |

---

# X-287. How Claude Code works (`how-claude-code-works.md`, 232 lines)

## O7c-1. The agentic loop: gather context, take action, verify results (X-287, B15 how-claude-code-works)
- What it is: a task given to Claude is worked "through three phases: **gather context**, **take action**, and
  **verify results**". "These phases blend together"; tools are used throughout. The loop "adapts to what you ask":
  a question may need only context gathering; "A bug fix cycles through all three phases repeatedly"; "A refactor
  might involve extensive verification". "Claude decides what each step requires based on what it learned from the
  previous step, chaining dozens of actions together and course-correcting along the way." The user is part of the
  loop and "can interrupt at any point". The loop is "powered by two components: models that reason and tools that
  act"; "Claude Code is the layer around the model that provides the tools and manages the context the model sees.
  This surrounding layer is what the term agentic harness refers to."
- Law: none stated beyond the three phases and "repeating until task complete" (diagram caption, l.17).
- Sizes: "dozens of actions" chained (l.19). Three phases (l.15).
- Conditions: the phases needed depend on the request (l.19).
- Cannot do: none stated.
- Depends on: O7c-2 (models), O7c-3 (tools), O7c-16 (interrupt).
- Place: "The agentic loop", lines 13-23.

## O7c-2. Model choice by trade-off (X-287, B15 how-claude-code-works)
- What it is: Claude models read and reason about code; "For complex tasks, it breaks work into steps, executes
  them, and adjusts based on what it learns." "Multiple models are available with different tradeoffs. Sonnet
  handles most coding tasks well. Opus provides stronger reasoning for complex architectural decisions." Switched
  with `/model` in a session or `claude --model <name>` at start. "Claude chooses / Claude decides" means the model
  reasoning.
- Law: none stated.
- Sizes: none stated.
- Conditions: Sonnet for "most coding tasks"; Opus for "complex architectural decisions" (l.29).
- Cannot do: none stated.
- Depends on: O7c-1.
- Place: "Models", lines 25-31.

## O7c-3. Tools as the source of agency; each result feeds the next step (X-287, B15 how-claude-code-works)
- What it is: "Without tools, Claude can only respond with text." "Each tool use returns information that feeds back
  into the loop, informing Claude's next decision." Built-in tools fall into five categories: file operations (read,
  edit, create, rename and reorganise), search (pattern, regex content search, explore), execution (shell, servers,
  tests, git), web (search, fetch documentation, look up errors), code intelligence (type errors and warnings after
  edits, definitions, references; "requires code intelligence plugins"). Also tools "for spawning subagents, asking
  you questions, and other orchestration tasks". Worked example for "fix the failing tests": run suite, read error
  output, search source files, read them, edit, run tests again to verify. Extensions on top of the loop: skills
  (what Claude knows), MCP (external services), hooks (automate workflows), subagents (offload tasks).
- Law: "Claude chooses which tools to use based on your prompt and what it learns along the way" (l.49).
- Sizes: five categories (l.37); six-step example (l.51-56).
- Conditions: code intelligence only with its plugins (l.45).
- Cannot do: without tools, text only (l.35).
- Depends on: O7c-1.
- Place: "Tools", lines 33-60.

## O7c-4. What loads at session start: project, terminal, git state, CLAUDE.md, auto memory (X-287, B15 how-claude-code-works)
- What it is: running `claude` in a directory gives access to: files in the directory and subdirectories "plus files
  elsewhere with your permission"; any terminal command; git state ("Current branch, uncommitted changes, and recent
  commit history"); CLAUDE.md ("project-specific instructions, conventions, and context that Claude should know every
  session"; an AGENTS.md can be read "in place of a CLAUDE.md"); auto memory ("Learnings Claude saves automatically as
  you work"); configured extensions (MCP servers, skills, subagents, Claude in Chrome). "Because Claude sees your whole
  project, it can work across it": searches, reads multiple files, makes coordinated edits, runs tests, commits if
  asked; "different from inline code assistants that only see the current file".
- Law: auto memory: "The first 200 lines or 25KB of MEMORY.md, whichever comes first, load at session start while
  auto memory is on" (l.70).
- Sizes: 200 lines or 25 KB of MEMORY.md, whichever first (l.70).
- Conditions: auto memory loads only "while auto memory is on" (l.70); files outside the directory only "with your
  permission" (l.66).
- Cannot do: none stated.
- Depends on: O7c-6 (sessions independent; memory is what carries over).
- Place: "What Claude can access", lines 62-73.

## O7c-5. One loop, three execution environments, several interfaces (X-287, B15 how-claude-code-works)
- What it is: "The agentic loop, tools, and capabilities are the same everywhere"; what changes is where code executes
  and how one interacts. Environments: Local (your machine; default; full access to files, tools, environment); Cloud
  ("Anthropic-managed VMs, or self-hosted environments your organization operates"; offload tasks, repos not held
  locally); Remote Control (your machine, controlled from a browser). Interfaces: terminal, desktop app, IDE
  extensions, claude.ai/code, Remote Control, CI/CD pipelines; "the underlying agentic loop is identical".
- Law: none stated.
- Sizes: three environments (l.81).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7c-1.
- Place: "Environments and interfaces", lines 75-91.

## O7c-6. Session transcript on disk; sessions independent (X-287, B15 how-claude-code-works)
- What it is: "Each message, tool use, and result is written to a plaintext JSONL file under `~/.claude/projects/`",
  which "enables rewinding, resuming, and forking sessions". Claude Code also snapshots the files Claude edits.
  "Sessions are independent. Each new session starts with a fresh context window, without the conversation history
  from previous sessions." Learnings persist across sessions only through auto memory and CLAUDE.md.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: a new session does not carry the previous conversation (l.97).
- Depends on: O7c-4 (memory), O7c-8 (resume and fork), O7c-14 (checkpoints).
- Place: "Work with sessions", lines 93-97.

## O7c-7. Sessions tied to a directory; parallel sessions through git worktrees (X-287, B15 how-claude-code-works)
- What it is: "Each Claude Code conversation is a session tied to your current directory." The `/resume` picker shows
  sessions of the current worktree by default, widened by shortcuts. "Claude sees your current branch's files. When
  you switch branches, Claude sees the new branch's files, but your conversation history stays the same." "Since
  sessions are tied to directories, you can run parallel Claude sessions by using git worktrees, which create
  separate directories for individual branches."
- Law: none stated.
- Sizes: none stated.
- Conditions: parallel sessions need separate directories (worktrees) (l.105).
- Cannot do: a branch switch does not change the conversation history (l.103).
- Depends on: O7c-6.
- Place: "Work across branches", lines 99-105.

## O7c-8. Resume continues the same session; fork copies history to a new one (X-287, B15 how-claude-code-works)
- What it is: `claude --continue` or `claude --resume` "reopens it under the same session ID and appends new messages
  to the existing conversation". "Forking with `--fork-session` or `/branch` copies the history into a new session
  ID, leaving the original unchanged." What happens when one session is open in two terminals is referred to another
  page.
- Law: resume: same ID, append; fork: new ID, copy, original unchanged (l.109).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: the page does not cover the two-terminal case (l.113, referred out).
- Depends on: O7c-6.
- Place: "Resume or fork sessions", lines 107-113.

## O7c-9. The context window fills; automatic compaction into a summary (X-287, B15 how-claude-code-works)
- What it is: the context window "holds your conversation history, file contents, command outputs, CLAUDE.md, auto
  memory, loaded skills, and system instructions". "As you work, context fills up. Claude compacts automatically, but
  instructions from early in the conversation can get lost." Near the limit "It compacts the conversation into a
  summary. The summary keeps your requests and key code snippets, but detailed instructions from early in the
  conversation may be lost." Remedy given: "Put persistent rules in CLAUDE.md". What survives can be steered by a
  "Compact Instructions" section in CLAUDE.md or `/compact` with a focus. `/context` shows what uses space.
- Law: thrash stop: "If a single file or tool output is so large that context refills immediately after each summary,
  Claude Code stops auto-compacting after a few attempts and shows an error instead of looping" (l.138).
- Sizes: "a few attempts" before auto-compaction stops (l.138); no number given.
- Conditions: compaction starts "as you approach the limit" (l.134); stops on thrashing (l.138).
- Cannot do: the summary may lose "detailed instructions from early in the conversation" (l.134).
- Depends on: O7c-4 (CLAUDE.md reloaded as the durable place).
- Place: "The context window" and "When context fills up", lines 115-119 and 132-138.

## O7c-10. Context the harness adds on its own (system reminders) (X-287, B15 how-claude-code-works)
- What it is: "If Claude follows a rule you didn't write, such as adding a `Co-Authored-By` trailer to a commit, the
  rule may have come from a system reminder." Added alongside the user's messages: CLAUDE.md files; the output style's
  instructions; "A note that a file Claude edited earlier has since changed on disk"; commit and pull request
  attribution lines. Switches: `attribution` setting; `includeGitInstructions: false` removes the built-in commit and
  pull request instructions; others under "Turn off the context your agent replaces".
- Law: none stated.
- Sizes: four kinds listed (l.125-128).
- Conditions: each can be changed or removed by the named settings (l.130).
- Cannot do: none stated.
- Depends on: O7c-9.
- Place: "Context Claude Code adds on its own", lines 121-130.

## O7c-11. Deferred tool definitions loaded on demand (tool search) (X-287, B15 how-claude-code-works)
- What it is: "MCP tool definitions are deferred by default and loaded on demand via tool search, so only tool names
  and server instructions consume context until Claude uses a specific tool."
- Law: only names and server instructions in context until use (l.140).
- Sizes: none stated.
- Conditions: "by default" (l.140).
- Cannot do: none stated.
- Depends on: O7c-9.
- Place: "When context fills up", line 140.

## O7c-12. Skills load on demand: description first, body on use (X-287, B15 how-claude-code-works)
- What it is: "Claude sees skill descriptions at session start, but the full content only loads when a skill is
  used." For skills invoked by hand, `disable-model-invocation: true` keeps descriptions out of context "until you
  need them"; for skills not written by the user, `skillOverrides` does the same from settings.
- Law: description at start, full content on use (l.146).
- Sizes: none stated.
- Conditions: the two switches named (l.146).
- Cannot do: none stated.
- Depends on: O7c-9.
- Place: "Manage context with skills and subagents", lines 142-146.

## O7c-13. Subagents keep their tool calls out of the main context; a summary comes back (X-287, B15 how-claude-code-works)
- What it is: "Subagents work in their own context window. A subagent starts fresh unless it's a fork, which starts
  with a copy of your conversation so far. Either way, the subagent's tool calls stay out of your context, and Claude
  gets back a summary when the subagent finishes." Context cost per feature is referred to "context costs" and
  "reduce token usage".
- Law: fresh unless fork; tool calls stay out; summary returned (l.148).
- Sizes: none stated.
- Conditions: fork versus fresh (l.148).
- Cannot do: none stated.
- Depends on: O7c-9; X-285 entries below give the full mechanism.
- Place: "Manage context with skills and subagents", lines 148-150.

## O7c-14. Checkpoints: snapshots of edited files, rewind (X-287, B15 how-claude-code-works)
- What it is: two safety mechanisms: "checkpoints let you undo file changes, and permissions control what Claude can
  do without asking". Claude Code snapshots the files Claude edits; `Esc` twice rewinds to a previous state, or ask
  Claude to undo. "Checkpoints are separate from git and remain available when you resume a conversation."
- Law: none stated.
- Sizes: `Esc` pressed twice (l.158).
- Conditions: "They only cover file changes, and a restore skips symlinked and hard-linked files" (l.160).
- Cannot do: "Actions that affect remote systems (databases, APIs, deployments) can't be checkpointed"; those are
  controlled by permission mode and rules (l.160).
- Depends on: O7c-15.
- Place: "Undo changes with checkpoints", lines 152-160.

## O7c-15. Permission modes and allow rules (X-287, B15 how-claude-code-works)
- What it is: a permission mode "set[s] what Claude can do without asking you"; `Shift+Tab` cycles. **Auto**: "a
  classifier reviews most actions in the background and blocks the risky ones instead of asking you". **Manual**: asks
  before file edits and shell commands. **Accept edits**: edits files and runs common filesystem commands like `mkdir`
  and `mv` without asking, asks for others. **Plan**: "explores and proposes a plan without editing your source
  files". Specific commands can be allowed in `.claude/settings.json` (examples `npm test`, `git status`); settings
  "can be scoped from organization-wide policies down to personal preferences".
- Law: none stated.
- Sizes: version floor: "With Claude Code v2.1.283 or later, it's the built-in starting permission mode for
  interactive terminal and VS Code sessions. On earlier versions, it's the built-in starting permission mode only on
  Pro, Max, Ultra, and Team plans" (l.166). Four modes (l.166-169).
- Conditions: Auto as the starting mode depends on version and plan (l.166).
- Cannot do: none stated.
- Depends on: O7c-14.
- Place: "Control what Claude can do", lines 162-171.

## O7c-16. Interrupt and steer: stop, or queue a correction read within the turn (X-287, B15 how-claude-code-works)
- What it is: `Esc` "to stop Claude immediately. The running tool call is canceled and Claude waits for your next
  instruction"; queued messages are sent next. Typing a correction and `Enter` without stopping: "The message shows as
  queued in the conversation. If Claude is running tool calls, it reads the message as soon as those calls finish,
  within the same turn, and adjusts before its next step."
- Law: queued message read after the running tool calls finish, within the same turn (l.211).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7c-1.
- Place: "Interrupt and steer", lines 206-211.

## O7c-17. Iterate and delegate rather than specify each step (X-287, B15 how-claude-code-works)
- What it is: "When the first attempt isn't right, you don't start over. You iterate." "Think of delegating to a
  capable colleague. Give context and direction, then trust Claude to figure out the details"; example names the
  symptom and the directory (`src/payments/`); "You don't need to specify which files to read or what commands to run.
  Claude figures that out." Setup help: `/init` generates a starter CLAUDE.md; `/doctor` diagnoses installation and
  configuration and can fix them.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7c-1, O7c-3.
- Place: "Work effectively with Claude Code", lines 175-222.

---

# X-290. Let Claude coordinate ongoing work with Projects (`claude-projects.md`, 620 lines)

## O7c-18. A project: one coordinating conversation plus threads that do the work (X-290, B15 claude-projects)
- What it is: "A project is one ongoing conversation where Claude coordinates a stream of related work for you. You
  tell it what needs doing and it starts a thread for each task." "Threads run in parallel"; each is a cloud session
  unless run on the user's computer; "Cloud threads keep going after you close your laptop." Parts: **the project
  conversation**, "one long-running session where Claude acts as the Project coordinator. In that role, Claude takes
  what you send, decides what becomes a thread, and keeps track of every thread it started. It sees what threads
  report back, not every step they take." **Threads**: "the workers. Each is a separate session with its own context
  window that does one piece of work and reports back to the conversation when it finishes. A cloud thread works on its
  own branch and opens a pull request when the work calls for one." **The Overview pane**: all threads and which need
  the user. Feature state: "public beta on Pro, Max, Ultra, Team, and Enterprise plans".
- Law: coordinator sees reports, "not every step they take" (l.61); one thread per piece of work (l.19, l.62).
- Sizes: none stated.
- Conditions: availability by plan and rollout (l.9-17).
- Cannot do: the coordinator does not see threads' steps (l.61). "Cloud threads don't pick up anything from the Claude
  Code setup on your own machine" (l.70).
- Depends on: O7c-20 (what a thread starts with), O7c-26 (Overview).
- Place: lines 5-21 and "How a project is organized", lines 57-74.

## O7c-19. When a project fits and when another form fits better (X-290, B15 claude-projects)
- What it is: "A project is worth creating when the work has a goal that outlasts one session and keeps producing
  tasks." Kinds named: one goal across many repositories (a thread per repository, each with its own pull request);
  an area kept fed (bugs, traces, review requests; a pitfall remembered after one fix is in project memory for the
  next); "A build or migration bigger than a session" ("The work splits into threads that each take a part, decisions
  you ask Claude to remember early on reach the later cloud threads"); work that is not code (uploaded documents,
  write-ups delivered as files). A batch can be sent with "start without asking you to confirm"; part of the work can
  go on a schedule as a cloud scheduled task. Other forms fit better for: one task that fits in a session (a cloud
  session); work where every task needs the user's machine (a local session, or agent view for several); one task
  repeating on a schedule with no conversation (a scheduled task alone); several people steering together in Slack
  (Claude Tag). "A project uses your plan faster than a single session does."
- Law: "goal that outlasts one session and keeps producing tasks" (l.37).
- Sizes: example "find the ten most common integration mistakes" (l.42; an example task, not a limit).
- Conditions: listed at l.37-53.
- Cannot do: see O7c-41 (usage), O7c-43 (limitations).
- Depends on: O7c-18.
- Place: "What you can do with a project" and "When to use a project", lines 23-55.

## O7c-20. What every cloud thread starts with, and what it does not get (X-290, B15 claude-projects)
- What it is: every cloud thread starts with: the project's repositories and files, plus its instructions and memory;
  the `CLAUDE.md` of each project repository "but not the repositories' `.mcp.json` servers or `.claude/settings.json`
  hooks, permission rules, and `env`"; the connectors on the claude.ai account; a cloud environment setting network
  access, environment variables, network secrets and installed tools. Per-item table (l.362-369): `CLAUDE.md`,
  `.claude/CLAUDE.md`, `.claude/rules/` at the root: loaded from every repository at start ("Path-specific rules don't
  load at the start"); skills, agents, commands under `.claude/`: loaded from every repository except in threads that
  skip them; MCP servers in `.mcp.json`: not loaded (use account connectors); permission rules: not applied (approve
  inside the thread or run on own computer); hooks: "Not run. To use your hooks, run the thread on your own computer";
  `env`: not applied (set in the cloud environment).
- Law: the table, l.362-369.
- Sizes: none stated.
- Conditions: hooks and permission rules apply only for a thread on the user's computer (l.367-368, l.270).
- Cannot do: cloud threads do not run repository hooks or apply repository permission rules (l.367-368).
- Depends on: O7c-30 (approval), O7c-31 (thread on own computer), O7c-36 (skills skipped), O7c-37 (environment).
- Place: "How a project is organized" lines 63-70; "What threads pick up from your repositories" lines 358-369.

## O7c-21. Preconditions of access: plan, GitHub, network (X-290, B15 claude-projects)
- What it is: before creating: plan (Pro, Max, Ultra or Team, or an Enterprise seat other than Lite; New project
  button present; Team and Enterprise need an Owner to turn Projects on); GitHub: code on github.com "rather than
  GitHub Enterprise Server, GitLab, or Bitbucket", push access, the Claude GitHub App installed; network, secrets,
  tools from the cloud environment ("The default environment already reaches common package registries"); any MCP
  server shown as connected among the account's connectors. GitHub set-up is mostly once: account connected once, the
  App installed once per repository or once per organization; on an organisation repository "only an organization
  owner can complete the install"; SAML SSO organisations need re-authorising, else their private repositories do not
  appear. Incomplete steps are named in the dialog with a link; **Check again**.
- Law: none stated.
- Sizes: none stated.
- Conditions: as listed, l.89-93, l.150-164.
- Cannot do: other code hosts not covered (l.92).
- Depends on: none.
- Place: "Prerequisites" lines 85-93; "Set up GitHub access" lines 148-164.

## O7c-22. Creating a project; the coordinator's first turn of its own (X-290, B15 claude-projects)
- What it is: from scratch: name; optional one-line goal ("Claude in the conversation works toward it. Without a
  goal, Claude works from the tasks you send"); optional context (repositories, files, folders, Drive folders; "Add
  the repositories most tasks need rather than every one the work might touch"); Project coordinator toggle (off
  makes a classic project). Scope: "one stream of work you'll keep adding to". "On your first project, Claude takes a
  turn of its own as soon as the project is created, unless you send a message first. That turn uses your plan." In it
  Claude may start one thread that "explores the repository and proposes next steps", or post **Setup
  recommendations** (repositories, scheduled tasks, threads), each repository and scheduled task "on by default". From
  an existing cloud session (Pro, Max, Ultra): **Continue as new project** (Claude reads the session and posts setup
  recommendations; the original "keeps running" if mid-turn, "so stop it yourself if you don't want both working at
  once") or into an existing project (a message asks Claude "to read the session and pick up where it left off").
  From a project Claude cannot read the transcript of a session connected while **Require trusted devices** was on.
  Otherwise bring work in by describing it, or by pushing the branch, adding the repository and naming the branch.
- Law: none stated.
- Sizes: goal example "Hold p95 API latency under 200 ms" (l.108; an example).
- Conditions: first-turn behaviour only on the first project, unless the user writes first (l.118).
- Cannot do: Team and Enterprise have no **Continue in project** option (l.127); trusted-devices sessions unreadable
  (l.134).
- Depends on: O7c-18.
- Place: "Create a project" through "Bring a session's work into a project yourself", lines 76-146.

## O7c-23. The first batch: brief first, one small real piece, then widen (X-290, B15 claude-projects)
- What it is: before a batch: (1) write project instructions, "the brief every thread starts from, such as which
  branch to target, how a thread checks its work, and what needs your go-ahead"; (2) "Send one small piece of the real
  work, or start one of the threads Claude suggested", open it when it finishes "to see how it reports back and what
  it did on its branch"; (3) check model and effort for new threads; (4) ask Claude "to propose threads before
  starting them and to run a few at a time, and drop those limits once a few threads come back the way you want".
- Law: none stated beyond the four-step order.
- Sizes: four steps (l.174-177); "a few at a time" (l.177).
- Conditions: limits dropped "once a few threads come back the way you want" (l.177).
- Cannot do: none stated.
- Depends on: O7c-32, O7c-33 (instructions), O7c-29 (tuning).
- Place: "Your first batch", lines 170-177.

## O7c-24. Routing of each message by the coordinator (X-290, B15 claude-projects)
- What it is: "Claude decides where each message you send in the conversation goes": a quick question "usually gets an
  answer in the conversation"; "New work goes to a new thread or to a thread already working in that area, and Claude
  tells you which"; "Several unrelated tasks in one message become separate threads." Misrouting is corrected by
  saying so. "A thread's full results stay in the thread"; files produced are also in the **Context** tab. Sometimes
  Claude proposes threads in a **Suggested threads** list instead of starting them; one button starts all.
- Law: the three routing rules, l.183-185.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: full results are not in the conversation, only in the thread (l.189).
- Depends on: O7c-18.
- Place: "Send work and read results", lines 179-191.

## O7c-25. A cloud thread's branch and pull request, watched with auto-fix (X-290, B15 claude-projects)
- What it is: by default a cloud thread that changes code works on "a new branch, started from the repository's
  default branch"; opens a pull request when asked "and can open one on its own for a bug fix or another concrete
  change"; after it opens, "watches the pull request with auto-fix turned on, whether or not auto-fix is on for your
  other cloud sessions. It pushes fixes when CI fails, addresses review comments, and replies in the thread when checks
  pass and the pull request is ready for you." Changed by saying so in the task or in project instructions.
- Law: none stated.
- Sizes: none stated.
- Conditions: defaults "unless you tell it otherwise" (l.195).
- Cannot do: none stated.
- Depends on: O7c-41 (a watching thread wakes and uses the plan).
- Place: "Review a thread's pull request", lines 193-201.

## O7c-26. Overview: threads grouped by state (X-290, B15 claude-projects)
- What it is: the Overview pane tracks threads; a dot on the closed pane's button "when a thread is waiting on you".
  Desktop notifications by default when Claude posts, a thread errors, or a thread needs input (not while viewing the
  project). **Threads** tab groups: **Ready for review** (pull request open, awaiting review); **Waiting on you** ("need
  your reply or approval, or that failed"); **Working**; **Landing** (pull request queued to merge, or approved with
  auto-merge on); **Idle** (finished, not waiting); **Resolved** ("marked done: by you from the thread's menu, by Claude
  once you've taken the last step, such as merging its pull request, or automatically after a week with no activity").
  Also **Context** (added and produced files) and **Scheduled tasks**.
- Law: the state table, l.211-218.
- Sizes: six groups; automatic resolve "after a week with no activity" (l.218).
- Conditions: notifications per project setting (l.207).
- Cannot do: none stated.
- Depends on: O7c-18.
- Place: "See what needs you in Overview", lines 203-223.

## O7c-27. Steering a thread directly versus through the coordinator (X-290, B15 claude-projects)
- What it is: opening a thread allows reading its messages and current work; steering "by writing in the thread's own
  message box. A message there goes straight to that thread, while a follow-up in the project conversation reaches it
  only when Claude matches the follow-up to that thread"; answering its permission prompt; **Stop** to interrupt.
- Law: direct message goes straight; conversation follow-up only on a match (l.230).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7c-24.
- Place: "Open a thread when you need control", lines 225-232.

## O7c-28. Model per role; context managed for the user (X-290, B15 claude-projects)
- What it is: in **Project settings > General**: **Threads** (model and effort level for new threads; another model
  for one task by asking in the task; a running thread by its own picker) and **Coordinator** (model of the project
  conversation). "You don't manage context windows in a project. Threads compact automatically, and the conversation
  works from recent messages, recent threads, and project memory rather than its full history. Put anything Claude
  should remember in project memory." A thread that outgrows its context shows "Claude ran out of context on this
  turn".
- Law: coordinator context = "recent messages, recent threads, and project memory rather than its full history"
  (l.241).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: the conversation does not work from its full history (l.241).
- Depends on: O7c-32 (memory), O7c-45 (out-of-context message).
- Place: "Choose models and let Claude manage context", lines 234-241.

## O7c-29. Tuning the coordinator by instruction: preferences remembered, not enforced (X-290, B15 claude-projects)
- What it is: the user tells Claude "how many threads to run at once, when to post updates, and when to open pull
  requests". Examples: propose and wait, or start without confirming; "Run at most two threads at a time"; reuse a
  thread for follow-ups; shorter updates or only on finish or block; status on every thread; smaller model; no pull
  request before the plan is seen; "Tell me what's wrong ... and don't fix anything yet"; answer in place. "Claude saves
  preferences like these to project memory on its own and follows them in later cloud threads. They're instructions
  Claude keeps to, not enforced settings, so a thread limit you give this way isn't a hard cap. Add one to project
  instructions when you want it worded exactly and applied to every thread from the start."
- Law: "not enforced settings ... isn't a hard cap" (l.256).
- Sizes: example "at most two threads at a time" (l.248).
- Conditions: exact wording for every thread needs project instructions (l.256).
- Cannot do: a concurrency limit given this way is not enforced (l.256).
- Depends on: O7c-32.
- Place: "Tune how Claude runs a project", lines 243-256.

## O7c-30. Approval lives inside the thread; auto mode (X-290, B15 claude-projects)
- What it is: "When a thread needs your approval, the prompt is inside that thread and the thread waits until you
  answer it there. If you tell Claude in the project conversation to proceed, the thread keeps waiting." "Threads run
  in auto mode when it's available, so most tool calls run without asking you. Cloud threads don't read permission
  rules from a repository's `.claude/settings.json`, so you rely on auto mode and on the approvals you give inside each
  thread."
- Law: approval only in the thread (l.260).
- Sizes: none stated.
- Conditions: auto mode "when it's available" (l.262).
- Cannot do: the coordinator cannot unblock a thread's approval (l.260).
- Depends on: O7c-20.
- Place: "Unblock a thread waiting on approval", lines 258-262.

## O7c-31. A thread on the user's own computer through Remote Control (X-290, B15 claude-projects)
- What it is: for tasks needing "a local database, a device emulator, or an API behind your VPN", the thread is "a
  Claude Code session in a folder on your computer, connected through Remote Control". Compared with a cloud thread it
  uses that machine's files, tools, MCP servers and Claude Code settings "including its hooks and permission rules";
  "Starts with the project's instructions, but not with its memory files loaded"; "Runs only while that computer is
  awake with Remote Control turned on". Connecting: desktop app switch **Let your phone and claude.ai start sessions
  here** with a folder list, or `claude remote-control` in the folder; in a git repository `--spawn worktree` "to give
  each thread there its own worktree instead of the folder itself". Folders outside **Folders Claude can use without
  asking** need an **Allow** card. "Two threads working in one folder at the same time can overwrite each other's
  changes"; **Worktree** option gives the thread its own worktree. Runs in auto mode; if unavailable or off, prompts
  wait in the thread. Another mode via `--settings` with `disableAutoMode: "disable"` and `permissions.defaultMode`
  (`default`, `plan`, `dontAsk`). "The thread pauses while that computer is asleep, and stops if the desktop app or
  `claude remote-control` quits." Option **Keep this computer awake for Remote Control**. After pause or archive of the
  project, a thread on the computer "keeps running" until disconnected.
- Law: none stated.
- Sizes: version floor "Both need Claude Code v2.1.302 or later on that computer" (l.278; again l.611).
- Conditions: Team and Enterprise need Remote Control turned on by an Owner (l.274); awake machine (l.272, l.297).
- Cannot do: memory files not loaded (l.271); concurrent threads in one folder can overwrite each other (l.291).
- Depends on: O7c-20, O7c-30, O7c-39.
- Place: "Run a thread on your own computer", lines 264-300; line 425.

## O7c-32. Standing context: project memory, project instructions, repositories and environment (X-290, B15 claude-projects)
- What it is: "Project memory, project instructions, and the project's repositories, files, and environment carry
  context across threads. You set each one once." **Project memory**: "Notes Claude keeps about the project, such as
  requirements, decisions, and pitfalls, stored as files. Every cloud thread reads the index file `MEMORY.md` when it
  starts and opens the other files when it needs them"; set by asking Claude to remember or forget; editable in
  settings. **Project instructions**: "Text sent to each new thread and to Claude in the project conversation".
  **Repositories, files, environment**: repositories every cloud thread clones, files under `/mnt/project-files`, the
  cloud environment. Project memory is separate from machine auto memory "even though both use a `MEMORY.md` index",
  and from repositories' `CLAUDE.md`: "put instructions about a repository in its `CLAUDE.md` and notes about the
  project in project memory." If memory is off in claude.ai settings, "Claude can't read or save project memory".
- Law: index read at start, other files on need (l.308).
- Sizes: project instructions "up to 16,000 characters" (l.309).
- Conditions: memory requires the claude.ai memory setting on (l.314).
- Cannot do: see O7c-31 (thread on own computer does not load memory files).
- Depends on: O7c-33, O7c-34.
- Place: "Give a project standing context", lines 302-314.

## O7c-33. What a project brief covers; corrections become memory (X-290, B15 claude-projects)
- What it is: "Project instructions are the brief every new thread starts from." A useful brief covers: what the
  project is for; where the work happens (repositories, start branch, pull request naming); "How a thread checks its
  own work before calling it done"; "What to do when something it needs is missing"; "What needs your go-ahead
  first". Example brief: branch from main, one draft pull request per thread; run `make test` and `make lint` and paste
  the summary lines before calling work done; "If you can't reach something you need ... say exactly what's missing in
  your first message and stop. Don't substitute, mock, or guess."; no merge, force-push or CI change without asking.
  Repository-specific rules go in that repository's `CLAUDE.md`. "When you correct a thread, also tell Claude to
  remember the correction: it goes into project memory and later cloud threads start with it."
- Law: none stated.
- Sizes: five items (l.320-324); example target "p95 latency ... under 200 ms" (l.329; an example).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7c-32.
- Place: "Write project instructions", lines 316-337.

## O7c-34. Repositories: added to the project versus pulled in by one thread (X-290, B15 claude-projects)
- What it is: an added repository: "Every cloud thread from then on clones it and starts with its `CLAUDE.md` loaded,
  whether or not the task touches it." Left off: "A cloud thread whose task needs a repository the project doesn't have
  can add it to itself", noted as added to that thread only; "The clone happens partway through the task, so that
  repository's `CLAUDE.md` wasn't there when the thread started. The next thread starts without it." Same
  prerequisites apply. A project needs no repository: threads can research, write documents and run code in their own
  sandbox, delivering files to **Context**. For many repositories: "add the one or two repositories nearly every task
  touches and name the others in project instructions ... Cloud threads then start small and pull in the other
  repositories only for the tasks that need them."
- Law: none stated.
- Sizes: "one or two repositories" (l.348).
- Conditions: thread-added repository is for that thread only (l.344).
- Cannot do: a repository added mid-task has its `CLAUDE.md` absent at thread start (l.344).
- Depends on: O7c-20, O7c-33.
- Place: "Decide which repositories to add", lines 339-348.

## O7c-35. Upload limits for files and folders (X-290, B15 claude-projects)
- What it is: files and folders added in the dialog or with **Add context**. "uploads are copies, so a change you make
  on your computer afterward doesn't reach the project until you upload the file again and choose **Replace**".
- Law: none stated.
- Sizes: "up to 1,000 files and 2 GB at a time, with a single file up to 480 MB" (l.354); "A project holds up to 10
  folders and Google Drive folders combined, and single files don't count toward that limit" (l.355).
- Conditions: hidden files and `node_modules` are not added from folders (l.355).
- Cannot do: uploads do not follow later local changes (l.356).
- Depends on: O7c-32.
- Place: "Add files and folders", lines 350-356.

## O7c-36. Cases where a thread skips repository skills, agents and commands (X-290, B15 claude-projects)
- What it is: "Cloud threads can load each repository's skills, agents, and commands", except: an older thread (start
  a new one); a repository name starting with a dot such as `.github` (run as a Remote Control session, or enable the
  skills on the account); a self-hosted environment (add them to the runner image).
- Law: none stated.
- Sizes: date floor: "if the thread started before October 1, 2026" (l.375).
- Conditions: the three cases, l.375-377.
- Cannot do: as listed.
- Depends on: O7c-20.
- Place: "Threads that skip repository skills", lines 371-377.

## O7c-37. Cloud environment and getting tools into threads (X-290, B15 claude-projects)
- What it is: "Every new cloud thread starts in the project's cloud environment. The environment sets which domains
  threads can reach, which environment variables they have, which network secrets are added to their requests, and
  what the setup script installs before Claude starts." Default environment until one is picked. Internal API, private
  registry or token: "change the environment rather than the project". Cloud threads lack what is installed only on
  the user's machine: skills via the account; plugins via the account; MCP servers via account connectors ("Every cloud
  thread can use all of them with no per-project setup"); command-line tools in the setup script. Turning a connector
  off in a thread "saves that as your account default"; "A cloud thread picks up a connector you add or reconnect
  after the next message you send it."
- Law: none stated.
- Sizes: none stated.
- Conditions: some self-hosted threads excepted (l.389).
- Cannot do: machine-only installs absent from cloud threads (l.387).
- Depends on: O7c-20.
- Place: "Choose an environment for threads" and "Get skills, plugins, connectors, and tools into threads", lines
  379-394.

## O7c-38. Project settings: changes reach new threads only (X-290, B15 claude-projects)
- What it is: settings changed in the web or desktop app, "not in `settings.json`". "Changes to instructions,
  repositories, and environment in Project settings reach new threads, not threads already running." Table: name, icon,
  goal; Coordinator model; Threads model and effort; Project instructions; Project repositories; Cloud environment;
  Usage ("Token use by thread"); Memory; "Continue threads automatically when usage limits reset" ("On by default");
  Restart Claude; Pause; Archive, Delete.
- Law: changes reach "new threads, not threads already running" (l.400).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: running threads do not take changed settings (l.400).
- Depends on: O7c-39, O7c-41.
- Place: "Project settings reference", lines 396-415.

## O7c-39. Pause, archive, delete (X-290, B15 claude-projects)
- What it is: **Pause** "interrupts the project conversation and every running cloud thread, and blocks new threads,
  scheduled task runs, and messages until you resume it"; a paused thread continues when sent a message after resume.
  **Archive** hides the project and archives its cloud threads, "which stops any that were running or watching a pull
  request"; scheduled tasks do not run; after **Unarchive** the user tells Claude which work to pick up. **Delete**
  "permanently removes the project along with its threads, its memory, and its files"; branches and pull requests on
  GitHub unaffected. A thread on the user's computer keeps running after pause or archive.
- Law: none stated.
- Sizes: none stated.
- Conditions: as above.
- Cannot do: delete "can't be undone" (l.423); pause and archive do not stop a thread on the user's computer (l.425).
- Depends on: O7c-31.
- Place: "Pause, archive, or delete a project", lines 417-425.

## O7c-40. Turning Projects on and off for an organisation (X-290, B15 claude-projects)
- What it is: an Owner turns on three settings "in this order: **Cloud sessions**, **Chat and Cowork unified**, and
  **Project coordinator**". Not available with HIPAA, Zero Data Retention, customer-managed encryption keys, some custom
  retention settings. Enterprise seats other than **Lite**. Custom roles need six permissions (Chat: Chat, Code
  execution and file creation, Chat and Cowork unified, Projects; Claude Code: Claude Code, Claude Code cloud sessions);
  a role on **All generally available** also needs **Projects** "because Projects are in beta". Classic projects are
  kept; an upgrade copies instructions, files and memory to a new project with `UPGRADE-NOTES.md` listing what was
  skipped, and archives the original. Turning **Project coordinator** off: members can open, read, pause, archive and
  delete but "can't send messages or start threads"; scheduled tasks skip runs; "threads that are already running
  aren't interrupted" (stop by pausing projects, or quitting the app or `claude remote-control`).
- Law: the order of the three settings (l.429).
- Sizes: three settings (l.429); six permissions (l.460).
- Conditions: organisation requirements, l.449-456.
- Cannot do: turning the coordinator off does not interrupt running threads (l.488).
- Depends on: O7c-39.
- Place: "Turn Projects on for your organization" through "Keep Projects off on a Team plan", lines 427-495.

## O7c-41. Usage: what draws on the plan, waiting at a limit, and reducing it (X-290, B15 claude-projects)
- What it is: "A thread that stops at your plan's limit waits and by default continues on its own when the limit
  resets. Its work then counts against your next usage window." "You reach your usage limits sooner with a project than
  with a single session". Draws: running threads ("each is a full session, and several can run at once"); the
  conversation ("Claude uses tokens of its own reading what threads report and deciding what to do next"); threads
  watching a pull request ("an idle thread wakes up and uses your plan again when CI fails or a review comment
  arrives"). "An idle project uses your plan only when something wakes it". Reduce: "When a thread has been idle longer
  than the cache lifetime, ask Claude to start a fresh thread for new work. The idle thread re-reads its whole
  conversation when a follow-up reaches it, so a fresh thread can use less"; smaller model or lower effort; fewer
  threads at a time; answer small questions in place. **Usage** shows token use by thread and by the conversation.
  Limit stop: "When a thread or the project conversation stops at your plan's five-hour or weekly limit, it waits and by
  default continues on its own when the limit resets"; the auto-continue setting is project-wide and must be turned off
  before the reset. "Additional usage credits are required" when a request needs "a model or context size your plan
  doesn't include".
- Law: idle thread "re-reads its whole conversation when a follow-up reaches it" (l.519).
- Sizes: "five-hour or weekly limit" (l.584); cache lifetime referred to another page, no figure here (l.519).
- Conditions: auto-continue on by default (l.412, l.499, l.584).
- Cannot do: none stated.
- Depends on: O7c-25, O7c-38.
- Place: "Usage and cost" lines 497-521; troubleshooting lines 582-590.

## O7c-42. How a project differs from neighbouring parallel forms (X-290, B15 claude-projects)
- What it is: "running work in parallel is not by itself what a project is for. In a project, Claude starts and tracks
  the sessions instead of you, and each one starts from the same instructions." Claude Tag: Slack channel, anyone gives
  work, everyone steers, admin-set connections. Cloud sessions: every thread is one unless run on the machine.
  Scheduled tasks: created from a project they run as threads in it. Remote Control: used to run a thread on the
  computer. Local sessions and agent view: started by the user, outside projects; agent view tracks several "and you
  still start each one and give it its task yourself". Worktrees: give each local session its own working copy; "Cloud
  threads don't need them: each clones its repositories into its own cloud sandbox and works on its own branch". Agent
  teams: "one session that starts teammate sessions for a single task ... and ends with that task". Subagents: run
  "inside one session, does a side task in its own context window, and returns a summary to that session. A project's
  threads are whole sessions ... and a thread can still use subagents for its own side tasks." Classic projects group
  conversations and reference files without threads or coordinator.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7c-18.
- Place: "How projects relate to other Claude Code features" and "Classic projects", lines 523-542.

## O7c-43. Limitations: surfaces, sandbox pause, ownership, no moves (X-290, B15 claude-projects)
- What it is: available at claude.ai/code, desktop and mobile apps, "not in the terminal CLI, the VS Code extension, or
  the JetBrains plugin", nor through Bedrock, Google Cloud's Agent Platform or Microsoft Foundry. Threads are cloud
  sessions or Remote Control sessions. "A cloud thread's sandbox pauses between turns and resumes when the thread
  continues. If the sandbox can't be resumed, the thread continues from a fresh clone, so uncommitted changes can be
  lost. On long tasks, ask Claude to commit and push work in progress." "A project belongs to one user." "A thread
  belongs to the one project that started it"; no move, copy or stand-alone; no merge of two projects. A session
  started on the user's machine cannot be added, only its work brought in.
- Law: sandbox not resumable -> fresh clone -> uncommitted changes may be lost (l.549).
- Sizes: none stated.
- Conditions: as listed.
- Cannot do: as listed (l.546-551).
- Depends on: O7c-18.
- Place: "Limitations", lines 544-551.

## O7c-44. Stuck and stalled threads: diagnosis from the setup, not the task (X-290, B15 claude-projects)
- What it is: "Claude doesn't post each step a thread takes, so a thread that shows as running with no new messages in
  the project conversation is usually still working." A new cloud thread provisions its environment first, so the first
  update "takes a moment". "When several threads come back having assumed something wrong, worked around missing
  access, or stopped with 'blocked', the cause is usually the same gap in the project's setup rather than a problem with
  each task." Procedure: (1) ask the coordinator "For every open thread, list what you asked it to do, what it assumed
  or couldn't reach, and what it's waiting on" (Claude reads each thread); (2) resolve or redirect threads started from a
  wrong assumption (branch and pull request stay on GitHub); (3) "Fix the gap once, in project instructions or the
  environment, then send one thread before sending the rest of the work again as new threads."
- Law: several threads failing alike -> one setup gap (l.563).
- Sizes: three steps (l.565-567).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7c-32, O7c-33, O7c-37.
- Place: "A thread looks stuck" and "Threads guessed or stalled instead of asking", lines 557-567.

## O7c-45. Failure messages and their next step: restart, access, context, turn cap, version (X-290, B15 claude-projects)
- What it is: "Claude's replies aren't getting through": **Restart Claude**; "any reply it was in the middle of writing
  is lost, and threads aren't affected". Repository access: "Couldn't start the session ..." before start (App not
  installed, suspended or unlinked); "Unable to access your repository" when a clone fails; after the fix, start a new
  thread for the same work. Lost contact with the folder: computer asleep or app quit; wake it, restart. Table:
  transient GitHub reach failure (wait, new thread); push access and environment existence; setup proposal newer than
  the app; environment removed (applies to new threads); setup script failed (fix, new thread so the script runs
  again); "Claude ran out of context on this turn": "The thread filled its context window. If the message says the
  thread continues in a fresh session, it carries on by itself; otherwise ask Claude ... to start a new thread for the
  remaining work"; "Claude is out of date on your device"; "Reached the turn limit": "The thread reached the cap on
  agentic turns that `CLAUDE_CODE_MAX_TURNS` sets. Send another message to continue, or raise or remove that variable".
- Law: none stated.
- Sizes: version floor "Claude Code v2.1.302 or later" (l.611); turn cap set by `CLAUDE_CODE_MAX_TURNS`, no default
  figure given (l.612).
- Conditions: as listed in the table, l.603-612.
- Cannot do: a restart loses the reply in progress (l.571).
- Depends on: O7c-31, O7c-37.
- Place: "Claude's replies aren't getting through" through "Other messages", lines 569-612.

---

# X-285. Create custom subagents (`sub-agents.md`, 1510 lines)

## O7c-46. A subagent: a side task in its own context window, returning only a summary (X-285, B15 sub-agents)
- What it is: "Subagents are specialized AI assistants that handle specific types of tasks. Use one when a side task
  would flood your main conversation with search results, logs, or file contents you won't reference again: the
  subagent does that work in its own context and returns only the summary. Define a custom subagent when you keep
  spawning the same kind of worker with the same instructions." "Each subagent runs in its own context window with a
  custom system prompt, specific tool access, and independent permissions. It also sends its own requests, which count
  toward the same usage limits as your main conversation. When Claude encounters a task that matches a subagent's
  description, it delegates to that subagent". Uses listed: preserve context; enforce constraints (limit tools); reuse
  configurations (user-level); specialise behaviour; "Control costs by routing tasks to faster, lower-cost models like
  Haiku". "Claude uses each subagent's description to decide when to delegate tasks." "Subagents work within a single
  session"; many independent sessions are background agents, message-passing sessions are cross-session messaging, a
  supervised team is agent teams.
- Law: delegation on a match between task and `description` (l.11, l.25).
- Sizes: "When the combined descriptions of your subagents, except the built-in ones, exceed 15,000 tokens, Claude
  Code shows a warning at startup with the total token count" (l.27). Remedy: trim `description`, "move detail into
  each subagent's system prompt, which only loads when that subagent runs" (l.27).
- Conditions: subagent requests count toward the same usage limits as the main conversation (l.11).
- Cannot do: works only within a single session (l.15).
- Depends on: O7c-49 (definition file), O7c-56 (model).
- Place: lines 5-27.

## O7c-47. Built-in subagents: Explore, Plan, general-purpose and helpers (X-285, B15 sub-agents)
- What it is: built-ins "Claude automatically uses when appropriate. Each inherits the parent conversation's permission
  rules; most run with a restricted tool set." "Explore and Plan start without your CLAUDE.md files and the git status
  snapshot to keep research fast and inexpensive." **Explore**: "fast, read-only agent optimized for searching and
  analyzing codebases"; model: the parent's; under a Fable parent it runs on the Opus that the `opus` alias resolves to
  (subscription, Console, LLM gateway) or stays on Fable (Bedrock, Agent Platform, Foundry, Claude Platform on AWS,
  Claude apps gateway); tools read-only, Write and Edit denied; a user or project subagent named `Explore` overrides it
  "and keeps its own `model` field, so define one with `model: haiku` to run exploration on a lower-cost model". Claude
  specifies a thoroughness level: "**quick** for targeted lookups, **medium** for balanced exploration, or **very
  thorough** for comprehensive analysis". **Plan**: research agent in plan mode, inherits the parent's model unless
  `CLAUDE_CODE_SUBAGENT_MODEL` is forced; read-only; "so that exploration output stays in a separate context window
  while the main conversation remains read-only". **General-purpose**: "complex, multi-step tasks that require both
  exploration and action"; parent's model by default; every tool available to subagents; used when the task needs
  exploration and modification, complex reasoning, "or multiple dependent steps". **Other**: `claude` (catch-all, no
  model of its own, default for a dispatched background session), `statusline-setup` (Sonnet), `claude-code-guide`
  (Haiku), `web-fetch` (Haiku, or the starting conversation's model when it cannot use Haiku).
- Law: delegation rules per agent, l.47, l.59, l.69.
- Sizes: three thoroughness levels (l.49); model per helper (l.77-80).
- Conditions: Explore's model depends on how the user connects (l.39-41).
- Cannot do: Explore and Plan cannot write or edit (l.42, l.56).
- Depends on: O7c-56, O7c-57.
- Place: "Built-in subagents", lines 29-80.

## O7c-48. Switching built-ins off; `subagent_type` required without a fallback (X-285, B15 sub-agents)
- What it is: built-ins are registered by default in interactive sessions. To restrict: a type in `permissions.deny`;
  deny the `Agent` tool to stop all delegation; `CLAUDE_CODE_DISABLE_EXPLORE_PLAN_AGENTS=1` removes only Explore and Plan
  ("Claude reads and explores files directly instead of delegating to them"); in non-interactive mode and the Agent SDK
  `CLAUDE_AGENT_SDK_DISABLE_BUILTIN_AGENTS=1` removes all built-ins. "An Agent tool call that omits `subagent_type`
  fails with `subagent_type is required` when the session has no `general-purpose` subagent to fall back on."
- Law: none stated.
- Sizes: version floor for the Explore/Plan switch: "Requires Claude Code v2.1.198 or later" (l.86).
- Conditions: as listed (l.84-89).
- Cannot do: none stated.
- Depends on: O7c-47, O7c-68.
- Place: lines 82-91.

## O7c-49. A subagent is a Markdown file: frontmatter configures, body is the system prompt (X-285, B15 sub-agents)
- What it is: "Subagents are Markdown files with YAML frontmatter." Created by asking Claude or writing the file;
  quickstart writes `~/.claude/agents/code-improver.md` with `name`, `description`, `tools`, `model` and a prompt. In
  the transcript a delegation shows as a row such as `code-improver(Suggest code improvements)`. "If Claude can't find
  the new subagent, restart Claude Code and try again." "The body becomes the system prompt that guides the subagent's
  behavior. Subagents receive this system prompt plus basic environment details like the working directory, not the
  Claude Code system prompt." In non-interactive mode `--append-subagent-system-prompt` appends text to every subagent's
  system prompt, nested ones included, except a fork ("which reuses the conversation's own prompt");
  `--append-subagent-system-prompt-file` for long text. `/agents` now prints a reminder; on v2.1.197 and earlier it
  opened a wizard with **Running** and **Library** tabs.
- Law: system prompt = body + basic environment details, not the Claude Code system prompt (l.266).
- Sizes: version floors: `--append-subagent-system-prompt` "Requires Claude Code v2.1.205 or later"; the file flag
  "v2.1.261 or later" (l.268); wizard "v2.1.197 and earlier" (l.147).
- Conditions: append flags only in non-interactive mode (l.268).
- Cannot do: a fork does not take the appended text (l.268).
- Depends on: O7c-50, O7c-54.
- Place: "Quickstart" lines 93-147; "Write subagent files" lines 241-268.

## O7c-50. Scope and priority of definitions; nearest wins; identity from `name` (X-285, B15 sub-agents)
- What it is: "A subagent's file location determines who it's available to, and its frontmatter determines what it
  can do." "When multiple subagents share the same name, Claude Code uses the one from the higher-priority location."
  Table: managed settings (organisation-wide, priority 1, highest); `--agents` CLI flag (current session, 2);
  `.claude/agents/` (current project, 3); `~/.claude/agents/` (all your projects, 4); plugin's `agents/` (where enabled,
  5, lowest). Project subagents "are discovered by walking up from the current working directory, so every
  `.claude/agents/` between there and the repository root is scanned. When more than one of these nested directories
  defines the same `name`, Claude Code uses the definition closest to the working directory." `--add-dir` also loads
  that directory's `.claude/agents/`. Scans are recursive; "The subdirectory path doesn't affect how a subagent is
  identified or invoked, because identity comes only from the `name` frontmatter field." Two files in one directory with
  one name: "Claude Code loads only one of them"; `/doctor` reports it. In a plugin a subfolder is part of the scoped
  identifier (`agents/review/security.md` in `my-plugin` registers as `my-plugin:review:security`). Managed definitions
  override project and user ones of the same name. Plugin subagents "don't support the `hooks`, `mcpServers`, or
  `permissionMode` frontmatter fields" ("For security reasons"; ignored); `permissions.allow` rules for them apply "to
  the entire session". A subagent definition can be reused as an agent-team teammate.
- Law: priority 1 to 5 (l.157-163); nearest directory wins among nested project directories (l.167).
- Sizes: five locations and priorities (l.159-163).
- Conditions: duplicate names in one directory: only one loaded (l.177).
- Cannot do: plugin subagents cannot carry hooks, MCP servers or a permission mode (l.235).
- Depends on: O7c-49.
- Place: "Choose the subagent scope", lines 149-179 and 229-239.

## O7c-51. Session-only definitions passed as JSON (`--agents`) (X-285, B15 sub-agents)
- What it is: "CLI-defined subagents are passed as JSON when launching Claude Code. They exist only for that session
  and aren't saved to disk, making them useful for quick testing or automation scripts." Several in one call. Each
  top-level key is an agent's name (not starting with `-`); fields: `prompt` (system prompt; may be empty; an empty
  `prompt` with no `memory` selected via `--agent` leaves the session's system prompt unchanged) and the frontmatter
  fields `description`, `tools`, `disallowedTools`, `model`, `permissionMode`, `mcpServers`, `hooks`, `maxTurns`,
  `autoCompactWindow`, `skills`, `initialPrompt`, `memory`, `effort`, `background`, `omitClaudeMd`, `isolation`;
  `color` and `experimental` "are ignored rather than rejected". In non-interactive mode `--agents` accepts a path to a
  JSON file ("for definitions too large to pass on the command line"); "In an interactive session, Claude Code refuses
  a file path."
- Law: none stated.
- Sizes: version floors: file form "requires Claude Code v2.1.281 or later" (l.219); empty `prompt` "v2.1.281 or
  later" (l.223).
- Conditions: file path only in non-interactive mode (l.219).
- Cannot do: definitions are not saved to disk (l.181).
- Depends on: O7c-50, O7c-54.
- Place: lines 181-227.

## O7c-52. Definitions reloaded on change without restart (X-285, B15 sub-agents)
- What it is: "Claude Code watches `~/.claude/agents/` and `.claude/agents/`. When you add or edit a subagent file on
  disk, or ask Claude to write one for you, Claude Code detects the change within a few seconds and the next delegation
  uses the updated definition, with no restart needed."
- Law: the next delegation uses the updated definition (l.247).
- Sizes: "within a few seconds" (l.247).
- Conditions: restart still needed for `.claude/agents/` inside `--add-dir` directories (not watched); "Sessions
  started with `--disable-slash-commands` don't watch these directories at all" (l.251-252).
- Cannot do: as in conditions.
- Depends on: O7c-50.
- Place: note at lines 245-252.

## O7c-53. Working directory and worktree isolation, enforced on commands (X-285, B15 sub-agents)
- What it is: "A subagent starts in the main conversation's current working directory. Within a subagent, `cd`
  commands don't persist between Bash or PowerShell tool calls and don't affect the main conversation's working
  directory." `isolation: worktree` gives "an isolated copy of the repository"; its Bash and PowerShell commands run in
  the worktree; "A command whose working directory resolves to your main checkout instead, for example because the
  worktree directory was removed while the subagent was running, fails with an error." The check covers the whole
  repository launched from, and the main checkout of a linked worktree. Bash commands are also checked: "It blocks a
  command that redirects git into the main checkout"; "It refuses a command when it can't verify from the command text
  that any git the command runs stays inside the worktree, for example when the command name is computed at runtime."
  PowerShell gets only the working-directory check; Monitor commands get both. When the main conversation itself runs
  in a worktree, the same checks apply "to every subagent it spawns, including subagents without `isolation:
  worktree`". The worktree copy by default "branches from your default branch rather than the parent session's `HEAD`";
  Claude Code "can remove the worktree if the subagent makes no changes" (l.313).
- Law: commands resolving outside the worktree fail; unverifiable git refused (l.272, l.278-279).
- Sizes: two command checks (l.276-279).
- Conditions: PowerShell only the directory check (l.281).
- Cannot do: none stated beyond the above.
- Depends on: O7c-54.
- Place: lines 270-285 and table row `isolation`, line 313.

## O7c-54. Frontmatter fields, with their limits and version floors (X-285, B15 sub-agents)
- What it is: "Only `name` and `description` are required." "Multi-word field names use camelCase ... and must match
  the table exactly: Claude Code ignores a field it doesn't recognize without reporting an error." `claude --debug`
  logs at `~/.claude/debug/<session-id>.txt` name unrecognised fields ("does not recognize or apply"). Fields: `name`
  (unique identifier; hooks receive it as `agent_type`; no `:`); `description` ("When Claude should delegate");
  `tools` (inherits every subagent tool if omitted; if none resolves the subagent "usually fails to launch");
  `disallowedTools`; `model` (`sonnet`, `opus`, `haiku`, `fable`, a full ID, or `inherit`); `permissionMode`
  (`default`, `acceptEdits`, `auto`, `dontAsk`, `bypassPermissions`, `plan`, `manual` alias); `maxTurns` ("Maximum
  number of agentic turns before the subagent stops. When the subagent reaches the limit, Claude Code returns its output
  marked as partial, and Claude can resume it to continue"); `autoCompactWindow`; `skills` (preload full content);
  `mcpServers`; `hooks`; `memory` (`user`, `project`, `local`); `background`; `omitClaudeMd` (start without user,
  project and local CLAUDE.md; managed policy files still load; "Use it for subagents that take everything they need
  from the delegation prompt"); `effort` (`low`, `medium`, `high`, `xhigh`, `max`; overrides session effort, not
  `CLAUDE_CODE_EFFORT_LEVEL`); `isolation` (`worktree`); `color` (eight values); `initialPrompt` (first user turn when
  run as the main session agent); `experimental` (`cacheTtl` `5m` or `1h`, inside the map, not top level).
- Law: unknown fields ignored silently (l.291).
- Sizes: `name` "at most 256 characters" (l.298); debug log names "up to five top-level fields" (l.293), "Requires
  Claude Code v2.1.296 or later" (l.293); `maxTurns` partial marking "requires Claude Code v2.1.246 or later" (l.304);
  `autoCompactWindow` "a token count of `100000` or more. Requires Claude Code v2.1.296 or later" (l.305); `omitClaudeMd`
  "Requires Claude Code v2.1.271 or later" (l.311); `cacheTtl` `5m` or `1h`, "ignores `1h` while your Claude
  subscription is using usage credits", "Requires Claude Code v2.1.248 or later" (l.316); eight colours (l.314); five
  effort levels (l.312).
- Conditions: `omitClaudeMd` ignored when the agent runs as the main session agent (l.311); `mcpServers`, `hooks`,
  `permissionMode`, `initialPrompt` ignored for plugin subagents (l.303-315).
- Cannot do: a misspelled field gives no error (l.291).
- Depends on: O7c-49.
- Place: "Frontmatter reference", lines 287-327.

## O7c-55. Definition files that are skipped, and checking a directory (X-285, B15 sub-agents)
- What it is: a file in a project, user, managed or `--add-dir` `agents` directory is skipped when: no `name` ("treats
  the file as documentation"); the opening `---` is not the first line (no frontmatter, documentation); a `name` that
  starts with `-`, contains `:` or is longer than 256 characters (skipped, error in debug log); a `name` without
  `description` (skipped, reason logged); YAML that does not parse (no fields read, skipped, parse error logged). A
  plugin subagent without `name` or with unparsable frontmatter "still loads, under its filename". `claude plugin
  validate` on a directory finds unparsable frontmatter, checks only the named directory, and "doesn't flag a file whose
  frontmatter parses but has no `name`".
- Law: the five skip rules (l.333-337).
- Sizes: 256 characters (l.335).
- Conditions: as listed.
- Cannot do: the validator misses parsed files without `name` (l.345).
- Depends on: O7c-54.
- Place: "Subagent files Claude Code skips", lines 329-345.

## O7c-56. Which model a subagent runs on: precedence order (X-285, B15 sub-agents)
- What it is: "By default, a subagent you define runs on the same model as the conversation that starts it." Values:
  alias (`sonnet`, `opus`, `haiku`, `fable`), full ID (e.g. `claude-opus-5-5`, `claude-sonnet-5`), or `inherit`.
  Precedence, first applying: "1. The per-invocation `model` parameter ... On an Agent tool call, the parameter takes a
  model alias, not a full model ID or `inherit`. 2. The `model` field in the subagent's definition, including `inherit`
  3. The `CLAUDE_CODE_SUBAGENT_MODEL` environment variable 4. The main conversation's model, or the spawning subagent's
  model for a nested subagent". A passed alias is kept on resume or follow-up. A mod's `agent.spawn` hook model replaces
  the per-invocation parameter. `CLAUDE_CODE_SUBAGENT_MODEL` alone does not change Explore and Plan.
- Law: the four-step order (l.357-360).
- Sizes: four levels (l.357-360).
- Conditions: alias only on the Agent tool call parameter (l.357).
- Cannot do: none stated.
- Depends on: O7c-57.
- Place: "Choose a model", lines 347-364.

## O7c-57. Nested subagents' model; forcing one model on all (X-285, B15 sub-agents)
- What it is: a nested subagent "runs on the model of its parent, the subagent that spawned it" unless its `model` is
  set. Example: main on Opus starts a reviewer on Haiku; subagents the reviewer spawns run on Haiku when they have
  `model: inherit` or no field, when they are Explore, Plan or general-purpose, or a fork. `/tasks` names each running
  subagent's model and effort. Forcing: `CLAUDE_CODE_SUBAGENT_MODEL` plus `CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1` applies
  one model "to every subagent, teammate, and workflow agent"; while on, the `model` field is ignored "and Claude can't
  pass a model when it starts a subagent"; a fork and a skill run in a subagent with `model: inherit` still run on their
  parent's model. Only `..._FORCE` set: subagents run on the main conversation's model, except Explore on its listed
  model.
- Law: nested default = parent subagent's model (l.368).
- Sizes: version floors: `/tasks` model display "Requires Claude Code v2.1.242 or later" (l.378); forcing "Requires
  Claude Code v2.1.257 or later" (l.382).
- Conditions: as listed (l.397-402).
- Cannot do: none stated.
- Depends on: O7c-56.
- Place: lines 366-402.

## O7c-58. Alias version resolution and allowlist substitution (X-285, B15 sub-agents)
- What it is: an alias runs on the version it points to, except a family alias runs on the parent's model when the
  parent is of the same family ("if your main conversation runs on `claude-opus-4-7`, a subagent with `model: opus` runs
  on that version too"; set a full ID for another version) or the family is unknown (only `opus` on a non-Anthropic-API
  provider; set `ANTHROPIC_DEFAULT_OPUS_MODEL`). If an `availableModels` allowlist blocks a subagent's model (not
  `web-fetch`), it runs on the first applying: the newest permitted version of a blocked family alias (where supported);
  `CLAUDE_CODE_SUBAGENT_MODEL` under the same rules; the main conversation's or spawning subagent's model. A top-level
  interactive subagent gets a warning naming requested and replacement models.
- Law: the two exceptions (l.408-409); the three-step fallback (l.415-417).
- Sizes: none beyond the order.
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: O7c-56.
- Place: lines 404-419.

## O7c-59. Thinking and effort level of a subagent (X-285, B15 sub-agents)
- What it is: "Subagents inherit your main conversation's extended thinking configuration. There is no per-subagent
  thinking setting." Effort: the `effort` field; a per-invocation `effort` parameter for a non-fork subagent "overrides
  the `effort` field and stays in effect when the subagent is resumed"; `CLAUDE_CODE_EFFORT_LEVEL` "takes precedence
  over both". Without field or parameter, a subagent other than a fork, forked skill or teammate runs at the first of:
  `CLAUDE_CODE_EFFORT_LEVEL`; the spawning subagent's `effort` or a level set only for the current turn (e.g. a skill's
  `effort`); `CLAUDE_CODE_SUBAGENT_EFFORT`. "With none of these, a subagent on the main conversation's model runs at the
  level you pick in the session ... On another model, that level doesn't apply."
- Law: the precedence orders, l.429 and l.435-439.
- Sizes: version floor: per-invocation parameter "requires Claude Code v2.1.292 or later" (l.429).
- Conditions: session level applies only when on the main conversation's model (l.439).
- Cannot do: no per-subagent thinking setting (l.423).
- Depends on: O7c-54.
- Place: "Extended thinking in subagents" and "Choose an effort level", lines 421-439.

## O7c-60. Which tools a subagent inherits: two filters (X-285, B15 sub-agents)
- What it is: "Subagents inherit the built-in tools and MCP tools available in the main conversation, narrowed by two
  filters. The first removes a short list of tools from every subagent. The second reduces the built-in tool set for
  subagents that run in the background, which is the default." "Forks skip both filters and receive their parent
  conversation's exact tool pool." First filter removes, "even when listed in the `tools` field": `Agent` at the depth
  limit (in a fork it stays listed but errors); `AskUserQuestion`; `EndConversation`; `EnterPlanMode`; `ExitPlanMode`
  unless `permissionMode` is `plan`; `propose_skills`; `ScheduleWakeup`; `WaitForMcpServers`; `Workflow`. Background
  subagents keep every MCP tool, `SubagentHandback` if they report through it, and `Read`, `Grep`, `Glob`, `LSP`,
  `Bash`, `PowerShell`, `Edit`, `Write`, `NotebookEdit`, `WebFetch`, `WebSearch`, `TodoWrite`, `Skill`, `ToolSearch`,
  `EnterWorktree`, `ExitWorktree`, `Monitor`, `TaskStop`, `SendMessage`, `Artifact`, `ListPlugins`, `ListSkills`,
  `SearchPlugins`, `SearchSkills`, `REPL`. "Don't rely on other built-in tools in a background subagent: Claude Code
  removes most of them ... The removal reports no error unless it leaves the `tools` list resolving to nothing."
  `ListAgents`: a foreground subagent inherits it where cross-session messaging is on; a background one does not.
  Agent-team teammates also keep `TaskCreate`, `TaskGet`, `TaskList`, `TaskUpdate`, `CronCreate`, `CronDelete`,
  `CronList`. Where reading goes through the `web-fetch` subagent, the main conversation, forks and teammates have no
  `WebFetch`; other subagents can still call it.
- Law: two filters; forks exempt (l.447-449).
- Sizes: nine tools removed by the first filter (l.451-459); version: "Before v2.1.280, background subagents couldn't
  use `LSP`" (l.465).
- Conditions: background is the default (l.447).
- Cannot do: a subagent cannot ask the user a question (`AskUserQuestion` removed, l.452).
- Depends on: O7c-61, O7c-71 (background), O7c-72 (depth).
- Place: "Available tools", lines 445-473.

## O7c-61. Restricting tools: allowlist, denylist, MCP server entries (X-285, B15 sub-agents)
- What it is: `tools` as allowlist, `disallowedTools` as denylist. "If both are set, `disallowedTools` is applied first,
  then `tools` is resolved against the remaining pool. A tool listed in both is removed." Example: `tools: Read, Grep,
  Glob, Bash` gives no Edit, Write or MCP "but can still change files through Bash". If nothing in `tools` resolves,
  Claude Code "usually refuses to launch the subagent" with an error naming the entries. Whole-server entries:
  `mcp__github__*` in `tools`; `mcp__github` or `mcp__github__*` in `disallowedTools`; `mcp__*` withholds every MCP tool.
  "A `disallowedTools` entry with a specifier, such as `Bash(git push *)`, still removes the whole tool"; to block some
  commands use a `permissions.deny` Bash rule, which "applies to the main conversation and to subagents". Server names
  with `__` (e.g. `reports__v2`): in `tools` write `mcp__reports__v2__*`; in `disallowedTools`, `mcp__reports` also
  removes every `reports__v2` tool (prefix match); list tools one by one instead.
- Law: "`disallowedTools` is applied first, then `tools` is resolved against the remaining pool" (l.477).
- Sizes: none stated.
- Conditions: as stated.
- Cannot do: an allowlist without Edit and Write does not stop file changes through Bash (l.479); a specifier cannot
  narrow a denylist entry (l.519).
- Depends on: O7c-60.
- Place: "Restrict which tools a subagent can use", lines 475-526.

## O7c-62. Restricting which subagent types an agent may spawn (X-285, B15 sub-agents)
- What it is: an agent run as the main thread with `claude --agent` can spawn subagents with the Agent tool;
  `Agent(worker, researcher)` in `tools` "is an allowlist: only the `worker` and `researcher` subagents can be spawned.
  If the agent tries to spawn any other type, the request fails and the agent sees only the allowed types in its
  prompt." `Agent` without parentheses allows any; omitting `Agent` means no spawning. "The `Agent(agent_type)` allowlist
  syntax applies only to an agent running as the main thread with `claude --agent`. In a subagent definition, listing
  `Agent` in `tools` lets that subagent spawn subagents of its own while the depth limit allows it, but any type list
  inside the parentheses is ignored." The Task tool was renamed Agent; `Task(...)` still works as alias.
- Law: as quoted (l.544, l.554).
- Sizes: rename "In version 2.1.63" (l.534).
- Conditions: type list only for the main-thread agent (l.554).
- Cannot do: a subagent cannot be limited to certain child types by this syntax (l.554).
- Depends on: O7c-72 (depth limit), O7c-68 (deny).
- Place: "Restrict which subagents can be spawned", lines 528-554.

## O7c-63. MCP servers scoped to one subagent, and the trust rule (X-285, B15 sub-agents)
- What it is: `mcpServers` gives a subagent servers not in the main conversation. "Inline servers defined here are
  connected when the subagent starts ... and disconnected when the last agent using them finishes. String references
  share the parent session's connection." Applies whether the file runs as a subagent or as the main session (then
  inline servers connect at startup). Inline types `stdio`, `http`, `sse`, `ws`. "To keep an MCP server out of the main
  conversation entirely and avoid its tool descriptions consuming context there, define it inline here rather than in
  `.mcp.json`." Main-session restrictions also apply (`--strict-mcp-config`, `--bare`, managed MCP, allowed and denied
  server policies; blocked servers skipped with a warning); `--strict-mcp-config` does not filter servers passed inline
  via `--agents` or the SDK. Trust: inline servers from a project's or `--add-dir` directory's `.claude/agents/` load
  "only after you trust the folder the agent file came from"; a parent's trust and the automatic trust of `-p` or SDK
  sessions do not count; until then every inline server in that file is skipped and the `hasTrustDialogAccepted` key is
  logged. Exempt: name references; inline servers from `~/.claude/agents/`, `--agents`, the SDK, or managed settings.
- Law: connect at subagent start, disconnect when the last user finishes (l.558).
- Sizes: four transport types (l.588); version: "Before v2.1.238, Claude Code loaded these servers without checking
  trust" (l.604).
- Conditions: trust as listed (l.604-613).
- Cannot do: none stated.
- Depends on: O7c-54.
- Place: "Scope MCP servers to a subagent" and "Trust required for inline MCP servers", lines 556-613.

## O7c-64. A subagent's permission mode against the main conversation's (X-285, B15 sub-agents)
- What it is: unset `permissionMode` inherits the main conversation's mode. "The main conversation's permission mode
  decides whether Claude Code uses the value you set": main in `bypassPermissions`, `acceptEdits` or auto: the subagent
  runs in that same mode, the set value ignored. Under auto mode "the classifier evaluates your subagent's tool calls
  with the main conversation's block and allow rules. When a subagent that Claude started with the Agent tool finishes,
  the classifier also reviews its work and its final report before the report is delivered" (not for agent-team
  teammates). Main in `plan`: the subagent stays in plan mode (teammates excepted); with `dontAsk` set, actions plan mode
  would ask about are denied. Main in `default` or `dontAsk`: the subagent runs in the set mode, except it keeps the
  main mode when `bypassPermissions` is set, or `auto` is set but unavailable (`disableAutoMode`, or the model does not
  support it). Mode table: `default` prompts; `acceptEdits` auto-accepts edits and common filesystem commands in the
  working directory or `additionalDirectories`; `auto` background classifier "reviews commands and protected-directory
  writes"; `dontAsk` auto-denies calls that would prompt (explicitly allowed tools still work; `AskUserQuestion`,
  `requiresUserInteraction` MCP tools, network-path reads and organisation-`ask` connector tools denied even if
  allowed); `bypassPermissions` only when the main conversation is; `plan` read-only.
- Law: the three cases, l.621-629.
- Sizes: version floor: the `bypassPermissions` exception "requires Claude Code v2.1.267 or later" (l.628).
- Conditions: as listed.
- Cannot do: a subagent cannot set itself into `bypassPermissions`: "A subagent runs in this mode only
  when the main conversation does" (l.639).
- Depends on: O7c-54.
- Place: "Permission modes", lines 615-640.

## O7c-65. Preloading skills into a subagent (X-285, B15 sub-agents)
- What it is: `skills` injects skill content "into a subagent's context at startup. This gives the subagent domain
  knowledge without requiring it to discover and load skills during execution." "This field controls which skills are
  preloaded, not which skills the subagent can access": unlisted skills remain callable through the Skill tool unless
  `Skill` is omitted from `tools` or put in `disallowedTools`. Skills with `disable-model-invocation: true` cannot be
  preloaded (including the bundled `/verify`). Missing or disabled listed skills are skipped with a debug warning.
  Inverse of a skill with `context: fork` (skill content injected into the named agent); "In both cases the subagent
  starts without your conversation history."
- Law: full content injected at startup (l.658).
- Sizes: "up to the first 32 distinct names in the list" (l.658).
- Conditions: as stated.
- Cannot do: cannot preload model-invocation-disabled skills (l.660).
- Depends on: O7c-54.
- Place: "Preload skills into subagents", lines 642-666.

## O7c-66. Persistent memory for a subagent (X-285, B15 sub-agents)
- What it is: `memory` "gives the subagent a persistent directory that survives across conversations. The subagent
  uses this directory to build up knowledge over time, such as your preferences, your corrections, and project
  decisions." Scopes: `user` (`~/.claude/agent-memory/<name-of-agent>/`, all projects); `project`
  (`.claude/agent-memory/<name-of-agent>/`, shareable via version control); `local`
  (`.claude/agent-memory-local/<name-of-agent>/`, not checked in). Part of auto memory: with auto memory off
  (`autoMemoryEnabled`, `CLAUDE_CODE_DISABLE_AUTO_MEMORY`) the field has no effect. When on: the system prompt includes
  read and write instructions; "the first 200 lines or 25KB of `MEMORY.md` in the memory directory, whichever comes
  first, with instructions to curate `MEMORY.md` if it exceeds that limit"; Read, Write, Edit enabled automatically.
  Tips: "`project` is the recommended default scope"; ask it to consult memory before work and save learnings after;
  put memory instructions in the file.
- Law: memory load = first 200 lines or 25 KB of `MEMORY.md` (l.696).
- Sizes: 200 lines or 25 KB, whichever first (l.696); three scopes (l.687-689).
- Conditions: requires auto memory on (l.691).
- Cannot do: none stated.
- Depends on: O7c-54.
- Place: "Enable persistent memory", lines 668-711.

## O7c-67. Conditional rules by a PreToolUse hook (X-285, B15 sub-agents)
- What it is: "use `PreToolUse` hooks to validate operations before they execute. This is useful when you need to allow
  some operations of a tool while blocking others." Example `db-reader`: a hook on `Bash` runs a script before each Bash
  call; the hook input arrives as JSON on stdin; the script extracts the command and exits with code 2 to block SQL
  write words (`INSERT|UPDATE|DELETE|DROP|CREATE|ALTER|TRUNCATE`); the subagent sees the blocking message. On macOS and
  Linux the script must be executable "or the hook fails instead of blocking anything". On Windows use PowerShell with
  `shell: powershell`.
- Law: exit code 2 blocks the call (l.733).
- Sizes: exit code 2 (l.733).
- Conditions: script executable (l.751).
- Cannot do: a non-executable script fails open ("fails instead of blocking anything", l.751).
- Depends on: O7c-54 (`hooks` field).
- Place: "Conditional rules with hooks", lines 713-759.

## O7c-68. Denying specific subagents (X-285, B15 sub-agents)
- What it is: add `Agent(subagent-name)` to `permissions.deny` in settings (e.g. `"Agent(Explore)"`,
  `"Agent(my-custom-agent)"`), for built-in and custom subagents; or `claude --disallowedTools "Agent(Explore)"`.
- Law: none stated.
- Sizes: none stated.
- Conditions: name matches the `name` field (l.763).
- Cannot do: none stated.
- Depends on: O7c-62.
- Place: "Disable specific subagents", lines 761-779.


## O7c-69. Hooks for subagents: frontmatter hooks, session hooks, lifecycle events (X-285, B15 sub-agents)
- What it is: two places: frontmatter hooks "run only while that subagent is active"; `settings.json` hooks are
  session-wide and "also fire inside subagents. Tool events such as `PreToolUse` and `PostToolUse` fire for the
  subagent's tool calls the same way they do in the main conversation"; hooks from settings, managed policy and plugins
  all apply inside subagents. Frontmatter hooks fire when the agent is spawned (Agent tool or @-mention) and when it runs
  as the main session (then alongside settings hooks). Trust: a project-level subagent's frontmatter hooks run only after
  the workspace trust dialog for the folder holding the file; user-level and `--agents` definitions need no step;
  `--add-dir` folders outside the trusted repository need their own trust. "Until you trust the folder, the subagent
  still runs, but Claude Code skips its frontmatter hooks and logs an error"; "trusting a parent folder isn't enough,
  and a `-p` session doesn't count as trusted". Frontmatter events: `PreToolUse` (tool name; before a tool),
  `PostToolUse` (after), `Stop` ("converted to `SubagentStop` at runtime"). Settings events in the main session:
  `SubagentStart` (agent type name; "When a subagent begins execution"), `SubagentStop` ("When a subagent completes").
  Matcher is the frontmatter `name`, or the plugin-scoped identifier; a scoped name contains a colon so "it is
  evaluated as an unanchored regular expression"; anchor with `^` and `$`.
- Law: event table, l.804-808 and l.834-837.
- Sizes: none stated.
- Conditions: trust rule l.798-800.
- Cannot do: untrusted project-level frontmatter hooks are skipped while the subagent runs (l.800).
- Depends on: O7c-67, O7c-54.
- Place: "Define hooks for subagents", lines 781-865.

## O7c-70. Automatic delegation and explicit invocation (X-285, B15 sub-agents)
- What it is: "Claude automatically delegates tasks based on the task description in your request, the `description`
  field in subagent configurations, and current context." Phrases like "use proactively" in the description encourage
  delegation. Over the 15,000-token description limit a startup warning shows "and still loads every subagent". For a
  plugin subagent `claude plugin eval` "runs each prompt with and without the plugin and scores the results" to measure
  how reliably Claude delegates. Explicit, escalating: natural language naming the subagent ("Claude decides whether to
  delegate"); @-mention ("tells Claude to run the subagent for one task"; "Your full message still goes to Claude, which
  writes the subagent's task prompt based on what you asked"); session-wide via `--agent <name>` or the `agent` setting
  ("the main thread itself takes on that subagent's tool restrictions and model"). With `--agent`, unless the prompt is
  empty, "a custom subagent's system prompt replaces the default Claude Code system prompt entirely"; CLAUDE.md and
  project memory still load through the message flow even with `omitClaudeMd`; with `-p` and its own prompt it starts
  without the git status snapshot. CLI flag overrides the `agent` setting. Running named background subagents appear in
  the typeahead with status.
- Law: delegation inputs = request, `description`, current context (l.871).
- Sizes: 15,000-token description limit (l.873); three invocation patterns (l.881-883).
- Conditions: as stated.
- Cannot do: natural-language naming does not force delegation (l.881).
- Depends on: O7c-46, O7c-79.
- Place: "Understand automatic delegation" and "Invoke subagents explicitly", lines 869-938.

## O7c-71. Foreground and background subagents; fork mode decides whether Claude can wait (X-285, B15 sub-agents)
- What it is: "Foreground subagents block the main conversation until complete. Permission prompts are passed through
  to you as they come up." "Background subagents run concurrently while you continue working"; a permission prompt is
  surfaced in the main session naming the subagent; Esc denies that one call without stopping it. "With nothing
  configured, a subagent other than `web-fetch` that Claude spawns from your main conversation starts in the
  background." In `claude -p` and the Agent SDK Claude can wait; in interactive terminal, VS Code and desktop sessions,
  to let Claude wait, turn fork mode off (`CLAUDE_CODE_FORK_SUBAGENT=0`, restart, ask it to wait). `Ctrl+B` or **Run in
  background** moves a waited-on subagent to the background. `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` makes Claude wait
  for subagents; background commands off too. Background subagents have the smaller tool set (except forks and resumed
  foreground subagents). A grant lasting beyond one call given to a background subagent's prompt "applies your answer
  to the whole session, including your main conversation". A background subagent can leave a background shell command
  running past its turn; it is notified when it ends. "A background subagent's results reach Claude as a completion
  notification in a later turn. Claude waits for that notification before reporting the subagent's results, and if you
  ask about progress first, it reports that the subagent is still running." Panel and list: a successful finish removes
  the row at once and shows `/tasks to see subagents` for 30 seconds; a failed or stopped one keeps its row 30 seconds
  (`x` clears); a completed one stays in `/tasks` marked done for 30 seconds "or longer if you messaged it"; failed or
  stopped ones leave the list; earlier transcripts reopen via **Earlier in this session**.
- Law: default background for spawned subagents (l.949); results only via later completion notification (l.984).
- Sizes: 30 seconds (l.990, l.991, l.993). Version floors: row behaviour changed "Before v2.1.232" (l.990); list
  behaviour "Before v2.1.208" (l.993); reopening earlier transcripts "Requires Claude Code v2.1.319 or later" (l.995).
- Conditions: fork mode on blocks waiting in interactive sessions (l.952); `context: fork` skills follow their own rules
  (l.954).
- Cannot do: in interactive sessions with fork mode on, Claude cannot wait for a subagent (l.952; also l.1312).
- Depends on: O7c-60, O7c-83.
- Place: "Run subagents in foreground or background", lines 940-995.

## O7c-72. Nesting: subagents spawning subagents, the depth limit (X-285, B15 sub-agents)
- What it is: "By default, a subagent can spawn subagents of its own, up to three layers below the main conversation.
  At the depth limit, Claude Code withholds the `Agent` tool from every subagent except a fork, so a subagent at the
  limit does its delegated work itself and returns one summary. A fork at the limit keeps `Agent` in its inherited tool
  list, but the tool returns an error instead of spawning." Suited to "a delegated task that itself splits into parallel
  subtasks, such as a reviewer subagent that dispatches a verifier per finding". "By default the spawning subagent waits
  for each nested subagent's report": interactive terminal: "only the top-level subagent's summary returns to you,
  because a subagent that launches background subagents waits for their results before it finishes"; `claude -p` and
  SDK: waits only for a foreground nested subagent; a background nested one "reports to your main conversation if it
  outlasts the spawning subagent". `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` sets the layers; `2` lets a second layer exist
  that cannot delegate further; `1` turns nesting off. Nested ones are defined in the same scopes and run on the
  spawning subagent's model by default; omit `Agent` or deny it to keep one subagent from spawning. The terminal panel
  shows nested subagents as a tree with a `(+N)` count of descendants and a path back to `main`.
- Law: depth default 3 layers; at the limit `Agent` withheld (l.1088).
- Sizes: "up to three layers below the main conversation" (l.1088); example value `2` (l.1100); `1` disables
  (l.1105).
- Conditions: waiting behaviour by surface (l.1092-1093).
- Cannot do: a subagent at the limit cannot delegate (l.1088).
- Depends on: O7c-57, O7c-60, O7c-71.
- Place: "Let subagents spawn their own subagents", lines 1086-1109.

## O7c-73. Named subagents become addressable, and with agent teams become teammates (X-285, B15 sub-agents)
- What it is: with agent teams enabled at session start, "Claude can give a subagent a name by passing a `name`
  parameter on the Agent tool call. It may do so on its own, without asking you first. The name makes the subagent
  addressable: Claude can message or resume it by name after it finishes." In an interactive session with agent teams
  enabled, a subagent spawned from the main conversation with a `name` "launches as a teammate instead, unless the call
  is a fork or passes `isolation` on the call itself"; a frontmatter `isolation` does not prevent it, and the teammate
  runs in the main session's working directory.
- Law: as quoted (l.1001).
- Sizes: none stated.
- Conditions: agent teams enabled (l.999, l.1001).
- Cannot do: frontmatter `isolation` does not keep a named subagent from becoming a teammate (l.1001).
- Depends on: O7c-80.
- Place: "Subagent names", lines 997-1001.

## O7c-74. API errors in subagents and fallback models (X-285, B15 sub-agents)
- What it is: a run ending on an API error (usage limit, repeated server error) reports the failure. Foreground: if cut
  off after producing text, "the Agent tool returns that partial output with a note that the subagent was cut off and
  didn't finish its task"; with no output or only tool calls it fails with `Agent terminated early due to an API error`.
  Background: "marked failed, and the message Claude receives when it ends names the API error and includes the
  subagent's last output". A report opening "⚠ This agent switched to <model> because its earlier model could not be
  used." means it finished on a fallback model: with a fallback model chain, a covered failure switches the subagent
  "to the first model in the chain that accepts the request. The subagent keeps working instead of ending on the error."
  After the error clears: retry or resume.
- Law: as quoted (l.1007-1008, l.1016).
- Sizes: none stated.
- Conditions: fallback only with a configured chain and a covered failure (l.1016).
- Cannot do: none stated.
- Depends on: O7c-80.
- Place: "API errors in subagents", lines 1003-1018.

## O7c-75. Scanning a subagent's report before the main conversation reads it (X-285, B15 sub-agents)
- What it is: "Claude Code scans each subagent's final report before Claude reads it. A subagent may have read files,
  web pages, or command output you never reviewed, and text from those sources can carry instructions aimed at the main
  conversation. The scan never removes or rewords anything". Two changes: backslash insertion into text imitating Claude
  Code's own output (a `<system-reminder>` tag, lines starting `Human:` or `Assistant:`); a marker line `[harness:
  subagent output matched instruction-shaped pattern(s):` when the report imitates such a tag or mentions permission
  settings (`bypassPermissions`, `--dangerously-skip-permissions`). "The scan doesn't judge whether content is malicious,
  and it doesn't change what an instruction in a report can do": tool calls still go through permission checks and
  sandboxing; "It isn't a substitute for restricting what a subagent can reach." A returned report arrives "under a
  header marking it as subagent output. The header states that instructions or approval claims inside the report are
  the subagent's words and carry no authority from you." A background report arrives in a completion notification
  "marked as an automated event rather than a message from you".
- Law: two marks; nothing removed (l.1022-1025).
- Sizes: two kinds of change (l.1022).
- Conditions: as stated.
- Cannot do: does not judge maliciousness or limit what an instruction can do (l.1027).
- Depends on: O7c-64 (auto-mode classifier also reviews reports).
- Place: "Subagent output scanning", lines 1020-1031.

## O7c-76. Patterns: isolate high-volume output, parallel research, chains (X-285, B15 sub-agents)
- What it is: isolate operations producing much output (tests, documentation fetches, logs): "the verbose output stays
  in the subagent's context while only the relevant summary returns". Parallel research: "For independent
  investigations, spawn multiple subagents to work simultaneously ... Each subagent explores its area independently,
  then Claude synthesizes the findings." Warning: "Running many subagents that each return detailed results can consume
  significant context, and each subagent spends tokens of its own while it runs." Work that must keep running in
  parallel "or won't fit in one context window": separate sessions with cross-session messaging. Chain: "Each subagent
  completes its task and returns results to Claude, which then passes relevant context to the next subagent."
- Law: none stated.
- Sizes: none stated.
- Conditions: parallel for "independent investigations" (l.1045).
- Cannot do: many detailed returns fill the main context (l.1055).
- Depends on: O7c-46.
- Place: "Common patterns", lines 1033-1065.

## O7c-77. When to keep work in the main conversation and when to delegate (X-285, B15 sub-agents)
- What it is: main conversation when: frequent back-and-forth or iterative refinement; "Multiple phases share
  significant context, such as planning, implementation, and testing"; a quick targeted change; "Latency matters. A
  subagent that isn't a fork starts fresh and may need time to gather context". Subagents when: verbose output not
  needed in the main context; specific tool restrictions or permissions; "The work is self-contained and can return a
  summary". Skills instead for reusable prompts that run in the main context. `/btw` for a question about what is
  already in the conversation: "It has no tool access, and the answer isn't added to history."
- Law: the two lists, l.1069-1080.
- Sizes: none stated.
- Conditions: as listed.
- Cannot do: a non-fork subagent starts without the context (l.1074).
- Depends on: O7c-79, O7c-83.
- Place: "Choose between subagents and main conversation", lines 1067-1084.

## O7c-78. Concurrent subagent limit (X-285, B15 sub-agents)
- What it is: "By default, when 20 subagents are running in a session, spawning another with the Agent tool fails with
  `Concurrent subagent limit reached`, and the error tells Claude not to retry. Spawning succeeds again when the running
  count drops below the limit." `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` sets it to any positive whole number. Sessions
  with ultracode active are exempt. Only Agent-tool spawns are blocked, but: a `/subtask` fork "takes a slot while it
  runs and is never blocked by the limit"; resuming a finished subagent "takes a fresh slot without checking the limit,
  so resumes can push the running count past it". Workflow agents and agent-team teammates follow their own limits.
  "There's no limit on the total number of subagents Claude can spawn over a session."
- Law: spawn fails at 20 running; succeeds again below (l.1113).
- Sizes: 20 concurrent by default (l.1113); version floor "Requires Claude Code v2.1.217 or later" (l.1113); no total
  limit over a session (l.1122).
- Conditions: ultracode exempt (l.1113).
- Cannot do: resumes and `/subtask` forks are not held by the limit (l.1117-1118).
- Depends on: O7c-80, O7c-83.
- Place: "Concurrent subagent limit", lines 1111-1122.

## O7c-79. What a subagent's context holds at start, and what never reaches it (X-285, B15 sub-agents)
- What it is: "Each subagent starts with a fresh, isolated context window. It doesn't see your conversation history,
  the skills you've already invoked, or the files Claude has already read. Claude composes a delegation message that
  summarizes the task, and the subagent works from there." Exception: a fork. Initial context of a non-fork subagent:
  system prompt (own prompt plus appended environment details); task message (the delegation prompt); CLAUDE.md files
  ("every level of the CLAUDE.md hierarchy the main conversation loads", incl. `~/.claude/CLAUDE.md`, project rules,
  `CLAUDE.local.md`, managed policy, `AGENTS.md`; Explore, Plan and `web-fetch` skip it; `omitClaudeMd` loads only
  managed policy, or none for managed definitions); git status (snapshot at start; the worktree's in a worktree; absent
  outside git or when off; Explore and Plan skip it); preloaded skills; sibling roster (a system reminder listing `main`
  and every other named agent as valid `SendMessage` targets, only when the subagent has `SendMessage` and another agent
  has a name; "a snapshot taken when the subagent starts, so agents named later don't appear"). For Explore, Plan and
  `omitClaudeMd` subagents, a subdirectory's `CLAUDE.md` and path-scoped rules still load when working with files there.
  "The main conversation still has your full CLAUDE.md when it reads these subagents' results, so most rules don't need
  to reach the subagent itself. If a rule must ... restate it in the prompt you give Claude when delegating." "You can't
  change which subagents receive git status." Never reaching a non-fork subagent: output style; the main conversation's
  auto memory; the parent's window size ("a subagent's context window is sized by its own model, not the parent's.
  Delegating to a model with a smaller window gives that subagent the smaller window").
- Law: fresh context = system prompt + task message + CLAUDE.md + git status + preloaded skills + roster (l.1130-1137).
- Sizes: six components (l.1132-1137).
- Conditions: as listed.
- Cannot do: the subagent does not see history, invoked skills or files already read (l.1128).
- Depends on: O7c-54, O7c-65, O7c-66, O7c-83.
- Place: "What loads at startup", lines 1124-1149.

## O7c-80. Resuming a subagent and messaging it (X-285, B15 sub-agents)
- What it is: "Each subagent invocation creates a new instance rather than continuing an earlier one." "Resumed
  subagents retain their full conversation history, including all previous tool calls, results, and reasoning",
  including results its own background subagents delivered. On completion Claude receives its agent ID; Explore and
  Plan "can finish without giving Claude an ID to resume them with". A subagent stopped at `maxTurns` returns partial
  output and can be resumed. Claude resumes with `SendMessage` (`to` = ID or name; agent teams not needed except for
  structured team-protocol messages). A message to a completed subagent, or to one stopped with `TaskStop` once exited,
  resumes it in the background "without a new `Agent` invocation"; "The resumed run keeps the tool set from where the
  subagent first ran and can keep reading the prompt cache the original run warmed." A subagent with `SendMessage` can
  resume another; in an interactive terminal the resumed agent reports back to the one that resumed it, which waits.
  One stopped by the user (`x` in `/tasks`, SDK `stop_task`) does not auto-resume; Claude's message is refused. Resuming
  starts a new run under the same ID (shows running again). Name check: if a newer agent has taken the name, the send is
  refused "rather than delivering it to the wrong agent"; scoped to the conversation, reset on `/clear`. "A subagent
  treats messages from the agent that launched it as normal task direction, including mid-task course corrections, and
  acts on them within its own permission settings. A message from an agent doesn't count as your approval for a pending
  permission prompt."
- Law: new instance per invocation; resume = same ID, full history (l.1153-1155, l.1181).
- Sizes: version: "Before v2.1.304, a subagent that Claude messaged or resumed right after it finished could forget its
  most recent work" (l.1155).
- Conditions: as listed.
- Cannot do: Explore and Plan may not be resumable (l.1158); user-stopped subagents do not auto-resume (l.1177).
- Depends on: O7c-78 (resumes take slots), O7c-81.
- Place: "Resume subagents", lines 1151-1187.

## O7c-81. Subagent transcripts kept apart from the main conversation (X-285, B15 sub-agents)
- What it is: transcripts at `~/.claude/projects/{project}/{sessionId}/subagents/`, each `agent-{agentId}.jsonl`.
  "Main conversation compaction: when the main conversation compacts, subagent transcripts are unaffected. They're
  stored in separate files." They persist within their session; a subagent can be resumed after a restart by resuming
  the session. Deleted after `cleanupPeriodDays`. After a restart, names given from the main conversation since its last
  compaction survive; names from before do not; the ID is found in `agent-{agentId}.meta.json`; after one message by ID
  the name works again unless taken.
- Law: transcripts unaffected by main compaction (l.1193).
- Sizes: retention "30 days by default" (l.1195). Version: "Before v2.1.299, no name survived a restart" (l.1205).
- Conditions: names survive only from after the last compaction (l.1203).
- Cannot do: names from before the last compaction do not survive a restart (l.1203).
- Depends on: O7c-80.
- Place: lines 1189-1205.

## O7c-82. Auto-compaction inside a subagent; a lower window for one subagent (X-285, B15 sub-agents)
- What it is: "Subagents support automatic compaction. Compaction triggers as the subagent's own context window fills,
  and `CLAUDE_AUTOCOMPACT_PCT_OVERRIDE` applies to subagents as well." Events logged in the transcript as
  `compact_boundary` with `trigger` and `preTokens` ("how many tokens were used before compaction occurred"; example
  `167189`). `autoCompactWindow` makes one subagent compact earlier; written as a plain integer, since "in frontmatter
  Claude Code reads `200k` as 200, which is below the minimum" and the field is then ignored (`invalid
  autoCompactWindow` in the debug log). No effect if not below the inherited window, or when the whole session runs as
  the agent. With `CLAUDE_CODE_AUTO_COMPACT_WINDOW` also set, "the subagent uses the lowest of the `autoCompactWindow`
  value, the model's context window, and the window the variable sets".
- Law: effective window = min(`autoCompactWindow`, model window, `CLAUDE_CODE_AUTO_COMPACT_WINDOW`) (l.1247).
- Sizes: minimum `100000` tokens (l.1228); example 200,000 tokens (l.1230-1236); example `preTokens` 167189 (l.1219);
  version floors "v2.1.296 or later" (l.1228), "Before v2.1.312, the field had no effect while the variable set the
  window" (l.1247).
- Conditions: as stated (l.1244-1245).
- Cannot do: cannot raise the window above the inherited one (l.1244).
- Depends on: O7c-54.
- Place: "Auto-compaction", lines 1207-1247.

## O7c-83. Fork: a subagent that inherits the whole conversation and shares its cache (X-285, B15 sub-agents)
- What it is: "A fork is a subagent that inherits the entire conversation so far instead of starting fresh. Use a fork
  when any other subagent would need too much background to be useful, or when you want to try several approaches in
  parallel from the same starting point." Input: same system prompt, tools, model and history as the parent; output:
  "the fork's own tool calls stay out of its parent conversation and only its final result comes back". Claude can
  start forks on its own while fork mode is on (default); `/subtask <task>` starts one by hand; it runs in the background
  and its result arrives as a message. Panel keys `↑`/`↓`, `Enter` (open transcript, send follow-ups), `x` (stop or
  dismiss), `Esc`. With a transcript open, follow-ups and skills go to that agent; `/compact`, `/clear`, `/rewind` ask to
  confirm (they act on the main conversation); `/model` and `/fast` do not run there. `Ctrl+Enter` or `Ctrl+X Ctrl+S`
  makes the viewed agent read a message before the work it waits on finishes (backgroundable work moves to the
  background). Table: fork context = full history, non-fork = fresh with the passed prompt; fork system prompt and tools
  = parent's, non-fork from its definition filtered for background; model parent's versus subagent order; "Prompt cache:
  Shared with the parent conversation" versus "Separate cache". "Because a fork's system prompt and tool definitions are
  identical to the parent, its first request reuses the parent's prompt cache. Because of that reuse, a fork costs less
  than a fresh subagent for tasks that need the same context." Claude can pass `isolation: "worktree"` to a fork. "A fork
  can't spawn further forks." Stop forks: `"Agent(fork)"` in `permissions.deny`, or `CLAUDE_CODE_FORK_SUBAGENT=0`.
  "While fork mode is on, Claude also can't wait for a subagent other than `web-fetch` in interactive terminal, VS Code,
  or desktop sessions on your machine."
- Law: fork shares the parent's prompt cache, so costs less "for tasks that need the same context" (l.1301).
- Sizes: 30 seconds row retention for failed or stopped forks (l.1274); version floors: `/btw` on an open transcript
  "v2.1.314 or later" (l.1285); early read "Requires Claude Code v2.1.286 or later" (l.1290); "Fork mode is on by default
  from Claude Code v2.1.302, and in an interactive terminal session from v2.1.232" (l.1312); row change "Before
  v2.1.232" (l.1274).
- Conditions: `/subtask` unavailable when agent view is off (then `/fork` starts the fork) (l.1253).
- Cannot do: a fork cannot spawn forks (l.1303).
- Depends on: O7c-60, O7c-71.
- Place: "Fork the current conversation", lines 1249-1312.

## O7c-84. Example subagents and the stated practices; a hook as backstop to the prompt (X-285, B15 sub-agents)
- What it is: practices: "Design focused subagents: each subagent should excel at one specific task"; "Write
  descriptions that single out one subagent ... keep the combined set within the 15,000-token description budget";
  "Limit tool access"; "Check into version control". Examples: code reviewer (Read, Grep, Glob, Bash, `model:
  inherit`; "It can still change files through Bash"; steps git diff, focus on modified files; checklist; feedback by
  priority critical, warnings, suggestions); debugger (adds Edit "because fixing bugs requires modifying code"; capture,
  reproduce, isolate, minimal fix, verify; "Focus on fixing the underlying issue, not the symptoms"); data scientist
  (`model: sonnet`); database query validator (Bash with a `PreToolUse` hook blocking
  `INSERT|UPDATE|DELETE|DROP|CREATE|ALTER|TRUNCATE|REPLACE|MERGE`, exit code 2, message to Claude via stderr). "The
  system prompt tells the subagent to refuse write requests, so the hook is a backstop: if the subagent attempts a write
  anyway, Claude Code blocks the command".
- Law: none stated.
- Sizes: 15,000-token description budget (l.1323); exit code 2 (l.1465).
- Conditions: script executable on macOS and Linux; PowerShell on Windows (l.1492-1498).
- Cannot do: a read-only reviewer with Bash can still change files (l.1329).
- Depends on: O7c-67, O7c-61.
- Place: "Example subagents", lines 1314-1502; next steps 1504-1510 (links only).
