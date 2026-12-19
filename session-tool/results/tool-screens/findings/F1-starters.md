# F1: why the tool says "starter not known" for sessions another session started

Read only; nothing changed. Code read: landing copy `C:/rust-work/units/_landing/docs/program/monitor/round9/rust/`
(called L below). Data: `GET :7461/data.json` of 8 Dec 2026 11:59, kept in the scratchpad (`.../scratchpad/data.json`).
Record: tt2-0003, his words (OWNER-WORDS.md section 3). Design case: build (fp1-0003).

## The cause (two sentences)
The start of every one of the seven IS recorded twice, in the session's own first line (`derived-from`, via launch) and in
the app's record (`spawnedFrom`), and the two records name the SAME starter. The reader takes them for two different
starters because the starter's session is two transcript files (the app rolled the session onto a new file: the old top
`e3838c4f` then `2b55d274`; the model build's `89f78c7f` then `1b7426f3`) and the reader joins files only by fork/clear
records, never by the app's `priorCliSessionIds`, so the rule answers `records_disagree`.

## Evidence
1. Data (`firstPage[]`, 32 sessions): exactly seven are `how: not known`, all `why.kind = records_disagree`, none
   `no_starter_record` and none `starter_has_no_file`. Ids: 0cc9281a (tool-trial), e3e10580 (tool-lang), 6368d9f3
   (tool-assist), 105f73d5 (tool-picture), ac010da2 (tool-under), c5a27de9 (tool-top2, this run's top), 0a4f6d29 (model
   build, preparation stage). The other 25 are recorded: four as him (528d8907, 4823c588, 86bd2916, e3838c4f), the rest as a session, most "both" places.
   The seven are all started by a session that went onto a second file.
   What the reader had, per session (launch ids from line 1 of its own file; app = `spawnedFrom` -> that record's `cliSessionId`):
   - 0cc9281a, e3e10580, 6368d9f3, 105f73d5, ac010da2: launch -> `e3838c4f`; app -> `local_efa8f11d` -> cli `2b55d274`.
   - c5a27de9: two launch records, `2b55d274` and `e3838c4f` (its file line 1 lists both files of its starter); app -> 2b55d274.
   - 0a4f6d29: two launch records, `1b7426f3` and `89f78c7f`; app -> `local_40b103c3` -> cli 1b7426f3.
   The data shows each of these as two separate sessions (`firstPage` e3838c4f and 2b55d274 each `files: [one]`; the
   screen draws one session as two boxes, STRM and STR2). 47075aa1 ("top session 3") is recorded because its starter
   0a4f6d29 is one file.
2. The app's own record (`%LOCALAPPDATA%/Claude-Data/claude_pzs8sxrjxfjjc/claude-code-sessions/ab1d9430-.../e879f786-.../local_<id>.json`,
   489 files; `recordKind: "ccd"`). Fields that say who started it:
   - `spawnedFrom: {sessionId: "local_efa8f11d...", taskId: "task_57a7b36c", title}`: the APP id of the starter.
   - `startChain: {firstSessionId: "local_efa8f11d...", depth: 1}`: the root of the chain of starters (depth 2 in
     `local_6dfd08b4` = 47075aa1, whose firstSessionId is local_40b103c3, so the whole ancestry is there too).
   - Own ids: `sessionId` (`local_...`, the app id) and `cliSessionId` (the CURRENT transcript file).
   - `priorCliSessionIds: ["e3838c4f-..."]` and `priorCliSessionLeftAt: {"e3838c4f-...": 1796684948992}` on the
     starter's record `local_efa8f11d`: the earlier files of the same session. Example: local_efa8f11d cli 2b55d274, prior [e3838c4f];
     local_40b103c3 cli 1b7426f3, prior [89f78c7f]. THIS FIELD IS THE KEY AND THE READER DOES NOT READ IT.
3. The starter's transcript. `2b55d274.jsonl` line 140 and 141: tool_use `mcp__ccd_session__start_session`
   (input: `name: tool-picture`, `title`, `initiation: user_asked`, `model`, `context: fresh`); lines 142/143 its result:
   `Started session "design: session tool screens ..." (session_id: local_f79449b8-..., name: tool-picture)`: the
   app id, equal to the child's record `sessionId` and resolvable to its `cliSessionId` 105f73d5. `e3838c4f.jsonl` holds
   222 mentions of `start_session` (its calls at line 860 ff. were refused by the tier hook, results say so: a refused
   call started nothing). The child's own file line 1 already carries the same fact as the `derived-from` record, and
   it lists ALL files of the starter (c5a27de9, 0a4f6d29 show two entries, the five others only the file then current).
