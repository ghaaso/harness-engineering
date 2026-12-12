# fp-K1 hand-back

Cause confirmed: the tree took its parents from `Session.parent`; group.rs said "by you" when there was no parent. Box sizes followed the status (size_card, in tree/mod.rs, not cards.rs).
Changed (commit 9ca30a2b): `parent` removed from the picture's Session. New `boxes::layers` (sessions on show only). Tree shows the box roots of the opened levels through `lay_tree_opened`; box size comes from the name alone. Sentence says each starter as known. Contract for K2, K7 and K8 is at the top of tree/mod.rs. In common/mod.rs, `skip` removed; relation retired from draw.js parity and judged by `TreeLine::Relation`.
Tests: all picture tests, glue tests, fmt and clippy pass. fp_layers fails 5 of 8 on build.
Open: no ready file, because K4 and K5 have not landed. Merge build, rerun, ready. FM-base.fmt is still red from settings.rs (K6). The opened path needs a Config field set in page.rs (K6). Screenshots not taken.
Tokens: 23.9 M, over the 9 M limit.

## Finish
Merged build (with fp-K4, fp-K9, fp-K3, fp-K10) into u/fp-K1 at fc0bf3ae; no conflict, no code change.
Tests in the copy: picture lib 144 of 144, fp_boxes 16 of 16, fp_layers 14 of 14, glue 28 of 28; fmt --check -p picture clean; clippy -p picture --all-targets -D warnings clean.
Ready file C:/rust-work/units/_ready/fp-K1 written, empty.
Open for other units: settings.rs (FM-base.fmt) and page.rs's Config field for the opened path, both fp-K6. No screenshots: fp-K2 and the closing run take them.
Tokens: 0.49 M (limit 3 M).
