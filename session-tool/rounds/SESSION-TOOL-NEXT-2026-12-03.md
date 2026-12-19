# Session tool: what is open after 3 Dec 02:20 (written by session 1e12e9ae at 98 % of the weekly limit)

The weekly meter read 98 % (all models) and 86 % (Fable) at 02:15 on 3 Dec; it resets on 7 Dec 12:00 UTC. Work stopped
here for that reason, not because it was finished. A fresh session picks up from this file.

## His words, 3 Dec about 02:15, unedited (they outrank this file)

"First of all, the tool has a few issues when it drag boxes around. They have a, they overlap on other boxes. They come
behind them here and there. It becomes an issue. And I wanted the panel to be like zoom in, zoom out type shit, like not
what you think, but like okay, ignoring that. Plus, when I'm dragging a node, it's very slow. Plus the overlap thing, and
I also need a Mac installer for this. And tell me the rules that you've set up for this. I think the rules may have
issues, and I want to see them for myself so that I can actually review what the rules are. And why is it so slow? After
all that testing, why was it so slow? That was a bit annoying to see. And yeah, just do this for now."

## Done and pushed on bilal/build (pull request 9)

- The first page covers the 24 hours before now and brings every recorded starter (r58-0086; reader `convert.rs`,
  `snapshot.rs`, `js.rs`; picture `layout/boxes.rs` `on_show_set`, and its three callers).
- Started outside a project (the Start menu starts it in its install folder) the program takes the repository whose
  sessions were written last (`server/src/app.rs` `last_project`, `repository_of`, `has_sessions`; `app/src-tauri/src/main.rs`
  `options`). Seen on the real window from the Start menu: five boxes he started, six with starter not known.
- Installed for him in `%LOCALAPPDATA%\session-tool`; the installer is `C:/rust-work/target-l2-gate-3/release/bundle/nsis/`.
  The old test copy in `C:/rust-work/install-test-l2-fix-layout` is unused and still on disk.
- His settings file (`%LOCALAPPDATA%\dev.harness.session-tool\page-settings.json`) held box places written by check runs
  (`__checks_kept`); backed up beside it as `.before-2026-12-03.bak` and emptied. The checks on lane 1 write into his
  real data folder: that is a fault of the checks, not repaired.

## Open, in his order

1. **Dragging a box is slow.** Read from the code, not measured: `logic/page.rs` `on_move` puts the box's new place and
   sets `dirty`, so every mouse move lays the whole picture out again and redraws it; the place is saved only at the drop
   (`on_up` sets `places_dirty`), so the settings save is not the cause. To do: measure one drag frame on the real window
   first, then move only the dragged box and its lines while the drag lasts and lay out once at the drop. Not checked:
   whether any check times a drag (C-006 and C-011 time the Now view at 10x).
2. **A dragged box overlaps other boxes and goes behind them.** `on_move` already passes the place through
   `held_place`; what that rule holds and where it lets an overlap through was not read. The classical problem is node
   overlap removal in graph drawing; borrow that, do not patch cases.
3. **Zoom in and out of the picture.** He said to leave it for now.
4. **The rules, shown to him as a page he can review.** Which sessions are on the page, what a top box is, when boxes
   fold, the status words, starter known or not known, joins, take-overs, the waits count, which project. Take them from
   the code's own module comments (`layout/boxes.rs`, `reader/src/status.rs`, `starter.rs`, `takeover.rs`, `snapshot.rs`
   `join_files`) and say for each what was and was not checked. Plain words, no paths or unit names on the page.
5. **A Mac installer.** Cannot be built on this PC: the bundle needs macOS. It also needs a port, not only a build: the
   server resolves paths in Windows form (`guard::win_resolve`, `dash`), reads the desktop app's records under the
   Windows app-data folder, and takes the home folder from `USERPROFILE`. A build machine (a Mac, or a hosted macOS
   runner) is an install or outside service: his word first.
6. Six boxes say "starter not known" (yesterday's session-tree sessions): not looked into.
7. The tool shows one project at a time, not every project of his sidebar.
8. `Info.open_wait` in `reader/src/convert.rs` is no longer read (a compiler warning): remove it with the next change.

## Found 3 Dec 02:40: why six boxes say "starter not known" (investigated, nothing changed)

His words: "How could the starter possibly not be known? ... someone started the session, right? ... The algorithm
behind it probably has flaws."

Observed on the running tool's data (`/data.json`): all six carry `records_disagree`, both places being line 1 of the
session's own file. That line is one `derived-from` record that names TWO sessions with `via: launch` (592bd563 names
f0150aac and 34bdbece; 14ebeca7 the same two; 0a4f6d29 names 1b7426f3 and 89f78c7f). `reader/src/starter.rs` takes two
named sessions for two rival starters and gives not known. In the pair checked they are not rivals: f0150aac is
recorded as started by 34bdbece, both titled "Harness engineering remaining work", 34bdbece started by him. So the
record does say who started the session; the rule assumes a launch record names one session.

