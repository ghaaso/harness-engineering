# fp-B5 hand-back
Done: copy C:/rust-work/units/fp-B5 at 1c1c79fe, ready file written (test: checks/run.test.mjs, 11 of 11 pass; `run.mjs --list` exits 0).
FM-01.picture and FM-09.nonode now judge C-001, C-003 and C-004 of the fix group plus the remade C-002 of fp-page.mjs. They no longer read part 2 (#l2, #l3). FM-09.nonode runs both with node off the PATH.
Break-it: the new pure judge `judgeBehaviour` was given a planted fault (step 4 of C-002 wrong). It failed for that reason. It also failed when C-003 was broken and when C-002 did not run. It passed when the old part 2 failed. No check id dropped; edited with Edit.
Not run: the two checks against the build (long page runs).
Open: the comment in behaviour.mjs lines 73-74 is now out of date. It is not my file.
Tokens 1.23 M, calls 23.
