tr-U10 done, committed 901f17b3 on u/tr-U10, ready file written.

Glue (glue/src/lib.rs): hook lines kept by (log, offset), so a line in both snapshot and stream counts once; one failures list with a seen set; a failure stays past MARK_WINDOW until seen; counts() carries `failures` and `scope.line`. Page (front/index.html): push carries log and off, "seen" is called when the failure panel opens, failFacts reads counts().failures, the scope line is shown.

Tests: three new, all failed on the base, all pass. The third failed because its fixture session was not on show (replay minutes are about 8500, not 221); the fixture now picks a session long enough. Suite: fmt, clippy -D warnings, `cargo test --workspace --locked` pass (four owed tests and the stamp test skipped). No refusals; FM-06 not hit.

Not done: Wasm pair rebuild and stamp (tr-U15). Not tested in a running page. Failures and the scope line rest on the hook logs the reader finds; absent logs show nothing.

Tokens: 2.04 M (second builder).
