# ts-F5 hand-back
Pair and release build made in the copy (not committed), but the page was never opened. On lane 2 the program exited at once: the owner's 20804 holds that lane. The lane-3 rerun was refused by the classifier ("Destructive or Unwanted Actions"); I stopped there. Findings are read from the code; no screenshots, no measurements.
Breaking:
- B1: no line from starter to child when the starter runs on two files. `line_kind` (lines.rs:119) compares file ids; the tree places by session.
- B2: a drag cannot pass the picture's top-left and is stopped by every fixed thing (page.rs:218-245). Canvas growth not measured.
- B3: the old head (Now/History, All sessions/Hooks, Narrower, code chips) still sits beside the new one (index.html:241-248; seen in ts-S20's screenshot).
Rests on his set-up: two-file starters come from the desktop app.
Tokens: about 8.3 M.
