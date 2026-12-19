A-gate: done. `.claude/hooks/unit-gate.mjs` implements U1, U2, U3, U4 and U6. It acts only while `rust-plan/` exists and only for the `Session` line's session and its helpers; on an internal error it lets the call through and logs it to `.claude/logs/unit-gate.jsonl`.
Tests: `node --test .claude/hooks/unit-gate.test.mjs` passes 15 of 15, with a case each way for every rule.
Choices: the copy checks (U1 prompt, U3) apply to phase B rows only. A need with no row (probe) or a phase A need also counts as met when its hand-back exists. U3 also allows `C:/rust-work/units/_ready/<unit>` (section 3). Prompts name skills by file name or a `Skills: R, M` line.
Not wired. Entries for `.claude/settings.json`:
- PreToolUse `"Agent|Task|SendMessage|Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell"`: `node "C:/Users/User/Documents/projects/harness-engineering/.claude/hooks/unit-gate.mjs"`
- PostToolUse `"Agent|Task"`: the same command.
Refusals met: none. Tokens: calls 29, 2.15 M.
