# Code map: the session tool's screens (read-only survey, 2026-12-08)

RW = `C:/Users/User/Documents/projects/harness-engineering/docs/program/monitor/round9/rust`. All paths below are under RW unless absolute. Status: complete (Q1 to Q6).

Facts only; "none" means a grep found nothing.

## Q1. Files and line counts

Glue is `RW/glue` (crate `glue`, a Wasm cdylib; `glue/Cargo.toml`). Totals: picture/src about 28,100 lines of Rust (count from the table), glue/src 3,253.

### crates/picture/src/layout (port of draw.js `layoutPicture`; `layout/mod.rs:1-13` lists the order of sections)
| file | lines | does |
|---|---|---|
| mod.rs | 1117 | `layout_picture_with` runs the sections in order (mod.rs:~500-540); `select` (level 2/3 open/group choice, mod.rs:359-408); `path_back` breadcrumb; `header` facts |
| input.rs | 491 | what layout reads: Day/State/Config types, `enum Level` (input.rs:390-400) |
| boxes.rs | 604 | first page's boxes: one box per top session, opening a box shows what it started, one level at a time (boxes.rs:1-3) |
| cards.rs | 1661 | session nodes: card (open/picked) or pill (rest), state chip, helpers, failure badge, `op:` actions beside an opened session |
| tree/mod.rs | 1726 | which sessions are drawn, sizes, wrapped tree, rails, clock down the side, absences and folded quiet stretches (history), one-session chain |
| tree/rails.rs | 11 | rail pitch constant |
| wall.rs | 1279 | the hooks: five groups, tag rows (failed/refused/let through/failed earlier), widths kept frame to frame, wrap, session-to-hook lines |
| lines.rs | 1890 | owner node, lines starter to started session, coloured session-to-hook lines with end marks, waiting line |
| helpers.rs | 607 | one session open at level 2: helper row(s), "+n earlier", parts the helpers touch |
| group.rs | 683 | several sessions opened together at level 2: one sentence on relation, helpers, shared parts |
| files.rs | 798 | level 3: the opened session's files by folder, reads/writes, picked file's links, unfold |
| tracks.rs | 386 | level 3 link lines in tracks beside file columns |
| labels.rs | 230 | level 3 title, link-count sentence, fold/unfold button |
| draw.rs | 976 | the flat draw list (three buffers + string table, FM-15) |
| shapes.rs | 384 | colours, text/tri/dia/check/vline, icon, tag chip width |
| text.rs | 358 | measure, `fit`, `wrap`, time words (`dur`, `hm`, `dayName`) |
| hits.rs | 127 | hit boxes (`HitBox`), anchors, keep areas, bounds (hits.rs:9-95) |
| js.rs | 248 | JavaScript semantics (rounding, min/max with NaN, UTF-16 lengths) |
| parts.rs | 133 | `partIsFile`, `partHasFile`, `quietGaps` |
| error.rs | 23 | layout errors as values |

### crates/picture/src/logic (port of app.js non-DOM logic; `logic/mod.rs:1-24`)
| file | lines | does |
|---|---|---|
| page.rs | 1669 | `Page` state; wheel (620 ms lock), drag to box after 6 px, click, keys (`Key` enum page.rs:61-75, `on_key` page.rs:434), `config()` builds the layout Config (page.rs:926), address/places |
| views.rs | 537 | `PageName` Now/History (views.rs:15), `View` (level/open/group/sel/unfold, views.rs:23), `set_level`, `step`, `wider`, `zoom_in`, `click` by action string (views.rs:329), `drop_box` |
| arrows.rs | 1079 | the arrows of a frame: flight/land/hold/fade, result labels |
| calls.rs | 519 | the day's hook calls and their schedule |
| camera.rs | 410 | fit, floor, keep, picPt |
| clock.rs | 487 | replay clock: step, play, speed, scrub, status-in-force at a minute |
| query.rs | 526 | what a session did by minute m; status at past time; answer/stop overlay |
| jump.rs | 267 | jump list (sessions, hooks, files) |
| aim.rs | 242 | wheel rule (`aim`, aim.rs:43) and dragged box (`box_pick`, aim.rs:83) |
| mod.rs | 90 | module list, `LogicError`, oracle-test helpers |

