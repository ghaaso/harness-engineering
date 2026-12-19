# ts-S1 hand-back (2026-12-08)

Done, commit f083a57f on u/ts-S1. SRS: R-001, R-002, R-011, R-092 rewritten; R-056, R-063, R-064 changed; R-095 to R-103 added, each floor with its reasoning (owner: r58-1012). CHECKS 3.J: C-101 to C-116 and C-101.b; C-001, C-002, C-012, C-021, C-060, C-061, C-062 rewritten; C-027 retired. Not confirmed by a level-2 run (no LEVEL2-FAILING.md). Fixture `C:/rust-work/fixtures/20261208-screens` (2.6 GB); oracle `C:/rust-work/oracle/screens-20261208`.

Tests: screens.test.mjs 8 of 8 pass; it could not run before (no oracle). The new checks fail on today's build: C-101 to C-115, "no screen export". Neighbouring tests 33 of 33 pass.

Refused: renewing crates-allow.txt's hash, changed by tr-U2 (classifier). FM-02.hash fails on it; FM-01.oracle fails on main, empty and snapshot. Both were already broken.

Landing: landed 2026-12-08 07:25 UTC (`_landed/ts-S1`; lander exit 0). Tokens 7.95 M of 8 M.
