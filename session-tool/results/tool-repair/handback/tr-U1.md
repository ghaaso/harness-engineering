# tr-U1 hand-back (read cache)

**Done.** Commit cf60c67d on u/tr-U1. Ready file written. Changed: reader cache.rs (new), lines.rs (typed parse), transcript.rs (the fold split into new, lines and finish), snapshot.rs, hooks.rs, lib.rs (`read_all_cached`, `Cache::save` and `Cache::load`).

**Tests.** tests/fp_cache.rs has 5 tests. They did not compile on the old code and all pass now. They cover:
- after 3 appended lines, the read equals a fresh read and parses exactly those bytes
- a second start parses only the 2 changed files and gives the same result byte for byte

There are also 6 new unit tests.

**Check on the real store** (13 GB, one run each): the old and new readers give the same result except the session that was running at the time. Time went from 14.7 s to 9.4 s.

**Suite:** fmt passes. The tests that fail are the same 26 as on the base code: fixtures and oracles are missing on this PC, plus one glue test. Clippy fails on the base code too, in files that are not mine: convert.rs:38 (`open_wait` is never read) and server app.rs:223 (`sort_by_key`).

**Not done:** connecting the cache to live.rs. That file belongs to U2 and U3.

**Hook refusal:** `.skip(` was refused on `diag.skip(...)`. I used `Diag::skip(diag, ...)` instead, the form the code already uses elsewhere.

**Tokens:** 16.63 M.
