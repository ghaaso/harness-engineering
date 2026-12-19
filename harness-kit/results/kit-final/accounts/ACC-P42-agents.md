# Account P42: AI agent systems as built; X-297 (B16), part 1 of 2

Reader P42, step 2 of the kit's final-design round (brief `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`).
Field account: `research-tree/build/units/kit-redo/FIELD-KIT-agents.md`. Searched for B16, cc-docs, plugin, mods,
hooks-guide, features-overview, hook, skill, subagent, MCP, settings: it holds no entry from this text; every entry
below is new to it.

The text: `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\kit\B-agents\cc-docs-extension\`, 15
markdown pages of the Claude Code documentation (fetched 2026-12-07). The pages are themselves plain text (no
`text.txt` beside them, none needed). Places below are `<file>:<line range>` of those files.

How the packet was cut: the 15 files in name order (as `ls` lists them), 7391 lines in all; part 1 is the first 3695
lines: the first six files whole (3413 lines) and lines 1 to 282 of `plugins_mods_api.md`. Reader P43 has
`plugins_mods_api.md` from line 283 and the eight files after it.

| id | key | file | lines in the plain copy | lines read | entries written |
| - | - | - | - | - | - |
| X-297 | B16 | features-overview.md | 364 | 1-364 | 11 (P42-1 to P42-11) |
| X-297 | B16 | hooks-guide.md | 1085 | 1-1085 | 23 (P42-12 to P42-34) |
| X-297 | B16 | plugins_components.md | 646 | 1-646 | 12 (P42-35 to P42-46) |
| X-297 | B16 | plugins_create.md | 385 | 1-385 | 6 (P42-47 to P42-52) |
| X-297 | B16 | plugins_dependencies.md | 238 | 1-238 | 8 (P42-53 to P42-60) |
| X-297 | B16 | plugins_manifest-reference.md | 695 | 1-695 | 12 (P42-61 to P42-72) |
| X-297 | B16 | plugins_mods_api.md | 472 | 1-282 (part 1 ends here) | 10 (P42-73 to P42-82) |

---

# features-overview.md ("Extend Claude Code")

## P42-1. Extensions plug into separate parts of the agentic loop (X-297 B16)
- What it is: around a model with built-in tools (file operations, search, execution, web access) an extension layer
  adds what the model knows, external connections and automation. Each extension enters the loop at its own point:
  CLAUDE.md "adds persistent context Claude sees every session"; output styles set role, tone and format "for every
  response in a session"; skills "add reusable knowledge and invocable workflows"; code intelligence connects a
  language server "for symbol-level navigation and live type errors"; MCP connects external services and tools;
  subagents "run their own loops in isolated context, returning summaries"; dynamic workflows "run many subagents from
  a script Claude writes, returning one result"; cross-session messaging passes a message from one session to
  another; hooks "run your script, HTTP request, MCP tool call, prompt, or subagent when Claude Code reaches a
  lifecycle event"; plugins and marketplaces "package and distribute these features". A skill "can run in your
  current conversation or in an isolated context via subagents".
- Law: none stated.
- Sizes: none stated.
- Conditions: "The built-in tools cover most coding tasks" (line 9).
- Cannot do: the page does not cover the core agentic loop (sent to "How Claude Code works", line 13).
- Depends on: none.
- Place: features-overview.md:9-32 (overview), 38-51 (table "Match features to your goal").

## P42-2. Each extension is added on a recognisable trigger (X-297 B16)
- What it is: a feature is added when a recurring failure or repetition shows; "most teams add them in roughly this
  order". The same triggers say when to revise: "A repeated mistake or a recurring review comment is a CLAUDE.md edit,
  not a one-off correction in chat. A workflow you keep tweaking by hand is a skill that needs another revision."
- Law: the trigger table (lines 57-67): convention or command wrong twice -> CLAUDE.md; asking repeatedly for the same
  length or format -> output style; typing the same prompt to start a task -> user-invocable skill; pasting the same
  playbook "for the third time" -> skill; copying data from a system Claude cannot see -> MCP server; reading many
  files to find a symbol -> code intelligence plugin; a side task flooding the conversation with output "you won't
  reference again" -> subagent; something to happen "every time without asking" -> hook; a second repository needs
  the same set-up -> plugin.
- Sizes: "wrong twice" (line 59); "for the third time" (line 62).
- Conditions: none stated beyond the triggers.
- Cannot do: none stated.
- Depends on: P42-1.
- Place: features-overview.md:53-69.

## P42-3. Context isolation: a subagent works in its own window and only a summary returns (X-297 B16)
- What it is: a skill is content loaded into a context ("Adds to your main window"); a subagent is an "isolated
  worker with its own context" that "Uses a separate window with its own input and output tokens"; "Work happens
  separately, only summary returns". "The subagent might read dozens of files or run extensive searches, but your
  main conversation only receives a summary." Since subagent work "doesn't consume your main context", it also fits
  when "you don't need the intermediate work to remain visible". The two combine: a subagent preloads skills
  (`skills:` field); a skill can run isolated with `context: fork`. Skills are of two kinds: reference (knowledge used
  throughout a session) and action (a specific thing to do, such as `/deploy`).
- Law: table lines 82-87 (what it is, key benefit, context window impact, best for).
- Sizes: none stated.
- Conditions: "Use a subagent when you need context isolation or when your context window is getting full" (line 91).
- Cannot do: none stated.
- Depends on: P42-1.
- Place: features-overview.md:75-93.

## P42-4. Always-loaded instructions against on-demand instructions, and a size rule for the always-loaded file (X-297 B16)
- What it is: CLAUDE.md "Loads" every session automatically; a skill loads on demand. Both can include files with
  `@path` imports; only a skill can trigger a workflow (`/<name>`). "Put it in CLAUDE.md if Claude should always know
  it"; "Put it in a skill if it's reference material Claude needs sometimes ... or a workflow you trigger". A third
  form, `.claude/rules/`, loads "Every session, or when matching files are opened"; rules "with `paths` frontmatter
  only load when Claude works with matching files, saving context". An output style carries how Claude responds (one
  active at a time, switchable) where CLAUDE.md carries what it should know.
- Law: "Rule of thumb: Keep CLAUDE.md under 200 lines. If it's growing, move reference content to skills or split
  into `.claude/rules/` files." (line 110; repeated as a tip, line 251).
- Sizes: 200 lines (lines 110, 251).
- Conditions: a nested CLAUDE.md over its per-file size limit: "Claude receives only the start of the file" (line
  247; the limit is not given on this page).
- Cannot do: none stated.
- Depends on: P42-9 (load points).
- Place: features-overview.md:95-142, 247-251.

## P42-5. Instructions are requests; a hook is enforcement (X-297 B16)
- What it is: CLAUDE.md and an output style: "Claude follows both as instructions, so neither is enforced. For
  anything that has to happen every time, use a hook." A hook "Fires on its event without Claude deciding"; a skill is
  "Instructions Claude reads and follows" and "Claude interprets the instructions; outcome can vary". "An instruction
  like 'never edit `.env`' in CLAUDE.md or a skill is a request, not a guarantee. A `PreToolUse` hook that blocks the
  edit is enforcement. If a rule must hold every time, make it a hook rather than a prompt instruction." Hook and skill
  pair: a `PostToolUse` hook runs the linter and sends its errors to Claude; a skill (`/fix-lint`) holds the rules for
  fixing them.
- Law: "If a rule must hold every time, make it a hook rather than a prompt instruction." (line 189).
- Sizes: none stated.
- Conditions: hook "when the action must happen the same way every time and doesn't need Claude to think" (line 185);
  skill "when Claude should decide how to apply the steps, or when the content is knowledge rather than a script"
  (line 187).
- Cannot do: none stated.
- Depends on: P42-1.
- Place: features-overview.md:112-126 (CLAUDE.md vs output style), 173-191 (hook vs skill).

## P42-6. Who decides what runs next: the model (subagents) or a script (dynamic workflow) (X-297 B16)
- What it is: "With subagents, Claude decides turn by turn what runs next. In a workflow, the script decides."
  Subagents are workers Claude spawns, "each returning a summary to the conversation that spawned it"; named subagents
  "can also message each other". A dynamic workflow is a script Claude writes that "run[s] many subagents in the
  background and return[s] one result"; it is for a job that "outgrows a handful of subagents" or where "you want the
  findings cross-checked before you see them" (codebase-wide audit, large migration, plan from several angles; table
  example: "a second set of agents verifying each finding", line 44). A finding passes between separate sessions by
  cross-session messaging.
- Law: none stated.
- Sizes: "a handful of subagents" (line 153; not given as a number).
- Conditions: subagent "when you need a quick, focused worker: research a question, verify a claim, review a file"
  (line 151).
- Cannot do: none stated.
- Depends on: P42-3.
- Place: features-overview.md:44-45, 144-155.

## P42-7. How the same feature defined at several levels is resolved (X-297 B16)
- What it is: features can be defined user-wide, per project, by plugins or by managed policy, and nested in
  subdirectories. Resolution differs by feature: CLAUDE.md files "are additive: all levels contribute content ...
  simultaneously"; files from the working directory and above load at launch, subdirectory ones as work reaches
  them; "When instructions conflict, Claude uses judgment to reconcile them". Skills and subagents "override by name"
  with one winner by priority. MCP servers override by name. Hooks "merge: all registered hooks fire for their
  matching events regardless of source". Plugin skills are namespaced (`/my-plugin:review`) "so multiple plugins can
  coexist".
- Law: priority orders (line 198): skills "managed > user > project"; subagents "managed > CLI flag > project > user >
  plugin"; MCP (line 199) "local > project > user".
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: CLAUDE.md conflicts are not resolved by rule: by the model's judgment (line 197).
- Depends on: none.
- Place: features-overview.md:51, 193-200.

## P42-8. Combining features: each does one job (X-297 B16)
- What it is: "CLAUDE.md handles always-on context, skills handle on-demand knowledge and workflows, MCP handles
  external connections, subagents handle isolation, and hooks handle automation." Patterns: skill + MCP (MCP gives the
  connection, a skill teaches its use); skill + subagent ("A skill spawns subagents for parallel work", e.g. `/audit`
  starting security, performance and style subagents in isolated context); CLAUDE.md + skills (always-on rule, full
  guide on demand); hook + MCP (a post-edit hook sends a notification through MCP).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P42-1, P42-3, P42-5.
- Place: features-overview.md:202-213.

## P42-9. Context cost by feature: what loads, when, and how often it is paid (X-297 B16)
- What it is: "Every feature you add consumes some of Claude's context. Too much can fill up your context window, but
  it can also add noise that makes Claude less effective; skills may not trigger correctly, or Claude may lose track of
  your conventions." Each feature has its own loading strategy: CLAUDE.md at session start, cost "Every request";
  output style at start and on switch, its full instructions, "Every request" (nothing for the Default style);
  skills: descriptions at start, full content when used, "Low (descriptions every request)"; MCP servers: tool names
  (and server instructions) at start, "full schemas on demand", "Low until a tool is used" (tool search on by
  default); code intelligence: diagnostics after edits, symbol locations on lookup, "Low; reduces file reads
  elsewhere" ("Symbol lookups often replace broad file reads, so net context use can go down"); subagents: fresh
  context when spawned, "Isolated from main session"; hooks: "Nothing (runs externally)", "Zero, unless hook returns
  additional context".
- Law: the table lines 223-231.
- Sizes: none stated (no token figures on this page; `/context all` shows tokens per MCP tool, line 281).
- Conditions: `disable-model-invocation: true` keeps a skill's description out of context ("User-only skills have
  zero cost until invoked", line 263); `skillOverrides` in settings does the same for a skill one did not write (line
  233). The LSP tool "is inactive until you install a code intelligence plugin" (line 293).
- Cannot do: none stated.
- Depends on: P42-10, P42-11.
- Place: features-overview.md:215-233, 235-324.

## P42-10. Skill selection by description match (X-297 B16)
- What it is: "Claude matches your task against skill descriptions to decide which are relevant. If descriptions are
  vague or overlap, Claude may load the wrong skill or miss one that would help. To tell Claude to use a specific
  skill, invoke it with `/<name>`." For model-invocable skills Claude "sees names and descriptions in every request";
  on invocation the full content loads into the conversation. Skills listed in a subagent's `skills` field load whole
  at its launch, not on demand; the subagent can still discover and invoke unlisted skills through the Skill tool.
  Bundled skills named: `/code-review`, `/batch`, `/debug`.
- Law: none stated.
- Sizes: none stated.
- Conditions: fails when descriptions "are vague or overlap" (line 261). Tip: `disable-model-invocation: true` "for
  skills with side effects" so they run "only when you name them" (line 269).
- Cannot do: none stated.
- Depends on: P42-9.
- Place: features-overview.md:253-269.

## P42-11. What a subagent starts with; the fork (X-297 B16)
- What it is: a subagent's fresh, isolated context holds: its own system prompt ("not the Claude Code system prompt");
  the full content of skills in its `skills:` field; CLAUDE.md and git status; "Whatever context the lead agent
  passes in the prompt". Exceptions: the built-in Explore and Plan agents start with neither CLAUDE.md nor git status;
  an agent whose definition sets `omitClaudeMd` starts without the user, project and local CLAUDE.md files. A fork
  instead loads "the parent's conversation so far, system prompt, and tools".
- Law: none stated.
- Sizes: none stated.
- Conditions: "Use subagents for work that doesn't need your full conversation context" (line 312).
- Cannot do: none stated.
- Depends on: P42-3.
- Place: features-overview.md:295-312.

---

# hooks-guide.md ("Automate actions with hooks")

## P42-12. A hook: a user-defined command run at a lifecycle point, deterministic where the model would choose (X-297 B16)
- What it is: "Hooks are user-defined shell commands. Claude Code runs them at specific points in its lifecycle, which
  gives you deterministic control: certain actions always happen rather than relying on the LLM to choose to run
  them." For decisions needing judgment, prompt-based or agent-based hooks "use a Claude model to evaluate
  conditions". A hook is a `hooks` block in a settings file: event name -> list of {`matcher`, `hooks`: [{`type`,
  `command`}]}; each event name is a key inside one `hooks` object. `/hooks` lists configured hooks by event.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: full event schemas, async hooks and MCP tool hooks are in the reference, not this guide (line 17).
- Depends on: none.
- Place: hooks-guide.md:9-17, 19-74.

## P42-13. Notification events and their waiting thresholds (X-297 B16)
- What it is: the `Notification` event fires "when Claude is waiting for input or permission"; an empty matcher fires
  on all types; a type name narrows it. Types and when they fire (table): `permission_prompt` (an approval prompt that
  "has waited about six seconds"); `idle_prompt` (Claude "finished responding about 60 seconds ago and you haven't
  typed since"); MCP elicitation forms and URL requests after about six seconds without typing; `agent_needs_input`
  (a background session starts waiting while agent view is open); `agent_completed` (a background session finishes or
  fails; only while agent view is open); `quota_auto_resume_fired` (the task continues after a usage limit paused it,
  at the reset or sooner when usage becomes available); `quota_auto_resume_stale` (the limit reset while the computer
  slept more than about 30 minutes: Claude Code "waits for you to press `Enter` instead of continuing"); 
  `quota_auto_resume_disabled` (the wait ends without continuing: `autoContinueAtUsageLimit` off, or "the reset moved
  more than 24 hours away", or "the continued task kept hitting the limit", or the continuation was blocked);
  `plugin_notification` (a mod calls `$.ui.notify`).
- Law: none stated.
- Sizes: about six seconds (lines 184, 188, 189, 192); about 60 seconds (185); about 30 minutes of sleep (195); more
  than 24 hours (196). Version floors: quota matchers v2.1.234; `auth_storage_failure` v2.1.288; sandboxed network
  `permission_prompt` in terminal v2.1.246; teammate set-up `agent_needs_input` v2.1.248 (lines 201-205).
- Conditions: `permission_prompt` is timed differently in a terminal than in hosts that answer permissions through the
  Agent SDK (line 199). Platform commands fail silently without notification permission or daemon (lines 112-178).
- Cannot do: none stated.
- Depends on: P42-12.
- Place: hooks-guide.md:84-207.

## P42-14. Act after every edit: a PostToolUse hook on the editing tools (X-297 B16)
- What it is: a `PostToolUse` hook with matcher `Edit|Write` runs only after file-editing tools; the command takes the
  file path from the JSON on stdin (`jq -r '.tool_input.file_path'`) and runs the formatter on it. "When the hook
  succeeds, Claude Code shows nothing in the conversation." A file rewritten by a `Bash` command is not seen by this
  matcher; "To reformat a specific file however it changes, including when a `Bash` command rewrites it, use a
  FileChanged hook instead."
- Law: none stated.
- Sizes: none stated.
- Conditions: holds for edits made by `Edit`/`Write` only (line 237).
- Cannot do: does not see shell-made changes (line 237).
- Depends on: P42-23 (input on stdin), P42-25 (matchers).
- Place: hooks-guide.md:209-241.

## P42-15. Block an action before it runs (exit 2) and feed the reason back; the block's reach (X-297 B16)
- What it is: a `PreToolUse` hook on `Edit|Write` runs a script that checks the target path against protected
  patterns (`.env`, `package-lock.json`, `.git/`) and "exits with code 2 to block the edit"; "Claude receives feedback
  explaining why the edit was blocked, so it can adjust its approach" (the script's stderr `Blocked:` message). The
  block covers only those tools: "Claude can still change the protected files with shell commands"; an `Edit` deny
  rule per path under `permissions.deny` blocks some of those; "Even with those rules, Claude can change `.env` in
  other ways"; sandboxing limits which files commands can write.
- Law: exit 2 = block, stderr = feedback (lines 247, 267-268, 307).
- Sizes: none stated.
- Conditions: script must be executable on macOS and Linux (line 277); Windows backslashes are normalised in the
  script so the patterns match (lines 260-261).
- Cannot do: does not stop shell-command writes; deny rules do not stop all other ways (lines 309-311).
- Depends on: P42-23.
- Place: hooks-guide.md:243-311.

## P42-16. Re-inject context after compaction (X-297 B16)
- What it is: "When Claude's context window fills up, compaction summarizes the conversation to free space. This can
  lose important details." A `SessionStart` hook with matcher `compact` re-injects critical context "after every
  compaction": "Claude Code adds plain text your command writes to stdout to Claude's context." The command may be
  dynamic (e.g. `git log --oneline -5`). For context on every session start, CLAUDE.md is named instead.
- Law: none stated.
- Sizes: `-5` commits in the example (line 337).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P42-23 (stdout to context on SessionStart).
- Place: hooks-guide.md:313-337.

## P42-17. Audit configuration changes during a session (X-297 B16)
- What it is: a `ConfigChange` hook fires when settings or skills files change during a session; the example appends
  one JSON line per change (timestamp, source, file path) to a log. The matcher filters by configuration type:
  `user_settings`, `project_settings`, `local_settings`, `policy_settings`, `skills`.
- Law: none stated.
- Sizes: one line per change (line 365).
- Conditions: some changes skip the hook (named in the reference, not here; line 363).
- Cannot do: none stated.
- Depends on: P42-12.
- Place: hooks-guide.md:339-365.

## P42-18. Environment follows the working directory: SessionStart + CwdChanged + FileChanged write CLAUDE_ENV_FILE (X-297 B16)
- What it is: the Bash tool "doesn't pick up" per-directory environment changes on its own. `SessionStart` loads the
  variables for the start directory, `CwdChanged` reloads them on each directory change; "Both write to
  `CLAUDE_ENV_FILE`, which Claude Code runs as a script preamble before each Bash command." `FileChanged` with a
  matcher of `|`-separated names reacts to those files changing; "Claude Code splits this value into literal
  filenames rather than evaluating it as a regex" for the watch list; the same value also filters which hook groups
  run.
- Law: none stated.
- Sizes: none stated.
- Conditions: direnv must be allowed per directory (line 400).
- Cannot do: none stated.
- Depends on: P42-20 (events).
- Place: hooks-guide.md:367-422.

## P42-19. Answer a permission prompt by hook (PermissionRequest) (X-297 B16)
- What it is: "Claude Code runs `PermissionRequest` hooks when it's about to ask you for permission, and if your hook
  returns `"behavior": "allow"`, Claude Code answers the request on your behalf." It needs a JSON decision on stdout,
  not an exit code. For a tool that requires user interaction (`ExitPlanMode`), the allow also needs `updatedInput`
  "or Claude Code ignores it and still shows the prompt". On approval of `ExitPlanMode`, plan mode ends and the earlier
  permission mode is restored; "The hook path always keeps the current conversation: it can't clear context and start
  a fresh implementation session the way the dialog can." `updatedPermissions` with `setMode` sets a mode for the
  session (`destination: "session"`). `bypassPermissions` applies only if the session started with bypass available,
  and "Claude Code never saves it as `defaultMode`".
- Law: "Keep the matcher as narrow as possible. Matching on `.*` or leaving the matcher empty would auto-approve every
  tool permission prompt, including file writes and shell commands." (line 466).
- Sizes: none stated.
- Conditions: bypass not applied if disabled by `permissions.disableBypassPermissionsMode` or in restricted mode (line
  456).
- Cannot do: cannot clear context and start a fresh session (line 450).
- Depends on: P42-24.
- Place: hooks-guide.md:424-466.

## P42-20. The lifecycle events at which hooks fire (X-297 B16)
- What it is: "When an event fires, Claude Code runs the matching hooks in parallel". Events (table): `SessionStart`
  (begin or resume); `Setup` (`--init-only`, or `--init`/`--maintenance` in `-p` mode, "one-time preparation in CI or
  scripts"); `UserPromptSubmit` (before Claude processes a prompt; also on turns Claude Code starts on its own);
  `UserPromptExpansion` (a typed command expands; can block); `PreSkillShellCommand` (before a skill's injected shell
  command; can block); `PreToolUse` (can block); `PermissionRequest`; `PermissionDenied` (auto mode denies a call;
  `hookSpecificOutput.retry: true` tells the model it may retry; ignored when the classifier gave no verdict);
  `PostToolUse` (success); `PostToolUseFailure`; `PostToolBatch` ("After a full batch of parallel tool calls
  resolves, before the next model call"); `Notification`; `MessageDisplay`; `SubagentStart`; `SubagentStop`;
  `TaskCreated`; `TaskCompleted`; `Stop` (Claude finishes responding); `StopFailure` (turn ends on an API error);
  `TeammateIdle` (an agent-team teammate about to go idle); `InstructionsLoaded` (a CLAUDE.md or `.claude/rules/*.md`
  file loaded, at start and when lazily loaded); `ConfigChange`; `CwdChanged`; `DirectoryAdded`; `FileChanged`;
  `WorktreeCreate` (via `--worktree`, `isolation: "worktree"` or a background session; "Replaces default git
  behavior"); `WorktreeRemove`; `PreCompact`; `PostCompact`; `PreModelSwitch` (can block); `PostModelSwitch`;
  `Elicitation`; `ElicitationResult`; `SessionEnd`.
- Law: none stated.
- Sizes: 33 events in the table (lines 474-507; counted here from the table rows).
- Conditions: duplicate handlers: treated as the reference says (line 470).
- Cannot do: none stated.
- Depends on: P42-12.
- Place: hooks-guide.md:468-507.

## P42-21. Five kinds of hook handler (X-297 B16)
- What it is: `command` (a shell command; most hooks); `http` ("POST event data to a URL"); `mcp_tool` ("call a tool
  on a configured MCP server"); `prompt` ("single-turn LLM evaluation"); `agent` ("multi-turn verification with tool
  access", "experimental and may change").
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P42-28, P42-29, P42-30.
- Place: hooks-guide.md:509-514.

## P42-22. Several hooks on one call: they run in parallel and the most restrictive decision applies (X-297 B16)
- What it is: "When multiple `PreToolUse` hooks return a permission decision for the same tool call, the most
  restrictive decision applies". The hooks "execute in parallel": in the example a logging hook writes and exits 0
  ("reports no decision"), a guard exits 2; "The deny takes precedence ... The log entry is still written because the
  logging hook already ran." Also (line 963): when several `PreToolUse` hooks return `updatedInput`, "Claude Code
  doesn't merge the rewrites or guarantee which rewrite the tool runs with. Avoid having more than one hook rewrite
  the same tool's input."
- Law: order "`deny`, `defer`, `ask`, `allow`" (line 518). "Don't rely on one hook's `deny` to suppress side effects
  in another hook." (line 520).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: a deny does not stop the side effects of a parallel hook (line 520, 546); input rewrites are not merged
  (line 963).
- Depends on: P42-23, P42-24.
- Place: hooks-guide.md:516-546, 963.

## P42-23. The hook protocol: JSON on stdin, decision by exit code (X-297 B16)
- What it is: "Hooks communicate with Claude Code through stdin, stdout, stderr, and exit codes." Every event passes
  common fields (`session_id`, `cwd`) and event-specific ones; `PreToolUse` gets `hook_event_name`, `tool_name`,
  `tool_input`; `UserPromptSubmit` gets `prompt`; `SessionStart` gets `source` (`startup`, `resume`, `clear`,
  `compact`, `fork`). Exit 0 = "no decision; the normal permission flow applies" ("exit 0 doesn't approve it"); for
  `UserPromptSubmit`, `UserPromptExpansion`, `SessionStart` and `PostModelSwitch`, stdout is added to Claude's context
  as plain text. Exit 2 = block, with the reason on stderr; "Depending on the event, Claude receives it as feedback so
  it can adjust, the user sees it, or no message appears" (`ConfigChange`, `Elicitation`). "Some events can't be
  blocked: for `SessionStart` and others, exit 2 shows stderr to the user and execution continues."
- Law: "With an exit code besides 0 and 2 and no valid JSON output, the action proceeds on most events, unless the hook
  is one whose failure blocks the action. A hook with `onFailure` set to `"block"` is one example." (line 593).
- Sizes: none stated.
- Conditions: per-event exit-code rules (e.g. `WorktreeCreate`) are in the reference (line 598).
- Cannot do: "Command hooks communicate through stdout, stderr, and exit codes only. They can't trigger `/` commands
  or tool calls." (line 954).
- Depends on: P42-20.
- Place: hooks-guide.md:548-598, 954.

## P42-24. Structured decisions: JSON on stdout with exit 0 (X-297 B16)
- What it is: "Exit codes only let you block or stay silent. For more control, exit 0 and print a JSON object to
  stdout instead." `PreToolUse`: `hookSpecificOutput.permissionDecision` = `deny` (cancels the call, the reason fed
  back to Claude), `ask` (normal prompt to the user), `allow` (skips the interactive prompt), `defer` (only in
  non-interactive `-p` mode: "ends the turn with the tool call preserved, so an Agent SDK wrapper can collect input and
  resume"). With `allow`, deny and ask rules (including managed deny lists) still apply, and prompts still show for
  network-path reads, MCP tools marked `requiresUserInteraction`, SDK tools marked `always_ask` (unless the mode
  approves), and connector tools the organisation set to `ask`. `PreModelSwitch` uses the same field (`ask` outside
  interactive `/model` counts as refusal). `PostToolUse` and `Stop` use top-level `decision: "block"`;
  `PermissionRequest` uses `hookSpecificOutput.decision.behavior`. `UserPromptSubmit` injects text with
  `hookSpecificOutput.additionalContext`; "if you place it at the top level of the JSON, Claude Code silently ignores
  it". Text from `additionalContext` is injected "as a system reminder that Claude reads as plain text" (line 954).
- Law: "Use exit 2 to block with a stderr message, or exit 0 with JSON for structured control. Choose one approach
  per hook." (line 606).
- Sizes: none stated.
- Conditions: plan mode treats a hook `allow` for a file edit as if there were no hook (line 976).
- Cannot do: `allow` cannot loosen past permission rules (P42-32).
- Depends on: P42-23.
- Place: hooks-guide.md:600-650, 954.

## P42-25. Matchers: which occurrences of an event a hook sees (X-297 B16)
- What it is: "Without a matcher, a hook fires on every occurrence of its event." Each event matches on its own field
  (table): tool name for the tool events (`Bash`, `Edit|Write`, `mcp__.*`); start kind for `SessionStart`; end reason
  for `SessionEnd` (`clear`, `resume`, `logout`, `prompt_input_exit`, `other`); notification type; agent type for
  `SubagentStart`/`SubagentStop` (`general-purpose`, `Explore`, `Plan`, custom names); `manual`/`auto` for compaction;
  model name for model switches; configuration source; error type for `StopFailure` (`rate_limit`,
  `authentication_failed`, ..., `max_output_tokens`, ..., `unknown`); load reason for `InstructionsLoaded`
  (`session_start`, `nested_traversal`, `path_glob_match`, `include`, `compact`); MCP server name for elicitations;
  literal filenames for `FileChanged`; command name for `UserPromptExpansion`; `Bash`/`PowerShell` for
  `PreSkillShellCommand`. No matcher support (always fires): `UserPromptSubmit`, `PostToolBatch`, `Stop`,
  `TeammateIdle`, `TaskCreated`, `TaskCompleted`, `WorktreeCreate`, `WorktreeRemove`, `CwdChanged`, `MessageDisplay`.
  `|` or a comma separates alternatives. MCP tools are named `mcp__<server>__<tool>`; plugin-bundled servers use a
  scoped segment (`mcp__plugin_my-plugin_db__query`). Writing to stderr keeps stdout clean for JSON and sends the
  message to the debug log.
- Law: coverage note (line 675): "Claude can also create or modify files by running shell commands. If your hook must
  see every file change, such as for compliance scanning or audit logging, add a `Stop` hook that scans the working
  tree once per turn. For per-call coverage instead, also match `Bash|PowerShell` and have your script list modified
  and untracked files with `git status --porcelain`." Matching `Bash` alone "is not enough" (PowerShell).
- Sizes: none stated.
- Conditions: "Matchers are case-sensitive" (line 991).
- Cannot do: a tool-name matcher does not see file changes made through other tools (line 675).
- Depends on: P42-20.
- Place: hooks-guide.md:652-769, 991.

## P42-26. The `if` filter: tool name and arguments together, best effort (X-297 B16)
- What it is: `if` uses permission-rule syntax, e.g. `Bash(git *)`. For `Bash`, `PowerShell`, `Monitor` it matches
  the command; for `Read`, `Edit`, `Write`, `NotebookEdit` the file path; for `Grep`, `Glob` the `pattern` argument;
  other tools by full name only. For Bash each subcommand is checked, including inside `$()` and backticks
  (`npm test && git push` runs; `echo $(git log)` runs; `echo $(date)` does not). "patterns that specify more than the
  command name run the hook anyway on `$()`, backticks, or `$VAR`". "When Claude Code can't split the Bash input into
  subcommands, it runs your hook regardless of the pattern."
- Law: "Because the filter is best-effort, use the permission system rather than a hook to enforce a hard allow or
  deny." (line 814).
- Sizes: none stated.
- Conditions: "`if` only works on `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `PermissionRequest`,
  `PermissionDenied`, and `PreSkillShellCommand`. If you add it on any other event, the hook doesn't run." (line 820).
- Cannot do: not a hard filter (line 814).
- Depends on: P42-25.
- Place: hooks-guide.md:771-820.

## P42-27. Where a hook is defined sets its scope; switching all hooks off (X-297 B16)
- What it is: locations (table): `~/.claude/settings.json` (all one's projects, not shareable); `.claude/settings.json`
  (one project, committable); `.claude/settings.local.json` (one project, gitignored when Claude Code saves to it);
  managed policy settings (organisation-wide, admin-controlled); a plugin's `hooks/hooks.json` ("When plugin is
  enabled"); skill frontmatter; subagent frontmatter ("While that subagent is running"). `"disableAllHooks": true`
  turns hooks off; "Claude Code reads the value left after settings precedence applies, so a project's settings file
  can override yours. Hooks configured in managed settings still run unless `disableAllHooks` is also set there." With
  `allowManagedHooksOnly`, hooks in user, project and local settings "don't run and aren't listed" (line 1018).
  "If you edit settings files directly while Claude Code is running, the file watcher normally picks up hook changes
  automatically"; if not "after a few seconds", restart the session (line 1015).
- Law: none stated.
- Sizes: "a few seconds" (line 1015).
- Conditions: `/hooks` does not list hooks of a skill not yet invoked in the session (line 990).
- Cannot do: none stated.
- Depends on: P42-12.
- Place: hooks-guide.md:822-840, 985-1019.

## P42-28. Prompt-based hooks: a single model call returns the decision (X-297 B16)
- What it is: `type: "prompt"`: Claude Code "sends your prompt and the hook's input data to a Claude model to make
  the decision" (model selectable with `model`). The model returns JSON: `"ok": true` = handled as without the hook
  (permission prompts still apply); `"ok": false` by event: `Stop`/`SubagentStop`: "the `reason` is fed back to Claude
  so it keeps working, unless the response also sets `"impossible": true`", then the stop is allowed; `PreToolUse`:
  denied, by default the turn ends with a warning line, `continueOnBlock: true` returns the reason to Claude as the
  tool error; `PostToolUse`: same choice; `PostToolBatch`, `UserPromptSubmit`, `UserPromptExpansion`: the turn ends
  with a warning line. Example: a `Stop` hook asks whether all requested tasks are complete; if not, Claude gets "what
  remains to be done" and keeps working.
- Law: none stated.
- Sizes: default timeout 30 seconds (line 957).
- Conditions: "Use prompt hooks when the hook input data alone is enough to make a decision." (line 906).
- Cannot do: a single LLM call (line 882): no file reads or commands.
- Depends on: P42-21.
- Place: hooks-guide.md:842-874, 906, 957.

## P42-29. Agent-based hooks: a subagent verifies against the actual state (X-297 B16)
- What it is: "When verification requires inspecting files or running commands, use `type: "agent"` hooks." They
  "spawn a subagent that can read files, search code, and use other tools to verify conditions before returning a
  decision". Same `ok`/`reason` format; no `impossible` field; on `ok: false` handled as a prompt hook with
  `continueOnBlock: true` (the turn continues on `PreToolUse` and `PostToolUse`). `$ARGUMENTS` inserts the hook's
  JSON input into the prompt. Example: a `Stop` hook that runs the test suite before letting Claude stop.
- Law: none stated.
- Sizes: "run for up to 50 tool-use turns" (line 884); example `"timeout": 120` (line 897); default timeout 60
  seconds, or 30 on `UserPromptSubmit` (line 958).
- Conditions: "experimental. Behavior and configuration may change ... For production workflows, prefer command hooks"
  (line 880). "Use agent hooks when you need to verify something against the actual state of the codebase." (line 906).
- Cannot do: none stated beyond the above.
- Depends on: P42-21, P42-28.
- Place: hooks-guide.md:876-908, 958.

## P42-30. HTTP hooks: the decision made by an outside service; failure lets the action through unless set to block (X-297 B16)
- What it is: `type: "http"` posts the same JSON a command hook gets on stdin; the endpoint answers in the same JSON
  format. "2xx status: to block a tool call, return the appropriate `hookSpecificOutput` fields in the body." "Any other
  status, or the request fails: Claude Code reports a non-blocking error and lets the action continue, unless the hook
  is one whose failure blocks the action. To make a failed endpoint block the action, set `onFailure: "block"`." Header
  values interpolate only variables listed in `allowedEnvVars`; "all other `$VAR` references remain empty". Use: a
  web server, cloud function or "a team's shared audit service".
- Law: none stated.
- Sizes: default timeout 10 minutes (line 956).
- Conditions: as above.
- Cannot do: none stated.
- Depends on: P42-21, P42-24.
- Place: hooks-guide.md:910-946, 956.

## P42-31. Hook timeouts and other limits (X-297 B16)
- What it is: per-type default timeouts, overridable per hook with `timeout` in seconds. `PostToolUse` "can't undo
  actions since the tool has already executed". In a `-p` run with no permission host, outside `dontAsk` mode, "a call
  that would prompt you is denied unless something approves it, such as one of these hooks". "`Stop` hooks fire
  whenever Claude finishes responding, not only at task completion. They don't fire on user interrupts. API errors
  fire StopFailure instead."
- Law: none stated.
- Sizes: `command`, `http`, `mcp_tool`: 10 minutes; lowered to 30 seconds for `UserPromptSubmit`, `PreModelSwitch`,
  `PostModelSwitch`, and to 10 seconds for `MessageDisplay`; `prompt`: 30 seconds; `agent`: 60 seconds, or 30 on
  `UserPromptSubmit`; `SessionEnd` hooks of any type "share a 1.5-second budget", raised to match a longer per-hook
  timeout "up to 60 seconds" (lines 955-959).
- Conditions: as above.
- Cannot do: undo (line 960).
- Depends on: P42-21.
- Place: hooks-guide.md:948-963.

## P42-32. Hooks against permission modes: a deny holds in every mode, an allow cannot loosen rules (X-297 B16)
- What it is: "With a hook in a settings file or a plugin's `hooks/hooks.json` you can't loosen restrictions past what
  permission rules allow, and a hook's `"deny"` holds in every permission mode". A hook `allow` does not bypass deny
  rules and cannot suppress the listed prompts (network paths, `requiresUserInteraction`, `always_ask`, organisation
  `ask`). "a hook that returns `permissionDecision: "deny"` blocks the tool even in `bypassPermissions` mode or with
  `--dangerously-skip-permissions`. `PreToolUse` hooks fire before any permission-mode check, in every permission
  mode, including `dontAsk`. This lets you enforce policy that users can't bypass by changing their permission mode."
  Exception: on a machine without managed settings and `managed-mcp.json`, and a session not using `/login`
  credentials for a Team or Enterprise plan, "a mod can approve a call your `PreToolUse` hook blocked"; in plan mode
  only a read-only call.
- Law: as quoted (lines 967, 977).
- Sizes: none stated.
- Conditions: the mod exception (lines 981-983); an API key or long-lived `CLAUDE_CODE_OAUTH_TOKEN` session "isn't
  using that login, even when that login is stored" (line 981).
- Cannot do: in plan mode a hook `allow` for a file edit gets the same prompt as no hook (line 976).
- Depends on: P42-24.
- Place: hooks-guide.md:965-983.

## P42-33. A Stop hook that keeps the agent working, and its block cap (X-297 B16)
- What it is: a Stop hook that blocks makes Claude continue. "Claude Code overrides a Stop hook after it blocks eight
  times in a row with no tool call from Claude in between." The script should read `stop_hook_active` from its input
  and exit early when it is `true` (a continuation already triggered).
- Law: the cap: eight consecutive blocks with no tool call between (line 1024).
- Sizes: 8 (lines 1024, 1035); raised with `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP`.
- Conditions: "If your hook legitimately needs more than eight iterations to converge, raise the cap" (line 1035).
- Cannot do: none stated.
- Depends on: P42-24, P42-28.
- Place: hooks-guide.md:1020-1035.

## P42-34. Silent failure of hook output, and how it is seen (X-297 B16)
- What it is: a hook's JSON can be ignored with no error: (a) output before the JSON (e.g. a shell profile `echo`,
  which Git Bash and `BASH_ENV` setups still source): "Unless the hook is async, Claude Code reads output that doesn't
  start with `{` as plain text, so your JSON is ignored. Because the hook exited 0, the transcript shows no error
  either"; (b) a field at the wrong level (`permissionDecision` or `additionalContext` at top level): "Claude Code
  ignores the misplaced fields without reporting an error". JSON that parses but fails schema validation, or looks
  like JSON but is invalid, gives a notice "even on exit 0". On Windows without Git Bash, a failed or timed-out hook
  blocked the tool call ("blocking because Git Bash wasn't found"). Outcomes in the transcript (`Ctrl+O`): success
  (any `systemMessage`; `Stop hook says` for a Stop hook's `additionalContext`); blocking error (the block message;
  none on `ConfigChange`, `Elicitation`); non-blocking error (`PreToolUse:<tool> hook failed` with stderr; none on
  `Notification`). Debug log: `claude --debug`, strings `Hook output does not start with {` and `Hook JSON output had
  unrecognized keys`.
- Law: none stated.
- Sizes: none stated.
- Conditions: as above.
- Cannot do: none stated.
- Depends on: P42-23, P42-24.
- Place: hooks-guide.md:994-1010, 1037-1079.

---

# plugins_components.md ("Add components to a plugin")

## P42-35. A plugin is built from components, each found by a default folder that a manifest key replaces or adds to (X-297 B16)
- What it is: "A Claude Code plugin is built from components, such as skills, agents, hooks, and MCP servers. Each
  component has a default folder in the plugin, an optional manifest key in `.claude-plugin/plugin.json` that replaces
  or adds to that folder, and a name the user sees." Components of the example: skills, commands, subagents, hooks
  (and the scripts they call), a monitor, an output style, a colour theme, a workflow, an executable, an MCP server, an
  LSP server; "none is required". The manifest is optional ("Claude Code loads a plugin without one"); in it only
  `name` is required; `version` "keeps users on that version until you change it". Added components load after
  `/reload-plugins` or in a new session; `claude plugin validate .` checks files before loading. Replace or add, by
  key: `skills` adds to the `skills/` scan, "unlike `commands` and `agents`" (which replace it); hooks in
  `hooks/hooks.json` and the `hooks` key "both load"; `lspServers` adds to `.lsp.json`; for themes and output styles
  "setting the manifest key replaces the folder scan"; `experimental.monitors` is read instead of
  `monitors/monitors.json`. Plugin themes are read-only; a user's edit is saved as a copy.
- Law: none stated.
- Sizes: none stated.
- Conditions: on claude.ai or Cowork "a different set of components loads" (line 21).
- Cannot do: none stated.
- Depends on: none.
- Place: plugins_components.md:9-13, 23-56, 207-209, 241, 300, 348, 453, 476-498, 557.

## P42-36. Skills and commands in a plugin: description-matched, namespaced, and instructions only as skills (X-297 B16)
- What it is: a skill is `skills/<dir>/SKILL.md`; "Claude reads every skill's `description`, and when what the user
  asks for matches it ... Claude loads the skill's instructions and follows them"; the user can also run it as
  `/<plugin>:<directory>` (a frontmatter `name` replaces the last segment; the prefix stays). Who invokes it (Claude,
  user, or both) is set in frontmatter. A single `SKILL.md` at the plugin root loads as one skill when there is no
  `skills/` directory or key. "Claude Code doesn't load a `CLAUDE.md` at the plugin root" (validate warns); "To include
  instructions in a plugin, write them as a skill." "If a rule must hold every time ... add it to the plugin as a hook
  rather than a skill." Commands (`commands/<file>.md` -> `/<plugin>:<file>`, subdirectories add segments) are "the
  older format"; skills supersede them because a skill "can also carry supporting files in its directory". The
  `commands` key can define a command inline (`content`).
- Law: none stated.
- Sizes: none stated.
- Conditions: a root-level `SKILL.md` without `name` is named after its cache directory on a marketplace install (line
  242).
- Cannot do: a plugin cannot carry a CLAUDE.md as project context (line 244).
- Depends on: P42-35.
- Place: plugins_components.md:58-76, 211-282.

## P42-37. Plugin subagents: one file per agent, scoped names, a fixed set of frontmatter fields (X-297 B16)
- What it is: "A subagent is a separate assistant, with its own instructions and its own context window, that Claude
  can delegate a task to and get a result back from." Each Markdown file under `agents/` defines one: frontmatter
  names it and says when to use it; "the body is its system prompt". Name `<plugin>:<name>`; subfolders load
  recursively and join with colons (`agents/review/security.md` -> `my-plugin:review:security`); a file listed in the
  `agents` key loads without subfolder names. Supported fields: `name`, `description`, `model`, `effort`, `maxTurns`,
  `autoCompactWindow`, `tools`, `disallowedTools`, `skills`, `memory`, `background`, `omitClaudeMd`, `isolation`,
  `color`, and `experimental.cacheTtl`; "The only valid `isolation` value is `"worktree"`." Ignored: `permissionMode`,
  `hooks`, `mcpServers`, `initialPrompt`; "An agent file can't add hooks or MCP servers on its own". Frontmatter that
  does not parse: the agent "still loads with every field ignored", named after its file, description `Agent from
  my-plugin plugin`.
- Law: none stated.
- Sizes: a `name` longer than 256 characters is ignored (line 315).
- Conditions: as above.
- Cannot do: a plugin agent cannot set its permission mode, hooks or MCP servers (line 314).
- Depends on: P42-35.
- Place: plugins_components.md:78-88, 284-318.

## P42-38. Plugin hooks register at load and fire from then on (X-297 B16)
- What it is: hooks go in `hooks/hooks.json` "in the same shape as the `hooks` object in `settings.json`". "A
  plugin's hooks don't wait for one of the plugin's skills or commands to be used. Claude Code registers them when a
  session loads the plugin, and they fire on their events from then on. To limit when a hook runs, narrow its
  `matcher`." "When another enabled plugin has the same name, one of the two registers its `hooks/hooks.json` hooks
  and the other's are left out." Every hook process gets `CLAUDE_PLUGIN_ROOT`, `CLAUDE_PLUGIN_DATA` and
  `CLAUDE_PLUGIN_OPTION_<KEY>` per user-configuration value. Without `args` the command runs through a shell (quote the
  path); with `args`, each element is one argument, no shell. A plugin's own MCP tool is matched only by its full name
  `mcp__plugin_<plugin>_<server>__<tool>`; "A matcher on the server name alone never fires." A `modules` key in the
  same file lists JavaScript hook modules that run inside Claude Code and can draw in its interface: "A plugin with one
  is a mod."
- Law: none stated.
- Sizes: none stated.
- Conditions: a `PostToolUse` hook that exits 0 "shows nothing in the transcript" (line 346).
- Cannot do: none stated.
- Depends on: P42-35, P42-12.
- Place: plugins_components.md:90-108, 320-366.

## P42-39. Plugin MCP servers: naming, precedence and reload (X-297 B16)
- What it is: declared in `.mcp.json` at the plugin root (same shape as a project's). Server name
  `plugin:<plugin>:<server>`; tool name `mcp__plugin_<plugin>_<server>__<tool>` (used in permission rules and hook
  matchers). "When a manifest server has the same name as one in `.mcp.json`, the manifest server replaces it." On
  `/reload-plugins`, "a server whose configuration is unchanged keeps its connection. A server whose configuration
  changed reconnects, and one you removed disconnects." A packaged MCPB server (`.mcpb` or older `.dxt`) takes its
  name from its bundle manifest; "A bundled server with a required setting that has no saved value doesn't start."
  A local stdio server runs in Claude Code and local Cowork, "but not on claude.ai"; a remote `https://` server
  reaches those users as a connector.
- Law: none stated.
- Sizes: version floors: validate checks `.mcp.json` from v2.1.281 (line 387); `--config <server>.<key>=<value>` at
  install from v2.1.285 (line 424).
- Conditions: as above.
- Cannot do: none stated.
- Depends on: P42-35.
- Place: plugins_components.md:180-191, 368-426.

## P42-40. LSP servers in a plugin: one server per file extension, size limits on the protocol stream (X-297 B16)
- What it is: `.lsp.json` maps server name to configuration (`command`, `args`, `extensionToLanguage` with at least one
  extension). "Your plugin configures the connection but doesn't install the server binary, and each file extension
  gets one server": a missing binary fails to start; "when two enabled servers claim the same extension, the first
  registered handles those files and the other isn't used for them". An invalid `.lsp.json` "still passes" validate
  and is skipped at load. "Claude Code reads a server's stdout as protocol messages only"; a server over either size
  limit or writing non-protocol output to stdout is disconnected, and the disconnect "counts ... as a crash for
  `restartOnCrash` and `maxRestarts`".
- Law: none stated.
- Sizes: message headers up to 64 KiB, message body up to 32 MiB (line 457).
- Conditions: if an official code-intelligence plugin covers the language, install that instead (line 430).
- Cannot do: does not install the binary (line 448).
- Depends on: P42-35.
- Place: plugins_components.md:193-205, 428-459.

## P42-41. A plugin workflow: a script that orchestrates subagents (X-297 B16)
- What it is: `workflows/` holds `.js` files: "a `meta` block, then a script body that orchestrates several
  subagents", run as `/<plugin>:<name>`. The example: one `agent(...)` call with a JSON `schema` lists files; then
  `pipeline(found.files, file => agent(..., { label: file }))` runs one agent per file; `return
  audits.filter(Boolean)`.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated (the workflow page itself is not in this packet).
- Depends on: P42-35.
- Place: plugins_components.md:147-164.

## P42-42. Plugin executables on the shell's PATH, after the user's own entries (X-297 B16)
- What it is: files in `bin/` are on the Bash tool's `PATH` while the plugin is enabled, so Claude "can run them as
  bare commands" with nothing installed by the user. "Plugin `bin/` directories come after the user's own `PATH`
  entries, so a plugin can't shadow `git`, `ls`, or another system command." The PowerShell tool finds them outside the
  sandbox; "a sandboxed PowerShell command doesn't". claude.ai and Cowork do not install a plugin with a top-level
  `bin/`.
- Law: none stated.
- Sizes: none stated.
- Conditions: as above.
- Cannot do: cannot shadow system commands (line 472).
- Depends on: P42-35.
- Place: plugins_components.md:166-171, 461-474.

## P42-43. Monitors: a background command whose output reaches the model as notifications (X-297 B16)
- What it is: "A monitor is a shell command that runs in the background for the whole session. What it prints reaches
  Claude as notifications, so Claude can react to a log or a status change without being asked to watch it." A `when`
  field can instead start it the first time a named skill runs. It runs in a shell in the session's working
  directory, "with your full user permissions and outside the sandbox".
- Law: none stated.
- Sizes: requires v2.1.310 or later on Bedrock, Claude Platform on AWS, Google Cloud's Agent Platform, Microsoft
  Foundry, or with telemetry/nonessential traffic off (line 553).
- Conditions: does not start in non-interactive `-p` mode; never gets `${user_config.*}` (a monitor that references
  one doesn't start) nor `CLAUDE_PLUGIN_OPTION_<KEY>`; "if you disable a plugin mid-session, Claude Code doesn't stop
  monitors that are already running. They stop when the session ends" (lines 552-555).
- Cannot do: as in Conditions.
- Depends on: P42-35.
- Place: plugins_components.md:110-120, 534-559.

## P42-44. Channels: an outside system sends messages into a session (X-297 B16)
- What it is: "A channel lets an outside system such as a chat app send messages into a session. In a plugin, a
  channel is one of the MCP servers plus a `channels` entry that binds to it and can prompt for its own
  configuration." `server` must match a key in `mcpServers`.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: what the server must implement is in the channels reference, not here (line 532).
- Depends on: P42-39.
- Place: plugins_components.md:500-532.

## P42-45. User configuration asked for by the plugin, secrets kept out of settings (X-297 B16)
- What it is: values the plugin needs are declared in `userConfig`, "so users don't edit `settings.json` themselves";
  each appears in a dialog (title, description). `"sensitive": true` masks the input and stores the value "in secure
  storage rather than `settings.json`". The dialog opens for unset options on install in `/plugin`, on `/plugin
  install` in a session, on enabling from the Installed tab, and on `/plugin configure`. "The `claude plugin install`
  shell command never prompts"; values come by `--config KEY=VALUE` or `claude plugin configure --values-stdin`; unset
  options print `userConfig options not yet set`.
- Law: none stated.
- Sizes: none stated.
- Conditions: as above.
- Cannot do: none stated.
- Depends on: P42-35.
- Place: plugins_components.md:561-604.

## P42-46. Location-independent paths: an install root that changes per version and a data directory that persists (X-297 B16)
- What it is: "You don't know where your plugin will be installed", so files and data are referred to by variables,
  substituted in skill, command and agent content, hook and monitor commands, MCP and LSP configurations, and exported
  to hook, MCP and LSP processes. `${CLAUDE_PLUGIN_ROOT}`: the install directory; "Each version has its own cache
  directory, so the path changes when the plugin updates. Don't write state there". `${CLAUDE_PLUGIN_DATA}`: "a
  directory that survives updates", `~/.claude/plugins/data/<id>/`, created when first referenced (`<id>` with every
  character other than letters, digits, `_`, `-` replaced by `-`). `${CLAUDE_PROJECT_DIR}`: the project root. A
  `SessionStart` hook installs `node_modules` into the data directory on first run and "again after an update changes
  `package.json`" (by `diff -q` of the two copies; on failure the copy is removed so the next start retries).
- Law: none stated.
- Sizes: none stated.
- Conditions: on Windows substituted paths use forward slashes, except in exec-form hooks and PowerShell hooks (line
  616). Marketplace installs install eligible Node dependencies automatically when caching (line 620).
- Cannot do: none stated.
- Depends on: P42-35.
- Place: plugins_components.md:606-639.

---

# plugins_create.md ("Create a Claude Code plugin")

## P42-47. Standalone set-up against a plugin: one loadable, prefixed unit (X-297 B16)
- What it is: "A plugin is a directory of skills, agents, hooks, and MCP servers, plus a `plugin.json` file, called
  the manifest, that names the plugin. Claude Code loads the directory as one unit". The standalone forms "all work
  standalone in your project or home directory. Keep that standalone setup while it serves one project or only you.
  Make a plugin when you want to share the setup with others, install it in several projects, or publish versioned
  releases." Moving into a plugin changes location (plugin root: `skills/`, `agents/`, `hooks/hooks.json`, `.mcp.json`)
  and names: "plugin skills and agents get the plugin name as a prefix ... so two plugins can each provide a `hello`
  skill without colliding". `name` (required, no spaces) "becomes the prefix on every skill and agent". Only
  `plugin.json` goes in `.claude-plugin/`: "Components saved there don't load." Three ways to share: send the
  directory or a `.zip`; list it in one's own marketplace (teammates "receive your updates"); submit to Anthropic's
  directory (after review).
- Law: none stated.
- Sizes: none stated.
- Conditions: with `--plugin-dir` and no manifest, the plugin is named after its directory (line 147).
- Cannot do: none stated.
- Depends on: P42-35.
- Place: plugins_create.md:9-35, 55-77, 131-158.

## P42-48. Loading a plugin for one session, and holding a mid-session change that would invalidate the prompt cache (X-297 B16)
- What it is: without a marketplace a plugin loads by `--plugin-dir` (a directory or `.zip`, repeatable),
  `--plugin-url` (a `.zip` fetched at startup), or `CLAUDE_CODE_PLUGIN_DIRS` (absolute paths, in addition to
  `--plugin-dir`; project and local settings cannot set it). A folder with no `.claude-plugin/` and no components at
  its top level is a folder of plugins: "Each immediate subfolder that has a `.claude-plugin/plugin.json` manifest and
  no leading `.` in its name then loads as a separate plugin. Everything else in the folder is skipped without an
  error." In an interactive session subfolders added later load, removed ones unload, each with a message. "If loading
  or unloading a plugin mid-conversation would invalidate the prompt cache, the change is held instead, and the
  message tells you to run `/reload-plugins` to apply it." Edits during a session apply with `/reload-plugins`. If a
  URL archive cannot be fetched or is invalid, Claude Code "starts without the plugin and records a plugin load error".
  A marketplace root given to `--plugin-dir` loads nothing under `plugins/` "and you see no error" (line 273).
- Law: none stated.
- Sizes: version floors: folder of plugins v2.1.265 (line 190); folder with a `marketplace.json` beside the plugins
  v2.1.281 (line 194); `CLAUDE_CODE_PLUGIN_DIRS` v2.1.280 (line 219).
- Conditions: managed settings can turn off `--plugin-dir` and `CLAUDE_CODE_PLUGIN_DIRS` (line 221).
- Cannot do: nothing is installed or enabled from a `marketplace.json` in such a folder: "Claude Code doesn't read it"
  (line 194).
- Depends on: P42-47.
- Place: plugins_create.md:160-221, 271-273.

## P42-49. A plugin that loads in every session from the personal skills directory (X-297 B16)
- What it is: "a folder there [`~/.claude/skills/`] that contains a `.claude-plugin/plugin.json` is a skills-directory
  plugin"; unless blocked by the administrator, "Claude Code loads each one when a session starts, with no flag and no
  install step". `claude plugin init <name>` scaffolds one (manifest and root `SKILL.md`), id `<name>@skills-dir`. The
  root skill is invoked as `/<name>` (it is also a personal skill); skills under `skills/` get the prefix. Stop by
  deleting the directory or `claude plugin disable <name>@skills-dir`. For one repository, the same layout at
  `<project>/.claude/skills/<name>/`.
- Law: none stated.
- Sizes: none stated.
- Conditions: the personal directory is shared by all one's projects on the machine (line 249); conditions for the
  repository form are in another page (line 249).
- Cannot do: none stated.
- Depends on: P42-47.
- Place: plugins_create.md:223-249.

## P42-50. Ordered checks of what was loaded (X-297 B16)
- What it is: "When a change to your plugin doesn't show up, work through these checks in order. Each one tells you
  what Claude Code did with the plugin": (1) `claude plugin validate <path>` checks the manifest and the frontmatter of
  every skill, agent and command file, exit `0` on pass, `--strict` fails on warnings; (2) `/reload-plugins` prints one
  `Reloaded:` line with counts; (3) `/plugin`: Installed tab lists the components found, Errors tab "lists what failed
  to load and why"; (4) `claude plugin list` prints load status; (5) the managed-settings block on skills-directory
  plugins. MCP: `/mcp` status. Hook: debug logging, trigger the event, read the log. Typical failures named:
  `<component> path not found`; skills directory inside `.claude-plugin/`; the `userConfig` dialog not shown under
  `--plugin-dir` or shell install.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: validate does not check `.lsp.json` (see P42-40).
- Depends on: P42-47.
- Place: plugins_create.md:101-109, 251-281.

## P42-51. Behaviour test: the same cases run with and without the plugin, the difference scored (X-297 B16)
- What it is: "A plugin that loads without errors can still fail to steer Claude the way you intend. `claude plugin
  eval` ... runs your test cases with and without the plugin and scores the difference." Next steps: "write eval cases
  and run them with `claude plugin eval` to check how reliably the plugin guides Claude's behavior".
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: how cases are scored is on another page (line 285).
- Depends on: none.
- Place: plugins_create.md:283-285, 380.

## P42-52. Moving a `.claude/` set-up into a plugin: duplicates while both exist (X-297 B16)
- What it is: skills, agents and commands are copied to the plugin root unchanged; hooks move from the settings file to
  `hooks/hooks.json` ("The format is the same"). While the originals remain: skills and agents exist under both names
  (`/deploy` and `/my-plugin:deploy`; Claude "sees `reviewer` and `my-plugin:reviewer` as two subagents"); "hooks have
  no prefix, so a hook that is in both your settings file and `hooks/hooks.json` runs twice each time its event
  fires". After confirming, the originals are deleted.
- Law: none stated.
- Sizes: "runs twice" (line 373).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P42-47, P42-7 (hooks merge).
- Place: plugins_create.md:287-375.

---

# plugins_dependencies.md ("Plugin dependencies")

## P42-53. A dependency pinned by a semantic-version range against a break on update (X-297 B16)
- What it is: a plugin dependency is "another plugin that your plugin relies on, such as one whose MCP server or skill
  it calls". "Without a version constraint, your plugin accepts any new release of a dependency. If that release
  renames an MCP tool your plugin calls, your plugin breaks for everyone who updates." With `~2.1.0`, users "keep
  receiving `2.1.x` patches of the dependency and never move to `2.2`"; to upgrade, the author tests a newer release
  and publishes a wider constraint. Entries in `dependencies`: a bare name (any version), `"name@marketplace"`, or an
  object {`name` (required), `version` (an npm semver range: `~2.1.0`, `^2.0`, `>=1.4`, `=2.1.0`), `marketplace`}.
- Law: "A range doesn't match pre-release versions such as `2.0.0-beta.1` unless you opt in with a pre-release suffix
  such as `^2.0.0-0`." (line 54).
- Sizes: none stated beyond the version examples.
- Conditions: as above.
- Cannot do: none stated.
- Depends on: P42-55.
- Place: plugins_dependencies.md:9, 23-54.

## P42-54. A bundle: a plugin that is only a list of dependencies (X-297 B16)
- What it is: "publish a plugin whose manifest contains a `name` and a `dependencies` array. A plugin manifest needs
  only `name`, so this is a valid plugin." Users run one install. Adding to the set is a new bundle version; it reaches
  users by marketplace auto-update (which installs the added dependency) or by `claude plugin update` then
  `/reload-plugins`. Organisation-wide: `enabledPlugins` in managed settings.
- Law: none stated.
- Sizes: auto-update install of the added dependency requires v2.1.319 (line 78).
- Conditions: when the marketplace does not auto-update by default (line 76).
- Cannot do: none stated.
- Depends on: P42-53, P42-58.
- Place: plugins_dependencies.md:56-83.

## P42-55. Cross-source installs refused unless allow-listed (X-297 B16)
- What it is: "By default, Claude Code doesn't install a dependency from a different marketplace than the declaring
  plugin's own, unless the user already has that dependency installed and enabled at the same scope. This default
  prevents one marketplace from silently installing plugins from a source the user hasn't reviewed." The root
  marketplace's `allowCrossMarketplaceDependenciesOn` lists permitted marketplaces. Off the list: a dependency
  declared in the marketplace entry makes the install refuse with a named message; one declared in `plugin.json` lets
  the install complete without it, and the dependent "then fails to load". "The allowlist check doesn't apply to a
  dependency that is already enabled."
- Law: none stated.
- Sizes: none stated.
- Conditions: as above.
- Cannot do: none stated.
- Depends on: P42-53.
- Place: plugins_dependencies.md:85-115.

## P42-56. A local copy satisfies a dependency, unchecked for version; the dependent stops loading when it is absent (X-297 B16)
- What it is: two `--plugin-dir` flags (dependency and dependent) let "The local copy of the dependency satisf[y] your
  plugin's dependency entry"; "a version constraint isn't checked against a local copy". "Until you install the
  dependency from its marketplace, your plugin stops loading whenever the local copy is disabled or absent": disabled
  copy -> dependent disabled at next load (error `is disabled — enable it or remove the dependency`, `<name>@inline`);
  session started without the flag -> reported not installed.
- Law: none stated.
- Sizes: marketplace-naming entries match the local copy from v2.1.242 (line 128); one parent folder for both from
  v2.1.265 (line 135).
- Conditions: as above.
- Cannot do: version range not checked locally (line 127).
- Depends on: P42-48.
- Place: plugins_dependencies.md:117-135.

## P42-57. Releases resolved by tags named for the plugin; the tag command's checks (X-297 B16)
- What it is: "A constraint resolves against git tags on the repository that hosts the plugin" (the plugin's own
  repository for `github`, `url`, `git-subdir` sources; the marketplace repository for a relative path). Tag form
  `<plugin-name>--v<version>`; "The plugin-name prefix lets one marketplace repository host several plugins with
  independent version histories." `claude plugin tag` builds the name from the manifest and before tagging: validates
  the plugin; checks `plugin.json` and the marketplace entry agree on the version (inside a marketplace checkout);
  "Requires a clean working tree under the plugin directory"; "Refuses if the tag already exists". `--dry-run` shows the
  plan. A manual `git tag` is allowed if both versions are kept in sync by hand.
- Law: tag name `<plugin-name>--v<version>`, `<version>` = the `version` in that commit's `plugin.json` (line 146).
- Sizes: none stated.
- Conditions: tag resolution "applies only to git-backed sources" (line 171).
- Cannot do: none stated.
- Depends on: P42-53.
- Place: plugins_dependencies.md:137-167.

## P42-58. Non-git sources: the constraint is checked at load, not at install; when missing dependencies install (X-297 B16)
- What it is: for `npm`, `archive`, `command` sources "your users can get a version outside the constraint. The
  constraint is still checked when the plugin loads, and the dependent plugin is disabled if the installed version
  doesn't satisfy it". The version checked is the dependency's `plugin.json` `version`; "a `plugin.json` that sets no
  version satisfies no constraint". Claude Code never installs a `command`-source dependency itself and never runs a
  dependency's `headersHelper`. A missing declared dependency is installed by: `claude plugin install`,
  `/reload-plugins`, marketplace auto-update, re-running install, `claude plugin update` or Update now (unless
  non-essential traffic is off), `claude plugin marketplace add`.
- Law: none stated.
- Sizes: update-driven install requires v2.1.319 (line 184).
- Conditions: as above.
- Cannot do: as above.
- Depends on: P42-57.
- Place: plugins_dependencies.md:169-185.

## P42-59. Resolution: the highest tag satisfying every installed plugin's range (X-297 B16)
- What it is: for one constraint Claude Code "looks up the highest `secrets-vault--v` tag that satisfies `~2.1.0`".
  No satisfying tag: a plugin with its own repository fails install (`has no git tag satisfying`); a relative-path
  plugin installs the marketplace's current copy and the constraint is checked at load (dependent stays disabled;
  `claude plugin list` shows `Requires ... ~2.1.0, installed 3.0.0`). A local-folder marketplace resolves against the
  folder's git tags if it is a repository, else installs current contents. Several plugins constraining one
  dependency: "it looks up the highest tag that satisfies all of their ranges". Table: `^2.0` + `>=2.1` -> a `2.x` at
  or above `2.1.0`; `~2.1` + `~3.0` -> installing B fails `has conflicting version requirements`, A and the dependency
  unchanged; `=2.1.0` + none -> stays `2.1.0`, auto-update skips newer versions. Non-overlapping ranges: auto-update
  leaves the dependency and the Errors tab names the constraining plugin; overlapping but no tag: falls back to the
  marketplace copy, skipping if outside any range. Uninstalling the last constraining plugin lets the dependency
  resume tracking its marketplace entry. Resolved versions show with a commit suffix; "Constraint checks use the tag's
  version rather than the `version` in `plugin.json`, even if `plugin.json` at that commit lags behind." A force-moved
  tag makes the next install fetch the new commit ("a plugin's version becomes its cache key").
- Law: highest tag satisfying the intersection of all installed ranges (lines 193, 210).
- Sizes: commit suffix of 12 characters, e.g. `2.1.0-8713c5b11005` (line 202).
- Conditions: as above.
- Cannot do: none stated.
- Depends on: P42-57.
- Place: plugins_dependencies.md:187-222.

## P42-60. Dependencies for a plugin synced from an account (no marketplace) (X-297 B16)
- What it is: a plugin turned on from a claude.ai account loads as `<name>@synced` "with no marketplace". A dependency
  entry naming a marketplace counts as met when the dependency is installed from that marketplace and enabled (range
  checked against its version), or a claude.ai plugin of the same name is enabled (range checked against its
  `version`; "a plugin that states no `version` passes the check"). "A claude.ai plugin meets the entry only when your
  plugin also loads from claude.ai." `claude plugin prune` removes auto-installed dependencies no plugin needs.
- Law: none stated.
- Sizes: none stated.
- Conditions: as above.
- Cannot do: none stated.
- Depends on: P42-53.
- Place: plugins_dependencies.md:224-237.

---

# plugins_manifest-reference.md ("Plugin manifest reference")

## P42-61. Manifest validation: unknown top-level keys stripped, unknown keys in strict objects refused (X-297 B16)
- What it is: the manifest is optional ("Without it, Claude Code loads the components it finds in the standard
  layout"; name from the marketplace entry or the directory). "An unrecognized top-level key is stripped, and an
  unrecognized key inside a `userConfig` option, `channels` entry, `lspServers` config, or `monitors` entry is
  rejected": top level -> stripped, plugin loads, validate warns; strict objects -> error, "the plugin doesn't load".
  `claude plugin validate` "is the authoritative check"; three results: `Validation passed`; `Validation passed with
  warnings` (unknown top-level field, a `name` not kebab-case, missing `version`, `description` or `author`;
  `--strict` "to turn warnings into failures in CI"); `Validation failed` (type mismatch, a missing path or one that
  escapes the root, unknown key in a strict object; "Claude Code reports the same problem when it loads the plugin").
  MCP entry checks: errors for an entry that would be dropped at load, a `${user_config.KEY}` to an undeclared option,
  an invalid remote `url`; warnings for `http://`/`ws://` to a non-loopback host and "a header value that looks like a
  literal credential".
- Law: none stated.
- Sizes: MCP checks require v2.1.281 (line 113).
- Conditions: as above.
- Cannot do: none stated.
- Depends on: P42-35.
- Place: plugins_manifest-reference.md:28-34, 92-116.

## P42-62. The name as namespace, and the reserved-name check (X-297 B16)
- What it is: `name` is "the only required key"; "Claude Code namespaces every component under it" (`deploy-tools:
  reviewer`). It must be non-empty, without spaces, `@`, `:`, path separators, control or bidirectional characters;
  kebab-case. Validate checks the name "doesn't pass as one of Anthropic's own plugins", ignoring case and treating
  any run of separators as one: error for names starting `claude-`, `anthropic-`, `anthropics-`, `cc-plugin-`; for
  exactly `claude`, `anthropic`, `anthropics`, `claude-code`, `claude-mods`; for `official` beside `claude` or
  `anthropic`; warning for those words as a whole word elsewhere. "`claude plugin init` and `claude plugin tag` refuse
  a name that draws the error. Claude Code still installs and loads a plugin whose name they refuse." `displayName` is
  for display only, "isn't used for namespacing or lookup".
- Law: the table lines 172-177.
- Sizes: none stated.
- Conditions: as above.
- Cannot do: the check does not stop install or load (line 179).
- Depends on: P42-61.
- Place: plugins_manifest-reference.md:118-128, 164-185.

## P42-63. Declared fields that Claude Code does not act on (X-297 B16)
- What it is: several fields are carried for other readers and change nothing at load: `$schema` ("Claude Code
  ignores it at load time"); `metadata` ("Claude Code doesn't read it"); `icon`, `documentationUrl`, `supportUrl`,
  `privacyPolicyUrl`, `termsOfServiceUrl` (read by Anthropic's directory; "Claude Code ignores them at load time");
  `repository` ("Not validated"); `network` ("The hosts your plugin reaches ... `claude plugin validate` lists them.
  The field doesn't allow or block any host"). `engines` is acted on: a semver range of Claude Code versions under
  `claude-code`.
- Law: none stated.
- Sizes: `engines` requires v2.1.323; versions v2.0.15 to v2.1.75 "reject the manifest with an `Unrecognized key`
  error when it has the field" (line 143); `network` requires v2.1.328 (line 145); directory fields not reported as
  unknown from v2.1.281, earlier versions warn so `--strict` fails (line 203).
- Conditions: as above.
- Cannot do: `network` does not enforce (line 145).
- Depends on: P42-61.
- Place: plugins_manifest-reference.md:124-160, 191-203.

## P42-64. Version pinning and the enabled-by-default setting that persists across updates (X-297 B16)
- What it is: `version` is "not checked against semver. Setting it pins the plugin to that version until you change
  it". Not pinned by it: a plugin with a `command` source, one from a marketplace hosted on claude.ai, one loaded in
  place from a local-path marketplace. `defaultEnabled` (default `true`) applies when the user has not set
  `enabledPlugins`; the marketplace entry's value overrides it. "When a user installs a marketplace plugin and it
  starts enabled, the marketplace plugins it depends on also start enabled, even when those plugins set this field to
  `false`." "Once a user's `enabledPlugins` entry is written, it persists across plugin updates, so changing
  `defaultEnabled` in a later release doesn't change the setting for an existing user."
- Law: none stated.
- Sizes: none stated.
- Conditions: as above.
- Cannot do: a later `defaultEnabled` change does not reach existing users (line 211).
- Depends on: P42-53.
- Place: plugins_manifest-reference.md:187-211.

## P42-65. How each component key combines with its default location: replace, add or merge; later names win (X-297 B16)
- What it is: "Each component key either replaces its default location, adds to it, or merges with it". Replaces:
  `commands`, `agents`, `outputStyles`, `workflows`, `experimental.themes`, `experimental.monitors` (to keep the
  default, list it: `["./commands/", "./extras/"]`). Adds: `skills`. Merges: `hooks`, `mcpServers`, `lspServers`: "The
  default file loads first, and what the manifest declares merges into it". For `mcpServers` and `lspServers`: the
  root file first, "then each declared shape in order. A server name declared later replaces an earlier one." A
  default folder that a set key replaces is not loaded, with the warning `Default <folder>/ folder is ignored because
  the manifest sets "<key>"` (avoided by naming a path inside the folder). Accepted shapes: path-only fields (`agents`
  `.md` files only, "Directories aren't accepted"; `skills` directories only); `commands` path, array or map (each map
  value sets exactly one of `source` or `content`, with optional `description`, `argumentHint`, `model`,
  `allowedTools`); `hooks` file path (with a `"hooks"` wrapper; a file without it "fails to load"), inline event map
  (no wrapper), or an array; `mcpServers` `.json` path, `.mcpb`/`.dxt` bundle path or URL (extracted into `mcpb/`
  under the plugins root), inline map.
- Law: the three classes (lines 414-416); "A server name declared later replaces an earlier one" (lines 306, 323).
- Sizes: none stated.
- Conditions: a bundle path or URL must end `.mcpb` or `.dxt` (line 317).
- Cannot do: none stated.
- Depends on: P42-35.
- Place: plugins_manifest-reference.md:217-317, 410-420.

## P42-66. LSP server configuration: timeouts, restarts, diagnostics pushed after edits (X-297 B16)
- What it is: each server config is strict: `command` (required; no spaces unless it starts with `/`),
  `extensionToLanguage` (required, at least one), `args`, `transport` (`stdio` default or `socket`; "Claude Code
  accepts `socket` but runs every server over stdio"), `env`, `initializationOptions`, `settings`, `workspaceFolder`,
  `startupTimeout`, `shutdownTimeout` (on elapse "Claude Code terminates the server process"), `requestTimeout` ("a
  request the server never answers fails after 60 seconds"), `restartOnCrash` (default `true`), `maxRestarts`
  ("Restart attempts before giving up, zero or more"), `diagnostics` ("Whether to push diagnostics into context after
  edits. Defaults to `true`").
- Law: none stated.
- Sizes: `shutdownTimeout` default 60000 ms from v2.1.333 (line 338); `requestTimeout` default 60000 ms, i.e. 60
  seconds, requires v2.1.288 (line 339).
- Conditions: as above.
- Cannot do: socket transport is not used (line 332).
- Depends on: P42-40.
- Place: plugins_manifest-reference.md:319-358.

## P42-67. Monitor start condition: always, or on first use of a named skill (X-297 B16)
- What it is: each monitor entry is strict: `name` (unique in the plugin), `command` ("a persistent background process
  in the session working directory"), `description` ("shown in the task panel and notification summaries"), `when`:
  `"always"` (default; "starts at session start and on plugin reload") or `"on-skill-invoke:<skill>"` ("starts the
  first time that skill runs"). Omitting the key loads `monitors/monitors.json` if present.
- Law: none stated.
- Sizes: none stated.
- Conditions: `command` cannot reference `${user_config.*}` (line 390).
- Cannot do: as above.
- Depends on: P42-43.
- Place: plugins_manifest-reference.md:360-390.

## P42-68. Path rules: relative, prefixed, contained and existing (X-297 B16)
- What it is: "Every component path in a manifest is relative to the plugin root and must start with `./`" (`skills`
  also takes `"."`; `mcpServers` an `https://` bundle URL). "Every component path must resolve inside the plugin root
  and must exist." A path outside the root "doesn't load" (`<component> path escapes plugin directory`; validate:
  `Path contains ".." which could be a path traversal attempt`); a missing path "doesn't load" (`path not found`).
  `experimental.evals` is not a component path; with an array, only the first entry is used.
- Law: as quoted (lines 394, 403).
- Sizes: validate's check for `outputStyles`, `lspServers`, `monitors`, `themes` paths requires v2.1.283 (line 408).
- Conditions: as above.
- Cannot do: none stated.
- Depends on: P42-61.
- Place: plugins_manifest-reference.md:392-408.

## P42-69. User configuration: schema, storage, and values kept out of fields a shell re-parses (X-297 B16)
- What it is: `userConfig` keys are identifiers (letters, digits, underscores, not starting with a digit); each value is
  strict: `type` (`string`, `number`, `boolean`, `directory`, `file`), `title`, `description` (required); `required`,
  `default`, `options`, `multiple`, `sensitive`, `min`/`max`. Each option of each enabled plugin is also a row in
  `/config`, except sensitive options and `multiple` lists. Storage: non-sensitive under `pluginConfigs` in the user's
  `settings.json`; sensitive in the platform's secure credential store. Reference forms: `${user_config.KEY}` in MCP
  and LSP config, exec-form hook `args`, and skill and agent content ("only non-sensitive values are substituted, and a
  sensitive value there becomes a placeholder"); `CLAUDE_PLUGIN_OPTION_<KEY>` exported to hook processes. "Shell-form
  hook commands, monitor commands, and MCP `headersHelper` reject `${user_config.*}`. A component that references it in
  one of these fields fails with an error instead of running, because the field's value is passed to a shell that
  would re-parse the substituted value." Monitors and `headersHelper` get no option values through Claude Code; "the
  ... script has to obtain the value on its own". A channel's own `userConfig` substitutes into its server's `env`.
- Law: the rejection rule as quoted (line 501).
- Sizes: each `options` label 1 to 64 characters (line 486); `options` requires v2.1.271, older versions "can't load
  the plugin" (lines 437, 484); `/config` rows require v2.1.269 (line 442).
- Conditions: `options` only on a `string` field that is not `multiple` or `sensitive`; `default` one of the options
  or `required: true`; a plugin whose `options` break the rules "fails to load" (line 486).
- Cannot do: as above.
- Depends on: P42-45.
- Place: plugins_manifest-reference.md:422-549.

## P42-70. Where each path variable resolves and which processes receive it (X-297 B16)
- What it is: three variables (`CLAUDE_PLUGIN_ROOT`: the installed version's absolute path; `CLAUDE_PLUGIN_DATA`:
  kept across updates; `CLAUDE_PROJECT_DIR`). Resolution by component (table): hook commands: anywhere in `command`
  and `args`, exported (`ROOT`, `DATA`, `PROJECT_DIR`, `OPTION_<KEY>`); monitor commands: in `command`, "Not
  exported"; MCP stdio: `command`, `args`, `env`, exported (three); MCP `http`/`sse`/`ws`: `url`, `headers`,
  `headersHelper`; LSP: `command`, `args`, `env`, `workspaceFolder`, exported (three); skill, command and agent
  content: anywhere in the body. "The variables aren't present in the environment of commands Claude runs through the
  Bash tool, in the main session or in a subagent." By default the data directory is deleted when the plugin is
  uninstalled from the last place it is installed (`--keep-data` keeps it). Quoting: exec form with `args`, or double
  quotes in shell form; validate warns on an unquoted variable in a shell-form hook (unless `shell` is
  `"powershell"`).
- Law: the table lines 569-576.
- Sizes: none stated.
- Conditions: Windows forward slashes, except exec-form and PowerShell hooks (line 608).
- Cannot do: no variables in the Bash tool's environment (line 578).
- Depends on: P42-46.
- Place: plugins_manifest-reference.md:551-608.

## P42-71. A marketplace entry against the plugin's own manifest: serve, append, or conflict (X-297 B16)
- What it is: "The entry either serves as the manifest, adds components to it, or conflicts with it". No `plugin.json`:
  the entry is the manifest (its `hooks` must be inline). `plugin.json` present, `strict` unset or `true` (default):
  the manifest loads and the entry's `commands`, `agents`, `skills`, `outputStyles`, `themes` are appended; "For
  `hooks`, the entry's matchers for an event replace the manifest's matchers for that same event, and events only the
  manifest declares keep theirs." `strict: false` with any of those keys in the entry: "the plugin fails to load with
  `Plugin <name> has conflicting manifests`". An entry with `source` at the marketplace root listing `skills`
  subdirectories loads only those. Fixed precedence: the entry's `defaultEnabled` and display fields override the
  manifest's; "the manifest's `version` overrides the entry's"; a different entry `name` is used by `enabledPlugins`
  while components are namespaced under the manifest name.
- Law: as quoted (lines 672-676, 684-686).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: none stated.
- Depends on: P42-61, P42-65.
- Place: plugins_manifest-reference.md:664-688.

## P42-72. Standard layout (X-297 B16)
- What it is: default locations under the plugin root used "when the manifest doesn't point elsewhere": manifest
  `.claude-plugin/plugin.json` (optional); `skills/`; `commands/`; `agents/` (subfolders part of the agent name);
  `hooks/hooks.json`; `.mcp.json`; `.lsp.json`; `output-styles/`; `workflows/`; `themes/`; `monitors/monitors.json`;
  `bin/`. "A `CLAUDE.md` at the plugin root isn't loaded as context ... To include instructions that load into
  Claude's context, put them in a skill."
- Law: none stated.
- Sizes: 12 locations in the table (lines 616-627).
- Conditions: as above.
- Cannot do: as P42-36.
- Depends on: P42-65.
- Place: plugins_manifest-reference.md:610-662.

---

# plugins_mods_api.md ("Use the mods API"), lines 1 to 282 (part 1 ends inside the section "Retry a refused or dropped call"; its list of strings, from line 283, is reader P43's)

## P42-73. The mods API: what a hook calls once an event has decided it runs (X-297 B16)
- What it is: "The mods API is the set of methods a mod calls to act: add commands and tools, call a model, run work
  between events, and reach the file system, processes, and the network. Every hook receives it as its first argument,
  `$`, with the methods grouped in namespaces such as `$.ui` and `$.fs`. Events decide when a hook runs, and the mods
  API is what the hook calls once it does." A hook has the form `on(event, [matcher], async ($, e, next) => ...)`;
  `return next(e)` passes the event on; a hook that does not call `next` ends handling with its own result.
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: every method's types are in the reference page, not here (line 11).
- Depends on: none.
- Place: plugins_mods_api.md:9-11, 22-35.

## P42-74. Commands registered at session start, before the first prompt (X-297 B16)
- What it is: "Register both [commands and tools] in a `session.start` hook. Claude Code waits for that hook before the
  first prompt, so what you register is available from the first turn." `$.command.register({ name, description,
  argumentHint })`; a `command.run` hook with matcher `{ command: 'standup' }` handles it (`e.args` the text after the
  name). The returned `text` prints in the transcript "and Claude reads it"; `{}` prints nothing; `immediate: true`
  lets the command run "while Claude is working". `{ text, isTextDisplayOnly: true }` from a hook that does not call
  `next`, without `immediate`, hides the text from Claude. A taken name: `$.command.register` throws (`"/focus"
  refused: it is the built-in /focus`); "A hook that throws is skipped, so the rest of your `session.start` hook
  doesn't run either. Register commands last in that hook, or wrap the call in `try` and `catch`." In `claude -p
  "/standup"`, an `exitCode` field sets the process exit code.
- Law: none stated.
- Sizes: `exitCode` an integer from 0 to 255 (line 47); hiding from Claude needs v2.1.326 (line 43).
- Conditions: `exitCode` only when the command is the whole prompt and the hook does not call `next`; ignored with
  `--output-format stream-json` (line 47).
- Cannot do: before v2.1.326, or with `immediate` or `next`, Claude can read the text (line 43).
- Depends on: P42-73.
- Place: plugins_mods_api.md:13-47.

## P42-75. A tool for the model, registered by a mod and answered by a tool.call hook (X-297 B16)
- What it is: "A tool is for Claude. Register it with a name, a description Claude reads, and a JSON Schema for its
  input." Its full name is `mcp__<plugin>__<name>` (`mcp__my-mod__ticket`); a `tool.call` hook filtered to that name
  handles calls; "The tool's arguments are fields of e"; the hook returns `{ result }`. "Claude decides when to call the
  tool from this description." The example returns a result on failure as well ("Return a result either way, so Claude
  learns when the lookup failed"). "When MCP tool search defers a registered tool, Claude sees its name but not its
  description until it searches for it"; `isDeferred: false` loads the full tool upfront "If Claude should consider the
  tool on every turn".
- Law: none stated.
- Sizes: `isDeferred` requires v2.1.293; earlier versions ignore it (line 78).
- Conditions: as above.
- Cannot do: none stated.
- Depends on: P42-74, P42-9 (deferred schemas).
- Place: plugins_mods_api.md:49-78.

## P42-76. A mod's own model call: alone (`complete`) or on the conversation (`fork`) (X-297 B16)
- What it is: "A mod can send its own requests to a model for a small job such as classifying or summarizing text."
  `$.model.complete` sends the prompt alone; `$.model.fork({ prompt })` "sends the current conversation with your
  prompt at the end". Table: model: the one passed / the session's; system prompt: a short attribution block then
  `system` / the session's; messages: one user message / the conversation then the prompt; CLAUDE.md and project
  context: not included / included "as in the conversation's last request"; tools: none / "Claude's tools, which the
  model can't call". "A fork repeats the conversation's last request, so the Claude API serves most of it from the
  prompt cache while the conversation is still cached." Both bill to the session's credentials. Example: `model:
  'haiku'`, `system: 'Reply with one word: bug, feature, or question.'`, `maxTokens: 20`, `timeoutMs: 15000`; "r.text
  exists only when the model answered". "A Claude API failure doesn't reject the call, so check `r.isAnswered`, and read
  `r.reason` when it's `false`. The call rejects for a request Claude Code won't send, such as a model your
  organization blocks."
- Law: the table lines 86-92.
- Sizes: example `maxTokens: 20`, `timeoutMs: 15000` ("gives up after 15 seconds") (lines 111-113); `maxTokens`
  default in the limits page, not here (line 125).
- Conditions: the fork's cache benefit holds "while the conversation is still cached" (line 94).
- Cannot do: a fork's model cannot call the tools it is shown (line 92).
- Depends on: P42-73, P42-77.
- Place: plugins_mods_api.md:80-125.

## P42-77. Prompt caching in a mod's model calls: a static prefix up to a breakpoint (X-297 B16)
- What it is: "The API caches the start of a request, called the prefix, up to a cache breakpoint that you set. When
  every call starts with the same long static content ... set a breakpoint at the end of that content. Later calls then
  read it from the cache instead of paying the full input price for it." Form: `prompt` (or `system`) as an array of
  `{ text }` blocks with `cache: true` on the last static block (sent as `cache_control`); the changing text goes after
  the breakpoint. Placement: "`system` comes before `prompt` in the prefix, so a breakpoint in `prompt` covers `system`
  too, and a call with a different `system` misses the cache." Static content goes at the start of `prompt` unless
  requests go directly to the Claude API: through Bedrock, Claude Platform on AWS, Google Cloud's Agent Platform,
  Microsoft Foundry or a gateway, the system prompt starts with an attribution block "whose fingerprint comes from the
  start of the user message"; `api.anthropic.com` strips it before caching, other endpoints do not, "so a breakpoint in
  `system` can miss when `prompt` starts differently"; in a mod others run, use `prompt`. Check: `usage.
  cache_creation_input_tokens` (written) and `usage.cache_read_input_tokens` (read); "the first call writes tokens and
  later calls within the TTL read them". Every call writes and none reads: the prefix differs or calls are further
  apart than the TTL. Both zero: prefix under the model's minimum length ("returns no error"); `DISABLE_PROMPT_CACHING`
  applies (breakpoints removed); a gateway strips `cache_control` "and still return[s] success"; another mod rewrote
  the start of the text.
- Law: "a cache entry lasts five minutes after its last use" (line 156); prefix order system then prompt (line 167).
- Sizes: TTL 5 minutes, or 1 hour with `subagentPromptCacheTtl` = `1h` ("The TTL comes from the user's Claude Code
  settings, not from the call") (line 156); up to four breakpoints per request, "one more comes back as an
  `api-error`" (line 157); arrays of blocks require v2.1.292 (line 135).
- Conditions: as above.
- Cannot do: the call cannot set its own TTL (line 156).
- Depends on: P42-76.
- Place: plugins_mods_api.md:127-180.

## P42-78. A hook on other mods' model calls keeps the breakpoints only on the unchanged leading text (X-297 B16)
- What it is: a `model.complete` hook sees `e.prompt` (always a string; blocks concatenated), `e.system`, and
  `e.promptBlocks`/`e.systemBlocks` (the caller's arrays). "Claude Code sends the strings your hook passes to `next`
  and uses the arrays you pass with them to place cache breakpoints. It keeps the leading blocks that still match the
  start of the string, with their breakpoints, and sends the rest of the string with no breakpoint." Appending keeps
  the caller's breakpoints; "a hook that changes the start of `prompt` removes them".
- Law: as quoted (line 190).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: none stated.
- Depends on: P42-77.
- Place: plugins_mods_api.md:182-190.

## P42-79. Background work on timers, outside any event (X-297 B16)
- What it is: "Work that outlives one event ... runs on a timer you start from `session.start`. A hook itself runs for
  one event and has a time limit on its own execution time." `$.clock.every(ms, fn)` and `$.clock.after(ms, fn)`
  replace `setInterval`/`setTimeout`; each returns a timer with `cancel()`; `$.clock.now()` gives milliseconds. The
  example runs `gh pr checks` every 60,000 ms and replaces a status line; the hook returns without awaiting the timer
  "so the session starts right away". "The timer's callback runs outside any event, so it keeps running between turns
  and doesn't start one. If the callback throws, the error goes to the debug log and the timer runs again at the next
  interval." "Timers stop after the module reloads." Inside a hook, `next.signal` is an `AbortSignal` that "aborts when
  the event your hook is handling is abandoned, for example when the user interrupts".
- Law: none stated.
- Sizes: example 60,000 ms (line 203); `$.clock.after(5000, fn)` = five seconds (line 196); the hook time limit is on
  the limits page, not here (line 194).
- Conditions: as above.
- Cannot do: a timer callback does not start a turn (line 213).
- Depends on: P42-73.
- Place: plugins_mods_api.md:192-213, 267-269.

## P42-80. Showing the user something without starting a turn; notification outcomes (X-297 B16)
- What it is: four calls, each to a different place: `$.ui.status(text)` (one line under the prompt, kept until
  changed, prefixed `⚠` and the mod's name); `$.ui.toast(text)` (disappears "after a few seconds"); `$.ui.log(text)` (a
  dim transcript line; "Claude doesn't read it"); `$.ui.notify(text)` (a terminal notification by the user's
  `preferredNotifChannel`). Only `notify` answers: `{ isSent: true, channel }`, or `{ isSent: false, reason }` with
  `disabled`, `no-channel` (setting `auto` and no sendable notification), `no-surface` (no terminal: `-p`, Agent SDK,
  desktop app, VS Code, cloud session; also before the session starts and while exiting), `refused` (another mod's
  `ui.notify` hook answered without sending). It rejects when `text` is not a string, another mod's hook returns
  `{ deny }`, or the terminal write fails. "Your mod can't choose the channel, and Claude Code doesn't limit how often a
  mod notifies. The user's setting is the only switch." The user's `Notification` hooks run with type
  `plugin_notification`, even on `disabled` and `no-surface`; not before start or while exiting; the calling hook is
  left out of that run. "`isSent: true` means it was sent, not that the user saw it." The example does not await the
  notification before passing the event on, "because the user's `Notification` hooks run first and can take a while".
- Law: none stated.
- Sizes: toast "a few seconds" (line 222).
- Conditions: `terminal_bell` "shows neither your text nor the title" (line 226); in VS Code status and toasts show
  above the prompt box (line 261).
- Cannot do: no rate limit on notifications (line 239); no confirmation the user saw one (line 243).
- Depends on: P42-79, P42-13.
- Place: plugins_mods_api.md:215-261.

## P42-81. A background job starts a turn by submitting a prompt when the session is idle (X-297 B16)
- What it is: "When a background job finds something that needs Claude's attention, it can start a turn by submitting a
  prompt with `$.prompt.submit({ text })`. Claude reads the text after a sentence that names your mod as the sender."
  `asUser: true` sends it as the user's words without that sentence. "The call waits until the session is idle and
  then starts a new turn. It resolves when that turn starts, so don't `await` it in a handler that runs while Claude is
  working."
- Law: none stated.
- Sizes: none stated.
- Conditions: waits for idle (line 265).
- Cannot do: none stated.
- Depends on: P42-79.
- Place: plugins_mods_api.md:263-265.

## P42-82. After a user interrupt, new work is refused until the next input; nothing queues it (X-297 B16)
- What it is: the reason `the session was stopped and nobody has sent input since` means the user stopped a running
  turn. "After that interruption, calls that start new work in the session are refused until the user's next input".
  Retry is the mod's own: "Make a refused or dropped call again from a `turn.complete` hook. Calls stay refused until
  the user's next input, and nothing queues or repeats them for you." When a result or error contains one of the
  listed strings, the arguments are kept for a later retry (the list itself starts at line 283, outside part 1).
- Law: none stated.
- Sizes: requires v2.1.304, except for `$.prompt.submit` and `$.command.run` (line 275).
- Conditions: as above.
- Cannot do: no automatic queue or retry (line 279).
- Depends on: P42-79.
- Place: plugins_mods_api.md:271-282 (part 1 ends here).

