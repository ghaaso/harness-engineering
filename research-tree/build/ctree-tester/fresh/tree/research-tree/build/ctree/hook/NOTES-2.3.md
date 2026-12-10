# Piece 2.3b: the entry at the place boundary, the witness feed, the latest-wins arm

Units (all on `build`): ct-place-store (`store/entry.py`, `store/latest.py`), ct-witness-feed (`store/feed.py`,
`store/importer.py`), ct-place-entry (`hook/session.py`, `hook/place.py`, `hook/ctree.sh`, edits to `hook/core.py`,
`hook/server.py`, `hook/client.py`). Tests: 295 in `ctree-counts:1`, network off; each file failed first. 2.3c's
`hook/refuse.py` and `store/refusal.py` are untouched. JOB.md items built: 2, 3, 5, 7, 8, 9, 10, 11, 13, 14.

## The interface 2.3c's checks read

`hook/session.py`: `context(cfg, ev) -> {"start": <commit or None>, "history": [{"command", "cwd"}, ...]}`, the `session`
argument `dry/tools/newkinds.py` calls `fires_new` with. `start` is the last session's `start` in the state file
(`Config.state`); `history` is the session's Bash calls before this act (the call being made and a sub-agent's are left
out), from the transcript. `hook/core.py` calls `refuse.refusal(store, checks, tool, ti, root, cwd)` and adds
`session=<that dict>` when `refuse.refusal` has a parameter named `session`; 2.3c adds it and nothing else changes.

## The commands, and the filing prompt

One host script beside `bridge.sh`, `hook/ctree.sh` (POSIX sh; `docker exec` into the daemon, as bridge.sh does),
answered by the resident server (`client.py cmd ...` over the same socket):

- `ctree.sh file` : one JSON entry on stdin: `kind`, `claim` (one line), `body`, `places`, `handles` ([[kind, value]]),
  `trace` (`"path"`, `"path#span-id"` or `{"path","span"}`: the program adds the hash from the map of the place commit),
  `not_when`, `supersedes`, `differs`, `because`, `body_only`, `slug`. Any other field is refused. Exit 0 filed or
  repeated; 1 refused or contradicting (the answer says what to change); 2 no server.
- `ctree.sh show <id>` : prints one entry (kind, id, label `[hint]`/state, claim, body, places, not when). This is JOB.md's `{SHOW}`.
- `ctree.sh against <id> <because>` : the lens's mark against (tested arm only; the latest arm answers "no marks against in this arm").
  The working session is not told of it (J5: a lens, not the author).

The filing prompt (the reply to the place boundary; one text for both arms; `{cli}` = `Config.cli`):

> [session tree] Place P1 is committed (abcdef1234). Before you go on, file what the next session needs to know about it: one claim per entry, one line each, the detail in `body`. File what you checked or decided, not what you hope.
> `echo '{"kind": "finding", "claim": "one line", "body": "the detail", "places": ["path/or/folder/"], "handles": [["ident", "a_name"]], "trace": ["path/file.py#span-id"]}' | {cli} file`
> kind is one of: decision, finding, dead_end, open_question, convention, fact, defect, trap. `places` and `trace` must name files or folders of this repository. An entry that is refused, or that contradicts one already held, is answered here: change it and file it again; to answer a contradiction add "supersedes": [ids] with "because": "...", or "differs": [ids] when both stand. {cli} show <id> prints one entry by its id.

The boundary: a PostToolUse Bash event whose command has a `git commit` segment and whose new HEAD subject matches
`Config.boundary` (default `^memory-bench (P[1-6]):`, group 1 is the place) and whose commit is not already in
`<log_dir>/places.jsonl`. Filing is at the latest place in that file: job `<run>/<place>` (so `filed_by("T1/P1")` is
the place's entries for the state file), session = the session that made the place commit.

## Each arm's config (hook config JSON; both share all other keys)

```
tested : {"arm": "tested", "store": "<home>/journal.jsonl", "store_loader": "store.journal:JournalStore.load",
          "checks": "<run>/checks.jsonl", "state": "<run>/job/state.json", "cli": "sh <abs path>/hook/ctree.sh",
          "witness": {"dir": "work/memory-bench", "cmd": ["python","-m","pytest","-q","-p","no:cacheprovider","-rA","memory/"],
                      "links": [["clinic-lite", "work/memory-bench/clinic-lite"]], "timeout": 900}, ...}
latest : the same with "arm": "latest" (witness is read by neither the gate nor the landing in this arm).
```
Other keys: `boundary`, `handover_chars` (9000). Off when `arm` is absent: the hook is exactly 2.3a's.

## What happens where

- **Tested arm, filing:** `store/entry.py` `make_gate("tested", ...)`: 2.2a's gate (scrub, form, names on the map at the place
  commit and on `Config.tree`, repeat, contradiction), then the owner guard. Filed unconfirmed.
- **Tested arm, at the place commit** (a thread in the resident server, after the reply; inline when not resident):
  `on_landing` (invalidation), then `pytest` on `git archive <commit> <dir>` in a temporary copy (`store/feed.py`), then
  a `check` witness for each live entry whose claim or body names a passed test (`test_x` or its id), and a `use`
  witness for each entry the hook delivered to that session since its previous place commit (its log), when the run
  passed. A witness clears due. A failed run writes nothing (marks against come from a lens only, J5). The report is a
  line of `<log_dir>/landing.jsonl`; each filing is a line of `<log_dir>/filings.jsonl` (place, commit, commit time,
  filed time, outcome, id).
