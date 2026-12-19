# l3-migration-gate-rules: hand-back

Done. Commit 6f7153b1 on u/l3-migration-gate-rules: rules.rs and rules/ (text.rs matchers, context.rs, entry.rs, tests.rs, words.txt). mod.rs entry now calls rules::run, which uses shell_decision_at with the full ShellCaller. Std and serde_json only. Empty ready file written.

Tests: cargo test hooks::migration_gate 12 passed. Oracle 83 of 83 (the skeleton gave 38 and 45 failed). The main checkout's newer test file also passes, 100 of 100. On 50 recorded payloads node and Rust match on exit code, stdout, stderr and log or state files. --context output is identical on real documents. Clippy -D warnings clean.

Not done: FM-03.grep will flag rules/words.txt, which holds the stub words as data. Its lines need allow-list entries. The --gate success line is written to stderr directly.

Hook refusals: "migration gate (floors and failure modes): the change adds #[expect(clippy::cast_precision_loss, ...: a lint or test switched off (FM-02.allow)" (fixed in the code). "migration gate (floors and done): this command may write srs.md, which holds the migration's floors" (I dropped that comparison script; the payload run uses no requirement-file copies).

Tokens: calls 46, 6.40 M (over the 5.1 M limit).
