# Agent interface: how a local program hands context to Claude Code

Collected 2026-11-30 from the official documentation, markdown form of each page:
- H = https://code.claude.com/docs/en/hooks.md (4452 lines when fetched)
- G = https://code.claude.com/docs/en/hooks-guide.md
- M = https://code.claude.com/docs/en/mcp.md

Quotes are verbatim; line numbers are those of the fetched markdown.

## a. UserPromptSubmit

Input (H, line 1550 on; example JSON lines 1553-1562):
> In addition to the common input fields, UserPromptSubmit hooks receive the `prompt` field containing the submitted text. Pasted content that collapsed to a `[Pasted text #N]` placeholder arrives expanded in place.

```json
{
  "session_id": "abc123",
  "transcript_path": "/Users/.../.claude/projects/.../00893aaf-19fa-41d2-8238-13269b9b3ca0.jsonl",
  "cwd": "/Users/...",
  "permission_mode": "default",
  "hook_event_name": "UserPromptSubmit",
  "prompt": "Write a function to calculate the factorial of a number"
}
```
So: prompt text, cwd, session id, transcript path all present. For a typed slash command: "the hook receives that line as you typed it rather than the expanded skill content" (H 1566).

Adding context (H 1572-1576):
> There are two ways to add context to the conversation on exit code 0:
> * **Plain text stdout**: Claude Code adds stdout it treats as plain text to Claude's context
> * **JSON with `additionalContext`**: use the JSON format below for more control. The `additionalContext` field is added as context
> Neither channel produces a visible transcript entry. Plain stdout and the `additionalContext` value are each injected as a system reminder that starts with the hook's name; Claude reads both.

Nesting (G 637): "For `UserPromptSubmit` hooks, use `hookSpecificOutput.additionalContext` instead to inject text into Claude's context. Nest `additionalContext` inside `hookSpecificOutput`; if you place it at the top level of the JSON, Claude Code silently ignores it."

Blocking (H 1578): "To block a prompt, return a JSON object with `decision` set to `"block"`" (with `reason`; example H 1592). Cannot rewrite: "`UserPromptSubmit`: can't replace the prompt; it only injects `additionalContext` alongside it" (H 1234).

## b. PostToolUse

Input (H 2380-2400; text before it): "The input includes both `tool_input`, the arguments sent to the tool, and `tool_response`, the result it returned. The exact schema for both depends on the tool."
Example given is for Write: `"tool_name": "Write"`, `"tool_input": {"file_path": "/path/to/file.txt", "content": "file content"}`, `"tool_response": {"filePath": "/path/to/file.txt", "type": "create"}`, plus `tool_use_id`, `duration_ms`, and the common fields (session_id, transcript_path, cwd, permission_mode, hook_event_name).
Edit tool_input fields (H 1972-1978): `file_path` ("Absolute path to the file to edit"), `old_string` ("Text to find and replace"), `new_string` ("Replacement text"), `replace_all` (boolean). Write: `file_path`, `content` (H 1964-1966).
The Edit `tool_response` shape: not stated (only "The exact schema for both depends on the tool"; the Write example above is the one shown).

Adding context (H 2410):
> | `additionalContext` | String added to Claude's context alongside the tool result. See Add context for Claude |
Delivery (H 1169): "Claude Code wraps the string in a system reminder and inserts it into the conversation at the point where the hook fired. Claude reads the reminder on the next model request, but it doesn't appear as a chat message in the interface." Also: `decision: "block"` "adds the `reason` next to the tool result. Claude still sees the original output"; `updatedToolOutput` "Replaces the tool's output with the provided value before it is sent to Claude" (H 2405-2412). Not triggered by outside writes: "Claude Code doesn't run a `PostToolUse` hook matching `Edit|Write` when a `Bash` command or a process outside Claude Code rewrites the same file." (H 2359).

## c. PreToolUse, SessionStart, Stop

