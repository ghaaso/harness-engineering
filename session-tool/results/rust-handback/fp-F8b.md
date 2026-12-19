# fp-F8b: hand-back
Commits 02dcb360 (pair, protected.sha256 3 lines renewed), e6d59ecd (results, shots). Built into target-l2-gate-3: pair, server, reader AND session-tool.exe (the app embeds the pair; the old exe was stale). targets.json repointed, uncommitted.
Level 2: 77 of 102 hold (fp-F8 79). Level 1: 84 of 105. Runs: runs/fp-F8b-level2.json, fp-F8b-level1.json.
First-page ids, both levels: HELD C-002 C-005 C-015 C-016 C-090 C-093 C-095. FAILED C-001 C-003 C-004 (TypeError reading 'textContent' of null, page driver), C-013, C-021, C-091 (5 px), C-092, C-094. C-024 failed (L2, L1).
Held before, now fail: L1 none; L2 C-001 C-003 C-006 (port 7419 held by par-windows' tool) C-007 C-011 C-012 C-023 C-024 C-041 FM-base.fmt FM-base.test FM-01.breakit.
Closing: pages.test 0/29 (C-062 "port 7419 in use", par-windows); bodies+floors tests exit 0; C-014, C-002, C-005, C-095 held; C-091, C-094, C-024, C-013, C-092 failed (taken from the level-2 run).
Failure lines: runs/*.json (values quoted in full there).
Shots (first two retaken with --repo, wait 12 s; earlier fixture shots were empty): shots/first-page-1870x1050.png (header, You, 14 session boxes in rows, Hooks box; approved shows a tree with connectors, source dots, a waiting box), history-1870x1050.png (timeline with gaps, one column), first-page-600x900.png (two columns, header wraps), history-600x900.png (one column). All differ from the approved tree: boxes show "not known" status, few connectors.
Tokens 5.8 M, 82 calls.
