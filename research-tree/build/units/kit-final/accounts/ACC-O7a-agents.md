# Account O7a: AI agent systems as built; X-288 (B15, hooks.md)

Reader O7a, step 2 of the kit's final-design round (brief `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`).
Field account: `research-tree/build/units/kit-redo/FIELD-KIT-agents.md` (head read; it holds no entry from the Claude
Code docs). The related guide page `hooks-guide.md` is already written up in `accounts/ACC-P42-agents.md` (P42-12 to
P42-34) and the mods pages in `accounts/ACC-P43-agents.md`. Where an entry below has the same rule as one of those, it
names that entry and writes only what the reference page adds or states differently.

The text: `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\B\cc-docs\hooks.md`, "Hooks reference",
Claude Code product documentation (markdown; the file is its own plain copy; no `text.txt` beside it, none needed).
Places are line ranges of that file. It is a product reference: it states rules of one system with version floors,
limits and timeouts; it reports no measurement.

| id | key | file | lines in the plain copy | lines read | entries written |
| - | - | - | - | - | - |
| X-288 | B15 | hooks.md | 4452 | 1-3416 (3417-4452 not read: window line) | 69 (O7a-1 to O7a-69) |

---

## O7a-1. Hook events in three cadences, and how one hook resolves (X-288 B15)
- What it is: "Hooks are user-defined shell commands, HTTP endpoints, MCP tool calls, LLM prompts, or subagents that
  execute automatically at specific points in Claude Code's lifecycle"; the same events fire in the terminal, IDE
  extensions, the Desktop app and cloud sessions. Events "fall into three cadences": per session (`SessionStart`,
  `SessionEnd`); per turn (`UserPromptSubmit`, `Stop`, `StopFailure`); "on every tool call inside the agentic loop"
  (`PreToolUse`, `PostToolUse`), "except `EndConversation` calls, which skip both". The lifecycle diagram's text
  classes the rest: `WorktreeCreate`, `WorktreeRemove`, `Notification`, `ConfigChange`, `InstructionsLoaded`,
  `CwdChanged`, `FileChanged`, `DirectoryAdded` "standalone async events"; `PreSkillShellCommand` "a standalone blocking
  event"; `PreModelSwitch` "a standalone sequential event"; `PostModelSwitch` "a standalone async event";
  `MessageDisplay` "a display-only event that runs while assistant message text streams"; `PermissionDenied` "a side
  branch from PermissionRequest for auto-mode denials". Resolution of one hook, step by step: event fires and JSON goes
  to the handler; the matcher is tested against the event's field ("If you omit the matcher or use `"*"`, the group
  activates on every occurrence"); the handler's `if` is tested ("If the command had been `npm test`, the `if` check
  would fail and `block-rm.sh` would never run, avoiding the process spawn overhead"); the handler runs and prints a
  decision; Claude Code acts on it. Configuration is three levels of nesting: hook event, matcher group, hook handler.
  `DirectoryAdded` fires on `/add-dir` or "the SDK `register_repo_root` control request"; `PostModelSwitch` fires also
  on changes "Claude Code makes on its own, such as restoring the model when you resume a session".
- Law: "Exit code 0 with no output means the hook has no decision to report ... The hook can deny the call, but staying
  silent doesn't approve it." (line 216).
- Sizes: 34 rows in the event table (lines 33-66; counted here). P42-20 counted 33 rows in the guide's table.
- Conditions: `EndConversation` skips `PreToolUse`/`PostToolUse` (line 25).
- Cannot do: none stated.
- Depends on: O7a-3 (matchers), O7a-6 (`if`).
- Place: hooks.md:13-66 (events), 68-222 (resolution), 224-236 (nesting). Adds to P42-12, P42-20.

