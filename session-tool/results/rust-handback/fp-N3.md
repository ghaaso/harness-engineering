# fp-N3: hand-back (stopped: the cause is outside the reader)

The cause is in the server's hook path, not the reader. The reader is not on that path: the line goes from server tail.rs through spawn_tail (live.rs, 2 ms poll) to the hub and /live. Times from append to event, server.exe built in my copy (target-reader), port 7493, 48 lines each:
- his live sessions: median 6 ms, worst 10 (reads 3.7 to 5.1 s);
- during reads: median 8, worst 12. Outside reads: 7 and 12;
- empty home, no reader work: median 7, worst 10.

C-041 before: event 16 against today's 9; page 34 against 27. Event to page is about 18 ms on both, so the glue is no slower. The whole gap is the event. It "held" on 1 Dec only because that check timed today's tool's first read (168 and 2206 ms).

Nothing changed, committed or in the ready file. kit-unit exits 6 on an empty unit. No after run, because nothing changed.

Tokens 3.3 M.
