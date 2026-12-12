# fp-M1: hand-back
Cause: not the reader. On a live read (15:06) the reader records every start: 40 started by sessions (launch line 1 and the app's spawnedFrom, local_ mapped to cliSessionId), 3 by him. Of the 18 top boxes:
- 12 ended over 360 min ago. The glue's state_json (ENDED_FOR) drops them, so starter and status (fp-M2's S1 on these 12) are never passed on.
- 2 have starters from the day before, not on show; cards.rs draws no "started by".
- 2 are first files of joined sessions (fp-M5; glue facts keyed by session id).
- 2 are his.
None of these files is mine: those lines stopped, nothing edited.
Changed: new test reader/tests/fp_starters.rs (record shapes, no text), commit 6398b191. Break-it: spawnedFrom read unmapped makes both tests fail.
Tests: reader lib 94, fp_starters 2, picture lib 165, fp_layers 14 all pass; clippy clean. No check id turned green.
Tokens 10.7 M.
