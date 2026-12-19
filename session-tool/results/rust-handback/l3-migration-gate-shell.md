# l3-migration-gate-shell: hand-back

Done. Commit 9a75d5b8 on u/l3-migration-gate-shell: shell.rs plus shell/ (scan.rs matchers, git.rs, tests.rs, generated oracle.rs, oracle-gen.mjs). Uses std and serde_json only, with its own SHA-256 for the pass keys. The ready file is written.

Tests: `cargo test ... hooks::migration_gate::shell` 4 passed (125 repository steps and 95 cases, all with expected values from the JavaScript hook); clippy `-D warnings` clean. On the skeleton they fail (for example, `git stash` gave false).

Not done: the oracle is the main checkout's uncommitted hook, which has switchTarget; the copy's hook is older. The skeleton's `shell_decision(.., Option<&Caller>)` cannot see the caller's prompt, so its owner-line escape is lost. The full form is `shell_decision_at(root, cmd, cwd, &ShellCaller)`.

Hook refusal: "migration gate (floors and done): this command may write .claude/hooks/migration-gate.mjs: a migration builder does not change the hooks, the settings or the commit hook."

Tokens: calls 39, 5.03 M (over the 4.2 M limit).
