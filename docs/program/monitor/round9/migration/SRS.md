# The session tool's move to Rust: requirements with floors (SRS)

Written 2026-11-24 by helper RSRS (analyse, Opus) from the files named in `briefs/SRS.md`. Structure after ISO/IEC/IEEE
29148: purpose, scope, terms, sources, functional and non-functional requirements, each with how it is verified.
The checks named here are in `CHECKS.md` in this folder. **His words outrank this document.** They are in full in
`round9/FEEDBACK.md`, `FEEDBACK-2.md`, `FEEDBACK-3.md`, `round8/clickable/final/FEEDBACK.md` and `NEXT-ROUND-8.md`
section 1.

## 1. Purpose

This document says what the session tool must still do, and how well, after each level of its move to Rust. It is the
record the migration builders follow and the hook enforces. His words that set it (FEEDBACK-3 (c) and (d)):

> compile all of what we have right now, the information, the important information that we cannot afford to mistake
> and have to retract backwards and have to redo stuff again into a .md file, and make a hook that enforces the
> migration builders, the migration doers, into following those things that we have learned throughout our development.
> So we are determined to end up with the same thing after the migration as we have right now, and possibly have an
> even better product compared to right now.

> it should enforce it to not fall below the benchmarks, but allow it to go as high above and as good as possible as it can.

So every requirement has a **floor**: a measure and the least it must reach. A build passes when it is at or above
every floor. Nothing here asks for today's pixels or today's code. Doing better always passes.

## 2. Scope

