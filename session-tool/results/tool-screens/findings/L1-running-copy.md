The Now tree draws.

Seen at http://127.0.0.1:7463/ in the browser pane (viewport 1024x768 reported, screenshots 800x600), 2026-12-09 about 04:21. Nothing saved but this file.

Console errors: none (read after 8 s, and again after all screens; "No console logs"). The old "stage is not a size" line did not appear.

Tree boxes:
- First layer (the page said "Layers 2 of 3"): 16 session/hook boxes counted in the tree, plus the "You" node. The screenshot shows boxes with lines between them, a "2 finished sessions" and a "3 reports" group box, and a "Hooks" box.
- After pressing "More layers" once: the page showed "3 of 3" a moment later (the first screenshot straight after the click still read "2 of 3"), and 25 boxes were counted.
- Box with no line above it: the check by position found one box, "orchestrate: session tool repair under the screen" (state "reported", "starter not known"), in both counts. I did not confirm it by eye; the screenshots I took did not show that area.
- The page re-draws on its own every few seconds (live), so element handles went stale between calls and the layout shifted between screenshots.

The five screens:
- While you were away: opens, real facts (reports from "orchestrate-deep: session tool repair, the rest", "analyse: driver UI design", "run: android environment", with times 04:09 to 04:20).
- Refused calls: opens, real facts ("200 refused calls", the read-gate hook with its message, 4 times, sessions and what each did next).
- Tokens: opens, real facts ("1098.2 M tokens in the last 24 hours", per-session bars, e.g. one session 208.2 M of a 110.0 M cap).
- Find: does not open. The control ("Go to a session, a hook or a file") is in the page's tree but has no size on screen at this width (the click was refused as outside the viewport), and Ctrl+K did nothing. It is not shown in the head on the Now page or the other screens.
- Hand over: opens, real facts ("Needs a person" list with ticked boxes: Harness architecture v2 design gaps, Owner app startup UI design, Axon.cat review token waste; "Save as a file" and "Copy as text" buttons).

Token count by tokens-self.mjs: 1.94 M (over the 1.2 M limit, mostly context carried by the two skill reads and re-sent screenshots); I stopped after the five screens.
