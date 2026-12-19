# fp-M7: NOT done. Stopped at the stop line: 7.5 M after about 40 calls at 160 K each. No edit, no commit, no ready file.
Causes confirmed in the code:
1. Today's rule is in front/index.html line 272, `endedShown`. An ended session stays on show while its record carries `status` (any truth::Known, "not known" included) or `changes`. Without either, it stays for 360 minutes. The reader puts a status on every session (convert.rs 396), so the live page keeps them all. Port: RawSession::read sets `sent` from the session's `status` or `changes`, and glue lib.rs line 582 becomes `sent || m - e < ENDED_FOR`. This is also why fp-M2 found 14 of 18 boxes "not known": state_in_force (lines 676 to 697) gives status and starter only to the sessions state_json kept. It is in my file and has the same single repair.
2. In cards.rs, note_of (line 442) has no case for a recorded starter that is not on show. A box is 240 px, which leaves about 108 px beside the word. The name therefore has to be cut with text::fit, or the box needs another line from size_box (tree/mod.rs, which is fp-M5b's file).
3. C-092: the bundled replay has no firstPage. Its `parent` comes from snapshot.mjs lines 180 to 182 (the launch link, else a title match) and does not say which. If the glue read it, a guess would show as recorded (R-090). The repair belongs in the replay data or in a truth Rule, and neither file is mine.
My copy is clean, and no program is running.

## Finish
NOT done. I stopped at the 3 M stop line: 4.07 M after 61 calls. Nothing is built, tested or committed, and there is no ready file. I merged build (9bac6196) into u/fp-M7. Uncommitted changes in the copy:
1. glue lib.rs: `RawSession.on_record` (a status whose `how` is one of the three kinds, or a `changes` array). state_json keeps an ended session while it holds, else for 360 min.
2. cards.rs: the `StarterNotOnShow` note. It says "started by <name>, not on show" with the name cut by fit, else "starter not on show", else it is dropped (R-008). The fixed words need about 140 px and the room beside the word is 78 to 131 px, so the name never fits a 240 px box. Showing it needs fp-M5b's size_box.
3. Tests: glue/tests/ended_kept.rs and one test in cards.rs.
Left: run them, clippy, fmt, break-it, commit, the ready file.

## Second finish
Done. Committed 5df908f5 in u/fp-M7 (on 9bac6196); empty ready file written. Lane tests: glue ended_kept 2 of 2, glue all 30, picture lib 166; clippy -D warnings clean on glue and picture; rustfmt changed ended_kept.rs only. Break-it: state_json arm reverted, both ended_kept tests fail (status "not known", starter not said); restored, they pass. Glue test command: `cargo test -p glue --locked`. Open: C-092 (replay starters), not this unit's files. Tokens 0.7 M.
