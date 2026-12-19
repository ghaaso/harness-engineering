# fp-R9 hand-back (step 8.5): stopped, files outside my row must change

Not done; no ready file. Copy C:/rust-work/units/fp-R9 holds only the u/fp-C3 merge (766ae10c). No source edited.

The fix needs these files outside my row:
- `reader/src/model.rs:254-256`: `start: f64`, `end: Option<f64>` cannot say "not known"; NaN and None both become null, which means "open".
- `picture/src/layout/tree/mod.rs:179,212`, `layout/mod.rs:256`, `logic/jump.rs:40,83`: they keep a session only if `start <= now`. A not-known start is dropped, so H4 is never drawn.
- `tree/mod.rs:722` (History clock) and `cards.rs:744-764` (`draw_times`, "Play back from"): they write a time from `start`.

A sentinel start would pass these checks but be a time made up. The structural repair: these readers take a session's times as `Known`.

Refusals: none. Tokens: 1.39 M (23 calls).

## Part 2

Done: commits 476cafee, 4efa4582 (build merged after fp-P7 and fp-C3 landed). Empty ready file written.
- The reader's `model::Times` is dated (start, end) or not known. A dated session is written as before (the real fixture's output is byte-identical). A not-known one has no start or end, only `times: {"how":"not known"}`.
- The page input reads a null start or end as not known. The glue gives it no state word. The filters keep it. The clock and `draw_times` write no time.
- Outside my row, the type change needed lines in `boxes.rs`, `views.rs`, `calls.rs`, `page.rs`, `tests/fp_boxes.rs`, `tests/common/mod.rs`.

Tests pass: reader, picture lib, fp_times (break-it: 3 of 7 fail), glue, fp_boxes, fp_say. Clippy and fmt clean.

Refusal: "this command may write checks/truth.mjs". Not worked round.

Tokens: 13.00 M (102 calls), over the 5.5 M limit.
