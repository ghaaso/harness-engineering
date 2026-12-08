# tr-U14 hand-back: the two floors

Commit 30506e4c on u/tr-U14. Ready file written.

The 788,267 bytes: the added line read twice with its checks (5,007 for the session cache, 5,007 for the asks read), 871 meta files (269,287), and 63 reads of settings.json files (508,966, of which 61 read the same 8,280-byte file). The parts add up to the exact byte count.

C-053: the design's own reads add up to 291,467, which is under the floor of 292,235, so the floor stays. The extra 496,800 bytes come from reading the same settings file again for each session. CHECKS.md names that read as accepted by the owner (r58-1014). The check still fails.

C-041 (a): the floor is now 20 ms, the design line of tr-U2. A 100 ms polling design fails it.

Nothing else moved, and no code under rust/ changed.

Tests: hook-line.test.mjs and rest-read.test.mjs, 38 of 38 with run.test.mjs.

Note: the crates-allow.txt hash was already wrong before this unit.

Tokens: 4.5 M.
