# l2-fix-fm-scans: hand-back

Done, commit ced85872 in the copy. Empty ready file written. bodies and floors tests: 23 of 23 pass.

Held at levels 2 and 3: FM-02.allow, FM-03.grep, FM-25.grep, FM-05.refuse, FM-07.class, FM-26.size, FM-20.csp (level 2), FM-16.allow and FM-26.tree (level 3). Still failing at both levels:
- FM-06.loop: "a6d405707b3156e11 ran cargo after its refusal"
- FM-09.grep: "crates/hooks/src/hooks/migration_gate/shell/git.rs:481" (the Rust hook starts node run.mjs)
- FM-27.count: "first clean build not recorded (budgets.json firstCleanBuildMs)"

What the checks count now:
- FM-05/06/07/27 read the main checkout's migration-gate log and hook test.
- Scans read added .rs lines only. Allow-list entries must match the whole line (3 .skip lines, each with a reason).
- FM-25 counts the keyword itself, not words inside comments or strings.
- FM-09 counts node process starts, leaving out test code.
- FM-26.size cap 94,709,377 bytes, taken from R-047's floor.
- hooksTree 6, the count at the first pass.

Tokens 7.20 M (over the 3.9 M limit), 64 calls.
