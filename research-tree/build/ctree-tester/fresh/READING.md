# Reading of the teammate's session tree for the *fresh* future (unit F, stage 0)

Source: commit 2a64d2fb, read with `git show` only. Paths are under `research-tree/build/ctree/` at that commit; "NN" after
a file name is the line. "Inferred" marks anything not read in code. Plan blocks read: D1 point 2 (i), D3 point 4, D5.
Owner's words (brief, "His words") outrank this note.

## 0. The answer first

- Her start is a packet the relay hands to a new window as its **only** prompt (relay.py:48). It carries no opening
  instructions, takes the job's done test from the state file, and says "the last window reached its line; this packet
  replaces it". All three repairs of D1 point 2 (i) are needed, and all three fall in `window/packet.py` (plus one config
  switch in `store/feed.py` / `hook/place.py` for the test-run witnesses). About 20 changed lines of code and 30 of tests
  (inferred estimate).
- The write path needs a git commit whose subject matches `Config.boundary` (default `^memory-bench (P[1-6]):`,
  hook/core.py:54) before `file` works at all (hook/place.py:253-255; hook/filing.py:97-99). Her copy-of-donor filing at a
  step boundary (D3 point 4) therefore needs either a commit per step with such a subject, or the runner writing
  `places.jsonl` itself (inferred).
- Nothing runs on this PC without a container: `store/journal.py:14` imports `fcntl` (no Windows), the code needs
  `filefind` from `research-tree/build/model2/`, tree-sitter and git. `ctree-counts:1` is not among this PC's images.

## 1. How the tree starts a new window

Two layers: the **packet** (the window's first and only prompt) and the **hook** (adds text at events afterwards).

### 1a. The packet (window/packet.py)
Order of the packet text (packet.py:136-150, `build`):
1. Header, one line (128-129): "[session tree] Hand-over: a fresh window continues the job J (run R). The last window
   reached its line; this packet replaces it."
2. State part (82-102, `_state_part`): `Range:` (state `next`, else every open place id, 86-87); `Done:` places with
   8 characters of commit (88-89); "Open items, each with its next step" (90), each item "- id (status): builds X Next: build
   it until its test passes: <done_test or 'the job's done check'>." (93-95), cut at 400 characters (ITEM_MAX, 39), and
   "- and N more open places in the job's state file." when the room runs out (96-99). At most half the budget (130).
   Source: the job's state file (a program's JSON, `Config.state`, hook/core.py:52), keys `job`, `run`, `places[].{id,status,
   commit,builds,done_test,entries}`, `next`.
3. Note (131-135): the dying window's note, lines `step:` `next:` `files:` only, at most 1,500 characters (check_note 52-74).
   Out of form: "In flight: not known (the last window's note: <why>)." (135). Source: the session's own text file
   (`handover.md`, line.py:125).
4. Store text (139-149): `lookup.deliver` over candidates from `_candidates` (105-122): (i) entry ids of done places in
   the state (`entries`), route `met_before`; (ii) every settled binding entry at place `.` (`store.at_place(".")`), route
   `place`. Superseded ones dropped (115). Binding whole first, then one headline each (deliver.py:1-9); labels `hint`
   (unconfirmed), `stale:marked` (118-119). One binding entry longer than the room goes whole and alone (144-146); other
   binding entries that do not fit go to the fresh window's pending file (overflow, 172-176).
Budget 9,000 characters (BUDGET, 36; `Config.handover_chars`, core.py:57). Every part is scrubbed (`Scrubber.from_env`; home
folder paths are rewritten, NOTES-3a.1.md:148-149). `seed()` (155-176) makes the hook treat the packet as held: a
`<sid>.handover` marker, a `Packet` record in `<log_dir>/<sid>.jsonl` listing delivered ids (window 0), so the same
entries are not delivered a second time at the first touch of their place.

### 1b. The relay (window/relay.py)
`relay(first_prompt, launch, crossed, packet, done, cap, line)` (26): window 1 gets `first_prompt` (31). After a window that
crossed its line, `prompt = packet(sid, nxt)` (48): the next window's prompt is the packet **alone**; `first_prompt` is
never given again. Stops: done check true (38-39); window ended below its line (40-41); next began at or past its line
(42-44); cap (45-46, 49). It calls `done()` (38) in its loop: a judge input to the relay, not to the packet.

