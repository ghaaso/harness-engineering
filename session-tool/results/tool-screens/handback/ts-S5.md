# ts-S5 hand-back: committed, not landed

**Done:** new `reader/src/refusals.rs`, with changes in `transcript.rs`, `convert.rs`, `model.rs`, `hooks.rs`, `snapshot.rs` and `cache.rs` (cache layout 6). The page's data now carries:
- for each session: `cap`, `treeTokens`, `commits` and `checks`
- for the day: `refusals`, `meter` and `tokens24h`

**The cap fact owed to ts-S10:** `SessionSaid.cap`. It is filled only where a brief says "token limit N M" or the session's own words say "N M cap", and the words are quoted. Otherwise it reads not known (source `briefs`).

**Tests:** `tests/screens_spent.rs` has 8 tests. All 8 fail on 2b2b2d87 and all 8 pass now. The tests also run with the hook logs, the app tools, the brief and the store each removed.

**Commit:** 6a037b4b on u/ts-S5. Not landed: the row's suites (reader, picture, glue), clippy and fmt were not run, so there is no ready file.

**Not done:** those suites, then landing.

**Refusals met:** one. The migration gate refused `.skip(` (FM-02) and I rewrote the line.

**Owner's set-up:** none needed. Leftover folders: `C:/rust-work/units/ts-S5-before` and `C:/rust-work/target-ts-S5-before`.

**Tokens:** 18.04 M against a 13.2 M limit, so I stopped.