Not established: what the order of the entries means (hypothesis: the first is the session that launched it, the rest
the line it came from; f0150aac, the later file, is first), whether 1b7426f3 and 89f78c7f are related the same way, and
how many sessions overall carry such a record. Settle the record's meaning on every such file before changing the rule.

## His words, 3 Dec about 02:50, unedited (on the drag; they outrank the list above)

"Stop jumping straight to fixing it. You have to first investigate, analyze, and hypothesize whether your actual
analysis is correct or not. Okay. And I told you to tell me the rules as well."

"Also, if the move doesn't fit, it pushes the other node and like makes space for it instead of overlapping. Like that
would be a better thing. And if every mouse move lays out and redraws the whole picture, then I mean, there's a pretty
good solution to that if you think on it right now. We don't really have to draw out the whole picture. Hope."

## The drag design that follows from them (reasoned by 1e12e9ae; nothing built, nothing measured)

Order: measure one drag on the real window first (time of the move step and of the frame), so the cause is a
measurement and not a reading of the code. Then:

1. While a box is held, no layout of the picture. The step computes only the held box's place and the boxes it pushes;
   the page moves those boxes by their transforms and redraws only the lines that end on them. The whole picture is
   laid out once, at the drop. (What diagram editors do; the page already places each box by a transform.)
2. A box that is in the way is pushed, not overlapped: along the direction of least overlap, and a pushed box pushes
   the next one in turn. The classical problem is node overlap removal; the interactive form is the one grid dashboards
   use. Pushed boxes are placed from where they stood when the drag began, each frame anew, so they come back when the
   held box moves away; their new places are kept only at the drop.
3. The edges of the page still hold: where the pushed boxes have no room left, the held box stops, as now.
4. One rule for every box, the Hooks box included (today only session boxes are held).
5. Saved places are checked by the same rule whenever the layout changes, so a place saved under an older layout
   cannot leave two boxes on each other (seen 3 Dec: the Hooks box on a session box).
6. The held box is drawn above the others while it is held.

## Measured 3 Dec about 03:05: why a dragged box is slow (his "Measure now only"; nothing changed in the tool)

Measured on the installed program's own window through WebView2's debugging port (scripts in this session's
scratchpad: measure-drag.mjs, measure-drag2.mjs), first page, 11 boxes, window 1600 by 1000, a 240 Hz screen.

- The hypothesis written above (every move lays out and redraws the whole picture, and that is the cost) is REFUTED at
  this size. Frame time 4.2 ms at rest and 4.2 ms during the drag (median, p90 and max within 0.2 ms); the frame step
  that lays out and draws took 1.0 ms median, 2.2 ms at most; the move step 0.1 ms; no long task.
- What is slow is the box, not the frames. Dragged straight up into free space at one pixel a frame, after 60 frames
  (250 ms) the pointer was 59 px away and the box had moved 5 px; held still, it arrived (57 of 59 px) within 90 more
  frames. To the right the same: pointer 118 px, box 10 px, then 115 px after holding still.
- Cause, in the page's style sheet (`app/src-tauri/front/index.html` line 44): every box has
  `transition: transform .5s cubic-bezier(.3, .1, .2, 1)`. Each mouse move sets a new place and the half-second glide
  starts again from its slow beginning, so the box trails the pointer until the pointer stops. The glide is meant for
  boxes moving to a new layout; it also applies to the box in his hand.
- So step 1 of the design above ("no layout while a box is held") is not needed for speed at this size; not measured on
  a level with many more boxes. What is needed: the held box follows the pointer with no glide; boxes it pushes may glide.
- In the drag across other boxes the box also stopped short (pointer -219, 170; box -132, 86, unchanged after holding
  still): the hold rule, as designed today.

## His words, 3 Dec about 03:15, unedited

"We need better games than this. And if removing the glide would make it not so smooth, we still need it to be smooth,
bro. This has to be a high-end, high-quality product. Come on, investigate more, figure it out."

## Second measurement, 3 Dec about 03:25: a 40-second drag in a slow circle (measure-drag3.mjs; nothing changed)

- No stall from the page's own work in 40 s: no long task; the frame step 0.9 ms median, 1.4 ms at the 99th percentile,
  2.4 ms at most.
- A wall nobody is told about: the box of the top row would not move up at all (pointer 69 px up, box 0 px; sideways it
  followed, 35 of 35 px). The hold rule keeps a box "not above or left of what the layout drew"; read with the
  measurement, a top-row box can never go up and (not measured) a leftmost one never left. To the hand this is a box
  that does not answer.
- Frame pacing differed between the two runs with the same page work: about 240 frames a second in the short run
  (4.2 ms a frame), about 65 a second in this one (2,588 frames in 40 s, worst gap 21 ms). The cause is outside the
  page's code and NOT established (the window not in front, or which screen it was on). To settle before judging
  smoothness on his screen.
- No live data update reached the page in those 40 s, so what an update costs during a drag is not measured.

## What a smooth and exact drag needs (reasoned from the two measurements; nothing built)

The glide is not what makes a drag smooth. A held box is smooth when it is drawn at the pointer once per screen frame:
the hand moves continuously, so the box does. Easing the held box only adds distance between hand and box (measured:
5 px moved for 59 px of hand). Smoothness is needed where a place JUMPS: a pushed box, a box let go, a new layout.