### 1c. The line (window/line.py), the trigger of the hand-over
Size = last call's input + cache read + cache creation from the transcript (30-51); main line 133,532, helper 128,708
(22). Past it only the hand-over acts pass (106-116, 93-103): note file write, git status/diff/log/show/add/commit/rev-parse,
`cd`, `<cli> file`, and a Write of an entry JSON outside the clone (76-90). Reason text 119-128. Only active when
`Config.line` is set (core.py:58, 265-270), which `arms.apply` does for the `line` arm only (arms.py:46-53).
**The tester does not need this** (its fresh window starts by the runner, not by crossing a line); it needs 1a and 1d.

### 1d. The hook's own hand-over and deliveries (hook/core.py, hook/place.py)
- `SessionStart` (core.py:274-281) and the first `UserPromptSubmit` (311) call `place.handover` (place.py:290-316), once
  per session id (marker `<log_dir>/<sid>.handover`, 293-297): the entry ids of state places with status `done`
  (`handed_ids`, 286-287), same `deliver`, within `min(handover_chars, budget_chars)` (314). Skipped when `seed()` ran.
  Only when `cfg.arm` is set.
- Per act (core.py:300-366): lookup and delivery at the first touch of a place in the window (`at_held` logic, 304-307),
  plus pending binding overflow (309-318), plus a whole-file Read cut to the place (342-352). Added text at most CAP 10,000
  minus RESERVE 1,000 (34-35). Fails open (248-251).
- `lookup/` (iface.py, steps.py, deliver.py, scrub.py) turns an act into candidates by place, area, reach, handles; reads
  the map sqlite (`Config.map`) and the store.
- `store/feed.py`: at a place commit, the **tested arm** runs `pytest` on `git archive <commit> work/memory-bench` and
  witnesses entries (7-14, 105-128; WITNESS default 27-29). See 4b: this is a judge-like input to entry states.

## 2. How entries are written and filed

**The entry form a session is asked for** (the prompt, place.py:36-48, `PROMPT`, the same text in both arms): one JSON
object per entry in a file outside the repository, written with the Write tool:
`{"kind","claim"(one line),"body","places":[...],"handles":[["ident","a_name"]],"trace":["path/file.py#span-id"]}`;
kind in decision, finding, dead_end, open_question, convention, fact, defect, trap (place.py:46; the gate's list also
holds ruling, do_not_apply, open_defect, rule_without_case, lookup/iface.py:22-23). Other fields allowed: `body_only`,
`not_when`, `supersedes`, `differs`, `because`, `slug` (ALLOWED, place.py:49-50); any other field refused (180-182).
**The command that files it** (host script hook/ctree.sh:13-18): `sh .../hook/ctree.sh file /full/path/entry.json`
(or `echo '<json>' | ctree.sh file`), also `show <id>` and `against <id> <because>` (place.py:207-230). The script runs
`docker exec -i ctree-hook python -I client.py cmd ...` (ctree.sh:18); client.py:13-25 sends it over the Unix socket
`/tmp/ctree-hook.sock` to the resident server (hook/server.py:15-22), which calls `place.command`.
**When the prompt appears**: only as the reply to a place commit: a successful Bash `git commit` whose new HEAD subject
matches `Config.boundary` (place.py:99-125). The place goes to `<log_dir>/places.jsonl` (117-119). No such commit: `file`
answers "no place has been committed yet" (place.py:254-255; filing.py:98-99).
**Write path in the tested arm** (hook/filing.py, NOTES-2.8): `accept` (94-128): JSON parsed, fields checked, scrub, form
(`_form`), then one record in `<log_dir>/pending.jsonl` and the reply "pending pN"; the keyed work runs on the server's one
background line (`_keyed` 140-173): map of the place commit (`place._maps`, place.py:155-162, `maps.refresh_at/map_at`),
`gate.file`, result into `filings.jsonl`, told to the session at its next hook event (`tell` 187-211). Job label is
`<run or job>/<place>`, session the one that made the place commit (accept 105-107, 118-120).
**Gate order** (store/gate.py:1-19, `file` 128-156): scrub; form; names resolved in the commit's map and the work tree's map
(162-192); repeat (same kind, same words on a common key) -> one `repeated` record, nothing new (141-144); contradiction
(`opposed` claims, 146-149) -> returned to the writer, nothing filed; else `journal.file`, state `unconfirmed`
(`open` for an open_question). The `OwnerGuard` (store/entry.py:19-39) refuses a `supersedes` of an owner-settled entry.
Latest arm: scrub and form only, newest same-place same-ident entry supersedes, settled at once (store/latest.py:1-9, 24-50).
**Where the store lives**: `store/home.py:28-36`: `~/.ctree/stores/<repo name>-<12 hex of sha256 of the git dir>`
(`CTREE_STORE_HOME` moves the base, 11); never inside a work tree (18-25). The journal file is `<home>/journal.jsonl`
(journal.py:24, 37): one canonical JSON record per line with `prev` and `rid` chain, appended under `fcntl` lock and fsync
(journal.py:1-11, 14). Config names it: `"store": "<home>/journal.jsonl"`, `"store_loader": "store.journal:JournalStore.load"`
(NOTES-2.3.md:42); the default loader in `Config` is `store.jsonl:JsonlStore.load` (core.py:47), a different, read-only form.
`journal_iface.py` holds the records (39-49: filed, witnessed, repeated, against, invalidated, check_proposed,
check_passed, check_failed, cold) and the state function (104-121): settled needs `WITNESSES[kind]` = 1 witness by check or
use (owner only for a ruling, 29-31), contested at 1 mark against.
**Other writers**: `importer.py:30-59` loads a hand-made store (owner word or a check as witness); `arm_job.py` arms checks
(117-118). Neither is the session's write path. The tester must not use them (D5 point 2).

