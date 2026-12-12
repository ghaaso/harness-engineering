# probe: hand-back (top dfb5b020, 2026-11-30 ~17:33 UTC)

Probe session 3 (local_27bf3c37, CLI 2.1.330) polls the relay server (port 7459) with plug-in relay-probe loaded.

- Test 1, answer while idle: PASS. queued 17:32:03.398, delivered after 278 ms, submit-called, turn.start 28 ms later,
  submit-resolved 26 ms with result `{"text":..., "origin":{"kind":"plugin","name":"relay-probe","asUser":true}}`,
  turn.complete aborted:false. R-025 "an answer arrives as his message": yes, flagged asUser with a plugin origin.
- Test 2, stop: the route works (stop delivered in 247 ms) but the call is wrong: `abort-threw`
  "relay-probe: $.turn.abort takes { turnId } (the id turn.start carried)". The relay unit's mod must keep the last
  turn.start id and call `$.turn.abort({ turnId })`. The long reply had already ended (6.9 s), so "a stop ends the turn"
  is not yet seen. A relayed answer right after the stop started a new turn (19 ms): the session stays answerable.
- Test 3 (answer while a question is open) and test 4 (what the app shows) need his clicks; not run.
Log: C:/rust-work/probe/relay/server-log.jsonl (entries 17:32:03 to 17:32:47 UTC).
- Test 3 tried by a cross-session message at 17:33:55: no `question-open` in the log (the turn ended in 5.5 s with no
  dialog), so the relayed answer at 17:34:41 simply started a new turn. Test 3 stays for his own typed prompt and click.
