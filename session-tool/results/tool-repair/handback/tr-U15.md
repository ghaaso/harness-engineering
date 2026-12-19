# tr-U15 hand-back
Landed 2fc7787e (u/tr-U15 a38992f6; first try failed the stamp after ts-S0 landed, pair rebuilt on the new head). Suite: fmt, clippy clean; test debug and release 1,117 pass, 4 fail (the four owed).
Level 2: 51 of 119 hold, 68 fail. 24 are not judged: the owner's program holds port 7449, so lane-1 starts exited. Faults of a repair unit: 4, all tr-U10 (C-010, C-015, C-016, C-023: scope chip widens the header, red chip read from counts().failures). Others: before the repairs, missing data, no installer, 16 new ts-S1 checks. Rows in LEVEL2-FAILING.md.
Not met: C-053 788,267 bytes (floor 292,235); second start reads 6.23 GB again (no bytes cut); real-store rest 23 % and 16 % in two windows after the first read (second start 1.1 to 1.6 %). C-041, C-043 not taken (same blocker). C-040 792 ms met.
Owed: those, with owner's program closed.
Program: C:/rust-work/tr-U15-program/session-tool.exe --port 7462 (SESSION_TOOL_LANE=2 while 7461 runs).
Tokens: 5.23 M | context now 106.8 K
