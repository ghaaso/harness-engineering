# tr-U15 figures: before (tr-U12) and now

Program: `C:/rust-work/tr-U15-program/session-tool.exe` (release, build 2fc7787e), port 7462, lane 2 copy, real store read only
(12.8 GB, 7,288 files, 489 session files, 80 projects). Timing marker `_measuring` was up and no cargo ran (renamed `_measured-tr-U15`
after). Scripts: `measure-live.mjs`, `measure-write.mjs` (copies of tr-U12's); raw output in `C:/rust-work/tr-U15-live*.json`, `tr-U15-write.json`.

| figure | before (tr-U12) | now | floor | result |
|---|---|---|---|---|
| Rest CPU, fixture, 0 bytes appended | 0.3 % | 0.36 % (109 ms in 30.7 s) | under 3 % of one core (C-053) | met |
| Rest CPU, real store, first start, 3 x 30 s | 1.0 to 1.2 % | 23.4 % (42,025 bytes appended in it), 16.3 % (0 appended, 4.9 s CPU, 4.5 KB read), 1.4 % | under 3 % | not met in windows 1 and 2 (after the first read) |
| Rest CPU, real store, second start, 3 x 30 s | not taken | 1.3 %, 1.6 %, 1.1 % (0 bytes read) | under 3 % | met |
| Sessions writing (about 3 KB/s, fixture copy) | 68.4 % before the repairs; 1.0 to 1.7 % | 2.1 % and 1.1 %; 1.76 MB and 0.98 MB read per 95.7 KB and 94.9 KB appended; append to data event 205 ms and 124 ms | no floor stated | recorded |
| First read, real store, scope whole | 32 s cold; 6.2 GB read (before the repairs 9.4 to 15.2 s, 2.46 GB) | 17.5 s (first data 3.2 s), 6.2 GB read | none stated for the tool; C-040 below | recorded |
| Second start, same program | 14.5 s, 6.2 GB read | 16.9 s (first data 2.8 s), 6.2 GB read | the start cache should cut the bytes (tr-U13) | not met: no bytes cut (6.23 GB both starts) |
| C-040 first read | 787 ms against 6,905 | median 792 ms (780, 798, 787, 808, 792) against today's slowest 7,356 | median of five at most today's slowest | met |
| C-053 steady read | 788,267 bytes for an 847-byte line | 788,267 bytes for an 847-byte line (taken in after 0.2 s) | 292,235 | not met, 788,267 (owed, accepted by him per tr-U14) |
| C-041 hook line, to the event | 7 ms against 3; page 20 against 20 | not taken | median of five at most 20 ms (tr-U14); page at most today's slowest | not taken |
| C-043 start-up | 1,399 ms against 1,375 | not taken | median of five at most today's slowest | not taken |

Why C-041 and C-043 were not taken: both run on lane 1 only, and the owner's program (process 41340, port 7461) holds the one-copy
port 7449 that lane 1 uses; the check's start of the program exits at once. The program was not stopped. A run with the owner's
program closed would take them.

Notes. The first start was not cold: the level 2 run before it had started the same program bytes and read the whole store, so its
first-read time is of a warm file cache; tr-U12's cold 32 s is not comparable. The 23 % and 16 % windows follow the first whole
read; they were not seen after the second start.