PreToolUse (H, "PreToolUse decision control"): "`PreToolUse` hooks can control whether a tool call proceeds." `permissionDecision`: "`"deny"` prevents the tool call." `permissionDecisionReason`: "For `"deny"`, shown to Claude." `additionalContext`: "String added to Claude's context alongside the tool result." Also `updatedInput` rewrites arguments. "A hook that blocks by exiting 2 routes the same way as `"deny"`: Claude sees the stderr message as the denial reason." Precedence: "`deny` > `defer` > `ask` > `allow`."

SessionStart (H 1226 table row; H 1356): "SessionStart, SubagentStart, PostModelSwitch | Context only | `hookSpecificOutput.additionalContext` adds context for Claude... No blocking or decision control". Field: "String added to Claude's context at the start of the conversation, before the first prompt." Re-runs on resume (H 1175-ish: "`SessionStart` hooks run again on resume with `source` set to `"resume"`").

Stop (H 2943-3030): "`"block"` prevents Claude from stopping. Omit to allow Claude to stop"; `reason`: "Required when `decision` is `"block"`. Tells Claude why it should continue". Also `hookSpecificOutput.additionalContext`: "Non-error feedback for Claude. The conversation continues so Claude can act on it". Loop guards: input field `stop_hook_active` ("true when Claude Code is already continuing as a result of a stop hook") and "an 8-consecutive-continuation cap: after stop hooks have continued the turn eight times in a row, Claude Code overrides the next block and ends the turn... To raise the cap, set `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP`." Stop input also has `last_assistant_message`.

## d. Timeout, parallelism, matchers

Timeout (H 427, field `timeout`):
> Seconds before canceling. ... Defaults: 600 for `command`, `http`, and `mcp_tool`; 30 for `prompt`; 60 for `agent`. Claude Code lowers the `command`, `http`, and `mcp_tool` default to 30 on `UserPromptSubmit`, `PreModelSwitch`, and `PostModelSwitch`, and to 10 on `MessageDisplay`. `SessionEnd` hooks share a 1.5-second budget...
On expiry (H 906): "Claude Code cancels a `command`, `http`, or `mcp_tool` hook that reaches its `timeout`, discarding the hook's output, so on most events a timed-out hook renders no decision." For UserPromptSubmit (H 1538): "its output, including any `additionalContext`, is discarded. The prompt still reaches Claude without that context." Example setting: `"timeout": 30` in the hook entry (H 530).

Parallel (H 411): "When an event fires, its matching hooks run in parallel." Outputs combine (G 520): "Text from `additionalContext` is kept from every hook and passed to Claude together."

Matchers (H 190-196, 328, 345-352): "The matcher `"Bash"` matches the tool name... If you omit the matcher or use `"*"`, the group activates on every occurrence of the event." Example matcher `"Edit|Write"`. MCP tools: "MCP tools follow the naming pattern `mcp__<server>__<tool>`"; "`mcp__memory__.*` matches all tools from the `memory` server" ("The `.*` is required").

## e. MCP

Registration, stdio (M 206-222; M 85/81 name `.mcp.json` at the project root, "add the entry under `mcpServers` in `.mcp.json` at your project root and commit it", M 223):
```json
{
  "mcpServers": {
    "example": {
      "command": "npx",
      "args": ["-y", "<MCP_SERVER_PACKAGE>"]
    }
  }
}
```
equivalent to `claude mcp add-json example '{"command":"npx","args":["-y","<MCP_SERVER_PACKAGE>"]}'`. Stdio form with env (M 1384): `claude mcp add-json local-weather '{"type":"stdio","command":"/path/to/weather-cli","args":["--api-key","abc123"],"env":{"CACHE_DIR":"/tmp"}}'`. "Claude Code reads an entry with no `type` as a stdio server" (M ~200). A project-scoped `.mcp.json` server shows "Pending approval" until approved interactively (M 255).

