# tr-U11 hand-back

Done in part. C-053 (`checks/rest-read.mjs`, levels 1 and 2): CPU over 30 s at rest (under 3 % of a core) and a steady read. R-043 and R-044 rewritten, R-058 added, CHECKS.md, run.mjs, protected.sha256 for my files. Commit 95cc8428 on u/tr-U11. `rest-read.test.mjs` 10/10 and run.test.mjs pass.

Runs on the fixture:
- The installed 7 December build fails: 14.7 % at rest, and 1,439,681,380 bytes read for an 847-byte line.
- The joined head (b446f74a) passes at rest (0.4 %) but fails the steady read: 71,040,654 bytes. The cause is `reader/src/asks.rs`, which reads the last 2 MB of every session active in the last 48 h on every read (37 sessions, 70.3 MB). That is outside my files, so **no ready file**. It needs a reader unit.

Refusal: a shell redirect beside run.mjs. I ran it without one.

Tokens: 10.74 M, over the 5.5 M limit.
