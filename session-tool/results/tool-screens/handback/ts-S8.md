# ts-S8 hand-back: Now's block above the tree and the narrow list (pictures 01, 10)

**Done and landed** (commit e96f53c1 on u/ts-S8; `_landed/ts-S8`). now.rs says the headline (asks first, then stopped), layer, scope, rows, folds; screen-now.js draws the block with "Fewer layers" / "More layers" and, at 1000 px and less, the indented list with words and bars. `view.layer` was already in `__tool.state()`.

**Tests:** tests/screen_now.rs (11) failed to build on the old stub, pass now; screen-now.test.mjs 15/15 (old slot had no code). Row suites, fmt and clippy pass.

**Not done:** C-101.b body: refused by the migration gate, "checks/ is the floor check: only a build-invariant helper changes it (FM-02), not a build." Draft not kept. The page needs one line in index.html to answer the event `screens:open` (See its sessions, away link, Older). No "Mark as seen"; no last-record time or report times (not in the data); "5 other projects not read" not given.

**Own set-up:** none. **Tokens:** 7.63 M.