### crates/picture/src/planview (plan view, owner r58-0039)
| file | lines | does |
|---|---|---|
| mod.rs | 43 | module doc: five screens (group, one session, one part, one step, everything) |
| data.rs | 223 | `Plan` structure the layout reads (from reader plan output) |
| shape.rs | 348 | step marks, folded-part sentence, order worked, links of the group |
| screen.rs | 773 | `Screen` as plain data: breadcrumb, boxes, lines, labels; `View`/`Target` |
| levels.rs | 720 | the five screens laid out at 1870 x 1050 |
| draw.rs | 2751 | Screen into the flat draw list; `LevelState` for the checks |
| draw/tests.rs, tests.rs | 279, 716 | unit tests (oracle: `planview/oracle/{gen.mjs,expected.json,input.json}`) |

`crates/picture/src/lib.rs` (9 lines): `pub mod layout; pub mod logic; pub mod planview;`. Also `crates/picture/oracle/*.mjs` (JS oracles, about 400 lines) and `logic/oracle/*.json,*.cjs` (frozen expected data).

### glue (RW/glue)
| file | lines | does |
|---|---|---|
| src/lib.rs | 2683 | the one Wasm boundary: `update` (lib.rs:1951), `frame` (1962), `input` (1974), `state` (1983), `counts` (1993); struct `Glue` holds Page + data + draw lists; `Glue::render` (1267) calls `layout_picture_with` (1313); `Glue::input` (1509) dispatches by kind; 17 tests from lib.rs:2064 |
| src/planview.rs | 205 | `plan_update`, `plan_open`, `plan_state` (plan view through Wasm) |
| src/statements.rs | 210 | `__tool.statements()`: each statement with mark and record (R-090) |
| src/widths.rs | 155 | font widths for text measure |
| js/glue.js | 591 | loads Wasm, `G.tick` (455), reads draw buffers into SVG elements, `G.wire` pointer/key listeners (516-590), `G.tool` (checks API) |
| js/planview.js | 197 | plan view page: overlay `#planview`, crumbs, Up/One/All buttons, `P` key opens it (planview.js:182-188) |

## Q2. index.html (`RW/app/src-tauri/front/index.html`): 829 lines

The picture is SVG, not canvas: `<svg id="pic">` with layers `#cam > #back, #lines, #arrows, #nodes, #over, #top` (index.html:215-224). The frame loop is `requestAnimationFrame(frame)` (index.html:472-482), which calls `G.tick` (glue.js:455).

| lines | section | DOM or Wasm draw list |
|---|---|---|
| 3-200 | CSS; media queries at 160 (max 1150 px), 187, 189 (max 1000 px: side panel goes under the picture, 42% high) | DOM styling |
| 201-212 | head: title, `#clock`, Now/History `#pages`, `#views` (All sessions, Hooks), `#narrower`, `#where`, Jump button, `#chips` | DOM (hand-written) |
| 213-224 | stage + `<svg id=pic>` + layers | picture layers filled from Wasm draw list |
| 225 | `#side` side panel | DOM (JS built) |
| 227-234 | replay bar: `#play`, `#lab`, `#scrub`, `#speeds`, `#livest`, `#key` | DOM |
| 235-239 | `#sheet` (answer/stop), `#toast`, `#box` (drag box), `#jump`, `#err` | DOM |
| 241 | `window.TOOL_DATA = {...}` (embedded bundled replay data, one very long line) | data |
| 242-320 | `TOOL_INDEX(D)`: indexes, `stateAt(minute)`, `statusAt`, `tokensAt` (259) | JS data layer |
| 321-323 | `TOOL_RAW`, `TOOL_EXTRA` (links, files) | data |
| 325 | `<script src="/wasm/glue.js">` | boot of module |
| 326-329 | error handler; `partIsFile`, `partHasFile` | DOM |
| 346-370 | page state vars; `wrapState` overlays answers and stops on `D.stateAt` | page |
| 372-418 | `sync`, `effects(o)` (what a step asks of the page: askPick, hint, toast, openPart, openAnswer, askStop, openApp, closeSheet, closeJump, closePane, openJump, focus, places), `cmd`, `askPick`, `bar()` | page glue |
| 420-458 | head: `VIEWS` names (index.html:421), `waitFacts` (from `counts`), `failFacts` (reads `[data-ev^="failed|"]` from the picture), `header()` (button states, "Narrower to X", chips) | DOM |
| 463-482 | `tickUi`, `frame(ts)` loop | DOM + Wasm |
| 485-528 | answer, stop, undo: `openAnswer` 491, `sendAnswer` 502, `askStop` 510, `stopNow` 517, `undoStop` 523, `openApp` 528 (not connected) | DOM sheet; state in Wasm via `G.input('answer'/'stop'/'unstop')` |
| 531-660 | side panel: `openPane` 544, `loadPart` 598, `openPart` 605 (file or hook), `openEv` 613 / `loadEv` 621 (failure or refusal), md/code render 570-597 | DOM, fetches `/file`, `/fail` |
| 661-679 | jump box: list comes from `G.input('jump',...)`, choice from `G.input('jumpgo')` | DOM + Wasm |
| 680-702 | button handlers: views, pages, narrower, play, speed, scrub; svg click on `[data-ev]` (chevron `open|`, `failed|`, `refused|`), dblclick opens a part | DOM |
| 704-707 | document keydown: only Ctrl+Enter in the answer box (all other keys are in glue.js:566) | DOM |
| 708-712 | resize observer | DOM |
| 714-740 | live: `loadLive` fetches `/data.json`, `startLive` opens `EventSource('/live')` events `data`, `hook` | DOM + Wasm update |
| 741-797 | `window.__tool` for checks (set, aim, state, counts, statements, perf, schedule, push, drawList, ...) and `applySet` (751) | check API |
| 798-799 | `loadPlanview()` adds `/wasm/planview.js` | plan view script |
| 801-827 | `boot()`: `G.load`, `G.attach`, `G.update`, query flags (`page`, `level`, `open`, `m`, `t`, `paused`, `speed`, `sel`), `G.set`, `G.wire`, rAF; `LIVE = served && !?replay`, `DRY = ?dry` (index.html:336) | boot |