## 3. What the hook refuses

Four sources; the first two refuse a tool call, the rest refuse a filing or a set point.
1. **The line** (core.py:265-270; window/line.py:106-150): at or past 133,532 tokens in a main window every act except the
   hand-over acts is denied; a helper at 128,708: every tool. Only when `Config.line` is set.
2. **A binding entry with an armed act check** (core.py:292-299; hook/refuse.py:264-278): for a Write/Edit/MultiEdit/
   NotebookEdit or Bash call, the first entry in id order whose state is `settled`, whose kind is in BINDING_KINDS (ruling,
   decision, convention, do_not_apply, trap; store/jsonl.py:15) and whose check `fires` (refuse.py:181-261). Six check
   kinds: write_path, command, append_only, removes_text, one_step, recheck_first (34). Text: refuse.py:281-287. Checks are
   data from the journal's armed checks (`core._checks` 110-127; `store.refusal.write_checks`).
   An act becomes a check only through `check_proposed` (journal_iface.py:45) and `refusal.arm` (refusal.py:188), which runs
   control_pair, mutants, self_match, selectivity (journal_iface.py:37; refusal.py:9-15; SELECTIVITY 0.05, 40). The only
   callers outside tests are `arm_job.py:117-118` and `importer.py:58` (grep, non-test, non-NOTES files). The `file` fields
   (ALLOWED, place.py:49) have no check field. So **an entry filed by a session never carries a check** (read in code).
3. **At filing**: gate refusals (form 98-122; names 162-192; scrub; owner guard) answered to the writer (place.py:191-204).
4. **Set points** (store/setpoints.py): no refusal; it moves `witnesses`, `contest_at`, `budget_chars` between jobs, bounded
   per step (27-47), none when `freeze` (core.py:59; docstring 9-10). The store reads `<home>/upkeep/setpoints.json` at
   open (journal.py:43-44).

**Could a refusal fire on ordinary feature work by a fresh window, that would not fire in a regular session?**
- Source 2: only if the store holds a settled binding entry with an armed check. A store filled only by the write path holds
  none (above). It would fire if the store were seeded by the importer or arm_job (they hold, e.g., one_step and
  recheck_first rules of the memory-bench job, hook/refuse.py:10-16): that is exactly T-7's fault (a rule only a new window
  could break). Stage 0's check: replay the reference acts through the hook with the store as the run will have it; none may be
  refused (D5 point 3).
- Source 1: a fresh window starts at a few tens of thousands of tokens, but a long step could cross 133,532; with
  `window: stock` arm no `line` key is set (arms.py:42-43), so it cannot fire (read). Do not set `line` for *fresh* (inferred
  decision).
- Source 3 refuses entries, not feature work; a regular session (no hook) never meets it. The write path is asked of copies,
  not of the donor (D3 point 4).
- One subtle point: `boundary` (core.py:54) is `^memory-bench (P[1-6]):` by default; on another job the boundary never fires
  and `file` is refused with "no place has been committed yet". Set `boundary` for the tester's jobs.

