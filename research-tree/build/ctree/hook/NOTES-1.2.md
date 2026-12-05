# Piece 1.2: the hook at the act, shrunk (no check of names)

Code: `hook/` (`act.py` the act's features, `refuse.py` the refusal of a checkable binding, `manifest.py` the window's
manifest from the transcript, `cut.py` the read cut, `core.py` the call, `__main__.py` the entry, `storefile.py` the act
checks, `bridge.sh` the host side; since 5 Dec `server.py` the resident hook and `client.py` its per-call side;
`fixture.py` and `test_*.py`). Line references: **D** = the second design, **A** =
the architecture, **V** = `~/ctree-build/VERDICT-0.6.md`, **F** = `~/ctree-build/trial/FORMAT.md`.

Shrunk by V (count 4 refuted for paths): no check of names, and no refusal of a call that names something that does
not exist. Everything else in the plan's row 1.2 is built.

## Platform checks (claude 2.1.328, `claude -p --model claude-sonnet-5-5 --strict-mcp-config --settings <own file>`)

Two sessions of the 10 allowed, in `/private/tmp/claude-501/ctree-hook-1.2/` (not a repository). Harmless prompts,
hand-made files only. The user's own hooks (`~/.claude/settings.json`) also ran; they were not changed.

| check | session, exit | seen |
|---|---|---|
| context added by the hook reaches the model | s1 1e0b69cb-607c-4e80-9cb5-04631cee9428, exit 0; s2 375af386-ef12-41be-a28b-78af5d8aa7ae, exit 0 | s1: PreToolUse `additionalContext` on a Read; the model quoted the code word given only there. s2: `UserPromptSubmit` delivery (through the bridge); the model quoted both entries' code words. Transcript: an `attachment` line of type `hook_additional_context` (content list, hookName, toolUseID), which the manifest reads |
| a denial with a reason reaches the model | s1, s2 | s1: `permissionDecision: deny` on Bash; the tool result is `PreToolUse:Bash hook error: <reason>`, `is_error` true; the model quoted the code word. s2: the hook refused an Edit of `pkg/frozen.py` by the ruling's `write_path` check; the model quoted the ruling and its code word and did not retry. The file stayed unchanged |
| a Read's range rewritten by the hook is what the tool reads | s1, s2 | s1: `updatedInput` {offset 5, limit 3} with `permissionDecision: allow`; the result held lines 5-7 only (`toolUseResult.file.startLine` 5, `numLines` 3, `totalLines` 13). s2: the cut through the daemon: lines 83-92 of 250, fn_17 (86-89) whole; the model read the cut note verbatim. So "a hook can change a tool call's input" and "a hook can rewrite a read's range" (D11 point 6, D6 "not exercised") are now exercised |
| time per call | s2 and a timing run (below) | about 0.2 s per call |

Also seen: (1) in s1 the user's own "Fact-Forcing Gate" hook blocked the first Bash call before ours decided; with
several hooks the strongest decision wins (deny > ask > allow, hooks page). The trial runs with the user's hooks too
unless 1.6 decides otherwise; both arms then have them. (2) Colima shares only the home folder with Docker: nothing
under `/private/tmp` is visible inside a container. The repository, map, store, log and transcript folder the daemon
reads must lie under `/Users/eash` (the sessions may still run in a scratch folder; they reach the repository by path,
`--add-dir`). (3) In zsh, `-v $X:$X:ro` is read with zsh's `:r` modifier; write `"${X}:${X}:ro"`.

## The bridge and its time per call

