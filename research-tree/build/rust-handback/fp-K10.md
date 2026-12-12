# fp-K10 hand-back

Cause found (not the one suspected): the hook tail polled the logs every 100 ms (tail.rs RESCAN_MS), so a line waited
about 50 ms on average. It never waited behind the read; it runs on its own thread. Repair (live.rs, app.rs): known logs
are looked at every 2 ms, the folder re-listed every 100 ms for new logs; spawn_tail takes the folder.

Tests: new `a_hook_line_reaches_the_hub_at_once` (median under 15 ms) fails at a 100 ms poll (median 63 ms), passes at
2 ms. server tests 63+ pass, clippy -D warnings clean. By hand on the fixture, release program: median 7.6 ms to the
/live event (before about 50 to 100). The check C-041 itself was not run.

C-043 not repaired: start is the first read (270 ms warm, 1.9 s cold), in the reader crate, not my files. C-043 stays open
for a reader row. Tokens about 1.0 M.
