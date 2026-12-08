# ts-S4 hand-back: every session listed and the find text

**Done:** the 24-hour cut stays for sessions drawn in full. The day's data now fills the contract fields:
- `older`: each top session he started that is not on Now, newest first, with its sessions under it and its starter;
- `olderNotKnown`: the sessions not on Now under no session he started;
- `find`: each session's title, first message cut to 400 characters and last report, each with where it was read.

Starters come from the starter rule over each file plus its app record. The title's line is cached (layout 7). Each file counts as its own session here; files are not joined.

**Tests:** `tests/screens_older.rs`, 4 tests, all fail on cfc5627d and pass now. Two tests were changed: `screens_contract.rs` FILLED and `fp_convert.rs` (strips the three fields). Suites: reader, picture, glue, fmt and clippy all pass.

**Commit:** b0cde0cc on u/ts-S4. Ready file written; landing pending.

**Refusals:** none. **Owner's set-up:** none.

**Tokens:** 10.3 M, over the 9.9 M limit.
