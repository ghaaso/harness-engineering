# fp-M3b: hand-back
Cause confirmed: behaviour.mjs line 45 copied today's tool/src/shoot.mjs over checks/work/src/shoot.mjs before every run. The copy exists only so the shots land in checks/work/shots, and it brought just that one file. That threw away fp-M3's repair.
Changed (commit 64a71320): today's file is copied, unchanged, only when the checks have no driver of their own, and the run starts the checks' own (fp1-0011 cited). No other check id's body changed. tool/ unchanged. protected.sha256: the behaviour.mjs line renewed.
Tests: node --check passes. FM-02.hash holds.
run.mjs --level 2 --only C-001,C-003,C-004,C-024 against the build's server.exe (target-l2-gate-3, port 7497): PASSED 4 of 4 in 197 s. Part 1: 11 of 11. Walks: 10 of 10. Sweeps: 3 of 3. 0 WRONG, 0 page errors. Today's side gives the same counts. work/src/shoot.mjs stayed unchanged.
Not committed: targets.json, the run's work/ outputs, tool/live/snapshot.json (today's server writes it).
Tokens 2.3 M.
