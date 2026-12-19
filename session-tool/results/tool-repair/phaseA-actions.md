# Phase A: actions and build, read-only facts (6 items)

Root `R` = `docs/program/monitor/round9/rust`. `index.html` = `R/app/src-tauri/front/index.html` (829 lines; line 241 is a
222 KB inline replay, never print it). Read only; no file but this one changed. Owner's order of repair, step 1 and 3:
`research-tree/build/briefs/TOOL-REVIEW-2026-12-07.md` lines 123-133; his later answer (lines 155-160): code tests only,
no reviewers.

## Shared facts and file collisions

- index.html is one inline IIFE script (lines 332-826), no module exports, no JS test harness. Every test of the page is
  browser-driven: `docs/program/monitor/round9/migration/checks/{drive,page,l2-page,pages.test}.mjs` run headless Edge
  against a built program (pages.test.mjs says about 20 minutes). So new page logic should live OUTSIDE the IIFE in a plain
  script (e.g. `R/glue/js/receipt.js`, served like glue.js: `build.rs` GLUE_SCRIPTS and `app.rs` serve_wasm / WASM_* consts
  name scripts one by one, so a new script is a 3-place edit) and be tested in node with `node --test`. Anything left inline
  can be tested only by the Edge drive, or by extracting the `<script>` text and running it under `node:vm` with a stub
  DOM (boot() first awaits G.load(WASM), so that is impractical).
- Files touched by more than one item (one writer each):
  1. `index.html`: A1, A2, A3, A5. Order suggestion A5 (replay at 241/805) -> A2 (startLive 730-738, bar 413-418) -> A1+A3
     as ONE unit (both rewrite openAnswer 491, sendAnswer 502, stopNow 517, undoStop 523, post 489).
  2. `crates/server/src/answer.rs`, `guard.rs`, `outbox.rs`: A1 (server wait check) and A3 (receipt ids): one writer.
  3. `crates/server/src/app.rs`: A2 (stream_live 645-661, only if tick fields change), A3 (hub reach into Relay, line 416
     builds Relay before the hub), A6 (serve_wasm 299-336, include_bytes 290-296), A5 (only if the replay becomes a route).
  4. `crates/server/src/live.rs`: A2 (tick/data fields) and A3 (a `receipt` hub event).
  5. `app/src-tauri/src/main.rs`: A3 only (port, ~278-283). `build.rs`: A6 only. `plugin/hooks/relay.mjs`: A3 only.
  6. `crates/picture/src/layout/cards.rs` draw_focus_ops: A1 only. But the wasm pair `front/wasm/picture*.{js,wasm}` is a
     committed build OUTPUT of `glue`+`picture`, nothing rebuilds it (A6), so an A1 picture edit is invisible to the page
     until the pair is rebuilt by hand: land A6's freshness check first or with A1.
- An existing test pins today's reply: `crates/server/tests/relay.rs` (~line 79) asserts the outbox reply ends with exactly
  `{"ok":true,"queued":true}`, and (~line 128) that the relay log types are exactly `["queued","delivered","report"]`.
  A3 should only ADD fields to the reply and extend these asserts, not weaken them (floors R-025, R-026 in the migration
  requirements file, lines 357-370; checks C-007, C-061, C-063).

---

## A1 No live Answer or Stop from History (O1)

### Facts
- `index.html:338` `LIVE = SERVED && !Q.has('replay')`: a constant of the URL, true for BOTH pages (Now and History)
  whenever the page is served. Nothing looks at `page` before posting.
- `index.html:351` `page` is a page variable set from the picture module; History uses the same sheets.
- `index.html:491-494` `openAnswer(tag)`: tests `D.stateAt(m)` for `state === 'waiting'`, with `m` the replay clock. In
  History `m` is a past minute, so a session that waited then opens the Answer sheet although it waits no longer.
- `index.html:502-509` `sendAnswer`: if `LIVE` -> `post({kind:'answer', session:s.id, text})`. The body has no wait id, no
  `from`, no turn id, no page, no minute.
