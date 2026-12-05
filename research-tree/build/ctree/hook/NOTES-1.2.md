# Piece 1.2: the hook at the act, shrunk (no check of names)

Code: `hook/` (`act.py` the act's features, `refuse.py` the refusal of a checkable binding, `manifest.py` the window's
manifest from the transcript, `cut.py` the read cut, `core.py` the call, `__main__.py` the entry, `storefile.py` the act
checks, `bridge.sh` the host side; `fixture.py` and `test_*.py`). Line references: **D** = the second design, **A** =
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
   one). Deny, with the entry whole (claim and body, scrubbed) and its marker in the reason.
3. The manifest (`manifest.py`) from `transcript_path`: after the last `compact_boundary`, the places read (Read
   results) or changed (Edit/Write results), the ids the hook delivered (its marker `[ctree held: e:<id> s:<span>]`,
   found in the `hook_additional_context` attachments and in refusals), the lines changed per file, and the text since
   the last prompt.
4. Delivery: waiting binding entries first (below), then `lookup(act, store, con, manifest=…, scrubber=S)` and
   `deliver(lk, budget_chars=…, log=<outcome log>, session=<session id>, scrubber=S, calls_left=None)`, added as
   `additionalContext` of the same event, with the marker last. A place or edit act at a place the window holds runs no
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
   span's stable id; one with a space in it would split (none seen; symbols have none).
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
8. *Budget*: 9,000 characters for the delivery (V's 10,000 less 1,000 kept for the cut's note and the marker), so the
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
  code spans are delivered).
- How Claude Code records `PostToolUseFailure` input (`error` field) was read from the hooks page, not exercised.
- The trial store has no `act_check` yet (1.5 writes them, F); the hook reads them from a checks file or store lines.
- The user's own hooks run beside this one in headless sessions; whether 1.6 keeps them is 1.6's choice.

DONE 2026-12-05T11:36:07Z