1. The held box: at the pointer every frame, no easing. Picked up with a small lift (shadow and scale over about a
   tenth of a second) and drawn above the others.
2. Pushed boxes: they get a new target every frame while the held box moves. The page's glide is a CSS transition; a
   transition that is given a new target starts again from its slow beginning, so pushed boxes would crawl exactly as
   the held box does today. They need a follower that keeps its speed when the target changes: a critically damped
   spring stepped in the frame step the page already runs (the standard answer for animations that are interrupted).
3. Letting go: the box settles into its final place with the same spring, fast at first.
4. A wall gives, then returns: past a limit the box follows with growing resistance and springs back when let go, so a
   limit reads as a limit and not as a box that stopped answering. With push-aside (the design above) most walls go:
   what remains is the edge of the page.
5. The half-second glide stays for what it was made for: boxes moving to a new layout when nothing is held.
6. A live update that arrives during a drag must not move the held box or drop it (not measured; to check when built).

## Built 3 Dec about 14:40: the drag (his "fix and give me the mac installer"; record r58-0088)

Built, installed for him and measured on the real window (scripts in the session's scratchpad: measure-drag4.mjs,
shot-drag.mjs): the held box at the hand (0 px behind at 8 of 8 samples), a box in the way pushed aside with no overlap
and back when the hand leaves, the page's limit giving 31 px for 120 px of pull and back when let go, frames 4.2 ms
median and 4.4 ms at most. Code: `logic/page.rs` (`drag_places`, `clear_way`, `way_off`, `Grab`), `glue/js/glue.js`
(`liftHeld`, `follow`, `stepSprings`, the lines while held), three style rules in `front/index.html`.

Open on the drag:
- Saved places are not checked again when the layout changes (item 5 of the design above).
- In a crowded spot one drag pushes several boxes, each by its own shortest way (seen: four boxes moved, one from the
  top row to under the second). No box lies on another and all come back, but it is busy. The objective to borrow is
  the least total movement (overlap removal as Dwyer, Marriott and Stuckey state it), not the least per box.
- A first follow-up tweak (pushed boxes moved off the Hooks box after the push) left two boxes exactly on each other;
  replaced by "each box moves once, clear of everything already placed". A test covers a chain of three with a box that
  cannot move.
- Lines are drawn to a pushed box's new place at once while the box itself takes about a tenth of a second to arrive.
- The frame rate of the second measurement (65 a second) was not seen again: 240 a second in both runs after the build.

## The Mac installer: what it needs (scanned 3 Dec; nothing built)

- It cannot be built on this PC: a Mac bundle is built on macOS. From here the only way is a hosted macOS runner on his
  GitHub account (a workflow file in the repository; a private repository pays macOS minutes at ten times the rate):
  an outside service, his word first.
- The code uses no Windows-only library (no `windows` or `winapi` dependency; the few `cfg(windows)` places have a
  `cfg(not(windows))` twin). What is Windows-shaped: the server resolves every path with `guard::win_resolve` (six
  uses in `server/src/app.rs`, six in `guard.rs`, whose file fences are written for Windows paths); the desktop app's
  records are looked for under `<home>/AppData/Local/Claude-Data` (`reader/src/lib.rs`), and where the Mac app keeps
  them is not known here; the bundle target is `nsis` only; the window's debugging port and its embedded page view
  are WebView2's.
- Nobody here can run a Mac build: the teammate's first start is its test. Unsigned, macOS asks him to allow it by hand.

## Built 3 Dec about 16:15: the Mac disk image (his "Yes, build on GitHub"; record r58-0089)

- The repository is public, so the hosted Mac machine costs nothing. Build file `.github/workflows/session-tool-mac.yml`;
  it runs for a push to the side line `bilal/mac-build` (kept for that, it is the trigger) or by hand.
- Run 47092073709 was cancelled at once: the machine label `macos-14` is retired. Run 47092189672 on `macos-latest`
  built it at the first full try: `session-tool_0.1.0_universal.dmg`, 7.9 MB, for both kinds of Mac, signed ad hoc
  (no Apple certificate). Rust 1.100.0 from the workspace's own toolchain file.
- The port so far is two changes: off Windows `guard::win_resolve` resolves paths the system's own way
  (`posix_resolve`), and the desktop app's records are looked for under `Library/Application Support`.
- NOT TESTED: nobody has started it on a Mac. Read from the code, not seen running: whether the page fills (session
  folders by `dash` of a Mac path), whether the desktop app's records are found (their Mac place is a guess; without
  them starters come from the session files alone), the file fences in `guard.rs` (written for Windows paths: opening a
  file from the page may be refused), opening an editor, the hook logs. The teammate's first start is the test: what he
  sees on the first page, and any error line, come back here.
- To allow it on the Mac: open the disk image, drag the program to Applications, then right-click it and choose Open
  (once). If macOS says it is damaged: `xattr -dr com.apple.quarantine /Applications/session-tool.app` in Terminal.
