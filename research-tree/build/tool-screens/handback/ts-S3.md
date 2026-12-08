# ts-S3 hand-back: state words and the seen record

**Landed.** Commit ae1e80a7 on u/ts-S3. Lander result: landed, at 10:29 UTC.

**What was built**
- `status.rs` works out the seven words from the records: `word`, `word_facts`, `after_seen`, `mark_session`, `may_fold` and `stretch`. `convert.rs` fills each session's word and the away stretch (R-096).
- `seen.rs` is new in the server. It keeps "Mark as seen" and "Mark all as seen" in `<front>/live/seen.json`. Writes go to a temp file, then a rename that is retried while another program holds the file (FM-23).
- `app.rs` adds `POST /seen`. `/data.json` now applies the marks each time it is served.

**Tests**
- 11 new tests (7 reader, 4 server). They fail on the old code, which has no such functions.
- Two existing tests were changed to accept the new `word` and `stretch` fields.
- Results: fmt passes, reader and server tests pass, clippy passes with no warnings.

**Rests on my reading**
- R-092 says a later message from him ends "new", but picture 04 shows reports as new after his 02:52 message. I followed R-092.
- "Last turn" starts at his last message to that session, so a session's own messages are not counted.

**Tokens:** 9.68 M of 11.6 M.
