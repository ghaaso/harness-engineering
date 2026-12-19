# fp-K4 hand-back: the counts and statements now come from the statuses

**Cause:** the cut's cause holds. Three faults: the counts used the old rule, the stale limit was 0.25 min shown as "0", and day names came from a 7-day table. Two more: Now used the read's status, and the page's own records (answer, stop) never changed a status.

**Changed:** `counts()` gives working, waits and not known, worked out from the boxes' statuses. `statements()` now includes the counts and the asks. Both are also reachable through `input`. The stale limit is the longest gap between reads, compared in seconds. One status rule for Now and History. Answer and stop change the status; Undo gives it back. Day names cover any day.

**Tests:** glue 23, picture lib 144, fp_say 14, layout_whole and layout_cards: all pass. Clippy is clean, before and after the build merge.

**Open:** C-007, C-090 and C-094 need fp-K5. fp-K5's copy reads `c.waiting`, not the contract's `waits.n`. Header working and waitingTags keep the old rule for the frozen layouts. Not screen-checked. Tokens: 36 M by the transcript count, over the 7.5 M limit.