Drawn from the Wasm draw list: everything inside `#pic` (boxes, lines, arrows, tags, marks). DOM: head, replay bar, side panel, sheet, toast, jump box, drag box, and the plan view overlay (`planview.js`, its own `<svg>` filled from a second flat list).

## Q3. The views

Terms: the page has two pages (`PageName::{Now, History}`, views.rs:15) and four levels (`enum Level {All=0, Hooks=1, Session=2, Files=3}`, `crates/picture/src/layout/input.rs:390-400`). Page-side names: `VIEWS = ['All sessions','Hooks','One session','Its files']` (index.html:421). Inside level 0 the first page also has boxes opened in place one level at a time (`OpenedBoxes`, views.rs:109-124, not a Level). The plan view is a fifth, separate thing (`planview::View {Group, Session, Part, Step}`, screen.rs:12-21), not routed through `Level`.

Layout dispatch per view (`layout_picture_with`, layout/mod.rs, from the line `if select(ctx).missing`):
- Same pipeline for every level; each section reads `ctx.cfg.level`: `select` (mod.rs:359-408; levels 2 and 3 open a session or a group, levels 0 and 1 neither); tree (tree/mod.rs:322, 336); wall of hooks drawn when level is All/Hooks/Session (wall.rs:474), compact at All (wall.rs:477), more at wall.rs:554-556; hook lines only when level is not All (lines.rs:1126).
- Level 2 helpers branch: `if ctx.cfg.level == Session && tree.focus.is_some()` calls `helpers::lay_helpers/lay_parts/draw_helpers` (mod.rs:~529-534); several sessions: `group::draw_group` (mod.rs:~536).
- Level 3: `if level == Files && tree.focus.is_some()` calls `files::lay_files`, `files::draw_files`, `tracks::draw_tracks`, `labels::draw_file_labels` (mod.rs:~538-543).
- Breadcrumb per level: `path_back` (mod.rs:~560-580).
- Plan view: separate path: `planview::levels::screen(plan, target)` (levels.rs:92) then `planview::draw::draw` (draw.rs:1515); glue `plan_open` (glue/src/planview.rs).

Hit testing dispatch:
- Click targets are drawn into the draw list as elements with `class="hit"` and a `data-a` action string (hits.rs:1-3; example cards.rs:1146 `act: s:<tag>`, cards.rs:1276 `op:<what>:<tag>`).
- Page listener glue.js:538-546 (`click` on stage) finds `.n.act, [data-a]` and calls `G.input('click', ..., data-a)`; Wasm side glue/src/lib.rs:1555 `"click" => page.on_click(text, ...)` (page.rs:771) then `View::click` (views.rs:329) dispatches on the action prefix: `hooks`, `s:` (open/step in), `t:` (play from minute), `f:` (pick file), `h:`/`p:` (open part pane), `unfold`, `op:` (answer/stop/app). `all`/`hooks` go to `View::switch` (views.rs:219).
- Point-based: wheel and `+` use `aim` (aim.rs:43) over `HitBox`es (`Glue::aim_at`, lib.rs:1819); drag box uses `box_pick` (aim.rs:83), page.rs:791-895. Chevron and `data-ev` clicks are handled before the generic click (glue.js:540-543; index.html:689-696).

