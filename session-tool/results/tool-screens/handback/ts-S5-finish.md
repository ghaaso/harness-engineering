# ts-S5 finish: landed

**Landed** on `build` as 4afd394a (merge of u/ts-S5; the lander ran 195 s, no conflict).

**Ran:** fmt, then the row's suites. Picture and glue passed. Reader had 2 failures in `screens_contract`, and clippy had 1 error (type_complexity).

**Repaired** in b64ca397:
- A session whose file gave no message read as zero commits, checks and refusals, counted. That was a guess; they now read as not known, the rule `tree_tokens` already keeps.
- The contract's list of filled fields now names ts-S5's seven fields, as ts-S2 and ts-S3 extended it.
- One type alias, and rustfmt.

**After:** the reader passes (24 test binaries, not stopping at the first failure). Clippy is clean.

**Refusals:** none. **Owner's set-up:** none.

**Tokens:** 2.38 M of 4 M.
