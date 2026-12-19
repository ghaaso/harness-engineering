# fp-N1: hand-back
Cause: on build the live page (48 sessions, 13 waiting) is right: top boxes MMSA, HERW, PRAC (his), RMTA and FPCA (starters not on show), header 13, box words, "waits inside", lines from him only to his. fp-N0's server ran without --front and served today's JS page. Real fault: a starter not on show or not known shared the note after the word; "waits inside" or the width dropped it.
Changed: cards.rs puts the starter on a tab at the box's top edge, at any width. The dashed line back to him is withdrawn (R-007).
Tests: picture lib 166, fp_waits_starters 6, glue all plus 2 new: pass; clippy, fmt clean. Break-it: old cards.rs fails both starter tests.
Checks (slot 3): C-007, C-094, C-021 fail; C-090 not run (lane 1 only). C-007, C-094: the replay has no firstPage; not my files.
Commit 17425d05; shots C:/rust-work/units/fp-N1/shots. Tokens 15.7 M.
