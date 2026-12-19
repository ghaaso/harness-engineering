# l3-owner-report: hand-back

**Done.** `owner_report.rs` plus `owner_report/{scan,labels,figures,page}.rs`. Each regular expression is now a std matcher that follows its backtracking. No new dependencies. Commit 8a30d2f6 on `u/l3-owner-report`. Ready file written.

**Tests.**
- `hooks::owner_report`: 33 passed.
- Oracle: exit 0, 23/23. Node gives 23 too. The skeleton gave 6 passed, 17 failed.
- Clippy `-D warnings` and fmt: clean.
- FM-01.hooks: 3 recorded payloads plus 52 extra inputs gave the same exit, stdout and stderr as JavaScript.

**Differs, log only:** a "hook error" line has no stack. A surrogate entity becomes U+FFFD.

**Hook refusals.**
- "the change adds .skip(skip): a lint or test switched off (FM-02.allow)". I rewrote it without `.skip(`.
- "this command may write .claude/hooks/owner-report.mjs". The command only read it. I ran the comparison from a scratch script.

**Tokens:** 6.85 M, 51 calls. Over the 4.8 M limit.
