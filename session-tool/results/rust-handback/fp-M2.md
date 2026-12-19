# fp-M2 hand-back (S1, status at Now)

Cause, live read 14:59 (44 sessions): at the read every word was known, but the rules took the app's summary and archive flag as undated (status.rs `latest_only`), so at the minute before the read 35 were not known.

Changed (f81f33f3): such a state holds from its date (archiveSetAtMs, the turn's edge) until a later record ends it; undated stays not known before the read; R-028 kept. Live, minute before the read: 5 not known.

Tests, after merging fp-M1 (57af22c9): lib 96 pass; fp_status_live 11 pass, 7 fail on old code (break-it); clippy clean.

Open: (1) three tests outside my files assert the replaced rule and now fail: fp_status.rs `six_hours_before_the_read_…`, fp_status_changes.rs `one_turn_and_one_archived_…`, `at_three_past_times_…`. (2) Live page still shows 14 of 18 top boxes not known although the server data words all 44: the page misses the reader's facts for them (glue/picture).

Tokens: 11.8 M, 105 calls.

## Finish

Merged build at 11dd46da (fp-M3b, fp-M4, par-windows in); committed 020072a5. The three tests now expect what R-028 gives with dated records (each with a fp1-0023 comment): the archived planted session is finished from its archiveSetAtMs (minute 5), not from the read; at a past time a status resting on the summary or archive flag is wrong only when that fact is dated after the time or undated, and none dated by then is held back. No source file changed. cargo test -p reader --locked: lib 96 and every test file pass; clippy -D warnings clean. Open for other units: the page glue (point 2 above). Tokens: 2.1 M, 39 calls.
