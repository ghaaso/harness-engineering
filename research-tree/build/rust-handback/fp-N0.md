# fp-N0: hand-back
Built program of fp-F8c (target-l2-gate-3 server.exe, --repo harness-engineering, port 7461, headless Edge 9461). No code touched. Counts from the page DOM (#nodes) and /data.json.

| wait (s) | top boxes | "not known" | sessions | by state word | ended >6 h | recorded starter | no starter |
|---|---|---|---|---|---|---|---|
| 15, 30, 60, 120 | 7 nodes (6 drawn) | 0 | 48 | quiet 9, waits for you 13, finished 24, abandoned 2 | 21 | 44 | 4 |
| 240, 300 | same | 0 | 48 | working 1, quiet 8, rest same | 21 | 44 | 4 |

No "ended" or "not known" word exists in the data; "finished" appears twice on the page. Counts were whole at 15 s and unchanged to 300 s. Completeness: only "sessions read N s ago" (footer), no complete flag; data.json has live=true, skipped=4.

Roots (starter "you"; descent by recorded starter): 55c372a1 "ML model setup and pipeline handoff" 15; f0150aac "Harness engineering remaining work" 19; 34bdbece (same name) 1; 3565f29e "Postiz repo and chat" 1. Two chains end at sessions not in the data (e3838c4f 5, 42b26166 7).

Cause: neither (a) nor (b). The full read gives 6 drawn top boxes at 15 s, and the layers do not fold the chain into one box. The decisive count: 6 top boxes, 0 "not known", at 15 s. fp-F8c's READY.txt names "server --repo main checkout, port 7731": its one-box shots came from a different checkout, not this repo.

Shots in C:/rust-work/units/fp-N0/shots/ (READY.txt there):
- first-page-1870x1050.png: 6 boxes, 0 not known, started helpers counted inside boxes (no children drawn), "finished" only as "N helpers finished".
- first-page-600x900.png: same page narrow.
- history-1870x1050.png: timeline with gaps and 24 Nov to now columns.

Tokens: 1.02 M, 26 calls.