How the page asks for a frame: index.html:472 `frame(ts)` runs `G.tick(ts)` (glue.js:455), which calls Wasm `frame(ts, stageW, stageH, now)` (glue/src/lib.rs:1962 -> `Glue::frame` 1457); `clock.step` decides to lay out again; `Glue::render` (1267) builds Config from `Page::config` (page.rs:926) and calls `layout_picture_with` (lib.rs:1313); flag bit 16 in the returned numbers (`f[9] & 16`) means "new picture": glue.js:459-463 then decodes the three buffers into SVG elements. Then `requestAnimationFrame(frame)` again.

What adding one new level/screen in the existing pipeline would touch (by the code, not a design):
- `layout/input.rs`: `Level` enum and its `TryFrom<u8>` (input.rs:390-410).
- `logic/views.rs`: `number`/`level_of` (views.rs:~125-142), `set_level` (166), `step_target`/`step_label`/`step` (232-260), `click` prefixes (329), `zoom_in` (288), `hint_text`.
- `logic/page.rs`: `config` (926), `after_layout` (973), `address`/`apply_address` (681, 718), `on_key` if a new key.
- `layout/mod.rs`: `select` (359), the section branches (~528-545), `path_back` (~560), `header` fields; plus any per-level matches in `tree/mod.rs:322,336`, `wall.rs:474-477,554-556`, `lines.rs:1126`; a new section file in `layout/` (as `files.rs` is for level 3).
- `glue/src/lib.rs`: `input` kinds `"level"` (1588), `"narrower"`/`"wider"` (1605-1609), `state()` (1886), `Glue::set` (1137, reads `level`).
- `index.html`: `VIEWS` (421), `#views` buttons (206-207), `header()` (439-458), `applySet` (751-779), boot clamp `lv = clamp(+(Q.get('level')...), 0, 3)` (806), `#where` text (453).
- Tests: `crates/picture/tests/common/mod.rs` (`check_group`, oracles), `crates/picture/tests/fp_*.rs`.
- A standalone screen on the model of the plan view touches: a new module like `crates/picture/src/planview/` (data, shape, screen, levels, draw), `glue/src/planview.rs` (three exports, outside the frame), `glue/js/planview.js` (own overlay, own `<svg>`), and one line in index.html (`loadPlanview`, 798-799).

## Q4. Elements: does code exist today

a) Opening screen boxes, grouping by state, collapsing finished: PARTLY.
- Boxes per top session with a status word: yes. `box_level` (layout/boxes.rs:92) makes `WorkBox` per top session (boxes.rs:40-66: root, members, holder, status, waits_inside, works_inside); drawn by `cards::box_face` (cards.rs:606), `box_status_line` (682, status word via `status_word` 29 and `status_text` 216), starter tab (565), chevron to open in place (312), failure mark (654), "n waiting inside" note (373-401). `draw_sessions` (cards.rs:1113) places them.
- Grouping by state (sections per state): none. Order is by start (tree/mod.rs `lay_rows`); the only per-state facts are chip counts (`waits`, index.html:422-425) and the `waiting` list for `n`/`p` (page.rs:529).
- Collapsing finished: the rule exists, the drawing does not. `fold` (boxes.rs:217-231) puts finished boxes with nothing waiting or working inside into `BoxLevel.folded` when a level has more than `LEVEL_LIMIT = 4` boxes (boxes.rs:78); tested in tests/fp_boxes.rs:826-846, 1044-1060. A search of `crates/picture/src` and glue for a consumer of `.folded` (other than quiet stretches) found none; no "n finished" box is drawn. Separate: helper counts "n helpers finished" (cards.rs:871-873) and quiet time stretches folded in History (tree/mod.rs:99, 1249-1400).

b) Badge/code (`make_tags`, `crates/reader/src/convert.rs:102-139`): the tag is the replay copy's tag if known, else initials of the first four words of the title (min 2 letters, "XX" pad), made unique with a number (convert.rs:119-136). Shown, in picture: session card tag chip (layout/cards.rs:794-809); pill tag (cards.rs:1023-1026); hover text `quote_tip` (cards.rs:1096-1108); action keys `s:<tag>` (cards.rs:1146, lines.rs:152); line tips "X started by Y" (lines.rs:141-144); group sentence and chips (group.rs:82-205, 371, 431, 484-544); helpers hint (helpers.rs:398); files title and tips (files.rs:322-324, 580; labels.rs:61); tags in hook rows (wall.rs:290-292, 311); `fail` ids (cards.rs:158 `failed|<tag>|<hooks>`). In index.html: sheet header chip and placeholder (491-515), `sessOf(tag)` (488), wait chip `data-ans` (442), `#where` (453), failure sentence (436), `D.sessions[].tag` in data layer (304, 309). The `tag` field is in `layout::input::Session` (input.rs:143).