## 4. The three repairs of D1 point 2 (i): what her code does now and what would change

### 4a. "The start carries the opening instructions"
Now: not carried. relay.py:31 gives `first_prompt` to window 1 only; relay.py:48 gives later windows `packet(...)` only.
`packet.build` has no parameter for it (125) and its blocks are header, state, note, store (136-150). The 3a.1 notes record
it themselves: "3a.4's runner decides ... may want the job's paths given in its own prompt" (NOTES-3a.1.md:148-150).
Hook side: nothing holds the opening prompt either (grep for "opening", "instructions", "first_prompt" in non-test, non-notes
code: only relay.py and counts/reader.py:193, 204, which read the platform's transcript).
Change: (i) in the tester's runner, the *fresh* prompt = the opening instructions (program-held text, the donor's first
prompt) + packet + the step's prompt: no change to her files, 0 lines of hers. (ii) if the opening must be inside the start
as a part of the tree: `build(..., opening=None)` adds a block before the state (packet.py:136-138), counted in `room`
(138), a `--opening` file in `main` (179-199), budget share set (130): files `window/packet.py` and `window/test_packet.py`;
about 10 to 15 lines of code, 15 of tests (inferred). The design's start packet (T2, handover/context-tree-build-2026-12-02/
03-architecture/window-part/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md:218) names the range, open items with next step and
what binds everywhere; it does not name the opening prompt (B-4, H-2: the design and her code agree here; the design is
silent, not departed from).

### 4b. "It takes no input from any judge (done-check, test results, counts)"
Where her start takes one (read in code):
- `packet.py:93-95`: each open item's next step quotes `done_test` from the state file ("build it until its test passes:
  {...}", else "the job's done check"). That is the job's check shown to the window: D5 point 4 forbids it. The design's
  start packet says "the open items with their next step" (second design:218), not the done test: a departure toward the
  judge. Change: delete `test` from the item line (3 lines), drop `done_test` from the fixture in `test_packet.py:19` and
  its assertions (about 10 lines).
- `store/feed.py:105-128` + `hook/place.py:121-124`: at each place commit the tested arm runs pytest on the commit
  (`WITNESS`, feed.py:27-29: `work/memory-bench`, `memory/`) and witnesses entries by `check` (122-125) or `use` (126-128).
  Witness state decides `settled`, hence `is_binding` (store/jsonl.py:22-23), hence "whole" versus "headline" and the
  packet's `.` candidates (packet.py:108-115). So test results enter the store's states and thus the start. For a trial job
  those tests would be the job's own checks or none: the judge's files must stay outside every clone (brief, "Rules that
  bind"). Options: (1) arm `latest` (no feed, settles at once, newest replaces older: different mechanism, not the tree's
  design: a departure to list); (2) a config switch, e.g. `witness_run: false`, making `on_place_commit` do invalidation
  only (feed.py:107-114) and no pytest: about 4 lines in feed.py and `place.py` plus 8 in tests (inferred). Then entries stay
  `unconfirmed` (shown as `hint`, never binding) except by use of the owner's word (inferred from journal_iface.py:104-121).
- `window/relay.py:38` uses `done()` for stopping only; not given to the window. The tester's runner does not use the relay.
- Counts: `store/setpoints.py:79-84` counts entries "witnessed by check or use / marked against by check" to move
  `witnesses`, `contest_at`, `budget_chars`, but only between jobs and not when `freeze` (core.py:59). Set `freeze: true`
  (read, 0 lines).
- `hook/session.py:18-23`: `start` read from the state file's last session, only for the one_step/recheck_first checks.
  Not a judge input; unused when no check is armed (inferred).
`invalidate.on_landing` (feed.py:109-114) compares a commit's change with each entry's trace: a program on the code, not a
judge; keep.

### 4c. "It carries no claim true only of the old window"
Where code has one:
- `packet.py:128-129`: "The last window reached its line; this packet replaces it." (true only after a line crossing).
  Change: a header worded for a fresh start, 2 lines.
- `packet.py:133`, `135`: "In flight (the last window's note): ...", "In flight: not known (the last window's note: ...)". In the
  tester there is no dying window's note (copies are asked for entries instead, D3 point 4). Change: make the note block
  optional (omit when `note is None`), 3 to 4 lines (131-137).
