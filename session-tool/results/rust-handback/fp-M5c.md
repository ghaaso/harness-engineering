# fp-M5c: hand-back
Cause as fp-M5b traced: the glue dropped firstPage files and keyed facts by the last file, so the tree drew a box per file.
Changed: the glue passes each session's files (Day.session_files) and gives every file the session's facts. Each file is marked with its session (SessionFiles::owners; a file two sessions name joins neither, R-090). Tree::new makes a session one node at its first file on show. Its word is its latest file's; a starter naming any of its files names it. An unjoined file stays its own box.
Tests: fp_join_boxes 7, picture lib 166, all picture and glue suites pass after merging fp-M7; clippy clean. Break-it: 4 of 5 layout tests fail on old code (6 boxes for 3 sessions), 2 do not compile. Commits 68321a5a, cbb4955b.
Open: no live read or page check; rerun at level 2 (fp-F8c).
Tokens 6.1 M.