c) Tokens: in the main picture, none drawn. The data layer has them (`tokensAt`, index.html:259; `tokens` per state, 303-308; reader `Session.tokens`, `tokens_total`, model.rs:246-266) but `layout::input::Session` has no tokens field (input.rs:143-151, `SessionWire` has none). In the plan view: yes. `Tokens {own, helpers}` (planview/draw.rs:112); step detail card draws a total, a bar split own vs helpers (draw.rs:2422-2437: `fill_rect(328,92,240*share,8)`), and " · N tokens" per step (draw.rs:2492-2493); words `tokens_words` (draw.rs:262). Bar on a session/part box in the main picture: none (grep of cards.rs/boxes.rs for bar/progress found nothing).

d) Plan steps drawn (Plan view): yes, planview module. Levels: group (levels.rs:178), session (294), part with steps (338), step up close (444), whole (583); `draw` (draw.rs:1515) with `block` (1713), `session_box` (1965), `part_box` (2190), `step_box` (2296), `step_detail` (2374), `commands`/`band`/`key` (2604, 2646, 2726); step state marks and words (`StepState`, data.rs:108; `state_words` draw.rs:331: done, ticked done never marked started, in progress now, left in progress, dropped, not reached/next). Entered by key `P` (planview.js:182-188), crumbs, Up, One level at a time / Everything at once buttons (planview.js:83-111), `window.__tool.plan(path)` (planview.js:196). Data from `GET /plan.json` (planview.js:63-69; server app.rs:605). No button for it in index.html's head.

e) Levels opened one at a time, wheel, step buttons, Narrower, Esc: yes.
- In-place box levels: chevron click -> glue.js:540-541 -> `G.input('chevron')` (lib.rs:1610) -> `Page::on_chevron` (page.rs:404) -> `OpenedBoxes::chevron` (views.rs:116-130; closes everything below when clicked again; toast "nothing inside" when no children).
- Wheel: glue.js:516-520 -> `Page::on_wheel` (page.rs:411-430: 620 ms lock, in = `zoom`, out = `wider`; Ctrl wheel or no scroll). `+`/`=` zoom at cursor, `-`/Backspace wider (page.rs:469-473; lib.rs:1558-1565).
- Step buttons: `#views` (All sessions, Hooks; index.html:206-207) -> `cmd('click', 0, 'all'|'hooks')` (681) -> `View::switch` (views.rs:219); `#narrower` (index.html:208, handler 683) -> `Page::narrower` (page.rs:398) -> `View::step` (views.rs:253), target by `step_target` (232-243; text "Narrower to X" set in `header()` index.html:450-452; disabled with a reason at level 3 or with a group open).
- Esc: `Page::on_key` (page.rs:434-448): sheet, then jump box, then (when not typing) newest unkept side pane, then one view wider (`wider`).

f) Narrow width (800 px): no separate layout. `max_width(stage_w)` (camera.rs:40) gives the layout `max_w`; the tree wraps rows under a parent when wider than `maxW` and falls to rails (tree/mod.rs:755-760, 945-975, `rails` field 145, rails.rs); picture never drawn under scale `FLOOR = 0.95` (camera.rs:11), past it the stage scrolls; `first_scroll` keeps "You" and the first waiting box in view (tested: tests/fp_first_view.rs:1-114 at 800x600 and 600x800). Page CSS: at max 1150 px the head wraps and `#where`, key `kbd` are hidden (index.html:160-186; `nar` flag at 449); at max 1000 px the side panel goes under the picture, 42% high (189-192). The plan view is a fixed 1870x1050 viewBox, scaled by CSS (planview.js:88).

