# fp-B6 hand-back

Done: commit 40629b06 in the copy, and the ready file is written. C-021 now opens every box on show in the view-0 states (v0 and history), then each box that an opening shows, one level at a time. A baseline state marked `union` is judged against the union of those sets (`judge021`). Every other state is judged as before.

Tests: pages.test.mjs passes 29 of 29. run.mjs --list keeps every check id. Made to fail once (FM-01.breakit): I planted a box that only shows once its parent is opened, in the real "v0 | 1870x1050" entry. The old check fails on it and the new one passes. With that box removed from every state, the new check fails.

Refusals: the hook refused my unneeded `git stash list` (FM-05). I dropped it.

Not done: nothing.

Tokens: 2.21 M, 33 calls. This is over the 1.3 M limit. The first test run hit port 7419, which another check was using.
