# l2-fin-close: hand-back
Commits c5d7f84c, 67b1f592: pair regenerated (twice identical); protected.sha256 42 lines, certutil agrees, FM-02.hash holds.
- Accepted list: three ids shown ACCEPTED (r58-0056), not counted.
- C-050: Node 24 needed the test glob and TAP. Held, level 3.
- C-051, FM-01.hooks: today's hooks ran in the main checkout. Held, level 3.
- C-041: lines were added during the first read. Not held, level 1: "to the event median 104 ms, today slowest 7". Cause: crates/server/src/tail.rs polls hook logs every 100 ms.
- FM-14.load: same causes; 55 ms against the new floor 21.
- New C-041 baseline not written: the gate refused baseline.json (wants "owner: rNN-NNNN"). Values: c041-baseline.json in my copy.
- C-004, FM-01.picture, FM-09.nonode: held, level 2. Earlier stop: shoot.mjs reads #err 1.5 s after a reload; the Rust page needs 200 ms.
- Shots: finish-shots/l2-fin-close/.
- Also refused: a shell edit naming the hooks folder.
- About 70 calls; tokens not counted.
