# tr-U12 hand-back: the closing run (clock 02:0x to 03:0x UTC, 8 December)

Landed: Wasm pair rebuilt once, stamp renewed (80bdd7ca, merged 0d4526c7 on `build`).
Suite on the joined head: fmt, clippy -D warnings clean; test debug and release 1,094 pass, 4 fail (the four owed: 3 oracle tests, fp_waits_counts). Stamp test and U2's 20 ms test pass.
Figures (before / now):
- Rest, process CPU: 52.4 % (76 % telemetry) / 0.3 % fixture, 1.0-1.2 % real store (3 x 30 s, 0 bytes read).
- Sessions writing (about 3 KB/s, fixture copy): 68.4 % / 1.0-1.7 %; 1-1.8 MB read per 96 KB appended.
- First read, real store: scope whole in 32 s (cold), 14.5 s (second start), 6.2 GB read both times, so the start cache cut no bytes. Before 9.4-15.2 s for 2.46 GB. C-040: 787 ms against 6,905.
- Steady read, C-053: FAILS, 788,267 bytes for an 847-byte line (floor 292,235). Not repaired.
- Hook line: C-041 FAILS, 7 ms against 3 (before 10 ms); page 20 against 20. C-043 1,399 ms against 1,375.
- Level 2: 72 of 103 hold, 31 fail (was 25): screen, missing oracle, B3 and B4.
Owed: C-053 (b), C-041, start cache, screen checks.
Program: `C:/rust-work/tr-U12-program/session-tool.exe`; open with `C:/rust-work/tr-U12-program/session-tool.exe --port 7461` (installed one closed). Records in `research-tree/build/tool-repair/tr-U12/`.
Tokens 10.95 M, over the 6 M limit.
