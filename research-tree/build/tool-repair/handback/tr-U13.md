# tr-U13 hand-back: the read cache between starts

**Cause.** I could not reproduce tr-U12's 6.2 GB on the code at 0d4526c7. I ran a real-store test through a linked home, so nothing was written to the store. On the second start the cache cut the bytes read from 5.96 GB to 0.11 GB. Two faults remained:
- The ends of transcripts read for the asks were kept for one run only, so every start parsed them again.
- The cache key was the program file's length and time, so a copy or an install of the same program lost the cache. This is the likely cause of tr-U12's figure, but I have not proven it.

**Done.** Commit 5e87d1f0; ready file written. The asks' entries are now kept in the cache file and through the batches. The key is now a check of the program's bytes.

**Test.** `a_second_start_on_an_unchanged_store_parses_no_transcript_again`: on the base it parsed 2,075 bytes again; now 0, with the same data. Suite: fmt and clippy pass; 1,095 tests pass with the four owed ones skipped.

**Not done.**
- `CLAUDE_CONFIG_DIR`: the store root is worked out in four files. Changing live.rs alone would watch a different folder from the one that is read.
- A second start still takes about 15 s; the time is not spent reading.

**Tokens:** 9.24 M.