**The product.** His own front end to Claude Code: one live picture of his sessions, their hooks, helpers and the files
they touch, from which he watches and operates, and opens the app only when he must (FEEDBACK.md: "instead of the user
going into the sessions, it can just use this tool to monitor what's going on, have an overall picture").

**The three levels** (MIGRATION-BRIEF section 1; each level keeps every floor of the levels before it):
1. **Level 1.** A Rust program with its own window. The approved picture stays as it is inside it. The reader of the
   session files, the store, the file reading for the side panel, the live feed and the installer are in Rust.
2. **Level 2.** The picture's logic (layout, hit testing, animation) in Rust compiled to WebAssembly, drawing the same
   shapes.
3. **Level 3.** The hooks run by one Rust program, only after what the hooks cost per tool call today is measured.
   A fully native picture is decided after level 2; it is not in this document.

**In scope at every level.**
- The plugin is a thin launcher: its files only start the compiled program; the logic is in the program
  (FEEDBACK-3: "give this plugin to someone without actually exposing its internals").
- Live answer and stop reach the real sessions (FEEDBACK-3: "Live answering and stopping. Yeah, we should like build
  that in."). The route an outside program has into the app is found first (open fact F-01).
- One-step install and start, in its own window, on Windows 11.

**Set aside by him, not worked on.**
- **History** (FEEDBACK-3: "let's just ignore the history for now"; FEEDBACK-2: "we'll just wait on that for a bit").
  It is carried over as it is and must not get worse (R-028); it is not redesigned.
- "Open in the app" (FEEDBACK-3: "Opening the app not being connected isn't that big of a deal").
- Starting new sessions and giving new prompts from the tool (goal 8 of NEXT-ROUND-8): not asked for in FEEDBACK-3. What
  exists today (the outbox accepts a `prompt`) must not be lost.
- A dark theme (never asked for; not built today).

## 3. Terms

- **Session**: a Claude Code conversation. **Helper**: a subagent a session starts. **Hook**: a script the harness runs
  on a tool call (tier hook, plan gate, window ceiling and the rest). **Part**: anything a session or helper uses: a hook,
  a file or a group of files, a skill, a script.
- **View**: how deep the picture goes. Four views: All sessions, Hooks, One session (or several), Its files. In the page's
  test interface the view is `state().level` 0 to 3. **Level** in this document means only the migration level 1 to 3.
- **Now** and **History**: the two pages. Now is live; History is the same tree with a clock.
- **Today's tool**: `docs/program/monitor/round9/tool/` as it stands on 2026-11-24 (not committed; the baseline pins it by
  the hashes of its files, CHECKS.md section 2).
- **Today's reader**: `monitor/build/snapshot.mjs`, `tool/live/convert.mjs`, `tool/live/asks.mjs` and the hook-log tail
  and failure words of `tool/server.mjs`: what the page receives from the session files.
- **Replay**: today's tool on the fixed data of Tue 24 Nov (`round8/clickable/shared/data.js`), used by the checks so they
  give the same answer every run. **Fixture**: a frozen copy of session files and hook logs with a fixed "now", kept
  outside the repository, used by the data and speed checks.
- **Floor**: the measure and the least it must reach. **Baseline**: today's value of a floor, measured by
  `checks/run.mjs --baseline` on today's tool and on the fixture, before level 1 starts.
- **Check**: an entry `C-nnn` of CHECKS.md. **A person's check**: done by a person, recorded, not by a script.
- **Stranger test** (NEXT-ROUND-8 section 3): someone who has never seen the tool looks for ten seconds, with no legend,
  and can say what is running now, which parts are at work, what happened since he left, and what broke, in which part,
  and where; and reaches any session or part in one click.

## 4. Sources

`round9/FEEDBACK.md`, `FEEDBACK-2.md`, `FEEDBACK-3.md`, `MIGRATION-BRIEF.md`, `MAPPING.md`; `round8/clickable/final/FEEDBACK.md`;
`NEXT-ROUND-8.md` sections 1 and 3; `round9/tool/NOTES.md`, `tool/data/README.md`, `tool/live/NOTES.md`; `tool/src/shoot.mjs`,
`tool/src/build.mjs`; `tool/server.mjs`, `tool/live/convert.mjs`, `tool/live/asks.mjs`; his memory notes "Glance, not tables",
"Plain wording", "Readable without removing", "Owner prefers visuals", "No procedural creep", "Proof of concept before
build". `tool/src/app.js` was opened only to read the test interface and the click rule.

## 5. How to read a requirement

Each requirement gives: the statement; its source (file, and his words where they set it); the **floor** (measure,
least value, **today** with where it was measured, or "not measured" with the measurement that would give it); the
**check** (`C-nnn` or "by a person"); the **levels** it applies to.

Two rules hold for every floor:
- **"No worse than today" floors** take their number from the baseline (CHECKS.md section 2). Where the notes give a
  value and the baseline on today's tool measures worse, the baseline value is the floor and the difference is reported
  to him; a floor is never set from a guess. Timing floors (and memory) compare the median of five runs of the build with
  the slowest of five runs of today's tool on the same machine; frames are measured in the same run as today's tool.
  owner: r57-0083 (2026-11-24; one run of today's tool against itself differed by up to 57 %).
- **Better passes.** Faster, smaller, fewer overlaps, more facts, more things a click reaches: all pass. Only falling
  under a floor fails.

## 6. Functional requirements

### 6.1 The picture

**R-001 The approved screens.** The tool's screens are the fourteen pictures he approved on 8 December
(`docs/program/session-tool-picture-2026-12-08/shots/01-now.png` to `14-older.png`): Now (01; at 1000 px and less the
indented list of 10, which carries 01's controls and bars), one coordinator and its sessions (02), a waiting question (03),
while you were away (04), one session (05), refused calls (06), tokens (07), find (08), hand over (09), stopping a session
(11), Now by layers (12, 13) and older sessions (14). A session is named by its own title with the kind of job taken off the
front, never by a code. Every statement a screen makes carries how it is known (R-090), drawn as the pictures draw it. The
four views of the earlier picture stay reachable (R-002). Each screen reads Claude Code's own session files the way Claude
Code places them for any user; what only the desktop app or his harness gives is drawn as not known where it is absent (R-103).
- Source: his "Yes, these" to "Are these the screens you want built?" (OWNER-WORDS-2026-12-08.md); his words on the eleven
  pictures in the same file; "it should be able to correctly see and fetch correct and complete information and tools from
  anyones claude code, as a feature of the tool". The earlier picture (FEEDBACK.md; fp1-0011) is the record of what came before.
  owner: r58-1012
- Floor: on the screens fixture (`C:/rust-work/fixtures/20261208-screens`: the session files and hook logs as they stood at
  the reading of 8 December 02:58:38 local), each screen makes every statement the screens oracle expects of it, with its
  mark (C-101 to C-114; the oracle is the picture session's `facts.json`, 237 statements made by its own scripts on the real
  files, FM-01); what needs him is in view on Now (C-101.b); the stranger test passes. Reasoning: the pictures are what he
  approved and their statements are what he judged; a floor from the old tool would judge a screen he replaced (r58-1014).
  Today: no screen exists; the oracle run on today's build fails C-101 to C-115 (no `screen` export).
- Where the picture's reading differs from what the reader reads on the same files (TOOL-SCREENS-STATE.md, "What cannot be
  built as drawn", point 9), the floor is the statement's words and mark, never the picture's number: (1) counts from the
  picture's read of the head and tail of each file ("2 of 28 you started", "78 more sessions ... not known", "26, newest record
  first", "8 sessions under it, 3 layers", "the 5 closest of 229 sessions") are judged with any number; (2) "5 other projects
  not read": the reader reads every project (step 1, U3), so the screen states its scope instead; (3) refusal counts from the
  hook logs alone: the reader also reads refusals from the transcripts, so its count is at least the picture's; (4) token sums
  are the installed tool's per-file counts: the reader counts once per message id (ts-S5), so the sums are judged with any
  number and their values by ts-S5's tests; (5) the app's records were copied after the reading (they keep only their latest
  state), so an "archived" or "finished" read from them may be later than the reading; (6) screen 03 is the question as it
  stood at 19:22:40 local: judged on the same fixture with "now" at 2026-12-07T14:22:40Z, the reader leaving out later lines.
- Check: C-101 to C-114, C-101.b, C-060 (rewritten), C-061 (beside the fourteen pictures). Levels 1, 2 (C-101 to C-114 at 2).

**R-002 Now by layers; the four views still reached.** On Now the wheel and the step control change the layer of the tree
(layer 1 of N to N of N; `-` and `+` the same), never the view. The four views of the earlier picture (All sessions, Hooks,
One session or several, Its files) stay reachable from a session's page and by keys. No control looks like another that
behaves differently.
- Source: his words of 8 December ("if there are multiple layers, even more layers, we could the rest would be hidden and we
  could go into them by zooming out basically ... from with the mouse itself"); his "Yes, these" to pictures 12 and 13;
  TOOL-SCREENS-STATE.md "What cannot be built as drawn", point 6. Before: FEEDBACK.md ("we need to keep it clean").
  owner: r58-1012
- Floor: (a) on Now a wheel turn out and in, and the step control, go from layer 1 to N and back one layer a step, and the
  view stays Now (C-113, C-001 steps 9 to 11 and C-012 (b) to (d) as rewritten); (b) each of the four views is reached from a
  session's page and by keys (C-002 as rewritten). Reasoning: his words put the wheel on the layers; the four views are kept
  so nothing that could be reached is lost (R-070). Today: (b) measured on the old page; (a) not measured (no screen exists).
- Check: C-002 (rewritten), C-005, C-017, C-113. Levels 1, 2.

**R-003 Wider and narrower, smoothly.** Going between views moves smoothly, with no jump and no stall.
- Source: FEEDBACK.md: "the user should have the option to expand their view more broader or narrow it down as well.
  Some smooth mechanism for that as well." NEXT-ROUND-8 (i): "the visual updating of this panel itself is laggy. It's
  not smooth."
- Floor: the frame floor of R-040 holds while the view changes. Today: measured, 546 frames through four changes of
  view at 10x, slowest 16.8 ms, none over 34 ms (tool/NOTES.md "Checked").
- Check: C-006, C-011. Levels 1, 2.

**R-004 Live arrows.** When a session calls a hook, an arrow goes from the session to that hook; the hook shows the
result (let through, refused, failed, not switched on) with a short label ("BR2 refused"), then fades. No call is lost:
a call is either flown or counted on its hook.
- Source: FEEDBACK.md: "if BR2 calls a hook, uh, it should then the app should show it arrow going to the respective
  hook, and it being satisfied or not, and that showing the result."
- Floor: (a) the replay's call BR2 to the Tier hook, refused, at 03:27 shows an arrow and a label naming BR2 and the
  refusal; (b) the calls carried by arrows plus the calls folded into counts equal the hook calls of the shown sessions.
  Today: (a) measured, shots `arrow-1-leaving` to `arrow-3-result` (main group); (b) not measured; measurement: C-026 on
  today's tool.
- Check: C-017, C-026. Levels 1, 2.

**R-005 Never crowded.** At most as many arrows in the air at once as sessions called a hook within the busiest minute
of the data; the same call repeated joins as a count; the rest fold into "+n" on the hook.
- Source: FEEDBACK.md: "we don't want it to get too congested and have too much shit at the same time."
- Floor: arrows in the air at any moment ≤ that number (fewer passes, if R-004 (b) holds). Today: measured, the number
  is 4 on the replay and 9 live on 24 Nov (tool/NOTES.md "Stage 1 in short").
- Check: C-025. Levels 1, 2.

**R-006 Labels never cover anything.** A result label never lies over another label, a hook, a session, the "Hooks"
heading or the captions under the hooks. A label with no clear place goes into the hook's count.
- Source: FEEDBACK.md "it has to be organized and structured in a way that it's easier to read"; tool/NOTES.md "Three
  fixes", 3.
- Floor: 0 overlaps across the walk of C-003. Today: measured, about 1,980 label sightings, up to 7 at once, 0 overlaps,
  in All sessions, Hooks, one session, four sessions and History, panel closed and open (tool/NOTES.md "Three fixes",
  Checked; `shoot.mjs` group `fix`, part 3).
- Check: C-003. Levels 1, 2.

**R-007 No mesh of lines.** Lines are drawn only for "started" (recorded), for "took over" (worked out, dashed), for a failure, and for the picked
file's links. The rest of R-007 stays: a picked file gets at most as many link lines as fit in the gaps, each on its own
track, crossing no file and no other line; every other linked file is outlined and says how it is linked. (A waiting box
shows its accent; the dashed line back to him goes.)
- Source: NEXT-ROUND-8 goal 12 ("no mesh of lines"); MAPPING.md ("full wiring is the mesh of lines"); tool/NOTES.md
  "Two fixes", 1.;
  his approve of 2026-12-01 on FIRST-PAGE-ORCH.md (b) ("Yes, all 16"); his review TOOL-REVIEW-2026-12-01.md (point 10,
  truth, outranks the rest) and OWNER-WORDS-2026-12-01-EVENING.md.
  owner: fp1-0011
- Floor: (a) lines on the picture ≤ today's count at the same moment and view; (b) link lines cross 0 files and 0 other
  lines. Today: (a) not measured; measurement: C-028 baseline. (b) not measured by a check; held by the layout rule
  (tool/NOTES.md "Two fixes", 1); measurement: C-018.
- Check: C-018, C-028. Levels 1, 2.

**R-008 Nothing dropped.** Every session, hook, helper and part the data has at a given minute is either on the picture or one opening away. It is
drawn, wrapped to another row, folded into a count, or folded into a box that says in words that work or a wait is
inside. Readability comes from layout, never from leaving things out.
- Source: his note "Readable without removing": "DONOT reduce the complexity and miss things"; "Quiet is allowed, gone
  is not. Keep an inventory and check the rebuilt page against it.";
  his approve of 2026-12-01 on FIRST-PAGE-ORCH.md (b) ("Yes, all 16"); his review TOOL-REVIEW-2026-12-01.md (point 10,
  truth, outranks the rest) and OWNER-WORDS-2026-12-01-EVENING.md.
  owner: fp1-0011
- Floor: the union of what is drawn over every box opened one level at a time ⊇ today's set at the same moment and
  window size. Today: not measured as a set; measurement: C-021 baseline, remade with the union-over-levels rule
  (FIRST-PAGE-ORCH.md (b), baselines 1).
- Check: C-021. Levels 1, 2.

**R-009 Fits any window.** The picture is never drawn smaller than 0.95 of full size. When it would be, rows of boxes wrap under their parent,
keeping the tree's shape with no rails, and what is left over scrolls downward. There is no sideways scroll. At 800 x
600 and at 600 px wide, "You", the first box that waits for him and the count of waits can be reached. Smallest text ≥
11.9 px.
- Source: tool/NOTES.md section 1; his note "Readable without removing" (readable at about 1870 px).;
  his approve of 2026-12-01 on FIRST-PAGE-ORCH.md (b) ("Yes, all 16"); his review TOOL-REVIEW-2026-12-01.md (point 10,
  truth, outranks the rest) and OWNER-WORDS-2026-12-01-EVENING.md.
  owner: fp1-0011
- Floor: scale ≥ 0.95 in every view at 1870 x 1050 and 800 x 600, panel closed and open; smallest drawn text ≥ 11.9 px
  owner: r57-0083 (was 12 px; today measures 11.9 px);
  sideways scroll 0 px. Today: measured, scale 1.0 in every view at 800 x 600, no sideways scroll in the 16 narrow
  layouts (tool/NOTES.md section 1); beside the panel at 1870 the picture is 1,233 px wide with no sideways scroll
  (tool/NOTES.md "Five changes", Checked). Smallest text: measured 11.9 px at scale 0.952 (C-022 on today's tool, 2026-11-24).
  owner: r57-0083
  The live Now page is no taller than today's on the same data (his note "Glance, not tables" asks for one screen; today:
  measured 1,572 px tall at 1870 on the live data of 17:53, tool/NOTES.md "Two fixes", 2).
- Check: C-015, C-016, C-022, C-023, C-027, C-094. Levels 1, 2.

**R-010 Every layout runs clean.** Across the fixed set of layouts (four moments, Now and History, wide and narrow,
every view, and several-sessions views wide, beside the panel and narrow) no layout throws, none has a missing number,
none is wider than its window.
- Source: tool/NOTES.md "Three fixes", Checked (`node src/build.mjs`).
- Floor: 88 of 88 clean. Today: measured, 88 of 88 (tool/NOTES.md "Three fixes", Checked).
- Check: C-020. Levels 1, 2 (at level 2 the same 88 configurations run through the Rust layout).

### 6.2 Moving between views

**R-011 The wheel goes where the cursor is, off Now.** With a session's page open (views 2 and 3), a wheel turn in opens the
session under the cursor or within the gap the layout leaves between two cards. A remembered session is never used. On or
near the open session, its files; on or near another, that one; far from all, it stays and says how to point. On Now the
wheel changes the layer (R-002); it never opens a session or Hooks. The `+` key follows the cursor the same way off Now.
- Source: FEEDBACK-2.md: "it should only open RFBP when I'm in a considerably like close range of my cursor on it, not
  just randomly". His words of 8 December and "Yes, these" (the wheel on Now changes layers).
  owner: r58-1012
- Floor: steps 1 to 8 of C-001 (a session open) and C-012 (a) give the wanted view; on Now, C-001's steps 9 to 11 and C-012
  (b) to (d) as rewritten give a change of layer and no change of view. Today: 11 of 11 on the old page (fix group, part 1);
  the rewritten steps not measured (no screen exists). Reasoning: off Now his earlier rule stands; on Now his new words.
- Check: C-001, C-012 (both rewritten). Levels 1, 2.

**R-012 Between two sessions: both.** A wheel turn between two sessions that lie on opposite sides of the cursor, both
close, opens both, each expanded, with one line that says how they relate.
- Source: FEEDBACK-2.md: "if I'm zooming in the middle of two sessions, so it should open up the page where it involves
  both the sessions, their relation, and their narrow down view of those two".
- Floor: the wheel between HAP and UX on the replay at 03:29 opens HAP and UX together with a relation line. Today:
  measured (side group; tool/NOTES.md "Five changes", 4; shot `wheel-2-between-two`, looked at).
- Check: C-012. Levels 1, 2.

**R-013 A dragged box chooses a range.** Pressing on empty space and dragging draws the range box, as today: it names what it covers while it is dragged and
outlines it; on release, two or more sessions open together, one opens alone, none says so; a box over hooks only takes
the sessions marked on those hooks now. Pressing on a box moves the box: its lines follow, the tree's structure does not
change, and its place is kept across a refresh, a change of view and a restart. A box that has focus moves with the
arrow keys.
- Source: FEEDBACK-2.md: "I click on one left corner, I drag it to a certain block of session, define a range of the
  range of sessions or the range of stuff that I want to see expanded on, and see the relations".;
  his approve of 2026-12-01 on FIRST-PAGE-ORCH.md (b) ("Yes, all 16"); his review TOOL-REVIEW-2026-12-01.md (point 10,
  truth, outranks the rest) and OWNER-WORDS-2026-12-01-EVENING.md.
  owner: fp1-0011
- Floor: the box from BR1 to past UX at 03:29 names and opens the four sessions BR1, HAP, UX, BR2; a box on empty space
  says it holds none. Today: measured (side group; tool/NOTES.md "Five changes", 5). A box over hooks only and over very
  many sessions: not measured (tool/NOTES.md "Not done"); measurement: C-013 parts c and d.
- Check: C-013 (its press starts on empty space), C-014, C-092, C-095. Levels 1, 2.

**R-014 Several sessions in one view.** The several-sessions view is the one-session view grown: the chosen sessions as
cards in the same tree (lines say who started whom), the hooks once with the sessions' tags, one line on how they relate,
each session's helpers in its own row, shared parts drawn once and outlined first. A click on one card narrows to it.
- Source: FEEDBACK-2.md readings 6 and 7 and the words quoted under R-012 and R-013.
- Floor: the view opens with every chosen session and a relation line; a click on a card gives that one session.
  Today: measured (side group; build: 24 several-sessions layouts clean).
- Check: C-013, C-020. Levels 1, 2.

**R-015 A step button never picks a session for him.** No control picks a session for him. One session and Its files open from a box. "Narrower to Hooks" goes to Hooks; where
a step cannot be taken, the page says why. Leaving for All sessions or Hooks forgets the open session; a start with view
2 and no session named opens Hooks.
- Source: FEEDBACK-2.md (misrouting, quoted under R-011); tool/NOTES.md "Three fixes", 2.;
  his approve of 2026-12-01 on FIRST-PAGE-ORCH.md (b) ("Yes, all 16"); his review TOOL-REVIEW-2026-12-01.md (point 10,
  truth, outranks the rest) and OWNER-WORDS-2026-12-01-EVENING.md.
  owner: fp1-0011
- Floor: the 12 steps of C-002 all give the wanted view. Today: measured, 12 of 12 (fix group, part 2).
- Check: C-002 (remade with the new controls), C-093. Levels 1, 2.

**R-016 Jump by name.** `/` opens a box; typing a session, a hook or a file and Enter goes there.
- Source: tool/NOTES.md section 4.
- Floor: "tier" and "board" each reach their target as on today's tool. Today: measured by script (checks group;
  tool/NOTES.md "Checked").
- Check: C-019. Levels 1, 2.

### 6.3 The side panel, files and links

**R-017 One side panel, one file by default.** A click on a hook or a part, a double-click on a file, opens it at the
side, inside the tool. A new click switches the panel. "Keep" holds a pane and the next opens beside it, stacked. Esc
closes the pane that is not kept.
- Source: FEEDBACK-2.md: "Why aren't we just opening in the tool? That would be much better, like a side panel to view
  one file that you've clicked on, and an option to open multiple, but by default, you're not, it doesn't open multiple
  by default. It just switches between the files you click on one window at the side."
- Floor: one pane by default; a click switches it (still one pane); Keep gives two; at 1870 x 1050 at least 4 panes fit
  side by side. Today: measured, the steps as written and 4 panes at about 230 px each (tool/NOTES.md "Five changes", 2).
- Check: C-008, C-009, C-005. Levels 1, 2.

**R-018 What the panel shows.** Markdown as text with its headings; anything else as code with line numbers; a folder
as its list of names. A file up to 300 KB is shown in full; a longer one is shown up to at least that and says it is cut.
- Source: tool/NOTES.md "Five changes", 2.
- Floor: as stated (yes or no for each kind; ≥ 300,000 bytes shown). Today: measured for a markdown file (shot
  `panel-file`, looked at) and the 300 KB limit in `server.mjs`; code with line numbers seen in `panel-hook` (taken, not
  looked at).
- Check: C-008 part d. Levels 1, 2.

**R-019 The Files view.** Each file says reads, writes or both, with a pencil on a written file and on its folder. A
click on a file draws its links (solid: it names that file; dashed: that file names it), outlines the other linked files
with how they are linked, and folds the linked files the session has not used into one chip with their count. A click on
a linked file moves to it; a double-click opens it. The limits of the measurement are written under the files.
- Source: FEEDBACK.md: "what file is being impacted by this specific section, where is it writing it all down, uh, what
  how are these files connected, if they have uh, what do the clickable links type shit, if one file goes to the other".
- Floor: every linked file of the picked file is accounted for (a line, an outline, or the fold count). Today: measured,
  Briefs in BR1: 33 linked, 4 with lines, 12 outlined, 17 folded (tool/NOTES.md "Two fixes", 1).
- Check: C-018. Levels 1, 2.

**R-020 Reading files is safe.** The panel reads only inside the repository, by the file's real path (a link cannot lead
out), never `.git` or env files, and only for the tool's own window: a request from another site or host name is refused.
- Source: tool/NOTES.md "Five changes", 2.
- Floor: a path with `..`, a `C:/Windows` path, `.git/config`, an `.env` file and a request from another site: 5 of 5
  refused. Today: measured for the first four kinds of request, by hand (tool/NOTES.md "Five changes", 2: "a path with
  `..`, a `C:/Windows` path, `.git/config` and a request from another site are all refused"); the `.env` case is in the code,
  not tested.
- Check: C-046. Levels 1, 2, 3.

**R-021 VS Code from the panel.** A button in the pane opens the file at its line in VS Code, without a shell (a path can
never run a command).
- Source: FEEDBACK-3.md: "opening a file in VS Code should be recommended. But since it already opens inside the app in
  the side panel, I guess that won't be as necessary as well. As long as it works well".
- Floor: the file opens at its line (yes); a path with `&`, `|` or `;` starts nothing else (yes). Today: not measured,
  never fired in a test (tool/NOTES.md section 4); today's server starts `code -g` through a shell and refuses only some
  characters; measurement: C-046 part f and C-064.
- Check: C-046, C-064. Levels 1, 2.

### 6.4 Failures

**R-022 What broke is seen in place.** A session a hook failed on shows it on the picture (a red mark on the session and
its tag on the hook's "failed" row), not only as words; on History it keeps a red outline.
- Source: NEXT-ROUND-8 (i): "I'm seeing that the work part has written hook failed to context when what hooker is being
  talked about, what is failed"; goal 5 "What broke, as a picture".
- Floor: every failure event of the shown sessions has a mark on its session and a tag on its hook (yes). Today: seen in
  the shots (`panel-failure`, `history-day`); not counted; measurement: C-021 (failure marks are part of the set drawn).
- Check: C-021, C-060. Levels 1, 2.

**R-023 A failure tag opens what failed.** A click on a failure tag under a session, on a session's tag in a hook's
failed, failed earlier or refused row, or on the red chip in the header opens the side panel with the hook and its file,
the session, when and how many times so far, and what it failed on: the error the app recorded from that hook in the
session's transcript, the hook's own log line for a refusal, the window numbers for a window past its line.
- Source: FEEDBACK-2.md: "when I click on owner report, nothing really happens. The tag of owner report under a session
  that owner report field, etc. Nothing really happens."
- Floor: the three clicks open the panel and "what it failed on" is not empty; the failure words equal today's for every
  (session, hook, result) of the fixture (more items pass). Today: measured on the replay, UX's owner report shows "Your
  last message goes to the owner and shows file paths (...)" (tool/NOTES.md "Five changes", 1; shot `panel-failure`,
  looked at).
- Check: C-010, C-032. Levels 1, 2.

### 6.5 Operating

**R-024 Answer and stop in place.** The chip "<session> waits for you, Answer" or the Answer button opens the session's
report in full with a box and quick answers (Go on, Hold on, Show me first); Ctrl+Enter answers. Stop asks in place, then
a notice with Undo for 8 seconds.
- Source: NEXT-ROUND-8 (k): "we can like just give the prompts, get out of there, and operate everything on the tool
  itself"; goal 8.
- Floor: an answer lowers the waiting count by one; a stop lowers the working count by one and offers Undo; Undo puts it
  back. Today: measured on the replay, waiting 1 to 0, working 3 to 2, Undo back to 3 (ops group; tool/NOTES.md "Checked").
- Check: C-007. Levels 1, 2.

**R-025 Answer and stop reach the real session.** An answer given in the tool arrives in that session as his message; a
stop ends that session's turn.
- Source: FEEDBACK-3.md: "Live answering and stopping. Yeah, we should like build that in."
- Floor: answer arrives (yes); stop takes effect (yes); the delay is recorded. Today: no. Answers and stops are written
  to `live/outbox.jsonl` and nothing reads that file (tool/NOTES.md section 4; tool/live/NOTES.md). Delay: not measured;
  measurement: C-063 once the route is known (open fact F-01). If no route exists, this requirement stays open and is
  reported to him as not met; it is not dropped silently.
- Check: C-063. Level 1 (and kept at 2, 3).

**R-026 The tool says what is real.** An action that cannot reach its target says so where it was taken; the replay is
marked as the replay.
- Source: tool/NOTES.md section 4 "What is real and what is not".
- Floor: yes. Today: yes, the notice says nothing carries the answer into the app (tool/NOTES.md section 4).
- Check: C-007 part d, C-061. Levels 1, 2.

**R-027 Who waits for him is right.** A session waits for him only when a record shows it asked him: its closing report carries an ask, or the app's summary
of its last turn is blocked with a step for him. In either case no message from him came after it and nobody took the
job over. The page marks the wait as worked out and shows the record under it.
- Source: tool/NOTES.md "Two fixes", 2 (ten false waits made the live Now page about 3,400 px tall); his note "Glance,
  not tables" ("a glance must say where it is heading and what is wrong").;
  his approve of 2026-12-01 on FIRST-PAGE-ORCH.md (b) ("Yes, all 16"); his review TOOL-REVIEW-2026-12-01.md (point 10,
  truth, outranks the rest) and OWNER-WORDS-2026-12-01-EVENING.md.
  owner: fp1-0011
- Floor: on the fixture, the set of waits equals the first-page oracle's set (checks/first-page-oracle.mjs); an extra
  wait fails, a missing one fails. Today: the oracle's set is measured by that script on the fixture it names;
  today's tool's own set (1 wait on the read of 17:41, 2 live at 17:53, tool/NOTES.md "Two fixes", 2) follows
  the old rule.
- Check: C-031. Levels 1, 2.

### 6.6 Pages and time

**R-028 Now and History.** History is the same layered tree as Now, with a clock: the same boxes, drawn larger, one level at a time. The status at
a past time comes only from records dated by then; otherwise it is not known. Today's History checks stay: the clock in
the margin, his absences, quiet stretches of 30 minutes or more folded into one band with their length and who waited,
failures kept in place, and playback from a clicked time. (His point 9 is later than FEEDBACK-3's "ignore the history
for now".)
- Source: NEXT-ROUND-8 (l): "separate pages on it for like viewing the past history and viewing the current state";
  FEEDBACK-3.md: "let's just ignore the history for now"; FEEDBACK-2.md: "The history is understandable as well ...
  we'll just wait on that".;
  his approve of 2026-12-01 on FIRST-PAGE-ORCH.md (b) ("Yes, all 16"); his review TOOL-REVIEW-2026-12-01.md (point 10,
  truth, outranks the rest) and OWNER-WORDS-2026-12-01-EVENING.md.
  owner: fp1-0011
- Floor: History keeps every check of today: a click in the margin plays back from that time, Now returns to its own
  time, History's labels have 0 overlaps, History's frames meet R-040. Today: measured (checks group: margin plays from
  10:33, Now returns to 03:29; fix group: History walks 0 overlaps; frames 329 at 60x, slowest 16.8 ms).
- Check: C-005, C-003, C-006, C-090 (status at a past time). Levels 1, 2.

**R-029 Any day works.** The tool works on any date, across midnight, and on a day with no session.
- Source: tool/live/NOTES.md ("`D.dayName` in `data.js` knows only 18 to 24 Nov; from Wed 25 Nov the page's own copy must
  extend it"); tool/NOTES.md "Not done" (a run across midnight and a day with no session are untested).
- Floor: on fixtures dated after 24 Nov, across midnight and with no session: 0 page errors and the right day name
  (yes). Today: no; known to break from 25 Nov; untested otherwise.
- Check: C-034. Levels 1, 2.

**R-030 The tool can be driven by the checks.** It has a replay mode on fixed data, start states (time, paused, view,
open session, page, picked file, "dry": a double-click only says what it would open), and the test interface the checks
use today (`window.__tool`: `set`, `state`, `perf`, `aim`, `schedule`, `push`). If the drawing leaves the page's elements
(level 2 on a canvas), the interface also gives the boxes of sessions, hooks and labels as drawn.
- Source: `tool/src/shoot.mjs` (every behaviour check depends on these); tool/NOTES.md (states for looking).
- Floor: every check of CHECKS.md runs against the build (yes). Today: yes for the page (shoot.mjs runs).
- Check: C-024 (and every page check). Levels 1, 2.

### 6.7 The reader (data)

**R-031 The new reader yields at least what today's yields.** From the same session files and hook logs, with the same
"now", the Rust reader gives every fact today's reader gives, with the same value: sessions (id, tag, name, parent,
model, start, end, stretches of work, waits, steps, plan, token trend and total, his messages, helpers with kind, model,
start, end, tokens and parts), hook calls and failures (time, session, hook, result), parts used, his messages and
absences, and the waiting list. More is allowed: a filled field that is empty today (a helper's parts, the helper behind
a hook call, one event per use of a part) or a new field passes.
One exception: the parent. Today's parent is guessed from the title where no launch record names one, and is empty when
the parent is not on show. It is replaced by the starter with how it is known, judged against the first-page oracle
(`first-page-poc/measure.mjs` and `build.mjs` run on the same fixture; checks/first-page-oracle.mjs). (Added
2026-12-01.)
- Source: MIGRATION-BRIEF section 2.2 ("the Rust reader yields at least every fact today's reader yields from the same
  session files (more is allowed)"); FEEDBACK-3 (d).;
  his approve of 2026-12-01 on FIRST-PAGE-ORCH.md (b) ("Yes, all 16"); his review TOOL-REVIEW-2026-12-01.md (point 10,
  truth, outranks the rest) and OWNER-WORDS-2026-12-01-EVENING.md.
  owner: fp1-0011
- Floor: 100% of today's facts present and equal. Today: not measured (no Rust reader yet); the reference is today's
  reader's output on the fixture (about 1 MB of data for about 56 sessions and 540 helpers on 24 Nov, tool/live/NOTES.md
  "Measured").
- Check: C-030, C-031, C-032. Level 1 (kept at 2, 3).

**R-032 Reads, writes and links.** The facts behind the Files view are kept: which files each session's calls read and
wrote, and which files name which.
- Source: FEEDBACK.md (quoted under R-019); tool/data/README.md.
- Floor: every link pair and every (session, part, read or write) of today's measurement is present from the same files;
  more passes. Today: measured, 617 links (tool/NOTES.md section 3) and reads and writes per session for Tue 24 Nov
  (`tool/data/rw.json`), measured once at 17:17, not live.
- Check: C-033. Level 1 (kept at 2, 3).

**R-033 The reader only reads.** The session files and hook logs are never written. The program writes only in its own
folder (its store, its outbox, its log).
- Source: tool/live/asks.mjs ("reads, never writes"); CLAUDE.md rule 1 (records are kept as they are).
- Floor: 0 bytes changed in the fixture after a full check run (yes). Today: not measured; by the code.
- Check: C-035. Levels 1, 2, 3.

### 6.8 The hooks (level 3)

**R-034 Hook decisions do not change.** The one Rust program gives, for every hook, the same decision (let through,
refuse, fail) and the same reason as today's hook script for the same input, and exits the same way when it fails.
- Source: MIGRATION-BRIEF section 1 (level 3); CLAUDE.md rules 5 and 8 (the hooks are how the rules are enforced).
- Floor: every hook test passes; 100% equal decisions on the recorded inputs. Today: the tests exist (7 test files and
  `selftest.mjs` in `.claude/hooks/`); their pass count was not read here; measurement: C-050 baseline.
- Check: C-050, C-051. Level 3.

**R-035 Hooks cost no more per tool call.** The time all the hooks matched by a tool call take is no more than today.
- Source: MIGRATION-BRIEF section 1 ("only after measuring what the hooks cost per tool call now").
- Floor: per-call time ≤ today's baseline, for each tool kind. Today: not measured; measurement: C-052 on today's hooks
  before level 3 starts.
- Check: C-052. Level 3.

**R-036 The hook logs keep feeding the tool.** The Rust hooks write log lines the reader reads as today's.
- Source: tool/live/NOTES.md (the hook logs are the source of every arrow).
- Floor: the data check gives the same hook events from the Rust hooks' logs as from today's for the same calls (yes).
  Today: not measured.
- Check: C-051 part c. Level 3.

### 6.9 The plan view (level 2)

His words on the second drawing (research-tree/build/briefs/PLANVIEW-POC-2.md, both messages in full) set these; the
approved picture is `C:/planview-poc/v2/` with its HANDBACK.md. "The plan" is a session's task list as the app's plan tool
records it in the transcript (`items`, `advance`, `done`, `start`); a step's work is the tool calls made while it was in
progress (PLANVIEW-POC.md). Today's tool has no plan view: every floor below is "no" today.
owner: r58-0039

**R-081 The shape comes from the data.** At every level the form drawn is the form the data has: a tree only where every
node has one parent and there is no cross-link or cycle, a DAG where a node has two parents, a graph with its cycles shown
where work went back. Nothing drawn that the data lacks; nothing left out.
- Source: his second message: "will it always take the form of a tree, or can it also take the form of the graph? ...
  the visualizations are accurate shapes that properly represent what's going on behind it. We cannot misrepresent."
- Floor: at every level of the walk, form drawn = form measured; 0 nodes neither drawn nor folded; 0 links missing or
  invented. Today: no plan view.
- Check: C-081. Level 2.

**R-082 Folding never hides a link.** A folded box that hides children keeps every link that leaves or enters it, drawn
to the box's edge.
- Source: his second message (above); PLANVIEW-POC-2.md "Collapsing must not lie".
- Floor: 0 links of a folded box's children to outside it without a line to the box. Today: no plan view.
- Check: C-082. Level 2.

**R-083 A summary never claims done over unfinished work.** A box says done only when every step under it is done
(ticked without a start counts as done).
- Source: as R-082.
- Floor: 0 boxes saying done over a child that is not done. Today: no plan view.
- Check: C-083. Level 2.

**R-084 The plan as defined against what happened.** One session's plan drawn as written, every step marked by what
happened: done, ticked without starting, dropped unfinished, left in progress, not reached (now and next while it runs);
work the plan never named shown as extras beside it; order in the plan and order in time kept apart, a return drawn as
a return.
- Source: PLANVIEW-POC.md "One session: plan against reality"; his first message: "boxes that contain a brief summary of
  that section of the plan, and then a line linking it to the next step ... the differentiation between like the
  categories and the statuses"; PLANVIEW-POC-2.md on his second: "Order in time and order in the plan are kept apart".
- Floor: every step of the transcript drawn with its status; the last written list's order drawn; every move in time
  drawn; no plan line the lists never had; extras = calls outside every step. Today: no plan view.
- Check: C-084. Level 2.

**R-085 A step up close.** The bottom level shows one step: the files changed and how, the commands and checks run, the
helpers started, its time and its tokens.
- Source: his first message: "Image number 3 is good, I like that"; PLANVIEW-POC-2.md "keep it as the bottom level".
- Floor: every file, command and helper of the step in the transcript shown; time within 1 s; tokens shown. Today: no
  plan view.
- Check: C-085. Level 2.

**R-086 One level at a time, entered like a tree.** The top shows few boxes; going into one shows its children only, the
rest hidden, with a path back up.
- Source: his first message: "we have one abstraction, and we could take off that layer of abstraction by going into some
  section ... the owner picks an option to see something and goes into that, and the rest is hidden from him."
- Floor: below the group view a path back; only the opened box's nodes shown (others only as stubs); at least two levels
  reached. Today: no plan view.
- Check: C-086 (and C-060, C-061 for his look). Level 2.

### 6.10 Truth, and the first page in layers (added 2026-12-01)

His approve of 2026-12-01 on FIRST-PAGE-ORCH.md (b) ("Yes, all 16"), for his review of the tool (TOOL-REVIEW-2026-12-01.md;
point 10, truth, outranks the other nine) and the approved picture (first-page-poc/first-page.png, version 3).
owner: fp1-0011

**R-090 Never a guess shown as fact.** The tool never shows as fact what it does not know. Every fact the reader gives and every statement the page makes
carries how it is known: recorded (with the record's place), worked out (with the rule's name) or not known. In Rust
this is a type, so code that uses 'not known' as a value does not compile. The three are drawn differently, and a
statement takes the mark of the weakest fact under it.
- Source: TOOL-REVIEW-2026-12-01.md point 10 and his words added at about 14:50 UTC ("This is basically lying in some way,
  even if it's a mistake"); the mechanisms borrowed there: provenance of data, and "missing is not a value".
  owner: fp1-0011
- Floor: the planted cases are never drawn as fact, and 0 statements lack a record. The planted cases
  (checks/truth.mjs): parent not known, parent hidden, parent guessed, status not known. Today: today's reader
  gives the guessed parent as a fact and puts the unknown and the hidden one under him (TOOL-REVIEW "Where the
  tool does this today"); C-090 run on today's reader is its break-it run.
- Check: C-090 (its reader half and its page half). Levels 1, 2.

**R-091 One session, one box.** A session with two files (fork or clear) is one session, joined by the app's record and by the fork or clear record.
- Source: first-page-poc README.md "Counts at 20:02" (today's tool drew 7 boxes under him, 1 of them the second file of a
  session); FIRST-PAGE-ORCH.md (a) point 2.
  owner: fp1-0011
- Floor: on the fixture, the sessions and their files equal the first-page oracle's. Today: today's tool draws a second
  file as a session of its own; the oracle's count is measured by checks/first-page-oracle.mjs on the fixture it
  names.
- Check: C-030 and C-031 against the first-page oracle (FM-01.data). Levels 1, 2.

**R-092 One true status word.** Each session has one status word: working, asks you, stopped with no report, reported, new
report, finished, not known; set by the rules of the pictures' README ("The rules the pictures use"): working, in a turn; asks
you, a report or a question card carries a question and no answer follows; stopped with no report, its last turn ended with no
report after it, a plan step was in progress and nothing it started works; reported, its last turn ended with a report, whose
words are quoted and not judged; new report, a report written while no message came from him in the project, until he marks
it seen or later writes in the project; finished, the app's record or its last report says so; not known, when no rule holds.
"Continued by" is a relation between sessions, not a word. The times are computed from the data each read. On a Claude Code
without the desktop app there is no report tool: "reported" cannot appear there, and "asks you" comes only from a question card.
- Source: his "Yes, these" to the fourteen pictures; the pictures' README ("The rules the pictures use"); TOOL-REVIEW-2026-12-01.md
  point 3 ("it would be written finished instead of quiet ... abandoned, etc.").
  owner: r58-1012
- Floor: on the screens fixture the count of each word on Now (01, 12, 13, 14) equals the screens oracle's (C-115), each with
  the oracle's mark (C-101, C-112 to C-114); the planted "status not known" is drawn as not known (C-090). The first-page oracle
  of 1 December keeps its six old words as a record (`checks/first-page-oracle.mjs`, OLD_STATUS_WORDS); they judge nothing
  new. Reasoning: the words are what he approved on the pictures; a word is never mapped from an old one.
- Check: C-115, C-090, C-101, C-112 to C-114. Levels 1, 2.

**R-093 His place is kept.** Changing the view, opening a box or a refresh never moves his place: the thing he acted on keeps its place on screen.
The view, the opened box and his place are in the address.
- Source: TOOL-REVIEW-2026-12-01.md point 6 ("It takes me to the top of the page when, like, it should update the page
  accordingly and not move my perspective of the page").
  owner: fp1-0011
- Floor: the box he acted on moves ≤ 1 px across Hooks and back, starting from a scrolled place. Today: it jumps to the
  top (glue.js sets scrollTop to 0 on a jump; FIRST-PAGE-ORCH.md (a) point 6).
- Check: C-091. Levels 1, 2.

**R-094 Every control answers.** Every control either does something he can see or says why it cannot.
- Source: TOOL-REVIEW-2026-12-01.md point 8 ("if I click narrower, what happens? Nothing really happened").
  owner: fp1-0011
- Floor: every press of Narrower changes the page or shows a reason. Today: with no session open it outlines the
  sessions for 1,800 ms, which he saw as nothing.
- Check: C-093. Levels 1, 2.

### 6.11 The screens of 8 December (added 2026-12-08)

His "Yes, these" to the fourteen pictures (`docs/program/session-tool-picture-2026-12-08/`; OWNER-WORDS-2026-12-08.md) and
his words before it. Each floor is judged on the screens fixture against the screens oracle (CHECKS.md 3.J) and carries its
reasoning from the picture and the use; none is taken from the old tool (r58-1014). Where the picture's reading differs from
the reader's on the same files, R-001's list holds.
owner: r58-1012

**R-095 Now by layers (12, 13).** Now shows the tree one layer at a time: layer 1 holds his own top sessions and what needs
him (12), the last layer every session under them (13). A fold holds only sessions that reported and were seen, or were
continued; a fold never holds a session that works, asks or stopped.
- Source: his words of 8 December ("if the user wants to have a bigger overall view, he can get a bigger one with ease, and a
  shorter view he can get a shorter, more like abstract view"); the README's fold rule.
- Floor: layer 1 and the last layer make the statements of 12 and 13 (C-112, C-113); 0 sessions that work, ask or stopped in a
  fold; the overlap and refresh floors (R-006, R-041) hold at each layer. Reasoning: the layers are his words; the fold rule
  keeps anything that needs him out of a fold, which is the point of Now.
- Check: C-112, C-113, C-003, C-029. Levels 1, 2.

**R-096 While you were away (04).** The stretch between his last two messages in the project (or from his last message to
now); per tree, newest first, what stopped, what reported (each report quoted) and what went on, and the refusals in the
stretch; Mark all as seen.
- Source: his words ("The waiting question is a good thing while you were away was a good thing. And also, how would it know
  while you were away? If the logic is good and it's accurate, well done").
- Floor: on the fixture the stretch is Mon 19:28 to 02:52 with the statements of 04 (C-104); each report in the stretch is
  quoted, none missing. Reasoning: the stretch comes from his own messages, which are recorded, so it is exact: his question
  was whether it is accurate.
- Check: C-104. Levels 1, 2.

**R-097 Refused calls (06).** Refusals grouped by reason with the hook's own words, the sessions, and what each did next (the
next allowed call of the same session); read from the transcript for anyone's hooks and from the hook logs where present.
- Source: picture 06; "correct and complete information and tools from anyones claude code".
- Floor: every refusal of the picture's reading is listed (at least 25 in the 24 hours before the reading, in groups of at
  least 10, 12, 2 and 1), each with what followed (C-106); with the hook logs removed, the transcript's refusals are still
  listed with their words (C-116). Reasoning: on anyone's Claude Code there are no hook logs of ours, so the transcript is the
  source; the count is "at least" because the transcripts may hold refusals the logs lack.
- Check: C-106, C-116. Levels 1, 2.

**R-098 Tokens (07).** Tokens per tree and per session against a cap where a record states one (quoted), else "No cap in its
records"; the 24-hour total; the plan's meter as the last reading a session made, with its time, else not known.
- Source: his words ("the progress bar for the token cap ... And the token count being there is a good thing as well ... the
  tokens summary headline is also a good one"); "What cannot be built as drawn", points 3 and 4.
- Floor: the statements of 07 with their marks (C-107); a session whose records state no cap shows not known, exactly.
  Reasoning: a cap no record states would be a guess shown as fact (R-090); the meter has no live source, so its time is shown.
- Check: C-107, C-116. Levels 1, 2.

**R-099 Find (08).** Find over title, first message and last report: exact, starts with, one or two letters wrong; why each
hit matched; the scope written; `/`, arrows, Enter and Esc.
- Source: his words ("if the user types some random shit and doesn't quite remember which session they were in ... they would
  be able to get a solid multiple recommendations").
- Floor: "lost genetcs texts" gives the five hits of 08 in that order, each with why it matched (C-108); a query that matches
  nothing says so. Reasoning: the order is worked out by the picture's own weights (draw.mjs, find) on the same texts, so it is
  a fact about the fixture; the count "of 229" is the picture's read and is judged with any number.
- Check: C-108. Levels 1, 2.

**R-100 Hand over (09).** A checked list made from the records, with no model: what needs a person, reports not picked up,
what runs, his last word, tokens, the meter; Copy as text and Save as a file; a row he unticks is not in the copied text.
- Source: picture 09; "start the repair no rigorous adversarial reviews, only code tests i will see the tool myself".
- Floor: the statements of 09 (C-109); 0 model calls in making it. Reasoning: made from records it cannot invent; the
  statements are the ones he approved.
- Check: C-109. Levels 1, 2.

**R-101 Older sessions (14).** By the key O and a button: every older top session, newest record first, the sessions under
each, and the count whose starter is not known; O again hides it.
- Source: his words ("there has to be some way in the app itself such that the user would be able to see those that have not
  been accessed in a while as well, with some keyboard shortcut preferably, and we could have a UI button as well").
- Floor: the statements of 14 (C-114); every session of the projects read is on Now, under a top session, or in the not-known
  count: none missing. Reasoning: his words ask that nothing old be unreachable; the count of not known keeps R-090.
- Check: C-114. Levels 1, 2.

**R-102 Stopping a session (11).** The dialog names what stops (the turn), the helpers still running and what stays; it shows
only states that happened (step 1, U9).
- Source: picture 11; R-094; "What cannot be built as drawn", point 2 (delivery unproven).
- Floor: the statements of 11 (C-111); no state shown before it happened. Reasoning: a stop he cannot see the effect of would
  break R-094; a state shown early would be a guess shown as fact (R-090).
- Check: C-111, C-007. Levels 1, 2.

**R-103 Anyone's Claude Code.** Every screen works on a Claude Code that is not his: the session store is found the way Claude
Code places it for any user; with the hook logs, the app's records, the state files or the briefs absent, the screens still
draw, and what rests on them is not known, never a value. No path, user name or project name of this PC is in the code.
- Source: "its not only about memorizing and showcasing my sessions correctly, it should be able to correctly see and fetch
  correct and complete information and tools from anyones claude code, as a feature of the tool".
- Floor: each screen on the fixture with each of those sources removed in turn: 0 page errors, 0 panics, and every statement
  resting on the removed source not known or absent (C-116); C-047 (no identifiers). Reasoning: his words; the sources
  absent elsewhere are listed in TOOL-SCREENS-STATE.md ("Absent on another machine").
- Check: C-116, C-047. Levels 1, 2.

## 7. Non-functional requirements

**R-040 Frames.** The picture never stutters, in any view, page or speed, with the panel open or closed.
- Source: NEXT-ROUND-8 (i) ("laggy. It's not smooth"), goal 10 ("no lag, no jumps").
- Floor: in the check set-up (headless, graphics off, 1870 x 1050), measured in the same run as today's tool on the same
  machine: the build's slowest frame no slower than today's, no more frames over 34 ms and no more missed screen refreshes
  than today's (17.0 ms held only on an idle machine: today 33.4 ms at 51 % CPU).
  owner: r57-0083
  Today: measured, Now at 10x 546 frames, History at 60x 329, panel
  open 656, labels on show at 60x: slowest 16.8 ms, none over 34 ms; 546 frames in the 9.0 s of the script's waits, about
  60 a second (tool/NOTES.md "Checked", "Five changes", "Three fixes").
- Check: C-004, C-006, C-011. Levels 1, 2.

**R-041 No jumps on refresh.** When new data arrives, a thing that did not change stays where it was.
A box he moved stays where he put it. (Added 2026-12-01.)
- Source: NEXT-ROUND-8 goal 10; MAPPING.md ("nothing that was drawn moves").;
  his approve of 2026-12-01 on FIRST-PAGE-ORCH.md (b) ("Yes, all 16"); his review TOOL-REVIEW-2026-12-01.md (point 10,
  truth, outranks the rest) and OWNER-WORDS-2026-12-01-EVENING.md.
  owner: fp1-0011
- Floor: things unchanged by a refresh move 0 px. Today: not measured; measurement: C-029.
- Check: C-029, C-092. Levels 1, 2.

**R-042 A hook call reaches the picture at once.** From a line added to a hook log to the event leaving the program.
- Source: FEEDBACK.md ("a live updating animated type sheet"); tool/NOTES.md section 5.
- Floor: the median of five runs' worst of 12 lines within 20 ms; the end-to-end time to the page is recorded.
  owner: r57-0083 Today: measured, 3 to 5 ms at the
  server, 12 lines, by file watching (tool/live/NOTES.md "Measured"). To the page: not measured.
  Set again 2026-12-08 (tr-U14): the floor was the slowest of five runs of today's tool (3 ms in tr-U12's run), copied
  from the old tool (r58-1008). It is now the line the repair's own design set before anything was measured: tr-U2
  under FM-10 (the system's change reports as hints, a rescan behind them, no poll) asks a hook line at the event within
  20 ms (tool-repair/phaseA-data.md D1). Not a measured value with a margin; a polling design of 100 ms fails it.
  owner: r58-1010
- Check: C-041. Levels 1, 2, 3.

**R-043 The session tree is fresh.** From a change in a session file to the picture showing it.
- Source: tool/NOTES.md section 5 ("up to about 40 s old"); the repair of 2026-12-08 (DECISION.md of
  session-tool-language-2026-12-07; TOOL-REPAIR-STATE.md, "How done is measured").
- Floor: ≤ 40 s, and the change is taken in by a read of what changed (R-044 (b)), not by a full re-read of the
  session files. A program that re-reads every file on a timer or on each change does not meet this floor however soon
  the change shows: the 30 s read cycle of the build of 7 December (a whole read at most every 30 s, 7 to 9 s a read,
  the store read again about every 30 s) no longer counts as meeting it. Today: about 40 s by that cycle, computed, not
  measured end to end; measurement: C-042 (the time), C-053 (the cost).
  owner: r58-1010
- Check: C-042, C-053. Levels 1, 2.

**R-044 Reading is fast.** (a) A full read of the session files and its conversion for the page, which is made at the
start only; (b) every read after it costs what changed.
- Source: tool/live/NOTES.md "Measured"; for (b) DECISION.md of session-tool-language-2026-12-07 ("reading only the
  added bytes would make a steady-state read cost what was written, not 2.4 GB") and the repair of 2026-12-08.
- Floor: (a) ≤ today's time on the fixture. (b) after one line appended to a transcript, the bytes the program reads
  until that line is taken in are at most the line, U1's checks before the added bytes of that file (4,096 + 64 bytes)
  and the files that are not transcripts or hook logs (meta files, records, settings, the record book's index). A full
  re-read after the start fails (b); a full re-read every 30 s does not meet this requirement however fast each read is.
  owner: r58-1010
  Today: (a) measured live, a read 7.1 s and 8.6 s (about 56 sessions, 540 helpers),
  conversion 65 to 130 ms, the question read 0.23 s for 32 transcripts (tool/live/NOTES.md; tool/NOTES.md "Two fixes").
  On the fixture: not measured; measurement: C-040 baseline. (b) the build of 7 December re-read the whole store on each
  change: 77.9 MB a second read over 232.9 s while 472,988 bytes were appended (the telemetry of 23:19 UTC).
  The build of tr-U12 (2026-12-08): 788,267 bytes for an 847-byte line against 292,235. Of them the design's own reads,
  each bounded, are 291,467: the line read twice with its checks (the session cache and the asks read, 5,007 each), the
  871 helpers' meta files (269,287) and each distinct settings file of the sessions' working folders once (12,166). So
  the floor does not move (tr-U14). The other 496,800 bytes are the same settings file read again for each of 61
  sessions at every read, which the design does not call for: (b) is not met on it, and the owner accepts that read
  (r58-1014); the breakdown is in CHECKS.md C-053.
  owner: r58-1010
- Check: C-040 (a), level 1 (kept at 2, 3); C-053 (b), levels 1, 2.

**R-045 Start-up.** From the one start action to the live picture drawn.
- Source: FEEDBACK-3.md ("this is a lot of setup").
- Floor: ≤ today's time (start the server, open the page, first live data drawn). Today: not measured; the first read
  alone takes 7.1 to 8.6 s; measurement: C-043 baseline.
- Check: C-043. Levels 1, 2.

**R-046 Memory.** What the tool holds while it runs.
- Source: MIGRATION-BRIEF section 1 (Rust "ahead on ... memory"; native decided "from what memory and protection still
  lack").
- Floor: working memory of all the tool's processes after 10 minutes live at 1870 x 1050 ≤ today's. Today: not measured;
  measurement: C-044 baseline (the server's process plus the browser processes of a profile of its own).
- Check: C-044. Levels 1, 2.

**R-047 Size.** What must be on the machine for the tool to run, beyond Windows 11 and its WebView2.
- Source: MIGRATION-BRIEF section 1 (Rust "ahead on ... size").
- Floor: ≤ 94,709,377 bytes (about 94.7 MB); any page file meant for the app's own browser pane ≤ 500,000 bytes. Today:
  measured 2026-11-24 by file sizes: Node 93,915,464 bytes (`node.exe`) plus the files the running tool reads, 793,913 bytes
  (the page 395,539; `server.mjs` 15,585; `convert.mjs` 13,885; `asks.mjs` 3,498; `snapshot.mjs` 30,487 with its
  `round3/harness-parts.json` 41,835 and `rules.json` 65,602; the replay data `data.js` 227,482). The 13.3 MB `links.json`
  is read only when the page is built. The page is under the pane's 500,000 bytes.
- Check: C-045. Levels 1, 2.

**R-058 Processor use at rest.** With nothing written to any session file or hook log, the program uses almost none of
the processor. (Added 2026-12-08.)
- Source: DECISION.md of session-tool-language-2026-12-07 (the server's row: "the idle CPU stays above a few % after
  polling is replaced by change reports in Rust (then something other than the design is the cause)"); the telemetry of
  2026-12-07 23:19 UTC in TOOL-REPAIR-STATE.md (the steady threads: the 2 ms poll 17.1 % and 16.7 %, the 1 s folder walk
  3 % of a core).
- Floor: after the first full read, the program's own process uses under 3 % of one core over 30 s (process CPU time
  from the system's counters) while 0 bytes are appended to transcripts and hook logs (their sizes summed before and
  after). 3 % is the smallest steady consumer the telemetry found: a program at or above it at rest still runs a
  steady loop of that order. Today: the installed build of 7 December, 52.4 % of one core with 0 bytes added in the 60 s
  before, 68.4 % while sessions wrote (DECISION.md; two samples 30 s apart).
  owner: r58-1010
- Check: C-053. Levels 1, 2.

**R-048 The code is not exposed.** Someone given the tool cannot read how it is built from the files given.
- Source: FEEDBACK-3.md: "I be able to give this plugin to someone without actually exposing its internals and how it's
  built and what's all of what's going on. So yeah, that's a concern of mine as well as the risk of it being reverse
  engineered".
- Floor: level 1: no source file of the tool (JavaScript, HTML, CSS, Rust) in plain form among the files given; release
  build stripped of symbols and debug data; 0 traces of his home path or the project's name in them. Level 2 adds: the
  JavaScript given holds none of the picture's logic (layout, hit testing, animation), and the WebAssembly carries no
  names. Today: no; every line is plain text (the page, 395,539 bytes, and the server).
- Check: C-047. Levels 1, 2 (level 2 part from level 2 on).

**R-049 The plugin is a thin launcher.** The plugin's files (plain text by nature) only start the program; no rule,
reader, layout or data of the tool is in them.
- Source: MIGRATION-BRIEF section 1 ("plugin files are plain text: keep the plugin a thin launcher, the logic in the
  compiled program").
- Floor: yes. Today: no plugin.
- Check: C-047 part a. Levels 1, 2, 3.

**R-050 One step to install, one to start.** One action installs; one action starts it (from his Claude Code); no server
started by hand; no Node or Python needed to run it. It opens in its own window.
- Source: FEEDBACK-3.md: "opening it on a local hosted session, this is a lot of setup. There should be ways that we can
  like sort of make it into a plugin that we can install or set up into our Claude Code harness and just start operating
  it so that it opens up in its own application instead of a web local host type thing."
- Floor: install actions ≤ 1; start actions ≤ 1; run-time needs beyond Windows 11 = 0; its own window opens (yes).
  Today: no; two steps by hand (`node server.mjs`, then open `http://127.0.0.1:7419/`) and Node needed
  (tool/NOTES.md "What there is").
- Check: C-048. Levels 1, 2, 3.

**R-051 Inside the Claude Code app.** It can also be opened inside the Claude Code app.
- Source: FEEDBACK-3.md: "Or maybe it could open inside of the Claude Code harness itself"; NEXT-ROUND-8 goal 13.
- Floor: not set; first the fact F-03 (what the app's own pane can open). Today: never opened in the app's pane
  (tool/NOTES.md "Not done").
- Check: C-061 once F-03 is known. Levels 1, 2.

**R-052 Works for another person.** Given to someone else, it shows their sessions, helpers and hooks, with no edit.
- Source: FEEDBACK-3.md (quoted under R-048: "give this plugin to someone").
- Floor: on a second Windows 11 account with a sample Claude Code project, the tool shows that project's sessions and its
  hooks (yes). Today: no; the server's paths, one session folder name and the parts list are this repository's
  (`server.mjs` `FOLDERS`; `convert.mjs` reads `round8/clickable/shared/data.js`).
- Check: C-049. Levels 1, 2, 3.

**R-053 Windows 11.** It runs on Windows 11 x64; every check passes on his PC (Windows 11 Pro, Ryzen 9 7900X, 31 GB,
RTX 5070).
- Source: CLAUDE.md "This machine"; MIGRATION-BRIEF section 1.
- Floor: yes. Today: yes for the page and server (all notes measured there).
- Check: every check; C-048 on a clean Windows 11. Levels 1, 2, 3.

**R-054 Local only.** Nothing leaves the machine. If the program listens at all, it listens on 127.0.0.1 only and refuses
another host name or another site.
- Source: tool/NOTES.md "What there is" ("It listens on this machine only"); `server.mjs` `sameSite`; CLAUDE.md rule 4.
- Floor: outbound connections 0; listeners on 127.0.0.1 only; foreign host and foreign site refused (yes). Today: by the
  code; the foreign-site refusal measured by hand (tool/NOTES.md "Five changes", 2).
- Check: C-046. Levels 1, 2, 3.

**R-055 One fault does not stop it.** A fault in one frame shows its error and the next frame still runs. Every check run
ends with 0 page errors and 0 program panics.
- Source: tool/NOTES.md "Five changes", Checked ("before, one fault stopped the page for good").
- Floor: page errors 0; panics 0. Today: measured, 0 page errors in the fix and side groups (tool/NOTES.md).
- Check: C-024. Levels 1, 2, 3.

**R-056 Plain words.** Labels, notices and documents are plain and short; no pitch-style titles or taglines.
- Source: his note "Plain wording": "keep it simple, keep it straightforward, keep it to the point, keep it professional".
- Floor: a person finds no slogan or explaining paragraph on the screen (yes). Today: not checked by a person. The wording of
  the fourteen approved pictures is the reference (his "Yes, these"); their "How this is known" lines (02) and the stop
  dialog's naming of what stops and what stays (11) are approved and are not explaining paragraphs.
  owner: r58-1012
- Check: by a person, C-062. Levels 1, 2.

**R-057 Readable at his size.** Readable by looking at about 1870 px wide, light, on his second screen.
- Source: his notes "Readable without removing" and "Glance, not tables" ("the monitor gets a second screen of its own").
- Floor: the stranger test passes at 1870 x 1050, light. Today: not measured.
- Check: C-060, C-022. Levels 1, 2.

## 8. What must never come back

Each is a requirement. Floor: none on the screen (0, or no). Check: C-062 (a person, with the rejected pages beside the
new one) and, where a script can see it, C-062 part a.

| Id | Never again | Where his words reject it |
|---|---|---|
| R-060 | Lanes on a clock, ticks, hook rows, week strips | round 8 FEEDBACK: "absolutely unintelligible"; MAPPING.md (waterfall "becomes the lanes and ticks he rejected") |
| R-061 | A mesh of lines | NEXT-ROUND-8 goal 12; MAPPING.md ("full wiring is the mesh of lines") |
| R-062 | Cards on empty grey | NEXT-ROUND-8 (i): "you have 4 cards, and the rest is just empty gray space" |
| R-063 | Tables of counts, a grid of sessions against hooks; approved (r58-1012): the helpers table of 05 (label, model, time, tokens) and the table of each refusal group of 06 (when, session, labels refused, what it did next) | note "Glance, not tables" ("absolutely horrible"); goal 13; his "Yes, these" |
| R-064 | Text that explains instead of showing; "hook failed" as words under a box; approved (r58-1012): the "How this is known" lines of 02 and the stop dialog's text of 11 | goal 13; NEXT-ROUND-8 (i); his "Yes, these" |
| R-065 | The harness's abstract steps (Plan, Admit, Work, Check, Land, Learn) as the picture | NEXT-ROUND-8 (i), (j): "That is too abstract" |
| R-066 | Every layer of detail on one page | FEEDBACK.md: "we don't want it to occupy all of this occupying the same page" |
| R-067 | Crowding: arrows or labels piled up | FEEDBACK.md: "we don't want it to get too congested" |
| R-068 | A wheel turn or a button that opens a remembered session | FEEDBACK-2.md: "STR9 is the one that will open instead of it looking at proximity" |
| R-069 | Going out to the app to read a file | FEEDBACK-2.md: "instead of opening that file inside of Claude Code so that I have to go back, check, and then come back" |
| R-070 | Readability bought by dropping things | note "Readable without removing": "DONOT reduce the complexity and miss things" |
| R-071 | A laggy or jumping picture | NEXT-ROUND-8 (i): "laggy. It's not smooth" |
| R-072 | Starting a server by hand to use it | FEEDBACK-3.md: "this is a lot of setup" |
| R-073 | False waits ("10 sessions wait for you") | tool/NOTES.md "Two fixes", 2 |
| R-074 | Pitch-style titles | note "Plain wording" |

R-073 is checked by C-031 and C-027, R-061 by C-028, R-067 by C-003 and C-025, R-068 by C-001, C-002 and C-012, R-070 by C-021, R-071 by C-006 and C-029,
R-072 by C-048, R-063 in part by C-062 part a. The rest by a person (C-062).

## 9. Failure modes

**R-080.** Every entry of `migration/FAILURE-MODES.md` (written by another helper at the same time) is a requirement
whose check must pass at the levels it names. Check: C-070. Levels: as each entry says.

## 10. Changes to this document

A change to this document or to `checks/baseline.json` needs his `approve:`. A builder cannot lower a floor. A build that
does better than a floor records its value in the run record (CHECKS.md section 1); the floor stays as it is until he
approves raising it.

Changes made: 2026-11-24, on his approve: three floors that today's tool itself failed were set to today's measured
values: R-040 frames (judged against today's tool in the same run), the smallest text (11.9 px, C-022), and the timing
and memory floors (the build's median of five runs against the slowest of today's five).
owner: r57-0083

Changes made: 2026-12-01, on his approve of the 16 lines of FIRST-PAGE-ORCH.md (b) ("Yes, all 16"): the statements of
R-001, R-002, R-007, R-008 (and its floor), R-009, R-013, R-015, R-027 (and its floor) and R-028 changed; R-031 and R-041
gained a sentence; R-090 to R-094 added (section 6.10). The baselines that freeze today's layout are remade as
FIRST-PAGE-ORCH.md (b) says, each from JavaScript run on real files.
owner: fp1-0011

Changes made: 2026-12-08, on his approve of the change to the protected files for processor use at rest and read cost
("Approve (Recommended)"): R-043 and R-044 rewritten so that a full re-read every 30 s no longer meets them (R-044 gained
part (b), a read after the start costs what changed); R-058 added (processor use at rest); both checked by C-053.
owner: r58-1010

Changes made: 2026-12-08, tr-U14, on his words of that morning (r58-1014, "isnt 788 kb ok ... make sure you dont mess
it up"): R-042's floor set to the 20 ms line of the design of tr-U2 (C-041 (a)); R-044 (b) left as it was, with the
breakdown of the 788,267 bytes beside it (the read the design does not call for named as accepted by him). Nothing else
moved: C-043 (1,399 ms against 1,375) and the rest stay as they are.
owner: r58-1010

Changes made: 2026-12-08, ts-S1, on his "Yes, these" to the fourteen pictures and his words of that morning: R-001,
R-002, R-011 and R-092 rewritten; R-056, R-063 and R-064 take in what he approved on 02, 05, 06 and 11; R-095 to R-103 added
(section 6.11); the screens oracle and its fixture frozen (CHECKS.md 3.J). No floor was copied from the old tool; each new
floor carries its reasoning. C-027, a floor of the old tool on the replaced Now, retired (r58-1014).
owner: r58-1012

## 11. Open facts

Each is measured, never guessed, and never put to him as a choice (CLAUDE.md rule 7).

- **F-01** What route an outside program has into the Claude Code app to send a session his answer or to stop it.
  Measured by reading what the app exposes to programs on this PC (its command line, files it reads, local ports) and a
  trial on a throwaway session with his word. Settles R-025.
- **F-02** Whether the checks can drive the program's own window through WebView2's debugging port, or need the program
  to also serve the page on 127.0.0.1 for headless Edge. Measured by one launch with
  `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<port>`. Settles how CHECKS.md's page checks reach a build.
- **F-03** What the Claude Code app's own browser pane can open (a page from the disk, a local address, WebAssembly).
  Measured by opening a test page in the pane. Settles R-051.
- **F-04** Whether a dot on a History rail should count as its session for the dragged box (today a box over the dots
  chose none; tool/NOTES.md "Not done"). History is set aside, so C-014 records the result only.
- **F-05** Whether today's hook logs carry the full input of each call, so decisions can be replayed (R-034). Measured by
  reading one line of each log. If not, inputs are recorded by a pass-through before level 3 (with his word).
- **F-06** Signing: whether an unsigned installer is stopped by Windows SmartScreen on another person's PC (R-050, R-052).
  Measured in Windows Sandbox.
- **F-07** How long a full check run takes per level (the hook waits for it). Measured by the first run of `run.mjs`.
- **F-08** Today's tool is not committed. The baseline pins it by the hashes of its files until it is.

## 12. Count

54 requirements in sections 6 and 7 (R-001 to R-036, R-040 to R-057), 15 in section 8 (R-060 to R-074), and R-080:
70 in all; with the plan view's six of section 6.9 (R-081 to R-086), 76.
owner: r58-0039 Floors with a value measured today (by script, by a measurement in the notes, or read from a file):
30 of the 54 in sections 6 and 7 (R-002, R-003, R-004 (a), R-005, R-006, R-009, R-010, R-011, R-012, R-013, R-014, R-015,
R-016, R-017, R-018, R-019, R-020, R-023, R-024, R-026, R-027, R-028, R-030, R-032, R-040, R-042, R-044 (live), R-047,
R-053, R-055). The rest have no measured value today and name the measurement that gives one; the yes-or-no floors of
R-025, R-029, R-048 to R-050 and R-052 are known to be "no" today.
Added 2026-12-01: R-090 to R-094 (section 6.10), 81 in all.
owner: fp1-0011
Added 2026-12-08: R-058 (section 7), 82 in all.
owner: r58-1010
Added 2026-12-08: R-095 to R-103 (section 6.11), 91 in all.
owner: r58-1012
