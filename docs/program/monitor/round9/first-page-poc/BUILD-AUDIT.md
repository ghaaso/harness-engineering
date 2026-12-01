# The first page as built: audit on the live page (fp-F7, 2 Dec 2026, 01:48 to 02:06 local)

What was audited: the build line at f38f71c4 (fp-F8's rebuild: server.exe of 01:43, Wasm pair of 01:43), copied to
`C:/rust-work/units/fp-F7/live/` and served on port 7479 with `--repo` set to his main checkout, so the page read his real
sessions (19 on show, 3 session folders, 13 hook logs). Driven in headless Edge (own profile, port 9479) by
`C:/rust-work/units/fp-F7/audit/cdp.mjs` with real mouse, wheel and key events, `?dry=1` so that nothing opened VS Code.
Nothing was answered or stopped. Skills: ux-audit (SKILL.md, walkthrough-checklist.md, workflow-comprehension.md), then
design-review, each run once. Measured against his words (TOOL-REVIEW-2026-12-01.md, OWNER-WORDS-2026-12-01-EVENING.md),
the approved picture `first-page-v3-approved.png` and the SRS lines changed by fp1-0011.

Verdict (ux-audit): Fail. 12 breaking findings, 19 more listed. Screenshots: `C:/rust-work/units/fp-F7/shots/`; the
manifest of every action with its time: `C:/rust-work/units/fp-F7/audit/manifest.jsonl`.

## Breaking findings

**B1. A sentence on the page says he started two sessions that he did not start.** Seen: a range box over RMTA and FPCA
opens both, with the line "RMTA and FPCA: both started by you · no hook in common now · no part in common". The records
the page itself received say FPCA was started by session 42b26166 (its session file, line 1, and the app's
`spawnedFrom`), and RMTA's starter is not known (not sent to the page). Where: the several-sessions view, 1870 x 1050,
`shots/r01-range-box.png`. Breaks: point 10 and his added words ("it reads as if I started every session ... This is
basically lying"); R-090; R-001 ("never as a line from him").

**B2. The first page is flat: sessions are drawn as if he started them all.** Seen at 02:03: under "You" sit 11 boxes in
two or three rows; lines from You go to MMSA and HER2 only. DCLT, TMBP and ISFT (started by MMSA, recorded), CPFT
(started by DCLT), TTSF and TST3 (started by HER2) and FPB3 (started by FPCA) stand beside their starters as top-level
boxes with no line to them, although the starters are on the same screen. HER2 also says "waits inside" while TTSF, its
waiting child, has its own box beside it. Where: All sessions, both widths, `shots/first-1870.png`,
`shots/j-refresh-1.png`. Breaks: point 2 ("it all looks like that I have spawned all of these independent sessions, and
they aren't linked together"), point 4 (one box per session he started, opened to go in), R-001, the approved picture.

**B3. Status words change on their own every read, and boxes come and go.** Seen: five reads of `/data.json` 25 s apart
with no input: 10 to 15 of 19 sessions alternate between a worked-out status and "not known: no record by then"
(`at_ms` equal to the read's own time); GULF went working, waits for you, working; DCLT and CPFT went quiet to waits for
you. On screen, one refresh with no input (02:03:36) removed 2 boxes, added 2 and moved 9 by up to 1,010 px; the waits
count went from 1 to 5. Two minutes apart, MMSA read "quiet 58 min" then "not known", FPCA and TTSF (both waiting) left
the page. Where: `shots/first-1870.png` against `shots/first-600.png`; `shots/j-refresh-1.png`; manifest runs s12 and
the poll in `audit/d_1.json` to `d_5.json`. Breaks: point 10 (a status shown that the next read withdraws), point 6
(his place jumps), R-092, R-027 (a missing or extra wait fails), R-041 (unchanged things move 0 px), R-071. Suspected:
the status at "now" in the reader's changes or `statuses_at` (fp-R5b, fp-H2a): the read's own time falls before the
last dated change for sessions written during the 4 to 8 s read.

**B4. The header's counts have no basis in what the boxes say.** Seen: "2 working" while one, then three boxes say
working (TST3, TMBP, ISFT); it is counted by the old rule (a stretch or a helper running, `front/index.html` line 275),
not by the status words. "5 sessions wait for you (RMTA, DCLT, CPFT, FPCA, TTSF)" while the line by You says "FPCA, DCLT,
TTSF and 1 more" (4), and RMTA's own box says "not known": RMTA comes from the old waiting list (waiting since 23 h 34
min). Its answer sheet says "RMTA waits for you · 23 h 34 min" and quotes the session's last report sentence, not its
question, with no "worked out" mark and no record under it. Where: `shots/j-refresh-1.png`,
`shots/a01-answer-sheet.png`. Breaks: point 10; R-090 (a statement takes the mark of the weakest fact under it); R-027
as changed ("The page marks the wait as worked out and shows the record under it"); R-073.

**B5. Lines that read as relations that do not exist.** Seen: the dashed "waits" lines back to You run straight through
other boxes: TTSF's through RMTA, CPFT's through FPCA, so RMTA-TTSF and FPCA-CPFT look joined by a dashed line, which
in the approved key means "took over, worked out". In Hooks the hook-call arrow from TTSF runs behind ISFT as a solid
grey line (reads as "started"); at 600 px a line joins FPB3 to TST2. The dashed line also crosses the word "You". Where:
`shots/c02-one-session-none.png`, `shots/first-1870.png`, `shots/j02-jump-result.png`, `shots/first-600-bottom.png`,
`shots/p00-600-scrolled.png`. Breaks: point 10, R-007 as changed ("the dashed line back to him goes"), R-006, the
approved picture.

**B6. A question that is not known is drawn as an empty quotation.** Seen: FPCA, DCLT, TTSF and CPFT show `“”` under
their names. Where: `shots/first-1870.png`, `shots/j-refresh-1.png`. Breaks: point 10, R-090 ("code that uses 'not
known' as a value").

**B7. The box's opening control throws and does nothing.** Seen: a click on HER2's chevron ("Open what it started")
leaves the page as it was and raises "Uncaught TypeError: Cannot read properties of undefined (reading 'split')",
printed in red over the header chips. No other input opens a box into what it started: a click, Tab or wheel goes to
One session, which shows "Helpers of HER2: none started yet" and none of the 7 sessions HER2 started. Where: All
sessions, 1870, `shots/o01-her2-opened.png`, `shots/o02-her2-body-click.png`. Cause, read in the code: the picture's
click handler (`front/index.html` lines 660 to 662) treats every `[data-ev]` as a failure tag `kind|session|hooks` and
splits the third part; the chevron's is `open|f0150aac`. Breaks: point 4, point 8, R-001 ("Opening a box shows what
that session started"), R-094, R-055 (page errors 0).

**B8. The four look-alike buttons are back.** Seen: the header carries the ladder "All sessions | Hooks | One session |
Its files" as one segmented control with "− Wider" and "Narrower to Hooks"; One session and Its files only show "Open a
box to go into a session". Where: `shots/first-1870.png`, `shots/c02-one-session-none.png`. Breaks: point 7 (his words:
"it gives the impression that these would also do something in this page"); R-002 as changed ("one switch (All
sessions, Hooks), one step button that says where it goes, and boxes that open One session and Its files. No control
looks like another that behaves differently"); the approved header.

**B9. Sideways scroll and cut text.** Seen: at 600 x 900 the picture is wider than the pane on first open (scroll width
604 to 668 against 600, opened scrolled 4 to 38 px), so boxes lose their first letters ("nalyse", "rchestrate"); the
header's failure chip is squeezed to 22 px or cut ("Owner report, Win…"); History at 600 likewise (651 against 600,
"RMTA waited for yo"). At every width the step line is cut with an ellipsis ("Audit live screen: ux-audit then
design-revi…"). Where: `shots/first-600.png`, `shots/p00-600-scrolled.png`, `shots/h-600-history.png`,
`shots/first-1870.png`. Breaks: R-009 (sideways scroll 0 px), R-008, his narrow pane.

**B10. History is neither layered nor true.** Seen: History draws every session at once (37 boxes at 1870, 53 at 600),
children beside parents in rows by start time, and HER2's second file as a box of its own (HERW). Day names read "und"
("und 23:37", "und 21:44"). At 600 the times run out of order (23:37, a band 00:15 to 02:23, 21:44, a band 02:27 to
21:44, 23:32). A band says "nothing ran for 19 h 17 min" from 02:27 to 21:44 on 1 Dec; his sessions of that day (his
review about 19:35, the design session from 20:05) were simply not read, and the band states it as fact. Where:
`shots/h-1870-history.png`, `shots/h-600-history.png`. Breaks: point 9 ("layers of abstraction"), point 10, R-028 as
changed ("the same boxes, drawn larger, one level at a time"), R-091, R-029 (the right day name).

**B11. A moved box is not kept and ends under another box.** Seen: MMSA dragged and the page reloaded: MMSA was laid
under ISFT, which hides its name and status (only "…min", "off" and its chevron show); its place on screen moved 213 px.
Dropped near the left edge, the box hangs 90 px off the page and the page scrolls sideways at 1870. Lines did follow the
box during the drag. Where: `shots/d01-after-drag.png`, `shots/d03-after-reload.png`. Breaks: point 5 ("the placement
would be consistent"), R-013 (place kept across a refresh and a restart), R-006, R-008.

**B12. "stale" on the Hooks block with no basis.** Seen: "stale: read 0 min ago, limit 0", with a dashed red border; on
the next read "read 0 min ago" again. A limit of 0 makes every read stale. Where: `shots/first-600-bottom.png`,
`shots/c02-one-session-none.png`. Breaks: point 10.

## The rest

1. Tab onto a box opens it: Tab onto You went to Hooks and the focus fell to the page; Tab onto RMTA opened One
   session. Boxes show no focus ring (outline none). ArrowRight four times on a focused MMSA opened One session instead
   of moving the box. R-013 (a box that has focus moves with the arrow keys); `shots/k00-focus.png`, `k01-arrows.png`,
   `k03-tab-opened.png`.
2. Boxes are large cards (about 300 x 110 to 370 x 155 px) with a tag chip, a step line, helper counts with dots ("8
   helpers finished", "2 helpers") and red failure chips; version 3 removed counts and dots, and his words on version 1:
   "The boxes do not need to be so big ... It's too much information on that page". `first-1870.png`.
3. The header is three rows with a full-width red banner naming nine sessions by tag (HERW, FPBT, TTS2 ...), most not on
   the page; the approved header is one row with the waits count at the right. `first-1870.png`.
4. Waiting is blue, not the approved amber, and blue, green and red compete; R-001 asks for "the one accent colour".
5. No key for recorded, worked out and not known (the approved picture has one); RMTA's unknown starter has no mark,
   only the absence of a line (R-001: "drawn as not known").
6. At 600 px Narrower is a bare chevron with no words and no accessible name (its title still says "click a session");
   Wider is a bare "−". R-002 ("says where it goes"), point 8. `first-600.png`.
7. At Hooks the step button says "Narrower to One session", a step it cannot take (it then says why).
   `c05-narrower-2.png`.
8. "− Wider" at All sessions is drawn grey like a disabled button (contrast 1.9:1) but is live and answers with a notice.
9. The hint "drag a box to open several sessions" contradicts R-013 (a press on a box moves it; the range box starts on
   empty space).
10. Hooks from a scrolled place at 600 keeps his place (0 px, R-093 holds) but nothing on screen changes except the
    pressed button: the hooks lie about 1,000 px below. `p01-600-hooks.png`.
11. "abandoned" for sessions that handed over: FPB2 (7205b3b3) handed over to the next coordinator at 01:33 by the
    build's state file; TTS2 and TTS3 are parts 2 and 3 of TTSF's job. Point 3. Seen on History.
12. History and Now disagree at the same minute (GULF finished on History, quiet or working on Now).
13. "to Hooks" in the Narrower button is 11.67 px, under the 11.9 px floor of R-009.
14. Contrast under 4.5:1: "not known" 3.08, "8 helpers finished" 2.78, "work inside" 3.95, "working" 3.78, the hint
    line 3.08.
15. Layout shift 0.266 on first open (the skill's gate is 0.25): the picture is laid out, then laid out again when the
    live data arrives. LCP 0.3 s.
16. The answer sheet covers the header's view controls while open. `a01-answer-sheet.png`.
17. `favicon.ico` answers 404 and is logged as a console error on every load.
18. Type scale of 11 sizes (13.5 to 19.7 px in the picture, 11.67 to 21 px in the page), radii 6, 10, 11 and 12.
19. One session's helper row shows "+13 earlier" and eight identical "build-invariant · opus" pills: kinds without
    names say little. `k03-tab-opened.png`.

## What works (seen)

The switch to Hooks and back keeps his place at 600 (0 px); every press of Narrower, Wider, One session and Its files
answers with a change or a notice; Jump "tier" reaches the Tier hook; the wheel over MMSA opens it; a range box on
empty space opens RMTA and FPCA; the failure chip opens the panel with what failed, from the transcript; lines follow a
dragged box; a session whose starter is not known gets no line from You; Now and History playback work.

## design-review (once, after ux-audit)

Overall: unpolished and crowded. The squint test picks the red banner first, then the blue waits chip, then the blue
boxes; "You" and the tree come last. Findings, in its terms: hierarchy (B2, rest 3); colour overuse, three accents and
red at full strength (rest 4); component consistency, cards of four heights in one row and pills, tags and chips of
different shapes (rest 2, 18); truncation without a title (B9); contrast (rest 8, 14); responsive quality (B9, rest 6).
Top 3 by visual effect: a one-row header with the switch, one step button and the count; small boxes with the name and
one status word, one accent for waiting; nothing laid over a box, no line through a box.

## How it was run, and what was not

Runs s01 to s14, 01:48 to 02:06 local, 35 screenshots (those cited above were looked at; c03, c04, c06, d00, d02,
h-1870-margin-click, j01, k02, o00, o03, p02, w01 were taken and not looked at). Console: one uncaught TypeError (B7,
also once in the drag run), the favicon 404; no other error or warning. Network: no 5xx. Not run: axe-core (not loaded,
by the brief), the self-critique sub-agent of ux-audit (none in this unit), INP, dark mode, the answer and stop buttons
(they would reach his real sessions). One day of his data, one machine.