## O7a-2. Where hooks come from, how sources merge, and who can switch them off (X-288 B15)
- What it is: the location table is as in P42-27. Added here: "Cloud sessions don't read your local
  `~/.claude/settings.json`"; in a self-hosted environment Claude Code also runs hooks the operator seeded from the
  runner host's `~/.claude/` and the runner image's managed settings file when it is among the managed sources applied
  ("by default ... only when neither server-managed settings nor an MDM-delivered Claude Code policy supplies the
  managed tier"). "Hooks from settings files, managed policy settings, and plugins also run inside subagents": a
  subagent's tool calls fire the same hooks, with `agent_id` and `agent_type` in the input. Under
  `allowManagedHooksOnly`: user, project, local and plugin hooks are blocked, except hooks of plugins force-enabled in
  managed `enabledPlugins`; `statusLine` and `fileSuggestion` are narrowed to managed settings; plugins with a
  `command` source are disabled (also force-enabled ones) unless `disableCommandPluginSources` is explicitly `false`;
  marketplace `headersHelper` commands are blocked likewise, except for a marketplace managed settings declare.
  "Hook entries merge across settings levels rather than replacing each other". `disableAllHooks`: the value left
  after settings precedence applies; `--settings '{"disableAllHooks": true}'` "takes precedence over project and local
  settings"; "There is no way to disable an individual hook while keeping it in the configuration"; only a
  `disableAllHooks` at the managed level disables managed hooks. To remove a hook: delete its entry. `/hooks` is "a
  read-only browser" labelling each hook with its source (user, project, local settings, a plugin, "the current
  session"), showing the full text of what it runs; `All events` lists events with no hooks too.
- Law: "user, project, and local settings add their own hooks without removing managed ones, and the
  `disableAllHooks` setting can't disable managed hooks from outside managed settings." (line 267).
- Sizes: version floor: `command` plugin sources need v2.1.229 (line 262).
- Conditions: "Direct edits to hooks in settings files are normally picked up automatically by the file watcher."
  (line 741).
- Cannot do: no per-hook disable (line 737).
- Depends on: none.
- Place: hooks.md:238-267, 725-741. Adds to P42-27.

## O7a-3. Matcher evaluation: exact string, list, or unanchored regular expression, by the characters used (X-288 B15)
- What it is: how a matcher is evaluated "depends on the characters it contains": `"*"`, `""` or omitted = match all;
  only letters, digits, `_`, `-`, spaces, `,` and `|` = an exact string or a list of exact strings separated by `|` or
  `,`; any other character = "JavaScript regular expression, unanchored", tested with `RegExp.prototype.test`, "which
  succeeds on a match anywhere in the value. `Edit.*` matches both `Edit` and `NotebookEdit`"; wrap in `^...$` for a
  whole-string match. `FileChanged` and `StopFailure` use "a narrower exact-match set of letters, digits, `_`, and `|`
  only"; a hyphen, space or comma there keeps the matcher on the regex path. MCP: "`mcp__memory` or
  `mcp__brave-search` contains only exact-match characters, so it is compared as an exact string and matches no tool";
  `.*` must be appended. Field matched per event (table): adds to P42-25 `Setup` (`init`, `maintenance`),
  `DirectoryAdded` (`slash_command`, `register_repo_root`), `Notification` types `auth_success`,
  `auth_storage_failure`, `elicitation_dialog`, `elicitation_url_dialog`, `elicitation_complete`,
  `elicitation_response`; `StopFailure` types `oauth_org_not_allowed`, `account_on_hold`, `billing_error`,
  `invalid_request`, `model_not_found`, `server_error`, `cloud_credential_error`; `SubagentStart` plugin-scoped names
  (`^my-plugin:reviewer$`); `PreModelSwitch`/`PostModelSwitch` match "the canonical name it derives from `to_model`".
  `CwdChanged`: no matcher support. "If you add a `matcher` field to an event without matcher support, it is silently
  ignored."
- Law: the three-row evaluation table (lines 280-284).
- Sizes: version floor: matching `StopFailure` on `cloud_credential_error` needs v2.1.267 (line 317).
- Conditions: the narrower set for `FileChanged`/`StopFailure` (line 288); `FileChanged` builds its watch list by
  other rules (line 290).
- Cannot do: an exact-match MCP server prefix matches no tool (line 355); a bare-server-key matcher "never fires" for
  plugin-bundled server tools (line 361).
- Depends on: O7a-1.
- Place: hooks.md:276-361. Adds to P42-25.

## O7a-4. A Bash matcher also sees Monitor commands, with reduced power (X-288 B15)
- What it is: a `PreToolUse` or `PermissionRequest` hook with a `Bash` matcher "also runs on shell commands Claude
  starts with the Monitor tool, but its `allow` and `updatedInput` have no effect on them". `Bash|PowerShell`,
  `^Bash$`, `Bash.*` count as `Bash` matchers. It does not run for a WebSocket watch; a `PostToolUse` hook with one
  does not run for Monitor. Such a hook "can deny it or have Claude Code ask you about it"; to allow or rewrite, use a
  matcher that includes Monitor (`Bash|Monitor`, `.*`, none): then the hook gets Monitor's own input and `allow` and
  `updatedInput` apply; in `if` name Monitor (`Monitor(tail *)`). If `if` names Bash under such a matcher, allow and
  rewrite have no effect; under a `Bash` matcher a hook whose `if` names Monitor does not run.
- Law: as quoted.
- Sizes: version floor v2.1.314 (line 394).
- Conditions: as above.
- Cannot do: a `Bash` matcher cannot allow or rewrite a Monitor command (line 394).
- Depends on: O7a-3, O7a-6.
- Place: hooks.md:392-399.

## O7a-5. Matching hooks run in parallel, prompt and agent hooks at most 12 at once; duplicates run once (X-288 B15)
- What it is: "When an event fires, its matching hooks run in parallel. If more than 12 of them are prompt or agent
  hooks, 12 of those run at once and the rest start as running ones finish. Each waiting hook's `timeout` starts
  counting when that hook starts." "If you define the same handler in more than one settings file, it runs once. A
  plugin's or skill's copy of the same handler stays separate." Handlers run in the current directory with Claude
  Code's environment; if that directory no longer exists (a worktree or temp directory deleted mid-session), command
  hooks run from the first that exists of: the session's start directory, the project root, home, the system temp
  directory, with a warning in the debug log. `$CLAUDE_CODE_REMOTE` is `"true"` in remote web environments;
  `$CLAUDE_CODE_BRIDGE_SESSION_ID` holds the Remote Control session id while a connection is active.
- Law: the cap of 12 concurrent prompt/agent hooks, queue for the rest (line 411).
- Sizes: 12 (line 411); version floor for `$CLAUDE_CODE_BRIDGE_SESSION_ID` v2.1.199 (line 417).
- Conditions: the cap applies to prompt and agent hooks only (line 411).
- Cannot do: none stated.
- Depends on: O7a-6 (timeout).
- Place: hooks.md:401-417. Adds to P42-22.

## O7a-6. Fields common to every handler: `if`, `timeout`, `statusMessage`, `once` (X-288 B15)
- What it is: `type` (required); `if` (permission-rule syntax; "Only evaluated on `PreToolUse`, `PostToolUse`,
  `PostToolUseFailure`, `PermissionRequest`, `PermissionDenied`, and `PreSkillShellCommand`. On other events, a hook
  with `if` set doesn't run"); `timeout` ("Seconds before canceling. Claude Code doesn't enforce it on a command hook
  you run with `async: true`"); `statusMessage` (spinner text); `once` ("If `true`, Claude Code removes the hook after
  its first successful run. A run that fails, blocks with exit code 2, or times out leaves the hook in place ... Only
  honored for hooks declared in skill frontmatter; ignored in settings files and agent frontmatter"). "The `if` field
  holds exactly one permission rule. There is no `&&`, `||`, or list syntax"; one handler per condition. A
  single-segment directory pattern `"Edit(src/**)"` "matches only the `src` directory in the working directory";
  `"Edit(**/src/**)"` matches at any depth. Bash `if` matching: "Leading `VAR=value` assignments are stripped before
  matching" (`FOO=bar git push` matches `Bash(git *)`); the other rows as in P42-26.
- Law: "Because the `if` filter is best-effort, use the permission system rather than a hook to enforce a hard allow
  or deny." (line 447; same as P42-26).
- Sizes: default `timeout` 600 s for `command`, `http`, `mcp_tool`; 30 for `prompt`; 60 for `agent`; lowered to 30 on
  `UserPromptSubmit`, `PreModelSwitch`, `PostModelSwitch` and to 10 on `MessageDisplay`; `SessionEnd` hooks share a
  1.5-second budget, raised up to 60 seconds (line 427). Same figures as P42-31 (which gives "10 minutes"); the
  reference does not state P42-29's "or 30 on `UserPromptSubmit`" for agent hooks in this table.
- Conditions: `once` only in skill frontmatter (line 429).
- Cannot do: no combination of rules in one `if` (line 431).
- Depends on: O7a-3.
- Place: hooks.md:419-447. Adds to P42-26, P42-31.

## O7a-7. Command hooks: exec form and shell form (X-288 B15)
- What it is: command-hook fields: `command`; `args` ("When present, `command` is resolved as an executable and
  spawned directly with `args` as the argument vector, with no shell involved"); `async`; `asyncRewake` ("runs in the
  background and wakes Claude on exit code 2. The hook's stderr, or stdout if stderr is empty, is shown to Claude as a
  system reminder"); `shell` (`"bash"` or `"powershell"`; defaults to bash, or PowerShell on Windows without Git Bash;
  ignored when `args` is set); `onFailure` (`"continue"` or `"block"`). Exec form: no shell, each `args` element one
  argument verbatim, path placeholders substituted as plain strings, "No shell tokenization happens on any platform".
  Shell form: `sh -c` on macOS/Linux, Git Bash on Windows, PowerShell without Git Bash; the shell tokenises, expands,
  interprets pipes, `&&`, redirects, globs. On Windows exec form needs a real executable; `.cmd`/`.bat` shims in
  `node_modules/.bin` "can't be spawned without a shell"; run `node` with the script path instead. Both forms export
  `CLAUDE_PROJECT_DIR`, `CLAUDE_PLUGIN_ROOT`, `CLAUDE_PLUGIN_DATA`. Plugin hooks substitute `${user_config.*}` in exec
  form only; a shell-form plugin hook that references it "fails with an error instead of running" (read
  `$CLAUDE_PLUGIN_OPTION_<KEY>` instead). A bare `command` name containing whitespace alongside `args` logs a warning
  (the spawn will fail).
- Law: "Set `args` whenever the hook references a path placeholder ... Omit `args` when you need shell features like
  pipes or `&&`" (line 464).
- Sizes: version floors: `onFailure` v2.1.295 (line 460); before v2.1.207 shell-form plugin hooks also substituted
  `${user_config.*}` (line 497).
- Conditions: as above.
- Cannot do: exec form cannot run `.cmd`/`.bat` shims on Windows (line 472).
- Depends on: O7a-20 (onFailure); async hooks are in the unread part (see the hand-back).
- Place: hooks.md:449-501.

## O7a-8. HTTP hooks: fields and allowlists (X-288 B15)
- What it is: fields `url`, `headers` (values interpolate `$VAR_NAME`/`${VAR_NAME}`, "Only variables listed in
  `allowedEnvVars` are resolved"), `allowedEnvVars` ("References to unlisted variables are replaced with empty
  strings. Required for any env var interpolation to work"), `onFailure`. The body is the hook's JSON input, sent with
  `Content-Type: application/json`; the response uses the command hooks' JSON output format. Organisation limits:
  `allowedHttpHookUrls` ("when defined, Claude Code runs an HTTP hook handler only if its URL matches the merged
  allowlist") and `httpHookAllowedEnvVars` ("when defined, Claude Code interpolates only the environment variables on
  that list into hook headers"), set in managed settings for the organisation's hooks or in any settings file.
- Law: none stated beyond the allowlist rules.
- Sizes: example `"timeout": 30` (line 530); `onFailure` v2.1.295 (line 512).
- Conditions: error handling differs from command hooks (line 516; see O7a-23).
- Cannot do: none stated.
- Depends on: O7a-23.
- Place: hooks.md:269-274, 503-541. Adds to P42-30.

## O7a-9. MCP tool hooks: a tool on a configured server is the handler (X-288 B15)
- What it is: fields `server` (for a plugin-bundled server the scoped name `plugin:<plugin-name>:<server-name>`),
  `tool`, `input` (string values take `${path}` substitution from the hook's JSON input, e.g.
  `"${tool_input.file_path}"`), `onFailure`. The tool's text content is read "the same way it reads command-hook
  stdout"; `isError: true` gives a non-blocking error unless `onFailure: "block"`. An answer too large to read ("a
  message from the server was too large", or "answered without its text") means "this hook gave no verdict": on
  `PreToolUse` "Claude Code refuses the tool call the hook was checking"; on other events (`UserPromptSubmit`,
  `PostToolUse`, `Stop`) non-blocking. A server still connecting: on events where a hook can block or change the
  result (`PreToolUse`, `Stop`) Claude Code waits "for at most `MCP_TIMEOUT` and within the hook's own `timeout`"; on
  observational events (`Notification`, `SessionEnd`) it does not wait. A `cached` server connects when the hook calls
  its tool; if not connected then, the hook fails; the hook does not start an OAuth flow. `SessionStart` at launch
  (also with `--continue`/`--resume`) and every `Setup` "fire before the session's MCP servers are available to
  hooks": their `mcp_tool` hooks are skipped, with a debug-log line; after `/clear` or a compaction `SessionStart`'s
  `mcp_tool` hooks run.
- Law: "For anything the session needs at launch, use a `type: "command"` hook on `SessionStart` instead." (line 599).
- Sizes: wait bounded by `MCP_TIMEOUT` and the hook's `timeout` (line 593); `onFailure` on `mcp_tool` v2.1.328
  (line 942).
- Conditions: as above.
- Cannot do: no OAuth from a hook (line 595); no `mcp_tool` hook at launch-time `SessionStart` or at `Setup` (line 599).
- Depends on: O7a-16 (exit-0 parsing rule), O7a-20.
- Place: hooks.md:543-599.

## O7a-10. Prompt and agent hook fields (X-288 B15)
- What it is: `prompt` (required; "`$ARGUMENTS` as a placeholder for the hook input JSON"; `\$1.00` renders as
  `$1.00`); `model` ("Defaults to the model Claude Code uses for background functionality").
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7a-6.
- Place: hooks.md:601-608. Adds to P42-28, P42-29 (the default model).

## O7a-11. Path placeholders; in a worktree the project path stays and `cwd` follows (X-288 B15)
- What it is: `${CLAUDE_PROJECT_DIR}` ("the project root where the session started"; also set for stdio MCP servers
  and plugin LSP servers); `${CLAUDE_PLUGIN_ROOT}` (the plugin's installation directory); `${CLAUDE_PLUGIN_DATA}`
  (persistent data directory "for dependencies and state that should survive plugin updates"). In a worktree:
  "`${CLAUDE_PROJECT_DIR}` stays put ... so a command such as `${CLAUDE_PROJECT_DIR}/.claude/hooks/check-style.sh`
  still runs the script in the main checkout"; "`cwd` follows Claude: the `cwd` field in the hook's input JSON is the
  worktree root after Claude enters a worktree, and the new directory after Claude runs `cd`." Plugin hooks live in
  `hooks/hooks.json` with an optional top-level `description`; "When a plugin is enabled, its hooks merge with your
  user and project hooks."
- Law: "Prefer exec form for any hook that references a path placeholder. In shell form, wrap each placeholder in
  double quotes." (line 627).
- Sizes: example plugin `"timeout": 30` (line 670).
- Conditions: desktop-app worktree sessions differ (line 625).
- Cannot do: none stated.
- Depends on: O7a-7.
- Place: hooks.md:610-679.

## O7a-12. Hooks in skill and subagent frontmatter: lifetime, trust and a per-source registration cap (X-288 B15)
- What it is: same format as settings hooks. Subagent hooks run "only while that subagent is running and removes them
  when it finishes"; "Claude Code converts a `Stop` hook here to `SubagentStop`". Skill hooks "don't run before you or
  Claude invoke the skill. They're removed when you exit or leave the conversation with a command such as `/clear` or
  `/resume`" (sooner with `once`). Trust: project-skill frontmatter hooks follow the settings-file workspace-trust
  rule, "so they can run under `-p` in a folder you haven't trusted"; project-subagent frontmatter hooks "run only
  after you accept the workspace trust dialog for the folder the agent file came from. A `-p` session doesn't count as
  accepting it." When a skill's hooks do not appear in `/hooks`: (a) plugin-only lock (`strictPluginOnlyCustomization`
  managed setting): only plugin skills, bundled skills and skills in the managed settings directory keep their
  frontmatter hooks, and "The hooks in your own settings files don't run either"; (b) the hook limit: "each source of
  skills has its own limit per session. Your project, your personal skills folder, and each plugin count as separate
  sources. The skills from one source can register at most 1,024 hooks. Those hooks' matchers can total at most 16,384
  characters. A matcher with several hooks under it counts once for each hook." A skill past the limit "runs without
  any of its frontmatter hooks"; the debug log names it (`registers none of its hooks`); "both totals build up skill
  by skill", so order of invocation matters ("invoke the skill you need before any other skill from its source").
- Law: the per-source cap (line 716).
- Sizes: 1,024 hooks and 16,384 matcher characters per source per session; version floor v2.1.304 (line 716).
- Conditions: as above; frontmatter that did not parse is a third cause (line 723).
- Cannot do: a skill over the cap registers none of its hooks (lines 711, 720).
- Depends on: O7a-6 (`once`), O7a-2.
- Place: hooks.md:681-723.

## O7a-13. The hook process: no terminal, inherited environment, how it reaches the user (X-288 B15)
- What it is: "On macOS and Linux, command hooks run in their own session without a controlling terminal. The hook
  process and any child processes can't open `/dev/tty` or send escape sequences directly to the Claude Code
  interface." To reach the user: `systemMessage` in JSON (some events discard it or deliver it elsewhere); for a
  desktop notification, window title or bell: `terminalSequence`. "A hook process inherits the parent environment,
  apart from the `OTEL_*` exporter variables that Claude Code removes from every subprocess it spawns and, when
  `CLAUDE_CODE_SUBPROCESS_ENV_SCRUB` is set to `1`, the variables it strips"; in a HIPAA-configured session Anthropic
  credentials are removed from the hook's environment. "There is no `$CLAUDE_MODEL` environment variable";
  `$ANTHROPIC_MODEL` "doesn't change when you switch models with `/model`".
- Law: none stated.
- Sizes: `CLAUDE_CODE_SUBPROCESS_ENV_SCRUB` = `1` (line 777).
- Conditions: as above.
- Cannot do: no `/dev/tty`, no direct escape sequences (line 747).
- Depends on: O7a-24 (JSON output fields).
- Place: hooks.md:743-749, 773-777.

## O7a-14. The common input fields every hook receives (X-288 B15)
- What it is: `session_id`; `prompt_id` (UUID of the prompt being processed, equal to the OpenTelemetry `prompt.id`,
  "so you can correlate hook output with telemetry for a single prompt. Absent until the first user input");
  `transcript_path` ("written asynchronously and may lag the in-memory conversation ... Hooks that need the final
  assistant text of the current turn should use `last_assistant_message` on Stop and SubagentStop instead of reading
  the transcript"); `cwd`; `scratchpad_dir`; `permission_mode` (`default`, `plan`, `acceptEdits`, `auto`, `dontAsk`,
  `bypassPermissions`; "The mode labeled Manual arrives as `"default"`"; not all events); `effort` (object with
  `level`: `low`, `medium`, `high`, `xhigh`, `max`, including a skill's, subagent's or `ultrathink` level; on events
  with a tool-use context; "If the model doesn't support your level, `level` is the level that ran"; `$CLAUDE_EFFORT`
  holds it); `hook_event_name`. `agent_id` and `agent_type` name the subagent, in-process teammate or `--agent` agent;
  "For subagents, the subagent's type takes precedence over the session's `--agent` value." "Only `SessionStart`
  hooks can receive a `model` field, and Claude Code doesn't always include it"; model-switch hooks get `from_model`
  and `to_model`. `tool_name`, `tool_input`, `tool_use_id` are event-specific.
- Law: none stated.
- Sizes: version floor `scratchpad_dir` v2.1.257 (line 761); example `tool_input.timeout` 120000 (line 794).
- Conditions: as above.
- Cannot do: the transcript may not hold the current turn's latest messages (line 759).
- Depends on: none.
- Place: hooks.md:751-801. Adds to P42-23.

## O7a-15. The outcome of a run: stdout crossed with exit code (X-288 B15)
- What it is: exit 0 = success, JSON fields applied ("the action goes ahead unless those fields block or deny it");
  exit 2 = blocking error on events that can block; any other code or another failure ("not starting or printing
  invalid JSON") = non-blocking error, the action goes ahead, except for hooks whose failure blocks the action. Table
  (line 813-817): valid JSON + exit 0: fields apply; valid JSON + exit 2: blocking error, fields still read, "a
  `PreToolUse` call stays blocked even if you return `"allow"` or `continue: false`"; valid JSON + other exit: "Claude
  Code ignores the exit code, and the fields alone decide" (for `onFailure: "block"` hooks the run is a failure);
  unparsable or schema-failing JSON + exit 0 or other: non-blocking error carrying the message; + exit 2: blocking
  error, stderr the reason; plain text or nothing + exit 0: success; + exit 2: blocking, stderr the reason; + other:
  non-blocking error. Per-event rules: `WorktreeCreate`: "any non-zero exit code makes worktree creation fail,
  whatever your JSON says"; `WorktreeRemove`: non-zero fails removal if the directory still exists; `Stop`,
  `SubagentStop`, `TaskCompleted`, `TeammateIdle` and a plugin's `UserPromptSubmit`: blank stdout with stderr holding
  `No such file` or `can't open` (any case) is taken as a missing script, so exit 2 is non-blocking; `Elicitation`,
  `ElicitationResult`: `hookSpecificOutput` applied only on exit 0; events that discard output (`StopFailure`) ignore
  JSON on any exit code except side-effect fields like `terminalSequence`.
- Law: the table, lines 813-817.
- Sizes: none stated.
- Conditions: as above.
- Cannot do: none stated.
- Depends on: O7a-16, O7a-17.
- Place: hooks.md:803-827. Adds to P42-23, P42-24.

## O7a-16. Exit 0: what stdout counts as JSON, and where plain text goes (X-288 B15)
- What it is: "your stdout counts as JSON output only when you print one JSON object, on one line or several, with
  nothing around it but whitespace" (non-async hooks). Otherwise: output not starting with `{`, or starting with `{`
  and not ending with `}`: plain text ("A JSON array and a quoted JSON string are plain text by this rule"); two or
  more lines each parsing as JSON, first starting `{` and last ending `}`: plain text "when no line is a JSON output
  object that sets a field", a parse failure when one is; anything else starting `{` and ending `}` that is not valid
  JSON: a parse failure. Plain text reaches Claude on `UserPromptSubmit`, `UserPromptExpansion`, `SessionStart`,
  `PostModelSwitch` ("It doesn't add stdout it failed to parse"); on `PreCompact` stdout "becomes instructions for the
  compaction summary". "Claude never sees stderr from a hook that exits 0"; to warn Claude from `PostToolUse` or
  `PostToolUseFailure`, exit 2.
- Law: the one-object rule (line 833).
- Sizes: none stated.
- Conditions: async hooks excepted (line 833).
- Cannot do: none stated.
- Depends on: O7a-15.
- Place: hooks.md:829-844. Adds to P42-34.

## O7a-17. Exit 2 with JSON; other exit codes; a hook that never started (X-288 B15)
- What it is: exit 2 blocks on events that can block; "The message that comes with the block is your hook's stderr. If
  your hook also printed JSON that makes a blocking decision, Claude Code uses that decision's reason instead." With
  exit 2: `continue: false` "on events such as `Stop` and `SubagentStop` ... takes precedence over exit code 2, so
  Claude or the subagent ends its turn"; other valid JSON is read but "Even a `permissionDecision` of `"allow"`
  doesn't let the action through"; JSON failing validation still blocks, stderr the reason. Claude receives the block
  as the tool's error prefixed with event, tool and command (`PreToolUse:Bash hook error: [<command>]: <stderr>`).
  Other exit codes: notice `Failed with non-blocking status code:`; a shell `No such file or directory` message means
  "the hook never ran"; in shell form a missing or non-executable script exits "with a code like 127".
- Law: "Exit code 1 without valid JSON output is a non-blocking error unless the hook is one whose failure blocks the
  action, even though 1 is the conventional Unix failure code. If your hook is meant to enforce a policy, use
  `exit 2`." (line 902). "a mistyped path in `settings.json` means the hook never runs" (line 898).
- Sizes: exit code 127 (line 896).
- Conditions: as above.
- Cannot do: none stated.
- Depends on: O7a-15.
- Place: hooks.md:846-902. Adds to P42-23.

## O7a-18. Timeouts: output discarded, no decision; a stalled hook is no gate (X-288 B15)
- What it is: apart from async command hooks, Claude Code "cancels a `command`, `http`, or `mcp_tool` hook that reaches
  its `timeout`, discarding the hook's output, so on most events a timed-out hook renders no decision. On
  `PreModelSwitch`, a hook canceled at its timeout blocks the model switch." On `PreToolUse` a timed-out hook "doesn't
  block the tool call, except for hooks whose failure blocks the action ... so don't count on a stalled hook to act as
  a gate". By contrast "An Agent SDK callback hook that exceeds its timeout blocks the tool call." Code Mode handles
  `PreToolUse` timeouts differently.
- Law: as quoted (lines 906-908).
- Sizes: none beyond O7a-6.
- Conditions: as above.
- Cannot do: a timed-out hook decides nothing (line 906).
- Depends on: O7a-6, O7a-20.
- Place: hooks.md:904-912. Adds to P42-31.

## O7a-19. A hook that starts a background process: the output must close (X-288 B15)
- What it is: a hook may start a long-running program (a dev server): run it in the background and redirect its
  stdout and stderr; "If you don't redirect them, a hook that isn't async takes up to 10 seconds to finish after its
  own process exits." "a deny that process prints after Claude Code has stopped reading doesn't block the tool call";
  Claude Code "finishes reading the hook's output shortly after the hook's own process exits". "If your script prints
  an allow, then starts a background process without redirecting that process's stdout and stderr, Claude Code blocks
  the tool call" (error text `stdio went quiet`, `refusing to honor the suspect capture`). The example keeps the
  check's exit code with `|| exit $?`, else the script exits with the last line's code, 0.
- Law: "Print the decision before you start a background process, and redirect that process's stdout and stderr."
  (line 923).
- Sizes: up to 10 seconds (line 919).
- Conditions: non-async hooks (lines 919, 921).
- Cannot do: a decision printed after reading stops is not honoured (line 921).
- Depends on: O7a-15.
- Place: hooks.md:914-938.

## O7a-20. `onFailure: "block"`: a hook that fails or times out blocks instead of letting the action through (X-288 B15)
- What it is: "On most events, when a hook fails or times out, Claude Code still carries out the action. A policy hook
  with a wrong path or a crashing script then lets everything through." `"onFailure": "block"` on a `command`,
  `http` or `mcp_tool` hook reverses this. Failures: can't start; "Exit code other than 0 or 2" ("counts for a command
  hook even if it printed JSON that allows the action"); HTTP connection failure or non-2xx; MCP server not connected
  or tool error ("With `"block"` set on an event such as `PreToolUse` or `UserPromptSubmit`, a non-empty answer also
  counts unless it's `{}` or JSON that sets a hook output field other than `reason`"); timeout; invalid output (for
  HTTP also a 2xx body that is neither empty nor a JSON object; "Plain-text stdout from a command hook isn't a
  failure"). With block set, a failure "does what exit code 2 does on that event, except on `PermissionRequest`, where
  it denies the request". No effect on `Stop`, `SubagentStop`, `TaskCompleted`, `TeammateIdle` ("exit code 2 on these
  events sends Claude back to keep working, and Claude can't repair a hook that won't run") nor on `async`/
  `asyncRewake` command hooks. Message: `failed; blocking because onFailure is "block"`, or `timed out`. On Windows
  without Git Bash a failing shell-form `PreToolUse`, `PermissionRequest` or `PreSkillShellCommand` hook with
  `onFailure` unset "can instead block the action".
- Law: the failure list (lines 981-988) and "a failure does what exit code 2 does on that event" (line 990).
- Sizes: version floors v2.1.295; on `mcp_tool` v2.1.328 (line 942).
- Conditions: as above.
- Cannot do: no effect on the four continuation events and on background hooks (lines 992-995).
- Depends on: O7a-15.
- Place: hooks.md:940-999. Adds to P42-23, P42-30.

## O7a-21. Hook failures on Windows without Git Bash (X-288 B15)
- What it is: without Git Bash, a command hook on `PreToolUse`, `PermissionRequest` or `PreSkillShellCommand` that
  fails or times out blocks the call, with the text "blocking because Git Bash wasn't found, so only exit code 0 or 2
  counts as this hook's verdict." "Without Git Bash, any exit code other than 0 or 2 from that hook counts as a failure,
  even when it prints JSON that doesn't deny the call." Fixes named per case: `"onFailure": "continue"` if the call
  should go ahead; a hook that exits 1 to warn but must block on a crash: `"onFailure": "block"` and exit 0 where it
  warns (the warning as `systemMessage`); a hook written for Bash: install Git for Windows or set
  `CLAUDE_CODE_GIT_BASH_PATH`, then a new session; one `.exe`: exec form plus `"onFailure": "block"` ("Without
  `"onFailure": "block"`, the call can go ahead when the program fails, is missing, or times out"); a PowerShell guard
  hook: "with `onFailure` unset, it stops doing so once Git for Windows is installed and Claude Code finds Git Bash",
  so set `"onFailure": "block"` and `"shell": "powershell"`. "PowerShell started no program": PowerShell prints a
  `command` that is only quoted strings instead of running it; fixes: `"shell": "powershell"` with `&` before the
  quoted path, or exec form without inner quotes (`"args": []`).
- Law: as quoted (lines 1006, 1011).
- Sizes: the message text changed at v2.1.309 (line 1019).
- Conditions: Windows, no Git Bash found, shell-form hook with `onFailure` unset (lines 948, 1003).
- Cannot do: none stated.
- Depends on: O7a-7, O7a-20.
- Place: hooks.md:1001-1028. Adds to P42-34 (which names the Git Bash block only).

## O7a-22. What exit code 2 does on each event (X-288 B15)
- What it is: "Exit code 2 is the way a hook signals "stop, don't do this." The effect depends on the event, because
  some events represent actions that can be blocked ... and others represent things that already happened or can't be
  prevented." Table, can block = yes: `PreToolUse` (blocks the call); `UserPromptSubmit` (blocks the prompt);
  `UserPromptExpansion`; `PreSkillShellCommand` ("the skill loads without its output"); `Stop` ("Prevents Claude from
  stopping, continues the conversation"); `SubagentStop`; `TeammateIdle` ("so it continues working"); `TaskCreated`
  ("Rolls back the task creation"); `TaskCompleted` ("Prevents the task from being marked as completed");
  `ConfigChange` (except `policy_settings`); `PostToolBatch` ("Stops the agentic loop before the next model call");
  `PreCompact` (blocks compaction); `PreModelSwitch`; `Elicitation` (declines, no dialog); `ElicitationResult` (action
  becomes decline); `WorktreeCreate`, `WorktreeRemove` (any non-zero). Can block = no: `PermissionRequest` ("Not read as
  a decision. Deny through the `decision` object"); `StopFailure` (ignored except `terminalSequence`); `PostToolUse`,
  `PostToolUseFailure` ("Shows stderr to Claude; the tool already ran"/"failed"); `PermissionDenied` (ignored; use
  `retry: true`); `Notification`, `Setup`, `InstructionsLoaded` (ignored); `SubagentStart`, `SessionStart`,
  `SessionEnd`, `CwdChanged`, `FileChanged`, `PostCompact`, `PostModelSwitch` ("Shows stderr to user only");
  `DirectoryAdded` (stderr to the debug log); `MessageDisplay` ("The original text is displayed"). For `SessionStart`,
  `SubagentStart`, `PostModelSwitch` the exit-2 stderr is a `<hook name> hook error` notice; "Claude doesn't see it";
  for `SubagentStart` it appears in the subagent's own transcript.
- Law: the table (lines 1036-1071). Exit 2 with `continue: false` can differ from the row (line 1034; see O7a-17).
- Sizes: 34 rows (lines 1038-1071; counted here); 17 rows "Yes".
- Conditions: as above.
- Cannot do: events marked "No" cannot be stopped by exit 2.
- Depends on: O7a-15, O7a-17.
- Place: hooks.md:1030-1073.

## O7a-23. HTTP hooks: the answer read from status and body (X-288 B15)
- What it is: "HTTP hooks use HTTP status codes and response bodies instead of exit codes and stdout." To block a call
  or deny a permission: a 2xx with the decision fields in a JSON body. Results (except events with their own failure
  contract, e.g. `WorktreeCreate`): 2xx empty body = success "equivalent to exit code 0 with no output"; 2xx JSON
  object = parsed with the command-hook schema, a schema failure a non-blocking error; "2xx with any other body, such as
  plain text: non-blocking error ... Claude Code doesn't add the text to Claude's context"; non-2xx: non-blocking
  error; connection failure: non-blocking error; timeout: cancelled.
- Law: the list (lines 1081-1086).
- Sizes: none stated.
- Conditions: `onFailure: "block"` turns the failures into blocks (line 1077).
- Cannot do: plain text from an HTTP hook never reaches Claude (line 1083).
- Depends on: O7a-8, O7a-20.
- Place: hooks.md:1075-1086. Adds to P42-30.

## O7a-24. JSON output: universal fields and a 10,000-character cap on what a hook injects (X-288 B15)
- What it is: "Exit codes only let you block or stay silent, but JSON output gives you finer-grained control." Three
  kinds of fields: universal fields (every event accepts them; some discard them or deliver `systemMessage`
  elsewhere); top-level `decision` and `reason`; `hookSpecificOutput` with a required `hookEventName`. Universal:
  `continue` (default `true`; "If `false`, Claude stops processing entirely after the hook runs. It doesn't block a
  `PreToolUse` tool call, so to do that, also return `permissionDecision: "deny"`"); `stopReason` (shown to the user;
  "It stays in the conversation, so Claude sees it if the conversation continues"); `suppressOutput` ("Has no effect");
  `systemMessage` (warning to the user; may arrive as `SDKInformationalMessage` in the SDK and `stream-json`);
  `terminalSequence`. For `PreToolUse` and `PostToolUse`, the stop "applies even when the tool call fails or completes
  while Claude is still streaming a response. It doesn't apply when the permission check refuses a `PreToolUse` call."
  Size cap: "A hook's `additionalContext`, `systemMessage`, and `initialUserMessage` strings, and its plain stdout,
  are capped at 10,000 characters": each string measured on its own "even when several hooks run for the same event";
  JSON fields separately, plain stdout whole. Over the limit (except `PreCompact` stdout) the output is saved to a
  file in the session directory and replaced by the path and "a preview of up to the first 2,000 characters"; "this cap
  has no setting or environment variable to raise it"; "Claude Code doesn't ask Claude to read the file, so keep
  anything Claude must always see within the cap."
- Law: "Choose one approach per hook: either use exit codes alone for signaling, or exit 0 and print JSON" (line 1094).
- Sizes: 10,000 characters per string; 2,000-character preview (lines 1098-1101).
- Conditions: non-async hooks: other stdout text breaks JSON reading (line 1096).
- Cannot do: the cap cannot be raised (line 1101); `suppressOutput` does nothing (line 1114).
- Depends on: O7a-16.
- Place: hooks.md:1088-1124. Adds to P42-24, P42-34.

## O7a-25. `terminalSequence`: the host writes allowlisted escape sequences for the hook (X-288 B15)
- What it is: hooks have no controlling terminal, so "return the escape sequence in the `terminalSequence` field and
  Claude Code emits it for you through its own terminal write path. This is race-free and works on Windows".
  Allowlist: OSC `0`, `1`, `2` (titles); OSC `9` (iTerm2, ConEmu, Windows Terminal, WezTerm notifications, `9;4`
  taskbar progress); OSC `99` (Kitty); OSC `777` (urxvt, Ghostty, Warp); bare BEL; terminated by BEL or ST. Anything
  else (CSI, OSC palette, OSC 8, OSC 52, OSC 1337) "is rejected and the field is ignored". It works on events that
  discard `systemMessage` and `continue` (`Notification`, `StopFailure`). Limits: only in an interactive session with
  the interface open (ignored with `-p` and in the Agent SDK); not from `async`/`asyncRewake` hooks; a `WorktreeCreate`
  command hook cannot return JSON (its stdout is the worktree path), an HTTP one can. tmux needs
  `set -g allow-passthrough on`; GNU screen needs the window showing.
- Law: the allowlist (lines 1132-1138).
- Sizes: tmux 3.3 or later for `on`; 3.4 or later for `all` (line 1164).
- Conditions: as above.
- Cannot do: no sequence outside the allowlist; none in background hooks or non-interactive runs (lines 1138-1144).
- Depends on: O7a-24.
- Place: hooks.md:1126-1165.

## O7a-26. `additionalContext`: where the injected text lands, and its staleness on resume (X-288 B15)
- What it is: the string is wrapped "in a system reminder and inserts it into the conversation at the point where the
  hook fired. Claude reads the reminder on the next model request, but it doesn't appear as a chat message". Place by
  event: `SessionStart`, `SubagentStart`: start of the conversation, before the first prompt; `UserPromptSubmit`,
  `UserPromptExpansion`: alongside the prompt; `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `PostToolBatch`:
  next to the tool result; `Stop`, `SubagentStop`: end of the turn, "The conversation continues so Claude can act on
  the feedback"; `PostModelSwitch`: with the next request after the switch. "When several hooks return
  `additionalContext` for the same event, Claude receives all of the values." A `<system-reminder>` tag in the string
  has its `<` replaced by `&lt;`. Over 10,000 characters: file plus 2,000-character preview. Uses named: environment
  state, conditional project rules, external data; "For instructions that never change, prefer CLAUDE.md". Wording:
  "Write the text as factual statements rather than imperative system instructions ... Text framed as out-of-band
  system commands can trigger Claude's prompt-injection defenses, which causes Claude to surface the text to you instead
  of treating it as context." Resume: the injected text is saved in the transcript; for mid-session events "Claude Code
  replays the saved text rather than re-running the hook for past turns, so values like timestamps or commit SHAs
  become stale"; `SessionStart` runs again with `source` `"resume"` (or `"fork"`) and can refresh.
- Law: as quoted (lines 1169, 1190, 1204, 1206).
- Sizes: 10,000 characters; 2,000-character preview (line 1194).
- Conditions: as above.
- Cannot do: mid-session injected values are not recomputed on resume (line 1206).
- Depends on: O7a-24.
- Place: hooks.md:1167-1206. Adds to P42-16, P42-24.

## O7a-27. Decision control per event, and which events can rewrite content (X-288 B15)
- What it is: "Not every event supports blocking or controlling behavior through JSON. The events that do each use a
  different set of fields". Table: top-level `decision: "block"` + `reason`: `UserPromptSubmit`, `UserPromptExpansion`,
  `PostToolUse`, `PostToolUseFailure`, `PostToolBatch`, `Stop`, `SubagentStop`, `ConfigChange`, `PreCompact` (`Stop`/
  `SubagentStop` also take `additionalContext` "for non-error feedback that continues the conversation");
  `TeammateIdle`, `TaskCompleted`: exit 2 or `decision: "block"` keeps the teammate working or the task open, `continue:
  false` makes the teammate go idle, ignored on a `TaskUpdate` call; `TaskCreated`: exit 2 or block cancels the task and
  returns the message, `continue: false` ignored; `PreToolUse`: `permissionDecision` (allow/deny/ask/defer);
  `PreModelSwitch`: allow/deny/ask or `decision: "block"`; `PreSkillShellCommand`: can only block;
  `PermissionRequest`: `decision.behavior` (allow/deny); `PermissionDenied`: `retry: true`; `WorktreeCreate`: path
  return (command stdout; HTTP `hookSpecificOutput.worktreePath`), "Hook failure or missing path fails creation";
  `WorktreeRemove`: exit code only, JSON discarded; `Elicitation`/`ElicitationResult`: `action` (accept/decline/cancel),
  `content`; `MessageDisplay`: `displayContent` ("Display-only: the transcript and what Claude sees keep the
  original"); `SessionStart`, `SubagentStart`, `PostModelSwitch`: context only; `Setup`, `Notification`, `SessionEnd`,
  `PostCompact`, `InstructionsLoaded`, `StopFailure`, `CwdChanged`, `DirectoryAdded`, `FileChanged`: none ("side effects
  like logging or cleanup"). Rewrites: `PreToolUse` `updatedInput` replaces the tool's arguments; `PermissionRequest`
  `updatedInput` inside `decision`; `PostToolUse` `updatedToolOutput` replaces the result; "`UserPromptSubmit`: can't
  replace the prompt; it only injects `additionalContext` alongside it". "The only value for `decision` is `"block"`."
- Law: the table (lines 1212-1227).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: `UserPromptSubmit` cannot replace the prompt (line 1234); nine events have no decision control (line 1227).
- Depends on: O7a-24.
- Place: hooks.md:1208-1281. Adds to P42-24.

## O7a-28. SessionStart: run in the background at launch, the first response waits; resume cost fields (X-288 B15)
- What it is: runs on new or resumed sessions; "SessionStart runs on every session, so keep these hooks fast. Only
  `type: "command"` and `type: "mcp_tool"` hooks are supported." Sources: `startup`, `resume` (`--resume`,
  `--continue`, `/resume`), `clear`, `compact`, `fork` (`--fork-session`, `/fork` background copy, `/branch`, a
  conversation moved to the background). At interactive start, launch-time resume, or `/clear`, the hooks "run in the
  background. You can type right away ... Claude's first response still waits for the hooks to finish, so their
  context reaches Claude." `/resume` inside a session waits for them. "If you run `/clear` or switch to another
  conversation while background hooks are still running, nothing they return applies to the session." `Esc` takes a
  waiting prompt back; the hooks keep running. Input: `source`; `model` ("can be omitted ... check for the field");
  `agent_type` (with `--agent`); `session_title` (custom titles only, not generated ones). On `resume`/`fork` with at
  least one response in the transcript, four more fields: `seconds_since_last_response`; `context_tokens` ("Tokens the
  first request of the resumed session re-sends as its prompt"); `prompt_cache_likely_expired` (true when the last
  response is older than the prompt-cache lifetime or a later compaction replaced the cached conversation);
  `estimated_cache_write_usd` (cost of writing `context_tokens` to the cache, excluding the response); purpose: "report
  what resuming a stale conversation costs before the first request".
- Law: none stated.
- Sizes: version floor v2.1.251 for the four fields (line 1324); example: resumed after 90 minutes,
  `seconds_since_last_response` 5400, `context_tokens` 182340, `estimated_cache_write_usd` 1.1396 (lines 1333-1347).
- Conditions: as above.
- Cannot do: no `http`, `prompt` or `agent` handlers on this event (line 1291).
- Depends on: O7a-9 (mcp_tool at launch).
- Place: hooks.md:1287-1348.

## O7a-29. SessionStart output: first message, title, watched paths, skill reload (X-288 B15)
- What it is: fields: `additionalContext`; `initialUserMessage` ("the first user message of the session, in
  non-interactive mode with the `-p` flag. It becomes the first turn even if you pass no prompt. A prompt you do pass
  follows as the next turn"); `sessionTitle` (as `/rename`; on `startup`, `resume`, `fork`); `watchPaths` ("Array of
  absolute paths to watch for FileChanged events during this session"); `reloadSkills` (re-scan skill and command
  directories after the SessionStart hooks complete: "Skill discovery normally runs before SessionStart hooks finish,
  so without it, files a hook writes into `~/.claude/skills/` or `.claude/skills/` can be missing when the first
  prompt runs"). Plain-text stdout is added as context without JSON. A plugin that "finishes installing after the
  SessionStart hooks have run" has its `initialUserMessage` and `sessionTitle` ignored.
- Law: none stated.
- Sizes: none stated.
- Conditions: as above.
- Cannot do: late-installed plugin's title and first message are ignored (line 1376).
- Depends on: O7a-28, O7a-26.
- Place: hooks.md:1350-1393.

## O7a-30. `CLAUDE_ENV_FILE`: environment persisted for later shell commands, and the PowerShell copy rule (X-288 B15)
- What it is: SessionStart (also `Setup`, `CwdChanged`, `FileChanged`) hooks get `CLAUDE_ENV_FILE`, a file path where
  `export` lines persist variables "for the shell commands Claude runs later in the session"; append with `>>` "to
  preserve variables set by other hooks"; capture all changes by diffing `export -p` before and after. "Each Bash
  command runs the file's contents as shell code before the command itself". PowerShell commands "never run the file":
  Claude Code copies assignments only "when every line is" blank, a `#` comment, or one plain assignment (`export
  NAME=value`, `declare -x NAME=value`, `NAME=value`) with a literal value (unquoted text of letters, digits and `_ @
  % + = : , . / -`, single-quoted text, or double-quoted text with `$`, backtick, `"` escaped); "If any line is of
  another kind ... PowerShell commands receive none of the variables" (debug log `Session environment is not all plain
  assignments`); on Windows a value containing `/` or `\` is not passed to PowerShell; a sandboxed PowerShell command
  receives none. Other events and hooks running in PowerShell have no access to the variable.
- Law: the all-lines-plain rule (lines 1436-1441).
- Sizes: version floor v2.1.296 for PowerShell (line 1436).
- Conditions: as above.
- Cannot do: one non-plain line withholds every variable from PowerShell (line 1441).
- Depends on: O7a-28.
- Place: hooks.md:1395-1445. Adds to P42-18.

## O7a-31. Setup: a one-time preparation event fired only by explicit flags (X-288 B15)
- What it is: fires only with `--init-only`, or `--init`/`--maintenance` in `-p` mode ("one-time dependency
  installation or scheduled cleanup that you trigger explicitly from CI or scripts"); matcher `init` (`claude
  --init-only` or `claude -p --init`) or `maintenance` (`claude -p --maintenance`); input field `trigger`. `--init-only`
  runs Setup hooks and `SessionStart` hooks with the `startup` matcher, "then exits without starting a conversation",
  printing nothing on success (confirm with `--debug-file <path>`). With `-p` a prompt is required unless a SessionStart
  hook supplies `initialUserMessage` or the session resumes with a deferred tool call. "Setup hooks can't block;
  execution continues on any exit code"; their JSON output fields are discarded on every exit code; with `-p` their
  stdout, stderr and exit code appear only as `hook_response` events under `--output-format stream-json --verbose`.
  They have `CLAUDE_ENV_FILE`. Only `type: "command"` runs; `mcp_tool` is always skipped. "Because Setup doesn't fire
  on every launch, a plugin that needs a dependency installed can't rely on Setup alone. The practical pattern is to
  check for the dependency on first use and install on miss" (e.g. test for `${CLAUDE_PLUGIN_DATA}/node_modules`).
- Law: as quoted (line 1464).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: cannot block; output fields discarded (line 1482).
- Depends on: O7a-30, O7a-29.
- Place: hooks.md:1447-1484.

## O7a-32. InstructionsLoaded: an observation point for every instruction file loaded (X-288 B15)
- What it is: fires when a `CLAUDE.md` or `.claude/rules/*.md` file is loaded: at session start for eagerly loaded
  files and later on lazy loads ("when Claude accesses a subdirectory that contains a nested `CLAUDE.md` or when
  conditional rules with `paths:` frontmatter match"). "It runs asynchronously for observability purposes"; "can't
  block or modify instruction loading"; JSON output discarded. Not fired when Claude reads `AGENTS.md` directly through
  the Project instructions setting; fired when a `CLAUDE.md` imports it (`load_reason` `include`) or is a symlink to it.
  Input: `file_path`; `memory_type` (`User`, `Project`, `Local`, `Managed`); `load_reason` (`session_start`,
  `nested_traversal`, `path_glob_match`, `include`, `compact` = "re-loaded after a compaction event"); `globs` (for
  `path_glob_match`); `trigger_file_path` (lazy loads); `parent_file_path` (`include`).
- Law: none stated.
- Sizes: none stated.
- Conditions: as above.
- Cannot do: no decision control (line 1521).
- Depends on: O7a-3.
- Place: hooks.md:1486-1521.

## O7a-33. UserPromptSubmit: the gate before every turn, including turns no person typed (X-288 B15)
- What it is: runs before Claude processes a prompt; also on "a session-scoped scheduled task firing, including a
  `/loop` iteration", "a background subagent reporting back to the session that started it", "a message another
  session sends to your main conversation", and (before v2.1.328) Code Mode code output for `command`/`http`/`mcp_tool`
  hooks. Default timeout 30 s for those types, "shorter than the 600-second default ... Because this hook runs before
  every prompt and blocks model processing until it completes, a stuck hook stalls the session." On timeout the hook is
  cancelled and its output, "including any `additionalContext`, is discarded. The prompt still reaches Claude without
  that context" (unless `onFailure: "block"`); a notice names the hook and the timeout. "An Agent SDK callback hook on
  `UserPromptSubmit` that reaches its timeout blocks the prompt ... because a callback there can be acting as a policy
  gate that must not fail open." `Esc` during the check: the check stops, the prompt does not reach Claude, typed text
  returns and is checked again on resend; a block at the same moment stands. Input: `prompt` (pasted placeholders
  expanded in place, possibly between `<pasted_content id="…">` lines); `session_title`. A typed skill or command
  (`/deploy staging`) arrives "as you typed it rather than the expanded skill content"; a block stops the command and
  its injected shell commands. Context on exit 0 by plain stdout or `additionalContext`: "Neither channel produces a
  visible transcript entry"; each is a system reminder "that starts with the hook's name". Output fields: `decision`
  `"block"`; `reason` (shown to the user, "Not added to context"); `additionalContext`; `sessionTitle`;
  `suppressOriginalPrompt` (leaves the prompt out of the block message, which by default ends `Original prompt:`).
  Exit-2 stderr is treated as `reason`. "the prompt can still appear in local files such as the session transcript and
  your prompt history. A blocking hook isn't a way to keep a secret off disk."
- Law: as quoted (lines 1536, 1538, 1540, 1607).
- Sizes: 30 s default vs 600 s (line 1536); version floor v2.1.328 for the Code Mode change (lines 1534, 1583).
- Conditions: as above.
- Cannot do: cannot replace the prompt (O7a-27); cannot keep a blocked prompt off disk (line 1607).
- Depends on: O7a-26, O7a-18, O7a-20.
- Place: hooks.md:1523-1607.

## O7a-34. UserPromptExpansion: the hook on a typed command's direct path (X-288 B15)
- What it is: runs when a user-typed command expands into a prompt. "This event covers the path `PreToolUse` doesn't:
  a `PreToolUse` hook matching the `Skill` tool fires only when Claude calls the tool, but typing `/skillname` directly
  bypasses `PreToolUse`." Matches on `command_name` (empty = every prompt-type command). Input: `expansion_type`
  (`slash_command` or `mcp_prompt`), `command_name` (e.g. `my-plugin:example-skill`), `command_args`, `command_source`,
  `prompt`. Output: `decision: "block"` ("prevents the command from expanding"), `reason` (shown to the user; exit-2
  stderr routed the same), `additionalContext`. Uses named: block `/deploy` unless an approval file is present; append a
  team review checklist to a review skill.
- Law: as quoted (line 1613).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7a-26.
- Place: hooks.md:1609-1657.

## O7a-35. PreSkillShellCommand: a gate on shell commands a loading skill injects (X-288 B15)
- What it is: runs before an injected command (`` !`<command>` `` or a ` ```! ` block) runs while a skill or a command
  such as `/security-review` loads; "PreToolUse hooks don't fire for injected commands". It runs after the permission
  check on injected commands (it gets those that passed), and also in `bypassPermissions` mode. In auto mode a command
  needing approval does not run at load; Claude may run it later as a tool call, which fires `PreToolUse`, "so keep your
  script on both events". For a blocking hook: matcher `Bash|PowerShell`; a non-async `command`, `http` or `mcp_tool`
  hook ("If you configure a `prompt` or `agent` hook on this event, Claude Code can't run it and blocks each command the
  hook matches"); defined in a settings file or plugin ("A skill's injected commands run without the hooks in its own
  frontmatter on its first load in a session and on loads inside a subagent"; a forked skill's run without its own or
  its subagent's frontmatter hooks); `onFailure: "block"`. Input: `tool_name`, `tool_input.command`, `tool_use_id`
  ("names no tool call in the transcript"), `command_name`, `command_source`, `invoked_by` (`user`, `claude`, `other`).
  Outcomes: exit 0 or `allow`: runs unless another hook blocks; exit 2, `deny` or `decision: "block"`: does not run, the
  skill still loads and Claude reads `[not run: blocked by hook: <reason>]`; `ask`, `defer` or any `updatedInput`:
  blocked as `deny`; `continue: false`: invoking the skill fails, "None of its injected commands runs, because Claude
  Code collects your hooks' answers before it runs the first one"; a failing or timed-out hook: the command runs unless
  `onFailure: "block"` (in a Code Mode session that already ran code, a timeout blocks by default). Terminal lines `Not
  run in /<name>` and `Ran anyway in /<name>`. Under Remote Control the hook still blocks and the reason is visible only
  in the debug log.
- Law: "You can block a command from this hook, but you can't approve or change one." (line 1716).
- Sizes: version floor v2.1.332; earlier versions (e.g. v2.1.331) "run injected commands without calling it" and warn
  `Unknown hook event "PreSkillShellCommand" was ignored` (line 1663).
- Conditions: as above.
- Cannot do: cannot approve or rewrite (line 1716); frontmatter hooks miss first-load and subagent-load commands
  (line 1669).
- Depends on: O7a-20, O7a-27.
- Place: hooks.md:1659-1730.

## O7a-36. MessageDisplay: rewrites what is shown, never what Claude or the transcript hold (X-288 B15)
- What it is: runs while an assistant message streams: "each time a batch of newly completed lines is ready to render,
  the hook runs once with those lines and Claude Code renders the hook's replacement text in their place". "Claude Code
  holds each batch until your hook returns, so keep the hook fast. If the hook fails or times out, Claude Code displays
  the original text." Display-only: "The transcript and what Claude sees keep the original text, so Claude never sees
  the replacement"; tool results and typed text unchanged; no matchers; messages without text do not fire it. In
  non-interactive runs (SDK, `claude -p`) it runs once per message after completion (`index` 0, `final` true, `delta`
  the whole message). Input: `turn_id`, `message_id` (stable across batches; "not the API `msg_…` id"), `index`,
  `final` ("Each message has exactly one final batch"), `delta` (whole lines except possibly the final batch; in
  interactive runs the final delta is empty when the message ends on a newline, "so treat `final`, not a non-empty
  delta, as the end-of-message signal"). Output `displayContent`; `systemMessage` and `continue` discarded. A failing
  script is noted only in debug output.
- Law: as quoted (lines 1741, 1743).
- Sizes: default timeout 10 seconds (line 1741).
- Conditions: batch boundaries depend on streaming; track with `index` and `final` (line 1751).
- Cannot do: cannot block, cannot change the transcript or what Claude sees (line 1783).
- Depends on: O7a-24.
- Place: hooks.md:1732-1859.

## O7a-37. PreToolUse: what it sees and what passes it by (X-288 B15)
- What it is: "Runs after Claude creates tool parameters and before processing the tool call." Matches tool names other
  than `EndConversation` (built-ins `Bash`, `PowerShell`, `Edit`, `Write`, `Read`, `Glob`, `Grep`, `Agent`, `Workflow`,
  `WebFetch`, `WebSearch`, `AskUserQuestion`, `ExitPlanMode`, and MCP tools). Not seen: injected skill commands (use
  PreSkillShellCommand); files referenced with `@` in the prompt ("Claude Code inserts their contents while building
  the prompt, so no PreToolUse hook fires for them, including hooks matching `Read`"); `EndConversation`. Remedies for
  `@`: a `Read` deny rule per path, or `CLAUDE_CODE_DISABLE_FILE_MENTIONS=1` (then Claude gets the paths with a note to
  read them, and matching hooks run; ignored in project and local settings). For a change to a file "whatever wrote
  it", FileChanged runs after the change and "can't block the write". An Agent SDK callback hook on `PreToolUse` that
  exceeds its timeout blocks the call.
- Law: none stated.
- Sizes: version floor v2.1.299 for `CLAUDE_CODE_DISABLE_FILE_MENTIONS` (line 1876).
- Conditions: as above.
- Cannot do: does not see `@` insertions, injected commands, `EndConversation` (lines 1869-1871).
- Depends on: O7a-35.
- Place: hooks.md:1861-1880. Adds to P42-15, P42-25.

## O7a-38. PreToolUse input: server provenance for MCP tools, absolute file paths (X-288 B15)
- What it is: input `tool_name`, `tool_input`, `tool_use_id`. For an MCP tool also `mcp_server` with `name` and
  `source` (`plugin`, `sdk`, configuration scopes such as `user`, `project`): "Base trust decisions on `source` rather
  than on `name` or the `mcp__<server>__` tool-name prefix." For `Write`, `Edit`, `Read`, `tool_input.file_path` "is
  always absolute": `~` and relative paths are expanded before hooks run, "so a hook that matches on paths can't be
  bypassed via `~` or a relative spelling"; on Windows the path has backslashes even under Git Bash; "A comparison
  written with forward slashes, such as a `/src/` check, never matches a backslash path, and the tool call proceeds as
  if the hook had nothing to block"; normalise separators and match a segment, not an anchored `^`.
- Law: as quoted (lines 1886, 1890-1893).
- Sizes: version floor v2.1.274 for `mcp_server` (line 1886).
- Conditions: Windows separators (line 1891).
- Cannot do: an unnormalised forward-slash check fails open on Windows (line 1892).
- Depends on: O7a-37.
- Place: hooks.md:1882-1907. Adds to P42-15.

## O7a-39. A Bash command's file changes recorded for PostToolUse: `bashEditDiff`, best effort (X-288 B15)
- What it is: Bash `tool_input`: `command`, `description`, `timeout` (ms; "Values above the maximum are reduced to the
  maximum rather than rejected"), `run_in_background`. "When a Bash command changes files in a Git repository, Claude
  Code can record what changed": in every mode when `bashEditDiffEnabled` is on; otherwise only in auto and
  `bypassPermissions` modes "and only when Claude Code directs Claude to edit files through Bash"; `false` turns it off.
  Background and read-only commands carry no diff. PostToolUse gets `tool_response.bashEditDiff`: `changedFiles`
  (absolute paths), `files` (diffs for display; `created`/`deleted` flags), `moreFiles` (changed files with no diff),
  `unavailable` (diff incomplete or not taken), `skipped` (a Git command that moves the working tree, e.g. `git
  checkout`, `git stash`), `shared` ("another Bash tool call, such as a subagent's, ran in the same repository at the
  same time, so some listed changes may be that command's"). Git-ignored files and submodule files are not listed.
- Law: "The list is best effort and in public beta. Claude Code can miss a change, include a file that another process
  changed at the same time, or stop at its size limits. The field shape may change. Use the list to find what to
  review, not to enforce a policy." (line 1928).
- Sizes: `changedFiles` at most 200 paths; `files` diffs of up to 5 files (lines 1934-1935); version floor v2.1.269
  (line 1924); example `timeout` 120000 ms (line 1919).
- Conditions: as above.
- Cannot do: not for enforcement; misses ignored and submodule files (lines 1924, 1928).
- Depends on: O7a-52 (PostToolUse input).
- Place: hooks.md:1909-1940.

## O7a-40. Shell hooks must match `Bash|PowerShell` (X-288 B15)
- What it is: PowerShell `tool_input` has the Bash fields. "On Windows, wherever the PowerShell tool is enabled, Claude
  treats PowerShell as the primary shell and routes shell commands through it. On Windows without Git Bash, the tool is
  enabled automatically and Claude Code doesn't register the Bash tool at all. A hook that matches only `Bash` never
  fires there."
- Law: "Match `Bash|PowerShell` in hooks that inspect shell commands" (line 1954).
- Sizes: none stated.
- Conditions: Windows (lines 1956-1958).
- Cannot do: a `Bash`-only matcher sees nothing where PowerShell is the shell (line 1958).
- Depends on: O7a-3.
- Place: hooks.md:1941-1958. Adds to P42-25.

## O7a-41. The `tool_input` shapes of the file, search and web tools (X-288 B15)
- What it is: `Write` (`file_path`, `content`); `Edit` (`file_path`, `old_string`, `new_string`, `replace_all`); `Read`
  (`file_path`, optional `offset`, `limit`); `Glob` (`pattern`, optional `path`, default the working directory); `Grep`
  (`pattern`, `path`, `glob`, `output_mode` `content`/`files_with_matches`/`count` defaulting to
  `files_with_matches`, `-i`, `multiline`); `WebFetch` (`url`, `prompt`, `offset` = characters to skip, "Claude sets it
  to keep reading a long page"); `WebSearch` (`query`, `allowed_domains`, `blocked_domains`, `mode` `standard` = "a
  lighter search", `extended` = full; "a call without it runs the full search").
- Law: none stated.
- Sizes: version floors: WebFetch `offset` v2.1.290 (line 2020); WebSearch `mode` v2.1.282 (line 2031); examples
  `offset` 10, `limit` 50 (Read), 100000 (WebFetch).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7a-38.
- Place: hooks.md:1960-2031.

## O7a-42. The Agent tool: what a hook sees of a subagent run, and what the token figures cover (X-288 B15)
- What it is: `Agent` `tool_input`: `prompt`, `description`, `subagent_type`, `model`. When a foreground Agent call
  completes, PostToolUse gets the result and run telemetry in `tool_response`: `status` (`completed` for foreground,
  `async_launched` for background); `agentId`; `content` (final text blocks, or a short note when the report went
  through `SubagentHandback`); `resolvedModel` ("Model the subagent started on, which may differ from the requested
  model", e.g. under `availableModels`); `modelsUsed` (in order, repeats collapsed, set only on a mid-run swap);
  `totalTokens` ("Token count from the subagent's final API request: input, output, and cache tokens combined. This
  isn't a total across the whole run"); `totalDurationMs`; `totalToolUseCount` (excluding `SubagentHandback`);
  `usage` (per-type breakdown of the final request). For whole-run token and cost rollups across subagents: the token
  and cost counters filtered to `query_source` `"subagent"`. A subagent with `SubagentHandback` (provided in auto mode)
  delivers its report through that tool; read it with a hook matching `SubagentHandback` on `tool_input.message`.
  Background subagents: the tool returns when the task moves to the background, so no usage fields; the response has
  `status`, `agentId`, `description`, `prompt`, `outputFile`, `resolvedModel` (the model in use at backgrounding).
- Law: "`totalTokens` and `usage` cover the final request only" (line 2044).
- Sizes: version floor v2.1.271 for `SubagentHandback` (line 2058); examples `totalTokens` 12450, `totalDurationMs`
  48211, `totalToolUseCount` 7, `input_tokens` 8320 (lines 2053-2056).
- Conditions: foreground vs background (lines 2048, 2060).
- Cannot do: no whole-run token total in `tool_response` (line 2053); no usage for background launches (line 2060).
- Depends on: O7a-52.
- Place: hooks.md:2033-2062.

## O7a-43. `AskUserQuestion` and `ExitPlanMode` inputs (X-288 B15)
- What it is: `AskUserQuestion` asks "one to four multiple-choice questions": `questions` (each `question`, `header`,
  `options`, optional `multiSelect`) and optional `answers` (question text -> chosen label; multi-select labels joined
  by commas; "Claude doesn't set this field; supply it via `updatedInput` to answer programmatically").
  `ExitPlanMode`: Claude writes the plan to a file first, "so the literal `tool_input` from the model is typically
  empty. Claude Code injects the plan content and file path before passing the input to hooks": `plan`,
  `planFilePath`; `allowedPrompts` deprecated and ignored. In PostToolUse `tool_response` has `plan` and `filePath`
  ("Read `tool_response.plan` ... rather than re-reading the file from disk").
- Law: none stated.
- Sizes: one to four questions (line 2066); `allowedPrompts` carried permissions before v2.1.205 (line 2081).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7a-47.
- Place: hooks.md:2064-2083.

## O7a-44. PreToolUse decision control: four outcomes, input rewrite, and which source asked (X-288 B15)
- What it is: `permissionDecision`: `"allow"` "skips the permission prompt, except for actions no mode auto-approves and
  reads from network paths" and `always_ask` SDK tools unless the mode approves; `"deny"` prevents the call; `"ask"`
  prompts the user; `"defer"` "ends the turn so the tool can be resumed later" (`-p` only). "Deny and ask rules are
  still evaluated regardless of what the hook returns." `permissionDecisionReason`: for `ask` shown to the user (in a
  `-p` run that denies because no one can answer, Claude reads it in the tool result); for `deny` shown to Claude; for
  `allow`/`defer` debug log only. `updatedInput` "Replaces the entire input object, so include unchanged fields";
  "Claude Code evaluates permission rules and a Bash command's auto-background eligibility against the input your hook
  returns, not the input Claude sent"; ignored for `defer`; without a decision, auto mode can deny the changed call.
  `additionalContext` (ignored on `defer`). Exit 2 routes as `deny`. An `ask` prompt carries a source label:
  `[settings]` (any settings file or agent frontmatter), `[plugin:<name>]`, `[skill]`. Top-level `decision`/`reason`
  are deprecated for this event (`approve` -> `allow`, `block` -> `deny`).
- Law: "precedence is `deny` > `defer` > `ask` > `allow`" (line 2096).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: an `allow` does not pass deny or ask rules (line 2091).
- Depends on: O7a-27, O7a-45, O7a-48.
- Place: hooks.md:2085-2118. Adds to P42-22, P42-24.

## O7a-45. A rewrite after the auto-mode review is not what the server reviewed (X-288 B15)
- What it is: in auto mode, `updatedInput` with no `permissionDecision` "can deny the changed call. The server reviewed
  the input Claude wrote, not the input your hook returned" (message `a hook changed this call's input after auto mode
  reviewed it`, in interactive terminal and VS Code sessions on a direct Anthropic API connection). Claude can issue the
  changed call again for review; if it repeats the changed input exactly, the hook still runs and can deny or send it
  to the prompt, but "Any `updatedInput` it returns is dropped, so what runs is what the server reviewed". In those
  sessions a `command` hook in settings or a plugin's hooks file can change Bash, PowerShell, Monitor, Edit, Write and
  NotebookEdit calls without this denial; the denial can still appear when any hook changed an earlier call in the same
  response or a Bash command asks to run outside the sandbox.
- Law: as quoted (lines 2122, 2131).
- Sizes: none stated.
- Conditions: auto mode; the sessions named (line 2122).
- Cannot do: a rewrite is not applied on the reviewed resend (line 2131).
- Depends on: O7a-44.
- Place: hooks.md:2120-2135.

## O7a-46. `ask` in auto mode, and refusing a subagent's hand-back (X-288 B15)
- What it is: in auto mode a hook's `"ask"` "normally sends the tool call to the permission prompt, and the classifier
  doesn't decide it". Exceptions: calls Claude Code's own checks flag too (writes to protected paths, commands asking to
  run outside the sandbox): "The classifier can deny one of these calls before any prompt appears. If it approves, the
  call normally still goes to the prompt"; `SubagentHandback` calls: "No prompt appears for it, and the call runs even
  if the classifier objects." "To stop a `SubagentHandback` call, return `"deny"`. Claude Code then tells the subagent,
  up to three times, that its report wasn't delivered and to call the tool again. If your hook keeps denying, the
  subagent ends without delivering a report through this tool, and the conversation waiting on it gets a note saying
  so."
- Law: as quoted (line 2144).
- Sizes: up to three re-tries told to the subagent (line 2144).
- Conditions: auto mode (line 2139).
- Cannot do: `ask` cannot hold a `SubagentHandback` call (line 2142).
- Depends on: O7a-44, O7a-42.
- Place: hooks.md:2137-2144.

## O7a-47. Tools that need a person: a hook supplies the answer (X-288 B15)
- What it is: `AskUserQuestion` and `ExitPlanMode` in `-p` are offered "only when the run has a permission host to
  receive the prompt". A `PreToolUse` hook satisfies it by reading the input, collecting the answer through its own UI,
  and returning `permissionDecision: "allow"` with `updatedInput` holding the answer (for `AskUserQuestion`: the
  original `questions` plus `answers`). "Returning `"allow"` alone is not sufficient for these tools." An MCP tool
  marked `_meta["anthropic/requiresUserInteraction"]` "is stricter: a hook can't skip its approval prompt with
  `"allow"`, with or without `updatedInput`, because Claude Code can't confirm the hook collected the interaction the
  tool needs."
- Law: as quoted (lines 2156, 2180).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: cannot pass a `requiresUserInteraction` MCP tool (line 2180).
- Depends on: O7a-44.
- Place: hooks.md:2146-2180. Adds to P42-19, P42-24.

## O7a-48. `defer`: pause a headless run at a tool call and resume it later (X-288 B15)
- What it is: for integrations running `claude -p` as a subprocess. Honoured "only in non-interactive mode with the `-p`
  flag, and only when Claude makes a single tool call in the turn"; interactive: warning, result ignored; several tool
  calls at once: ignored with a warning, normal permission flow. Round trip: the hook returns `defer`; "The tool doesn't
  execute. The turn ends with a result carrying `stop_reason: "tool_deferred"`, and the pending tool call stays in the
  transcript"; the caller reads `deferred_tool_use` (`id`, `name`, `input`), collects the answer, runs `claude -p
  --resume <session-id>` with the same permission host; `PreToolUse` fires again for the same call; the hook returns
  `allow` with the answer in `updatedInput`. "There is no timeout or retry limit"; the session stays on disk until the
  `cleanupPeriodDays` sweep. If the answer is not ready the hook can `defer` again; a prompt sent with that resume is
  answered without the tool result and the call is not run. Resuming with `-p` restores no stored permission mode
  (pass `--permission-mode` again). `tool_deferred_unavailable`: the tool is not available in the resumed session (e.g.
  MCP server not connected); the hook does not fire; while pending, a prompt does not reach Claude and the run exits 1;
  to drop the call resume with a prompt and `CLAUDE_CODE_DROP_UNAVAILABLE_DEFERRED_TOOL=1` (Claude gets an error as the
  result; exit 0 unless the answer is an error; without a prompt the call is dropped and the run exits 1).
- Law: single tool call, `-p` only (line 2186).
- Sizes: retention 30 days by default (line 2215); plan-mode resume needs v2.1.246 (line 2221); before v2.1.319 a
  prompt was answered without the tool's result and the call dropped (line 2236); exit codes 1 and 0 (lines 2229, 2234).
- Conditions: as above.
- Cannot do: not in interactive sessions or with several tool calls in a turn (lines 2188-2189).
- Depends on: O7a-44.
- Place: hooks.md:2182-2236. Adds to P42-24.

## O7a-49. PermissionRequest: fires only when a prompt is due, races the permission host (X-288 B15)
- What it is: runs when Claude Code is about to ask for permission. "For a call that reaches a `--permission-prompt-tool`
  or the Agent SDK's `canUseTool` callback, the hooks run alongside your host, and whichever decides first applies." In
  `-p` outside `dontAsk` with neither host, "A call that would prompt you is denied there unless something approves it,
  such as a PermissionRequest hook." It gives a signal at the moment of asking, while the `permission_prompt`
  notification comes only after about six seconds. Not run for a sandboxed command's network request. Input:
  `tool_name`, `tool_input` (no `tool_use_id`), `mcp_server` for MCP tools, optional `permission_suggestions`, which
  "isn't an exact list of the options you see, because each permission dialog builds its own options" (some dialogs do
  not read it; a dialog may withhold an option or offer one with no entry). "PreToolUse hooks run before every tool
  call, whether or not it needs permission. PermissionRequest hooks run only when Claude Code is about to ask you for
  permission, or when it would otherwise auto-deny a call that can't prompt." Neither fires for `EndConversation`.
- Law: "whichever decides first applies" (line 2240).
- Sizes: about six seconds (line 2245).
- Conditions: as above.
- Cannot do: no hook for sandbox network prompts (line 2247).
- Depends on: O7a-50.
- Place: hooks.md:2238-2280. Adds to P42-19, P42-31.

## O7a-50. PermissionRequest decision and permission update entries (X-288 B15)
- What it is: `decision` object: `behavior` (`allow`/`deny`; "The hook can't approve what a deny rule refuses, unless a
  mod overrides the rule"); `updatedInput` (allow only; replaces the whole input; "re-evaluated against deny and ask
  rules"); `updatedPermissions` (allow only); `message` (deny only, tells Claude why); `interrupt` (deny only, `true`
  stops Claude). Exit 2 is not read as a decision. Update entries (shared with `permission_suggestions`): `addRules`,
  `replaceRules` ("Replaces all rules of the given `behavior` at the `destination`"), `removeRules` (each with `rules`
  = `{toolName, ruleContent?}`, `behavior` allow/deny/ask, `destination`); `setMode` (`default`, `auto`, `acceptEdits`,
  `dontAsk`, `bypassPermissions`, `plan`, `manual` = `default`); `addDirectories`, `removeDirectories`. `Bash(npm
  test)` -> `{toolName: "Bash", ruleContent: "npm test"}`; `Bash`/`Bash(*)` -> no `ruleContent`; for an MCP tool allow
  rule leave `ruleContent` out ("If you add it, the rule doesn't match any call"). `destination`: `session` (in memory,
  discarded at session end), `localSettings`, `projectSettings`, `userSettings` (the three files). A hook may echo a
  received suggestion as its `updatedPermissions`. `setMode` `bypassPermissions` is a no-op unless the session was
  launched with bypass available, and when disabled or in restricted mode; it "is never persisted as `defaultMode`".
- Law: as quoted (lines 2288, 2289, 2331, 2337).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: cannot override a deny rule (line 2288).
- Depends on: O7a-49.
- Place: hooks.md:2282-2348. Adds to P42-19.

## O7a-51. PostToolUse: scope, failed calls under managed settings, and the 10-second window after an interrupt (X-288 B15)
- What it is: runs immediately after a tool completes successfully; "In the main conversation, `PostToolUse` hooks from
  managed settings also run after some failed calls, so write them to handle both." For any completion, omit the
  matcher and discover changes with `git status --porcelain` ("which also lists untracked files that `git diff`
  misses"); add the same hook under PostToolUseFailure for failures. A `PostToolUse` hook matching `Edit|Write` does
  not run when a `Bash` command or an outside process rewrites the file (use FileChanged). After an interrupt:
  `Ctrl+Enter` ending the turn while a tool runs: hooks run on the finished result "and have 10 seconds to finish"
  (`Ctrl+Enter` acts as `Esc` with a queued `!` command or background tasks disabled); `Enter` does not interrupt,
  usual `timeout`; `Esc` cancels the hooks at once. "When the 10 seconds are up, Claude Code kills a command hook that is
  still running, whatever its `timeout`"; to let it finish, run it `async`, which "means the hook can't block or rewrite
  the result".
- Law: as quoted (lines 2352, 2369).
- Sizes: 10 seconds (lines 2365, 2369); before v2.1.319 the hooks did not start after an interrupt with a message
  (line 2371).
- Conditions: as above.
- Cannot do: does not see shell or outside rewrites (line 2359).
- Depends on: O7a-37.
- Place: hooks.md:2350-2371. Adds to P42-14, P42-25.

## O7a-52. PostToolUse input and output: feedback, and a replaced result that only changes what Claude sees (X-288 B15)
- What it is: input `tool_input` and `tool_response` (schema per tool; for a failed call under managed hooks the error
  text as a string; `mcp_server` for MCP tools); `duration_ms` ("Excludes time spent in permission prompts and
  PreToolUse hooks"). Output: `decision: "block"` "adds the `reason` next to the tool result. Claude still sees the
  original output"; `reason`; `additionalContext`; `classifierContext` (O7a-53); `updatedToolOutput` (replaces the
  output before it is sent to Claude; "must match the tool's output shape"; in a Cowork cloud session ignored for some
  tools such as `AskUserQuestion`, `ExitPlanMode`); `updatedMCPToolOutput` (MCP only; "Prefer `updatedToolOutput`").
  Warning: "`updatedToolOutput` only changes what Claude sees. The tool has already run ... any files written, commands
  executed, or network requests sent have already taken effect. Telemetry such as OpenTelemetry tool spans and
  analytics events also captures the original output before the hook runs." Built-in tools return structured objects
  (Bash: `stdout`, `stderr`, `interrupted`, `isImage`); "a value that doesn't match the tool's output schema is ignored
  and the original output is used. MCP tool output is passed through without schema validation. Stripping error
  details that Claude needs can cause it to proceed on a false assumption."
- Law: as quoted (lines 2434, 2436).
- Sizes: example `duration_ms` 12 (line 2394).
- Conditions: as above.
- Cannot do: cannot undo the tool's effects or change telemetry (line 2434).
- Depends on: O7a-27, O7a-53.
- Place: hooks.md:2373-2436. Adds to P42-31.

## O7a-53. `classifierContext`: a note on a result for the auto-mode classifier, weighted by where the hook came from (X-288 B15)
- What it is: a PostToolUse hook returns "a short note about the tool call's result to the auto mode classifier rather
  than to Claude. The note is for the classifier's review of later actions." Weight by source: hooks from settings
  files, plugins, skills and agent frontmatter: "unverified, application-provided context. The note never establishes
  user intent, and if it claims you approved or requested something, the classifier checks that claim against your own
  messages"; in-process Agent SDK (TypeScript) callbacks during the live session: "the classifier may weigh a user
  statement relayed in the note as user intent ... but it never lifts a block that your own message couldn't lift
  either"; after resume restored notes are unverified; notes from both groups on one call are treated as unverified.
  Limits: notes for one tool call capped at 2,000 characters, the rest truncated, "The cap is shared across every hook
  that responds to that call"; synchronous responses only (ignored from background hooks, "because that response
  arrives after Claude Code records the tool result"); discarded on calls the classifier does not record (read-only
  lookups, file reads, searches); with a rewrite, return both in the same response; the note is dropped if that rewrite
  is rejected or replaced by another hook's.
- Law: "don't copy untrusted tool output or third-party text into it. Keep the note to a short assertion about this one
  call" (line 2467).
- Sizes: 2,000 characters per tool call, shared across hooks (line 2460); version floor v2.1.236 (lines 2411, 2440).
- Conditions: auto mode (line 2440).
- Cannot do: never establishes user intent from configured hooks (line 2455).
- Depends on: O7a-52.
- Place: hooks.md:2438-2467.

## O7a-54. PostToolUseFailure: fires only for tools that started; the error string's shape (X-288 B15)
- What it is: runs "when a tool that started executing fails: the tool threw an error, or an MCP tool returned an error
  result". Not for calls rejected before execution: unknown tool, input failing schema or tool validation (returned as
  `tool_use_error` "before hooks run, so they fire neither `PreToolUse` nor `PostToolUseFailure`"), permission denials
  (fire `PreToolUse` only). Input: `tool_name`, `tool_input`, `mcp_server`, `error`, `is_interrupt` ("True when the
  failure reached Claude Code as an abort rather than as an error the tool reported. Cancelling a running tool does not
  fire this hook"), `duration_ms`. "Key your hook on `tool_name`, `is_interrupt`, and the `Exit code N` first line;
  treat the rest of the string as display text, not a stable format": Bash/PowerShell give `Exit code N` then the
  output with stdout and stderr interleaved; a bare message when the shell could not start; long strings
  middle-truncated around `... [N characters truncated] ...`; inserted lines such as `Command timed out after 2m 0s`.
  Output: `additionalContext` alongside the error.
- Law: as quoted (line 2508).
- Sizes: example `duration_ms` 4187 (line 2498); `2m 0s` timeout line (line 2512).
- Conditions: as above.
- Cannot do: no event for pre-execution rejections or cancellations (lines 2477, 2505).
- Depends on: O7a-56.
- Place: hooks.md:2469-2529.

## O7a-55. PostToolBatch: one call per batch of parallel tool calls, before the next model request (X-288 B15)
- What it is: "Runs once after every tool call in a batch has resolved, before Claude Code sends the next request to
  the model. `PostToolUse` fires once per tool, which means it fires concurrently when Claude makes parallel tool calls.
  `PostToolBatch` fires exactly once with the full batch, so it is the right place to inject context that depends on
  the set of tools that ran rather than on any single tool." No matcher. Input `tool_calls`: per call `tool_name`,
  `tool_input`, `tool_use_id`, `tool_response`, the last being "the same content the model receives in the
  corresponding `tool_result` block" (for `Read`, line-number-prefixed text), unlike PostToolUse's structured `Output`
  object; "Responses can be large, so parse only the fields you need." Output `additionalContext` "injected once before
  the next model call". "Returning `decision: "block"` or `continue: false` stops the agentic loop before the next model
  call"; the message (from `reason`, `stopReason` or exit-2 stderr) is a transcript warning and "stays in the
  conversation, so Claude sees it when the conversation continues".
- Law: as quoted (lines 2533, 2586).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7a-26.
- Place: hooks.md:2531-2586.

## O7a-56. PermissionDenied: an auto-mode denial reported, and a retry allowed but not granted (X-288 B15)
- What it is: runs when the auto-mode classifier denies a call, including a no-verdict denial ("a safety check separate
  from auto mode refused the classifier's own request or the classifier's response didn't parse"). Not when a person
  denies a dialog, a `PreToolUse` hook blocks, or a `deny` rule matches. Input adds `reason`: a classifier verdict in
  square brackets (`[Destructive or Unwanted Actions]`, `[Irreversible Local Destruction]`); no verdict: starts `Auto
  mode could not evaluate this action and is blocking it for safety`; `Classifier unavailable`. Output
  `hookSpecificOutput.retry: true`: "Claude Code adds a message to the conversation telling the model it may retry the
  tool call. Claude Code doesn't reverse the denial itself." Without JSON or with `retry: false` the denial stands.
  `retry: true` ignored on no-verdict denials (the rejection message already says whether to retry later).
- Law: as quoted (line 2640).
- Sizes: none stated.
- Conditions: auto mode only (line 2590).
- Cannot do: cannot reverse a denial (line 2640).
- Depends on: O7a-22.
- Place: hooks.md:2588-2642.

## O7a-57. Notification: timing shared with desktop alerts, and its difference under a permission host (X-288 B15)
- What it is: as P42-13, with these additions. Hooks fire "even with desktop notifications turned off" (the
  `preferredNotifChannel` setting changes only how one is alerted). `permission_prompt` also covers a sandboxed
  command's network request. `auth_storage_failure` fires "in place of `auth_success`". `agent_needs_input` also fires
  for auto mode's notice about classifier request charges. `quota_auto_resume_disabled` "Doesn't fire when you press
  `Esc` or `Ctrl+C`, or pick Don't continue automatically"; the 24-hour case is "during a wait Claude Code started on
  its own". Timing in terminal sessions: "you only see them when you appear to be away from the terminal": the
  `permission_prompt` timer starts when the prompt appears "and each keystroke defers it"; `idle_prompt` only if no
  background agent is still running, and not while waiting for a usage-limit reset; a request arriving behind another
  open dialog keeps its own six-second timing from arrival. Sessions using the Agent SDK `canUseTool` callback (Claude
  Desktop, the VS Code extension): `permission_prompt` about six seconds after the request, not deferred by typing; not
  run if a person or a PermissionRequest hook answers sooner; `CLAUDE_CODE_DISABLE_PERMISSION_PROMPT_NOTIFY_HOOKS=1`
  turns it off. Input: `message`, optional `title`, `notification_type`. Cannot block or modify; `systemMessage` and
  `continue` discarded; `terminalSequence` emitted.
- Law: none stated.
- Sizes: about six seconds; about 60 seconds; more than about 30 minutes of sleep; more than 24 hours (lines
  2652-2664); version floors v2.1.234 (quota types), v2.1.288 (`auth_storage_failure`), v2.1.246 (sandbox network
  `permission_prompt` in terminal), v2.1.248 (teammate set-up), before v2.1.233 no `permission_prompt` in
  `canUseTool` sessions (lines 2667-2689).
- Conditions: as above.
- Cannot do: no decision control (line 2735).
- Depends on: O7a-49, O7a-25.
- Place: hooks.md:2644-2735. Adds to P42-13.

## O7a-58. SubagentStart: context injected into a subagent once per copy (X-288 B15)
- What it is: runs when Claude spawns a subagent with the Agent tool, "when Claude resumes a subagent, and each time an
  in-process agent team teammate handles a new message". Matcher on agent type: built-in names, the frontmatter `name`
  for custom subagents ("not the filename"), plugin-scoped `my-plugin:reviewer` ("The colon places a plugin-scoped name
  on the regular-expression path, so anchor the matcher with `^` and `$`"). For the built-in `web-fetch` subagent only
  managed-settings SubagentStart hooks run (elsewhere match `WebFetch` on PreToolUse). Input `agent_id`, `agent_type`.
  "SubagentStart hooks can't block subagent creation, but they can inject context into the subagent":
  `additionalContext` at the start of its conversation. "When the hook runs again for the same subagent, Claude Code
  injects the returned context only when the subagent's context doesn't already hold the copy from an earlier run.
  After auto-compaction discards that copy, Claude Code injects the next run's context again."
- Law: as quoted (line 2777).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: cannot block creation (line 2762).
- Depends on: O7a-26, O7a-3.
- Place: hooks.md:2737-2777.

## O7a-59. SubagentStop: the subagent's last message, internal agents, and a block as the next instruction (X-288 B15)
- What it is: runs when a subagent has finished responding; matcher as SubagentStart; `web-fetch` subagent: managed
  settings only (elsewhere match `WebFetch` on PostToolUse). Input: `stop_hook_active`, `agent_id`, `agent_type`,
  `agent_transcript_path` (the subagent's own transcript in a nested `subagents/` folder; `transcript_path` is the main
  session's), `last_assistant_message` (text of the final response), `background_tasks` and `session_crons` ("scoped
  to the parent session, not the subagent"). It also fires when Claude Code's internal agents finish (prompt
  suggestions, `/btw` side questions): `agent_type` is then the session's own agent name or an empty string; "A
  `matcher` that names agent types doesn't match an empty `agent_type`"; an omitted, `""`, `"*"` or empty-matching
  regex matcher runs for them. With `SubagentHandback` (v2.1.271+), `last_assistant_message` is the closing text, "not
  the delivered report"; the report is the call's `message` input. Decision control as Stop: `decision: "block"` with
  `reason` "keeps the subagent running and delivers `reason` to the subagent as its next instruction";
  `additionalContext` for non-error feedback. "To inject context into the parent session after a subagent returns, use
  a `PostToolUse` hook on the `Agent` tool instead."
- Law: as quoted (line 2816).
- Sizes: version floor v2.1.271 (line 2795).
- Conditions: as above.
- Cannot do: does not reach the parent session's context (line 2816).
- Depends on: O7a-62 (Stop), O7a-42.
- Place: hooks.md:2779-2816. Adds to P42-33.

## O7a-60. TaskCreated: a gate on new tasks (X-288 B15)
- What it is: runs when a task is being created via `TaskCreate` ("enforce naming conventions, require task
  descriptions, or prevent certain tasks from being created"); not in sessions without the Task tools; no matchers.
  Input: `task_id`, `task_subject`, optional `task_description`, `teammate_name`, `team_name` (deprecated), and
  `agent_id` (the subagent or in-process teammate creating it). Blocking by exit 2 (stderr) or `{"decision": "block",
  "reason": ...}`: "Claude Code deletes the task and returns your message to Claude as the tool's error. Claude Code
  ignores `continue: false` from this event and Claude keeps working." Example: block subjects not matching
  `^\[TICKET-[0-9]+\]`.
- Law: as quoted (line 2853).
- Sizes: version floor v2.1.290 for `agent_id` here (line 2849).
- Conditions: Task tools available (line 2820).
- Cannot do: cannot stop Claude via `continue: false` (line 2853).
- Depends on: O7a-27.
- Place: hooks.md:2818-2871.

## O7a-61. TaskCompleted: completion criteria checked before a task closes (X-288 B15)
- What it is: fires "when any agent explicitly marks a task as completed through the TaskUpdate tool, or when an agent
  team teammate finishes its turn with in-progress tasks"; use: "enforce completion criteria like passing tests or lint
  checks before a task can close". No matchers. Input as TaskCreated (`agent_id` = the completing subagent or
  teammate). Exit 2: "the task is not marked as completed and the stderr message is fed back to the model"; `decision:
  "block"`: the task stays open, Claude gets `reason` and keeps working; `continue: false` at the end of a teammate's
  turn: the teammate goes idle with the task in progress "even if another of your TaskCompleted hooks blocks"; on a
  `TaskUpdate` call `continue: false` is ignored. Example: run `npm test`, exit 2 on failure.
- Law: as quoted (lines 2911-2913).
- Sizes: version floor v2.1.290 for `agent_id` (line 2905).
- Conditions: as above.
- Cannot do: none stated.
- Depends on: O7a-60, O7a-20 (no `onFailure` effect here).
- Place: hooks.md:2873-2929.

## O7a-62. Stop: continuation cap, the last message, and work still in flight (X-288 B15)
- What it is: runs when the main agent has finished responding; not on a user interrupt; API errors fire StopFailure.
  "The `/goal` command is a built-in shortcut for a session-scoped prompt-based Stop hook." Input: `stop_hook_active`
  ("`true` when Claude Code is already continuing as a result of a stop hook. Check this value or process the
  transcript to avoid blocking on a condition that will never resolve"); `last_assistant_message` ("the transcript file
  isn't guaranteed to include the final message at Stop time on all versions"); `background_tasks` and `session_crons`,
  which "let hooks distinguish "session is done" from "session is paused waiting for background work to wake it back
  up"" (present when the task registry is reachable, empty when nothing is in flight). `background_tasks` entries: `id`,
  `type` (`shell`, `subagent`, `monitor`, `workflow`, `teammate`, `cloud session`, `MCP task`), `status`,
  `description`, `command`, `agent_type`, `server`, `tool`, `name`. `session_crons` entries (from `CronCreate`,
  `ScheduleWakeup`, `/loop`): `id`, `schedule`, `recurring`, `prompt`. Output: `decision: "block"` with required
  `reason`; exit-2 stderr routed as `reason`; `hookSpecificOutput.additionalContext` = non-error feedback, "shown in the
  transcript as hook feedback rather than a hook error" (`Stop hook feedback`), under "the same loop protections".
- Law: "Claude Code applies an 8-consecutive-continuation cap: after stop hooks have continued the turn eight times in a
  row, Claude Code overrides the next block and ends the turn. The count of consecutive continuations resets each time
  Claude calls a tool." (line 2945).
- Sizes: 8 continuations (lines 2945, 3024); `description`, `command`, `prompt` capped at 1000 characters with a `…
  [+N chars]` marker (lines 2958, 2959, 2972); cap raised by `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP`.
- Conditions: as above.
- Cannot do: does not fire on user interrupts (line 2933).
- Depends on: O7a-27.
- Place: hooks.md:2931-3033. Adds to P42-33 (same cap; the reset rule worded here as "each time Claude calls a tool").

## O7a-63. StopFailure: a turn ended by an API error, observed only (X-288 B15)
- What it is: runs instead of Stop when the turn ends on an API error; output and exit code ignored except
  `terminalSequence`; no decision control. Input: `error` (`rate_limit`, `authentication_failed`,
  `oauth_org_not_allowed`, `account_on_hold`, `billing_error`, `invalid_request`, `model_not_found`, `server_error`,
  `max_output_tokens`, `cloud_credential_error`, `unknown`; "For an HTTP `529` overloaded response, the value is
  `server_error`"), `error_details` (e.g. `429 Too Many Requests`), `last_assistant_message` (here "the API error string
  itself, such as `"API Error: Rate limit reached"`").
- Law: none stated.
- Sizes: HTTP 529 -> `server_error`; example 429 (lines 3045, 3056).
- Conditions: none stated.
- Cannot do: no decision control (line 3061).
- Depends on: O7a-25.
- Place: hooks.md:3035-3061.

## O7a-64. TeammateIdle: a quality gate before a teammate goes idle (X-288 B15)
- What it is: runs when an agent-team teammate is about to go idle after its turn ("requiring passing lint checks or
  verifying that output files exist"); no matchers. Input `teammate_name`, `team_name` (deprecated), `agent_id`. Exit 2:
  the teammate gets stderr as feedback "and continues working"; `decision: "block"`: gets `reason` and continues;
  `continue: false`: goes idle "even if another of your TeammateIdle hooks blocks". Example: exit 2 if
  `./dist/output.js` is missing.
- Law: as quoted (lines 3095-3097).
- Sizes: version floor v2.1.290 for `agent_id` (line 3089).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O7a-27.
- Place: hooks.md:3063-3110.

## O7a-65. ConfigChange: block a configuration change, except managed policy; silent when blocked (X-288 B15)
- What it is: runs when a settings file, a managed policy file (`managed-settings.json` or a file in
  `managed-settings.d/`) or a skill file in `.claude/skills/` changes. Changes that take effect without the hooks:
  rules and settings saved with "Yes, and don't ask again", `/permissions` or `/model` in the session that saved them
  (another open session loading the same file runs them); server-managed settings, macOS managed preferences, Windows
  registry policy; on WSL with `wslInheritsWindowsSettings` a changed Windows-side file. Input `source`, optional
  `file_path`. Blocking by exit 2 or `decision: "block"`: "the new settings are not applied to the running session";
  `reason` "Accepted but never shown". "`policy_settings` changes can't be blocked ... any blocking decision is ignored.
  This ensures enterprise-managed settings always take effect." "A blocked change surfaces no message to you or to
  Claude ... Claude Code only writes a line to the debug log."
- Law: as quoted (lines 3171, 3185, 3187).
- Sizes: none stated.
- Conditions: as above.
- Cannot do: cannot block policy settings; does not see the changes listed (lines 3128-3132, 3185).
- Depends on: O7a-22.
- Place: hooks.md:3112-3187. Adds to P42-17 (which notes "some changes skip the hook" without the list).

## O7a-66. CwdChanged: react to a directory change; reset the persisted environment and the watch list (X-288 B15)
- What it is: runs "when a shell command in the main conversation changes the working directory"; no matchers. Has
  `CLAUDE_ENV_FILE`: variables written "persist into subsequent Bash commands until the next CwdChanged event, when
  Claude Code clears them". Input `old_cwd`, `new_cwd`. Output `watchPaths` ("Replaces the current dynamic watch list.
  Paths from your `matcher` configuration are always watched. Returning an empty array clears the dynamic list, which is
  typical when entering a new directory"). No decision control. `systemMessage` shown as a brief terminal notification
  in interactive sessions; "doesn't reach the SDK message stream"; `continue` discarded.
- Law: none stated.
- Sizes: none stated.
- Conditions: main conversation only (line 3191).
- Cannot do: cannot block the change (line 3220).
- Depends on: O7a-30, O7a-68.
- Place: hooks.md:3189-3222. Adds to P42-18.

## O7a-67. DirectoryAdded: a background hook after a directory joins the session (X-288 B15)
- What it is: runs after `/add-dir` or an SDK `register_repo_root` request ("prepare a newly added repository, for
  example by installing its dependencies"). Not fired for `--add-dir` at startup (SessionStart covers those), the
  `/permissions` Workspace tab, or a directory already inside a working directory. Fired "after refreshing sandbox and
  permission state, so sandboxed tools already see the new directory when your hook runs. Hook commands themselves run
  unsandboxed." "Claude Code doesn't wait for the hook: the add completes immediately, and the hook runs in the
  background". Input `directory`, `source`. No decision control. Output by source: `slash_command`: `systemMessage` goes
  to Claude as context on the next turn, not to the user, a count of failed hooks in the transcript; `register_repo_root`:
  debug log only.
- Law: none stated.
- Sizes: 600-second default timeout (line 3236).
- Conditions: as above.
- Cannot do: cannot block the add (line 3265).
- Depends on: O7a-6.
- Place: hooks.md:3224-3268.

## O7a-68. FileChanged: a filesystem watcher, whatever wrote the file; the matcher builds the watch list (X-288 B15)
- What it is: "Claude Code detects changes with a filesystem watcher, not by inspecting tool calls, so it runs the hook
  no matter what changed the file: an `Edit` or `Write` tool call, a script Claude runs with `Bash`, or a process outside
  Claude Code entirely." The matcher has two roles: "Build the watch list: the value is split on `|` and each segment is
  registered as a literal filename in the working directory" ("a value like `^\.env` would watch a file literally named
  `^\.env`"); "Filter which hooks run" with the standard matcher rules against the changed file's basename. Loop hazard:
  a hook that rewrites the watched file is run again after every rewrite; the example's guard tests for exactly what it
  removes ("A looser guard loops forever, because `perl -i` rewrites the file even when it substitutes nothing").
  Dynamic paths: return `watchPaths` (replaces the dynamic list; matcher paths always watched). "Claude Code starts the
  watcher only when something names a file to watch", so seed it with a matcher naming a file or a SessionStart or
  CwdChanged hook returning `watchPaths`; the group handling dynamic paths should omit the matcher (matches every
  watched file, adds nothing); `"*"` is registered as a literal file named `*`. `CLAUDE_ENV_FILE` available (cleared at
  the next CwdChanged). Input `file_path`, `event` (`change`, `add`, `unlink`). No decision control; `systemMessage` a
  brief terminal notification, not in the SDK stream.
- Law: as quoted (lines 3272, 3276-3277).
- Sizes: none stated.
- Conditions: the watcher must be seeded (line 3311).
- Cannot do: cannot block the change (line 3343).
- Depends on: O7a-3, O7a-29, O7a-66.
- Place: hooks.md:3270-3345. Adds to P42-18.

## O7a-69. WorktreeCreate: the hook replaces git's worktree creation and returns the path (X-288 B15)
- What it is: runs when Claude Code creates a worktree: `claude --worktree`; `EnterWorktree`; a subagent with
  `isolation: "worktree"`; a workflow agent in its own worktree; a background session isolated in a worktree; `claude
  remote-control` in `worktree` mode. Not for `git worktree add` through Bash (use PreToolUse on Bash); a plugin's hook
  does not run with `--worktree` plus `--tmux` ("Claude Code creates the worktree before it loads plugins"). "Configuring
  a WorktreeCreate hook replaces that default git behavior, letting you use a different version control system like
  SVN, Perforce, or Mercurial"; "Because the hook replaces the default behavior entirely, `.worktreeinclude` is not
  processed". Input `name` (a slug, e.g. `bold-oak-a3f2`). Output: command hooks print the path "as the last non-empty
  line of stdout" (ANSI codes stripped, so banners before it are ignored; other output to stderr); HTTP hooks return
  `hookSpecificOutput.worktreePath`. "If the hook fails or produces no path, worktree creation fails with an error." A
  relative path is resolved against the hook's directory with `.`/`..` collapsed; a path that is not an enterable
  directory: error and exit code 1. "Claude Code refuses an absolute path that contains `.` or `..` segments, and any
  path that passes through a symlink below the repository root ... A symlink committed to the repository could redirect
  the worktree outside it." `systemMessage` and `continue` discarded.
- Law: as quoted (lines 3363, 3413, 3415).
- Sizes: exit code 1 (line 3413); before v2.1.300 a plugin's hook did not run with `--worktree` alone (line 3361).
- Conditions: as above.
- Cannot do: does not see Bash-made worktrees (line 3360).
- Depends on: O7a-15, O7a-27.
- Place: hooks.md:3347-3415.