- Entry texts are checked for form only, never for statements about a session's own state ("passed this session"): the
  gate has no such test (gate.py:98-122), and `check_note` (packet.py:52-74) is form only. That is B-3 in the code: a claim
  of that kind in the copy's entries or in `state` would cross unchanged. A program test for it does not exist; the cheapest
  guard is in the tester's own ask for entries (its wording), not a patch to her gate (inferred).
- `seed()` and `handover()` mark `window 0` entries as held (packet.py:167-169; place.py:293-297): about delivery, true of
  the fresh window; fine.
- `state` places: `status`, `commit` ("Done:" line 88-89) are program facts about the job; fine if the runner writes them
  from the git log, not from the donor's say (inferred).
Total for 4a (ii) + 4b + 4c: `window/packet.py` about 20 lines changed, `window/test_packet.py` about 30, `store/feed.py`
and `hook/place.py` about 4 each if the witness switch is added. Nothing changes in `hook/core.py`, `store/gate.py`,
`lookup/`. All counts are inferred estimates. Per the brief, no copy of her code is to be changed before the owner says who
builds it.

## 5. Running her hook, store and write path on this PC

Facts: `python` is not on PATH (node only). Her code is Python 3.11 in an image: `image/Dockerfile:8` `python:3.11-slim-
bookworm` + 8 hash-locked wheels (`image/wheels.lock`: iniconfig, packaging, pluggy, pygments, pytest, tree-sitter,
tree-sitter-javascript, -python, -typescript; **aarch64 wheels**, lock lines 9-11, built on her Mac) + 17 Debian packages
(`debs.lock`, git among them) offline. `docker images` here (read): python:3.12-slim, python:3.13-slim-bookworm,
node:24-bookworm-slim, node:22-*, d2-embed-gpu:1..5 (x86_64, GPU; the Dockerfile's own comment 1-5 says the code ran in
d2-embed-gpu:4 first and the tree-sitter and pytest versions are the same as there); `ctree-counts:1` is not listed.
What the code needs beyond the standard library:
- `fcntl` (store/journal.py:14): Linux only, so no host Windows Python can run the store.
- `filefind` (`research-tree/build/model2/filefind/`, in the commit): imported by lookup, maps, hook.core
  (maps/core.py:29-40; lookup/steps.py:17-33); numpy is shimmed out (maps/core.py:31-36).
- tree-sitter and the three grammars for the map build (`GrammarUnavailable`, maps/core.py:38; an unparseable file is listed
  in `ctree_unparsed`). Whether `import maps.core` itself needs them at import time I did not read (inferred: yes for
  mapping, unknown for import).
