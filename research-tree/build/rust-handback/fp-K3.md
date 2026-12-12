# fp-K3 hand-back (status at the read)

Cause confirmed: `status_at` took the newest record of any session as the read (status.rs 118-122). The audit's reads d_1 and d_4 hold 10 and 13 "not known by then" at the read's own time; d_2, d_3, d_5 none.

Changed (commit 8db25432, u/fp-K3): `status_at` takes the read's time; a time is past only before it. At the read every record read counts, a take-over begun during the read too. `changes()` asks at the read's time, so each list ends on the status now.

Tests: three new ones fail on build (32 of 64 statuses change), pass now. `cargo test -p reader`: all pass. Clippy -D warnings and rustfmt: clean. One test was changed: an archived session is finished from the read, not from another session's record.

Green: B3 (R-092, R-027 at the read). Open: History shows "not known" for summary-based statuses between the last record and the read. No live poll and no page check were run.

Tokens: 8.53 M over 67 calls. The limit was 4.5 M.
