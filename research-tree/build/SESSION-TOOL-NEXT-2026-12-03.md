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
