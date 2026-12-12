# pv-view-3: hand-back

Done (commit 99d92202): the plan view runs in the page. lib.rs declares it; planview.js loads picture.js; the server serves /plan.json and planview.js. The reader keeps command lines and counts Write and Edit per file (C-085). The Wasm pair is rebuilt (front/wasm, not in my row).

Tests: picture 7 of 7, reader 5 of 5, clippy clean. In the running page (port 7519, the drawing's fixture) C-081 to C-086 pass on the check's walk and on all 7 sessions. Shots: C:/rust-work/pv3-shots/1-group to 5-everything.png.

Not done: the glue test is still 4 of 5. Its data is expected.json, which has no command lines, and it reads one file for 5fad4d6f, which continues in e2d4eef2. Read together, the two files give 0 differences. Fixing this needs glue/tests/planview.rs, which is not in my row. So there is no ready file. The band label overlaps its text at the session level.

Tokens: 8.49 M (limit 5.0 M), 82 calls.
