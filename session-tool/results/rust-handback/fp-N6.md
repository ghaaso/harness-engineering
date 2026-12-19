# fp-N6 hand-back
Cause (confirmed): the note was a fixed word "waits inside" (cards.rs) and the header count (layout StatusCounts) was made apart from the boxes. Commit fc69d8ac in C:/rust-work/units/fp-N6; ready file empty.
Changed: cards.rs has one wording (waits_inside_text: "1 waits inside", "3 wait inside") and one box count (waiting_on_box = own word + waits inside). glue/src/lib.rs sums it over the boxes on show at layout and the header says "N sessions wait for you, M not on show" (counts() also gives onShow, notOnShow). Notes are always drawn, so no narrow-width drop (test at 1870, 600, 240).
Tests: glue and picture all pass, clippy -D warnings and fmt clean. New glue/tests/fp_waits_counts.rs (nested waits, one session off show); fails on build (break-it done). Two old assertions of "waits inside" updated.
Live (his sessions, 1870x1050 and 600x900; _shots/ in the copy): before header 13, four notes "waits inside" no number; after "13 ... , 1 not on show", notes 1, 1, 4, 4 plus two "waits for you" boxes = 12 + 1.
Open: layout/mod.rs makes the count's text (not mine); the glue reworks it.
Tokens: build: Rust fp-N6 | calls 54 | tokens 3.75 M | context now 98.0 K
