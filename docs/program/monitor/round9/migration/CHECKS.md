# The floor checks of the session tool's move to Rust

Written 2026-11-24 by helper RSRS (analyse, Opus). Every floor of `SRS.md` (this folder) has a check here. **His words
outrank both files** (`round9/FEEDBACK-3.md` (d): "it should enforce it to not fall below the benchmarks, but allow it to
go as high above and as good as possible as it can"). A check tests a floor, never today's pixels or code: a build that
does better passes.

This file is written so that a builder can make `checks/run.mjs` from it alone. Paths are from the repository root.
`tool/` means `docs/program/monitor/round9/tool/`; `checks/` means `docs/program/monitor/round9/migration/checks/`.

## 1. The command

```
node docs/program/monitor/round9/migration/checks/run.mjs --level <1|2|3>
```

- Runs every check whose **Levels** include the given level, against the build named in `checks/targets.json`.
- **Exit 0** when every floor of that level holds. **Exit 1** otherwise, with one line per failed check, in this form:
  `C-003 | floor: 0 label overlaps | found: 2 (BR2 refused over hook:tier-hook, at 03:41, Hooks, panel open)`.
  A check that cannot run (target missing, page error at load, timeout) fails with `found: did not run (<reason>)`.
- Person checks (section 3.G) are not run by the script. Their lines say `PENDING (by a person)` and do not change the
  exit code, except with `--gate`: then a person check of that level with no passing record in `checks/person.jsonl`
  fails. `--gate` is for the end of a level.
- Other flags: `--list` (the checks of the level, with their floors), `--only C-001,C-012` (run only those),
  `--target today` (run against today's tool), `--baseline` (section 2.6).
- **Run record.** Every run writes `checks/runs/<UTC time>-level<n>.json`: for each check its value, its floor,
  pass or fail, how long it took; the level; the hashes of the build's files; the git commit and whether the work tree
  was clean. It also copies it to `checks/runs/last-level<n>.json`. The hook can read this record rather than run
  everything again (open fact F-07: how long a full run takes). Values above a floor are kept here; the floor is not
  raised by them (SRS section 10).
- Each check has a timeout; a check that hangs fails. Long checks print a progress line at least every 60 s (a helper's
  call over about 180 s is moved to the background).

## 2. What run.mjs needs

### 2.1 Targets (`checks/targets.json`)
- `today`: today's tool. The page is served by `node tool/server.mjs` (port 7419) and opened as
  `http://127.0.0.1:7419/?replay&paused=1&t=03:29&dry=1` for the replay checks; the live checks start the server on a
  fixture (2.5).
- `build`: the Rust program: the path of its executable, the argument that starts it on the replay, the arguments that
  point it at a fixture and fix "now", and how the checks reach its page: the WebView2 debugging port or a local address
  (open fact F-02 of SRS.md).

### 2.2 Driving the page
Port the driver of `tool/src/shoot.mjs` into `checks/drive.mjs`: headless Edge
(`C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe --headless=new --disable-gpu --hide-scrollbars`), an empty
profile folder of its own in the temp folder, the DevTools protocol over its debugging port (`Runtime.evaluate`,
`Input.dispatchMouseEvent`, `Input.dispatchKeyEvent`, `Emulation.setDeviceMetricsOverride`, `Page.captureScreenshot`).
Keep its helpers: `set`, `state`, `clickAt` (scrolls the thing into view, real mouse press and release), `wheel` (mouse
moved, then a wheel turn of `deltaY: -120`), `key`, `rect`. Window sizes: 1870 x 1050 (his screen) and 800 x 600 (the
app's pane). Every group starts from `home` (Now, view 0, 03:29, paused, panes closed, error text cleared).
For the build, the same driver connects to the program's window through WebView2's debugging port
(`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<port>`), or to its local address in headless Edge (F-02).

### 2.3 Start states
Today: the query string `?replay&paused=1&t=03:29&dry=1&level=<view>&open=<tag>&page=<now|history>&sel=<part>`; and
`window.__tool.set({...})` with `t`, `m`, `level`, `open`, `group`, `page`, `sel`, `paused`, `speed`, `instant`, `panes`,
`pane`, `answer`, `stop`, `jump`. The build accepts the same, as a query string or as start arguments mapped by
`targets.json`. Note: `level` in these states is the **view** (0 All sessions, 1 Hooks, 2 One session or several,
3 Its files), not the migration level.

### 2.4 The test interface
Every check reads the page through `window.__tool`: `state()` (fields used: `page`, `level`, `open`, `group`, `rel`,
`panes`, `rails`, `scale`, `clock`, `cap`, `flights`, `folds`, `calls`, `sessions`, `nodes`, `live`), `perf(reset)`
(`{frames, slowest, over34}`), `aim(x, y)` (the sessions a wheel turn at that point would open), `schedule()`
(`{flights, folds}`, each flight with `t`, `tag`, `part`, `result`, `n`), `set(...)`, `push(call)`.
Geometry today comes from the page's elements, as `shoot.mjs` reads it: sessions `.n[data-k^="s:"] .hit`, hooks
`.n[data-k^="h:"] .hit`, result labels `rect.al` (with the group's opacity), click targets `[data-a="s:<tag>"]`,
`[data-k="p:<part>"]`, `[data-ev^="failed|<tag>|"]`, the stage `#stage`, the error line `#err`, the notice `#toast`, the
header chips `#chips`, the side panel `#side`, the steps `#l1` `#l2` `#l3`, `#narrower`, the box `#box span`.
If a build draws on a canvas (level 2), it adds `__tool.boxes()`: `{sessions: [{key, rect}], hooks: [...], labels: [{text,
rect, opacity}], lines: [{kind, points}], texts: [{px}], folds: [{key, count}]}`, and `drive.mjs` uses it when present,
else the element queries above. The build also adds `state().lastCallAt` (epoch ms at which the last hook call reached
the page) for C-041.

### 2.5 Fixtures (frozen session files)
- `checks/make-fixture.mjs` copies, at one moment, every `*.jsonl` (and helper transcripts) of the session folders
  `tool/server.mjs` watches under `~/.claude/projects/`, the hook logs `.claude/logs/*.jsonl`, `.claude/settings.json` and
  `library/INDEX.md` (the read step reads both), into a folder **outside the repository** (it holds whole transcripts;
  never committed): by default `%USERPROFILE%\session-tool-checks\fixture-<date>`, the path kept in `checks/config.json`.
  It writes `fixture.json`: the fixed "now" (epoch ms), the folders, every file with its size and sha256.
  The folder is laid out so today's server can run on it unchanged: `home/.claude/projects/<folders>` (start the server
  with `USERPROFILE` pointed at `home`), `repo/.claude/logs` (with `HOOK_LOGS`).
- Fixtures: **main** (a busy moment of a real day, chosen when made: as many sessions in a turn as that day had, at least
  one wait for him, one failure and one refusal); **after** (made from real files once a day after 24 Nov has passed,
  with "now" just after midnight); **empty** (the main fixture with "now" two days after its last line).
- **Fixed "now".** `monitor/build/snapshot.mjs` takes `Date.now()` (its lines 9 and 294). Run today's reader with
  `NODE_OPTIONS=--import=<absolute path of checks/fixed-now.mjs>` and `FIXED_NOW=<ms>`; `fixed-now.mjs` replaces
  `Date.now` and `new Date()` without arguments. The variable reaches the read step the server starts. `convert.mjs`
  gets `opts.now`. The Rust reader gets `--now <ms>`.
- Known leak: the read step also reads `.claude/settings.json` under each session's own working folder (`snapshot.mjs`
  lines 207 and 251), which is the live repository. Run today's reader and the build's on the same fixture one after the
  other, and record the hash of the live settings file with the result.

### 2.6 The baseline
`node checks/run.mjs --baseline` runs, on today's tool and on the main fixture, every check whose floor is "no worse
than today" (marked **baseline** below) and writes `checks/baseline.json`: the time made, the sha256 of today's files it
measured (`tool/index.html`, `tool/server.mjs`, `tool/live/convert.mjs`, `tool/live/asks.mjs`, `tool/src/app.js`,
`tool/src/draw.js`, `monitor/build/snapshot.mjs`), the fixture id, and each value. It also retakes the reference shots
(section 4). Where a baseline value is worse than the value in `tool/NOTES.md`, it prints both; the baseline value is then
the floor and the difference goes to him (SRS section 5). It is run once, before level 1 starts. Timing and memory
checks marked baseline keep five runs of today's tool; the build passes when its median of five runs is no slower (or
larger) than the slowest (largest) of today's five. Frame checks run today's tool in the same run as the build.
owner: r57-0083 **Replacing
`baseline.json` needs his approve** (the hook guards it with SRS.md). Today's tool is not committed (F-08): the hashes pin
it.

### 2.7 Person checks (`checks/person.jsonl`)
One line per person check done: `{"check": "C-060", "level": 1, "date": "...", "by": "<role, never a name>",
"answers": {...}, "pass": true, "words": "<his words, for C-061>"}`.

### 2.8 Reuse, not calls
`tool/src/build.mjs` writes `tool/index.html` when run. `run.mjs` must not call it: copy its layout loop (the part after
"smoke test in node") into `checks/layouts.mjs`. `run.mjs` also must not call `shoot.mjs` as it is (its groups print and do
not all judge); port the groups into check modules with the pass conditions below. The shots they take go to
`checks/shots/<level>/` for a person.

## 3. The checks

Format: **covers** the SRS requirements; **levels**; **exists today** (yes with pass and fail / yes, prints only / no,
to build); **runs**; **pass**. "Wanted `v|x`" means `state().level` is `v` and the open session (or the group joined by
`+`) is `x`; `0|` means view 0 with nothing open.

### 3.A Behaviour (served replay, 1870 x 1050, real mouse and key events)

The 36 checks of the `fix` group of `shoot.mjs` are C-001 (11), C-002 (12), C-003 (10) and C-004 (3).

**C-001 The wheel with one session open.** Covers R-011, R-068. Levels 1, 2. Exists: yes, with pass and fail
(`shoot.mjs` group `fix`, part 1).
Runs, in order, from view 0 at 03:29:
1. click BR1: wanted `2|BR1`;
2. wheel far from every session (stage right edge − 60, top + 120): `2|BR1`;
3. wheel on the centre of the Plan gate hook: `2|BR1`;
4. wheel low on the page (stage left + 260, bottom − 60): `2|BR1`;
5. the `+` key with the cursor far away: `2|BR1`;
6. wheel 16 px from BR1 (the first of right, left, above, below where `aim()` gives `["BR1"]`): `3|BR1`;
7. back to `2|BR1`, the `+` key with the cursor on BR1: `3|BR1`;
8. back to `2|BR1`, the Narrower button: `3|BR1`;
9. home: `0|` (the session is forgotten);
10. wheel far away: `1|`;
11. wheel far away again, at Hooks: `1|`.
Pass: 11 of 11 as wanted; 0 page errors.
Rewritten 2026-12-08 (owner: r58-1012): see section 3.J, "The level-2 checks that judged the old screen".

**C-002 The step buttons.** Covers R-002, R-015, R-068. Levels 1, 2. Exists: yes, with pass and fail (`fix`, part 2).
Runs: 1. home, step "One session" (`#l2`): `0|`, and every session shown is outlined (`.n.pick[data-k^="s:"]` count > 0),
none 2 s later; 2. step "Its files" (`#l3`): `0|`; 3. `#l1` then `#l2`: `1|`; 4. home, click UX: `2|UX`; 5. `#l3`: `3|UX`;
6. `#l2`: `2|UX`; 7. `#l1`: `1|`; 8. `#l2`: `1|`; 9. Esc: `0|`; 10. Narrower: `1|`; 11. Narrower again: `1|`; 12. open the
page with `level=2` and no session named: `1|`.
Pass: 12 of 12 as wanted; the outline count > 0 at once and 0 after 2 s; 0 page errors.
Rewritten 2026-12-08 (owner: r58-1012): see section 3.J, "The level-2 checks that judged the old screen".

**C-003 Result labels cover nothing.** Covers R-006, R-028, R-067. Levels 1, 2. Exists: yes, with pass and fail (`fix`,
part 3, `walk`).
Runs: the minutes at which an arrow lands (`floor(flight.t) + 0.98` over `schedule().flights`), thinned evenly to at
most 140; at each, `set({m, speed: 60, paused: true, instant: true, ...view})`, wait two animation frames, then test every
label on show (opacity > 0.05) against every session and hook box on show and every other label: an overlap is an
intersection of more than 0.5 px on both axes. Ten walks: All sessions, Hooks, one session (BR1), four sessions
(BR1+BR2+HAP+UX), History Hooks; first with the panel closed, then open (view 1, pane `doc:briefs`). To build (part b):
the "Hooks" heading and the captions under the hooks join the boxes tested (today they are kept clear by the rule only).
Pass: 0 overlaps in all ten walks; 0 page errors. Record labels seen, most at once, hook rows (today about 1,980, 7, 1 to 3).

**C-004 Frames while labels show.** Covers R-040. Levels 1, 2. Exists: yes, fails on frames over 34 ms only (`fix`,
part 3, `sweep`).
Runs: Now at 60x from 03:00 in Hooks for 6 s, panel closed and then open; History at 60x from 10:30 in Hooks, panel open.
Labels are sampled every 250 ms as in C-003.
Pass: 0 overlaps; the frame floor of C-006.

**C-005 Clicks and keys.** Covers R-002, R-014, R-017, R-028. Levels 1, 2. Exists: yes, prints only (`shoot.mjs`
group `checks`; edited for the panel but not run since, tool/NOTES.md).
Runs from view 0 at 03:29: 1. click BR2: `2|BR2`; 2. click BR2 again: `3|BR2`; 3. click the file Briefs
(`[data-a="f:doc:briefs"]`): Briefs picked; 4. double-click Briefs (`[data-k="p:doc:briefs"]`): one pane, a file;
5. Esc: no pane; 6. Esc: the view one step wider; 7. view 1, click the Tier hook: one pane, the hook; 8. the History tab:
page History; 9. click the first time in the margin: playing from that time; 10. the Now tab: page Now at 03:29.
Pass: each step's state equals the wanted one: as written above, and for steps 3, 6, 8 and 9 the state today's tool gives
in the baseline (the notes say the margin click played from 10:33 and Now returned to 03:29); 0 page errors.

**C-006 Frames while the view changes.** Covers R-003, R-028, R-040, R-071. Levels 1, 2. Exists: yes, prints only
(`checks` group, `run`).
Runs: Now at 10x from 03:20, view 0, then views 1, 2 (BR1), 3, 0, each after 1.8 s; History at 60x from 10:30, view 1,
then 0, 1; at 800 x 600, Now at 10x through 1, 2 (BR1), 0. `perf(true)` before and after; `run.mjs` also reads
`performance.now()` in the page at both ends for the time elapsed.
Pass at 1870 x 1050, with today's tool run the same way in the same run on the same machine: frames over 34 ms no more
than today's; slowest no slower than today's; missed refreshes (elapsed ms / 16.7 − frames) no more than today's.
owner: r57-0083 (17.0 ms held only on an idle machine: today 33.4 ms at 51 % CPU)
At 800 x 600: 0 frames over 34 ms only (headless Edge makes no new frame after a change of window size until a screenshot
asks for one, tool/NOTES.md). Today: 546 frames, 16.8 ms, 0 over 34; History 329, 16.8 ms, 0; 800 x 600 92 frames, 0.

**C-007 Answer and stop in place.** Covers R-024, R-026. Levels 1, 2. Exists: yes, prints only (`ops` group).
Runs: view 2 UX at 03:29: a. open the answer sheet, click "Go on": the waiting count in `#chips` drops by one;
b. view 2 BR1, stop BR1, confirm: the working count drops by one and `#toast` offers Undo; c. Undo: the working count is
back; d. the notice after a and b says what happened to the action (on the replay: that it changed the picture only; on a
live target: whether it reached the session).
Pass: a, b, c as stated (today 1 to 0, 3 to 2, back to 3); d's text is not empty.

**C-008 The side panel with files.** Covers R-017, R-018. Levels 1, 2. Exists: a to c yes, prints only (`side` group,
"the panel with files"); d and e no, to build.
Runs in view 3 BR1: a. double-click Briefs: 1 pane, Briefs; b. one click on another file: still 1 pane, that file;
c. Keep, click a third file, Keep: 2 kept panes; click a fourth: 3 panes, 2 of them kept; d. open a markdown file (its
headings shown as headings), a `.mjs` file (line numbers shown), a folder (its names listed), and `tool/data/links.json`
(13,321,783 bytes: at least 300,000 bytes shown and a line saying it is cut); e. keep panes at 1870 x 1050 until the next
one would not fit.
Pass: a to d as stated; e: at least 4 panes on show (today 4, tool/NOTES.md "Five changes", 2).

**C-009 The side panel with a hook.** Covers R-017. Levels 1, 2. Exists: yes, prints only (`side`, "the panel with a
hook"). Runs: view 1, click the Tier hook's name row, then the Plan gate's. Pass: 1 pane each time, naming that hook.

**C-010 A failure tag opens what failed.** Covers R-023. Levels 1, 2. Exists: yes, prints only (`side`, "the panel with a
failure").
Runs: home; click `[data-ev^="failed|UX|"]`; click the red chip `#chips [data-evs]`; view 1, click a `[data-ev^="refused|"]`
tag.
Pass: each opens a pane naming the hook, the session and when; the "what it failed on" text (`#side .evw` today) is not
empty in each (today for UX it starts "Your last message goes to the owner and shows file paths").

**C-011 Frames with the panel open.** Covers R-003, R-040. Levels 1, 2. Exists: yes, prints only (`side`, "frames with
the panel open").
Runs: Now at 10x from 03:20 with a pane open, through views 1, 2 (BR1), 2 (BR1+BR2+UX), 3 (BR1), 0, 1.8 s each.
Pass: the floor of C-006 at 1870 x 1050 (today 656 frames, 16.8 ms, 0 over 34).

**C-012 The wheel goes where the cursor is.** Covers R-011, R-012, R-068. Levels 1, 2. Exists: yes, prints only (`side`,
"the wheel").
Runs from home at 03:29: a. wheel 16 px right of BR2, at its middle height: `2|BR2`; b. home, wheel at the stage's right
edge − 40, top + 90 (BR2 was opened last): `1|`; c. home, wheel midway between HAP's right edge and UX's left edge:
`2|HAP+UX` and `state().rel` not empty; d. home, wheel at the stage's left + 170, BR2's bottom − 20: `1|`; again: `1|`
and a hint on how to point is shown.
Pass: a to d as stated.
Rewritten 2026-12-08 (owner: r58-1012): see section 3.J, "The level-2 checks that judged the old screen".

**C-013 The dragged box.** Covers R-013, R-014. Levels 1, 2. Exists: a to c yes, prints only (`side`, "the dragged box");
d and e no, to build.
Runs: a. press 24 px left of and 22 px above BR1's top-left corner, move in six steps to 60 px left of UX's right edge
and 18 px below BR2, hold: the box's label names 4 sessions, BR1, HAP, UX and BR2, in any order; b. release: `2|` with
those four as the group, `rel` not empty; then click a doc or script part: 1 pane; c. home, drag a box on empty space at
the stage's lower left: its label says it holds none; release: still `0|`; d. view 1, a box over two hooks only: the group
is the sessions marked on those hooks at that minute; e. a box over every session at the busiest minute of the replay:
every session opens, 0 page errors, the frame floor of C-006 holds for 5 s after.
Pass: a to e as stated.

**C-014 A box in History.** Covers R-013, R-028. Levels 1, 2. Exists: yes, prints only (`side`, "a box in History").
Record only, until F-04 of SRS.md is settled (whether a rail dot counts as its session). Pass: 0 page errors; the result
is written to the run record.

**C-015 The pane's size, 800 x 600.** Covers R-009. Levels 1, 2. Exists: yes, prints only (`pane` group; `side`, "the
pane size").
Runs at 800 x 600: views 0, 1, 2 (BR1), 3, History, the answer sheet; view 1 with the Tier hook's pane open.
Pass: `state().scale` ≥ 0.95 in each (today 1.0); sideways scroll 0 (C-023 rule); 0 page errors.

**C-016 Beside the panel at 1870.** Covers R-009. Levels 1, 2. Exists: yes, prints only (`disk` group, `probe`).
Runs at 1870 x 1050, view 1, the Tier hook's pane open; on the served page, not from the disk (at levels 1 and 2 there is
no page from the disk; the replay is a mode of the program).
Pass: scale ≥ 0.95; sideways scroll 0; every hook on show (C-021 set for that state).

**C-017 The views and the arrow.** Covers R-002, R-004, R-022. Levels 1, 2. Exists: yes, prints only (`main` group).
Runs: views 0 to 3 at 03:29 (BR1 for 2 and 3), Briefs picked; the flight where BR2 is refused by the Tier hook: at its time
+ 0.1 min in view 1; History, the day, views 0 and 1; 13:03, views 1 and 2 (BR4).
Pass: at the flight's time + 0.1 a result label on show contains "BR2" and a word for refused; each state equals the
baseline's (`level`, `open`, `page`, `rails`); 0 page errors. The shots go to a person (section 4).

**C-018 One file's links.** Covers R-007, R-019. Levels 1, 2. Exists: shots only (`links` group); the counts are in
the view's title text; the geometry test is to build.
Runs in view 3 BR1, Briefs picked: count the files with a line, the outlined ones, and the number on the fold chip; unfold;
fold; click one linked file.
Pass: lines + outlined + folded = the linked count (today 4 + 12 + 17 = 33); each link line crosses 0 file boxes and 0
other link lines (segments tested against boxes and each other, shared end points excepted); unfold shows the folded
files and fold hides them again; the click moves the pick to the clicked file.

**C-019 Jump by name.** Covers R-016. Levels 1, 2. Exists: yes, prints only (`checks` group).
Runs: type "tier", Enter; type "board", Enter. Pass: each reaches the same target as in the baseline; 0 page errors.

### 3.B Numbers on the picture

**C-020 Every layout runs clean.** Covers R-010, R-014. Levels 1, 2. Exists: yes, with pass and fail, inside
`tool/src/build.mjs` (copy, do not call: section 2.8).
Runs: the 88 layouts of `build.mjs` (four moments 03:29 BR1, 13:03 BR4, 00:05 T7, 14:45 BR4; Now and History; widths 1913
and 816; views 0 to 3; and the several-sessions sets BR1+BR2, BR1+BR2+HAP+UX, T7+UX at 03:29 and BR4+T7+UX at 13:03, Now
and History, widths 1913, 1190 and 816), with its approximate text measure. At level 2, the same 88 configurations through
the Rust layout (from node through the WebAssembly module).
Pass: 88 of 88: none throws, none has `NaN` or `undefined`, none wider than its width + 4.

**C-021 Nothing dropped.** Covers R-001, R-008, R-022, R-070. Levels 1, 2. Exists: no, to build. **Baseline.**
Runs: a fixed list of states: every state of C-017, C-005 steps 1 to 4, the four several-sessions sets of C-020, each at
1870 x 1050 and 800 x 600, panel closed and open (`doc:briefs`). In each, the set of things on show: the `data-k` of every
`.n` with opacity > 0.05 (or `boxes()`), each hook's fold count, each fold chip's count, and each failure mark with its
session.
Pass: in every state, the build's set contains the baseline's set (more passes), counts at least as large, and every
failure event of a shown session has its mark.
Rewritten 2026-12-08 (owner: r58-1012): see section 3.J, "The level-2 checks that judged the old screen".

**C-022 Smallest text.** Covers R-009, R-057. Levels 1, 2. Exists: no, to build (`scale` is in `state()` today).
Runs: in each state of C-021, every text on the picture with opacity > 0.05: its font size times its screen scale
(`getScreenCTM().a` for SVG text; computed font size for page text), or `boxes().texts`.
Pass: smallest ≥ 11.9 px; `state().scale` ≥ 0.95.
owner: r57-0083 (was 12 px; today measures 11.9 px at scale 0.952)

**C-023 No sideways scroll.** Covers R-009. Levels 1, 2. Exists: in part (`disk` group's `probe` reads it).
Runs: in each state of C-021. Pass: `#stage` `scrollWidth` ≤ `clientWidth` + 1 (or the build's own scroll area).

**C-024 No page error, no panic.** Covers R-030, R-055. Levels 1, 2, 3. Exists: page error yes (every group reads
`#err`); panic no, to build.
Runs: after every group and at the end. Pass: `#err` empty (or the interface's error list empty) every time; the program's
log has 0 lines with `panicked at`; every check of this file ran (none "did not run").

**C-025 Arrows at once.** Covers R-005, R-067. Levels 1, 2. Exists: no, to build. Today: 4 on the replay (`state().cap`).
Runs: compute from the data the most distinct sessions with a hook call within any one minute (the cap). At each minute
of C-003's list, at 60x, count the arrows in the air.
Pass: arrows in the air ≤ the cap at every sample.

**C-026 No call lost.** Covers R-004. Levels 1, 2. Exists: no, to build. **Baseline.**
Runs: on the replay, from `schedule()`: the calls carried by each flight and each fold (`n`, or 1 when absent); from the
data: the hook calls of the shown sessions in the page's time range.
Pass: the two sums are equal (today's value is the baseline's; if today's tool loses calls, the floor is its value and it
is reported).

**C-027 Height of the live Now page.** Covers R-009, R-073. Levels 1, 2. Exists: no, to build. **Baseline.**
Runs: the target live on the main fixture, 1870 x 1050, Now, view 0. Pass: the page's full height ≤ the baseline's
(today: 1,572 px on the live data of 17:53, tool/NOTES.md "Two fixes", 2; not on the fixture).
Retired 2026-12-08 (`checks/accepted.json`, owner: r58-1014): see section 3.J.

**C-028 Lines on the picture.** Covers R-007, R-061. Levels 1, 2. Exists: no, to build. **Baseline.**
Runs: in each state of C-021, count the lines drawn (started, waits for you, failure, file links; arrows in flight not
counted). Pass: ≤ the baseline's count in the same state.

**C-029 No jumps on refresh.** Covers R-041, R-071. Levels 1, 2. Exists: no, to build.
Runs: the target live on a copy of the main fixture; record every node's box; add a new empty session file to the copy so
the reader reads again with nothing changed; wait for the new data. Pass: every node on show before and after moved
≤ 0.5 px.

### 3.C Data (level 1 on; the reader)

**C-030 The new reader yields at least today's facts.** Covers R-031. Levels 1, 2, 3. Exists: no, to build.
Runs: today's reader on the main fixture with fixed "now" (section 2.5): `snapshot.mjs`, then `toToolData(snap, {logsDir,
asks: readAsks(snap.sessions, <fixture store>, now − 48 h), now})`, saved as `today.json`; the Rust reader on the same
fixture with `--now`, saved as `build.json`. Compare:
- sessions, matched by `id`: `tag`, `name`, `parent`, `model`, `start`, `end`, `segs`, `waits`, `steps`, `plan`,
  `tokensTotal`, `owner`, `tokens` (each point within 1 token); helpers matched by `id`: `kind`, `model`, `start`, `end`,
  `tokens`, and `parts` ⊇ today's;
- events: as a multiset of (`session`, `part`, `result`, `kind`, `n`, `ms`); `helper` may be filled where today is null;
- `owner.messages`, `owner.away`; `parts` (the ids); `replayStart`, `replayEnd`, `baseMs`;
- `waiting`: C-031.
Not compared: `generated`, `madeMs` (the time the data was made), and `week` (counts per 5 minutes derived from the
segments, helpers and events compared above; nothing in today's page reads it, and week strips must never come back).
Times are in minutes with one decimal and must be equal; counts and ids equal.
Pass: every fact of `today.json` is in `build.json` with the same value. Extra records and fields pass and are listed in
the run record.

**C-031 Who waits.** Covers R-027, R-073. Levels 1, 2, 3. Exists: no, to build.
Runs: the `waiting` lists and each session's `waits` of C-030. Pass: the same set of (`session`, `from`, `to`), the same
`question` text and `dummy` flag; an extra wait fails, a missing one fails. Today: 1 wait on the read of 17:41, 2 live at
17:53 (live data, not the fixture).

**C-032 What failed, in words.** Covers R-023, R-031. Levels 1, 2, 3. Exists: no, to build.
Runs: for every (session, hook, `failed` or `refused`) among today's events on the fixture: today's
`GET /fail?session=<8 hex>&part=hook:<name>&result=<failed|refused>` and the build's same request (or
`__tool.fail(session, part, result)`). Pass: every item (`ms`, `src`, `text`) today gives is in the build's answer.

**C-033 Reads, writes and links.** Covers R-032. Levels 1, 2, 3. Exists: no, to build.
Runs: today's `tool/src/measure/links.mjs` and `rw.mjs` on the same working tree and transcripts as the build's own, one
after the other. Pass: every link pair of today's `links.json` and every (session, part, read or write) of today's
`rw.json` is in the build's (more passes; today 617 links). If the build carries the measured files instead of computing
them, they are carried byte for byte.

**C-034 Any day.** Covers R-029. Levels 1, 2. Exists: no, to build. Today's tool is expected to fail it.
Runs: the target live on the **after** and **empty** fixtures. Pass: 0 page errors; the day named on the page is the
fixture's day; on **empty** the page says nothing runs and draws no session.

**C-035 The reader only reads.** Covers R-033. Levels 1, 2, 3. Exists: no, to build.
Runs: sha256 of every fixture file before and after the whole run; the list of files the run changed under the
repository. Pass: 0 fixture files changed; no file changed under the repository outside `checks/runs/`, `checks/shots/`
and the program's own folder.

### 3.D Speed and resources

**C-040 Reading time.** Covers R-044. Levels 1, 2, 3. Exists: no, to build. **Baseline.**
Runs: five full reads of the main fixture, with conversion and the question read; the median. Pass: the build's median
≤ the slowest of the baseline's five reads.
owner: r57-0083 Today: 7.1 s and 8.6 s a read, live (tool/live/NOTES.md), conversion 65 to 130 ms.

**C-041 A hook call reaches the page.** Covers R-042. Levels 1, 2, 3. Exists: no, to build. **Baseline.**
Runs: the target live with its hook logs in a temp copy; 12 lines added, one every 500 ms; for each, the time from the
append returning to (a) the event at a listener in `run.mjs` (today: the `/live` event stream) and (b) the page
(`state().lastCallAt` in the build; today: the count `state().calls` rising, sampled each frame).
Pass: (a) the median of five runs' worst of 12 ≤ 20 ms; (b) the median of five runs ≤ the slowest of today's five in the
same run.
owner: r57-0083 (today 3 to 6 ms at (a)); (a) set again by tr-U14, owner: r58-1010, r58-1014
Today: 3 to 5 ms from the append to the event leaving the server (tool/live/NOTES.md).
Why (a) is 20 ms (2026-12-08): the old floor was today's tool's slowest of five in the same run (3 ms in tr-U12's run), a
floor copied from the old tool (r58-1008). The repair's design for the live tail, tr-U2 under FM-10 (the system's change
reports as hints, a rescan every `RESCAN_MS` behind them, no poll), set its own line before anything was measured:
a hook line reaches the event within 20 ms (`research-tree/build/tool-repair/phaseA-data.md` D1; the server test
`a_hook_line_arrives_within_20_ms`). The floor is that line, not a measured value with a margin. A polling design of
100 ms, whose worst of 12 lines lands near 100 ms, fails it. The decision: `floors.mjs` `lineFloor`, tested in
`checks/hook-line.test.mjs`. (b) is unchanged.

**C-042 The session tree is fresh.** Covers R-043. Levels 1, 2. Exists: no, to build.
Runs: the target live on a copy of the main fixture; append to one transcript a line that changes what the picture shows
(a new helper start copied from a real line, with new times); time until `state()` shows it. Pass: ≤ 40 s.

**C-043 Start-up.** Covers R-045. Levels 1, 2. Exists: no, to build. **Baseline.**
Runs five times: from the start action (today: start `node tool/server.mjs` and open the page; the build: start the
program) to `state().live` true, `state().sessions` > 0 and `state().nodes` > 0. Pass: median ≤ the slowest of the
baseline's five.
owner: r57-0083

**C-044 Memory.** Covers R-046. Levels 1, 2. Exists: no, to build. **Baseline.**
Runs: the target live on the main fixture for 10 minutes at 1870 x 1050, cycling the views; every 10 s, the working set of
all its processes (today: the server and the read steps it starts, and the Edge processes with the check's profile folder
on their command line; the build: the program and its WebView2 processes), read with
`powershell -NoProfile -Command "Get-CimInstance Win32_Process | ..."`. Pass: median and largest ≤ the largest of the
baseline's runs.
owner: r57-0083

**C-045 Size.** Covers R-047. Levels 1, 2. Exists: no, to build.
Runs: the bytes of everything the build needs at run time beyond Windows 11 and WebView2 (its installed folder and the
plugin's folder); the size of any page file meant for the app's pane. Pass: ≤ 94,709,377 bytes; a pane page ≤ 500,000
bytes. Today: Node 93,915,464 + the files the tool reads 793,913 (SRS R-047).

**C-053 Rest and a steady read.** Covers R-058, R-044 (b), R-043 (the cost of a change shown). Levels 1, 2. Exists: yes,
`checks/rest-read.mjs` (added 2026-12-08; its decision tested by `checks/rest-read.test.mjs`).
owner: r58-1010
Runs: the target on a copy of the main fixture (any user's store, as make-fixture.mjs copies it; on any lane, its own
ports). After its first full read (`/data.json` answers and its `scope`, where the program gives one, is whole) and 10 s:
(a) the process's CPU time over 30 s from the system's counters (Windows `Win32_Process` kernel and user time; Linux
`/proc`), the bytes of every transcript and hook log of the copy summed before and after; (b) one line appended to the
newest transcript (its last whole line with a new id), the bytes the process reads (`ReadTransferCount`; Linux `rchar`)
from the append until the read that takes it in has sent its `data` event, plus 2 s.
Pass: (a) 0 bytes appended in the window and CPU under 3 % of one core; (b) the line taken in within 60 s and the bytes
read at most the line's bytes + 4,160 (U1's checks before the added bytes of the file appended to: its first 4,096 bytes
and the 64 before its last whole line) + the bytes of the copy's files that are not transcripts or hook logs (helpers' meta
files, the app's records, settings, the record book's index; counted before the start). A full re-read of the store fails
(b) whatever its time. Today (the installed build of 7 December): 52.4 % of one core with 0 bytes appended
(DECISION.md); the store read again about every 30 s, 77.9 MB a second (the telemetry of 23:19 UTC).
What (b) reads in the build of tr-U12 (2026-12-08, tr-U14, with r58-1014): 788,267 bytes for an 847-byte line against a
floor of 292,235 (847 + 4,160 + 287,228 of the copy's 873 side files). The reads, summed to the byte from the reader's
code and the files' sizes:
owner: r58-1010
- 5,007: the session cache's read of the file appended to (`reader/src/cache.rs` `read_since`: the first 4,096 bytes
  and the 64 before the last whole line checked, the 847 added read). The design's (U1); bounded by the line + 4,160.
- 5,007: the asks read of the same file (`cache.rs` `ask_since`, tr-U5: the same checks, the 847 again). The design's
  (tr-U5, the asks read of what grew); bounded by the line + 4,160.
- 269,287: the 871 helpers' meta files, each read whole at every read (`snapshot.rs` `list_session`). The design's
  (small files rewritten in place, read whole, as the floor allows); bounded by their bytes, counted before the start.
- 508,966: `.claude/settings.json` of each session's own working folder (`snapshot.rs` `hooks_in_settings`), read once
  for every session at every read: 63 reads of 3 files outside the copy (61 x 8,280 for the repository's, 3,394, 492).
  The design calls for each distinct file once (12,166 bytes), which the floor's side files cover; it does not call
  for reading the same unchanged file again for every session at every read.
The design's own reads sum to 291,467, under the floor, so the floor does not move. The other 60 reads of the same
8,280-byte file, 496,800 bytes, are a read the design does not call for: (b) keeps failing on them, and this read is
accepted by the owner (r58-1014: "isnt 788 kb ok"); no floor is moved to cover it and no code is changed for it here.
The floor still fails a whole-file re-read (tr-U11's 71,040,654 bytes) and the installed program (1,439,681,380 bytes);
`checks/rest-read.test.mjs` holds the sums.

### 3.E Safety, protection, install

**C-046 Safe reading and local only.** Covers R-020, R-021, R-054. Levels 1, 2, 3. Exists: no, to build (the refusals
were tried by hand, tool/NOTES.md "Five changes", 2).
Runs: a. the file read (today `GET /file?path=`; the build's same request or `__tool.readFile(path)`) for
`../../../../../../Windows/win.ini`, `C:/Windows/win.ini`, `.git/config`, a `.env` file, and a junction inside the
repository that points outside it; b. requests with `Origin: http://example.com`, with `Sec-Fetch-Site: cross-site`, and
with `Host: example.com:7419`; c. the listening sockets of the target's processes (`Get-NetTCPConnection -State Listen`);
d. its connections every 5 s during the whole run; e. at level 1 on, the file read is reachable only from the tool's own
window (the program's permissions file names that window only); f. "open in VS Code" for a temp file inside the
repository named with `&`, `|` and `;`, with a recording `code` shim first on the path.
Pass: a. 5 of 5 return no file text; b. 3 of 3 refused; c. every listener on 127.0.0.1 or ::1, or none; d. 0 connections
to an address that is not loopback; e. yes; f. the shim started once, its arguments exactly the path and line, and no
other process started.

**C-047 The code is not exposed.** Covers R-048, R-049. Levels 1, 2, 3 (part e from level 2). Exists: no, to build.
Today's tool fails it.
Runs: the identifiers of today's logic: every `function <name>` of 6 letters or more in `tool/src/draw.js`,
`tool/src/app.js`, `tool/live/convert.mjs`, `tool/live/asks.mjs`, `tool/server.mjs` and `monitor/build/snapshot.mjs`.
a. The plugin's folder: list its files; search them for those identifiers and for the data's field names (`tokensTotal`,
`waits`, `segs`); b. the installed folder: list files by extension; c. every file given: search the bytes (as UTF-8 and
UTF-16) for the home folder path (both slash forms), the repository's folder name and path; d. the release profile has
debug data off and symbols stripped, and no `.pdb` file is given; e. (level 2) the JavaScript the build gives (its
front-end folder before it is packed, named in `targets.json`): search for the identifiers of `draw.js` and of `app.js`'s
layout, hit test and animation; every `.wasm` file: parse its sections.
Pass: a. 0 hits, and the plugin's files only start the program, but for one mod script, approved by the owner:
owner: r57-0086 (a Claude Code mod that relays his answers and stops from the program's local server into live sessions).
It is searched like every plugin file (0 hits), its only addresses are `http://127.0.0.1`, and it calls nothing but
`$.clock.every`, `$.clock.after`, `$.http.fetch`, `$.prompt.submit` and `$.turn.abort` (no import, no `fetch` of its own,
no process); a second script in the plugin fails; b. no `.js`, `.mjs`, `.cjs`, `.ts`, `.html`, `.htm`,
`.css`, `.rs` or `.map` file; c. 0 hits; d. yes; e. 0 hits, and no `.wasm` has a `name` custom section.
At level 1 the page's code is packed inside the program: hidden from a casual look only. Level 2 takes the logic out of
JavaScript.

**C-048 One step to install and start, on a clean Windows 11.** Covers R-050, R-053, R-072. Levels 1, 2, 3. Exists: no,
to build.
Runs: in Windows Sandbox with networking off (a `.wsb` file with `<Networking>Disable</Networking>` and the installer's
folder mapped read-only; F-10): one command installs silently; one command starts the program as the plugin would; a probe
finds its window (`Get-Process` with a window title) and checks no `node` or `python` is on the path.
Pass: install exit code 0 from one command; started by one command; the window is open within the floor of C-043; no
Node or Python. A person also counts his actions from the plugin: one to install, one to start (record in `person.jsonl`).

**C-049 Works for another person.** Covers R-052. Levels 1, 2, 3. Exists: no, to build.
Runs: in the same sandbox, a sample Claude Code project made for the test (a `.claude/settings.json` with two hooks, two
short made-up transcripts and one hook log; no real data). Pass: the program shows the two sessions and the two hooks
by the names in the sample settings, with no edit to the program or its files.

### 3.F The hooks (level 3)

**C-050 The hook tests pass against the Rust program.** Covers R-034. Level 3. Exists: the tests yes (7 `*.test.mjs` and
`selftest.mjs` in `.claude/hooks/`, all start the hook scripts as processes); the switch to the Rust program, no.
Runs: `node --test .claude/hooks/` and `node .claude/hooks/selftest.mjs`, first as they are (baseline: today's pass
count), then with the process they start switched to the Rust program by one variable (`HOOK_BIN`, added to the tests at
level 3). Pass: every test passes; the count of tests run ≥ the baseline's.

**C-051 The same decisions on real inputs.** Covers R-034, R-036. Level 3. Exists: no, to build (needs F-05).
Runs: a corpus of recorded hook inputs of at least one full day, every hook; each input through today's node hook and the
Rust program, in a scratch copy of the repository with logs and state files in a temp folder (never the real logs).
Pass: a. the decision, the exit code and the reason equal for 100%; b. no change in the scratch copy except the logs and
state files today's hooks also change; c. C-030's event comparison on the two sets of logs gives the same events.

**C-052 Cost per tool call.** Covers R-035. Level 3 (measured before level 3 starts). Exists: no, to build. **Baseline.**
Runs: for each group of hooks a tool call matches in `.claude/settings.json` (every call: window ceiling and tier hook;
writes and shell: record guard; helper starts: plan gate, count gate, fan-out gate, creep gate; closing reports: owner
report; after shell calls: journal watch), 50 recorded inputs: the time from the first hook's start to the last hook's
exit. Pass: per group, the median and the 95th percentile ≤ the slowest of the baseline's five runs.
owner: r57-0083

### 3.G Person checks (not run by the script; recorded in `checks/person.jsonl`)

**C-060 The stranger test.** Covers R-001, R-022, R-057. Levels 1, 2; a gate at the end of each.
Set-up: 1870 x 1050, light, the build live on the main fixture (a moment with work running, a wait for him, a failure and
an absence of his), view All sessions. A person who has never seen the tool; ten seconds; no legend.
Questions: Q1. What is running now? Q2. Which parts are at work? Q3. What happened since he left? Q4. What broke, in
which part, and where? Q5. Open session <named> and hook <named>.
Pass: Q1 to Q4 right against the fixture's data; Q5 one click each. Today: never done.
Rewritten 2026-12-08 (owner: r58-1012): see section 3.J, "The level-2 checks that judged the old screen".

**C-061 His look.** Covers R-001, R-026, R-051. Levels 1, 2. He sees the first working window of the level beside the
reference shots (section 4) at the same moments, as soon as it works (CLAUDE.md rule 8). Pass: his yes, his words
recorded.
Rewritten 2026-12-08 (owner: r58-1012): see section 3.J, "The level-2 checks that judged the old screen".

**C-062 What must never come back.** Covers R-056, R-060 to R-074. Levels 1, 2. a (script): 0 `<table>` elements in the
page. b (a person): goes through SRS section 8 on the build at the reference moments, with the rejected round 8 pages
(`monitor/round8/clickable/final/`) beside it. Pass: a. 0; b. none seen.
Rewritten 2026-12-08 (owner: r58-1012): see section 3.J, "The level-2 checks that judged the old screen".

**C-063 Answer and stop reach the session.** Covers R-025. Level 1 on. Built once F-01 is known; run with his word.
Runs: a throwaway session; from the tool, an answer with a random word; then a stop. Pass: the answer is in that
session's transcript as his message; the stop ends its turn; the delays are recorded (they become the floor for later
levels).

**C-064 VS Code.** Covers R-021. Levels 1, 2. Once, by a person: the VS Code button in a pane opens that file at its line.
Pass: yes.

### 3.H Failure modes

**C-070 Every failure-mode check.** Covers R-080. Levels: as each entry says. Exists: no, to build.
Runs: each entry `FM-nn` of `migration/FAILURE-MODES.md` has its check (the command, lint or measurement and its pass
condition, as that entry writes it) in `checks/fm.mjs`, under its own id. A test in `run.mjs` reads FAILURE-MODES.md and
fails if an `FM-nn` with a check has none in `fm.mjs`. Entries that no check can catch are a reviewer's rules, not run.
Pass: every `FM-nn` check of the level passes.

### 3.I The plan view (level 2)

The bodies are in `checks/pv-plan.mjs` (its `checks` list; `run.mjs --extra checks/pv-plan.mjs` runs them until the
registry takes them); its oracle tests `checks/pv-plan.test.mjs` plant each lie and confirm today's tool fails.
What the build gives (adds to 2.4): `window.__tool.plan(path)` opens the view at `path` (`[]` the group, `[session]`,
`[session, part]`, `[session, part, step]`, or `'all'`) and returns its state: `level`, `path`, `form` (`tree`, `dag`,
`graph`), `data` (the level unfolded from the reader: `nodes` with `parent` or `parents`, `status`, `outside`; `links`
with `from`, `to`, `kind`), `boxes` (`key`, `status`, `folded`, `hides`, `stub`, `enter`), `links` (drawn), and by level
`session`, `live`, `steps` (`key`, `names`, `status`) with `extras`, or `detail` (`files` with `how`, `commands`,
`helpers`, `ms`, `tokens`). The walk: the group view, then into the first box that can be entered, down to a step; then
`'all'` when the build has it. The truth of a session's plan is read from its transcript by the check, never from the
build's reader. Today's tool has no `plan`: every check fails with "no plan view".
owner: r58-0039

**C-081 The shape comes from the data.** Covers R-081. Level 2. Exists: yes (body and oracle; the page walk at the gate).
Pass: at every state of the walk the form drawn equals the form measured from `data.links` (a cycle: graph; else a node
with two parents: DAG; else tree); every node drawn or inside a folded box; every link between two drawn nodes drawn; no
drawn link without one in the data.

**C-082 Folding never hides a link.** Covers R-082. Level 2. Exists: yes.
Pass: at least one folded box in the walk; 0 links from a folded box's hidden nodes to outside it without a drawn line
to the box.

**C-083 A summary never claims done.** Covers R-083. Level 2. Exists: yes.
Pass: at least one box with children in the walk; 0 boxes saying done (or ticked) over a node under them that is not.

**C-084 The plan against what happened.** Covers R-084. Level 2. Exists: yes.
Pass: against the session's transcript: every step drawn (a step may carry the names of steps a rename joined) with its
status; every pair of the last written list drawn as a `plan` link; every move in time drawn as a `time` link; no `plan`
link that no written list had; `extras` = calls made while no step was in progress.

**C-085 A step up close.** Covers R-085. Level 2. Exists: yes.
Pass: every file the step changed (and how), every command and every helper it started, as in the transcript, shown; time
within 1 s of the transcript's; tokens shown.

**C-086 One level at a time.** Covers R-086. Level 2. Exists: yes.
Pass: at least two levels reached; below the group view a path back; only the opened box's nodes shown, others as stubs.

### 3.J The approved screens of 8 December (added 2026-12-08, ts-S1)
owner: r58-1012

The fourteen pictures he approved ("Yes, these") are judged by what each says, against the **screens oracle**:
`checks/screens-oracle.mjs` turns the picture session's `facts.json` (237 statements, each with how it is known, made by its
own `draw.mjs`, `measure.mjs` and `scan.mjs` on the real files at the reading of 8 December 02:58:38 local) into the
statements each screen must make, frozen in `C:/rust-work/oracle/screens-20261208/` (`facts.json`, `expected.json`; their
lines in `checks/oracle.sha256`, so FM-01.oracle holds them). The fixture: `C:/rust-work/fixtures/20261208-screens`, the
session files and hook logs as they stood at that reading, later lines left out, and the app's records as copied on 8
December (`screens-oracle.mjs --make-fixture`). FM-01's rule holds: expected values from JavaScript run on real files.

How a statement is judged (`bind` in expected.json, with the reason beside each that is not exact): **exact**, the build's
statement holds the picture's words (case, spacing and curly quotes aside) with the same mark; **pattern**, the same words with
any numbers (counts from the picture's head-and-tail read of each file, token sums of the installed tool; SRS R-001);
**at-least**, refusal counts from the hook logs alone, which the reader's count from logs and transcripts must reach;
**scope**, the picture's "5 other projects not read": the screen states which projects it read. Marks: recorded, worked out,
not known, and a session's own words (a recorded statement marked as a quote). More statements than the oracle's pass; a
missing one, or one with another mark, fails and the line names its id (for example `S04.02`).

How the build is read: the Wasm pair's export `screen(name, args)` (ts-S6) after `update(<the reader's data on the fixture>)`,
the data from `--screens-data <file>` or `targets.json` `build.screensData` (screen 03: `--screens-data-03`,
`build.screensData03`: the reader run with now 2026-12-07T14:22:40Z). A build with no `screen` export fails each check with
that reason: today's build fails C-101 to C-115 so.

**C-101 to C-114 The fourteen screens.** Covers R-001 and, by screen, R-095 (12, 13), R-096 (04), R-097 (06), R-098 (07),
R-099 (08), R-100 (09), R-101 (14), R-102 (11), R-056, R-063 and R-064 (02, 05, 06, 11). Level 2. Exists: yes
(screens-oracle.mjs; tests in screens.test.mjs). C-1nn judges picture nn: C-101 Now, C-102 one coordinator, C-103 a question,
C-104 away, C-105 one session, C-106 refused calls, C-107 tokens, C-108 find, C-109 hand over, C-110 Now at 1000 px, C-111
stop, C-112 one layer, C-113 every layer, C-114 older. Pass: every expected statement of that screen with its mark, as bound.

**C-101.b What needs him is in view.** Covers R-001. Level 2. To build (ts-S8). Runs: the build on the screens fixture,
1870 x 1050, Now. Pass: the block of what needs him (the headline and its buttons, or "No session is asking you a question")
lies within the first 1,050 px of the page. Reasoning: Now is for seeing what needs him without scrolling (his words: "there
has to be some efficient way of getting to those sessions"); picture 01 draws it first. It takes the place of C-027 on Now.

**C-115 The status words.** Covers R-092. Level 2. Exists: yes (screens-oracle.mjs). Pass: on 01, 12, 13 and 14 the count of
each word (working, asks you, stopped with no report, reported, new report, finished, not known) equals the oracle's.

**C-116 Anyone's Claude Code.** Covers R-103, R-097, R-098. Level 2. To build (ts-S17, from the screen units' tests). Runs:
each screen on a copy of the screens fixture with, in turn, the hook logs, the app's records, the state files and the briefs'
token limits removed. Pass: 0 page errors and 0 panics; every statement the oracle rests on the removed source is not known
or absent, never a value; the others as C-101 to C-114.

#### The level-2 checks that judged the old screen
Not confirmed by a run: `research-tree/build/tool-repair/tr-U15/LEVEL2-FAILING.md` did not exist when this was written, and
level 2 was not run here; each id below comes from the requirement changes themselves. Their bodies are rewritten by the unit
that builds the behaviour they judge; until then they fail on the new Now by design, never by a mechanism added to pass.
- **C-001** rewritten. Steps 1 to 8 (a session open) stand. Steps 9 to 11 become: home is Now; the wheel far away changes the
  layer (to 2 of N, then back to 1 of N) and the view stays Now. Reason: R-002 and R-011 as changed. Body (behaviour.mjs, the
  fix group) by ts-S7, which builds the wheel on Now.
- **C-002** rewritten. On Now the step control changes the layer and `state().level` stays 0; the four views are reached from
  a session's page (One session, Its files) and by keys (Hooks, All sessions), with the wanted states as before from there.
  Reason: R-002 as changed. Body (fp-page.mjs) by ts-S7.
- **C-012** rewritten. (a) stands with a session's page open; (b) to (d) on Now: the wheel changes the layer and never opens
  Hooks or two sessions; the between-two rule (R-012) holds with a session's page open. Reason: R-011 as changed. Body by ts-S7.
- **C-021** rewritten. The baseline's view-0 states (the old All sessions page) are not judged against the old picture's sets;
  Now's content is judged by C-101, C-112 to C-115; the states of views 1 to 3 stand. Reason: R-001 as changed (the approved
  Now draws titles, not codes, by layers). Body (page.mjs) by ts-S7.
- **C-027** retired (`checks/accepted.json`, r58-1014): its floor was the old tool's page height (1,572 px), a floor copied
  from the old tool on a page that is replaced; C-101.b takes its place with a floor from the picture and the use.
- **C-060** rewritten. On the screens fixture: Q1 what needs you now; Q2 what is working; Q3 what happened while you were
  away; Q4 which calls were refused and did they pass later; Q5 find the session about the lost genetics texts typed with a
  wrong letter, and open it. Pass as before. Reason: R-001 as changed.
- **C-061** rewritten. He sees the first working build beside the fourteen pictures
  (`docs/program/session-tool-picture-2026-12-08/shots/`). Reason: R-001.
- **C-062** rewritten. (a) 0 table elements on the replay page (Now and the four views), as before; the two tables he approved
  (05 helpers, 06 a refusal group) are judged by C-105 and C-106, and no table has sessions as rows and hooks as columns.
  (b) as before, with the fourteen pictures as the approved reference. Reason: R-063 as changed.
- **FM-01.picture, OneWord** (fm-more.mjs): a session box holds one of R-092's words as changed (`STATUS_WORDS`,
  first-page-oracle.mjs). Reason: R-092 as changed.
- C-030, C-031, C-090 and FM-01.data are unchanged: they compare the reader's facts, and the first-page oracle of 1 December
  keeps its old six words as a record.

## 4. Reference screenshots (for a person; never pixel targets)

- The approved picture: `round9/shots/level0.png`, `level1.png`, `level2.png`, `level3.png`, `level3-1303.png`.
- Today's tool, `round9/tool/shots/`. Looked at after the last changes (tool/NOTES.md): `panel-file`, `panel-failure`,
  `panel-two-kept`, `wheel-0-where` to `wheel-3-far`, `wheel-5-one-open-far`, `box-1-dragging`, `box-2-view`,
  `box-3-view-with-panel`, `step-1-asks-to-pick`, `labels-hooks-panel-open`, `labels-four-sessions-panel-closed`,
  `level3-file-links`, `level3-file-links-unfolded`, `live-now`. The other shots there are older or were not looked at;
  some show the old foot ("opens in").
- The baseline run retakes every shot of the groups of section 3.A with today's tool into `checks/reference/`, and every
  run of a build takes the same names into `checks/shots/<level>/`, so a person compares like with like.
- The rejected pages, for C-062: `monitor/round8/clickable/final/` and its `shots/`.

## 5. Open facts for the builder (continuing SRS.md section 11)

- **F-09** The hook tests start the hook scripts as processes (seen in all eight files); the variable that swaps in the
  Rust program is added at level 3, not before.
- **F-10** Whether Windows Sandbox is switched on on his PC. Switching it on is an install: his word first (CLAUDE.md
  rule 3). Without it, C-048 and C-049 run under a second Windows user account.
- **F-11** The moment of the main fixture: chosen when it is made, by the counts in section 2.5, and written in
  `fixture.json`.

## 6. The checks at a glance

| Check | Covers | Levels | Exists today |
|---|---|---|---|
| C-001 | R-011, R-068 | 1, 2 | yes, judges |
| C-002 | R-002, R-015, R-068 | 1, 2 | yes, judges |
| C-003 | R-006, R-028, R-067 | 1, 2 | yes, judges (part b to build) |
| C-004 | R-040 | 1, 2 | yes, judges frames over 34 ms |
| C-005 | R-002, R-014, R-017, R-028 | 1, 2 | prints only |
| C-006 | R-003, R-028, R-040, R-071 | 1, 2 | prints only |
| C-007 | R-024, R-026 | 1, 2 | prints only |
| C-008 | R-017, R-018 | 1, 2 | a to c print; d, e to build |
| C-009 | R-017 | 1, 2 | prints only |
| C-010 | R-023 | 1, 2 | prints only |
| C-011 | R-003, R-040 | 1, 2 | prints only |
| C-012 | R-011, R-012, R-068 | 1, 2 | prints only |
| C-013 | R-013, R-014 | 1, 2 | a to c print; d, e to build |
| C-014 | R-013, R-028 | 1, 2 | prints only (record only) |
| C-015 | R-009 | 1, 2 | prints only |
| C-016 | R-009 | 1, 2 | prints only |
| C-017 | R-002, R-004, R-022 | 1, 2 | prints only |
| C-018 | R-007, R-019 | 1, 2 | shots only |
| C-019 | R-016 | 1, 2 | prints only |
| C-020 | R-010, R-014 | 1, 2 | yes, judges (in build.mjs) |
| C-021 | R-001, R-008, R-022, R-070 | 1, 2 | to build |
| C-022 | R-009, R-057 | 1, 2 | to build |
| C-023 | R-009 | 1, 2 | in part |
| C-024 | R-030, R-055 | 1, 2, 3 | page error yes; panic to build |
| C-025 | R-005, R-067 | 1, 2 | to build |
| C-026 | R-004 | 1, 2 | to build |
| C-027 | R-009, R-073 | 1, 2 | to build |
| C-028 | R-007, R-061 | 1, 2 | to build |
| C-029 | R-041, R-071 | 1, 2 | to build |
| C-030 | R-031 | 1, 2, 3 | to build |
| C-031 | R-027, R-073 | 1, 2, 3 | to build |
| C-032 | R-023, R-031 | 1, 2, 3 | to build |
| C-033 | R-032 | 1, 2, 3 | to build |
| C-034 | R-029 | 1, 2 | to build |
| C-035 | R-033 | 1, 2, 3 | to build |
| C-040 | R-044 | 1, 2, 3 | to build |
| C-041 | R-042 | 1, 2, 3 | to build |
| C-042 | R-043 | 1, 2 | to build |
| C-043 | R-045 | 1, 2 | to build |
| C-044 | R-046 | 1, 2 | to build |
| C-045 | R-047 | 1, 2 | to build |
| C-046 | R-020, R-021, R-054 | 1, 2, 3 | to build |
| C-047 | R-048, R-049 | 1, 2, 3 | to build |
| C-048 | R-050, R-053, R-072 | 1, 2, 3 | to build |
| C-049 | R-052 | 1, 2, 3 | to build |
| C-050 | R-034 | 3 | tests yes; the switch to build |
| C-051 | R-034, R-036 | 3 | to build |
| C-052 | R-035 | 3 | to build |
| C-053 | R-058, R-044 (b), R-043 | 1, 2 | yes (rest-read.mjs, 2026-12-08) |
| C-060 | R-001, R-022, R-057 | 1, 2 | a person |
| C-061 | R-001, R-026, R-051 | 1, 2 | a person (him) |
| C-062 | R-056, R-060 to R-074 | 1, 2 | a: to build; b: a person |
| C-063 | R-025 | 1 on | a person, once F-01 is known |
| C-064 | R-021 | 1, 2 | a person |
| C-070 | R-080 | per entry | to build |
| C-081 to C-086 | R-081 to R-086 | 2 | bodies built (pv-plan.mjs); run at level 2's gate |
| C-101 to C-114 | R-001, R-056, R-063, R-064, R-095 to R-102 | 2 | yes (screens-oracle.mjs); no screen exists yet |
| C-101.b | R-001 | 2 | to build (ts-S8) |
| C-115 | R-092 | 2 | yes (screens-oracle.mjs) |
| C-116 | R-097, R-098, R-103 | 2 | to build (ts-S17) |
owner: r58-0039

54 checks: 49 run by the script, 4 by a person (C-060, C-061, C-063, C-064), and C-062 half by each. 23 exist today, at
least in part, as code that drives today's tool or its hooks (C-001 to C-020, C-023, C-024, C-050); 6 of those judge pass
or fail by themselves (C-001 to C-004, C-020, and C-050's tests). The other 31 are to build or are a person's.
Added 2026-12-08: C-053 (run by the script), 55 checks.
owner: r58-1010
Added 2026-12-08 (ts-S1): C-101 to C-116 and C-101.b, 72 checks; C-027 retired (accepted.json); C-001, C-002, C-012, C-021,
C-060, C-061 and C-062 rewritten (section 3.J).
owner: r58-1012

## 7. Tokens
`node research-tree/build/tools/tokens-self.mjs "RSRS"`, run as the last step of this helper:

```
analyse: RSRS requirements with floors | calls 31 | tokens 2.72 M | context now 191.7 K
```
