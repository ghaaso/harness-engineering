# tr-FX hand-back (the test data made again)

**Partly restored.** Oracle hashes: 3 of 6 equal (first-page facts.json, first-page run.json, l2-sets.json), 3 differ (main.json, main.snapshot.json, empty.json). Those three rest on session files that grew since 24 Nov; there is no copy. I changed no protected file.

Made: oracle/first-page-20261201T1802Z (copied from the surviving fp-r2-oracle; run.json found by its `made` time), l2-sets.json (same method), oracle/fences (195 cases, record.mjs rebuilt from the writer's transcript), fixtures/20261201T1802Z-fp (remade from today's files; 61 of 64 sessions' facts equal the oracle), 20261124T1708Z, its -empty, and hostile. Helper scripts are in research-tree/build/tool-repair/tr-FX/.

**Suite** (`cargo test --workspace --no-fail-fast`): 1032 pass, 4 fail. 21 of the 25 data-failures now pass, plus fences replay.
Still failing:
- fp_convert `every_session_of_the_first_page_equals_the_oracle_on_the_fixture`, `the_programs_first_page_equals_the_oracle_for_every_session` and fp_starter `every_starter_equals_the_oracle_on_the_fixture`: one starter (1e12e9ae) lacks the app record's agreement. Today's app record differs from 1 Dec's. Needs the original.
- glue `the_header_count_is_the_sum_of_the_boxes...` (fp_waits_counts.rs:102, 2 vs 1): not a data fault; failed before too.

Tokens: 7.62 M (over the 6 M limit), 69 calls.
