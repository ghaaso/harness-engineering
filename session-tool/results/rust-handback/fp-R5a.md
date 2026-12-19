# fp-R5a hand-back

Done: reader `status.rs` `times` and `status_at` port build.mjs section 4 (five words, named rules, first wins; two times with samples). Before the read: later records, summary or archive flag give not known. Committed 9881e334 in C:/rust-work/units/fp-R5a; ready file written.

Tests: `cargo test -p reader --locked --test fp_status`: 4 pass (times 17 min/203, 50 min/455; 64 of 64 statuses; planted not known; past-time check). Clippy -D warnings clean. The skeleton fails it.

Open: the test reads `FP_ORACLE`, else the frozen `C:/rust-work/oracle/first-page-20261201T1802Z`, not yet made (fp-B1, coordinator). Without it the test fails. It passed on my own run of first-page-oracle.mjs, facts.json sha 30381a39.
Types (FM-06): no read time in StatusFacts, so "past" is worked out from the latest record; one `ask` and `taken_by` per session (fixture has no case needing more). to_fixed_1 sits in status.rs, not js.rs.

Refusals: none. Tokens: 4.35 M, 48 calls.
