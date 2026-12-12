# l2-layout-core hand-back

Done: draw list encode/decode (draw.rs), text (tw, fit, wrap, dur, hm, day_name), shapes, part helpers, Bounds::ext, Out::begin_put, header facts, layout_picture entry (mod.rs: `select` picks missing/focus/group from the day and state, so the header does not wait for the tree). Committed 9baac75d on u/l2-layout-core; ready file written (empty).

Tests: `layout_core` 3 of 3 pass (88 layouts' header facts, partIsFile/partHasFile, quietGaps); `--lib layout::` 45 pass. Not re-run on the bare skeleton.

Not done: clippy `-D warnings` shows my one error (collapsible if, mod.rs) and two in others' files (logic/jump.rs, logic/arrows.rs). I fixed mine after the run and could not re-run clippy or the tests: refused. Other sections (wall, lines, cards...) are not wired into layout_picture.

Refusal, word for word: "migration gate (FM-06): FM-06: the last cargo runs left 0, 0, 5 errors, two runs in a row without fewer; stop and report, a restart from the brief with the error added beats more repair."

Tokens: tokens-self.mjs found no transcript for my description; not measured.