- `git` on PATH inside the container (place.py:90, 157; feed.py:49; refuse.py:151); `tar` (feed.py:52).
- Python 3.9+ for the relay only (relay.py:10), standard library.
`python:3.12-slim` has neither git nor tree-sitter (inferred from the Dockerfile's reason for debs.lock, Dockerfile:3-5);
`node:24-bookworm-slim` has no Python. A usable image on this PC is an open fact: `d2-embed-gpu:4` or `:5` (inferred: it holds
tree-sitter, pytest, git, Python), to be read with a no-network `docker run` of an import test, which is an experiment and
needs the owner's word (CLAUDE.md rule 3), or a rebuilt `ctree-counts` for x86_64 from wheels the owner approves downloading.

**What a trial session's hook call needs** (read in code and NOTES-1.2.md:66-112, 347-360):
1. A daemon container with the network off: `docker run -d --name ctree-hook --network none` mounting the code, the repo
   root (ro), the map folder (ro), the config (ro), the log folder (rw), the trial session's transcript folder (ro), each at
   the same path as on the host (NOTES-1.2:75-84); env `PYTHONPATH=<code>/research-tree/build/model2:<code>/research-tree/
   build/ctree`, `CTREE_HOOK_CONFIG=<H>/config.json`, command `python -m hook.server` (NOTES-1.2:347-353). The server prints
   `ready` after warming the maps (server.py:49). **Windows paths as mount points are not shown to work** (the notes ran on
   Colima, Mac; inferred risk).
2. A per-call wrapper: `sh hook/bridge.sh` (bridge.sh:7-14): `docker exec -i ctree-hook python -I client.py`, host variables
   with secret-like names passed by name (9-12). It fails open (14). It is `/bin/sh`: runs under Git Bash here if Claude
   Code runs hooks through it (inferred). It is the wrapper that runs the container; no host Python is needed for the hook.
   Commands for the session: `ctree.sh` the same way (ctree.sh:7-18).
3. Hook stdin, one JSON per event (core.py:218-229, 260-264; line.py:54-61): `session_id`, `hook_event_name`
   (PreToolUse, PostToolUse, PostToolUseFailure, UserPromptSubmit, SessionStart), `tool_name`, `tool_input`, `tool_use_id`,
   `transcript_path` (must be readable inside the container: read_window and line.size read it), `cwd`, `agent_id` for a helper.
   Output: JSON `hookSpecificOutput` with `additionalContext`, or a PreToolUse `permissionDecision: deny` with a reason, or
   nothing.
4. The settings file (`--settings`), template NOTES-1.2.md:96-108: PreToolUse (matcher `Read|Edit|MultiEdit|Write|
   NotebookEdit|Bash|Grep|Glob`), UserPromptSubmit and PostToolUseFailure, each `sh .../bridge.sh`, timeout 30. The
   boundary and the hand-over need PostToolUse (Bash) and SessionStart too (core.py:271-281); the template lacks them, and I
   found no settings with them at 2a64d2fb under ctree/ (inferred: her runner built them, not in this folder). The arm
   without the hook gets no `hooks` key (NOTES-1.2:110).
5. The config `hook.core.Config` (core.py:39-59): required `root`, `map`, `store`, `log_dir`. For the tree as designed also
   `arm` ("tested"/"latest"), `store_loader` "store.journal:JournalStore.load", `checks`, `state`, `cli` ("sh <abs>/hook/
   ctree.sh"), `boundary`, `witness`, `handover_chars` 9000, `line` (None for *fresh*), `freeze` (true for a comparison). Map: made
   before the session by `maps.map_at(root, base commit)` in the image (NOTES-1.2:91-92). Store home must be outside every
   work tree (home.py:18-25).
6. How her runs set it up: `window/arms.py:38-54` `apply(run, env, settings, hook)` returns `{arm, env, settings, hook, relay}`.
   It strips the compaction variables from the environment (27-28, 42), `stock` leaves settings and hook unchanged,
   `compact` sets `CLAUDE_CODE_AUTO_COMPACT_WINDOW=166532` (44-45), `line` sets `DISABLE_COMPACT=1`, the hook's `line` key and
   widens every PreToolUse matcher to `*` (46-53). It writes no file; the caller passes env to the process, settings to
   `--settings`, hook to the daemon. Run flags: NOTES-3a.1.md:98-99 (`claude -p --model ... --strict-mcp-config
   --setting-sources project,local --settings <file> --permission-mode acceptEdits --output-format stream-json --verbose`).
   For the tester: `fresh` = arm `stock` (no `line`, no relay) plus the hook config and settings above, `freeze: true`.
7. Write path for the tester's copies (D3 point 4): the daemon must be up, `places.jsonl` must hold the place (a commit
   with a matching subject, or a line written by the runner: inferred), the entry file lies outside the clone, the command is
   `sh ctree.sh file <path>`; `ctree.sh wait`-style flush is `place.command name="wait"` (place.py:226-229) before the next
   copy so the pending filings are in the store.

## 6. The earlier mistakes, where her code does them

- **H-2** (what a builder is handed): her packet is the design's T2 start packet narrowed: no catalog (second design:146), no
  area record; and it adds `done_test` to the next step (packet.py:93-95), which the design's row (second design:218) does
  not. Cite those two places to any builder.
- **B-4**: yes: relay.py:48 gives later windows the packet only; no part holds the opening prompt (4a).
- **B-3**: yes: `check_note` is form only (packet.py:52-74); the gate is form/names/repeat/contradiction (gate.py:98-192); no
  test of an entry's text for statements about a session (4c).
- **T-6**: the done check is handed to windows by packet.py:93-95 (done_test) and decides the relay (relay.py:38); pytest
  results become entry states via feed.py:105-128 (4b). The tester must cut both before *fresh* runs.
- **T-7**: refusals depend on the store's contents, not on the arm (core.py:292-299); entries seeded by importer/arm_job can
  carry armed checks (importer.py:58; arm_job.py:117-118). The write path cannot (ALLOWED has no check field). Keep the
  store write-path-only and replay the reference acts first (D5 points 2 and 3).

DONE
