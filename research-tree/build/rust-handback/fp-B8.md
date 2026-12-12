# fp-B8 hand-back

NOT ready: no ready file. Commit ae42481b in the copy (P6 merged); fmt clean; clippy not run.

Done: (2) In the drawn output, b's dashed path starts at (400, 290), the foot of the merged stem. No starter line dropped. 5 changed to 4; lib 125 pass. (1) The loader gives the 32 drawn sessions with no state entry their facts. FiveWords and layout_cards pass. Break-it not run.

New failures:
- Hooks view parity: 524 differences. cfg.hookPass names 63 sessions, but draw.js ran on 31, so the wall grows. The input is no longer the one draw.js got. Fix (needs your word): the fp parity check runs on draw.js's state, the property checks on the full facts.
- FewerLines, layouts 22-26: 22-23 lines against 21. Cause not found.

Tokens: 2.91 M of 2.0 M (over), 44 calls.

## Part 2

READY: commit 1482e195 in the copy, empty ready file written. All picture tests (`--tests`) and the 125 lib tests pass; clippy -D warnings clean; fmt done.

(1) The loader now has two forms, `first_page_inputs(FpState)`. `Drawn` is the state draw.js ran on: today's entries with their facts, nothing added. `Facts` also adds every drawn session that has facts. The parity cases, FewerLines, ArrowsLand, OneOpeningAway and ResultsCounted run on `Drawn`. FiveWords, NameWhole, StarterLines, ParentAbove, NoOverlap, NoRails, Waits and the other block lines run on `Facts`. OneNodePerBox runs on both. No check dropped, no expected value changed.

(2) Like with like, FewerLines passes on layouts 22 to 26. No tree-code fault.

(3) Break-it: a planted drawn session with no facts made FiveWords fail (box d8cadfaa, layouts 8, 9, 12 and more). Plant removed.

Tokens: 1.99 M of 2.5 M, 32 calls.
