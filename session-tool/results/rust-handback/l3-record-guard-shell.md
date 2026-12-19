# l3-record-guard-shell: hand-back

**Done:** record-guard.mjs lines 356-800 ported to `record_guard/shell.rs` and `shell/` (lexer, text, glob, judge, host, tests). Uses std and serde_json only. Committed bf3f4434 on `u/l3-record-guard-shell`; ready file written.

**Tests:** the row's test ran 5 of 5 passed. The oracle is `shell/oracle.mjs`: it runs the JavaScript's own lines on 45 lexer cases, 168 judging cases and 8 shortHas cases (`oracle.json`). Tampering with 3 values made 2 tests fail. The tests were written alongside the code, so they never ran against the empty skeleton.

**Not done:** after the tests passed, clippy reported 8 findings. I fixed them (let-chains, `as_chunks`), then renamed `canonicalize`→`fold_case` and removed the `as u16` casts for the FM-22/FM-04 greps. rustfmt was run. None of this was compiled again: the gate refused:
"migration gate (FM-06): FM-06: the last cargo runs left 0, 0, 10 errors, two runs in a row without fewer; stop and report, a restart from the brief with the error added beats more repair."

**Tokens:** 10.23 M, over the 7.3 M limit (67 calls).

## Repair (2026-12-01)

This section was meant for `l3-record-guard-shell-repair.md`. The unit gate (U3) allows this hand-back path only.

**Done:** commit f6b4256a on `u/l3-record-guard-shell`, on top of 77d9638a (the copy rebased onto build 1a1494bc). The
empty ready file C:/rust-work/units/_ready/l3-record-guard-shell is written again.

**Fault:** l3-record-guard-paths added `protect::Mode::Touch`. The `mode_name` match in `shell/tests.rs` had no arm for
it (E0004), which broke the whole harness-hooks test build.

**Fix (unit's files only: shell/host.rs, shell/judge.rs, shell/tests.rs):**
- `World::touch` is gone. The shell's `touch` command now calls `hit(t, Mode::Touch, cwd, verb)`. In the real hook that
  goes to `protect::hit`. Its Touch branch follows record-guard.mjs `hit` with mode 'touch', step for step:
  - a computed path is refused when the call names the journal;
  - null devices are skipped;
  - a glob is cut to its folder;
  - the seal is refused, and so is a path under library/journal/;
  - anything else passes.
- `host.rs` had its own copy of that logic (`touch`, `JOURNAL_TOOL`, `is_null_device`, `lit_at`, `is_seal_path`). It
  was written while `Mode` had no Touch. I removed the copy and the two tests of its private `is_seal_path`; protect has
  its own seal tests. Touch is now judged in one place.
- tests.rs: `mode_name` gains `Mode::Touch => "touch"`, and the fake's `touch` is removed. The fake still records
  "touch" for these calls, so the oracle's expected events are unchanged.
- No other unit's file needed a change.

**Checks (lane C:/rust-work/target-l3-record-guard-shell):**
- `cargo clippy -p harness-hooks --all-targets --locked -- -D warnings`: clean.
- `cargo fmt --check`: clean.
- The row's test `hooks::record_guard::shell` passes 3 of 3. It was 5; the 2 removed were the deleted copy's tests.
- The landed rows all pass: tier_hook 15, window_ceiling 22, creep_gate 18, fanout_gate 26, journal_watch 31,
  owner_report 33, count_gate 21, library_start 13, record_guard::protect 94, migration_gate::shell 4.

**Not run:** the level-3 floor check (`checks/run.mjs --level 3`) and `shell/oracle.mjs`. The oracle values were not
changed.

**Tokens:** about 0.3 M (15 calls).