Output limits (M 1613-1623):
> * **Output warning threshold**: the transcript viewer displays a warning when any MCP tool output exceeds a fixed 10,000 tokens
> * **Configurable limit**: you can adjust the maximum allowed MCP output tokens using the `MAX_MCP_OUTPUT_TOKENS` environment variable
> * **Default limit**: the default maximum is 25,000 tokens
> * **Over the limit**: when a successful result with no image content exceeds the token limit, Claude Code saves it to a file and replaces it in the conversation with a message that names the file path, so Claude reads the file when it needs the content.
> * **Character limit for text results**: ... Claude Code saves a successful result with no image content to a file once it's longer than 50,000 characters, whatever its token count. Setting `MAX_MCP_OUTPUT_TOKENS` doesn't change this threshold
Per-tool override: tools that set `anthropic/maxResultSizeChars` use that value for text (M 1616). Set in shell: `export MAX_MCP_OUTPUT_TOKENS=50000` (M 1629).

Tool names: "`mcp__<server>__<tool>`" (hooks H 351, M 1704: "such as `mcp__<server>__<tool>`"); plugin-bundled: `mcp__plugin_<plugin-name>_<server-name>__<tool-name>`. "Claude Code leaves an MCP tool out of the tools it sends to Claude when its full name is over 128 characters." (M 1704).

## f. Size of injected hook context

H 1098-1103:
> A hook's `additionalContext`, `systemMessage`, and `initialUserMessage` strings, and its plain stdout, are capped at 10,000 characters:
> * **Scope**: Claude Code measures each string on its own, even when several hooks run for the same event.
> * **Over the limit**: ... Claude Code saves the output to a file in the session directory. It replaces the output with the file path and a preview of up to the first 2,000 characters. ... this cap has no setting or environment variable to raise it.
> * **Reading the file**: Claude Code doesn't ask Claude to read the file, so keep anything Claude must always see within the cap.
(Also H 1194 repeats this for `additionalContext`; PreCompact stdout has the same 10,000 cap, H 3519.) Injected text is saved in the transcript and replayed, not re-run, on resume for mid-session events (H ~1175).


## Calibration sources: where to read

Texts (pdftotext -layout; PDFs fetched from export.arxiv.org/pdf/<id>, the arXiv mirror):
- C:/Users/User/AppData/Local/Temp/claude/29140a92c6ee6732/948d4481-ef12-4c69-be9a-53da63784900/scratchpad/sources/conformal-tutorial.txt (2767 lines; arXiv 2107.07511). Complete PDF: .../sources/tutorial-full.pdf (conformal-tutorial.pdf in that folder may be a partial download from a background fetch; ignore it).
- .../sources/conformal-risk-control.txt (1193 lines; arXiv 2208.02814; PDF alongside).

Tutorial (conformal-tutorial.txt):
- (i) basic split-conformal procedure: lines 113-250 (section 1; the recipe in 1.1 at 191-250, quantile step at line 207).
- (ii) conformal risk control: lines 894-953 (section 4.3).
- (iii) multilabel / false-negative-rate example: lines 1176-1206 (section 5.1; tumor segmentation FNR follows at 1207).
- (iv) distribution shift / adaptive: covariate shift 1003-1098 (4.5); distribution drift 1099-1175 (4.6); weather time-series example 1226-1299 (5.3). "Adaptive conformal inference" (Gibbs and Candes) is only cited, at line 1657 and reference line 1809.
- (v) temperature / Platt scaling: not stated (neither term occurs; softmax outputs are used uncalibrated as the base score, lines 123-175).

Risk-control paper (conformal-risk-control.txt):
- (vi) main theorem and threshold: algorithm and formula (4) lines 78-104; Theorem 1 (L_i non-increasing, right-continuous, L_i(lambda_max) <= alpha, sup L_i <= B, exchangeable) lines 152-200; Theorem 2 (i.i.d., lower bound) from 208; Proposition 1 (non-monotone counterexample) at 263.
- (vii) multilabel FNR experiment set-up: lines 337-377 (section 3.2, MS COCO, 80 classes); tumor-segmentation FNR at 304-336.