- `index.html:517-522` `stopNow`: `{kind:'stop', session:s.id, text:''}`; `:523-527` `undoStop` posts `undo-stop`, result
  ignored.
- `index.html:442` chip with `data-ans` calls `openAnswer`; `:654-657` sheet click handlers; `:706` Ctrl+Enter; `:393-394`
  `effects(o)` opens `openAnswer` / `askStop` from the picture module.
- `crates/picture/src/layout/cards.rs:1250-1275` `draw_focus_ops`: offers `answer` when the status is WaitsForYou, `stop`
  when `going(...)` or the box is going; `ctx.cfg.history` is read only at `:1311` to draw times. The status is the one AT
  the history minute, so History draws Answer and Stop buttons for a past state.
- `crates/picture/src/logic/views.rs:382-390`: `op:answer|stop|app` clicks become `Effect::OpenAnswer|AskStop|OpenApp(tag)`
  whatever the page; `glue/src/lib.rs:1077,1080` forward them.
- Server: `crates/server/src/guard.rs:304,316-320` routes `POST /outbox`; `crates/server/src/outbox.rs:44-83` `queue_then`
  accepts any `{kind, session, text}` (kinds answer|stop|undo-stop|prompt); checks JSON shape, same-site (`guard.rs
  same_site`), size 65536 UTF-16 units. It never reads the feed, so it cannot know whether the session waits now.
- `crates/server/src/answer.rs:148-176` `accept_inner`: key = first 8 chars of the id (`session_key`, `KEY_CHARS` 8); two
  sessions sharing an 8-char prefix are one key. No wait id, no turn id. `relay.mjs` submits the answer as his message when it
  next polls ("waits until the session is idle") and a stop calls `$.turn.abort` on whatever main turn runs at poll time, not
  the turn the click was made for. EXPIRE_MS 60 s, STOP_HOLD_MS 8.5 s (answer.rs lines ~33-38).

### What changes
- Picture (the real fix): `cards.rs draw_focus_ops` leaves out `answer` and `stop` when `ctx.cfg.history` (keep
  "Open in the app", it is not wired, see A4). Rebuild the wasm pair (A6).
- Page: `openAnswer`, `askStop`, `stopNow`, `sendAnswer` refuse unless `page === 'now'` and the session's status NOW (not at
  `m`) allows the action; toast "History is a record; answer from Now".
