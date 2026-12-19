# l1-fix-picture-oracle: hand-back

Done. Commit d36b85fd on u/l1-fix-picture-oracle: crates/picture/.gitignore removed, the 12 files of
crates/picture/oracle/expected/ committed. They were written by the unchanged oracle scripts; their sha256 match
C:/rust-work/pic-oracle-sha.txt (sha of the whole list 66397eae...5d06). Total size 5,522,720 bytes (5.5 MB, under 20 MB).

Tests: `node run.mjs --level 1 --only FM-base.test,FM-base.release` exits 0, 2 of 2 hold (416 s; log
C:/rust-work/pic-oracle-run2.log). Before the files existed, the 12 layout tests failed on a fresh copy (l1-gate-2).
The first helper's release failure was the full disk (link.exe exit 1318), not code. No test, oracle script, check,
floor or baseline was changed.

Ready file written (empty). app/src-tauri/front/index.html is left modified by a build and not committed: not this row's.

Not done: nothing. No hook refusals.

Tokens: 0.43 M this helper, 15 calls (plus 0.62 M from the first helper).