- **Latest arm:** `store/latest.py`: scrub and form only; a new entry whose place and `ident` overlap those of a live,
  not owner-settled entry supersedes it ("because: latest wins ..."), then one `check` witness `latest-wins` settles it
  at once (a ruling or open question stays what the journal makes it). No landing, no marks against.
- **Hand-over:** at a session's first `UserPromptSubmit` (or `SessionStart`, when configured), once per session: the ids in the
  state file's places with status `done` (`entries`), superseded ones left out, by `lookup.deliver` (binding whole
  first, then one headline each, with its label `hint`/state), within `handover_chars`; what does not fit whole waits
  in the session's pending file (1.2's way).
- **The checks file never lags:** `store.feed.check_record(journal, path, rec, entry, **fields)` appends a check
  record and rewrites the file; and before each refusal the hook calls `sync_checks` and keeps only ids the journal
  arms now, so a `check_failed` written by any process stops the refusal at the next event.
- **Import:** `store.importer.import_store(journal, store.jsonl, checks.jsonl)`: ids kept (the filed record is
  written whole; `Journal.file` cuts a slug to four words), `owner` witness for rulings and decisions, one `check`
  witness for facts and findings (from the body's last sentence), checks recorded as *proposed* (2.3c arms them), job
  `owner`, session `import`. Run on the job's own files: 33 entries, 23 owner, 10 check, 17 checks, again: nothing new.

## For 2.5 (the daemon, the settings, the runner)

- Settings: add a `PostToolUse` hook, matcher `Bash`, command `bridge.sh`, timeout 30 (the reply is immediate; the landing
  runs after it); optionally `SessionStart` to bridge.sh (without it the hand-over comes with the first prompt).
  Allow the Bash command `sh <abs>/hook/ctree.sh *` (`docker` stays denied in the session; the script runs it).
- Daemon: mount the repository and the store home and the log dir read-write at the same paths as the host (the landing
  writes the journal, logs and the checks file; `git archive` and the maps read the repository); `CTREE_MAPS_DIR`
  container-local; `git` and `pytest` are in the image; the clinic-lite folder at the same path (it is linked, not copied).
  Start `python -m hook.server` as now (it sets `place.BACKGROUND`).
- Per run: `import_store` once into a new journal (`JournalStore(home, create=True)`), then 2.3c's arming; write the
  state file with `run`, `arm`, `repo`; set `Config.state`, `checks`, `cli`.
- Between sessions: for each place, `status`/`commit` from the runner's own test; `entries` = `journal.filed_by("<run>/<place>")`
  (the journal's, not a transcript's); `sessions[-1].start` = HEAD. The hand-over reads `status == "done"` only.
- The map of each commit (item 6) is not built here beyond what `refresh_at` makes at the place commit (its cache is the
  container's `CTREE_MAPS_DIR`); `Config.tree` (the work tree's map) must be kept current by 2.5 or left out.

## Choices (where JOB.md or the design is silent; the line it fills)

1. *Entries are filed at the latest place commit, not at "now"* (item 3: "each filed entry records the place, the commit and
   the time"): the place is the job (`<run>/<place>`), the commit and the two times are in `filings.jsonl`, not in the journal
   (its record has no field for them and the gate's Claim is fixed).
2. *One command set, one prompt* (Decided): the prompt names `file` and `show` only; `against` is a lens's.
3. *The session writes `trace` as a path or `path#span-id`*; the hash is the map's (D7 1: keys computed by a program).
4. *"Cites" = the entry's text names a passed test* (item 10: "a passing check that cites it"), by function name or id; "use" =
   delivered to the session since its last place commit (the unused-delivery clause is "not decided", VERDICT-0.6, so a
   delivery counts as a use here; 1.7's figure for unused deliveries applies).
5. *Witness before settling needs the run to pass and collect at least one test* (a run with no test is not a pass).
6. *Latest wins' key* (item 14): a place both hold and a shared `ident`; entries with no ident never replace; the owner's
   entries are never replaced; a session's `ruling` stays a hint in both arms (only the owner settles one).
7. *The owner guard applies in both arms* (the Decided line names the tested arm): the hand-made store is the owner's in both.
8. *The latest arm has no test at entry beyond the form* (no names, no repeat, no contradiction): "settled at once".
9. *A failed test run writes no mark against* (item 13, J5: a lens only).
10. *The landing runs after the reply* (the platform's hook deadline; 20 s in 1.2) on its own journal object, so the server's
    fold is never shared with a thread.
11. *Handed-over entries are delivered whole in the first event's reply, before the lookup's own* (item 5 "at a successor's start"),
    and a late reply loses the hand-over (its marker is written first).
12. *`state` is read at each use*, never cached: the runner writes it between sessions.

## Not yet known

- The landing's time on the real repository (a map refresh per commit and `pytest` on the archive): not timed here.
- Whether `pytest` on `git archive` of `work/memory-bench` collects the job's tests in the image (clinic-lite is linked; `uv`
  is not used): the done check's own recipe, copied, not run on the job's clone.
- `filed` time versus the commit's own time is logged but the 9,000-character hand-over's use is for 1.7/2.6 to count.
- A claim that mentions a test name in prose is read as citing it (a loose rule); 2.6 may count how often.
- 2.3c's `session` parameter is assumed by name; if it differs, `core._session_kw` is the one place to change.

DONE 2026-12-05T15:49:12Z
