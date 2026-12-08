# ts-S21 finish: hand-back

**Landed:** `_landed/ts-S21` (03:51), build at `9d662a94`. My commit is `d3d69776`, on top of the merge of build `aba33a51`.

**Cause:** the code was right and the test was wrong. `find_texts` (`reader/src/convert.rs:1065-1068`, 1097) stamps the find list `Place::Read { at_ms: made }`. That is the time of this start's own read, the same value as `madeMs` (truth `Place::Read`, lib.rs:210). `refusals.rs:712` stamps its read places the same way. The test removed only `madeMs`, so it failed on build without S21 (checked: it failed on the merged head before my change). Now `without_times` (`server/src/live.rs`) also removes read places stamped with exactly that start's time. Every other time is still compared, and `parsed == 0` is unchanged.

**20 ms test:** passed alone (the run took 1.03 s; the test prints no figure). Nothing changed for it.

**Suite:** fmt, reader, server, picture, glue, node and clippy all pass.

**Slip:** by mistake I sent an empty interim hand-back early on.

**Tokens:** 1.15 M.
