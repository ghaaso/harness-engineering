# fp-B7 hand-back

NOT ready: no ready file. The six tests cannot pass unless the checks are weakened. Commit 4e0b3db5 in the copy, which has P2, P3 and P4 merged in.

Done: the loader reads fp-input.json (`rw: []`, `dayNames` pairs) and gives each session the oracle's starter and status. Level 0 is judged against fp-*.json and the other levels against the round8 files. The hooks block has seven SRS-line tests (R-001, R-004, R-008, R-022, R-090). All seven pass. A break-it run with one anchor dropped fails.

Still failing on P2, P3 and P4 code, on both sides:
- Round8 levels 1 to 3: tree positions, grown boxes ("ke…" against the full name), no rails. input.json has no starters, so no lines are drawn.
- Level 0: layers, wraps and five status words, which fp-B3 could not remake.

tracks, files and helpers fail too. lib (121 tests), core and clippy pass. Needed: the oracle remade with the approved picture's rules.

Tokens: 11.23 M of 3.9 M (over), 87 calls.

## Part 2

NOT ready, no ready file: three property checks fail on P-code, and landing them would break build. Commit 09886601 in the copy.

Done: the redrawn tree is retired from parity (tests/RETIRED.md, each class with its SRS line) and judged by nine property checks whose expected values come from the input facts. Everything else keeps draw.js parity up to one move per layout. Passing: files, group, helpers, hooks, tracks, tree, core, lib (121), clippy. Break-it: the starter-line check failed when made to expect no line from him.

P-code faults (not changed):
- First-page pills (fp layout 0, b3a9cfdd, "analyse: finish the Harness Kit syste…") cut the name and show no status word. The old page word picks pill or card (`tree/mod.rs` `select_sessions`, `open:`).
- fp lines: Hooks 32 against today's 30, One session 26 against 21 (R-007 a).

Tokens: 7.08 M of 6.5 M (over), 57 calls.