g) Side panel content kinds (index.html:536-660): `kind` is `file` or `hook` (from `openPart`, 605-609: text of the file via `GET /file`, md or code with line numbers, 570-597), `failure` or `refusal` (`openEv` 613, `loadEv` 621: hook, session, when, what it failed on from `GET /fail`, the hook's file). Not a kind: session detail (a click on a session steps the picture; its detail is the card and the `quote_tip` tooltip, cards.rs:1096). Buttons: Keep, VS Code, File pane, close (537-541). Panes stack up to `floor(stageHeight/230)`.

h) Jump by name: substring, case-insensitive, no exact or starts-with rule. `jump.rs:37-58`: sessions match when `"{tag} {name}"` lowercased contains the query (jump.rs:42); parts match on `"{name} {file}"` (jump.rs:58); empty query matches all sessions; at most 9 items (`MAX_ITEMS`, jump.rs:15); sessions first, then parts with a file. UI: `/` or the Jump button (index.html:661-679, input 668-677: arrows, Enter, Esc).

i) Keys:
- glue.js:566-576 (document keydown, no Ctrl/Alt/Meta) sends every key to Wasm `key` (glue/src/lib.rs:1556-1569): `Escape`, `-` and `Backspace` (wider), `+` and `=` (zoom in at cursor), space (play/pause, not live), `ArrowLeft`/`ArrowRight` (minute -/+ 1, not live; when a box is focused they nudge the box instead, page.rs:~455-465), `ArrowUp`/`ArrowDown` (nudge a focused box only), `n`/`p` (next/previous waiting box, focus it), `/` (open jump). Enter and Space on a focused box act as a click (glue.js:569-573). Tab focus on a box (glue.js:558-564).
- index.html:671-677 jump input keys (ArrowDown, ArrowUp, Enter, Escape); index.html:704-707 Ctrl/Cmd+Enter sends the answer.
- planview.js:182-188 `P`/`p` opens the plan view (also fires with glue's `p` = previous waiting box: two listeners, one key); planview.js:108-111 inside the overlay Escape closes, Backspace goes up.

j) Answer box, stop, undo, receipts: yes except receipts. Sheet `#sheet`: `openAnswer` (index.html:491-501: ask, report quote, textarea, quick answers "Go on / Hold on / Show me first", Answer; Ctrl+Enter), `sendAnswer` (502-509: live posts `POST /outbox` kind `answer`, toast says nothing carries it into the app yet; replay keeps it in `answered` and `G.input('answer')`), `askStop` (510-516: "Yes, stop / Keep it", counts running helpers), `stopNow` (517-522: live `POST /outbox` kind `stop`, toast with Undo button 8 s), `undoStop` (523-527: kind `undo-stop`), `openApp` (528: toast "not connected"). Buttons `op:answer|app|stop` come from `draw_focus_ops` (cards.rs:1250-1300, only for a session in view; Answer only when status waits for you; Stop only when going). Server routes `POST /outbox` (crates/server/src/guard.rs:304, outbox.rs, answer.rs). Receipts: no code with that word (grep of `receipt` over RW .rs/.js/.html: none); the only confirmation is the toast text (index.html:506, 520).

k) History and replay at a past minute: yes. `PageName::History` (views.rs:15); Now/History buttons (index.html:204; `cmd('page')` 682); replay bar with Play, scrub, speeds (index.html:227-234; handlers 684-688; `G.input('scrub')` lib.rs:1637); `Clock` (logic/clock.rs: `step` 143, `scrub` 226, `set_page` 231, `play_from` 266, status in force at a minute `status_in_force` 50, `statuses_at` 128); layout side clock with absences and folded quiet stretches in History (tree/mod.rs:1073-1400; `cfg.history` set page.rs:~930); past-state query (query.rs: `hook_pass`, `failed_earlier`, status at past time). Tests: tests/fp_history.rs (6), fp_history_lines.rs (2), fp_times.rs (7). Boot flags `?page=history&t=HH:MM` or `&m=` (index.html:804-808).

l) Failure marks, tags on hooks, refused calls: yes. Wall of hooks with tag rows per hook (`failed`, `refused`, `passed`, "failed earlier"; wall.rs:280-312, `gate.rows`); marks on sessions: failure badge on card/box (cards.rs:157-168 `open_failed`, 654 `box_failure_mark`, `failed|<tag>|<hooks>` data-ev), hook lines with end marks (lines.rs); header facts `fail_tags` (layout/mod.rs:596); arrows with result labels "failed/refused" on the two most important calls per hook (logic/arrows.rs:1-6); page: failure chip `failFacts` (index.html:427-438), click opens the failure/refusal pane (689-696, 613-660). Data: `Mark {tag, part, result}` (input.rs:379).