4. The reader today (L/crates/reader):
   - App records: `src/app_records.rs` lines 25-48 and 160-185 read `sessionId`, `cliSessionId`,
     `lastAssistantCliSessionId`, `spawnedFrom.sessionId`; no `priorCliSessionIds`, no `startChain` (grep "prior" in
     `src/` finds nothing).
   - Joining files into one session: `src/snapshot.rs` `continues()` line 595 and `ties()` 618-635: only `Fork` and
     `Clear` launch records tie a file to the one before; `join_files` 641-695. A session whose app record moved to a new
     file with no such record stays two sessions.
   - Starter rule: `src/starter.rs` lines 92-125. Two launch records naming different sessions -> `disagree` (line 99-101);
     launch vs app starter: `agrees = app_id == first.id || session_of(app_id) == session` (line 106), else `disagree`
     (line 109). `session_of` (`src/convert.rs` 1050-1056) maps a file to its member's id; e3838c4f and 2b55d274 are two
     members, so the five fail at line 106 and the two with two launch records fail at line 99.
   - `spawned` (convert.rs 875-880) takes the starter's CURRENT `cli` only (2b55d274), never its prior files.
   - Tests: `tests/fp_starter.rs` / `fp_starters.rs` fixtures hold one file per starter (fp_starters.rs lines 4-11:
     "the starter's own app record maps that app id to its transcript (`cliSessionId`)"); unit test at starter.rs
     `records_naming_two_files_of_one_session_name_one_starter` passes only when `session_of` already joins them, which
     the real data never lets. So the rule is right and the join feeding it is the gap.
5. Opening view (L/crates/picture/src/layout): `tree/mod.rs` lines 8-18 and `boxes.rs` lines 8-12, 156-163, 236: a
   session whose starter is `Recorded Session{id}` and on show is placed UNDER that session's box (depth first); `You`
   gives a line from him; `NotKnown` (and a starter not on show) leaves the session a root of its own box with no line,
   worded "starter not known" (`group.rs` 112-125). So once the reader returns the right starter, the seven move under
   the old top / the model build's top with no change to the picture crate; the old top then stands as ONE box, not two
   (needs the join below). Page side needs no repair beyond that.
6. Terminal only (no desktop app): I could not test it, all 231 files here are `entrypoint: claude-desktop`. What exists
   there, from the files: helpers have `subagents/agent-<id>.jsonl` with `.meta.json` (`parentAgentId`, `toolUseId`,
   `spawnDepth`, `description`) under the parent's folder, so their starter is known by path and meta. A top-level
   session has `derived-from` with `via` launch/fork/clear/compact (counts here 239/10/2/2, but who writes them in a
   terminal run I did not establish). `turnOrigin: "human"` marks him typing. No `spawnedFrom`/`priorCliSessionIds`
   without the app. So "not known" is honest there only when none of these is present.

## The repair (files, size guess)
Rule: a starter is one SESSION, whatever its files; read every record that names a file of it.
- `reader/src/app_records.rs` (+25): read `priorCliSessionIds` (list) and `startChain.firstSessionId` into `AppRecord`;
  extend `AppIndex` so `by_cli` answers for a prior id too.
- `reader/src/snapshot.rs` `join_files` (+40): join into one session every file named in the app record's
  `cliSessionId` plus `priorCliSessionIds`, place `AppRecord{field: PriorCliSessionIds}` as `joined_by`
  (a new `truth::AppField` variant, `truth/src/lib.rs` +3). Then `session_of` gives e3838c4f and 2b55d274 one id.
- `reader/src/convert.rs` 875-880 (+10): `spawned` named by every file of the starter's record, not only `cli`.
- `reader/src/starter.rs` (+15): when `session_of` finds no file for a launch id but the app record names it, say so; keep
  the disagree answer only for records that name two DIFFERENT sessions. Also accept `compact` as a continuing record (+3 in `continues`).
- `reader/src/convert.rs` fallback (+20): where no app record exists, read a `derived-from` line whose `sessions` list the
  starter's files as one starter (c5a27de9, 0a4f6d29): all entries of one record are one session.
- Tests (about +150): below. Total about 250 lines. Page side: none.

## Fail-first tests (to write before the repair, they fail today)
1. `reader/tests/fp_starters.rs`: fixture with app records as these seven: starter app record with `cliSessionId` B2 and
   `priorCliSessionIds [B1]`; five children with launch record naming B1 and `spawnedFrom` the starter's app id; one child
   with two launch records (B2, B1). Assert none is `not known`, all are `Session{id: B2}`, and B1/B2 are one session
   in `firstPage` (`files` of two).
2. `reader/tests/fp_starter.rs`: a store with NO app records at all (no `--app-data`): children carrying a launch record
   to a file that exists -> recorded at the launch record; a launch record naming two files of one starter -> recorded
   once; a first message typed by him -> `you`; a session with no record -> `not known` (`no_starter_record`).
3. A guard on the real shape: launch and app record naming genuinely different sessions still give `records_disagree`
   (so the repair does not turn disagreement into agreement).

## What rests on his set-up
- The app records and `priorCliSessionIds`/`spawnedFrom`/`startChain` are the desktop app's (one profile on this PC,
  version of 8 Dec 2026); field names may change with the app. The reader must treat a missing field as no record.
- The start tool's `session_id` result and the `derived-from` line exist because sessions were started with
  `mcp__ccd_session__start_session`; the tier hook, refused calls, etc. are this repository's.
- Fixtures above copy these shapes (anyone's desktop app writes the same fields; no terminal user has them).

## What I could not establish
- Terminal-only Claude Code: no such store on this PC; who writes `derived-from` there is unknown. The `subagents/` and
  `entrypoint` facts are read from desktop-run files only.
- Whether `priorCliSessionIds` appears for every roll onto a new file (I read it on the two starters of these seven; I did not scan all 489 records).
- Did not rebuild or run the reader; the cause is read from code and data, not reproduced by a test run.
