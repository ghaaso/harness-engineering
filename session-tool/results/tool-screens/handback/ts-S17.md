# ts-S17 hand-back
Landed (33fe035f): Wasm pair rebuilt, stamp renewed. fmt, clippy clean; tests 1,222 pass, 4 fail (glue fp_waits_counts, stale; reader fp_oracle, fp_convert, fp_starter).
BREAKING: front/index.html line 699 regex `/\/g` is a syntax error (ts-F2); the page script is dead, 23 checks fail on it. My one-character fix was refused (classifier); stopped.
Level 2: 37 of 119 hold, 82 fail. Not judged: 27 (port 7449 held by the owner's program), 5 (no installer), 15 (C-101 to C-115 had no reader data). Figures not met: real-store rest 20.0 % in window 1 after the first read (floor 3 %). Met: C-053 291,467 bytes, second start 0.27 GB, rest 1.2 %, C-040 811 ms.
Not done: screenshots of the screens (page dead; two of the dead page are in ts-S17/shots).
Owed: C-101.b and C-116 bodies; protected.sha256 two lines (gate refused: "only a build-invariant helper changes the floor check"); index.html fix.
Program: C:/rust-work/ts-S17-program/session-tool.exe; open: `SESSION_TOOL_LANE=2 C:/rust-work/ts-S17-program/session-tool.exe --port 7463`
Tokens: 6.4 M