m) Helpers of a session and their labels: yes. Data `Helper {id, kind, model, start, end, parts}` (input.rs:271). Card shows "n helpers running / helper finished" (cards.rs:~855-880). Level 2: one row, finished label `"{kind} · {model}"` (helpers.rs:127-132), running ones show kind and model on two lines (helpers.rs:136-140), caption "running now" (helpers.rs:122), "finished" (helpers.rs:530), "+n earlier" fold; parts they touch (`lay_parts`, helpers.rs:214); several sessions: group.rs:371-431 rows with "Helpers X has started".

n) A session's written files: yes at level 3. `FileFacts` (input.rs:451), `FileUse`, `ReadWrite {read, write}` (466); `files::lay_files` (files.rs:236) sets `writes` per file (files.rs:360-361); write marker and tooltip "X or its helpers wrote to files here today" (files.rs:578-580, 615, 719-721); folders (`folder_of` files.rs:100); picked-file links, `unfold` for files not used (labels.rs). Level 2 shows the parts the helpers touch (helpers.rs:214) but not as written files.

## Q5. Tests

Counts are `grep -c "#\[test\]"` per file (Rust) or `^test(` (node).

crates/picture/tests (107 tests in all; common helpers in `tests/common/mod.rs`, 1774 lines, 0 tests): fp_boxes.rs 16, fp_layers.rs 14, fp_say.rs 14, fp_join_boxes.rs 7, fp_times.rs 7, fp_history.rs 6, fp_waits_starters.rs 6, layout_cards.rs 5, fp_first_view.rs 4, layout_tree.rs 4, fp_lines_from_him.rs 3, layout_core.rs 3, layout_lines.rs 3, fp_history_lines.rs 2, layout_hooks.rs 8, layout_files.rs 1, layout_group.rs 1, layout_helpers.rs 1, layout_tracks.rs 1, layout_whole.rs 1.
Unit tests inside picture/src (167 tests, `#[cfg(test)]`): logic/page.rs 17, layout/lines.rs 16, logic/query.rs 15, layout/mod.rs 14, layout/js.rs 11, layout/cards.rs 11, layout/draw.rs 10, layout/text.rs 9, planview/draw/tests.rs 7, logic/views.rs 7, planview/tests.rs 6, then 5 or fewer in camera, wall, tree, shapes, clock, files, calls, arrows, tracks, parts, hits, jump, aim. Oracle data: `crates/picture/oracle/*.mjs`, `logic/oracle/*.json`, `planview/oracle/*.json`.

glue: tests in `glue/src/lib.rs` 17 (from lib.rs:2064; for example `a_wheel_in_then_out_changes_the_view` 2181, `the_jump_list_the_pushed_calls_and_the_aim_answer` 2232, `every_statement_of_the_page_has_its_mark_and_record_...` 2586), `glue/src/statements.rs` 4, `glue/src/widths.rs` 2; `glue/tests/ended_kept.rs` 2, `fp_waits_counts.rs` 1, `fp_waits_starters.rs` 2, `planview.rs` 5.

Node tests of page logic: none in glue/js and none under `app/`. Node tests under RW: `crates/picture/oracle/fp-oracle.test.mjs` 4 (checks oracle files), `plugin-test/relay.test.mjs` 9 (relay plugin, not the page).