- Server: accept optional `wait` (the wait's `from`) in the body; `outbox.rs`/`answer.rs` check that the session's latest
  reading still shows it waiting (resp. going), else reply 409 `{ok:false,reason:"not waiting now"}`. Needs the feed's
  per-session status in a form the server can look up (today `Feed.data` is finished JSON text; a small per-session map kept
  by `live.rs read_once` is the cheaper route).
- Mod (optional): carry the turn id the click saw so a stop aborts only that turn.

### Fail-first test
- `crates/picture/tests/fp_history.rs` (already builds `history: true`, line 78): one session waiting at minute m, history
  true; assert the draw list holds no put with key `op:answer` or `op:stop` but holds `op:app`; same day with
  `history:false` holds `op:answer`. Fails today.
- `crates/server/tests/relay.rs` new test: server whose feed shows session `9c62e3ac` not waiting; POST outbox
  `{"kind":"answer","session":"9c62e3ac","text":"x","wait":123}` -> expect 409, no `queued` line in relay.jsonl, `GET /relay`
  returns no items. Fails today (200 queued). Needs a fixture with feed data; whether `start(&d)` (relay.rs:25-40) gives one
  is not settled.

### Existing tests
- `crates/server/src/answer.rs` tests (lines ~343-500): an_answer_named_by_the_short_id_reaches_the_whole_id_once,
  another_session_gets_nothing, a_stop_is_held_for_the_undo_time, an_undo_in_time_takes_the_stop_back,
  an_undo_after_the_stop_left_says_so, an_answer_after_a_stop_waits_behind_it, a_held_stop_does_not_hold_another_session,
  an_item_nobody_took_expires, a_short_or_empty_id_names_no_session, an_answer_without_text_is_not_relayed,
  the_key_folds_case_and_ignores_the_rest_of_the_id, the_hand_out_reply_carries_text_only_for_messages,
  a_report_needs_a_session_and_a_step.
- `crates/server/src/outbox.rs` tests: a_good_body_is_queued_as_one_line, bodies_today_refuses_are_refused.
- `crates/server/tests/relay.rs`: an_answer_from_the_page_reaches_its_session_once, a_cross_site_outbox_post_queues_nothing.
- `plugin-test/relay.test.mjs`: 9 node tests (asks 7419 every 2 s; answer once; stop by turnId; stop with no turn; retry
  after refused submit; no retry for other drops; program not running; unknown kind; reports carry no times).
- Picture: `crates/picture/tests/fp_history.rs`, `fp_history_lines.rs`; none names `op:answer` in History
  (`common/mod.rs:451` lists `op:` among keys it skips when comparing). Page: C-007 (replay only).

### Size guess
cards.rs 4-8; index.html 15-25; server wait check 40-70 (the part that moves the size); tests 60-100. About 130-200 changed
lines plus a hand rebuild of the wasm pair.

### Open facts
- Whether the reader's JSON (`crates/reader/src/convert.rs`, not opened) gives the server a cheap current status per
  8-char id. If not, the 409 check needs a reader-side field.
- Which state the header chip (`index.html:442`, `W.known/W.n/W.tags`) reads at History minutes.
- No live trial shows that a stop ends a running turn (probe.md: "not yet seen").

---

## A2 Live mark tied to the data connection (O2)

### Facts
- `index.html:413-418` `bar()`: `liveNow = follow` (flag from the picture module: the clock follows now). It writes
  `Live · sessions read N s ago` from `liveMade` (time of the last parsed /data.json) with a green `.dot`. It never looks
  at the event stream; after the server dies the text still says Live and only the seconds count up.
- `index.html:721-728` `loadLive()`: `fetch('/data.json')`; non-ok returns with no state change; `catch` is empty ("the
  server is away: the last picture stays"). A 503 (no read yet, `app.rs:606-611`) is treated like a dead server.
- `index.html:730-738` `startLive()`: `new EventSource('/live')`; listeners only for `data` (calls loadLive) and `hook`. No
  `onopen`, no `onerror`, no `tick` listener. EventSource reconnects silently.
- `crates/server/src/app.rs:645-661` `stream_live`: a `tick` first, then hub lines until the page goes away.
- `crates/server/src/live.rs:22` `TICK_MS = 15_000`; `:93-100` tick = `{now, madeMs, reading}`; hub (`:112-140`) sends `data`
  `{madeMs}` after each read (`:246-247`) and `tick` every 15 s. `http.rs:243-251 start_stream` sends no comment keep-alive:
  the 15 s tick is the only heartbeat, and the page ignores it.
- `index.html:719,727` `liveMade = j.madeMs || Date.now()`: if /data.json lacks `madeMs`, a stale snapshot looks fresh.
- `index.html:358`: `D.stateAt` clamps to `D.replayEnd` while following; `replayEnd` is absent from the reader's output
  (grep of `crates/reader/src` and `crates/server/src` finds no `replayStart|replayEnd`), so it stays the inline replay's
  value (25 Nov 2026 end). Open: confirm on a live /data.json.

### What changes
- Page: state `connecting | live | disconnected` driven by `es.onopen`, `es.onerror`, a `tick` listener (stamp last heard)
  and a watchdog (nothing heard for 2 x TICK_MS = 30 s -> disconnected). `bar()` shows Live only in state `live` with a
  fresh snapshot, else "Connecting..." or "Disconnected, last read N s ago" with a grey dot. On reconnect `loadLive()` once.
  Snapshot compare: keep `liveVersion = madeMs`; ignore a data/`/data.json` older than held; a `tick` whose `madeMs` is
  newer than held triggers `loadLive` (heals a missed `data` event; the tick already carries `madeMs`).
- Server: none needed (tick carries `madeMs`). A faster signal (`: keep-alive` comment every 5 s in `stream_live`) changes a
  byte format the http tests pin; not recommended.
- Put the state machine in a plain script outside the IIFE so node can test it.

### Fail-first test
- `R/glue/js/connection.test.mjs` (new, `node --test`): feed events open, tick(madeMs=1), error, then 31 s of fake time with
  nothing; assert state sequence connecting -> live -> disconnected, the label never contains "Live" when disconnected, and a
  data with madeMs older than held is ignored. Fails today because nothing exists to import. Behavioural check today (Edge):
  stop the server, wait 35 s, read `#livest` (`index.html:232`): says Live.

### Existing tests
- `crates/server/src/live.rs` tests: an_event_is_written_as_today, the_first_tick_tells_no_data_yet,
  a_hook_line_reaches_the_hub_at_once, a_fixed_clock_starts_at_its_moment_and_runs_on, no_session_folder_reads_no_session.
- `crates/server/src/http.rs` tests: a_chunk_is_framed_in_hex etc. (stream bytes).
- `crates/server/tests/serve.rs` (not read for /live; open).
- Page: live checks in `migration/checks/page.mjs` (`live`, `untilLive`, `feed` from drive.mjs). No test of a server that
  goes away.

### Size guess
Page 25-40 lines inline (60 if a separate script + 10 glue lines); tests 50-70; server 0. About 90-120 lines.

### Open facts
- WebView2's EventSource behaviour on a closed server (reconnects forever with `error` each time): standard, untested here.
- Whether `/data.json` always carries `madeMs` (reader side not opened).

---

## A3 Receipts claim only what happened (O4)

### Facts (the states an action passes through today)
1. Page click -> `post()` (`index.html:489`) returns only `r.ok`; any error or non-2xx collapses to `false`.
2. Toast on `true` (`:506`): "Answer for X is in the outbox. Nothing carries it into the app yet."; stop (`:519`) the same
   with an Undo button. The wording is wrong both ways: a relay exists (probe 2026-11-30) and the server answers
   `queued:true` even when the relay refused the item.
3. `index.html:523-527` `undoStop` ignores the post result and always toasts "Undone: X runs on".
4. `crates/server/src/outbox.rs:44-83` `queue_then`: writes a line to `live/outbox.jsonl`, calls `then(Entry)`, replies
   `{"ok":true,"queued":true}` (lines ~75-78), no id.
5. `guard.rs:316-320`: `Some(r) => outbox::queue_then(..., |e| { r.accept(e); })` discards `Accepted` (`Queued(id)` /
   `Undone(id)` / `NothingToUndo` / `Refused(why)`, answer.rs ~130-176). So a refused item (empty text, id under 8 chars) is
   told to the page as queued, and a too-late undo (the stop already went out) is told as undone.
6. `answer.rs:101-125` `accept_at` writes `queued|undone|undo-too-late|refused` to `relay.jsonl`; `take_at` writes
   `delivered` (when the mod's `GET /relay` takes it) and `expired` after 60 s; `report_reply` writes the mod's steps
   (`submit-called, submit-resolved, submit-dropped, submit-rejected, abort-returned, abort-threw, stop-idle,
   unknown-item`, relay.mjs `submit`/`stop`/`act`). None of it goes back to the page: no route reads an item's state and the
   hub has no `receipt` event.
7. `plugin/hooks/relay.mjs:20` `BASE = 'http://127.0.0.1:7419'` is fixed; `app/src-tauri/src/main.rs:278-283`
   `bind_or_free(port)` takes another free port when 7419 is held (FM-33) and only the window follows it. The mod then polls
   a port where nobody, or another program, answers: items queue, expire, and the page still says "in the outbox".
8. The mod polls only after `session.start` fires in that session (`relay.mjs register`); a session started before the plugin
   was enabled never polls. The server does not record which sessions have polled, so "no mod for this session" is unknowable
   now (the only trace is a `delivered` log line).
9. Stop is held 8.5 s so Undo is real (`answer.rs STOP_HOLD_MS`): "delivered" for a stop can come only after that.
10. `relay.mjs act` does not await `submit()`; it reports `submit-called`, then `submit-resolved` (new turn started) or
    `submit-dropped` with a reason. probe.md measured delivered 278 ms after queue, resolved 26 ms later.

### What an action id with saved / accepted / delivered / applied / too late / failed needs
- Server: `queue_then` returns the relay's `Accepted`; reply becomes `{ok, queued, id:"r12"|null, state:"saved"|"accepted"|
  "refused"|"too-late", reason?}`: `saved` = line in outbox.jsonl, `accepted` = relay queued it (id from answer.rs ~166),
  `refused` carries the existing `why`, `NothingToUndo` -> `too-late`. A new hub event `receipt` `{id, session, state, at}`
  from `take_at` (delivered), `report_reply` (applied on `submit-resolved`/`abort-returned`; failed on `submit-dropped|
  submit-rejected|abort-threw`; `stop-idle` = nothing was running), and `expired` (failed: no session asked in 60 s). The
  Relay needs a `Sender<HubMsg>`: `Relay::new(clock, log)` has none and `app.rs:416` builds it before the hub, so its
  construction and the Ctx wiring change.
- Page: one `receipts[id]` table fed by the POST reply and `receipt` events; toasts built from the table; never "done"
  before `applied`. Replace fixed wording at `:506`, `:519`, `:525`.
- Mod: every report already carries `item`; no change except the port (below).
- Port: the program writes its bound port to a file in `start_server` (`main.rs` ~290) and the mod reads it, else tries
  7419; or the mod tries a fixed list (7419-7422). Whether the mods API can read a file is not settled here.

### Fail-first test
- `crates/server/tests/relay.rs`: `a_refused_item_is_not_reported_as_queued`: POST outbox `{"kind":"answer","session":"abc",
  "text":"x"}` (id too short) -> today `{"ok":true,"queued":true}`; after repair `"state":"refused"` and no `"id"`.
  `an_undo_after_delivery_says_too_late`: queue a stop, advance a fixed clock (`Clock::fixed`, live.rs) past 8.5 s, GET
  /relay to take it, POST undo-stop -> reply `too-late`; today 200 queued.
- `answer.rs` tests: `a_report_of_submit_resolved_reaches_the_hub_as_applied` (needs the hub sender).
- Receipt table in a plain script: node test `receipts.test.mjs`: saved -> accepted -> delivered -> applied in order; a late
  `delivered` after `applied` does not move it back; `expired` -> failed text; no "applied" text without that event.

### Existing tests
- answer.rs tests as in A1; outbox.rs 2 tests; `crates/server/tests/relay.rs` (2 tests, pins the reply body);
  `crates/server/tests/held.rs` (outbox writes held by another program; not read); `plugin-test/relay.test.mjs` (9 tests).
- `main.rs` `bind_or_free`: no test seen (a `#[cfg(test)]` search of main.rs was not done; open).
- Page: C-007 and C-061 (replay, sheets, "what is real"), drive based.

### Size guess
Server 80-130 lines (answer.rs, outbox.rs, guard.rs, live.rs, app.rs); relay.mjs 5-15; main.rs 10-25; page 60-100; tests
120-180. About 300-450 lines, the largest of the six.

### Open facts
- Whether the mods API offers a file read for relay.mjs to learn the port (api.md was not read for this job).
- How lanes (`main.rs lane_of`, lanes 1-4, `single_addr`) relate to the port: not read.
- Which signal tells "a turn was running when the answer was submitted": `submit-resolved` says only that a turn started.

---

## A4 Step 3's open fact (read only): any way for another program to deliver an answer, or open a session

### Facts
- One delivery route exists in code: the plugin mod `plugin/hooks/relay.mjs`, registered by `plugin/hooks/hooks.json`
  (`{"modules": ["./relay.mjs"]}`) and loaded inside each Claude Code session. Per `migration/facts/F1-F3.md` R2, mods work
  in the CLI, the desktop app's Code tab (from v2.1.286) and the VS Code extension, not in WSL.
- Every 2 s the mod does `GET http://127.0.0.1:7419/relay?session=<full id>` (`relay.mjs BASE, EVERY_MS, poll`). Per item:
  answer/prompt -> `$.prompt.submit({text, asUser:true})`; stop -> `$.turn.abort({turnId})` with the id from `turn.start`
  (main conversation only, `e.agentId === undefined`). Reports go to `POST /relay/report`; submits refused after a stop or
  dropped from the queue are retried at the next `turn.complete` (`RETRY_MARKS`).
- It reaches only a session in which the mod is loaded; it cannot answer a dialog already on screen (F1-F3.md R1 "Cannot");
  it does not know whether the session is "waiting for you".
- Nothing in the code opens a session in the desktop app: `openApp` (`index.html` ~528) only toasts "not connected yet";
  `Effect::OpenApp` (`views.rs:389`) goes nowhere; grep for `claude://`, deep link and protocol in `crates`, `app/src-tauri/src`
  and `plugin` finds nothing. `plugin/commands/sessions.md` only starts THIS tool's exe.
- Other routes appear only as research in `migration/facts/F1-F3.md`: R1 hooks (tell the outside only), R3 cross-session
  inbox socket (needs `crossSessionInbound:"accept"`, a token given only to hooks/Bash, message format after auth not in the
  pages read), R4 `claude -p --resume` (second writer on the same transcript, does not reach the open app session). None
  is implemented.
- Measured once on a throwaway CLI session (`research-tree/build/rust-handback/probe.md`, 2026-11-30, CLI 2.1.330, port
  7459): answer while idle PASS (delivered 278 ms, new turn, asUser, plugin origin); stop: route worked but the first call
  was wrong (`abort-threw`), since fixed in the mod; "a stop ends the turn" not seen; test 3 (answer while a question is
  open) and test 4 (what the app shows) not run.

### Unknown without a live test
- Whether the mod loads and polls in a DESKTOP Code-tab session on his PC (the probe was CLI), and whether the plugin is
  enabled for his sessions.
- Whether the fixed stop really ends a running turn.
- What the app shows for a relayed asUser message; what happens when the answer meets an open question dialog.
- Any way to open a session in the app: no route known in code or facts.

### Fail-first test / Existing tests / Size
A live trial on a throwaway session (needs his word, rule 3); no code test applies. Existing: `plugin-test/relay.test.mjs`,
`crates/server/tests/relay.rs`. Size: 0 lines.

---

## A5 The embedded historical replay (O10)

### Facts
- `index.html:241` is the whole 18-24 Nov replay as `window.TOOL_DATA = {...}` (222,110 bytes; keys days, events, helpers,
  messages, owner, parts, plan, segs, sessions, steps, tokens, trouble, waiting, waits, away, replayStart 8640, replayEnd
  9525, generated "2026-11-24"); `:242-320` is TOOL_INDEX (indexes); `:321-322` `TOOL_RAW = JSON.stringify(TOOL_DATA)` and
  `TOOL_EXTRA` (links/files/rw). The page file is built into the executable (`app.rs` `PageSource::Built`, `main.rs`
  `serve_window(..., Page::Built(PAGE), ...)`; build.rs doc: "built into the program by include_bytes!").
- `index.html:805-806,821` `boot()`: `G.update(dataText(window.TOOL_RAW))` draws the REPLAY first, then (LIVE only)
  `loadLive(); startLive()`. `loadLive` (`:721-728`) merges /data.json over D key by key (`Object.keys(j).forEach(k => D[k] =
  j[k])`): keys the reader does not send stay the replay's (certainly `replayStart/replayEnd`, see A2; others open).
- If /data.json is 503, fails, or the server is down, the replay stays on screen with no sign (empty `catch`, `:727`;
  `bar()` shows "not yet"). A repository with no sessions shows 18-24 Nov sessions as if they were his.
- `index.html:715-720` `MEASURED` (links/rw) is built from the replay's `TOOL_EXTRA` and `dataText` appends it to EVERY data
  text, live included: the live picture's measured links come from the replay.
- `index.html:338`: `LIVE` false when not served or `?replay`; then toasts say "(on the replay only)" (`:507,:520`): the
  intended replay. `?replay` and `?dry` are explicit switches already; the window loads the plain address.
- `crates/reader/src/embedded.rs:10-11` `include_str!`s `round8/clickable/shared/data.js` and
  `build/round3/harness-parts.json` (outside `rust/`, `../../../../../`); `replay()` (`:20-45`) takes the replay's `parts`
  list and per-session `tags`; also called from `reader/src/lib.rs:72`, `measure.rs:918`, `convert.rs`. That is the parts
  catalogue and tag names, not history shown to the owner.

### What an explicit demo choice changes
- Page: when `LIVE`, boot does not draw the replay: start empty with "Reading your sessions..." and draw after the first
  /data.json; on 503/failure say "No data from the tool's server yet", never the replay. Demo only by `?replay` (exists),
  optionally a labelled entry "Show the demo (18-24 Nov, not your sessions)" that reloads with `?replay`.
- Build: the 222 KB TOOL_DATA stays only for `?replay`; best moved to its own script served by `/wasm/<name>` style
  (A6's 3-place edit) and loaded only on `?replay`; `TOOL_EXTRA` likewise, or the reader must send `measured` (open).
- Reader's embedded parts/tags: unchanged.

### Fail-first test
- `crates/server/tests/serve.rs`: GET `/` and assert the body does not contain `"generated":"2026-11-24"` and `GET
  /wasm/replay.js` does (needs the replay moved out). Fails today (inline in every served page).
- Behavioural in `migration/checks/page.mjs` style (Edge): server on a home with no sessions; `window.__tool.state()`
  (`index.html:786`) shows 0 sessions; today 20+. Not runnable without a browser.

### Existing tests
- `migration/checks/l2-page.test.mjs` (7 tests: FM-15/FM-29 floors, packing, damaged copy, drop one): not about boot data.
- `crates/reader/tests/fp_convert.rs, fp_snapshot.rs, fp_oracle.rs` use the embedded replay as parts/tags oracle.
- Many page checks (C-001..C-007, `drive.mjs replay()`) rely on `?replay` and the inline data: the replay must stay
  loadable with `?replay`.

### Size guess
index.html 20-40 lines; app.rs 5-15 if the replay becomes a route; tests 40-60. About 70-110 lines; if the replay stays
inline and only boot changes, about 30 lines. Moving the 222 KB changes the page bytes that `targets.json` `pageFiles`/`frontDir`
checks read.

### Open facts
- Which keys a live /data.json carries versus the replay's (decides which keys leak through the merge).
- Whether the reader can send `measured` itself (R-032: links kept).

---

## A6 Build faults (O11)

### Facts
- `app/src-tauri/build.rs:43-61` `main()`: `check_page` only tests that `front/index.html` contains `src="/wasm/glue.js"`
  (`:20-30`); `copy_glue` copies `glue.js` and `planview.js` from `R/glue/js` to `front/wasm/` when they differ (`:33-42`);
  `rerun-if-changed` only for those and the page. It never looks at `front/wasm/picture.js` or `picture_bg.wasm`.
- `front/wasm/` holds `picture.js` (18,314 B) and `picture_bg.wasm` (1,623,479 B), both dated 3 Dec 14:37, committed
  (`front/wasm/.gitignore` ignores only glue.js and planview.js). They are wasm-bindgen output of the `glue` crate
  (`R/glue/Cargo.toml`: cdylib, depends on `picture` and `truth`, "wasm-bindgen is pinned to the installed CLI's version
  (FM-17.wbg)"). `git log` gives the same last commit (0d832331, 3 Dec) for the pair and for `crates/picture/src`; any later
  change to `crates/picture`, `crates/truth` or `glue/src` leaves the pair stale and `cargo build` still succeeds.
- `crates/server/src/app.rs:290-296` `include_bytes!` of those two files and of `glue/js/glue.js`, `planview.js`;
  `serve_wasm` (`:299-336`) serves the built-in bytes first. A stale pair is built into the exe unnoticed.
- `migration/checks/fm.mjs` and `run.mjs` do not mention `picture_bg`; wasm checks are FM-17.wbg (`fm.mjs:297-299`: tool
  version equals the lock's), `wasmLayoutCmd`/`wasmPkg` in `checks/targets.json:31-32` (point at `front/wasm`, so they would
  judge a stale pair), and the page checks FM-15/FM-29.
- `R/.cargo/config.toml` line 2: `target-dir = "C:/rust-work/target"` (absolute, this PC); line 6 remaps the cargo home
  (C-047 c). `targets.json:8` and `config.json` hold other `C:/rust-work` paths for exes and fixtures; the Rust sources
  do not (grep in `app` and `crates` finds `rust-work` only in the migration-gate hook rule text).
- Cargo documents that the environment variable `CARGO_TARGET_DIR` and `--target-dir` override `[build] target-dir`, so a
  configurable target needs no Cargo.toml change (from cargo's documented precedence, not run here).
- Protected under FM-02 (`migration/FAILURE-MODES.md:19`): `Cargo.toml` tables `[workspace.lints*]` and `[profile.*]`,
  `rust-toolchain.toml`. `.cargo/config.toml` is not in that list as read; `FM-02.hash` (line 73) hashes the protected
  files (whether it includes .cargo: open).

### What changes
- Freshness check in `build.rs`: hash of `crates/picture/src/**`, `crates/truth/src/**`, `glue/src/**`, `glue/Cargo.toml`
  compared with a stamp file `front/wasm/picture.stamp` written when the pair is built; emit `cargo:rerun-if-changed` for
  those folders; return `Err` naming the stale source and the rebuild command when the stamp differs. build.rs cannot run
  wasm-bindgen itself (no tool or network guaranteed). A small node script writes the stamp after the existing build
  recipe (recipe not found in the files read). Put the hash function where a unit test can reach it.
- Configurable target: keep line 2 as the default; document `CARGO_TARGET_DIR` as the override; no edit of any protected
  table. Smallest correct change is a comment plus a note in the state file; or drop the line and set the folder per machine.

### Fail-first test
- `build.rs` has no tests. Move the stamp logic into a module both build.rs and `#[cfg(test)]` reach (e.g. `include!` of a
  `stamp.rs`), or write the check as `app/src-tauri/wasm-stamp.mjs` with `wasm-stamp.test.mjs`: tempdir with
  `picture/src/a.rs` and a stamp of the old content; change a.rs; assert the check fails naming a.rs; unchanged -> passes.
  Fails today (no function).

### Existing tests
- `fm.mjs` FM-17.wbg; `checks/budgets.json`; `l2-page.test.mjs`; `glue/tests/` (exists, not listed); nothing tests build.rs
  or `.cargo/config.toml`.

### Size guess
build.rs +40-60; stamp script 30-50; tests 40-60; no Cargo.toml change. About 110-170 lines, plus a rebuild of the pair if
it is stale now (a binary).

### Open facts
- Where the recipe that produces `picture.js`/`picture_bg.wasm` lives (cargo `--target wasm32-unknown-unknown` plus the
  wasm-bindgen CLI is implied by Cargo.toml notes; no command line found; `migration/checks/GATE-*-RESULT.md` or
  `migration/briefs/SKILLS.md` may hold it).
- Whether the pair is stale now: working-tree changes under `crates/picture/src` not checked.
- Whether `.cargo/config.toml` is hashed by FM-02.hash.

DONE phaseA-actions
