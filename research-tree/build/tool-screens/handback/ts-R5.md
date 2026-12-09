# ts-R5 hand-back: do boxes move on a refresh? (2026-12-09)

No box moves when no data changed. Nothing was repaired and nothing committed; my copy is clean at 9fdb4e1c.

The measure came from temporary glue tests, now removed. Each case was run at levels 0 and 1, on the replay and on three live reads from :7463:
- The same data laid out twice: 0 px (21 and 30 boxes on the replay; 14 and 24 on the owner's data).
- The same data refreshed after every clock step of up to 15 s, for 1 to 2 minutes: 0 px.
- New reads 30 s and 3 minutes apart (tokens and waits changed): tree boxes 0 px. Only the Hooks block moved, by 4.2 px, because the width of its "read" time and age text changed (wall.rs place_block, which centres the block).

In the JS, a refresh with no change leaves the camera alone and keeps the scroll at the anchored box. The Now block is rewritten only when its text changes.

The likely cause of the shift seen in L1: its own "More layers" click between the screenshots (2 of 3 became 3 of 3).

Tokens 4.08 M, at the limit. No refusals.