Page suites (outside RW, `docs/program/monitor/round9/migration/checks/`):
- `pages.test.mjs`: 80 lines, 29 tests (`test('C-0xx: ...')`, lines 41-72). It is a break-it suite: each test injects a broken script into today's page (`ctx.inject`, drive.mjs `setInject`), runs the page check `PAGE[id]` from `page.mjs`, and asserts the check fails (`wantFail`, pages.test.mjs:29-36). Fixtures: `makeSample` into a temp folder (line 16). 20-minute run (header line 6). Not covered: C-001 to C-004, C-024 (they run `tool/src/shoot.mjs`).
- How the page is driven (drive.mjs:1-13): headless Edge over its debugging port 9341; target server on port 7419 (or the build's address; lanes 2 to 4 take free ports and run the Rust program as a real window, SESSION_TOOL_LANE); `replay(ctx)` opens `?replay&paused=1&t=03:29&dry=1`; `live(ctx, fixtureDir)` runs live on a fixture. Checks then call `window.__tool.set({page, t, level, open, paused, speed, instant, ...})` (index.html:751-779) and read `window.__tool.state()/counts()/statements()/perf()/drawList()` (index.html:780-796) and the DOM; example run at page.mjs:92-98 (`{page:'now', t:'03:20', level:0, paused:false, speed:10, instant:true}` then levels 1, 2 open BR1, 3, 0; size 800x600 via `d.size`).
- Others: `fp-page.test.mjs` 7, `l2-page.test.mjs` 7, `pv-plan.test.mjs` 12 (plan view checks C-081 to C-086), `first-page-data.test.mjs` 5, and more `*.test.mjs` in that folder (floors, lanes, attach, bodies, l2-baselines, l2-sets) not counted here.

How a picture-crate test is written (example `crates/picture/tests/fp_layers.rs`): helpers build a `Day` and `State` from planted sessions (fp_layers.rs:98-139), a `Config` (140-148), call `layout_picture(&Ctx{day, state, cfg, files, measure:&ApproxMeasure}, &mut Memory::default())` (150-165), then assert on `Picture.boxes` (kinds, `at` bounds) or decoded layers via `p.list.decode(Layer::Lines)` (fp_layers.rs:~184). Example asserting on layout: fp_layers.rs:235-240 `draws_one_box_per_session_he_started_or_whose_starter_is_not_known_or_not_on_show` (`assert_eq!(tags(&p), sorted(TOP))`). Example on the first-page box rule: fp_boxes.rs:840-849 (`leaves_no_more_than_the_limit_once_folded`). Example on the draw list vs JavaScript oracle: layout_core.rs:8-10 (`common::check_group("core")`, compares with `oracle/*.mjs` output of draw.js).

## Q6. What the picture crate reads of the data

The picture crate does not depend on `crates/reader` (picture/Cargo.toml: dependencies `serde`, `truth` only). It reads its own structs, parsed from the page's data JSON (the reader's `ToolData`, serialized to `/data.json` and shaped as `TOOL_DATA`); the glue holds the parsed day (`Data`, glue/src/lib.rs:248) and passes them in.

Layout input (crates/picture/src/layout/input.rs):
- `Day` (input.rs:19): `wk_day`, `day_names`, `sessions: Vec<Session>`, `parts: BTreeMap<String, Part>`, `away: Vec<Away>`, `take_overs: Vec<TakeOverFact>`, `session_files: Vec<SessionFiles>`.
- `Session` (143): `id`, `tag`, `name`, `times: Times` (196; start/end or not known), `segs: Vec<[f64;2]>`, `helpers: Vec<Helper>` (271: id, kind, model, start, end, parts), `waits: Vec<Wait(from, to, report)>` (267), `joined`.
- `Part` (283): `name`, `group`, `file`, `dummy`. `Away` (296): `left`, `back`.
- `State` (304) at one minute: `clock`, `day`, `counts: Counts{working, helpers}` (315), `sessions: Vec<SessionState>`, `marks: Vec<Mark{tag, part, result}>` (379).
- `SessionState` (323): `id`, `tag`, `state` (word), `step`, `wait: Option<WaitNow{from, report}>` (372), `helpers_running`, `helpers_done`, `marks`, `stopped`, `since`, `status: Known<Status>`, `starter: Known<Starter>` (both from `truth`, with how known).
- `Config` (418): now, level, open, group, history, max_w, sel, unfold, hook_pass, fired, failed_earlier, files_of, places. `FileFacts` (451; `FileUse`, `ReadWrite{read, write}`, `Links`, `Link`), `Memory` (486), `TakeOverFact` (119), `SessionFiles` (78).
- Also `Readings` (layout/mod.rs, read times and source ages for the hooks block) and the first-page `TookOver` (boxes.rs:83).

Fields of the reader's `Session` that the picture never receives: `model`, `plan`, `steps` (as a list; the layout reads only `step` text from state), `tokens`, `tokens_total`, `owner` (reader model.rs:246-266 against input.rs:143-151). Status and starter come from the reader's `first_page`/`status_times` facts via the glue (glue/src/lib.rs:272 `SessionFacts`, `Glue::state_in_force` 718).

Plan view input (crates/picture/src/planview/data.rs): `Plan {made, group, structure: Group{links, leaving, two_parents}, sessions}` (data.rs:9-23), `Session` (62), `PlanSteps` (97), `Step` (128), `StepState` (108), `Part` (176), `Carried` (194), `SeqEvent` (207), `WorkEdge` (216); plus `draw::Facts` with `Tokens {own, helpers}` (draw.rs:97-117). Produced by `crates/reader/src/plan.rs` (2450 lines) and served at `GET /plan.json`.

Not tested or not read here: no code was run; counts come from grep; "no consumer of `BoxLevel.folded`" is from a grep of `crates/picture/src` and `glue`, not a call-graph check.

Tokens: read: tool screens code map | calls 50 | tokens 5.44 M | context now 165.8 K (over the 4 M limit of the brief)
