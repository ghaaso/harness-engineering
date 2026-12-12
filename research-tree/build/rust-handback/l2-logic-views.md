l2-logic-views: done, committed 14aa1650 on u/l2-logic-views; ready file written (empty).

Done: views.rs (known, set_level, wider, zoom_in, click, drop_box) and page.rs (wheel with 620 ms lock, drag after 6 px, keys and Esc order, config, after_layout, hint rate limit, replay playFrom inline).
Tests: `cargo test -p picture --lib logic::views::tests` passes (186 oracle cases). The skeleton's empty bodies could not match them (inferred, not re-run).
Clippy: no finding in my two files; the crate still fails -D warnings on others' files (jump.rs unused `Helper`, arrows.rs:152 arithmetic).
Deviations: the test helper `page_from` builds Clock by fields (skeleton Clock::new returns default). Click `t:` in a replay is applied in Page (clock unit not landed); live passes Effect::PlayFrom to the glue. Pointer coordinates are relative to the picture's top left. A scratchpad write was refused by unit-gate U3 ("the helper of unit l2-logic-views writes only in its copy..."); I edited in the copy instead.
Not done: no page/Node checks.
Tokens: 1.74 M (26 calls).
