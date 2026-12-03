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