(As built for the first trial. Since 5 Dec the bridge runs `client.py` against the resident server; see "Fixes
after the trial (5 Dec)" for the new times.)

`hook/bridge.sh` (host, sh): `docker exec -i <daemon> python -m hook`, the hook's JSON on stdin, the reply on stdout,
exit 0 always (fails open). Host variables whose names look like secrets are passed by name (`-e NAME`, the value never
on a command line), so the scrubber inside knows them; the root's `.env*` files it reads itself.

Measured on the Mac (Colima 4 CPU / 8 GB), daemon `ctree-hook-12`, hand-made repository (3 files, 250-line file), the
s2 transcript, 20 calls each:

| event | wall, median (p90, max) | inside the hook, median |
|---|---|---|
| prompt (lookup + deliver) | 195 ms (201, 258) | 48.5 ms |
| Read, first touch | 190 ms (201, 289) | 43.7 ms |
| Read, place held, cut | 169 ms (189, 241) | 7.5 ms |
| Edit, refused | 167 ms (193, 206) | 3.1 ms |
| Bash command (lookup) | 223 ms (278, 337) | 56.0 ms |
| Glob (logged only) | 193 ms (217, 258) | 0.6 ms |
| `docker exec … true` | 50 ms | |
| `docker exec … python -c "import hook.core"` | 147 ms | |

So about 0.15 s is fixed cost (docker exec 0.05 s, Python start and imports 0.1 s) and the hook's own work on this
fixture is under 0.06 s. **Too slow** I take as above 1 s per call: a model turn here takes several seconds (s2: 3
turns in 15 s), so 1 s per tool call would add a share of the session's time comparable to a turn; at 0.2 s and
100-300 calls a session pays 20-60 s, a few per cent. So not too slow on the fixture. What is not measured: the lookup
on the trial repository's real map (1.1a: the name table is read from the whole map at every call; 1.3: a work-tree map
costs seconds, so the hook does not rebuild it per call). 1.7 measures it from the log's `ms`.
**The fix, if 1.7 finds it slow:** a resident Python process in the daemon that has imported everything and holds the
map and store open, answering on a Unix socket; the bridge then pays only `docker exec` plus a socket round trip (the
0.1 s import goes, and so does the store's load per call). Second step, if the lookup itself is slow: the cheap path
for most acts (plan line 160), e.g. no lookup for acts at a place already held.

## The daemon (for 1.6)

(Superseded on 5 Dec: the current start and stop commands are in "Fixes after the trial (5 Dec)". The command
below starts the one-shot hook, kept for the record.)

Start (one per trial session or one for all; names below are examples; `<code>` is the landing copy
`/Users/eash/ctree-build/repo-units/_landing`, `<H>` a folder under the home folder):

```sh
TP="$HOME/.claude/projects/<the session folder's project name>"; mkdir -p "$TP"   # e.g. -Users-eash-...-trial-w
docker run -d --name ctree-hook --network none \
  -v "<code>/research-tree/build:<code>/research-tree/build:ro" \
  -v "<repo root>:<repo root>:ro" -v "<map folder>:<map folder>:ro" \
  -v "<store.jsonl>:<store.jsonl>:ro" -v "<checks.jsonl>:<checks.jsonl>:ro" -v "<H>/config.json:<H>/config.json:ro" \
  -v "<H>/log:<H>/log" -v "${TP}:${TP}:ro" \
  -e PYTHONPATH=<code>/research-tree/build/model2:<code>/research-tree/build/ctree -e PYTHONDONTWRITEBYTECODE=1 \
  -e CTREE_HOOK_CONFIG=<H>/config.json -w / ctree-counts:1 sleep infinity
```
Every path is mounted at the same path, so the hook's JSON paths work inside. Only the trial session's own transcript
folder is mounted, read-only; never the whole `~/.claude/projects`. Stop: `docker rm -f ctree-hook`. Check:
`echo '{}' | CTREE_HOOK_DAEMON=ctree-hook sh <code>/research-tree/build/ctree/hook/bridge.sh` prints nothing, exit 0.

`config.json` (`hook.core.Config`):
```json
{"root": "<repo root>", "map": "<map>.sqlite", "store": "<store.jsonl>", "checks": "<checks.jsonl or null>",
 "log_dir": "<H>/log"}
```
Optional: `tree` (a work-tree map for the check; default the map), `store_loader` (default
`store.jsonl:JsonlStore.load`, 1.4's), `budget_chars` (default 9,000), `outcome_log` (default `<log_dir>/outcome.jsonl`).
The map is made before the session (`maps.map_at(root, base commit)` in the image) and read only.

## The settings file template (for `--settings`; never the user's settings, never a project's `.claude/`)

```json
{"hooks": {
 "PreToolUse": [{"matcher": "Read|Edit|MultiEdit|Write|NotebookEdit|Bash|Grep|Glob",
                 "hooks": [{"type": "command", "timeout": 30,
                            "command": "CTREE_HOOK_DAEMON=ctree-hook sh <code>/research-tree/build/ctree/hook/bridge.sh"}]}],
 "UserPromptSubmit": [{"hooks": [{"type": "command", "timeout": 30,
                            "command": "CTREE_HOOK_DAEMON=ctree-hook sh <code>/research-tree/build/ctree/hook/bridge.sh"}]}],
 "PostToolUseFailure": [{"hooks": [{"type": "command", "timeout": 30,
                            "command": "CTREE_HOOK_DAEMON=ctree-hook sh <code>/research-tree/build/ctree/hook/bridge.sh"}]}]
}}
```
The arm without the hook gets a settings file with no `hooks` key, so the two arms differ only by the hook.

## What the hook does per event (`hook.core.handle`)

1. The act (`act.py`): Read -> place (range from offset/limit, None = whole); Grep with a file path -> place; Edit,
   MultiEdit, Write, NotebookEdit -> edit (new text); Bash -> command; UserPromptSubmit -> prompt; PostToolUseFailure ->
   error. A path outside the root makes no act.
2. Refusal (PreToolUse writes and Bash): F's three `act_check` kinds, read from `checks` (and from store lines that carry
   one). Deny, with the entry whole (claim and body, scrubbed) in the reason (until 5 Dec also its marker).
3. The manifest (`manifest.py`) from `transcript_path`: after the last `compact_boundary`, the places read (Read
   results) or changed (Edit/Write results), the ids the hook delivered (until 5 Dec its marker `[ctree held: e:<id> s:<span>]`,
   found in the `hook_additional_context` attachments and in refusals; since then the hook's own log, see "Fixes after
   the trial"), the lines changed per file, and the text since
   the last prompt.
4. Delivery: waiting binding entries first (below), then `lookup(act, store, con, manifest=…, scrubber=S)` and
   `deliver(lk, budget_chars=…, log=<outcome log>, session=<session id>, scrubber=S, calls_left=None)`, added as
   `additionalContext` of the same event (until 5 Dec with the marker last). A place or edit act at a place the window holds runs no
   lookup (D5 point 1: delivery at the first touch; point 6: once per window).
5. The read cut (`cut.py`) for a whole-file Read.
6. One record in `<log_dir>/<session>.jsonl` for every event, whatever happened (an error included): time, session,
   event, tool, tool_use_id, kind (read, search, write, command, prompt, error), path, asked and given range, held,
   delivered ids, characters added, refused entry, cut, overflow in and out, over_budget, window lines, error, ms.

## Choices (where the design or the brief is silent)

1. *Which events* (D5 point 1 "the first tool call that touches a place"): reads, file searches with a file path,
   edits, commands, prompts and failed calls. Glob and a Grep over a folder touch no place: logged only.
2. *First touch* = the act's file is not among the window's places (read or changed since the last compaction). Prompts,
   commands and errors run the lookup every time; the manifest's entries stop repeats.
3. *The manifest is read from the transcript at every call* (J3: until the ledger owns it). Deliveries are known by a
   marker the hook writes, since the transcript holds the added text but not which ids it carried. A marker token is a
   span's stable id; one with a space in it would split (none seen; symbols have none). Replaced on 5 Dec: the marker
   broke the cap in the trial; delivered ids now come from the hook's own log ("Fixes after the trial").
4. *The refusal is independent of the lookup's score* (J9 step 4; KS 1.3 recall first): every settled entry of a
   binding kind with an `act_check` is tried, in id order, the first that fires refuses. Reach: a write must land
   inside one of the entry's places (F: never outside reach); a `command` check fires only with the cwd inside the root.
   Shell write targets are read from words only (redirection, tee, sed -i, rm, mv, cp, git checkout --, git restore);
   variables, globs and subshells are not expanded (marked as a shortcut in `refuse.py`). The hook fails open: if the
   check itself errors, the call goes on and the log says why.
5. *The read cut* (D6 points 1, 5, 6): only a Read with neither offset nor limit; only when the file on disk is the map's
   blob (else the map's lines are not the file's); only when the file has at least 200 lines (`MIN_LINES`) and the
   kept range is at most half of it (`MAX_SHARE`); kept range padded by 3 lines. The place = spans whose symbols the
   text since the last prompt names, and lines named as `path:line` in that text (a search hit), each widened to the
   span that holds it. Never cut: lines the window changed in the file, spans the entries delivered at this act rest on,
   and the whole file when one of them rests on the whole file (as the trial store's traces all do: a file the store
   holds a delivered entry for is not cut). These three numbers are D6 point 5's set point, not measured; 1.7 counts
   how often a cut read is followed by a read of the rest. The answer is `permissionDecision: allow` with
   `updatedInput` (the hooks page: without a decision auto mode may deny the changed call); allow is given only to a
   Read the hook rewrote.
6. *A binding entry longer than the whole budget* (1.1b's open point, J9 step 4 against the platform's cap): it is never
   split and never refused. It goes alone, whole, as the only item of the next delivery, over the budget, and the log
   records `over_budget`. "Binding never cut" outranks the budget. The act's own binding entries then wait their turn
   (budget 0 for that delivery). Up to the platform's 10,000 characters this reaches the model whole; above it the
   platform itself saves the text to a file and shows a 2,000-character preview (hooks page) and does not ask the model
   to read it. Not tested on the platform; the trial store's largest entry is about 700 characters.
7. *Overflow* (1.1b's `Pack.overflow`): kept per session in `<log_dir>/<session>.pending.json` and delivered first at
   the next event that makes an act (often the next tool call; the act's place need not be the entry's), before that
   act's own binding entries, within the budget. One the window already holds is dropped.
8. *Budget*: 9,000 characters for the delivery (V's 10,000 less 1,000 kept for the cut's note and, until 5 Dec, the marker), so the
   whole added text stays under the platform's cap of 10,000; a text over the cap is not sent (logged as an error),
   except the single oversized binding entry of choice 6.
9. *One scrubber* (`Scrubber.from_env(root=…)`: the daemon's environment, the bridge's forwarded secret-named host
   variables, the root's `.env*` files) is given to `lookup`, `deliver` and the refusal's text.
10. *`calls_left` is None* (deliver then uses 1): the hook does not know how many calls the session has left.
    `session` is the session id.
11. *Not built*: D5 point 2's refusal of a read of what the store holds as settled, and D6 point 4's refusal of a second
    read (the plan row names the read cut only); D6 points 2 and 3 (large output to a file, bulk reading in a child
    window): not in the row. The gate before acting on a prescribed fix (J9 after the table): no entry in the trial
    store prescribes one (F choice 3).

## Tests (29 in `hook/`, in `ctree-counts:1`, network off; 162 ctree tests pass in the unit)

`test_act.py` 2, `test_refuse.py` 7, `test_manifest.py` 4, `test_hook.py` 16 (with 1.1b's real `deliver`, 1.4's
`JsonlStore` and a map of a hand-made repository). The code and tests were written together, not test-first file by
file; instead each invariant was checked against a plausible wrong version, one mutation each, all caught (failures out
of the file's tests): the cut's limit off by one 1/16; the log written only when nothing failed 2/16; a write_path's
`except` ignored 1/7; `Pack.overflow` dropped 2/16; the manifest read across a compaction 1/4; the window's places
ignored (delivery at every read) 2/16; an unsettled or non-binding entry refusing 1/7; spans a delivered entry rests on
cut away 1/16; a whole-file trace ignored 1/16; a write outside the entry's places refused 1/7; the lookup given an
empty manifest 1/16; deliver left to its own scrubber 1/16; an oversized binding entry left waiting 1/16.

## Not yet known

- Time per act on the trial repository's map and store (1.7, from the log's `ms`); whether the 0.15 s fixed cost
  matters over a whole session.
- Whether sessions heed delivered text and refusals on the real task (1.6, 1.7), and how often a cut read is followed by
  a read of the rest (D6's refutation).
- The marker's cost in characters per delivery (one id per delivered item; up to a few hundred characters when many
  code spans are delivered). Answered by the trial: 85-134 ids, about 8,000 characters; the marker is gone since 5 Dec.
- How Claude Code records `PostToolUseFailure` input (`error` field) was read from the hooks page, not exercised.
- The trial store has no `act_check` yet (1.5 writes them, F); the hook reads them from a checks file or store lines.
- The user's own hooks run beside this one in headless sessions; whether 1.6 keeps them is 1.6's choice.

DONE 2026-12-05T11:36:07Z

## Fixes after the trial (5 Dec)

Brief: `~/ctree-build/briefs/1.2b-hook-fix.md`. Trial run 1 (h1, h2) showed two faults. The work files (the rebuilt
events, the equivalence and timing scripts, and their outputs) are in `~/ctree-build/hook-1.2b/`, outside the
repository.

### What went wrong, as found

**1. The added text went over the cap.** The hook wrote its marker (`[ctree held: e:<id> s:<span>]`, one token per
delivered item) after the delivery, and the marker was not counted in the 9,000-character budget. On the trial's
command and prompt acts, `deliver` packed 85-134 items into the budget, mostly span headlines, so the marker added
about 8,000 characters and the totals came to 13,576-17,276. The guard in `core.py` raised, and 31 of the 39 trial
events sent nothing. Two smaller faults came with it: the log record still listed the ids as delivered although the
reply was dropped (all 31 records), and the waiting overflow was saved before the guard ran.

**2. Each call took about 15 s on the real map** (882 MB: 67,718 spans with their code inline, 309K refs, 567K edges,
9,653 history rows). Profiled on the landed code in the image with the rebuilt events, the time went, largest first, to:
- channel H: model2's `joint_pairs` query per event, which builds and sorts millions of co-change pairs: 5-30 s;
- whole-table reads of `spans` several times per call (the name table, the span ids twice, the skeleton and file
  maps); with the code inline these read most of the file: 1-4 s;
- channel G: about 10 queries per start file, and commands had 500+ start files: 2-5 s;
- channel L: the word index joined to `spans` for every matching row;
- a fresh process and a fresh SQLite connection per call: the imports, the store's load, and every page read again
  through Colima's shared folder (a kept connection with a large page cache ran about 5-7 times faster);
- the scrubber, about 0.3 s per call.

The landed code also needs more than 2 GB of memory on the heaviest events. Beside the user's own containers (about
4.8 GB in use, 2.8 GB free) it was killed for memory on event 15 run alone, and on 6 of 39 events under a 2 GB cap
(below).

### The fixes

Fault 1 (`hook/manifest.py`, `refuse.py`, `core.py`):
- The marker is gone. "Held" now means the entry and span ids that the hook's own log (`<log_dir>/<session>.jsonl`)
  records as returned in the same window. A record carries `entries`, `spans` and `window` only when a reply was built
  and returned in time; a refusal records its entry in `entries`, so it is held too. `manifest.held(log, window)` reads
  them back, and `manifest.read_window` now also gives the window number.
- The window number is the count of `compact_boundary` lines in the transcript up to the event. Ids delivered before a
  compaction belong to an earlier window, so they are not held after it.
- A reply finished more than `deadline_ms` (default 20,000) after the client started is not sent. Its ids go under
  `late` in the record and are not held. The overflow that was waiting stays waiting, with any new overflow added.
- The cap is an invariant: waiting entries, pack and cut note together stay within 10,000 characters. The delivery
  budget is `min(budget_chars, CAP - RESERVE)` = 9,000. The cut is made only when its note still fits under 10,000, and
  never beside an over-budget entry. The one exception is unchanged (choice 6): a binding entry longer than the budget
  goes alone, whole, and is logged as `over_budget`. The guard stays; it can now fire only if `deliver` breaks its
  budget.
- The record's ids and the saved overflow are written only once the reply is built.

Fault 2 (`hook/server.py`, `client.py`, `bridge.sh`, `core.py`, `cut.py`; `lookup/steps.py`, `scrub.py`; `model2/`
unchanged):
- A resident hook. `hook/server.py` is the daemon's main process: it imports the hook once, reads the map's index once,
  and then answers events one at a time on a Unix socket inside the container (`/tmp/ctree-hook.sock`, or
  `CTREE_HOOK_SOCKET`). `bridge.sh` now runs `hook/client.py` (standard library only, `python -I`), which hands the
  server the event, its own environment (for the scrubber) and its start time. With no server there is no reply and
  exit 0: it fails open, with no fallback to the one-shot path.
- One kept read-only connection per map file (keyed by inode, size and mtime) with a 256 MB page cache.
- The map's index is read once per map file and kept (`lookup.steps.cached`, `warm`; same key, up to 4 maps): names,
  refs per file, links (the largest count per neighbour), spans per file, the history grouped by commit, the
  skeleton, span ids, blobs and stable hashes.
- Channel H comes from the history index (`channel_h_fast`), adding the same floats in the same order as filefind's
  `channel_h`. Channel G comes from the links (`channel_g_best`). Channel L no longer joins `spans`: it takes the word
  index's row ids and bm25 scores only, and ids and files from the index. A query of more than 60 words is split over
  4 threads by row-id range; bm25 uses whole-table statistics, so the rows and scores are the same.
- The read cut takes its spans per file from the index.
- The scrubber is kept per set of secrets, and texts of up to 512 characters are memoized.

### Same results: the equivalence check (real map, run once)

The events are the 39 of trial run 1 (h1 17, h2 22; 27 commands, 2 prompts, 5 reads, 5 writes), rebuilt from the hook
logs and transcripts: the tool call, its cwd, the trial time, and the transcript cut to the lines the hook read.

The fixed side ran all 39 through `hook.core.handle`, in order, in one warm process, with the trial's times and held
ids from its own log. The landed side (the landing copy at ab973906) ran, for each of the 36 events with a lookup, the
landed `lookup()` and `deliver()` on the same act, manifest and budget; the marker was ignored, as the brief says. The
other 3 events are writes at a place the window held, where neither side runs a lookup (the window's places still come
from the transcript). Per event, the check compared sha256 digests of the question, the binding candidates, the other
candidates and the dropped list (floats by repr), the pack's text, its items (id, form, characters), overflow, left,
and the outcome record.

Result: the same delivered ids and the same text in all 36. 32 of 36 were identical in every part. The other 4 (events
0, 15, 17, 34) had the same candidates in the same order, but the feature `coverage` differed by at most 5.6e-17 on 2
binding and 11 other entries, and so did the outcome record that logs it. The cause lies outside the change:
`store/jsonl.py` `by_words` (lines 137 and 143) adds IDF values over a Python set of words, and the set's order
depends on the process's hash seed, so two runs of the landed code can differ in the same way. Rerun with
`PYTHONHASHSEED=0` on both sides, the 4 events were identical in every part, outcome included.

One adjustment on the landed side: event 15 was killed for memory when run as landed, so it (and event 34 in the
seeded rerun) ran with filefind's `channel_h` calling model2's `joint_pairs` once per start file instead of once for
all. That gives the same pairs, added in the same order; on event 16 both ways gave identical results.

### Time per call through the bridge (real map)

Seconds per call, median (p90 by nearest rank, max). Measured on the Mac (Colima 4 CPU, 8 GB, the user's 7 containers
running), one daemon at a time with `--memory 2g`. Wall time was taken on the host around `sh bridge.sh`, one call per
rebuilt event in trial order (`hook-1.2b/bench.py`). The replay takes the act's time from the clock, not from the trial;
that matters for timing only (channel H's weights depend on age).

| | prompt (2) | command (27) | read (5) | write (5) | all (39) |
|---|---|---|---|---|---|
| trial run 1, inside the hook (landed code, its log) | 29.04 (35.41, 35.41) | 14.92 (27.05, 53.48) | 2.65 (2.89, 2.89) | 0.04 (60.27, 60.27) | 14.71 (32.92, 60.27) |
| before: landed code, bridge | 22.25 (22.53, 22.53)* | 18.56 (26.29, 34.87)* | 3.02 (5.30, 5.30) | 0.19 (23.02, 23.02)* | 16.76 (24.54, 34.87)* |
| after: fixed code, bridge | 1.26 (1.58, 1.58) | 0.41 (0.53, 1.40) | 0.09 (0.11, 0.11) | 0.10 (2.46, 2.46) | 0.40 (1.40, 2.46) |
| after: inside the hook | 1.17 (1.48, 1.48) | 0.33 (0.46, 1.32) | 0.02 (0.03, 0.03) | 0.01 (2.38, 2.38) | 0.32 (1.32, 2.38) |

\* The 2 GB cap killed the landed code on 6 events (the container's `memory.events`: `oom_kill 6`): 0 and 17
(prompts), 16 and 38 (commands), 15 and 34 (writes). Their times run until the kill, so they are lower bounds; in the
trial those calls took 35.4, 22.7, 53.5, 30.7, 60.3 and 32.9 s. Of the 33 calls that finished, 25 failed the cap and 5
sent text.

After the fix, the server was ready 5.0 s after start, using 231 MB, and 278 MB after the 39 events. All 39 calls were
logged: 0 errors, 0 late, 32 replies with text, the largest 8,972 characters, none over budget.

Against the target (median at most 1 s, max at most 5 s through the bridge): met, with 0.40 s and 2.46 s over all
events. By kind, the prompts' median is above 1 s (1.26 s, 2 events), and the two writes that run a lookup take
2.4-2.5 s. Where their time goes was not profiled after the fixes.

### Choices (where the brief is silent)

1. *The window number* counts `compact_boundary` lines (fills the brief's "held = delivered after the transcript's last
   compact_boundary"; D5 point 6, once per window). No clock: the container's clock and the transcript's may differ,
   and the boundary itself is in the transcript.
2. *Deadline 20 s*, below the settings file's 30 s timeout, counted from the client's start, so time spent waiting for
   the server counts (fills "a delivery counts only if returned in time").
3. *No fallback to the one-shot hook* when the server is down (the bridge fails open). A fallback would hide a dead
   server behind 15 s calls; a missing server shows instead as events without a log record and as
   `ctree hook client: ...` in `CTREE_HOOK_ERR`.
4. *One event at a time* in the server, in arrival order: the index and the kept connection are not shared between
   threads.
5. *Budget kept at 9,000*, with the 1,000 reserve kept for the cut's note, so the fixed code delivers what the landed
   code did (fills "the same results").
6. *Channel L's split*: above 60 query words, 4 threads (the VM's CPUs). It affects speed only; a test checks the hits
   are the same.
7. *The store's `by_words` order* (above) is not fixed: `store/` is outside "hook/ and lookup/ only where the faults
   are".
8. *Daemon memory cap 2 GB* (`--memory 2g --memory-swap 2g`), so the hook cannot take memory from other containers in
   the VM; the fixed hook used under 0.3 GB on the replay.

### The daemon, now (for 1.6)

Start with the same mounts as before; the main process is now the resident server, so wait for `ready`:

```sh
TP="$HOME/.claude/projects/<the session folder's project name>"; mkdir -p "$TP"
docker run -d --name ctree-hook --network none --memory 2g --memory-swap 2g \
  -v "<code>/research-tree/build:<code>/research-tree/build:ro" \
  -v "<repo root>:<repo root>:ro" -v "<map folder>:<map folder>:ro" \
  -v "<store.jsonl>:<store.jsonl>:ro" -v "<checks.jsonl>:<checks.jsonl>:ro" -v "<H>/config.json:<H>/config.json:ro" \
  -v "<H>/log:<H>/log" -v "${TP}:${TP}:ro" \
  -e PYTHONPATH=<code>/research-tree/build/model2:<code>/research-tree/build/ctree -e PYTHONDONTWRITEBYTECODE=1 \
  -e CTREE_HOOK_CONFIG=<H>/config.json -w / ctree-counts:1 python -m hook.server
for i in $(seq 120); do docker logs ctree-hook 2>&1 | grep -q '^ready' && break; sleep 1; done   # ~5 s, trial map
```

`ready <seconds> s` appears once the map's index is read. If the config or the map is wrong, the container exits and
`docker logs ctree-hook` shows why. The server reads `config.json` at every event but the code only at start, so
restart the daemon after a code change. Stop: `docker rm -f ctree-hook`. Check:
`echo '{}' | CTREE_HOOK_DAEMON=ctree-hook sh <code>/research-tree/build/ctree/hook/bridge.sh` prints nothing, exit 0
(checked on 5 Dec against the resident server).

`config.json` is as before, plus the optional `deadline_ms` (default 20,000; keep it below the settings file's timeout
less the bridge's own time). The settings file template is unchanged (timeout 30).

### Tests (37 in `hook/`, 16 in `lookup/test_steps.py`; 173 ctree tests pass in the unit, network off)

New in `hook/`: the cap holds with 200 headlines; an entry longer than the budget goes without a cut or its note; ids
are held from the hook's own log until a compaction; a delivery the platform timed out is not held; a refusal is held
from the log and carries no id list; the resident path and the one-shot path give the same reply; the client fails
open without a server; held ids are the logged replies of the same window. The tests that read the marker now read the
log, and the compaction test also checks the window number. The 7 new tests in `test_hook.py` and `test_server.py`
were written first and failed before the change (7 failed, 16 passed).

New in `lookup/test_steps.py`: channels H and G from the index give filefind's own values; channel L without the join
gives filefind's own hits; channel L split over threads gives the same hits. These were written with the speed
changes. They check equality with model2's functions, so they guard the equivalence rather than a fault.

### Not yet known

- Forked or resumed sessions. The log is per session id, so a session that starts under a new id holds nothing its
  parent's window was given. Whether the platform keeps the id on resume was not checked.
- Whether the platform runs the hooks of parallel tool calls at the same time. If it does, they queue in the server
  and the wait counts toward the deadline (about 0.4 s per command call now); not measured.
- Time in a live session: only the replay was measured. The first event after `ready` took 1.6 s. A session of hundreds
  of calls, and the server's memory over one, were not measured.
- Where the remaining 1-2.5 s of the prompts and of the writes with a lookup goes.
- `coverage`'s last bit varies between processes (the store's `by_words`). A rank could flip only between two entries
  whose coverage differs by one rounding step; this was not seen in the 36 events.
- What the platform did with the trial's replies that took longer than 30 s (the settings timeout); the trial log
  records times up to 60 s.

DONE 2026-12-05T13:21:13Z


## The cheap path (stage 2)

Brief: `~/ctree-build/briefs/2.3a-cheap-path.md`; the requirement is VERDICT-1.8 section 2.3 and the table's rows for
the act's lookup, the cheap path and the time line. The timing files (rebuilt events, scripts, outputs) are in
`~/ctree-build/hook-2.3a/`, outside the repository. Unit `ct-cheap-path`; tests in `hook/test_cheap_path.py` and
`lookup/test_cheap_path.py` (7 new; 212 ctree tests pass, network off).

### What changed

- **No code channels at any act, the prompt included.** `lookup(..., code_channels=False)` (`lookup/iface.py`, passed to
  `steps.run`) does not call `span_candidates`, so E, L, H, G and P do not run, there is no span candidate, and the
  delivery has no code headline. The delivery is what `deliver` already built from entries alone: binding entries whole
  and first, entry headlines by distance and score, then one count line (`+ N more not shown (...)`) when the budget
  left entries out. `deliver.py` is unchanged.
- **How the code channels are switched off.** `hook.core.Config.code_channels`, default `False` (a key in
  `config.json`; no bridge or daemon change). `True` runs them as before; it is stage 4's ranker slot's only way back.
  `lookup()` called directly keeps `code_channels=True` as its default, so every earlier test of the channels is
  unchanged. The code of `span_candidates`, `channel_*_fast` and the index readers stays in `lookup/steps.py`, unused.
- **The server warms less when the channels are off.** `steps.warm(con, store_side=True)` reads only `STORE_SIDE`
  (names, refs, tree, blobs, span ids, stable hashes, file spans), not the history, links, word index and span maps.
  Start: `ready 2.1 s` against 6.8 s; the server held 166 MiB after the 35 events.
- **A command's named paths are resolved against its working directory** (`steps.question`): the paths the command
  names, by `counts.reader.command_paths(command, cwd)` (BINDING's own rule), that are files of the map are added to
  the act's places, after any place the question record found. A path that falls outside the repository names nothing.
- **The journal store stays open** (`core._store`). The first event loads it; every later one reuses the object, whose
  `_fold` reads only the bytes appended since (the 122 ms open is paid once). A store without `_fold` (the trial's
  `store.jsonl`) is reloaded when its file's inode, size or mtime changes. The act checks file is read the same way
  (`core._checks`, keyed by both files' identity): it was read at every write and command event before.

### Time per act, bridge wall, seconds: median (p90, max)

Stage 1's run 2 events: 35 (h1 17, h2 18: 20 commands, 7 writes, 5 reads, 2 prompts, 1 error), rebuilt from the run 2
transcripts and hook logs as 1.2b did for run 1 (`build_events.py`, `bench.py`, `stats.py`; the act's time is the
clock's). Own daemon per side (`--network none --memory 2g`, the trial map read-only, `PYTHONHASHSEED=0`), one call per
event in trial order through `bridge.sh`, wall time on the host. Before: the landed code at bce58a56. After: this unit.

| | prompt (2) | command (20) | error (1) | read (5) | write (7) | all (35) |
|---|---|---|---|---|---|---|
| before, bridge | 1.58 (1.95, 1.95) | 0.42 (1.16, 2.52) | 0.55 | 0.12 (0.20, 0.20) | 0.10 (2.43, 2.43) | 0.42 (2.19, 2.52) |
| after, bridge | 0.14 (0.18, 0.18) | 0.09 (0.11, 0.13) | 0.09 | 0.09 (0.13, 0.13) | 0.09 (0.13, 0.13) | 0.09 (0.13, 0.18) |
| before, inside the hook | 1.48 (1.85, 1.85) | 0.33 (1.08, 2.44) | 0.43 | 0.02 (0.05, 0.05) | 0.01 (2.27, 2.27) | 0.31 (2.07, 2.44) |
| after, inside the hook | 0.05 (0.10, 0.10) | 0.01 (0.01, 0.01) | 0.01 | 0.01 (0.03, 0.03) | 0.01 (0.02, 0.02) | 0.01 (0.02, 0.10) |

Against the line (p90 at most 1 s per act; the hook at most 10 % of a session's wall time): the p90 over all events
falls from 2.19 s to 0.13 s (met; before it was not). The 35 calls took 22.7 s before and 3.5 s after, which is 12.1 %
and 1.9 % of the two sessions' pooled wall time of 187.0 s (VERDICT-1.8 2.3's figure). The share is a replay's, not
a live session's. Delivery, from the hook's log: replies with text 26 before, 7 after; largest reply 8,972 and 5,606
characters; entries delivered 55 and 62; spans 2,666 and 0; no errors, none late, none refused, either side.

### Choices (where the brief is silent)

1. *The switch is a config key with the lookup's own default kept at `True`*, so the channels' tests and the equivalence
   checks of 1.2b stay valid, and the hook is the only caller that turns them off.
2. *A command's paths are added to the places, not substituted for the question record's*, so a place the record named
   still counts. Only files of the map count; a folder named in a command makes no area (an area comes from a file
   place's folders as before).
3. *`warm` skips the code channels' index items when they are off*, since nothing reads them; a config that sets
   `code_channels` true gets the full index as before.
4. *The act checks are cached by file identity*, not the journal's `checks()`: the journal's own lines carry no
   `act_check` (NOTES-2.1.md), so the hook still reads the checks file 2.3 will write.

### Daemon commands

Unchanged (the commands under "The daemon, now"); `config.json` needs no new key. Restart the daemon after landing, as
for any code change.

### Not yet known

- The cheap path's time in a live session with the journal store (the trial store was the 1.4 file here): the journal's
  fold after many appended records, and the server's memory over a long session, were not measured. The journal is read
  once and then by bytes; a very large append before one event would be read inside that event.
- Whether entries by place alone are enough for the first aim: 2.6 counts that. With the channels off the 17 binding
  entries still come by place and area; reach is by the map's five link kinds as before.
- Commands that name a folder or use a shell variable, glob or `$(...)` in a path name no place (the same shortcut as
  `command_paths`).
- A journal that shrinks or is replaced makes `core._store` raise `StoreError` at every event (the hook fails open and
  logs it) until the server restarts.

DONE 2026-12-05T15:10:26Z
