# l3-record-guard-paths: hand-back

**Done.** The paths and what is protected (record-guard.mjs lines 58-357) are built in protect.rs and protect/ (place, repo, git). Commit d9e8135d on u/l3-record-guard-paths. Ready file written.

**Tests.** The row's cargo test: 94 of 94 pass. Clippy with warnings denied and all targets: clean. The failure-mode greps: none found. protect/oracle.mjs runs the JavaScript functions on the fixture and writes the expected values. On the skeleton, 63 of the 94 would fail (counted from the expected values, not run).

**Added for the calls unit.** `Mode::Touch` and `hit_with_untracked`.

**Not done or different.** The host name comes from COMPUTERNAME only. Own addresses are found by a bind test. Error text for a corrupt manifest differs from Node's.

**Hook refusal:** "the change adds .skip(skip): a lint or test switched off (FM-02.allow)". The code was rewritten with `strip_prefix`.

**Tokens:** 5.97 M over 47 calls, past the 5.2 M limit.
